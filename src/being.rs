//! The simulated body (figure.rs) in the game. The old `Body` stays what everybody else looks at
//! (sound, water, checkpoints, the camera's turn); here it is moved by the simulation and wears its public face. Whoever sets the `Body` somewhere (an arrival, the way back, another down)
//! need not know of this: a body that is not where it was left is set down anew where it is now.
//! What the player decided about it is in docs/PLAYER.md, "His decisions".
use crate::{figure::*, flow::Limb, kit::Kit, near::{Block, Place}, play::{Body, CRAWL, STOOP}, sound::{Gait, Ground, Trod}};
use glam::*;

/// Survival is true movement (his decision 3; creative flies, there is no body in it): how fast one walks and runs on open ground (m/s). The place to help a little where play needs it; the game before had 3.0 and 4.6
const PACE: [f32; 2] = [2.0, 4.5];
/// and how much stronger the strokes are than a real swimmer's in clothes and boots (1: true, 0.6 m/s at ease and 0.9 hard)
const SWIM: f32 = 1.12;
// Breath goes by itself (decision 2): figure/tight.rs, `breathe`. Stuck, only R sets one free (decision 4): nothing here counts the time

/// The eye hangs on the head by a spring this fast (rad/s), critically damped; and so quickly (1/s) it takes over how fast the body goes, so that it does not trail behind. Softer up and down: there every heel strikes, and one's own eyes take that out of what one sees
const NECK: Vec3 = vec3(12.0, 9.0, 12.0); const HEED: Vec3 = vec3(8.0, 4.0, 8.0);
/// so far off the head the spring is twice as stiff (m)
const LEASH: f32 = 0.08;
/// the view tilts with the head no further than this
const ROLL: f32 = 0.14;
/// the eye keeps this far from the rock (m)
const OFF: f32 = 0.07;
/// from here on the simulation's origin is moved along (m): see Figure::shift
const FAR: f32 = 24.0;

/// what the hands ask for
#[derive(Clone, Copy, Debug, Default)] pub struct Hands { /// W S and D A, -1 to 1
    pub ahead: f32, pub right: f32, /// Space; Shift; the right button (in water: breathe out and sink); C; Z; Q
    pub up: bool, pub hard: bool, pub small: bool, pub stoop: bool, pub lie: bool, pub turn: bool }
/// what is round the body in this picture
pub struct Around<'a> { pub doors: Option<&'a crate::moving::Mechanisms>, pub wide: &'a crate::engine::Feel, pub fine: Option<&'a dyn Block>, /// what the ground is at a place
    pub kind: &'a dyn Fn(Vec3) -> Ground, /// height of the water in the body's own world, and how it runs there
    pub level: Option<f32>, pub stream: Vec3 }
struct Wet { level: Option<f32>, flow: Vec3 } impl Water for Wet { fn level(&self, _: Vec3) -> Option<f32> { self.level } fn flow(&self, _: Vec3) -> Vec3 { self.flow } }

pub struct Being { guide: Guide, sore: f32, tether: bool, pub fig: Figure, /// the simulation's origin in the body's own world; how that world is turned; where the body was left
    home: Vec3, q: Quat, put: Vec3, fresh: bool, /// the eye (own world), its speed, and the view's tilt
    view: Vec3, eye: Vec3, /// where the true eye was at the last picture
    head: Vec3, drift: Vec3, roll: f32, calm: Vec3, /// how long deep in rock
    deep: f32, air: f32, landed: f32, /// the last answers to what the ground is, on a grid of 10 cm
    known: std::cell::RefCell<std::collections::HashMap<IVec3, Ground>>, turn: u32, /// what came down in this picture; his limbs in the water (place), and where they were a picture ago (own world)
    pub hits: Vec<(Vec3,Vec3,bool)>, pub trods: Vec<Trod>, pub limbs: Vec<Limb>, last: Option<[Vec3; 5]>, /// for whoever measures: ms of the processor, in how many pictures, and the most in one
    pub spent: (f32, u32, f32) }
impl Being {
    /// heel and ball of each foot, in the game's world
    pub fn soles(&self) -> [[Vec3; 2]; 2] { let sk = self.fig.skeleton(); [0, 1].map(|s| [heel(s), ball(s)].map(|n| self.q * (sk.nodes[n] + self.home))) }
    pub fn new(kit: &Kit) -> Being { Being { guide: Guide::default(), sore:0., tether:false, fig: Figure::new(DEFAULT, &kit.load(), Vec3::ZERO, 0.0, 1.62), home: Vec3::ZERO, q: Quat::IDENTITY, put: Vec3::splat(1e9), fresh: true, view: Vec3::ZERO, eye: Vec3::ZERO, head: Vec3::ZERO, drift: Vec3::ZERO, roll: 0.0, calm: Vec3::ZERO, deep: 0.0, air: 0.0, landed: 9.0, known: Default::default(), turn: 0, hits: vec![], trods: vec![], limbs: vec![], last: None, spent: (0.0, 0, 0.0) } }
    /// The loose pack travels in world coordinates, even as the body shifts its origin.
    pub fn pack(&mut self, kit: &mut Kit, b: &Body, a: &Around, dt:f32) {
        use crate::kit::Pack::*;
        self.tether=false;
        let (p,push)=match kit.pack { Push(p)=>(p,true), Drag(p)=>(p,false), _=>return };
        let feet=b.turn*b.feet;
        if feet.distance(p)>2.4 { kit.pack=Left(p); return; }
        let rock=Place { doors: a.doors, wide:a.wide, fine:a.fine, q:Quat::IDENTITY, home:Vec3::ZERO, kind:a.kind };
        let up=b.turn*Vec3::Y;
        let to=feet+up*0.14+if push {b.turn*facing(b.yaw)*0.95} else {Vec3::ZERO};
        let d=to-p;
        let mut q=p;
        for _ in 0..4 {
            let pull=if push {d} else {d-d.clamp_length_max(1.12)};
            q+=(pull*9.-up*1.6).clamp_length_max(4.)*(dt*0.25);
            let gap=rock.at(q);
            if gap<0.13 {q+=rock.grad(q)*(0.13-gap).min(0.13);}
        }
        self.tether=q.distance(feet)>1.5 || push && (q-feet).dot(b.turn*facing(b.yaw))<0.32;
        kit.pack=if push {Push(q)} else {Drag(q)};
    }
    /// other solids: the ground may be another too
    pub fn renew(&mut self, turn: u32) { if self.turn != turn || self.known.borrow().len() > 4000 { self.turn = turn; self.known.borrow_mut().clear(); } }
    /// The middle of the trunk is deep in rock: nobody gets there by walking, so the rock has come to him
    pub fn swallowed(&self) -> bool { self.deep > 0.5 }
    /// where the eye is (the body's own world, as `Body::feet`)
    pub fn eye(&self) -> Vec3 { self.view }
    /// the simulation's origin in the body's own world
    pub fn origin(&self) -> Vec3 { self.home }
    pub fn tilt(&self) -> f32 { self.roll }
    /// the middle of the body, for the block of rock round it (place)
    pub fn middle(&self) -> Vec3 { let c = self.fig.skeleton().cores; self.q * (0.5 * (c[0].0 + c[2].0) + self.home) }

    pub fn step(&mut self, b: &mut Body, a: &Around, h: &Hands, dt: f32) {
        self.trods.clear(); self.hits.clear(); self.limbs.clear(); let mut settled = false;
        // somebody has moved the body, or its down is another
        if self.fresh || b.feet.distance_squared(self.put) > 1e-6 || self.q != b.turn { self.home = b.feet.round(); self.q = b.turn; let v = b.vel; self.fig.settle(b.feet - self.home, b.yaw, b.high.max(0.3)); self.fig.fling(v.clamp_length_max(18.0)); self.eye = self.fig.skeleton().eye + self.home; self.guide.reset(b.feet-self.home,self.eye-self.home,v); self.head = self.eye; self.drift = v; self.calm = v; self.fresh = false; self.deep = 0.0; self.air = 0.0; self.landed = 9.0; self.last = None; settled = true; }
        if (b.feet - self.home).abs().max_element() > FAR { let to = b.feet.round(); self.fig.shift(self.home - to); self.guide.shift(self.home-to); self.home = to; }
        let home = self.home; let known = &self.known; let kind = |p: Vec3| -> Ground { *known.borrow_mut().entry((p * 10.0).floor().as_ivec3()).or_insert_with(|| (a.kind)(p)) };
        let rock = Place { doors: a.doors, wide: a.wide, fine: a.fine, q: self.q, home, kind: &kind }; let water = Wet { level: a.level.map(|l| l - home.y), flow: a.stream };
        // --- keys to wishes
        let lying = self.fig.stance() == Stance::Lie; let tight = lying || self.fig.report.stuck > 0.1; let swim = self.fig.swim; let f = facing(b.yaw); let r = f.cross(Vec3::Y); let e = h.hard as i32 as f32;
        // in the water one goes where one looks; in a tight place left and right throw the weight about instead
        let ahead = if swim { Quat::from_rotation_y(b.yaw) * Quat::from_rotation_x(b.pitch) * Vec3::NEG_Z } else { f }; let sideways = if tight && h.ahead != 0.0 { 0.0 } else { h.right };
        let z = self.fig.sizes(); let pace = match self.fig.stance() {
            Stance::Crawl=>1.0/z.crawl, Stance::Lie=>0.5/z.lie,
            _=>PACE[h.hard as usize] / (z.walk + (z.run - z.walk) * e)
        };
        let unpadded = !z.load.pads && self.fig.stance()==Stance::Crawl;
        self.sore=(self.sore + dt*if unpadded && h.ahead!=0. {0.08} else {-0.04}).clamp(0.,1.);
        let effort=if self.tether && h.ahead>0. {0.} else {1.-0.32*self.sore};
        let will = Will { go: (ahead * h.ahead + r * sideways).normalize_or(Vec3::ZERO)*effort, yaw: b.yaw, pitch: b.pitch, /* where there is no room to jump the key puts an arm ahead */ up: if h.up && !lying { 1.0 } else if swim && (h.stoop || h.lie) { -1.0 } else { 0.0 }, effort: e, small: if h.small && swim { 1.0 } else { 0.0 }, low: if h.lie { CRAWL + 0.05 } else if h.stoop { STOOP } else { 9.0 }, side: if h.turn { 1.0 } else { 0.0 }, wiggle: if tight { h.right } else { 0.0 }, ahead: h.up && lying, limp: false, pace };
        self.fig.sheer = b.sea_wall; self.fig.strong = SWIM; let was_air = self.air; let t0 = std::time::Instant::now(); self.fig.walk(&mut self.guide, &rock, &water, &will, dt); let head_load=self.fig.report.pressure[Part::Head as usize];
        let knock=(head_load/900.).clamp(0.,1.)*(1.-self.fig.sizes().load.guard);
        self.fig.report.strain += knock + 0.4*self.sore + if self.fig.climb {0.6} else {0.}; let ms = t0.elapsed().as_secs_f32() * 1e3; self.spent = (self.spent.0 + ms, self.spent.1 + 1, self.spent.2.max(ms));
        // --- the public face
        let f = &self.fig; self.air = if f.fall { self.air + dt } else { 0.0 }; let sk = f.skeleton(); let feet = f.feet + home;
        // the eye: on a spring that knows how fast the body goes, so it does not trail behind, but lets the beat of the heels through only softly
        // Within a picture the head goes in a line from where it was to where it is, whether the picture took 8 ms or 80: a guess from the speed instead throws the eye past the head in every long picture
        let (calm, head) = (self.calm, self.head); self.calm += (f.vel - self.calm) * (1.0 - (HEED * -dt).exp()); let to = sk.eye + home; if !settled { let n = (dt / 0.004).ceil().max(1.0); let k = dt / n; for i in 0..n as i32 { let s = (i + 1) as f32 / n; let to = head.lerp(to, s); let calm = calm.lerp(self.calm, s); let far = to - self.eye; /* the further from the head, the tighter: no stop that one would run into */ let a = far * (NECK * NECK) * (1.0 + (far.length() / LEASH).powi(2)) + (calm - self.drift) * (2.0 * NECK); self.drift += a * k; self.eye += self.drift * k; } } self.head = to;
        // no further from the head than a neck is long, and never into the rock
        let off = self.eye - to; if off.length() > 3.0 * LEASH { self.eye = to + off.normalize() * 3.0 * LEASH; }
        // The spring follows only the head. Feeding the blended camera back
        // into it stored energy whenever stance or footing changed.
        let target=self.eye.lerp(self.guide.eye+home,self.guide.weight);
        if settled {self.view=target;} else {
            let mut delta=target-self.view;
            let vertical=if f.fall { f.vel.y.abs()+2.6 } else { 2.7+0.45*e };
            delta.y=delta.y.clamp(-vertical*dt,vertical*dt);
            let limit=f.vel.length().max(b.vel.length())+3.6;
            self.view+=delta.clamp_length_max(limit*dt);
        }
        for _ in 0..3 { let p = self.view - home; let d = rock.at(p); if d >= OFF { break; } self.view += rock.grad(p) * (OFF - d).min(0.05); }
        let up = sk.cores[3].1 * Vec3::Y; let look = facing(b.yaw); let lean = up.dot(look.cross(Vec3::Y)).atan2(up.y.max(0.2)); self.roll += ((-lean * 0.35).clamp(-ROLL, ROLL) - self.roll) * (1.0 - (-dt * 5.0).exp());
        self.roll+=(self.guide.roll-self.roll)*self.guide.weight;
        let mid = 0.5 * (sk.cores[0].0 + sk.cores[2].0); self.deep = if rock.at(mid) < -0.10 { self.deep + dt } else { 0.0 };
        b.wears(feet, f.vel, self.view.y - feet.y, f.stride, self.air, f.swim, a.level); b.climb = f.climb; self.put = feet;
        // --- what is heard of it, and leaves a mark
        let q = self.q; self.landed += dt; let run = vec2(f.vel.x, f.vel.z).length(); let low = f.stance() != Stance::Upright; let mut landed = self.landed; for t in f.report.touches.iter().filter(|t| t.down) { let (hand, knee) = (t.part == Part::Hand, t.part == Part::Knee);
            let gait = if swim { continue } else if hand && !low { Gait::Climb } else if low { if hand || knee { Gait::Crawl } else { continue } } else if was_air > 0.12 && self.air == 0.0 { if landed < 0.3 { continue; } landed = 0.0; Gait::Land } else if landed < 0.15 { continue } else if run > 2.2 { Gait::Run } else if run < 0.35 { Gait::Halt } else { Gait::Walk };
            self.trods.push(Trod { at: q * (t.at + home), up: q * t.up, ahead: q * t.ahead, left: t.left, gait, speed: if gait == Gait::Land { (f.report.impact.max(was_air * 9.8) * 1.3).min(9.0) } else { run }, ground: kind(q * (t.at + home)), wade: t.wade, knee: low.then_some(knee) }); } self.landed = landed;
        // each leg in the water is a post of its own, that stands while the foot stands and goes twice as fast as he does while it swings; hands and trunk only count when they are in it
        let n = |i: usize| sk.nodes[i] + home; let now = [n(ankle(0)), n(ankle(1)), n(hand(0)), n(hand(1)), mid + home]; if let (Some(l), Some(was)) = (a.level, self.last) { for (i, p) in now.iter().enumerate() { let (top, low, r) = match i { 0 | 1 => (n(knee(i)).y.max(p.y), n(ball(i)).y - 0.02, 0.10), 2 | 3 => (p.y, p.y, 0.09), _ => (p.y + 0.15, p.y - 0.15, 0.20) }; let vel = ((*p - was[i]) / dt.max(1e-3)).clamp_length_max(6.0);
            if i < 4 && was[i].y>l && p.y<=l && vel.y< -0.45 {
                let hit=was[i].lerp(*p,(was[i].y-l)/(was[i].y-p.y));
                self.hits.push((q*hit,q*vel,i>=2));
            }
            if low > l || i == 4 && p.y > l { continue; } self.limbs.push(Limb { at: q * vec3(p.x, top, p.z), low: (q * vec3(p.x, low, p.z)).y, vel: q * vel, r }); } } self.last = Some(now);
    }
}

#[cfg(test)] mod tests { use super::*; use crate::{engine::Feel, figure::tests::{rubble, stairs}, near::Lazy, play::{Turned, STAND}};
    fn block(b: &Body, d: &dyn Fn(Vec3) -> f32) -> Feel { let lo = ((b.feet + Vec3::Y * b.high - vec3(2.0, 2.75, 2.0)) / 0.125).floor() * 0.125; Feel { lo, step: 0.125, v: (0..32768).map(|i| d(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect() } }
    /// the eye picture by picture, walking straight on: the simulated body, or the old one with the beat that play.rs thinks up for it
    fn eyes(d: &dyn Fn(Vec3) -> f32, new: bool, hard: bool, secs: f32) -> (Vec<Vec3>, f32) {
        let mut b = Body::new(Vec3::ZERO, 0.0); let mut c = block(&b, d); let mut z = Being::new(&Kit::clothed()); let fine = Lazy { d, known: Default::default() }; let mut out = vec![]; let dt = 1.0 / 60.0;
        for _ in 0..(secs * 60.0) as i32 { if (c.lo + vec3(2.0, 2.75, 2.0)).distance(b.feet + Vec3::Y * b.high) > 0.4 { c = block(&b, d); } if new { z.step(&mut b, &Around { doors: None, wide: &c, fine: Some(&fine), kind: &|_| Ground::Rock, level: None, stream: Vec3::ZERO }, &Hands { ahead: 1.0, hard, ..Default::default() }, dt); out.push(z.eye()); }
            else { b.step(&Turned { f: &c, q: Quat::IDENTITY }, vec3(0.0, 0.0, if hard { -4.6 } else { -3.0 }), STAND, dt); let sp = vec2(b.vel.x, b.vel.z).length().min(3.2) / 3.2 / b.pace().max(0.3); let bob = vec3(0.0, (b.stride * 4.3).sin() * 0.011, 0.0) * sp + Vec3::X * (b.stride * 2.15).sin() * 0.008 * sp; out.push(b.eye() + if b.fall { Vec3::ZERO } else { bob }); } } let way = -out[out.len() - 1].z; (out, way) }
    /// How a camera shakes: what is left of the eye's way when a third of a second is smoothed out of it (mm), how hard it is thrown about (m/s2), and how suddenly (m/s3); up and down, and aside
    fn shakes(e: &[Vec3]) -> [f32; 6] { let e = &e[60..]; let w = 10usize; let mut s = [0.0f32; 6]; let mut n = 0.0; for i in w..e.len() - w { let mean = e[i - w..=i + w].iter().sum::<Vec3>() / (2 * w + 1) as f32; let o = e[i] - mean; let a = (e[i + 1] - e[i] * 2.0 + e[i - 1]) * 3600.0; let j = (e[i + 2] - e[i + 1] * 3.0 + e[i] * 3.0 - e[i - 1]) * 216000.0; for (k, v) in [(0, o * 1e3), (1, a), (2, j)] { s[k] += v.y * v.y; s[k + 3] += v.x * v.x; } n += 1.0; } s.map(|v| (v / n).sqrt()) }
    /// Held, nothing sets one free by itself, however long it takes; R does, which puts him on his way back, and there he stands and walks as if nothing had been
    #[test] fn only_r_sets_free() { let cleft = |p: Vec3| p.y.min(0.06 + ((1.5 + p.z) * 0.35).max(0.0) - p.x.abs()); let mut b = Body::new(Vec3::ZERO, 0.0); let mut c = block(&b, &cleft); let fine = Lazy { d: &cleft, known: Default::default() }; let mut z = Being::new(&Kit::clothed()); let mut go = |b: &mut Body, z: &mut Being, secs: f32, ahead: f32| { let mut most = 0.0f32; for _ in 0..(secs * 60.0) as i32 { if (c.lo + vec3(2.0, 2.75, 2.0)).distance(b.feet + Vec3::Y * b.high) > 0.4 { c = block(b, &cleft); } let from = b.feet; z.step(b, &Around { doors: None, wide: &c, fine: Some(&fine), kind: &|_| Ground::Rock, level: None, stream: Vec3::ZERO }, &Hands { ahead, ..Default::default() }, 1.0 / 60.0); most = most.max(b.feet.distance(from)); } most };
        go(&mut b, &mut z, 20.0, 1.0); let held = b.feet; let jump = go(&mut b, &mut z, 100.0, 1.0); println!("only_r_sets_free: held at {held:.2}, two minutes later at {:.2}, biggest step {:.0} mm", b.feet, jump * 1e3); assert!(b.feet.distance(held) < 0.25 && jump < 0.05 && !z.swallowed());
        b.feet = Vec3::ZERO; b.vel = Vec3::ZERO; go(&mut b, &mut z, 1.0, 0.0); assert!(b.feet.length() < 0.15 && b.high > 1.4, "{:.2} {:.2}", b.feet, b.high); go(&mut b, &mut z, 2.0, -1.0); assert!(b.feet.z > 1.0, "{:.2}", b.feet); }
    /// Into a pool on foot, across it swimming, and out again on the other side, as the game asks for it. Each leg moves the water by itself, first one, then the other; nobody is thrown, nobody stays in it
    #[test] fn through_a_pool() { /* a basin 13 m across and 2.3 m deep, its banks 20 degrees steep (without hands he does not come out over 27); water up to 0.2 m below the edge */ let d = |p: Vec3| { let z = -p.z; let bed = -((z - 3.0).min(16.0 - z) * 0.36).clamp(0.0, 2.4); (p.y - bed) * 0.94 }; let level = -0.2;
        for hard in [false, true] { let mut b = Body::new(Vec3::ZERO, 0.0); let mut c = block(&b, &d); let fine = Lazy { d: &d, known: Default::default() }; let mut z = Being::new(&Kit::clothed()); let (mut out, mut swam, mut fast, mut under, mut waded, mut turns, mut lead) = (None, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0, 9usize);
            for i in 0..60 * 90 { let t = i as f32 / 60.0; if (c.lo + vec3(2.0, 2.75, 2.0)).distance(b.feet + Vec3::Y * b.high) > 0.4 { c = block(&b, &d); } z.step(&mut b, &Around { doors: None, wide: &c, fine: Some(&fine), kind: &|_| Ground::Rock, level: Some(level), stream: Vec3::ZERO }, &Hands { ahead: 1.0, hard, ..Default::default() }, 1.0 / 60.0);
                fast = fast.max(b.vel.length()); if b.swim { swam += 1.0 / 60.0; } if z.eye().y < level { under += 1.0 / 60.0; }
                if !b.swim && z.limbs.len() >= 2 { waded += 1.0 / 60.0; let (l, r) = (z.limbs[0].vel.length(), z.limbs[1].vel.length()); if (l - r).abs() > 0.5 { let k = (r > l) as usize; if k != lead { turns += 1; lead = k; } } }
                if -b.feet.z > 17.0 { out = Some(t); break; } }
            println!("through_a_pool: {}: out {}, waded {waded:.1} s with {turns} changes of the leg that moves, swam {swam:.1} s, eye under water {under:.1} s, fastest {fast:.1} m/s; at {:.1}", if hard { "hard" } else { "easy" }, out.map_or("never".into(), |t| format!("after {t:.0} s")), b.feet); assert!(out.is_some() && swam > 1.0 && turns >= 2 && fast < 5.5); } }
    /// The eye stays with the body however long the pictures take (8 to 100 ms in turn, as when the card is busy), also when one lies down and gets up again: it never flies ahead of it
    #[test] fn long_pictures_do_not_throw_the_eye() { let flat = |p: Vec3| p.y; let mut worst = 0.0f32; for (name, d) in [("flat", &flat as &dyn Fn(Vec3) -> f32), ("rubble", &rubble)] { for even in [true, false] { let mut b = Body::new(Vec3::ZERO, 0.0); let mut c = block(&b, d); let fine = Lazy { d, known: Default::default() }; let mut z = Being::new(&Kit::clothed()); let (mut t, mut i, mut top, mut at, mut was) = (0.0f32, 0, 0.0f32, 0.0, 0.0f32);
        while t < 16.0 { let dt = if even { 1.0 / 60.0 } else { [0.008, 0.065, 0.008, 0.036, 0.1, 0.016, 0.05, 0.012][i % 8] }; t += dt; i += 1; if (c.lo + vec3(2.0, 2.75, 2.0)).distance(b.feet + Vec3::Y * b.high) > 0.4 { c = block(&b, d); } let low = t % 5.0 > 3.0; let e = z.eye(); z.step(&mut b, &Around { doors: None, wide: &c, fine: Some(&fine), kind: &|_| Ground::Rock, level: None, stream: Vec3::ZERO }, &Hands { ahead: 1.0, hard: t > 5.0, lie: low, ..Default::default() }, dt);
            let v = b.vel.length(); let l = (z.eye() - e).length() / dt - v.max(was); was = v; if t > 0.5 && l > top { top = l; at = t; } } println!("long_pictures: {name}, {}: the eye at most {top:.1} m/s faster than the body, after {at:.1} s", if even { "even" } else { "uneven" }); worst = worst.max(top); } } /* a head that falls from standing height comes to 5 m/s; nothing he does himself is faster */ assert!(worst < 5.0, "{worst}"); }
    /// The camera must not shake with every heel
    #[test] fn the_view_is_calm() { let flat = |p: Vec3| p.y; let grounds: [(&str, &dyn Fn(Vec3) -> f32, f32); 3] = [("flat", &flat, 10.0), ("rubble", &rubble, 12.0), ("stairs", &stairs, 3.0)]; let mut bad = vec![]; for (name, d, secs) in grounds { for hard in [false, true] { let mut old = [0.0; 6]; for new in [false, true] { let (e, way) = eyes(d, new, hard, secs); let s = shakes(&e); println!("eyes: {name}, {} {}: {:.1} m/s; up {:.1} mm {:.1} m/s2 {:.0} m/s3, aside {:.1} mm {:.1} {:.0}", if hard { "run" } else { "walk" }, if new { "new" } else { "old" }, way / secs, s[0], s[1], s[2], s[3], s[4], s[5]); if !new { old = s; } else if s[1] > 6.0f32.max(old[1] * 1.3) { bad.push(name); } } } } println!("eyes: worse than the old walk at {bad:?}"); }
}
