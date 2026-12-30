//! One horizontal chart of a scale-aware place. Nothing in here knows about sand.
use glam::{DVec2, DVec3, I64Vec2, I64Vec3, Vec3};

pub const R: i64 = 80;
// One row each way for a central difference, and an extra row for even alignment.
pub const SIDE: usize = 2 * R as usize + 4;
pub const LEVELS: usize = 16;
pub const PITCH: f64 = 1.0 / 32.0;
pub const AREA: usize = SIDE * SIDE;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPos {
    region: I64Vec3,
    local: DVec3,
}
impl WorldPos {
    pub fn new(p: DVec3) -> Self {
        Self { region: I64Vec3::ZERO, local: DVec3::ZERO }.moved(p)
    }
    pub fn moved(self, by: DVec3) -> Self {
        let v = self.local + by;
        let carry = ((v + 4.) / 8.).floor().as_i64vec3();
        Self { region: self.region + carry, local: v - carry.as_dvec3() * 8. }
    }
    pub fn metres(self) -> DVec3 {
        self.region.as_dvec3() * 8. + self.local
    }
    fn centre(self, level: usize) -> I64Vec2 {
        let cell = |r:i64, f:f64| {
            let k = (r * 256 + (f * 32.).floor() as i64) >> level;
            k & !1
        };
        I64Vec2::new(cell(self.region.x,self.local.x),cell(self.region.z,self.local.z))
    }
    fn relative(self, c: I64Vec2, level: usize) -> Vec3 {
        let delta = |v:i64, r:i64, f:f64| (((v << level) - r*256) as f64 * PITCH - f) as f32;
        Vec3::new(delta(c.x,self.region.x,self.local.x), -self.metres().y as f32,
                  delta(c.y,self.region.z,self.local.z))
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sample {
    pub height: f32,
    pub pigment: [u8;4],
    pub slope_variance: f32,
    pub key: u32,
}

/// Physical query used by planners. Rock is the elevation of the bedrock.
/// Sand is a thickness. Any other fill lies between rock and surface - sand.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Ground {
    pub height:f64, pub normal:DVec3, pub rock:f64, pub sand:f64,
}

#[derive(Clone,Copy,Debug)]
pub struct Body {
    pub centre:DVec3, pub half:Vec3, pub yaw:f32,
    pub pigment:Vec3, pub kind:u32,
}
#[derive(Default,Clone)]
pub struct Plan {
    pub bodies:Vec<Body>,
    pub focus:Option<DVec2>,
    pub works:Vec<crate::threshold::Work>,
    pub road:Option<(DVec2,DVec2,f64)>,
}
impl Plan {
    /// Footprint centre and bottom offset in metres. The resulting body keeps
    /// its world address at every level, even when the terrain mesh changes.
    pub fn place(&mut self,land:&impl Surface,at:DVec2,bottom:f64,half:Vec3,yaw:f32,colour:Vec3,kind:u32) {
        let centre=DVec3::new(at.x,land.floor(at)+bottom+half.y as f64,at.y);
        self.bodies.push(Body{centre,half,yaw,pigment:colour,kind});
    }
    pub fn distance(&self,p:DVec2)->f64 {
        let Some((a,b,w))=self.road else{return f64::INFINITY};
        let v=b-a;
        (p-a-v*((p-a).dot(v)/v.length_squared().max(1e-8)).clamp(0.,1.)).length()-w
    }
    pub fn occupied(&self,p:DVec3)->bool {
        // Kind 6 is banked sand: it is walked through.
        self.bodies.iter().filter(|b|b.kind!=6).any(|b|{
            let q=(p-b.centre).as_vec3();
            let d=glam::Quat::from_rotation_y(-b.yaw)*q;
            d.x.abs()<b.half.x+0.24 && d.z.abs()<b.half.z+0.24 &&
                d.y > -b.half.y && d.y-1.5<b.half.y
        })
    }
}
pub trait Surface: Clone + Send + 'static {
    /// A direct evaluation at this bandwidth, even on a cold cache.
    fn sample(&self, p: DVec2, pitch: f64) -> Sample;
    fn floor(&self,p:DVec2)->f64 { self.sample(p,PITCH).height as f64 }
    fn plan(&self)->Plan {Plan::default()}
    fn scatter(&self,_at:DVec2,_out:&mut Vec<Body>) {}
    /// What lies loose here (loose.rs): the height without its crust, then how
    /// much of the ground is salt crust, sand and bare rock, each 0..1. None:
    /// nothing loose anywhere.
    fn loose(&self,_p:DVec2)->[f32;4] {[0.;4]}
    fn has_loose(&self)->Option<u32> {None}
    fn weather(&self,_seconds:f64)->(f32,f32) {(0.22,0.)}
    fn material(&self)->&'static str;
    fn sites(&self)->Vec<(&'static str,DVec2)> {vec![("spawn",DVec2::ZERO)]}
}

#[derive(Default)]
pub struct Grid {
    pub centre: Option<I64Vec2>,
    pub data: Vec<Sample>,
}
pub fn slot(c: I64Vec2) -> usize {
    c.y.rem_euclid(SIDE as i64) as usize * SIDE + c.x.rem_euclid(SIDE as i64) as usize
}
impl Grid {
    // Toroidal storage. Two disjoint strips on a diagonal move, full refill on a jump.
    fn refill(&mut self, land:&impl Surface, c:I64Vec2, pitch:f64)->usize {
        if self.centre == Some(c) { return 0; }
        let lo = c - (R+1);
        let hi = lo + SIDE as i64;
        let old = self.centre.unwrap_or(c - SIDE as i64);
        let a = (old-(R+1)).clamp(lo,hi);
        let b = (old-(R+1)+SIDE as i64).clamp(lo,hi);
        self.data.resize(AREA, Sample::default());
        let mut count = 0;
        let mut fill = |x0,x1,z0,z1| {
            for z in z0..z1 { for x in x0..x1 {
                let cell=I64Vec2::new(x,z);
                self.data[slot(cell)] = land.sample(cell.as_dvec2()*pitch,pitch);
                count+=1;
            }}
        };
        fill(lo.x,hi.x,lo.y,a.y);
        fill(lo.x,hi.x,b.y,hi.y);
        fill(lo.x,a.x,a.y,b.y);
        fill(b.x,hi.x,a.y,b.y);
        self.centre=Some(c);
        count
    }
}

pub struct Clipmap<S> {
    pub surface:S,
    grids:[Grid;LEVELS],
}
impl<S:Surface> Clipmap<S> {
    pub fn new(surface:S)->Self { Self {surface, grids:Default::default()} }
    pub fn update(&mut self, eye:WorldPos, first:usize, mut send:impl FnMut(usize,&[Sample]))->usize {
        let mut n=0;
        for i in (first..LEVELS).rev() {
            let g=&mut self.grids[i];
            let count=g.refill(&self.surface,eye.centre(i),PITCH*(1<<i) as f64);
            if count!=0 { send(i,&g.data); n+=count; }
        }
        n
    }
    // origin relative to eye, pitch, torus phase, and location of child's centre
}
impl WorldPos {
    pub fn frame(self,eye:WorldPos,i:usize)->[[f32;4];2] {
        let c=self.centre(i);
        let child=if i==0 { c } else { self.centre(i-1)/2 };
        let d=child-c;
        let wrap=|x:i64|x.rem_euclid(SIDE as i64) as f32;
        [eye.relative(c,i).extend((PITCH*(1<<i) as f64) as f32).to_array(),
         [wrap(c.x),wrap(c.y),d.x as f32,d.y as f32]]
    }
}

// Four possible child offsets. The same diagonal survives a 2:1 collapse.
pub fn indices(hole:Option<(i64,i64)>)->Vec<u32> {
    let mut out=vec![];
    let row=(2*R+1) as u32;
    for z in -R..R { for x in -R..R {
        if hole.is_some_and(|(a,b)| (-R/2..R/2).contains(&(x-a)) && (-R/2..R/2).contains(&(z-b))) {continue}
        let v=(z+R) as u32 *row+(x+R) as u32;
        out.extend([v,v+row,v+row+1,v,v+row+1,v+1]);
    }}
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone)]
    struct Field;
    impl Surface for Field {
        fn material(&self)->&'static str {""}
        fn sample(&self,p:DVec2,d:f64)->Sample {
            Sample{height:p.x as f32,key:(p.y/d) as i64 as u32,..Default::default()}
        }
    }
    #[test] fn strips_match_a_cold_start() {
        let mut g=Grid::default();
        for (x,z) in [(-4,0),(-6,2),(156,2),(154,-6),(500,-500),(-4,0)] {
            let c=I64Vec2::new(x,z);
            let n=g.refill(&Field,c,PITCH);
            let mut fresh=Grid::default();
            assert_eq!(fresh.refill(&Field,c,PITCH),AREA);
            assert_eq!(g.data,fresh.data);
            if x==-6 { assert_eq!(n,SIDE*4-4); }
            assert_eq!(g.refill(&Field,c,PITCH),0);
        }
    }
    #[test] fn permanent_addresses_and_seams() {
        for m in [-400004.,-4.,4.,400004.] {
            let p=WorldPos::new(DVec3::new(m,1.,-m));
            assert_eq!(p.local.x,-4.);
            let q=p.moved(DVec3::X*0.0001);
            assert!((q.local.x-p.local.x-0.0001).abs()<1e-12);
            for i in 0..LEVELS-1 {
                let c=q.centre(i);
                let offset=c/2-q.centre(i+1);
                assert!(offset.min_element()>=0 && offset.max_element()<=1);
                for k in (-R..=R).step_by(2) {
                    let edge=c+I64Vec2::new(R,k);
                    assert_eq!(q.relative(edge,i),q.relative(edge/2,i+1));
                }
            }
        }
        for x in 0..2 {for z in 0..2 {
            assert_eq!(indices(Some((x,z))).len(),(R*R*18) as usize);
        }}
    }
    #[test]
    fn days_of_travel_keep_the_grain() {
        use crate::scenes::desert::Desert;
        let origin=WorldPos::new(DVec3::new(-400004.,-1.25,400004.));
        let mut p=origin;
        // 1.75 m/s in 30 Hz increments. Accumulate across both signs of zero.
        let dx=DVec3::X*(1.75/30.);
        for _ in 0..7_200_000 {p=p.moved(dx);}
        assert!((p.metres()-origin.metres()-DVec3::X*420000.).length()<1e-6);
        for _ in 0..7_200_000 {p=p.moved(-dx);}
        assert!((p.metres()-origin.metres()).length()<1e-6);
        let mut grid=Grid::default();
        let c=origin.centre(0);
        let d=Desert(97);
        grid.refill(&d,c,PITCH);
        let first=grid.data.clone();
        for delta in [-3,4,300,-301,0] {
            grid.refill(&d,c+I64Vec2::new(delta,-delta),PITCH);
        }
        assert_eq!(first,grid.data);
    }
}
