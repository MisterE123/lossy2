//! The player's body: a skeleton with weight, muscles that pull it towards a pose with limited strength, and a skin that the rock can press (docs/PLAYER.md, chapters 1, 2, 3, 5).
//!
//! How it hangs together. `kind` turns one BodyType and one Load into all lengths, masses and forces. `build` puts the body together. Every 1/120 s: `sense` feels how much room there is and chooses a stance, `pose` gives the wished shape, `gait` moves the limbs (each either stands on a spot of rock or swings to the next), `swim` moves them in water, `drive` turns all wishes into limited forces, and `solve` lets bones and rock decide what comes of it. `tight` knows about breath, being stuck and coming free.
//! There is no second skeleton: what is drawn, heard, printed and pushed through water are these very cores and nodes.
//!
//! What is granted, not simulated: balance. The turning moment that keeps the trunk upright on its feet is limited and only there while the rock carries the body, but it is not billed to the soles. A player who falls over by himself would be true and no fun.
#![allow(dead_code, unused_imports)] // the game does not use it yet: docs/PLAYER.md, step 2
mod guide; pub use guide::Guide; mod climb; mod build; mod drive; mod gait; pub mod kind; mod pose; pub mod rock; mod sense; mod solve; mod swim; mod tight;
#[cfg(test)] mod draw; #[cfg(test)] pub(crate) mod tests;
pub use build::{ankle, ball, elbow, hand, heel, knee, wrist, CHEST, HEAD, PELVIS, WAIST};
pub use kind::{BodyType, Sizes, DEFAULT};
pub use pose::Stance;
pub use rock::{Dry, Pool, Rock, Stuff, Water};
use crate::kit::Load;
use gait::Limb; use glam::*; use solve::{End, Flesh}; use tight::Tight;

pub const GRAVITY: f32 = 9.81;
/// one step, and its substeps
pub const TICK: f32 = 1.0 / 120.0; pub const SUB: usize = 4; pub const H: f32 = TICK / SUB as f32;

/// a part of the skin
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(usize)] pub enum Part { Head, Chest, Back, Belly, Hips, Shoulder, Arm, Elbow, Hand, Thigh, Knee, Shin, Heel, Ball }
pub const PARTS: usize = 14;
impl Part { pub fn trunk(self) -> bool { matches!(self, Part::Head | Part::Chest | Part::Back | Part::Belly | Part::Hips | Part::Shoulder) } }

/// What the player wants. The surroundings decide what it means.
#[derive(Clone, Copy, Debug)]
pub struct Will {
    /// where to, at most 1 long; on the ground only x and z count, in water one goes this very way
    pub go: Vec3,
    /// where one looks (the game's yaw and pitch: 0 is -z, left and up are positive)
    pub yaw: f32, pub pitch: f32,
    /// 1: jump, rise, swim up. -1: sink
    pub up: f32,
    /// 0 at ease, 1 as hard as one can (runs, pushes, wiggles by itself)
    pub effort: f32,
    /// 1: breathe out (in water, to sink). On land he does it by himself where it is tight
    pub small: f32,
    /// no higher than this (height of the eyes, m)
    pub low: f32,
    /// turn sideways: 0 as the gap demands, -1 left shoulder first, 1 right shoulder first
    pub side: f32,
    /// throw the weight to the left (-1) or right (1)
    pub wiggle: f32,
    /// one arm ahead: makes the shoulders 8 cm narrower
    pub ahead: bool,
    /// let go of everything
    pub limp: bool,
    /// how much faster than a real body on open ground (1: true walking pace)
    pub pace: f32 }
impl Default for Will { fn default() -> Self { Will { go: Vec3::ZERO, yaw: 0.0, pitch: 0.0, up: 0.0, effort: 0.0, small: 0.0, low: 9.0, side: 0.0, wiggle: 0.0, ahead: false, limp: false, pace: 1.0 } } }

/// a part came down on the rock (down), or slides over it under load
#[derive(Clone, Copy, Debug)] pub struct Touch { pub part: Part, pub left: bool, pub down: bool, pub at: Vec3, /// out of the ground; the way the toes or fingers point
    pub up: Vec3, pub ahead: Vec3, /// N; m/s it came down with; m/s it slides
    pub load: f32, pub speed: f32, pub slip: Vec3, pub ground: u8, /// depth of water there
    pub wade: f32 }
/// a limb in the water: where, how fast, how much of it stands against the water (m2), and the force it puts on the water (N)
#[derive(Clone, Copy, Debug, Default)] pub struct Paddle { pub at: Vec3, pub vel: Vec3, pub area: f32, pub force: Vec3 }
/// what the body did in the last call of `step`
#[derive(Clone, Debug, Default)] pub struct Report { pub touches: Vec<Touch>, pub paddles: Vec<Paddle>, /// J the muscles gave
    pub work: f32, /// m/s: the hardest stop of the trunk
    pub impact: f32, /// 0..1: how much room the chest has to breathe
    pub freedom: f32, /// 0..1: how much of a usual breath he gets where he is, and how hard he works (life::Breath asks for both)
    pub gets: f32, pub strain: f32, /// 0..1 how much of the skin is under water
    pub wet: f32, /// N on each part of the skin (index: Part)
    pub pressure: [f32; PARTS], /// 0 free, 1 held fast although one pushes; and which part holds
    pub stuck: f32, pub held_by: Option<Part>, /// how often the rock was asked for its distance
    pub asked: u32 }

pub struct Figure {
    /// the public face (as play::Body has it): the ground under the body, the speed of its middle, the eyes over the feet, m walked (for the beat of the steps), in the air, hands carry it up, afloat, the water's surface, how deep the knees gave
    pub feet: Vec3, pub vel: Vec3, pub high: f32, pub stride: f32, pub fall: bool, pub climb: bool, pub swim: bool, pub level: Option<f32>, pub dip: f32,
    /// from the body's upright world to the place: the body never reads it, it works in its own world where up is y
    pub turn: Quat, /// how much stronger the strokes are than a real swimmer's (1: true)
    pub strong: f32, pub sheer: bool, arms: climb::Arms,
    pub report: Report,
    sizes: Sizes, body: Flesh, was: Snap, limbs: [Limb; 4], tight: Tight, wish: drive::Wish, feel: sense::Sense,
    stance: Stance, since: f32,
    /// the way the trunk faces; how far it is turned sideways (-1..1); the last way one went
    yaw: f32, side: f32, path: Vec3,
    /// 0 empty, 1 full; how hard the muscles hold; seconds still limp; seconds a jump has been going
    breath: f32, tone: f32, limp: f32, jump: Option<f32>, asked_up: bool,
    /// how much of the weight the rock carries (0..1), seconds without it, the fastest fall since
    support: f32, air: f32, speed: Vec3,
    /// where in the stroke; how much of the body lies in water; how flat one swims
    stroke: f32, sunk: f32, flat: f32,
    leading: bool, left: f32, ticks: u64 }
/// all places at one moment, to draw between two steps
#[derive(Clone, Copy)] struct Snap { cores: [(Vec3, Quat); 4], nodes: [Vec3; 14] }

impl Figure {
    /// standing (or, under a roof, as low as `high` says: height of the eyes) with the ground at `feet`
    pub fn new(kind: BodyType, load: &Load, feet: Vec3, yaw: f32, high: f32) -> Figure {
        let sizes = kind.sizes(load); let body = build::flesh(&sizes); let snap = Snap { cores: [(Vec3::ZERO, Quat::IDENTITY); 4], nodes: [Vec3::ZERO; 14] };
        let mut f = Figure { feet, vel: Vec3::ZERO, high, stride: 0.0, fall: false, climb: false, swim: false, level: None, dip: 0.0, turn: Quat::IDENTITY, strong: 1.0, sheer: false, arms: Default::default(), report: Report { freedom: 1.0, gets: 1.0, ..Default::default() }, tight: Tight::new(&body), sizes, body, was: snap, limbs: gait::limbs(), wish: drive::Wish::default(), feel: sense::Sense::default(), stance: Stance::Upright, since: 9.0, yaw, side: 0.0, path: Vec3::ZERO, breath: 0.5, tone: 1.0, limp: 0.0, jump: None, asked_up: false, support: 1.0, air: 0.0, speed: Vec3::ZERO, stroke: 0.0, sunk: 0.0, flat: 0.0, leading: false, left: 0.0, ticks: 0 };
        f.settle(feet, yaw, high); f }
    /// gear changed: the same body in the same place with other sizes. Speeds stay
    pub fn wear(&mut self, load: &Load) { let old = Figure::new(self.sizes.kind, load, self.feet, self.yaw, self.high); let mut new = old.body; for k in 0..4 { let c = &self.body.cores[k]; let n = &mut new.cores[k]; n.x = c.x; n.q = c.q; n.v = c.v; n.w = c.w; } for k in 0..14 { new.nodes[k].x = self.body.nodes[k].x; new.nodes[k].v = self.body.nodes[k].v; } self.sizes = old.sizes; self.tight.fit(&new); self.body = new; }
    /// set down here at rest
    pub fn settle(&mut self, feet: Vec3, yaw: f32, high: f32) {
        self.arms.holds = [None;2]; self.climb = false; let z = self.sizes; let room = high + 0.16; self.stance = sense::stance(None, room); let p = pose::fit(&z, self.stance, room); self.yaw = yaw; self.feel.reset(room, feet.y); self.path = Vec3::ZERO; self.side = 0.0; self.speed = Vec3::ZERO; self.limp = 0.0; self.jump = None; self.air = 0.0; self.support = 1.0; self.left = 0.0;
        let ahead = facing(yaw); let c = pose::chain(&z, Vec3::ZERO, yaw, &p.lean, 0.0); let off = if self.stance == Stance::Upright { let m: f32 = z.core.iter().sum(); let mid = c.iter().zip(z.core).map(|(c, m)| c.0 * m).sum::<Vec3>() / m; vec3(-mid.x, 0.0, -mid.z) } else { Vec3::ZERO };
        for k in 0..4 { let b = &mut self.body.cores[k]; b.x = feet + off + Vec3::Y * p.hip + c[k].0; b.q = c[k].1; b.v = Vec3::ZERO; b.w = Vec3::ZERO; }
        gait::plant(self, feet.y, ahead); for n in &mut self.body.nodes { n.v = Vec3::ZERO; } self.was = self.snap(); self.show(1.0); }
    /// all speeds are this one: a body that comes out of a flight, or whose down has just become another
    pub fn fling(&mut self, v: Vec3) { for c in &mut self.body.cores { c.v = v; } for n in &mut self.body.nodes { n.v = v; } self.speed = level(v); self.vel = v; }
    /// The same moment, told from another origin (everything lies `by` further on). A step is so short that far from the origin the last digit of a place is already a speed: at 1 km 3 cm/s. So whoever goes far moves the origin along
    pub fn shift(&mut self, by: Vec3) { for h in self.arms.holds.iter_mut().flatten() { h.at += by; } let b = &mut self.body; for c in &mut b.cores { c.x += by; } for n in &mut b.nodes { n.x += by; } b.shift(by); for c in &mut self.was.cores { c.0 += by; } for n in &mut self.was.nodes { *n += by; } for l in &mut self.limbs { l.shift(by); } for a in &mut self.wish.aims { a.x += by; }
        if self.wish.hip.is_finite() { self.wish.hip += by.y; } self.feel.ground += by.y; if let Some(f) = &mut self.feel.floor { *f += by.y; } if let Some(l) = &mut self.level { *l += by.y; } self.tight.shift(by); self.feet += by; }
    pub fn sizes(&self) -> &Sizes { &self.sizes }
    pub fn stance(&self) -> Stance { self.stance }
    /// 0 lungs empty, 1 full
    pub fn breath(&self) -> f32 { self.breath }
    /// which way the trunk faces
    pub fn faces(&self) -> f32 { self.yaw }

    /// The body lives on by dt seconds. Fixed steps inside; what is left over is carried to the next call.
    pub fn step(&mut self, rock: &dyn Rock, water: &dyn Water, will: &Will, dt: f32) {
        self.report.touches.clear(); self.report.paddles.clear(); self.report.work = 0.0; self.report.impact = 0.0; self.report.asked = 0;
        self.left += dt.clamp(0.0, 0.1); while self.left >= TICK - 1e-6 { self.left = (self.left - TICK).max(0.0); self.tick(rock, water, will); } self.show(self.left / TICK); }
    fn tick(&mut self, rock: &dyn Rock, water: &dyn Water, will: &Will) {
        self.was = self.snap(); self.sense(rock, water, will); self.breathe(will); self.gait(rock, will); if self.stance == Stance::Swim { self.strokes(will); } self.wishes(rock, will); self.reach(rock, will);
        for s in &mut self.body.skins { s.grips = false; } for l in &self.limbs { if l.state != gait::State::Stands { continue; }
            // held fast, one lets go with the hand or foot that only props against one's own way
            let props = self.tight.held > 0.3 && Self::skins_of(l).iter().any(|s| self.body.skins[*s].hold.dot(self.wish.go.normalize_or_zero()) < -15.0);
            // toes at the end of a straight leg are dragged along: held fast they would tie one to the spot
            let dragged = l.tip == gait::Tip::Toe && self.body.pos(self.hip(l.s)).distance(self.body.nodes[ankle(l.s)].x) > 0.97 * self.sizes.leg_long(); for s in Self::skins_of(l) { let s = &mut self.body.skins[s]; s.grips = !(dragged || props); s.bumps = dragged || props; } }
        for k in 2..4 { let l = self.limbs[k]; let free = !self.body.skins[Self::skins_of(&l)[1]].grips; self.pin(k, free); }
        self.report.asked += self.body.look(rock, self.sizes.load.sole, self.sizes.load.grip, self.level);
        let ease = self.tight.ease; let before = self.body.cores[CHEST].v; for n in 0..SUB { self.drive(water, n); if self.climb { self.haul(); } self.body.substep(ease); }
        self.report.impact = self.report.impact.max((self.body.cores[CHEST].v - before).length()); self.after(will); self.ticks += 1; }

    fn snap(&self) -> Snap { Snap { cores: std::array::from_fn(|k| (self.body.cores[k].x, self.body.cores[k].q)), nodes: std::array::from_fn(|k| self.body.nodes[k].x) } }
    /// the public face, at this share of the way from the last step to this one
    fn show(&mut self, t: f32) { let head = self.core(HEAD, t); self.vel = self.body.middle().1;
        let mid = self.core(PELVIS, t).0.lerp(self.core(CHEST, t).0, 0.4); self.feet = vec3(mid.x, self.feel.ground, mid.z); self.high = (head.0 + head.1 * self.sizes.eye_in()).y - self.feet.y; }
    /// where a core is and how it is turned, this share (0..1) of the way from the last step to this one; the game takes `ago`
    fn core(&self, k: usize, t: f32) -> (Vec3, Quat) { let (a, b) = (self.was.cores[k], (self.body.cores[k].x, self.body.cores[k].q)); (a.0.lerp(b.0, t), a.1.slerp(b.1, t)) }
    /// all of the skeleton as it stands now, for whoever draws it
    pub fn skeleton(&self) -> Skeleton { let t = self.left / TICK; let z = &self.sizes; let now = self.snap(); let n = |i: usize| self.was.nodes[i].lerp(now.nodes[i], t); let c: [(Vec3, Quat); 4] = std::array::from_fn(|k| self.core(k, t));
        Skeleton { cores: c, eye: c[HEAD].0 + c[HEAD].1 * z.eye_in(), hips: std::array::from_fn(|s| c[PELVIS].0 + c[PELVIS].1 * z.hip_in(s)), shoulders: std::array::from_fn(|s| c[CHEST].0 + c[CHEST].1 * z.shoulder_in(s, self.tight.raise[s])), nodes: std::array::from_fn(n) } }
    fn hip(&self, s: usize) -> End { End::Core(PELVIS, self.sizes.hip_in(s)) }
    fn shoulder(&self, s: usize) -> End { End::Core(CHEST, self.sizes.shoulder_in(s, self.tight.raise[s])) }
}
/// The joints as simulated: cores (middle, turn) pelvis, waist, chest, head; nodes by `elbow(side)`, `wrist`, `hand`, `knee`, `ankle`, `heel`, `ball`
#[derive(Clone, Copy, Debug)] pub struct Skeleton { pub cores: [(Vec3, Quat); 4], pub eye: Vec3, pub hips: [Vec3; 2], pub shoulders: [Vec3; 2], pub nodes: [Vec3; 14] }
/// ahead for this yaw, on the level
pub fn facing(yaw: f32) -> Vec3 { vec3(-yaw.sin(), 0.0, -yaw.cos()) }
fn level(v: Vec3) -> Vec3 { vec3(v.x, 0.0, v.z) }
/// the short way round from a to b
fn round(a: f32, b: f32) -> f32 { use std::f32::consts::PI; (b - a + PI).rem_euclid(2.0 * PI) - PI }
