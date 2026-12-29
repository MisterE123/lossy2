//! Upright balance. The support point moves on the floor independently of the
//! contact impulses. Increasing confinement transfers its weight to the solver.
use super::*;

#[derive(Default)]
pub struct Guide {
    pub foot: Vec3,
    pub speed: Vec3,
    pub weight: f32,
    pub eye: Vec3,
    pub roll: f32,
    floor: f32,
    lift: f32,
    bob: Vec3,
    stalled: f32,
    fold: f32,
    blocked: bool,
    travel: Vec3,
    around: f32,
}

const STEP: f32 = 0.45;
const RADIUS: f32 = 0.175;
const UP: Vec3 = Vec3::Y;

// Trace from above a possible riser. Edges approached nearly tangentially
// must not become floors. A second ray across the toe bridges narrow slots.
fn floor(r: &dyn Rock, p: Vec3) -> Option<f32> {
    let a=p+UP*(STEP+0.012);
    let t=rock::fall(r,a,-UP,STEP*2.+0.025)?;
    let hit=a-UP*t;
    if hit.y>p.y+STEP+0.005 || r.grad(hit).y<0.32 {return None}
    Some(hit.y)
}

// Overlapping spheres from knee to crown. Resolve only in the tangent plane:
// the floor owns height. A thin bar can never pass between successive probes.
fn slide(r:&dyn Rock, from:Vec3, step:Vec3, radius:f32)->Vec3 {
    let mut p=from+step;
    for _ in 0..4 {
        let mut depth=0.;
        let mut axis=Vec3::ZERO;
        for y in [0.63,0.78,0.93,1.08,1.23,1.38,1.53,1.63] {
            let at=p+UP*y;
            let gap=r.at(at);
            let push=if y>1.55 {0.11} else {radius};
            if push-gap<=depth {continue}
            let n=r.grad(at);
            if n.y.abs()>0.84 {continue}
            axis=level(n).normalize_or_zero();
            depth=push-gap;
        }
        if depth<0.0002 {break}
        // Starting alongside a wall must never prevent moving away from it.
        let inward=-(p-from).dot(axis);
        let amount=depth.min(inward.max(0.)+0.003);
        if amount<=0. {break}
        p+=axis*amount;
    }
    p
}

// The centre can be over air while either foot still has a tread.
// Prefer the nearest support and never search beyond one stride.
fn support(r:&dyn Rock,p:Vec3,dir:Vec3)->Option<f32> {
    let u=dir.normalize_or(Vec3::Z);
    let v=u.cross(UP);
    if let Some(y)=floor(r,p) {return Some(y)}
    for offset in [u*0.12,-u*0.12,v*0.14,-v*0.14,u*0.24,-u*0.24,v*0.24,-v*0.24] {
        if let Some(y)=floor(r,p+offset) {return Some(y)}
    }
    None
}

impl Guide {
    pub fn reset(&mut self, p:Vec3, eye:Vec3, v:Vec3) {
        *self=Self {foot:p,eye,floor:p.y,speed:level(v),..Default::default()};
    }
    pub fn shift(&mut self, by:Vec3) {
        self.foot+=by;
        self.eye+=by;
        self.floor+=by.y;
    }
    fn advance(&mut self, f:&Figure, r:&dyn Rock, w:&Will) {
        let pelvis=f.body.cores[PELVIS].x;
        let mid=pelvis.lerp(f.body.cores[CHEST].x,0.4);
        let actual=vec3(mid.x,f.feel.ground,mid.z);
        let go=level(w.go).clamp_length_max(1.);
        let dir=go.normalize_or_zero();
        let v=go*(2.+2.5*w.effort);
        // Heading is an input, not the facing of the last planted foot.
        let speed=self.speed.length();
        let rate=if v.length()<speed {22.} else {15.};
        self.speed=dir.normalize_or(self.speed.normalize_or_zero())*
            (speed+(v.length()-speed).clamp(-rate*TICK,rate*TICK));
        let low=w.low.min(f.feel.room-0.14);
        let mut room=((low-1.06)/0.49).clamp(0.,1.);
        if f.swim || f.climb || f.jump.is_some() || f.limp>0. || w.up>0.5 ||
            f.stance!=Stance::Upright || w.side.abs()>0.5 { room=0.; }
        if self.weight==0. {
            self.foot=actual;
            self.speed=level(f.body.middle().1).clamp_length_max(4.5);
            if f.fall || f.air>0.02 {room=0.;}
        }
        if room>0. {
            let step=self.speed*TICK;
            let radius=RADIUS-0.025*(self.fold*5.).min(1.);
            let mut p=slide(r,self.foot,step,radius);
            // Head-on contact with a narrow post has no preferred tangent.
            // Choose the side with space beyond it, then keep that side
            // until the normal starts to turn. Never cross a blocked chord.
            let right=dir.cross(UP);
            if self.blocked && self.stalled>0.10 && self.around==0. {
                let gap=|side:f32| {
                    let q=self.foot+dir*0.24+right*side*0.31;
                    [0.64,0.92,1.20,1.48].into_iter().map(|y|r.at(q+UP*y)).fold(1.,f32::min)
                };
                let (l,h)=(gap(-1.),gap(1.));
                if l.max(h)>radius {self.around=if l>h {-1.}else{1.};}
            }
            if self.around!=0. && (p-self.foot).dot(dir)<step.length()*0.5 {
                p=slide(r,self.foot,(step+right*self.around*step.length())*0.707,radius);
            } else {self.around=0.;}
            let ground=support(r,p,dir);
            if let Some(y)=ground {
                p.y=y;
                // Check the head on the upper tread too. Never push the
                // upright envelope through a low ceiling.
                let roof=r.at(p+UP*1.63);
                if roof<0.105 && r.grad(p+UP*1.63).y< -0.55 {
                    room*=((roof+0.08)/0.185).clamp(0.,1.);
                }
                let travel=level(p-self.foot);
                self.travel=travel/TICK;
                self.blocked=step.length()>0.003 && travel.dot(dir)<step.length()*0.18;
                if self.blocked {
                    self.stalled+=TICK;
                    let ahead=self.foot+dir*0.32;
                    if self.stalled>=0.5 && floor(r,ahead).is_some() &&
                        [0.65,0.95,1.25,1.55].iter().all(|y|r.at(ahead+UP* *y)>radius) {
                        self.fold=0.45;
                    }
                } else {self.stalled=0.;}
                self.foot=p;
            } else {
                // No support. Retain horizontal momentum at the edge.
                room=0.;
                self.blocked=true;
            }
        }
        self.fold=(self.fold-TICK).max(0.);
        self.weight+=(room-self.weight).clamp(-TICK*9.,TICK*12.);
        if self.weight<1. {
            self.foot=actual.lerp(self.foot,self.weight);
        }
    }

    fn carry(&mut self, f:&mut Figure, w:&Will) {
        let a=self.weight;
        let z=&f.sizes;
        let hip=f.body.cores[PELVIS].x;
        let mid=hip.lerp(f.body.cores[CHEST].x,0.4);
        let horizontal=level(self.foot-mid);
        // Preserve bent knees and vertical gait. A guardrail cannot take
        // ownership of the hips via a trapped hand, heel or bag.
        let height=self.foot.y+z.hip+z.core_up(PELVIS);
        let dy=(height-hip.y).clamp(-0.035,0.035);
        let by=(horizontal+UP*dy*0.4)*a;
        let velocity=level(self.travel-f.body.middle().1)*a;
        for c in &mut f.body.cores { c.x+=by; c.v+=velocity; }
        for n in &mut f.body.nodes { n.x+=by; n.v+=velocity; }
        if a>0. {
            f.feel.ground+=(self.foot.y-f.feel.ground)*a;
            f.speed=f.speed.lerp(self.speed,a);
            if a>0.8 {
                f.air=0.; f.fall=false;
                f.tight.held=0.;
                f.report.stuck=0.;
            }
            for k in 0..4 {
                let l=f.limbs[k];
                let caught=Figure::skins_of(&l).iter().any(|&i| {
                    let s=&f.body.skins[i];
                    s.near && s.n.y<0.52 && s.n.dot(self.speed)< -0.1
                });
                if caught || self.fold>0. {
                    f.limbs[k].state=gait::State::Free;
                    f.limbs[k].plant=[None;2];
                    f.limbs[k].t=0.;
                    f.tight.bump[k]=1.;
                }
            }
        }
        // A critically damped vertical follower turns individual treads into
        // one continuous ramp. Only a small, band-limited head residual enters.
        let omega=14.;
        self.lift+=((self.foot.y-self.floor)*omega*omega-2.*omega*self.lift)*TICK;
        self.floor+=self.lift*TICK;
        if a==0. {self.floor=self.foot.y;self.lift=0.;}
        let head=&f.body.cores[HEAD];
        let residual=head.at(z.eye_in())-(self.foot+UP*z.eye);
        let limit=vec3(0.006,0.012,0.006)*(1.+w.effort);
        self.bob+=(residual*0.12-self.bob)*TICK*6.;
        self.bob=self.bob.clamp(-limit,limit);
        self.eye=vec3(self.foot.x,self.floor+z.eye,self.foot.z)+self.bob;
        let roll=(head.q*UP).dot(facing(w.yaw).cross(UP));
        let max=0.5f32.to_radians()*(1.+w.effort);
        self.roll+=((-roll*0.12).clamp(-max,max)-self.roll)*TICK*6.;
    }
}

impl Figure {
    pub fn walk(&mut self,g:&mut Guide,rock:&dyn Rock,water:&dyn Water,w:&Will,dt:f32) {
        self.report.touches.clear(); self.report.paddles.clear();
        self.report.work=0.; self.report.impact=0.; self.report.asked=0;
        self.left+=dt.clamp(0.,0.1);
        while self.left>=TICK-1e-6 {
            self.left=(self.left-TICK).max(0.);
            g.advance(self,rock,w);
            self.leading=g.weight>0.5 && g.stalled<0.25;
            self.tick(rock,water,w);
            g.carry(self,w);
            self.ticks_on_path(g);
        }
        self.show(self.left/TICK);
        self.feet=self.feet.lerp(g.foot,g.weight);
        self.vel=self.vel.lerp(g.travel,g.weight);
    }
    fn ticks_on_path(&mut self,g:&Guide) {
        if g.weight>0. {
            for s in &mut self.body.skins {
                if s.near && s.n.y<0.5 && s.n.dot(g.speed)<0. {
                    s.held=false; s.bumps=true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pace_and_balance() {
        for hz in [10,30,60] {
            for effort in [0.,1.] {
                let mut f=Figure::new(DEFAULT,&crate::kit::Kit::start().load(),Vec3::ZERO,0.,1.62);
                let mut g=Guide::default();
                let flat=|p:Vec3|p.y;
                let mut w=Will{go:-Vec3::Z,effort,..Default::default()};
                let dt=1./hz as f32;
                for i in 0..hz {
                    f.walk(&mut g,&flat,&Dry,&w,dt);
                    if (i+1) as f32*dt>=0.35 {
                        assert!((f.vel.length()-(2.+2.5*effort)).abs()<0.02);
                        assert!((g.eye.y-f.sizes.eye).abs()<0.0121*(1.+effort));
                        assert!(g.roll.abs()<0.501f32.to_radians()*(1.+effort));
                    }
                }
                w.go=Vec3::ZERO;
                for _ in 0..(0.25/dt).ceil() as i32 { f.walk(&mut g,&flat,&Dry,&w,dt); }
                assert!(f.vel.length()<0.01);
            }
        }
    }

    #[test]
    fn stairs_beside_a_bar() {
        for hz in [10,30,60] {
            let mut f=Figure::new(DEFAULT,&crate::kit::Kit::start().load(),Vec3::ZERO,0.,1.62);
            let mut g=Guide::default();
            let rock=|p:Vec3| super::super::tests::stairs(p).min(
                vec2(p.x-0.24,p.y-0.92-(-p.z-1.).clamp(0.,3.64)*0.607).length()-0.02);
            for _ in 0..hz*4 {
                f.walk(&mut g,&rock,&Dry,&Will{go:-Vec3::Z,..Default::default()},1./hz as f32);
            }
            assert!(f.feet.z< -6. && f.feet.y>2.1,"{hz} {:?}",f.feet);
        }
    }
}
