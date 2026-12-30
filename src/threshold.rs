//! A planner owns a rectangular excavation and the lining in it.
//! Primitives are relative to the lip. Never subtract two world-space floats.
use crate::{far::{Plan,Surface},plan::{Prim,Kind}};
use glam::{Vec3,DVec3,Quat,vec3};
#[derive(Clone)]
pub struct Work {
    pub lip:DVec3,
    pub half_width:f32, pub run:f32, pub drop:f32, pub length:f32,
    pub parts:Vec<Prim>,
}
impl Work {
    pub fn ramp(lip:DVec3,half_width:f32,run:f32,drop:f32,length:f32)->Self {
        let mut parts=vec![];
        let w=half_width;
        let end=run+length;
        let mut block=|c,h,rotation,m|parts.push(Prim::cuboid(c,rotation,h,0.008).mat(m));
        let flat=Quat::IDENTITY;
        let pitch=Quat::from_rotation_x(-drop.atan2(run));
        let half=run.hypot(drop)*0.5;
        let mid=vec3(0.,-drop*0.5,-run*0.5);
        block(mid-pitch*Vec3::Y*0.16,vec3(w+0.07,0.16,half+0.05),pitch,1);
        block(vec3(0.,-drop-0.15,-run-length*0.5),vec3(w+0.08,0.15,length*0.5+0.1),flat,1);
        for sign in [-1.,1.] {
            let x=sign*(w+0.135);
            block(vec3(x,-drop*0.5,-run*0.5),vec3(0.145,drop*0.5+0.09,run*0.5+0.1),flat,2);
            block(vec3(x,-drop*0.5-0.18,-run-length*0.5),vec3(0.145,drop*0.5-0.10,length*0.5+0.03),flat,2);
            block(vec3(x,0.075,-run*0.5),vec3(0.175,0.054,run*0.5+0.1),flat,1);
        }
        block(vec3(0.,-0.46,-run-length*0.5),vec3(w+0.17,0.17,length*0.5),flat,2);
        block(vec3(0.,-0.26,-run-0.13),vec3(w+0.2,0.36,0.14),flat,1);
        block(vec3(0.,-drop*0.5-0.17,-end),vec3(w+0.1,drop*0.5-0.1,0.18),flat,2);
        for k in 1..=(length/4.) as usize {
            let z=-run-k as f32*4.+0.6;
            block(vec3(0.,-0.74,z),vec3(w,0.12,0.13),flat,2);
            for s in [-1.,1.] {
                block(vec3(s*(w-0.055),-drop*0.5-0.2,z),vec3(0.06,drop*0.5-0.18,0.13),flat,2);
            }
        }
        for s in [-1.,1.] {
            let base=|t:f32|vec3(s*(w-0.16),-drop*t,-run*t);
            let up=Vec3::Y*0.93;
            parts.push(Prim::rod(base(0.)+up,base(1.)+up,0.037,0.037).mat(3));
            for i in 0..=4 {
                let p=base(i as f32/4.);
                parts.push(Prim::rod(p,p+up,0.029,0.029).mat(3));
            }
        }
        Self{lip,half_width:w,run,drop,length,parts}
    }
    pub fn foot(&self,t:f64)->DVec3 {
        self.lip-DVec3::new(0.,self.drop as f64*(t/self.run as f64).clamp(0.,1.),t)
    }
    pub fn near(&self,p:DVec3,r:f32)->bool {
        let q=(p-self.lip).as_vec3();
        q.x.abs()<=self.half_width+r && q.z<=r && q.z>=-self.run-self.length-r && q.y<=r && q.y>=-self.drop-r
    }
    /// Is the ground cut away here for the stair? Nothing is strewn on air.
    pub fn opens(&self,x:f64,z:f64,r:f32)->bool {
        let (x,z)=((x-self.lip.x) as f32,(z-self.lip.z) as f32);
        x.abs()<self.half_width+0.05+r && z<r && z> -self.run-0.05-r
    }
    pub fn publish(&self,out:&mut crate::plan::Plan) {
        for &p in &self.parts {
            let mut q=p;
            q.pos+=self.lip.as_vec3();
            out.add(q.fit());
        }
    }
}
/// Where a plan has open land above it, the air over the land is part of the
/// plan too. Without this the sky of a place that begins as rock is rock.
/// Columns of air stand on the land, each a little under its lowest point, so
/// that the land itself always lies in front of the floor they leave. Over a
/// covered passage they never reach down into its roof.
pub fn open_sky(out:&mut crate::plan::Plan,land:&impl Surface,area:&crate::plan::Aabb,works:&[Work]) {
    const CELL:f32=8.;
    let x0=(area.lo.x/CELL).floor() as i32-1;
    let x1=(area.hi.x/CELL).ceil() as i32+1;
    let z0=(area.lo.z/CELL).floor() as i32-1;
    let z1=(area.hi.z/CELL).ceil() as i32+1;
    let mut sky=vec![];
    for i in x0..x1 {for k in z0..z1 {
        let mut lo=glam::vec2(i as f32,k as f32)*CELL;
        let mut hi=lo+CELL;
        let mut floor=f32::MAX;
        for a in 0..5 {for b in 0..5 {
            let p=lo+glam::vec2(a as f32,b as f32)*(CELL/4.);
            floor=floor.min(land.floor(glam::dvec2(p.x as f64,p.y as f64)) as f32);
        }}
        floor-=0.08;
        for w in works {
            let p=w.lip.as_vec3();
            let w_=w.half_width+0.6;
            if hi.x>p.x-w_ && lo.x<p.x+w_ && hi.y>p.z-w.run-w.length && lo.y<p.z-w.run {floor=floor.max(p.y-0.4);}
            if hi.x>p.x-w_ && lo.x<p.x+w_ && hi.y>p.z-w.run && lo.y<p.z {floor=floor.min(p.y-0.1);}
        }
        // The rim of the window goes on far beyond it: a wall there would
        // never be drawn.
        if i==x0 {lo.x-=200.} if i==x1-1 {hi.x+=200.}
        if k==z0 {lo.y-=200.} if k==z1-1 {hi.y+=200.}
        let c=(lo+hi)*0.5;
        // Well over its neighbours: two that barely touch leave a zero in the
        // field between them, and splats grow on it.
        let h=(hi-lo)*0.5+1.;
        sky.push(Prim::cuboid(vec3(c.x,floor+30.,c.y),Quat::IDENTITY,vec3(h.x,30.,h.y),0.004).mat(1).carve().fit());
    }}
    // A large room that stands higher than the land is a building there: its
    // walls and roof stand in the air, and the room is cut into them after.
    let mut stands=vec![];
    for p in out.prims.iter().filter(|p|p.op==crate::plan::Op::Carve as u32) {
        let (lo,hi)=(p.lo,p.hi);
        if hi.x-lo.x<3. || hi.z-lo.z<3. {continue;}
        let c=(lo+hi)*0.5;
        let ground=land.floor(glam::dvec2(c.x as f64,c.z as f64)) as f32;
        if hi.y<ground+0.25 || lo.y>ground {continue;}
        if works.iter().any(|w|{let l=w.lip.as_vec3(); (c.x-l.x).abs()<w.half_width+1. && c.z<l.z && c.z>l.z-w.run-w.length}) {continue;}
        let bottom=ground-1.;
        let half=vec3((hi.x-lo.x)*0.5+0.35,(hi.y+0.35-bottom)*0.5,(hi.z-lo.z)*0.5+0.35);
        stands.push(Prim::cuboid(vec3(c.x,bottom+half.y,c.z),Quat::IDENTITY,half,0.02).mat(works.first().and_then(|w|w.parts.first()).map_or(1,|p|p.mat)).fit());
    }
    // First of all: what is built afterwards stands in this air.
    sky.append(&mut stands);
    out.prims.splice(0..0,sky);
}
fn box_sd(q:Vec3,h:Vec3)->f32 {
    let d=q.abs()-h;
    d.max_element().min(0.)+d.max(Vec3::ZERO).length()
}
impl Plan {
    pub fn support(&self,land:&impl Surface,ground:&mut crate::ground::Ground,need:&crate::ground::Need) {
        let lo=if ground.sure_of(need).is_none() {crate::ground::corner(need.mid())}
            else if let Some(q)=ground.due().first() {*q} else {return};
        ground.asked(lo);
        ground.came(Some(self.feel(land,lo)));
    }
    /// Use the ordinary 125 mm body lattice, evaluating the terrain just
    /// once per column. The cut continues under the roof as an air volume.
    pub fn feel(&self,land:&impl Surface,lo:Vec3)->Vec<f32> {
        let step=crate::ground::STEP;
        let mut field=vec![0.;32768];
        for z in 0..32 {for x in 0..32 {
            let at=glam::dvec2(lo.x as f64+x as f64*step as f64,lo.z as f64+z as f64*step as f64);
            let y=land.floor(at) as f32;
            for i in 0..32 {field[z*1024+i*32+x]=lo.y+i as f32*step-y;}
        }}
        let mid=lo.as_dvec3()+1.9375;
        let mut solids=vec![];
        let mut voids=vec![];
        for w in self.works.iter().filter(|w|w.near(mid,3.)) {
            let a=(w.lip-lo.as_dvec3()).as_vec3();
            let end=w.run+w.length;
            voids.push((a,w.half_width+0.075,w.run,w.drop+0.12,end));
            for p in &w.parts {
                let c=a+p.pos;
                if (c-1.9375).length()>3.5+p.size.length(){continue;}
                solids.push((c,p.size,Quat::from_array(p.rot.to_array()).inverse(),p.kind==Kind::Capsule as u32));
            }
        }
        for b in self.bodies.iter().filter(|b|b.centre.distance(mid)<b.half.length() as f64+3.5) {
            solids.push(((b.centre-lo.as_dvec3()).as_vec3(),b.half,Quat::from_rotation_y(-b.yaw),false));
        }
        for (lip,width,run,depth,end) in voids {
            for (i,d) in field.iter_mut().enumerate(){
                let p=vec3((i%32) as f32,((i/32)%32) as f32,(i/1024) as f32)*step-lip;
                // One continuous cavity. Two boxes just touching at the
                // lintel would leave a zero in the distance field there.
                let roof=(p.z+run).max(-0.44-p.y);
                let inside=(width-p.x.abs()).min(-p.z).min(end+p.z).min(p.y+depth).min(roof);
                *d=d.max(inside);
            }
        }
        // Only visit the small part of a block a wall can influence.
        for (c,h,rot,rod) in solids {
            let m=glam::Mat3::from_quat(rot.inverse());
            let extent=m.x_axis.abs()*h.x+m.y_axis.abs()*h.y+m.z_axis.abs()*h.z+0.52;
            let a=((c-extent)/step).floor().clamp(Vec3::ZERO,Vec3::splat(32.)).as_uvec3();
            let b=((c+extent)/step).ceil().clamp(Vec3::ZERO,Vec3::splat(32.)).as_uvec3();
            for z in a.z..b.z {for y in a.y..b.y {for x in a.x..b.x {
                let mut q=rot*(vec3(x as f32,y as f32,z as f32)*step-c);
                let v=if rod {q.y-=q.y.clamp(-h.y,h.y);q.length()-h.x} else {box_sd(q,h)};
                let d=&mut field[(z*1024+y*32+x) as usize];
                *d=d.min(v);
            }}}
        }
        field
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ground::{Ground,Need},scenes::desert::Desert};
    #[test]
    fn open_at_the_lintel_but_solid_above_the_roof() {
        let land=Desert(66683);
        let plan=land.plan();
        let w=&plan.works[0];
        for t in [7.95,8.35,8.4,8.5,9.1,18.,26.] {
            let feet=w.foot(t).as_vec3();
            let need=Need::of(feet,Vec3::Y);
            let mut ground=Ground::default();
            plan.support(&land,&mut ground,&need);
            let f=ground.sure_of(&need).unwrap();
            assert!(f.at(feet+Vec3::Y)>0.5,"air at {t}");
            assert!(f.at(feet-Vec3::Y*0.12)<0.,"floor at {t}");
        }
        let surface=w.lip.as_vec3()-Vec3::Z*16.;
        let mut ground=Ground::default();
        let n=Need::of(surface,Vec3::Y);
        plan.support(&land,&mut ground,&n);
        let f=ground.sure_of(&n).unwrap();
        assert!(f.at(surface-Vec3::Y*0.2)<0.);
        assert!(f.at(surface+Vec3::Y*0.3)>0.);
    }
}
/// The ground for a body where both are: at the surface the land's own, with
/// what is cut into it. Deeper down, whatever either of the two leaves open.
pub fn join(plan:&Plan,land:&impl Surface,lo:Vec3,mut near:Vec<f32>)->Vec<f32> {
    let mid=lo.as_dvec3()+2.;
    if mid.y+2.<land.floor(glam::dvec2(mid.x,mid.z))-8. {return near;}
    let open=plan.feel(land,lo);
    let step=crate::ground::STEP;
    for z in 0..32 {for x in 0..32 {
        let h=land.floor(glam::dvec2(lo.x as f64+x as f64*step as f64,lo.z as f64+z as f64*step as f64)) as f32;
        for y in 0..32 {
            let i=z*1024+y*32+x;
            near[i]=if lo.y+y as f32*step-h > -1.2 {open[i]} else {near[i].max(open[i])};
        }
    }}
    near
}
