//! Tight places: breath, what presses, what holds, and why nobody is ever held for good (docs/PLAYER.md, chapter 2).
use super::{build::*, solve::*, *};
use std::collections::VecDeque;

/// one spot of cloth caught on sharp rock: where, and which way it went on
#[derive(Clone, Copy, Debug)] struct Snag { skin: usize, at: Vec3, way: Vec3 }
/// N a snag holds; how far back it lets go; how far cloth slides over sharp rock before it catches
const HOLDS: f32 = 150.0; const BACK: f32 = 0.03; const CATCH: f32 = 0.30;

#[derive(Clone, Debug)]
pub struct Tight {
    /// places of the soft skin (chest and belly) with a half breath
    rest: Vec<Vec3>,
    /// the way in, every 5 cm, the last 3 m of it
    way: VecDeque<Vec3>,
    /// share of the friction that is left of all that does not grip on purpose; seconds of trying without getting on; seconds held fast
    pub ease: f32, pub tried: f32, pub held: f32,
    /// how far each arm is out ahead, its shoulder with it
    pub raise: [f32; 2], /// 0..1: this limb (the shoulder counts with its arm) has run into rock ahead
    pub bump: [f32; 4], snag: Option<Snag>, slid: f32, last: Vec3, /// m/s one comes on the way one wants, over the last half second: a body that struggles shakes, and shaking is not getting on
    pace: Vec3, /// N the limbs pushed the trunk along with last
    pub drive: Vec3, /// 1: he lets his breath out by himself, to get through
    pub out: f32 }
impl Tight {
    pub fn new(b: &Flesh) -> Tight { let mut t = Tight { rest: vec![], way: VecDeque::with_capacity(64), ease: 1.0, tried: 0.0, held: 0.0, raise: [0.0; 2], bump: [0.0; 4], snag: None, slid: 0.0, last: Vec3::ZERO, pace: Vec3::ZERO, drive: Vec3::ZERO, out: 0.0 }; t.fit(b); t }
    pub fn shift(&mut self, by: Vec3) { for p in &mut self.way { *p += by; } if let Some(s) = &mut self.snag { s.at += by; } self.last += by; }
    pub fn push(&mut self, f: Vec3) { self.drive = f; }
    pub fn fit(&mut self, b: &Flesh) { self.rest = b.skins[..SOFT].iter().map(|s| match s.on { On::End(End::Core(_, o)) => o, _ => Vec3::ZERO }).collect(); }
}
impl Figure {
    /// how full the lungs could get where he lies (0 to 1): the ribs go out in front and behind until rock stops them, and they press a few millimetres against it
    fn room_to_breathe(&self) -> f32 { let mut gap = [0.03f32; 2]; for k in 0..16 { let s = &self.body.skins[k]; if s.near && self.tight.rest[k].z.abs() > 0.02 { let g = &mut gap[(s.part == Part::Back) as usize]; *g = g.min((s.n.dot(self.body.spot(s.on)) - s.c).max(-0.03)); } } (self.breath + (gap[0] + gap[1] + 0.003) / (2.0 * self.sizes.breath)).clamp(0.0, 1.0) }
    /// lungs, and what they do to the chest; the belly keeps its volume: what is pressed in at one place comes out at another
    pub(super) fn breathe(&mut self, will: &Will) {
        let t = self.ticks as f32 * TICK; let under = self.level.is_some_and(|l| l > self.body.cores[HEAD].x.y + 0.05);
        // He breathes by himself, in when he can. Held or pressed on his way, on land, he lets his breath out, until there is room again for half a chest; no key asks for it, and it may cost him: see `gets`
        let top = self.room_to_breathe(); let going = level(will.go).length() > 0.05 && self.limp <= 0.0; let land = !under && !self.swim;
        let tight = land && going && (self.report.stuck > 0.1 || self.report.freedom < 0.98 || self.tight.out > 0.0 && top < 0.5); self.tight.out = (self.tight.out + if tight { 4.0 } else { -2.0 } * TICK).clamp(0.0, 1.0);
        let strain = if going { 0.3 + 0.7 * will.effort.clamp(0.0, 1.0) } else { 0.0 }; self.report.strain = strain; self.report.gets = if under { 0.0 } else { /* ribs that cannot move leave the belly, which is an eighth of a breath */ ((top / 0.24).min(1.0) * (1.0 - 0.7 * self.tight.out)).max(0.12) };
        let want = if will.small > 0.0 { 0.5 * (1.0 - will.small) } else if will.up < 0.0 && self.swim { 0.0 } else if under { self.breath } else if self.swim { 0.92 + 0.08 * (t * 1.6).sin() } else if self.tight.out > 0.5 { 0.0 } else { let free = 0.5 + 0.12 * (t * 1.7).sin(); /* no room for that: quick and shallow, as far as the rock lets the ribs go */ free.min((top - 0.05 + 0.05 * (t * 3.4).sin()).max(0.0)) };
        self.breath += (want - self.breath).clamp(-1.4 * TICK, 1.1 * TICK); self.breath = self.breath.clamp(0.0, 1.0);
        let swell = self.sizes.breath * (self.breath - 0.5); let (mut p, mut n) = (0.0, 0.0f32); for s in &self.body.skins[16..SOFT] { p += s.press; n += 1.0; } let bulge = p / n;
        for k in 0..SOFT { let r = self.tight.rest[k]; let mut o = r; if k < 16 { if r.z.abs() > 0.02 { o.z += r.z.signum() * swell; } } else { let s = &self.body.skins[k]; let out = (bulge - s.press).max(0.0); o += vec3(r.x, 0.0, r.z).normalize_or(Vec3::ZERO) * out; } if let On::End(End::Core(_, at)) = &mut self.body.skins[k].on { *at = o; } }
        // an arm goes ahead: asked for, or because it swims or crawls flat anyway. The left one leaves the right hand its lamp
        for s in 0..2 { let to = if will.ahead && s == 0 && self.stance != Stance::Swim { 1.0 } else { 0.0 }; self.tight.raise[s] += (to - self.tight.raise[s]).clamp(-2.0 * TICK, 2.0 * TICK); let o = self.sizes.shoulder_in(s, self.tight.raise[s]); let e = End::Core(CHEST, o); self.body.skins[SOFT + 16 + s].on = On::End(e); self.body.skins[arm_skin(s)].on = On::Mid(e, End::Node(elbow(s)), 0.55);
            self.body.bones[bone(s, 0)].a = e; self.body.bones[bone(s, 8)].a = e; self.body.hinges[s].a = e; } }

    /// after each step: who presses, who holds, and what that means
    pub(super) fn after(&mut self, will: &Will) {
        let (mid, vel) = self.body.middle(); let go = if self.stance == Stance::Swim { will.go } else { level(will.go) }; let going = go.length() > 0.05 && self.limp <= 0.0; let dir = go.normalize_or(Vec3::ZERO); self.tight.pace += (vel - self.tight.pace) * (TICK / 0.4); let along = self.tight.pace.dot(dir);
        let r = &mut self.report; r.pressure = [0.0; PARTS]; let mut worst = (0.0, None); let mut pressed = [0.0f32; 2]; let mut wet = 0.0; let mut carried = 0.0; let (mut out, mut all) = (Vec3::ZERO, 0.0);
        for s in &self.body.skins { r.pressure[s.part as usize] += s.load; if s.near { carried += s.load * s.n.y; let hold = s.load * (s.mu * if s.n.y > 0.5 { 0.25 } else { 1.0 } + 2.0 * (-s.n.dot(dir)).max(0.0)); /* what stands in the way, or presses from above or the side, holds one; the floor one lies on does not */ if !s.grips { out += s.n * s.load; all += s.load; } if s.part.trunk() && hold > worst.0 { worst = (hold, Some(s.part)); } } if self.level.is_some_and(|l| l > self.body.spot(s.on).y) { wet += 1.0; } }
        // creeping, an elbow or a shoulder that meets the edge of a hole is drawn in, and the body goes a little to the other side
        let low = matches!(self.stance, Stance::Lie | Stance::Crawl); let right = facing(self.yaw).cross(Vec3::Y); let mut hit = [0.0f32; 4]; for k in 0..self.body.skins.len() { let s = &self.body.skins[k]; let bumps = low && s.near && !s.grips && s.load > 15.0 && -s.n.dot(dir) > 0.7; if bumps { let x = (self.body.spot(s.on) - mid).dot(right); if x.abs() > 0.05 { hit[(x > 0.0) as usize + if matches!(s.part, Part::Thigh | Part::Knee | Part::Shin | Part::Heel | Part::Ball) { 2 } else { 0 }] = 1.0; } } self.body.skins[k].bumps = bumps; }
        for s in 0..4 { let b = &mut self.tight.bump[s]; *b += (hit[s] - *b).clamp(-0.5 * TICK, 4.0 * TICK); }
        let r = &mut self.report; for k in 0..16 { let s = &self.body.skins[k]; if self.tight.rest[k].z.abs() > 0.02 { let f = (s.part == Part::Back) as usize; pressed[f] = pressed[f].max(s.press); } }
        r.wet = wet / self.body.skins.len() as f32; let give = self.sizes.chest.deep - self.sizes.chest_least; r.freedom = if pressed[0] > 0.004 && pressed[1] > 0.004 { 1.0 - ((pressed[0] + pressed[1]) / give).min(1.0) } else { 1.0 };
        self.support += ((carried / self.sizes.weight()).clamp(0.0, 1.0) - self.support) * 0.12;
        let trunk: f32 = self.body.skins.iter().filter(|s| !s.grips).map(|s| s.load * s.mu).sum(); let t = &mut self.tight;
        // held fast: one pushes, the trunk is gripped, nothing moves
        let fast = going && trunk > 40.0 && along < 0.04; t.held = if fast { t.held + TICK } else { (t.held - 3.0 * TICK).max(0.0) }; r.stuck = ((t.held - 0.25) / 0.5).clamp(0.0, 1.0); r.held_by = if r.stuck > 0.0 { worst.1.or(r.held_by) } else { None };
        // Rule 1: the way that let one in lets one out. Nobody is wedged in harder than by his own strength, and what is pressed in like a cork helps to push him out again; so on the way back, or wherever the rock itself pushes him, his skin never holds him with more than 60 % of what his limbs can do.
        // Rule 2: whoever keeps trying gets loose by and by, whichever way
        if t.way.back().is_none_or(|p| p.distance(mid) > 0.05) { if let Some(k) = t.way.iter().rposition(|p| p.distance(mid) < 0.04) { t.way.truncate(k + 1); } else { t.way.push_back(mid); if t.way.len() > 60 { t.way.pop_front(); } } }
        let n = t.way.len(); let back = going && n > 3 && (t.way[n - (n - 1).min(8)] - mid).normalize_or(Vec3::ZERO).dot(dir) > 0.3 || going && all > 40.0 && level(out).dot(dir) > 0.03 * all;
        t.tried = if fast { t.tried + TICK } else if along > 0.08 || trunk < 5.0 { (t.tried - 4.0 * TICK).max(0.0) } else { t.tried }; let most = 0.6 * self.sizes.creep[0]; t.ease = (1.0 - 0.4 * (t.tried / 40.0).min(1.0)) * if back { 0.6f32.min(most / trunk.max(1.0)) } else { 1.0 };
        // sharp rock catches cloth, but never on the way back
        if self.sizes.load.snag > 0.0 { if t.snag.is_none() && !back { let sharp = (0..SOFT + 16).find(|k| { let s = &self.body.skins[*k]; s.near && s.stuff.jag > 0.5 && s.load > 20.0 }); if let Some(k) = sharp { t.slid += mid.distance(t.last).min(0.05); if t.slid > CATCH / (0.5 + self.sizes.load.snag) && dir != Vec3::ZERO { t.snag = Some(Snag { skin: k, at: self.body.spot(self.body.skins[k].on), way: dir }); t.slid = 0.0; } } }
            if let Some(s) = t.snag { let off = (self.body.spot(self.body.skins[s.skin].on) - s.at).dot(s.way); if off < -BACK || off > 0.12 || back || !self.body.skins[s.skin].near { t.snag = None; } else if off > 0.0 { let f = s.way * (-HOLDS * (off / 0.02).min(1.0) * TICK); let on = self.body.skins[s.skin].on; self.body.spot_kick(on, f); } } }
        t.last = mid;
        self.touches(); self.balance(); }
    /// what slides over the rock under load is told to whoever draws marks or makes the sound of it; what came down new, gait.rs has told already
    fn touches(&mut self) { if self.ticks % 4 != 0 { return; } for s in &self.body.skins { if !s.near || s.load < 30.0 || s.slip < 0.03 { continue; } let v = self.body.spot_vel(s.on); let v = v - s.n * v.dot(s.n); let p = self.body.spot(s.on) - s.n * s.r; self.report.touches.push(Touch { part: s.part, left: s.left, down: false, at: p, up: s.n, ahead: v.normalize_or(Vec3::Z), load: s.load, speed: 0.0, slip: v, ground: s.stuff.ground, wade: self.level.map_or(0.0, |l| (l - p.y).max(0.0)) }); } }
}
