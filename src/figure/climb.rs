//! Hands stay in rock coordinates. A pull changes momentum, never position.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Hold {
    pub at: Vec3,
    capacity: f32,
    chimney: bool, bank: bool,
}
#[derive(Default)]
pub(super) struct Arms {
    pub holds: [Option<Hold>; 2],
    tired: f32,
    shake: f32,
    target: Vec3,
    force: f32,
}

impl Figure {
    fn hold(&self, rock: &dyn Rock, s: usize, dir: Vec3, grip: bool) -> Option<Hold> {
        if self.sizes.load.busy[s] { return None; }
        let shoulder = self.body.pos(self.shoulder(s));
        let reach = self.sizes.upper + self.sizes.fore + self.sizes.hand;
        let wet = |p: Vec3| {
            let mut m = rock.stuff(p);
            if self.level.is_some_and(|l| l > p.y - 0.08) { m.wet = 1.; }
            rock::friction(&m, Part::Hand, 0., self.sizes.load.grip) / 0.7
        };
        // Sweep down across the face. A wall without a shelf gives no purchase.
        for i in 1..=12 {
            let p = shoulder + dir * (i as f32 * 0.055) + Vec3::Y * 0.58;
            let Some(d) = rock::fall(rock,p,-Vec3::Y,1.56) else {continue};
            let lip = p - Vec3::Y * d;
            let rise = lip.y - self.feel.ground;
            
            let n = rock.grad(lip);
            if n.y < 0.56 || n.dot(dir) > 0.2 {continue}
            let at = lip + n * 0.05;
            let bank = n.dot(dir) < -0.40;
            if !bank && (rise < 0.44 || self.swim && self.level.is_some_and(|l| lip.y < l - 0.30)) {continue}
            if bank && (rise < 0.14 || i<6) {continue}
            if at.distance(shoulder) > reach + if bank {0.68} else {0.22} || rock.at(at) < 0.025 {continue}
            if bank && !grip && self.level.is_none() && self.feel.push < 0.25 {continue}
            let depth = [0.015,0.03,0.05,0.08].into_iter().take_while(|x|
                rock.at(lip + dir * *x - Vec3::Y * 0.015) < 0.01).count();
            if depth == 0 {continue}
            let capacity = [0.,220.,330.,600.,600.][depth] * wet(lip);
            return Some(Hold {at,capacity,bank,chimney:false});
        }
        if !grip {return None}
        // Opposing faces can pinch a hand in a vertical crack. Sample from the
        // shoulder toward the wall, rejecting gaps wider than a fist.
        let across=dir.cross(Vec3::Y);
        for i in 2..=10 {
            let at=shoulder+dir*(i as f32*0.06)+Vec3::Y*0.2;
            if rock.at(at)<0.012 {break}
            let Some(a)=rock::fall(rock,at,across,0.09) else {continue};
            let Some(b)=rock::fall(rock,at,-across,0.09) else {continue};
            if (0.03..=0.09).contains(&(a+b)) && rock.grad(at+across*a).dot(across)< -0.6
                && rock.grad(at-across*b).dot(across)>0.6 {
                return Some(Hold {at,capacity:350.*wet(at),chimney:false,bank:false});
            }
        }
        let front = rock::fall(rock,shoulder,dir,0.68)?;
        let back = rock::fall(rock,shoulder,-dir,0.85)?;
        if !(0.45..=1.10).contains(&(front+back)) {return None}
        let at = shoulder + dir*(front-0.05);
        if rock.grad(at).dot(dir)>-0.75 || rock.grad(shoulder-dir*back).dot(dir)<0.75 {return None}
        Some(Hold {at,capacity:550.*wet(at),bank:false,chimney:true})
    }

    pub(super) fn reach(&mut self, rock: &dyn Rock, w: &Will) {
        let grip = w.up > 0.5;
        let dir = level(w.go).normalize_or(facing(w.yaw));
        let moving = level(w.go).length_squared()>0.1;
        let hip = self.body.cores[PELVIS].x;
        let was = self.climb;
        self.climb = false;
        if self.leading || self.sheer || self.limp>0. || w.low < 1. || (!moving && !grip) ||
            self.arms.tired >= 1. && self.arms.shake >= 3. {
            self.arms.holds = [None;2];
        } else if self.arms.tired < 1. || was {
            for s in 0..2 {
                let shoulder = self.body.pos(self.shoulder(s));
                let old = self.arms.holds[s];
                if old.is_some_and(|h| h.at.distance(shoulder)>if h.bank {1.53} else {1.12} ||
                    (h.at-shoulder).dot(dir)< -0.14 || h.chimney && !grip ||
                    rock.at(h.at)>0.13 || !h.bank && !h.chimney && hip.y>h.at.y+0.93) {
                    self.arms.holds[s]=None;
                }
                if self.ticks%12 == 6*s as u64 && (self.arms.holds[s].is_none() ||
                    grip && self.arms.holds[1-s].is_some() && old.is_some_and(|h| shoulder.y>h.at.y+0.18)) {
                    self.arms.holds[s]=self.hold(rock,s,dir,grip);
                }
            }
        }
        let mut high = f32::NEG_INFINITY;
        let mut force = 0.;
        let mut chimney = false; let mut bank=false;
        for (s,h) in self.arms.holds.iter().enumerate() {
            let Some(h)=h else {continue};
            high=high.max(h.at.y);
            chimney |= h.chimney; bank |= h.bank;
            let jitter = 0.018*(self.ticks as f32*0.45).sin()*self.arms.shake.min(1.);
            self.wish.aims[hand(s)] = drive::Aim { x:h.at+Vec3::Y*jitter, v:Vec3::ZERO, cap:h.capacity, when:self.ticks+1 };
            if self.body.nodes[hand(s)].x.distance(h.at)<if h.bank {0.78} else {0.45} {force+=h.capacity;}
        }
        if force<=0. {
            if self.air<0.03 && !self.swim {
                self.arms.tired=(self.arms.tired-TICK/30.).max(0.);
                if self.arms.tired<0.9 {self.arms.shake=0.;}
            }
            return
        }
        self.climb=true;
        self.jump=None;
        let arms=&mut self.arms;
        arms.tired += TICK * (self.sizes.mass/75.) * (1.+w.effort) / if force>850. {240.} else {60.};
        if arms.tired>=1. {arms.shake+=TICK;}
        // Push with the legs when braced. Transfer weight over the lip as the hips clear it.
        let over = (hip.y-high-0.08).clamp(0.,0.65);
        arms.target=if bank {dir*0.94+Vec3::Y*0.62} else if chimney {Vec3::Y*0.55} else {
            Vec3::Y*(1.05-over) + dir*(0.13+over*1.65)
        };
        arms.force=force+if chimney || self.support>0.1 || over>0. {self.sizes.leg_push*0.45} else {0.};
    }

    pub(super) fn haul(&mut self) {
        let v=self.body.middle().1;
        let a=((self.arms.target-v)*16.+Vec3::Y*GRAVITY*(1.-self.sunk.min(1.)))
            .clamp_length_max(self.arms.force/self.sizes.mass);
        for c in &mut self.body.cores { c.v+=a*H; }
        for n in &mut self.body.nodes { n.v+=a*H; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bank_and_chimney() {
        for bank in [true,false] {
            let mut f=Figure::new(DEFAULT,&crate::kit::Kit::start().load(),Vec3::ZERO,0.,1.62);
            let rock=|p:Vec3|if bank {(p.y+p.z*0.6)/1.166} else {p.y.min(0.38-p.z.abs())};
            let w=Will{go:-Vec3::Z, up:if bank {0.}else{1.},..Default::default()};
            let water=Pool{level:0.65,flow:Vec3::ZERO};
            for _ in 0..240 { f.step(&rock,if bank {&water as &dyn Water} else {&Dry},&w,1./60.); }
            println!("bank {bank}: {:?}",f.feet);
            assert!(f.feet.y>1.1);
        }
    }
    #[test]
    fn ledges_and_walls() {
        for h in [0.7,1.2,1.6,6.] {
            let mut f=Figure::new(DEFAULT,&crate::kit::Kit::start().load(),Vec3::ZERO,0.,1.62);
            let rock=|p:Vec3|p.y.min((p.z+1.5).max(p.y-h));
            let w=Will{go:-Vec3::Z, up:if h>1.3 {1.}else{0.},..Default::default()};
            let mut grabs=0;
            for _ in 0..300 {
                f.step(&rock,&Dry,&w,1./60.);
                grabs+=f.climb as i32;
            }
            println!("{h}: {:?} grabs {grabs}",f.feet);
            assert!(if h>2. {grabs==0 && f.feet.y<0.1} else {f.feet.y>h-0.1 && f.feet.z< -2.});
        }
    }
}
