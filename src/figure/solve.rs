//! The mechanics, knowing nothing of people: solid cores, nodes (points with mass), bones of fixed length, joints with limits, and a soft skin that meets the rock. XPBD with small steps (Macklin 2019: many substeps, one pass each).
//! Two rules keep it honest: whatever pushes one thing pushes another back (or the rock, and then it is reported as load), and friction acts on positions, so that a wedged body truly holds and does not creep.
use super::{rock::*, Part, H, SUB};
use glam::*;

/// a solid piece of the trunk
#[derive(Clone, Copy, Debug)]
pub struct Core { pub x: Vec3, pub q: Quat, pub v: Vec3, /// turning, rad/s
    pub w: Vec3, pub m: f32, /// moments of inertia about its own axes
    pub i: Vec3, px: Vec3, pq: Quat }
impl Core {
    /// a box of these measures
    pub fn new(m: f32, size: Vec3) -> Core { let s = size * size; Core { x: Vec3::ZERO, q: Quat::IDENTITY, v: Vec3::ZERO, w: Vec3::ZERO, m, i: vec3(s.y + s.z, s.x + s.z, s.x + s.y) * m / 12.0, px: Vec3::ZERO, pq: Quat::IDENTITY } }
    pub fn at(&self, o: Vec3) -> Vec3 { self.x + self.q * o }
    pub fn speed(&self, p: Vec3) -> Vec3 { self.v + self.w.cross(p - self.x) }
    pub fn unturn(&self, t: Vec3) -> Vec3 { self.q * ((self.q.conjugate() * t) / self.i) }
    /// kg m2 about this axis
    pub fn about(&self, axis: Vec3) -> f32 { let a = self.q.conjugate() * axis; (a * a * self.i).element_sum() }
    fn turn(&mut self, a: Vec3) { let d = Quat::from_xyzw(a.x * 0.5, a.y * 0.5, a.z * 0.5, 0.0) * self.q; self.q = (self.q + d).normalize(); }
}
#[derive(Clone, Copy, Debug)] pub struct Node { pub x: Vec3, pub v: Vec3, pub m: f32, p: Vec3 }
impl Node { pub fn new(m: f32) -> Node { Node { x: Vec3::ZERO, v: Vec3::ZERO, m, p: Vec3::ZERO } } }

/// something a bone can end in or a force can take hold of: a place on a core, or a node
#[derive(Clone, Copy, Debug)] pub enum End { Core(usize, Vec3), Node(usize) }
/// a bone (lo = hi), a rope (lo = 0) or a stop (hi = infinite) between two ends
#[derive(Clone, Copy, Debug)] pub struct Bone { pub a: End, pub b: End, pub lo: f32, pub hi: f32 }
/// two cores joined in a ball joint, and how far they may turn against each other about right, up and back (radians, from the first to the second)
#[derive(Clone, Copy, Debug)] pub struct Joint { pub a: usize, pub b: usize, pub oa: Vec3, pub ob: Vec3, pub lo: Vec3, pub hi: Vec3 }
/// a knee or elbow bends one way only: `mid` stays on the side `way` of the line from a to c. A knee that points outwards must not point backwards as well: on the side `front` it stays too, but for `slack` m (zero: no such stop)
#[derive(Clone, Copy, Debug)] pub struct Hinge { pub a: End, pub mid: usize, pub c: usize, pub way: Vec3, pub front: Vec3 }
/// so far behind the line from hip to ankle a knee may come, turned outwards (m)
const SLACK: f32 = 0.05;

/// where a spot of skin sits: on an end, or part of the way between two
#[derive(Clone, Copy, Debug)] pub enum On { End(End), Mid(End, End, f32) }
/// One spot of skin: a ball of radius r which the rock presses in. `soft` is m/N (0: hard); more than `give` it never yields.
#[derive(Clone, Copy, Debug)]
pub struct Skin { pub on: On, pub r: f32, pub part: Part, pub left: bool, pub soft: f32, pub give: f32,
    /// the rock before it as a plane: n . p = c is where the skin just touches. near: is there any
    pub n: Vec3, pub c: f32, pub near: bool, pub stuff: Stuff, pub mu: f32,
    /// set by the gait for a foot that stands: where it was put, the rock's normal there, and the N with which toes and calf keep it down. As long as this is set the rock before this skin is that plane and no other: a planted foot is held to its place, not led there again and again
    pub plant: Option<(Vec3, Vec3, f32)>,
    /// where it holds on to the rock
    pub anchor: Vec3, pub held: bool,
    /// a sole, knee or palm one stands on: it holds on purpose, and keeps all its friction when the rest is eased
    pub grips: bool,
    /// it has run into something that stands in the way: one does not press on there, one takes it back a little, so it slides off easily
    pub bumps: bool,
    /// N, smoothed; how far pressed in; m/s it slides
    pub load: f32, pub press: f32, pub slip: f32, /// N along the rock with which it holds the body back or bears it on, smoothed
    pub hold: Vec3,
    /// where the plane was last taken
    seen: Vec3, p0: Vec3 }
impl Skin { pub fn new(on: On, r: f32, part: Part, left: bool, soft: f32, give: f32) -> Skin { Skin { on, r, part, left, soft, give, n: Vec3::Y, c: 0.0, near: false, stuff: Stuff::default(), mu: 0.0, plant: None, anchor: Vec3::ZERO, held: false, grips: false, bumps: false, load: 0.0, press: 0.0, slip: 0.0, hold: Vec3::ZERO, seen: Vec3::splat(1e9), p0: Vec3::ZERO } } }

pub struct Flesh { pub cores: [Core; 4], pub nodes: [Node; 14], pub joints: [Joint; 3], pub bones: Vec<Bone>, pub hinges: [Hinge; 4], pub skins: Vec<Skin> }

/// the fastest anything goes, m/s: 4 cm in a substep. Cave floors are thicker than that, and a fall of 18 m ends slower
const FASTEST: f32 = 0.04 / H;
/// a skin spot that has gone less than this since the last look keeps the way out it found then
const SAME: f32 = 0.004;

/// What is on the wrong side of a stop, a hinge or the rock comes back no faster than this (m in a substep; radians). Otherwise a wish that jumps (another stance, a rock face seen anew) would turn a few centimetres into the speed of a shot
const BACK: f32 = 1.5 * H; const UNBEND: f32 = 5.0 * H;

impl Flesh {
    pub fn pos(&self, e: End) -> Vec3 { match e { End::Core(i, o) => self.cores[i].at(o), End::Node(i) => self.nodes[i].x } }
    pub fn vel(&self, e: End) -> Vec3 { match e { End::Core(i, o) => { let c = &self.cores[i]; c.v + c.w.cross(c.q * o) } End::Node(i) => self.nodes[i].v } }
    fn before(&self, e: End) -> Vec3 { match e { End::Core(i, o) => { let c = &self.cores[i]; c.px + c.pq * o } End::Node(i) => self.nodes[i].p } }
    /// 1 / the mass one feels pushing there along n
    fn ease(&self, e: End, n: Vec3) -> f32 { match e { End::Core(i, o) => { let c = &self.cores[i]; let t = (c.q * o).cross(n); 1.0 / c.m + t.dot(c.unturn(t)) } End::Node(i) => 1.0 / self.nodes[i].m } }
    fn shove(&mut self, e: End, j: Vec3) { match e { End::Core(i, o) => { let c = &mut self.cores[i]; let t = c.unturn((c.q * o).cross(j)); c.x += j / c.m; c.turn(t); } End::Node(i) => { let n = &mut self.nodes[i]; n.x += j / n.m; } } }
    /// a push of j newton seconds
    pub fn kick(&mut self, e: End, j: Vec3) { match e { End::Core(i, o) => { let c = &mut self.cores[i]; c.w += c.unturn((c.q * o).cross(j)); c.v += j / c.m; } End::Node(i) => { let n = &mut self.nodes[i]; n.v += j / n.m; } } }
    pub fn spot(&self, on: On) -> Vec3 { match on { On::End(e) => self.pos(e), On::Mid(a, b, t) => self.pos(a).lerp(self.pos(b), t) } }
    pub fn spot_vel(&self, on: On) -> Vec3 { match on { On::End(e) => self.vel(e), On::Mid(a, b, t) => self.vel(a).lerp(self.vel(b), t) } }
    fn spot_before(&self, on: On) -> Vec3 { match on { On::End(e) => self.before(e), On::Mid(a, b, t) => self.before(a).lerp(self.before(b), t) } }
    fn spot_ease(&self, on: On, n: Vec3) -> f32 { match on { On::End(e) => self.ease(e, n), On::Mid(a, b, t) => (1.0 - t) * (1.0 - t) * self.ease(a, n) + t * t * self.ease(b, n) } }
    fn spot_shove(&mut self, on: On, j: Vec3) { match on { On::End(e) => self.shove(e, j), On::Mid(a, b, t) => { self.shove(a, j * (1.0 - t)); self.shove(b, j * t); } } }
    pub fn spot_kick(&mut self, on: On, j: Vec3) { match on { On::End(e) => self.kick(e, j), On::Mid(a, b, t) => { self.kick(a, j * (1.0 - t)); self.kick(b, j * t); } } }

    pub fn shift(&mut self, by: Vec3) { for s in &mut self.skins { if s.near { s.c += s.n.dot(by); } s.anchor += by; s.seen += by; if let Some(p) = &mut s.plant { p.0 += by; } } }
    pub fn mass(&self) -> f32 { self.cores.iter().map(|c| c.m).sum::<f32>() + self.nodes.iter().map(|n| n.m).sum::<f32>() }
    /// middle of mass and its speed
    pub fn middle(&self) -> (Vec3, Vec3) { let (mut m, mut x, mut v) = (0.0, Vec3::ZERO, Vec3::ZERO); for c in &self.cores { m += c.m; x += c.x * c.m; v += c.v * c.m; } for n in &self.nodes { m += n.m; x += n.x * n.m; v += n.v * n.m; } (x / m, v / m) }
    /// J of movement
    pub fn energy(&self) -> f32 { self.cores.iter().map(|c| { let w = c.q.conjugate() * c.w; 0.5 * c.m * c.v.length_squared() + 0.5 * (w * w * c.i).element_sum() }).sum::<f32>() + self.nodes.iter().map(|n| 0.5 * n.m * n.v.length_squared()).sum::<f32>() }

    /// Look at the rock before every spot of skin: once for all substeps of a step, as a plane.
    pub fn look(&mut self, rock: &dyn Rock, sole: f32, grip: f32, water: Option<f32>) -> u32 {
        let mut asked = 0; let ahead = H * SUB as f32;
        for k in 0..self.skins.len() {
            if let Some((at, n, _)) = self.skins[k].plant { let new = !self.skins[k].near || self.skins[k].seen != at; let s = &mut self.skins[k]; if new { s.stuff = rock.stuff(at); asked += 1; if water.is_some_and(|l| l > at.y) { s.stuff.wet = 1.0; } s.mu = friction(&s.stuff, s.part, sole, grip); s.anchor = at; } s.n = n; s.c = n.dot(at); s.near = true; s.held = true; s.seen = at; continue; }
            let on = self.skins[k].on; let p = self.spot(on); let v = self.spot_vel(on).length(); let s = &mut self.skins[k];
            // far off, it is enough to know that it cannot have come near since
            if !s.near && p.distance(s.seen) + v * ahead + 0.01 < s.c { continue; }
            let d = rock.at(p); asked += 1;
            if d - s.r > v * ahead + 0.02 { if s.near { s.load = 0.0; s.press = 0.0; s.slip = 0.0; } s.near = false; s.held = false; s.seen = p; s.c = d - s.r; continue; }
            if !s.near || p.distance(s.seen) > SAME { s.n = rock.grad(p); s.stuff = rock.stuff(p); asked += 3; s.seen = p; if water.is_some_and(|l| l > p.y) { s.stuff.wet = 1.0; } s.mu = friction(&s.stuff, s.part, sole, grip); }
            s.near = true; s.c = s.n.dot(p) - d + s.r; }
        asked }

    /// one substep with the speeds as the forces have left them. ease: what is left of the friction of all that does not grip on purpose (tight.rs)
    pub fn substep(&mut self, ease: f32) {
        for c in &mut self.cores { c.px = c.x; c.pq = c.q; c.v = c.v.clamp_length_max(FASTEST); c.w = c.w.clamp_length_max(40.0); c.x += c.v * H; let w = c.w * H; c.turn(w); }
        for n in &mut self.nodes { n.p = n.x; n.v = n.v.clamp_length_max(FASTEST); n.x += n.v * H; }
        for k in 0..3 { self.joint(k); }
        self.bind();
        for k in 0..4 { let g = self.hinges[k]; self.bend(&g, g.way, 0.0); self.bend(&g, g.front, SLACK); }
        for k in 0..self.skins.len() { if self.skins[k].near { self.touch(k, ease); } }
        // the bones have the last word: rock may press a hard spot in by a millimetre, but nobody's shin grows
        self.bind();
        for c in &mut self.cores { c.v = (c.x - c.px) / H; let d = c.q * c.pq.conjugate(); let s = if d.w < 0.0 { -2.0 } else { 2.0 }; c.w = vec3(d.x, d.y, d.z) * s / H; }
        for n in &mut self.nodes { n.v = (n.x - n.p) / H; }
        // flesh is not a spring: what is pressed in takes the bounce out of the speed towards the rock
        for k in 0..self.skins.len() { let s = self.skins[k]; if !s.near || s.soft == 0.0 || s.press <= 0.0 { continue; } let v = self.spot_vel(s.on).dot(s.n); let j = s.n * (-v * (45.0 * H) / self.spot_ease(s.on, s.n)); self.spot_kick(s.on, j); }
    }
    /// a knee or elbow back to the side where it belongs
    fn bend(&mut self, g: &Hinge, way: Vec3, slack: f32) {
        let (a, m, c) = (self.pos(g.a), self.nodes[g.mid].x, self.nodes[g.c].x); let line = (c - a).normalize_or(Vec3::Y); let way = (way - line * way.dot(line)).normalize_or(Vec3::ZERO); let off = (m - a).dot(way) + slack; if off >= 0.0 || way == Vec3::ZERO { return; }
        // what it came wrong in this substep, and a little of what was wrong before
        let was = (self.nodes[g.mid].p - self.before(g.a)).dot(way) + slack; let off = off.max((off - was).min(0.0) - BACK);
        // half of the way back is the joint's, a quarter each that of its ends
        let w = 1.0 / self.nodes[g.mid].m + 0.25 / self.nodes[g.c].m + 0.25 * self.ease(g.a, way); let j = way * (-off / w); self.shove(End::Node(g.mid), j); self.shove(End::Node(g.c), j * -0.5); self.shove(g.a, j * -0.5); }
    /// every bone back to its length
    fn bind(&mut self) { for k in 0..self.bones.len() { let b = self.bones[k]; let d = self.pos(b.a) - self.pos(b.b); let l = d.length(); let off = l - l.clamp(b.lo, b.hi); if off == 0.0 || l < 1e-5 { continue; } let n = d / l; let j = n * (-off / (self.ease(b.a, n) + self.ease(b.b, n))); self.shove(b.a, j); self.shove(b.b, -j); } }
    fn joint(&mut self, k: usize) {
        let j = self.joints[k]; let (a, b) = (End::Core(j.a, j.oa), End::Core(j.b, j.ob)); let d = self.pos(a) - self.pos(b); let l = d.length();
        if l > 1e-6 { let n = d / l; let p = n * (-l / (self.ease(a, n) + self.ease(b, n))); self.shove(a, p); self.shove(b, -p); }
        let (qa, qb) = (self.cores[j.a].q, self.cores[j.b].q); let r = turned(qa.conjugate() * qb); let off = r - r.clamp(j.lo, j.hi); let all = off.length(); if all < 1e-5 { return; }
        let was = turned(self.cores[j.a].pq.conjugate() * self.cores[j.b].pq); let was = (was - was.clamp(j.lo, j.hi)).length(); let t = all.min((all - was).max(0.0) + UNBEND);
        let axis = qa * (off / all); let (wa, wb) = (axis.dot(self.cores[j.a].unturn(axis)), axis.dot(self.cores[j.b].unturn(axis))); self.cores[j.a].turn(axis * (t * wa / (wa + wb))); self.cores[j.b].turn(axis * (-t * wb / (wa + wb))); }
    fn touch(&mut self, k: usize, ease: f32) {
        let s = self.skins[k]; let p = self.spot(s.on); let depth = s.c - s.n.dot(p); let q = &mut self.skins[k];
        q.load *= 0.8; q.hold *= 0.9; q.press = depth.max(0.0);
        // a planted foot that comes off is held back, as far as the muscles that press it down can
        if let (Some((_, _, down)), true) = (s.plant, depth < 0.0) { let most = down * H * H; let j = (-depth).min(((self.spot_before(s.on) - p).dot(-s.n)).max(0.0) + BACK) / self.spot_ease(s.on, s.n); self.spot_shove(s.on, s.n * -j.min(most)); let d = self.spot(s.on) - s.anchor; let t = d - s.n * d.dot(s.n); let l = t.length(); if l > 1e-7 { let n = t / l; let w = self.spot_ease(s.on, n); self.spot_shove(s.on, n * -(l / w).min(s.mu * j.min(most))); } return; }
        if depth <= 0.0 { if depth < -0.004 { q.held = false; q.slip = 0.0; } return; }
        if !s.held { let was = self.spot_before(s.on); self.skins[k].anchor = was - s.n * (was - p).dot(s.n); self.skins[k].held = true; }
        let came = (self.spot_before(s.on) - p).dot(s.n).max(0.0); let out = |d: f32| d.min(came + BACK); let w = self.spot_ease(s.on, s.n); let mut push = out(depth) / (w + s.soft / (H * H)); let over = depth - s.give; if s.soft > 0.0 && over > 0.0 { push = push.max(out(over) / w); }
        self.spot_shove(s.on, s.n * push);
        // stick to where it took hold, as far as the load allows; beyond that slide, and hold on anew there
        let load = s.load * 0.8 + push / (H * H) * 0.2; let p = self.spot(s.on); let d = p - self.skins[k].anchor; let t = d - s.n * d.dot(s.n); let l = t.length(); let mut slip = 0.0; let mut held = Vec3::ZERO;
        if l > 1e-7 { let n = t / l; let w = self.spot_ease(s.on, n); let mu = s.mu * if s.grips { 1.0 } else if s.bumps { 0.3 * ease } else { ease }; let most = mu * load * H * H * w;
            if l <= most { held = -t / w; self.spot_shove(s.on, held); } else { let back = 0.85 * most; held = n * (-back / w); self.spot_shove(s.on, held); self.skins[k].anchor = self.spot(s.on); slip = (l - back) / H; } }
        let q = &mut self.skins[k]; q.load = load; q.slip += (slip - q.slip) * 0.1; q.hold += (held / (H * H) - q.hold) * 0.1; }
}
/// a turn as one vector: axis times angle
pub fn turned(q: Quat) -> Vec3 { let v = vec3(q.x, q.y, q.z) * if q.w < 0.0 { -1.0 } else { 1.0 }; let s = v.length(); if s < 1e-6 { return v * 2.0; } v * (2.0 * s.atan2(q.w.abs()) / s) }
