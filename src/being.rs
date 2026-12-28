//! The simulated body (figure.rs) in the game, instead of the old one that floats on its height: only with BODY=1 in the environment. The old `Body` stays what everybody else looks at
//! (sound, water, checkpoints, the camera's turn); here it is moved by the simulation and wears its public face. Whoever sets the `Body` somewhere (an arrival, the way back, another down)
//! need not know of this: a body that is not where it was left is set down anew where it is now.
//! What the player has not decided yet stands here as one constant each (docs/PLAYER.md, "Only the player can answer").
use crate::{figure::*, kit::Kit, near::{Block, Place}, play::{Body, CRAWL, STOOP}, sound::{Gait, Ground, Trod}};
use glam::*;

/// BODY=1, read once
pub fn on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("BODY").is_ok_and(|v| v == "1")) }

/// How fast one walks and runs on open ground (m/s), as the game always had it. A real body does 1.4 and 3.2: put those here for the true pace
const PACE: [f32; 2] = [3.0, 4.6];
/// question 2: breathing out is the player's own act (right button). true: the body does it by itself as soon as it is held in a tight place
const EXHALES_ITSELF: bool = false;
/// question 3: how much stronger the strokes are than a real swimmer's in clothes and boots (1: true speed, 0.6 m/s at ease and 0.9 hard)
const SWIM: f32 = 1.0;
/// question 4: held fast this long (s) one is set back by itself, as if R had been held. None: only when R is held
const FREED_AFTER: Option<f32> = Some(45.0);
/// that is: no further than this in all that time although one tries (m)
const HELD: f32 = 0.10;
/// (question 1, whether the only way on may be a real squeeze, is the map's: scenes. Question 5, batteries, belongs to the lamps: there are none yet)

/// The eye hangs on the head by a spring this fast (rad/s; 6 Hz up and down is what a neck lets through), critically damped
const NECK: f32 = 20.0;
/// the view tilts with the head no further than this
const ROLL: f32 = 0.14;
/// the eye keeps this far from the rock (m)
const OFF: f32 = 0.07;
/// from here on the simulation's origin is moved along (m): see Figure::shift
const FAR: f32 = 24.0;

/// what the hands ask for
#[derive(Clone, Copy, Debug, Default)] pub struct Hands { /// W S and D A, -1 to 1
    pub ahead: f32, pub right: f32, /// Space; Shift; the right button; C; Z; Q
    pub up: bool, pub hard: bool, pub small: bool, pub stoop: bool, pub lie: bool, pub turn: bool }
/// what is round the body in this picture
pub struct Around<'a> { pub wide: &'a crate::engine::Feel, pub fine: Option<&'a dyn Block>, /// what the ground is at a place
    pub kind: &'a dyn Fn(Vec3) -> Ground, /// height of the water in the body's own world, and how it runs there
    pub level: Option<f32>, pub stream: Vec3 }
struct Wet { level: Option<f32>, flow: Vec3 } impl Water for Wet { fn level(&self, _: Vec3) -> Option<f32> { self.level } fn flow(&self, _: Vec3) -> Vec3 { self.flow } }

pub struct Being { pub fig: Figure, /// the simulation's origin in the body's own world; how that world is turned; where the body was left
    home: Vec3, q: Quat, put: Vec3, fresh: bool, /// the eye (own world), its speed, and the view's tilt
    eye: Vec3, drift: Vec3, roll: f32, calm: Vec3, /// where one was when one last got on, how long ago; how long deep in rock
    from: Vec3, tried: f32, deep: f32, air: f32, landed: f32, /// the last answers to what the ground is, on a grid of 10 cm
    known: std::cell::RefCell<std::collections::HashMap<IVec3, Ground>>, turn: u32, /// what came down in this picture; what moves in the water: where, how fast, and N on the water (place)
    pub trods: Vec<Trod>, pub paddles: Vec<Paddle> }
impl Being {
    pub fn new(kit: &Kit) -> Being { Being { fig: Figure::new(DEFAULT, &kit.load(), Vec3::ZERO, 0.0, 1.62), home: Vec3::ZERO, q: Quat::IDENTITY, put: Vec3::splat(1e9), fresh: true, eye: Vec3::ZERO, drift: Vec3::ZERO, roll: 0.0, calm: Vec3::ZERO, from: Vec3::ZERO, tried: 0.0, deep: 0.0, air: 0.0, landed: 9.0, known: Default::default(), turn: 0, trods: vec![], paddles: vec![] } }
    /// other solids: the ground may be another too
    pub fn renew(&mut self, turn: u32) { if self.turn != turn || self.known.borrow().len() > 4000 { self.turn = turn; self.known.borrow_mut().clear(); } }
    /// is it time to let him go by himself?
    pub fn gives_up(&self) -> bool { FREED_AFTER.is_some_and(|t| self.tried > t) }
    /// The middle of the trunk is deep in rock: nobody gets there by walking, so the rock has come to him
    pub fn swallowed(&self) -> bool { self.deep > 0.5 }
    /// where the eye is (the body's own world, as `Body::feet`)
    pub fn eye(&self) -> Vec3 { self.eye }
    /// the simulation's origin in the body's own world; how long one has tried in vain (s)
    pub fn origin(&self) -> Vec3 { self.home } pub fn held(&self) -> f32 { self.tried }
    pub fn tilt(&self) -> f32 { self.roll }
    /// the middle of the body, for the block of rock round it (place)
    pub fn middle(&self) -> Vec3 { let c = self.fig.skeleton().cores; self.q * (0.5 * (c[0].0 + c[2].0) + self.home) }

    pub fn step(&mut self, b: &mut Body, a: &Around, h: &Hands, dt: f32) {
        self.trods.clear(); self.paddles.clear(); let mut settled = false;
        // somebody has moved the body, or its down is another
        if self.fresh || b.feet.distance_squared(self.put) > 1e-6 || self.q != b.turn { self.home = b.feet.round(); self.q = b.turn; let v = b.vel; self.fig.settle(b.feet - self.home, b.yaw, b.high.max(0.3)); self.fig.fling(v.clamp_length_max(18.0)); self.eye = self.fig.skeleton().eye + self.home; self.drift = v; self.calm = v; self.fresh = false; self.from = b.feet; self.tried = 0.0; self.deep = 0.0; self.air = 0.0; self.landed = 9.0; settled = true; }
        if (b.feet - self.home).abs().max_element() > FAR { let to = b.feet.round(); self.fig.shift(self.home - to); self.home = to; }
        let home = self.home; let known = &self.known; let kind = |p: Vec3| -> Ground { *known.borrow_mut().entry((p * 10.0).floor().as_ivec3()).or_insert_with(|| (a.kind)(p)) };
        let rock = Place { wide: a.wide, fine: a.fine, q: self.q, home, kind: &kind }; let water = Wet { level: a.level.map(|l| l - home.y), flow: a.stream };
        // --- keys to wishes
        let lying = self.fig.stance() == Stance::Lie; let tight = lying || self.fig.report.stuck > 0.1; let swim = self.fig.swim; let f = facing(b.yaw); let r = f.cross(Vec3::Y); let e = h.hard as i32 as f32;
        // in the water one goes where one looks; in a tight place left and right throw the weight about instead
        let ahead = if swim { Quat::from_rotation_y(b.yaw) * Quat::from_rotation_x(b.pitch) * Vec3::NEG_Z } else { f }; let sideways = if tight && h.ahead != 0.0 { 0.0 } else { h.right };
        let z = self.fig.sizes(); let pace = PACE[h.hard as usize] / (z.walk + (z.run - z.walk) * e);
        let will = Will { go: (ahead * h.ahead + r * sideways).normalize_or(Vec3::ZERO), yaw: b.yaw, pitch: b.pitch, /* where there is no room to jump the key puts an arm ahead */ up: if h.up && !lying { 1.0 } else if swim && (h.stoop || h.lie) { -1.0 } else { 0.0 }, effort: e, small: if h.small || EXHALES_ITSELF && self.fig.report.stuck > 0.3 { 1.0 } else { 0.0 }, low: if h.lie { CRAWL + 0.05 } else if h.stoop { STOOP } else { 9.0 }, side: if h.turn { 1.0 } else { 0.0 }, wiggle: if tight { h.right } else { 0.0 }, ahead: h.up && lying, limp: false, pace };
        self.fig.strong = SWIM; let was_air = self.air; self.fig.step(&rock, &water, &will, dt);
        // --- the public face
        let f = &self.fig; self.air = if f.fall { self.air + dt } else { 0.0 }; let sk = f.skeleton(); let feet = f.feet + home;
        // the eye: on a spring that knows how fast the body goes, so it does not trail behind, but lets the beat of the heels through only softly
        self.calm += (f.vel - self.calm) * (1.0 - (-dt * 8.0).exp()); let to = sk.eye + home; if !settled { let n = (dt / 0.004).ceil().max(1.0); let k = dt / n; for i in 0..n as i32 { let to = to - self.calm * (dt - k * (i + 1) as f32); let a = (to - self.eye) * (NECK * NECK) + (self.calm - self.drift) * (2.0 * NECK); self.drift += a * k; self.eye += self.drift * k; } }
        // no further from the head than a neck is long, and never into the rock
        let off = self.eye - to; if off.length() > 0.12 { self.eye = to + off.normalize() * 0.12; } for _ in 0..3 { let p = self.eye - home; let d = rock.at(p); if d >= OFF { break; } self.eye += rock.grad(p) * (OFF - d).min(0.05); }
        let up = sk.cores[3].1 * Vec3::Y; let look = facing(b.yaw); let lean = up.dot(look.cross(Vec3::Y)).atan2(up.y.max(0.2)); self.roll += ((-lean * 0.35).clamp(-ROLL, ROLL) - self.roll) * (1.0 - (-dt * 5.0).exp());
        let mid = 0.5 * (sk.cores[0].0 + sk.cores[2].0); self.deep = if rock.at(mid) < -0.10 { self.deep + dt } else { 0.0 };
        let tries = will.go != Vec3::ZERO; if feet.distance(self.from) > HELD { self.from = feet; self.tried = 0.0; } else if tries && !swim { self.tried += dt; }
        b.wears(feet, f.vel, self.eye.y - feet.y, f.stride, self.air, f.swim, a.level); self.put = feet;
        // --- what is heard of it, and leaves a mark
        let q = self.q; self.landed += dt; let run = vec2(f.vel.x, f.vel.z).length(); let low = f.stance() != Stance::Upright; let mut landed = self.landed; for t in f.report.touches.iter().filter(|t| t.down) { let (hand, knee) = (t.part == Part::Hand, t.part == Part::Knee);
            let gait = if swim { continue } else if hand && !low { Gait::Climb } else if low { if hand || knee { Gait::Crawl } else { continue } } else if was_air > 0.12 && self.air == 0.0 { if landed < 0.3 { continue; } landed = 0.0; Gait::Land } else if landed < 0.15 { continue } else if run > 3.9 { Gait::Run } else if run < 0.35 { Gait::Halt } else { Gait::Walk };
            self.trods.push(Trod { at: q * (t.at + home), up: q * t.up, ahead: q * t.ahead, left: t.left, gait, speed: if gait == Gait::Land { (f.report.impact.max(was_air * 9.8) * 1.3).min(9.0) } else { run }, ground: kind(q * (t.at + home)), wade: t.wade, knee: low.then_some(knee) }); } self.landed = landed;
        self.paddles.extend(f.report.paddles.iter().map(|p| Paddle { at: q * (p.at + home), vel: q * p.vel, area: p.area, force: q * p.force }));
    }
}
