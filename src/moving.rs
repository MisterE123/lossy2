//! Hinge declarations are immutable. Only the running world owns angles.
//! A leaf and both handles share one local coordinate frame, also used by
//! the live depth, colour and hand-lamp shadow passes.
use crate::plan::*;
use glam::{vec3,vec4,Vec3,Quat};
use std::collections::BTreeMap;
pub const LEAF:u32=0x444f4f52;

#[derive(Clone,Copy,Debug)]
pub struct Hinge {
    pub key:u64, pub pivot:Vec3, pub yaw:f32, pub width:f32, pub height:f32, pub style:u8, pub paint:u8,
    /// hinged on the right as seen from the side it swings to
    pub right:bool,
}
/// The knuckle stands this far proud of the face it is screwed to.
pub const PROUD:f32=0.012;
impl Hinge {
    pub fn side(self)->f32{if self.right{-1.}else{1.}}
    fn pose(self,angle:f32)->Quat{Quat::from_rotation_y(self.yaw-self.side()*angle)}
    /// into leaf coordinates, x running from the hinge
    fn local(self,angle:f32,at:Vec3)->Vec3{
        let a=self.pose(angle).conjugate()*(at-self.pivot);
        vec3(a.x*self.side(),a.y,a.z)
    }
    pub fn point(self,angle:f32,x:f32,y:f32,z:f32)->Vec3{self.pivot+self.pose(angle)*vec3(x*self.side(),y,z)}
    /// middle of the leaf's thickness, behind the knuckle
    pub fn middle(self)->f32{-crate::doors::thickness(self.style)*0.5-PROUD}
    fn distance(self,angle:f32,p:Vec3)->f32{
        let a=self.local(angle,p);
        let z=self.middle();
        let half=vec3(self.width*0.5,self.height*0.5,crate::doors::thickness(self.style)*0.5+0.02);
        let d=(a-vec3(half.x,half.y,z)).abs()-half;
        let handle=(a-vec3(self.width-0.10,0.99,z)).abs()-vec3(0.10,0.05,half.z+0.06);
        let sd=|v:Vec3| v.max(Vec3::ZERO).length()+v.max_element().min(0.);
        sd(d).min(sd(handle))
    }
    /// one live box for every part of the leaf
    pub fn draw(self,angle:f32)->impl Iterator<Item=Alive>{
        let s=self.side();
        let a=self.yaw-s*angle;
        let z=self.middle();
        crate::doors::leaf(self.style,self.width,self.height).into_iter().enumerate().map(move |(i,p)|{
            let roll=((s*p.roll*1000.).round() as i32+4000) as u32;
            Alive{pos:self.pivot,kind:LEAF,size:vec3(3.3,p.c.z+z,3.3),count:6,color:p.h,
                seed:p.mat | (self.paint as u32)<<4 | roll<<8 | ((self.key as u32).wrapping_add(i as u32*7919)&0xfff)<<20,
                par:vec4(a,s*p.c.x,p.c.y,1000.)}
        })
    }
}
const OPEN:f32=std::f32::consts::FRAC_PI_2;
#[derive(Clone,Copy)]
struct Motion{angle:f32,goal:f32,speed:f32}
impl Default for Motion{fn default()->Self{Self{angle:OPEN,goal:OPEN,speed:0.}}}

#[derive(Default)]
pub struct Mechanisms{
    states:BTreeMap<u64,Motion>, remainder:f32,
    near:Vec<(Hinge,f32)>,
}
impl Mechanisms {
    pub fn use_handle(&mut self,plan:&Plan,eye:Vec3,look:Vec3)->Option<Vec3>{
        let (_,h,p)=plan.things.iter().filter_map(|&h|{
            if h.pivot.distance_squared(eye)>16.{return None}
            let angle=self.angle(h);
            let q=h.local(angle,eye);
            let p=h.point(angle,h.width-0.10,0.99,h.middle()+0.13*(q.z-h.middle()).signum());
            let d=p.distance_squared(eye);
            if d>=2.65 || (p-eye).dot(look)< -0.12 {return None}
            // The permanent field still owns the doorpost and the wall.
            // Never reach the release in the next room through a partition.
            let low=p.min(eye)-0.18;
            let high=p.max(eye)+0.18;
            let local:Vec<_>=plan.prims.iter().filter(|a|a.lo.cmple(high).all() && a.hi.cmpge(low).all()).copied().collect();
            let steps=(d.sqrt()/0.052).ceil() as usize;
            if (1..steps).any(|i|crate::sdf::map(&local,true,eye.lerp(p,i as f32/steps as f32)).0<0.018) {return None}
            Some((d,h,p))
        }).min_by(|a,b|a.0.total_cmp(&b.0))?;
        let m=self.states.entry(h.key).or_default();
        m.goal=if m.goal>0. {0.}else{OPEN};
        Some(p)
    }
    fn angle(&self,h:Hinge)->f32{self.states.get(&h.key).copied().unwrap_or_default().angle}
    pub fn draw(&self,h:Hinge)->impl Iterator<Item=Alive>{h.draw(self.angle(h))}
    // The handle changes the goal before the first tick moves the leaf.
    pub fn shut(&self,h:Hinge)->bool{
        self.states.get(&h.key).is_some_and(|m|m.goal==0. && m.angle==0. && m.speed==0.)
    }
    pub fn tick(&mut self,plan:&Plan,feet:Vec3,high:f32,dt:f32){
        self.near.clear();
        self.remainder+=dt.min(0.1);
        const STEP:f32=1./120.;
        let ticks=(self.remainder/STEP) as usize;
        self.remainder-=ticks as f32*STEP;
        for &h in &plan.things {
            if h.pivot.distance_squared(feet)>100. && !self.states.contains_key(&h.key){continue}
            if let Some(m)=self.states.get_mut(&h.key) {
                for _ in 0..ticks {
                    let rem=m.goal-m.angle;
                    if rem.abs()<0.0001 {m.speed=0.;break}
                    m.speed=(m.speed+(48.*rem-11.*m.speed)*STEP).clamp(-2.2,2.2);
                    let next=(m.angle+m.speed*STEP).clamp(0.,OPEN);
                    // Every point moves at most width*da. Include the entire
                    // arc in the margin, and test the full standing column.
                    let margin=0.295+(next-m.angle).abs()*(h.width+0.14);
                    let blocked=(0..=8).any(|i|h.distance(next,feet+Vec3::Y*(0.17+high*i as f32/8.))<margin);
                    if blocked {m.speed=0.;break}
                    m.angle=next;
                }
            }
            if h.pivot.distance_squared(feet)<25.{self.near.push((h,self.angle(h)))}
        }
    }
    pub fn distance(&self,p:Vec3)->f32{
        self.near.iter().fold(f32::INFINITY,|d,&(h,a)|d.min(h.distance(a,p)))
    }
}

