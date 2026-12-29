//! A continuous indoor fabric. Parking courts are holes in the roof.
//! All plan coordinates are local to integer-metre property addresses.
use super::*;
use std::f32::consts::{PI, FRAC_PI_2 as RIGHT};
pub mod campus;
use campus::{Campus,Wing,Way,P,Rect,pt,mix,survey};
mod buildings;
mod lantern;
mod additions;
mod circuits;
mod horizon;
pub mod water;
mod service;
mod parking;
mod ways;
#[cfg(test)] mod tests;

pub struct Aquarium;
const ASPHALT:u32=1;
const CONCRETE:u32=2;
const WALL:u32=3;
const ROCK:u32=4;
const SAND:u32=5;
const TILE:u32=6;
const STEEL:u32=7;
const PIPE:u32=8;
const LIT:u32=9;
const FRAME:u32=10;
const WOOD:u32=11;
const CLOTH:u32=12;
const GRATE:u32=13;
const ENAMEL:u32=14;
const PAPER:u32=15;
const STRIPE:u32=16;
const RUBBER:u32=17;
const PAINT:u32=18;
const BRONZE:u32=19;
const TANK:u32=20;
const AMBER:u32=21;
const BLUE:u32=22;
const PATCH:u32=23;
const MURAL:u32=24;
const GUIDE:u32=25;
const PINK:u32=26;
const RED:u32=27;
const LIME:u32=28;
const ROAD:u32=29;
const SCREEN:u32=30;
const BEACON:u32=31;
const GLAZE:u32=32;
const BRICK:u32=33;
const CERAMIC:u32=34;
const WHITE: Vec3=Vec3::new(1.,0.83,0.65);
const COLD: Vec3=Vec3::new(0.72,0.91,1.);

#[derive(Clone,Copy)]
struct F {o:Vec3,q:Quat}
impl F {
    fn at(self,x:f32,y:f32,z:f32)->Vec3 {self.o+self.q*vec3(x,y,z)}
    fn p(self,c:[f32;3])->Vec3 {self.o+self.q*Vec3::from(c)}
    fn sub(self,x:f32,y:f32,z:f32,yaw:f32)->F {F{o:self.at(x,y,z),q:self.q*Quat::from_rotation_y(yaw)}}
    fn yaw(self)->f32 {let d=self.q*Vec3::Z; d.x.atan2(d.z)}
}
impl F{
    fn line(self,a:P,b:P)->(F,f32){
        let e=b.sub(a);let c=a.add(b).mul(0.5);
        (self.sub(c.x,0.,c.z,(-e.z).atan2(e.x)),e.len())
    }
}
fn root(s:&Campus,origin:[i64;2])->F{
    F{o:vec3((s.x-origin[0]) as f32,0.,(s.z-origin[1]) as f32),q:Quat::IDENTITY}
}
fn frame(s:&Campus,w:&Wing,origin:[i64;2])->F{
    root(s,origin).sub(w.site.c.x,0.,w.site.c.z,w.axis as f32*RIGHT)
}
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Detail { Skyline, Facade, Inside }
impl Detail {
    /// Width on the ground subtended by the sample, in metres.
    pub fn at(footprint:f32)->Self {
        if footprint<0.073 {Self::Inside}
        else if footprint<0.68 {Self::Facade}
        else {Self::Skyline}
    }
}

struct Build<'a>{o:&'a mut Plan,key:u32}
impl Build<'_>{
    fn add(&mut self,p:Prim,m:u32){self.o.add(p.mat(m).seed(self.key));}
    // Full dimensions, in a local building frame.
    fn b(&mut self,f:F,c:[f32;3],size:[f32;3],m:u32){
        let h=Vec3::from(size)*0.5;
        if h.min_element()>0.0005 {self.add(Prim::cuboid(f.p(c),f.q,h,0.008f32.min(h.min_element()*0.55)),m)}
    }
    fn rod(&mut self,f:F,a:[f32;3],b:[f32;3],r:f32,m:u32){self.add(Prim::rod(f.p(a),f.p(b),r,r),m)}
    fn pipe(&mut self,f:F,a:[f32;3],b:[f32;3],r:f32,m:u32){self.add(Prim::pipe(f.p(a),f.p(b),r,0.,0.004),m)}
    fn lamp(&mut self,f:F,c:[f32;3],power:Vec3,reach:f32){
        let mut l=Light::point(f.p(c),0.21,power);l.reach=reach;self.o.lights.push(l)
    }
    fn strip(&mut self,f:F,c:[f32;3],w:f32,col:Vec3){
        self.b(f,c,[w+0.09,0.13,0.29],FRAME);
        self.b(f,[c[0],c[1]-0.075,c[2]],[w,0.05,0.22],LIT);
        self.lamp(f,[c[0],c[1]-0.21,c[2]],col*4.8,16.);
    }
    fn pane(&mut self,f:F,c:[f32;3],w:f32,h:f32,thick:f32,dirt:f32){
        self.o.panes.push(Pane{c:f.p(c),x:f.q*Vec3::X*w*0.5,y:f.q*Vec3::Y*h*0.5,kind:2.,glow:thick,dirt,tint:Vec3::ONE,murk:0.});
    }
    fn note(&mut self,f:F,c:[f32;3],title:&str,text:&str){
        self.o.notes.push(Note{pos:f.p(c),title:title.into(),text:text.into()})
    }
    fn rail(&mut self,f:F,a:[f32;3],b:[f32;3],m:u32){
        let d=Vec3::from(b)-Vec3::from(a);
        let count=(d.length()/1.85).ceil() as i32;
        for i in 0..=count {let p=f.p(a)+f.q*d*(i as f32/count.max(1) as f32);
            self.add(Prim::pipe(p,p+Vec3::Y*1.08,0.031,0.,0.002),m)}
        for y in [0.16,0.63,1.08]{let k=Vec3::Y*y;self.add(Prim::rod(f.p(a)+k,f.p(b)+k,0.032,0.032),m)}
    }
    fn bench(&mut self,f:F,x:f32,z:f32,len:f32){
        for side in [-1.,1.] {self.b(f,[x+side*(len*0.5-0.25),0.21,z],[0.1,0.42,0.51],FRAME)}
        for j in -1..=1 {self.b(f,[x,0.45,z+j as f32*0.185],[len,0.075,0.167],WOOD)}
    }
    fn sound(&mut self,f:F,c:[f32;3],kind:&'static str,gain:f32){
        self.o.sounds.push(Sound{pos:f.p(c),kind,gain,seed:self.key})
    }
}
/// Query a permanent address at the requested footprint. All distance
/// bands start from the same deeds and the same court boundary.
pub fn landscape(seed:u32,origin:[i64;2],a:&Aabb,detail:Detail,out:&mut Plan){
    let mid=(a.hi+a.lo)*0.5;
    let radius=(a.hi-mid).max_element().ceil() as i64;
    let mut b=Build{o:out,key:seed};
    for mut s in survey(seed,origin[0]+mid.x.round() as i64,origin[1]+mid.z.round() as i64,radius+14){
        let g=root(&s,origin);
        b.key=s.key;
        let near=|p:P,r:f32| {
            let c=g.at(p.x,0.,p.z);
            (c.x-mid.x).abs().max((c.z-mid.z).abs())<=radius as f32+r+7.
        };
        if detail==Detail::Skyline{
            b.skin(&s,g,false);
            b.parking(&s,g,a,detail);
            continue
        }
        s.develop();
        b.skin(&s,g,true);
        b.parking(&s,g,a,detail);
        for (p,q) in campus::edges(&s.hull){
            let (wall,len)=g.line(p,q);
            if len<6. || !near(p.add(q).mul(0.5),len/2.){continue}
            // Both freeholders leave a door at the common midpoint.
            let h=s.history.roof;
            let at=wall.sub(0.,0.,0.13,0.);
            b.wall(at,-len/2.,len/2.,h,&[(0.,3.95,3.35)],if s.history.age>0.55{BRICK}else{WALL});
            b.strip(at,[0.,3.22,0.29],1.7,WHITE*1.7);
            if detail==Detail::Inside{
                let count=(len/12.).ceil() as i32;
                for i in 0..count{
                    let x=len*((i as f32+0.5)/count as f32-0.5);
                    if x.abs()<3.{continue}
                    b.b(at,[x,1.46,0.17],[3.5,2.35,0.13],if s.history.wear<0.6{MURAL}else{PAINT});
                    b.strip(at,[x,2.92,0.46],1.45,WHITE);
                }
            }
        }
        if detail==Detail::Inside{
            for r in s.ribs(){
                let (f,len)=g.line(r.a,r.b);
                if near(r.a.add(r.b).mul(0.5),len/2.){b.fabric(&s,f,len,r.retained)}
            }
        }
        for w in &s.wings{
            if !near(w.site.c,w.site.u.max(w.site.v)+2.){continue}
            b.key=w.key;
            b.house(&s,w,frame(&s,w,origin),detail);
        }
    }
}
fn closest(seed:u32)->Campus{
    let mut range=400; let mut s=loop{if let Some(s)=survey(seed,0,0,range).into_iter().filter(|s|!s.yard.is_empty()).min_by_key(|s|s.x*s.x+s.z*s.z){break s}range*=2;};
    s.develop();s
}
fn entrance(s:&Campus)->(Vec3,f32){
    let (a,b)=s.fronts().into_iter().max_by(|(a,b),(c,d)|a.sub(*b).len().total_cmp(&c.sub(*d).len())).unwrap();
    let (f,len)=root(s,[0,0]).line(a,b);
    let n=(len/27.).ceil();
    (f.at(-len*0.5+len*(0.5+(n*0.5).floor())/n,1.62,8.),f.yaw())
}
impl Scene for Aquarium {
    fn id(&self)->&'static str {"aquarium"}
    fn title(&self)->&'static str {"The Night Aquarium"}
    fn shader(&self)->&'static str {"aquarium.wgsl"}
    fn span(&self)->Vec3 {vec3(112.,32.,112.)}
    fn env(&self)->Env {Env{solid:false,sky:vec3(0.001,0.0015,0.003),ambient:0.0014,fog_density:0.003,haze:vec3(0.002,0.0025,0.004),torch_power:12.,..Env::default()}}
    fn spawn(&self,seed:u32)->(Vec3,f32){
        entrance(&closest(seed))
    }
    fn plan(&self,seed:u32,a:&Aabb,out:&mut Plan){landscape(seed,[0,0],a,Detail::at(0.),out);horizon::distant(seed,[0,0],(a.lo+a.hi)*0.5,out)}
    fn ground(&self,m:u32,_:Vec3)->Ground {match m{
        TILE|PINK|GLAZE=>Ground::Tile,STEEL|PIPE|GRATE|FRAME=>Ground::Plate,WOOD=>Ground::Wood,
        CLOTH=>Ground::Cloth,RUBBER=>Ground::Rubber,SAND=>Ground::Gravel,ROCK|LIME=>Ground::Rock,_=>Ground::Concrete}}
    fn views(&self,seed:u32)->Vec<(String,Vec3,f32,f32)> {
        let mut result=vec![];
        let (p,y)=entrance(&closest(seed));
        result.push(("forecourt".into(),p,y,0.07));
        let mut seen=std::collections::HashSet::new();
        for mut s in survey(seed,0,0,480){
            s.develop();
            for w in &s.wings{
                let f=frame(&s,w,[0,0]);
                let name=if let Some(way)=w.way{format!("{way:?}")}
                    else if w.slide{"Complex".into()}else if w.bank(){"windows".into()}
                    else if w.lagoon(){"bath".into()}else if w.works(){"filters".into()}
                    else if w.stage(){"auditorium".into()}else if w.radius>0.{"column".into()}else{"gallery".into()};
                if seen.insert(name.clone()){
                    result.push((name,f.at(0.,1.62-w.cut,w.front-2.),f.yaw(),0.07));
                }
            }
        }
        result
    }
}
// A uniform draw from the ground plan, including the large open courts.
// The body rejects tickets inside solids and records each rejection.
pub(super) fn draw_start(seed:u32,k:u32)->Vec3{
    let mut r=Rng::new(&[seed,k,0x94cd]);
    vec3(r.range(-800.,800.),0.,r.range(-800.,800.))
}
