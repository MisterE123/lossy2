//! Public rooms and service routes grow on opposite sides of a supply main.
//! Local +z faces the forecourt. Adjacent wings meet at the ends of the tanks.
use super::*;
use std::f32::consts::{PI, FRAC_PI_2 as RIGHT};
pub mod campus;
use campus::{Campus,Wing,Way,mix,survey};
mod buildings;
mod lantern;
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
fn frame(s:&Campus,w:&Wing,origin:[i64;2])->F {
    let (x,z)=s.turn(w.centre(),if w.reverse {-s.depth} else {0.});
    F{o:vec3((s.x-origin[0]) as f32+x,0.,(s.z-origin[1]) as f32+z),
      q:Quat::from_rotation_y(((s.quarter+if w.reverse {2}else{0})%4) as f32*RIGHT)}
}
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Detail { Skyline, Facade, Inside }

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
/// Far clients can request a survey relative to a permanent integer origin.
/// The same frontages, glazing, roof profile and light positions are used at
/// each resolution. Only the full scene supplies walking surfaces.
pub fn landscape(seed:u32,origin:[i64;2],a:&Aabb,detail:Detail,out:&mut Plan){
    let centre=(a.lo+a.hi)*0.5;
    let sites:Vec<_>=survey(seed,origin[0]+centre.x.round() as i64,origin[1]+centre.z.round() as i64,((a.hi-centre).max_element().ceil() as i64)+46).collect();
    let mut b=Build{o:out,key:seed};
    b.parking(seed,origin,a,detail,&sites);
    for s in &sites{
        for (i,w) in s.wings.iter().enumerate(){
            let f=frame(s,w,origin);
            if !a.grow(74.).has(f.o){continue;}
            b.key=w.key;
            b.shell(s,w,i,f,detail);
            if s.lantern(w){b.lantern(s,w,f,detail)}
            if detail!=Detail::Inside {continue;}
            b.tanks(s,w,f);
            b.works(s,w,f);
            b.court(s,w,f);
            if i==0 {if let Some(way)=s.way {b.way(s,w,f,way)}}
        }
    }
}
fn closest(seed:u32)->Campus{
    survey(seed,0,0,520).min_by_key(|s|s.x*s.x+s.z*s.z).unwrap_or_else(||campus::site(seed,0,0))
}
impl Scene for Aquarium {
    fn id(&self)->&'static str {"aquarium"}
    fn title(&self)->&'static str {"The Night Aquarium"}
    fn shader(&self)->&'static str {"aquarium.wgsl"}
    fn span(&self)->Vec3 {vec3(112.,32.,112.)}
    fn env(&self)->Env {Env{solid:false,sky:vec3(0.001,0.0015,0.003),ambient:0.0014,fog_density:0.003,haze:vec3(0.002,0.0025,0.004),torch_power:12.,..Env::default()}}
    fn spawn(&self,seed:u32)->(Vec3,f32){
        let s=closest(seed);let w=&s.wings[0];let f=frame(&s,w,[0,0]);
        (f.at(0.,1.62,w.front+24.),f.yaw())
    }
    fn plan(&self,seed:u32,a:&Aabb,out:&mut Plan){landscape(seed,[0,0],a,Detail::Inside,out);horizon::distant(seed,[0,0],(a.lo+a.hi)*0.5,out)}
    fn ground(&self,m:u32,_:Vec3)->Ground {match m{
        TILE|PINK=>Ground::Tile,STEEL|PIPE|GRATE|FRAME=>Ground::Plate,WOOD=>Ground::Wood,
        CLOTH=>Ground::Cloth,RUBBER=>Ground::Rubber,SAND=>Ground::Gravel,ROCK|LIME=>Ground::Rock,_=>Ground::Concrete}}
    fn views(&self,seed:u32)->Vec<(String,Vec3,f32,f32)> {
        let mut views=vec![];
        let mut seen=std::collections::HashSet::new();
        let mut sites:Vec<_>=survey(seed,0,0,1250).collect();
        sites.sort_by_key(|s|s.x*s.x+s.z*s.z);
        for s in sites{
            for (i,w) in s.wings.iter().enumerate(){
                let f=frame(&s,w,[0,0]);
                let mut spot=|name:&str,x,y,z,yaw,pitch|if seen.insert(name.to_owned()){views.push((name.into(),f.at(x,y,z),f.yaw()+yaw,pitch))};
                spot("across-asphalt",0.,1.62,w.front+24.,0.,0.1);
                spot(if w.old {"old-wing"}else{"new-wing"},0.,1.62,4.,0.,0.1);
                spot("delivery",w.width*0.25,1.62,s.back()-5.,0.,0.);
                spot("upper-walk",w.width*0.5-3.,w.deck+1.62,2.,0.9,-0.38);
                spot("water-main",0.,1.62,-s.depth-5.96,RIGHT,0.);
                if w.theatre {spot("theatre",w.width*0.5-3.,1.62,14.,2.2,0.12)}
                else {spot("information",0.,1.62,w.front-2.,0.,0.1)}
                if i==0 {if let Some(way)=s.way{spot(&format!("{way:?}"),-w.width*0.5+1.,1.62,s.way_at(),RIGHT,0.)}}
            }
        }
        views
    }
}
