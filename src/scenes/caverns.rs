//! The Caverns: an endless limestone cave, laid out by its own geology.
//! Three levels were dissolved one after another as the valley outside cut down: the lowest still carries the stream, the two above were left dry.
//! Each level is a net of junctions joined by passages; ramps and canyons, cut by the water as it found its way down, join the levels.
//! Order of making: `tile` (where everything is) -> `Feat.body` (the voids and the sediment in them) -> `dress` (all that is set upon those surfaces, found by casting rays at them).
use super::*;
use std::{collections::HashMap, f32::consts::PI, sync::{Arc, Mutex, OnceLock}};
#[path = "strata.rs"] mod strata;
pub struct Caverns;

// materials: the same numbers are used in shaders/caverns.wgsl
const LIME: u32 = 1; const MUD: u32 = 2; const COBBLE: u32 = 3; const SAND: u32 = 4; const BLOCK: u32 = 5; const DRIP: u32 = 6; const CURTAIN: u32 = 7; const FLOW: u32 = 8; const SKIN: u32 = 9; const SHAFT: u32 = 10;
const ROPE: u32 = 11; const IRON: u32 = 12; const WAX: u32 = 13; const WOOD: u32 = 14; const CHALK: u32 = 15; const SOOT: u32 = 16; const FALL: u32 = 17; const CRYSTAL: u32 = 18; const BOOTS: u32 = 19; const RUBBLE: u32 = 20; const WORN: u32 = 21; const ARROW: u32 = 22; const FOSSIL: u32 = 23;
// building order
const L_SKIN: u32 = 1; const L_FILL: u32 = 4; const L_DUG: u32 = 5; const L_GROWN: u32 = 6; const L_THING: u32 = 7; const L_MARK: u32 = 8; // from 4 on, solids are set on the finished rock

// ---- the shader's noise, bit for bit, so that things can be set on the surface as it will really be
fn gn(p: Vec3) -> f32 {
    let i = p.floor(); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let (mx, my, mz) = (0x27d4eb2du32, 0x165667b1u32, 0x9e3779b1u32); let a = [k(i.x, mx), k(i.y, my), k(i.z, mz)]; let b = [a[0].wrapping_add(mx), a[1].wrapping_add(my), a[2].wrapping_add(mz)];
    let c = |x: usize, y: usize, z: usize| { let mut h = [a[0], b[0]][x] ^ [a[1], b[1]][y] ^ [a[2], b[2]][z]; h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d); h ^= h >> 13; (vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) * (2.0 / 1023.0) - 1.0).dot(f - vec3(x as f32, y as f32, z as f32)) };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let x = |y: usize, z: usize| l(c(0, y, z), c(1, y, z), u.x); 1.35 * l(l(x(0, 0), x(1, 0), u.y), l(x(0, 1), x(1, 1), u.y), u.z)
}
fn rot3(p: Vec3) -> Vec3 { vec3(0.8 * p.y + 0.6 * p.z, -0.8 * p.x + 0.36 * p.y - 0.48 * p.z, -0.6 * p.x - 0.48 * p.y + 0.64 * p.z) }
fn fbm(p0: Vec3, oct: i32) -> f32 { let (mut p, mut a, mut s) = (p0, 0.5, 0.0); for _ in 0..oct { s += a * gn(p); p = rot3(p) * 2.03 + vec3(17.1, 3.7, 9.2); a *= 0.5; } s }
/// height of the old water table: the whole cave drapes over it
fn table(p: Vec3) -> f32 { 9.0 * gn(vec3(p.x / 210.0, 0.5, p.z / 210.0)) }
fn rock(p: Vec3) -> f32 { 0.20 * fbm(p * 0.62, 3) + strata::shape(p) + 0.045 * gn(rot3(p) * 2.9) + 0.020 * gn(p * 6.3) }
fn macro_of(q: &Prim, p: Vec3) -> f32 { match q.mat { WORN if q.par.y == 0.5 => { let k = (((p.y - q.par.w).abs() - 0.10) / 0.7).clamp(0.0, 1.0); 1.2 * rock(p) * k * k * (3.0 - 2.0 * k) } LIME | SKIN | SHAFT | FOSSIL => rock(p), _ => 0.0 } }

/// bodies near a place, for casting rays at
struct Field { ps: Vec<Prim> }
impl Field {
    fn d(&self, w: Vec3) -> f32 { let mut d = -50.0f32; let mut m: Option<&Prim> = None; let mut based = false; for grown in [false, true] { if grown { if let (true, Some(q)) = (d.abs() < 0.5, m) { d += macro_of(q, w); based = true; } } for p in &self.ps { if (p.layer >= L_FILL) != grown || w.cmplt(p.lo - 1.5).any() || w.cmpgt(p.hi + 1.5).any() { continue; } let e = crate::sdf::prim(p, w); match p.op { 0 => { if e < d { m = Some(p); based = false; } d = crate::sdf::smin(d, e, p.blend); } 1 => { if -e > d { m = Some(p); based = false; } d = -crate::sdf::smin(-d, e, p.blend); } _ => if e < 0.0 { m = Some(p); } } } } match m { Some(q) if d.abs() < 0.5 && !based => d + macro_of(q, w), _ => d } }
    fn cast(&self, o: Vec3, dir: Vec3, max: f32) -> Option<Vec3> { let mut t = 0.0; for _ in 0..140 { let p = o + dir * t; let d = self.d(p); if d < 0.004 { return if t > 0.01 { Some(p) } else { None }; } t += (d * 0.75).clamp(0.004, 0.8); if t > max { return None; } } None }
    fn n(&self, p: Vec3) -> Vec3 { let e = 0.06; vec3(self.d(p + Vec3::X * e) - self.d(p - Vec3::X * e), self.d(p + Vec3::Y * e) - self.d(p - Vec3::Y * e), self.d(p + Vec3::Z * e) - self.d(p - Vec3::Z * e)).normalize_or(Vec3::Y) }
    fn floor(&self, p: Vec3) -> Option<Vec3> { self.cast(p, Vec3::NEG_Y, 30.0) } fn roof(&self, p: Vec3) -> Option<Vec3> { self.cast(p, Vec3::Y, 40.0) }
}

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Room { Junction, Mud, Breakdown, Aven, Sump, Choke, ClayEnd, FlowEnd, Decorated, Giant, Jewel, Balcony }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Way { Trunk, Canyon, Tube, Keyhole, Crawl, Fallen, Ramp }
#[derive(Clone, Copy, Debug)] struct Node { p: Vec3, key: u32, net: u8, room: Room, r: f32, h: f32, yaw: f32 }
#[derive(Clone, Copy, Debug)] struct St { p: Vec3, w: f32 }
#[derive(Clone, Debug)] struct Edge { a: Node, b: Node, key: u32, way: Way, st: Vec<St>, sq: f32, day: bool, smp: Vec<(Vec3, f32, f32)> }
#[derive(Clone)] enum What { N(Node, Vec<Vec3>), E(Edge) }
struct Feat { key: u32, what: What, body: Plan, lo: Vec3, hi: Vec3 }
type Tile = Vec<Arc<Feat>>;
const TILE: f32 = 96.0;

/// The distance to a flattened solid is given short, so its melting reaches further than its box says; the engine leaves out what is beyond the box, and a floor would tear there. So the box is made to fit.
fn roomy(p: Prim) -> Prim { p } // done by Prim::fit now
fn flat(v: Vec3) -> Vec3 { vec3(v.x, 0.0, v.z) }
fn yawq(a: f32) -> Quat { Quat::from_rotation_y(a) }
fn facing(d: Vec3) -> f32 { d.x.atan2(d.z) } // yaw that turns local +z to d
/// how wet the rock above is: decoration follows it
fn wet(p: Vec3, seed: u32) -> f32 { (0.5 + 0.9 * noise(p / 37.0, seed ^ 77) + 0.25 * noise(p / 11.0, seed ^ 78)).clamp(0.0, 1.0) }

impl Edge {
    /// a string of points along it, kept for the many questions of who runs into whom
    fn sealed(mut self) -> Edge { self.smp = (0..=16).map(|i| { let (p, w) = self.at(i as f32 / 16.0); (p, w, self.height(w)) }).collect(); self }
    /// smoothed line of the floor: position, half width
    fn at(&self, t: f32) -> (Vec3, f32) { let n = self.st.len() - 2; let x = (t.clamp(0.0, 0.9999)) * n as f32; let (i, f) = (x as usize, x.fract()); let c = &curve(&self.st, i + 1); let u = 1.0 - f; (c.0 * (u * u) + c.1 * (2.0 * u * f) + c.2 * (f * f), c.3 + (c.4 - c.3) * f) }
    fn hh(&self, w: f32) -> f32 { w * self.sq } fn height(&self, w: f32) -> f32 { self.hh(w) / 0.6 }
    fn len(&self) -> f32 { self.st.windows(2).map(|q| q[0].p.distance(q[1].p)).sum() }
    fn off(&self, p: Vec3) -> f32 { (0..=48).map(|i| flat(self.at(i as f32 / 48.0).0 - p).length()).fold(1e9, f32::min) }
}
fn curve(s: &[St], i: usize) -> (Vec3, Vec3, Vec3, f32, f32) { let n = s.len(); let m = |i: usize| ((s[i].p + s[i + 1].p) * 0.5, (s[i].w + s[i + 1].w) * 0.5); let a = if i == 1 { (s[0].p, s[0].w) } else { m(i - 1) }; let c = if i == n - 2 { (s[n - 1].p, s[n - 1].w) } else { m(i) }; (a.0, s[i].p, c.0, a.1, c.1) }
/// corner points to quadratic curves that run smoothly into one another: a, pull, c, half width at a, at c
fn curves(s: &[St]) -> Vec<(Vec3, Vec3, Vec3, f32, f32)> { (1..s.len() - 1).map(|i| curve(s, i)).collect() }

fn make_edge(a: Node, b: Node, seed: u32) -> Edge {
    let key = hash(&[a.key, b.key, 5]); let mut r = Rng::new(&[seed, key]); let ramp = a.net != b.net; let tight = a.room == Room::Jewel || b.room == Room::Jewel; let vast = a.room == Room::Giant || b.room == Room::Giant; let k = r.f();
    let way = if ramp { Way::Ramp } else if tight { Way::Crawl } else if vast { if k < 0.4 { Way::Trunk } else if k < 0.75 { Way::Keyhole } else { Way::Crawl } } else { match a.net { 0 => if k < 0.46 { Way::Trunk } else if k < 0.68 { Way::Canyon } else if k < 0.84 { Way::Keyhole } else if k < 0.93 { Way::Tube } else { Way::Crawl }, 1 => if k < 0.24 { Way::Tube } else if k < 0.44 { Way::Keyhole } else if k < 0.63 { Way::Fallen } else if k < 0.82 { Way::Crawl } else { Way::Canyon }, _ => if k < 0.34 { Way::Fallen } else if k < 0.6 { Way::Tube } else if k < 0.82 { Way::Crawl } else { Way::Canyon } } };
    let (w, sq, sd, step): (f32, f32, f32, f32) = match way { Way::Trunk => (r.range(2.3, 4.6), r.range(0.72, 1.15), 0.30, 5.0), Way::Canyon => (r.range(1.0, 1.35), r.range(2.6, 3.9), 0.16, 3.6), Way::Tube => (r.range(1.5, 2.5), r.range(0.72, 0.98), 0.13, 5.5), Way::Keyhole => (r.range(0.95, 1.12), r.range(1.7, 2.3), 0.12, 4.2), Way::Crawl => (r.range(2.4, 3.8), r.range(0.27, 0.36), 0.17, 5.5), Way::Fallen => (r.range(2.6, 4.8), r.range(0.62, 0.9), 0.32, 5.0), Way::Ramp => (r.range(1.5, 2.5), r.range(0.95, 1.5), 0.14, 5.5) };
    let d = b.p - a.p; let l = flat(d).length(); let dir = flat(d) / l; let side = dir.cross(Vec3::Y); let n = ((l / (step * r.range(0.8, 1.25))) as usize).clamp(3, 16); let (fa, fb) = ((a.r * 1.25).min(l * 0.42), (b.r * 1.25).min(l * 0.42));
    // joints: the way runs along one crack, then steps over to the next
    let mut drift = 0.0; let mut st = vec![]; let (lo, hi) = match way { Way::Trunk => (2.0, 5.6), Way::Canyon => (0.98, 1.6), Way::Tube => (1.35, 3.2), Way::Keyhole => (0.92, 1.25), Way::Crawl => (0.84 / sq, 4.6), Way::Fallen => (2.3, 5.4), Way::Ramp => (1.35, 2.9) };
    for i in 0..=n { let t = if i == 0 { 0.0 } else if i == n { 1.0 } else { (i as f32 + r.range(-0.32, 0.32)) / n as f32 }; let env = (t * PI).sin().max(0.0).powf(0.7); if i > 0 { drift = drift * 0.45 + r.about(0.0, 0.42) * step; } let s = t * l; let v = if s < fa { 0.0 } else if s > l - fb { 1.0 } else { (s - fa) / (l - fa - fb) }; let v = if ramp { v } else { v * v * (3.0 - 2.0 * v) };
        let bump = if ramp { 0.0 } else { r.about(0.0, if a.net == 0 { 0.10 } else { 0.22 }) * if v > 0.0 && v < 1.0 { 1.0 } else { 0.0 } }; st.push(St { p: a.p + dir * s + side * drift * env + Vec3::Y * (d.y * v + bump), w: (w * (1.0 + r.about(0.0, sd))).clamp(lo, hi) }); }
    Edge { a, b, key, way, st, sq, day: false, smp: vec![] }.sealed()
}

/// void with a level bed of sediment: a chamber lobe standing on floor point p
fn lobe(o: &mut Vec<Prim>, p: Vec3, rx: f32, rz: f32, h: f32, yaw: f32, mat: u32, bed: u32) {
    let b = h * 0.62; o.push(Prim::ellipsoid(p + Vec3::Y * (h - b), yawq(yaw), vec3(rx, b, rz)).mat(mat).carve().blend(0.7)); let ty = h * 0.15 + 0.45; o.push(Prim::ellipsoid(p - Vec3::Y * ty, yawq(yaw), vec3(rx * 1.22, ty, rz * 1.22)).mat(bed).layer(L_FILL).blend(0.35));
}
fn body_node(n: &Node, ways: &[Vec3], o: &mut Plan) {
    let mut r = Rng::new(&[n.key, 21]); let v = &mut o.prims; let bed = match n.room { Room::Mud if ground(n.p, n.net) != COBBLE => ground(n.p, n.net), Room::Mud | Room::Sump | Room::ClayEnd => MUD, Room::Aven => COBBLE, Room::Balcony | Room::Breakdown | Room::Choke | Room::Giant => RUBBLE, Room::Jewel | Room::FlowEnd => FLOW, _ => ground(n.p, n.net) };
    let asp = r.range(0.62, 0.95); let q = yawq(n.yaw); lobe(v, n.p, n.r, n.r * asp, n.h, n.yaw, LIME, bed);
    let away = { let s: Vec3 = ways.iter().copied().sum(); if s.length() > 0.2 { -flat(s).normalize() } else { q * Vec3::X } };
    // a room opens out of the ways that made it, more along one than another
    if !matches!(n.room, Room::Giant | Room::Jewel | Room::Balcony | Room::Sump) && n.r > 2.9 { for d in ways { let k = r.range(0.35, 1.0); if k > 0.5 { lobe(v, n.p + *d * n.r * k, n.r * r.range(0.35, 0.6), n.r * r.range(0.45, 0.75), n.h * r.range(0.55, 0.95), facing(*d), LIME, bed); } } }
    match n.room {
        Room::Giant => { for _ in 0..4 { let a = r.dir2(); let k = r.range(0.45, 0.72); lobe(v, n.p + a * n.r * k + Vec3::Y * r.range(-0.2, 1.0), n.r * r.range(0.35, 0.6), n.r * r.range(0.3, 0.5), n.h * r.range(0.45, 0.85), r.f() * 6.0, LIME, bed); }
            for _ in 0..5 { let a = r.dir2() * n.r * r.range(0.0, 0.6); v.push(Prim::ellipsoid(n.p + a + Vec3::Y * n.h * r.range(0.82, 0.98), yawq(r.f() * 6.0), vec3(r.range(3.0, 7.0), r.range(2.0, 4.5), r.range(2.5, 6.0))).mat(LIME).carve().blend(0.9)); }
            // the hill that came down from those hollows, and its smaller shoulders
            for i in 0..4 { let c = n.p + if i == 0 { away * n.r * 0.3 } else { r.dir2() * n.r * r.range(0.3, 0.6) }; let w = n.r * if i == 0 { 0.52 } else { r.range(0.2, 0.36) }; v.push(Prim::ellipsoid(c - Vec3::Y * w * 0.12, yawq(r.f() * 6.0), vec3(w, w * r.range(0.36, 0.46), w * r.range(0.7, 0.95))).mat(RUBBLE).layer(L_FILL).blend(0.8)); talus(v, &mut r, c - Vec3::Y * w * 0.12, w, w * 0.42, if i == 0 { 34 } else { 11 }); } }
        Room::Breakdown => { for _ in 0..2 { let a = r.dir2(); lobe(v, n.p + a * n.r * 0.6 + Vec3::Y * r.range(-0.1, 0.5), n.r * r.range(0.4, 0.65), n.r * r.range(0.35, 0.55), n.h * r.range(0.5, 0.9), r.f() * 6.0, LIME, bed); } let w = n.r * 0.62; let c = n.p + away * n.r * 0.28 - Vec3::Y * 0.5; v.push(Prim::ellipsoid(c, yawq(r.f() * 6.0), vec3(w, w * 0.36 + 0.5, w * 0.8)).mat(RUBBLE).layer(L_FILL).blend(0.6)); talus(v, &mut r, c, w * 0.9, w * 0.36 + 0.5, 26); }
        Room::Decorated | Room::Junction | Room::Mud if n.r > 3.6 => { let k = r.int(3, 5); for _ in 0..k { let a = r.dir2(); lobe(v, n.p + a * n.r * r.range(0.45, 0.95) + Vec3::Y * r.about(0.12, 0.14), n.r * r.range(0.25, 0.6), n.r * r.range(0.2, 0.42), n.h * r.range(0.4, 1.2), r.f() * 6.0, LIME, bed); } }
        Room::Aven => { let c = n.p + away * n.r * 0.45; let w = r.range(1.3, 2.4); let top = n.h + r.range(9.0, 15.0); let mut at = c + Vec3::Y * 1.0; let mut w0 = w; for _ in 0..3 { let to = at + vec3(r.range(-0.8, 0.8), top / 3.0, r.range(-0.8, 0.8)); let w1 = w0 * r.range(0.6, 0.95); v.push(Prim::bezier(at, (at + to) * 0.5 + r.dir2() * 0.4, to, w0, w1, 1.0).mat(SHAFT).carve().blend(0.4)); at = to; w0 = w1; } }
        Room::Sump => { let c = n.p + away * n.r * 0.55; v.push(Prim::bezier(c + Vec3::Y * 0.2, c + away * 4.0 - Vec3::Y * 1.5, c + away * 8.0 - Vec3::Y * 5.0, 2.3, 1.6, 0.7).mat(LIME).carve().tag(0.5, 0.3).blend(0.6)); v.push(Prim::ellipsoid(c + away * 1.6 + Vec3::Y * 1.3, yawq(facing(away)), vec3(n.r * 0.8, 2.4, 4.6)).mat(WORN).carve().layer(L_DUG).tag(0.3, n.p.y).blend(0.5)); for i in 0..5 { let s = away.cross(Vec3::Y) * r.range(-1.0, 1.0) * n.r * 0.7; let q = c + away * r.range(-1.6, 4.4) + s + Vec3::Y * r.range(0.3, 2.0); let k = r.range(0.7, 1.5); if i % 2 == 0 { v.push(Prim::block(q, yawq(r.f() * 6.0) * Quat::from_rotation_x(r.about(0.0, 0.12)), vec3(k * 1.3, k * 0.55, k), 5, r.u(), 0.05).mat(WORN).carve().layer(L_DUG).tag(0.3, n.p.y).blend(0.16)); } else { v.push(Prim::ellipsoid(q, yawq(r.f() * 6.0), vec3(k * 1.5, k * 0.7, k)).mat(WORN).carve().layer(L_DUG).tag(0.3, n.p.y).blend(0.3)); } } }
        Room::Choke | Room::ClayEnd => { let m = if n.room == Room::Choke { RUBBLE } else { MUD }; v.push(Prim::ellipsoid(n.p + away * n.r * 0.95, yawq(facing(away)), vec3(n.r * 1.5, n.h * 0.95, n.r * 1.1)).mat(m).layer(L_FILL).blend(0.9)); }
        Room::FlowEnd => { for i in 0..5 { let f = i as f32 / 4.0; v.push(Prim::ellipsoid(n.p + away * n.r * (0.45 + 0.4 * f) + away.cross(Vec3::Y) * r.about(0.0, 0.5) + Vec3::Y * n.h * f * 0.62, yawq(facing(away)), vec3(n.r * r.range(0.6, 0.95), n.h * 0.26, n.r * r.range(0.35, 0.5))).mat(FLOW).layer(L_FILL).blend(0.6)); } }
        Room::Balcony => { v.push(Prim::ellipsoid(n.p - Vec3::Y * 1.5, yawq(facing(away)), vec3(n.r * 1.7, 1.25, n.r * 1.35)).mat(LIME).layer(1).blend(0.8)); }
        Room::Jewel => { let a = r.dir2(); lobe(v, n.p + a * n.r * 0.7 + Vec3::Y * 0.25, n.r * 0.6, n.r * 0.45, n.h * 0.7, r.f() * 6.0, LIME, FLOW); }
        _ => { for _ in 0..r.int(1, 3) { let a = r.dir2(); lobe(v, n.p + a * n.r * r.range(0.5, 0.8) + Vec3::Y * r.about(0.1, 0.12), n.r * r.range(0.4, 0.7), n.r * r.range(0.35, 0.6), n.h * r.range(0.5, 1.15), r.f() * 6.0, LIME, bed); } }
    }
    let own = ground(n.p, n.net); for p in v.iter_mut() { if (MUD..=SAND).contains(&p.mat) && p.mat != own { *p = p.tag(1.0, 0.0); } } // this room's own floor, whatever the country round it has
    // where the roof has fallen it broke along beds and joints: flat planes, square bites
    if matches!(n.room, Room::Giant | Room::Breakdown | Room::Choke | Room::Junction) { let big = n.r / 5.0; for _ in 0..if n.room == Room::Junction { 2 } else { 7 } { let a = r.dir2(); let hi = r.chance(0.6); let c = n.p + a * n.r * if hi { r.range(0.0, 0.6) } else { r.range(0.6, 0.88) } + Vec3::Y * n.h * if hi { r.range(0.76, 0.98) } else { r.range(0.35, 0.7) }; v.push(Prim::block(c, Quat::from_euler(glam::EulerRot::YXZ, n.yaw + r.about(0.0, 0.2), r.about(0.0, 0.07), r.about(0.05, 0.07)), vec3(r.range(0.8, 2.0), r.range(0.35, 0.8), r.range(0.7, 1.7)) * big, r.int(3, 5) as u32, r.u(), 0.05).mat(LIME).carve().blend(0.10)); } }
    // very rarely the outside: a choked opening far up, and a little light down it
    if n.room == Room::Choke && n.net == 2 && r.chance(0.09) || n.room == Room::Giant { let c = n.p + if n.room == Room::Giant { q * vec3(n.r * 0.35, 0.0, 0.0) } else { away * n.r * 0.25 } + Vec3::Y * n.h * 0.8; let t = c + vec3(r.range(-1.5, 1.5), 13.0, r.range(-1.5, 1.5)); v.push(Prim::bezier(c, c + vec3(0.4, 6.0, 0.0), t, 1.5, 0.5, 1.0).mat(SHAFT).carve().blend(0.8)); let giant = n.room == Room::Giant; let k = if giant { 5.0 } else { 1.0 }; let _ = k; if giant { let mut g = Light::point(c - Vec3::Y * 0.6, 1.8, vec3(48.0, 58.0, 68.0)); g.reach = 70.0; o.lights.push(g); } else { let mut l = Light::spot(t - Vec3::Y * 0.6, c - t, 24.0, 0.8, vec3(62.0, 75.0, 92.0)); l.reach = 45.0; o.lights.push(l); } }
}
/// a hill of fallen rock is no dome: slabs lie half buried in it, one over the other, and its foot runs out in tongues
fn talus(v: &mut Vec<Prim>, r: &mut Rng, c: Vec3, w: f32, h: f32, n: i32) { for i in 0..n { let d = r.dir2(); let k = if i % 3 == 0 { r.range(0.75, 1.05) } else { r.range(0.1, 0.85) }; let y = h * (1.0 - k * k).max(0.0).sqrt(); let s = (w * r.range(0.07, 0.19)).clamp(0.35, 2.4); let up = (Vec3::Y + d * (k * h / w * 1.1) + r.dir2() * r.range(0.0, 0.22)).normalize(); v.push(Prim::block(c + d * w * k * 0.92 + Vec3::Y * (y - s * r.range(-0.10, 0.20)), Quat::from_rotation_arc(Vec3::Y, up) * yawq(r.f() * 6.0), vec3(s * r.range(0.9, 1.5), s * r.range(0.22, 0.42), s), 6, r.u(), 0.03).mat(if i % 4 == 1 { BLOCK } else { RUBBLE }).layer(L_FILL).blend(s * 0.10)); } }
/// what the floods laid down hereabouts: the same over a stretch of country, so that one floor runs into the next
fn ground(p: Vec3, _net: u8) -> u32 { let z = p.y - table(p); let n = gn(vec3(p.x / 52.0, z / 45.0, p.z / 52.0) + 3.7); let u = ((8.0 - z) / 2.0).clamp(0.0, 1.0); let ts = 0.10 - 0.27 * u * u * (3.0 - 2.0 * u); if n > 0.10 { MUD } else if n < ts { SAND } else { COBBLE } } // bed() in the shader
fn bed_of(e: &Edge) -> u32 { let net = e.a.net.min(e.b.net); let g = ground(e.at(0.5).0, net); let k = hash(&[e.key, 23]) % 100; match e.way { Way::Fallen if k < 45 => RUBBLE, Way::Ramp => if k < 50 { RUBBLE } else if k < 75 { FLOW } else { SAND }, _ => g } }
fn body_edge(e: &Edge, o: &mut Plan) {
    let mut r = Rng::new(&[e.key, 22]); let v = &mut o.prims; let w0 = e.st.iter().map(|s| s.w).sum::<f32>() / e.st.len() as f32;
    let bed = bed_of(e); r.f();
    // scallops: small where water ran fast (narrow), large where it crept
    let sc = match e.way { Way::Tube | Way::Keyhole => 0.55 + 0.1 * w0, Way::Canyon | Way::Trunk => 0.35, _ => 0.0 }; let rf = |w: f32| w * 0.95 + 0.35; let sqf = e.st.iter().map(|s| (0.34 * s.w * e.sq + 0.45) / (2.0 * rf(s.w))).fold(0.17, f32::max); let cs = curves(&e.st); let lift = |w: f32| Vec3::Y * (0.667 * w * e.sq); let sd = |c: &(Vec3, Vec3, Vec3, f32, f32)| flat(c.2 - c.0).normalize().cross(Vec3::Y);
    let mut o0 = r.range(-0.2, 0.2); let mut u0 = r.range(-0.3, 0.3);
    for c in &cs { let m = (c.3 + c.4) * 0.5; let s = sd(c); let o1 = r.range(-0.22, 0.22); let u1 = r.range(-0.5, 0.5);
        v.push(Prim::bezier(c.0 + lift(c.3), c.1 + lift(m), c.2 + lift(c.4), c.3, c.4, e.sq).mat(LIME).carve().tag(sc, 0.0).blend(0.3)); let b = |p: Vec3, w: f32, k: f32| p + s * w * k - Vec3::Y * rf(w) * sqf; v.push(Prim::bezier(b(c.0, c.3, o0), b(c.1, m, (o0 + o1) * 0.5), b(c.2, c.4, o1), rf(c.3), rf(c.4), sqf).mat(bed).layer(L_FILL).blend(0.16));
        if m > 1.1 { let k = r.range(0.0, 1.0); let g = c.0.lerp(c.2, k) + s * m * r.range(-0.6, 0.6); let hy = r.range(0.1, 0.3); v.push(Prim::ellipsoid(g - Vec3::Y * hy * r.range(0.35, 0.8), yawq(facing(flat(c.2 - c.0)) + r.range(-0.5, 0.5)), vec3(m * r.range(0.3, 0.65), hy, m * r.range(0.6, 1.5))).mat(bed).layer(L_FILL).blend(0.25)); }
        match e.way { // the older, wider part above, and side hollows
            Way::Keyhole => { let y = |w: f32| Vec3::Y * (w * e.sq * 1.55 + 0.25); let k = |w: f32| (w * 1.9).min(1.9); v.push(Prim::bezier(c.0 + y(c.3) + s * u0 * 0.5, c.1 + y(m) + s * (u0 + u1) * 0.25, c.2 + y(c.4) + s * u1 * 0.5, k(c.3), k(c.4), 0.6).mat(LIME).carve().tag(sc, 0.0).blend(0.25)); }
            Way::Canyon => { let y = |w: f32| Vec3::Y * (w * e.sq * 1.05 + 0.3); v.push(Prim::bezier(c.0 + y(c.3) + s * u0, c.1 + y(m) + s * (u0 + u1) * 0.7, c.2 + y(c.4) + s * u1, c.3 * 0.95, c.4 * 0.95, e.sq * 0.36).mat(LIME).carve().tag(sc, 0.0).blend(0.2)); }
            _ => {} } o0 = o1; u0 = u1; }
    // hollows in roof and walls: no stretch of wall is like the last
    let k = (e.len() / match e.way { Way::Trunk | Way::Fallen => 5.0, _ => 7.0 }) as i32; for _ in 0..k { let (p, w) = e.at(r.range(0.08, 0.92)); let h = e.height(w); let a = r.dir2(); let big = matches!(e.way, Way::Trunk | Way::Fallen | Way::Ramp); let z = r.range(0.35, 0.95); let rr = if big { w * r.range(0.3, 0.6) } else { w.min(1.6) * r.range(0.35, 0.7) }; v.push(Prim::ellipsoid(p + a * w * (1.0 - z * 0.45) + Vec3::Y * h * z, yawq(r.f() * 6.0), vec3(rr * r.range(0.8, 1.8), rr * r.range(0.45, 0.9), rr)).mat(LIME).carve().tag(sc, 0.0).blend(0.35)); }
    if e.day { let (p, w) = e.at(0.5); let h = e.height(w); let dir = (e.at(0.52).0 - p).normalize(); let q = yawq(facing(flat(dir))); // a wall the water left standing, and the way it found through it
        v.push(Prim::cuboid(p + Vec3::Y * h * 0.4, q, vec3(w + 1.4, h * 0.8 + 0.8, 0.30), 0.05).mat(WORN).layer(L_FILL).blend(0.3)); v.push(Prim::cuboid(p + Vec3::Y * 1.0, q, vec3(0.41, 1.03, 0.9), 0.07).mat(WORN).carve().layer(L_DUG).blend(0.10)); }
}

/// neighbours, joined as water joins them: always to the nearest along each side (so nothing is cut off), and often straight across as well, which makes rings
fn ways_between(s: &[(Vec3, u32)], max: f32) -> Vec<(usize, usize)> { let mut o = vec![]; for i in 0..s.len() { let near: Vec<usize> = (0..s.len()).filter(|k| *k != i && s[*k].0.distance_squared(s[i].0) < max * max).collect(); for &j in &near { if s[i].1 >= s[j].1 { continue; } let d = s[i].0.distance_squared(s[j].0); let (mut first, mut second) = (true, true); for &k in &near { if k == j { continue; } let (a, b) = (s[k].0.distance_squared(s[i].0), s[k].0.distance_squared(s[j].0)); if a < d && b < d { first = false; } if a + b < d * 1.08 { second = false; break; } } if first || second && d < 46.0 * 46.0 && hash(&[s[i].1, s[j].1, 57]) % 100 < 62 { o.push((i, j)); } } } o }
/// a smaller way that leaves another and comes back to it, or goes in a little and stops for a reason
fn side_way(e: &Edge, which: u32, seed: u32) -> Option<Edge> {
    if e.a.net != e.b.net || matches!(e.way, Way::Ramp) || [e.a.room, e.b.room].contains(&Room::Jewel) { return None; } let mut r = Rng::new(&[seed, e.key, 95, which]); let len = e.len(); let (ta, tb) = (e.a.r * 1.25 / len, 1.0 - e.b.r * 1.25 / len); let room = (tb - ta) * len; if room < 6.0 || !r.chance(if which == 0 { 0.62 } else { 0.42 }) { return None; }
    let ring = which == 0 && room > 11.0 && r.chance(0.72); let sd = if r.chance(0.5) { 1.0 } else { -1.0 }; let key = hash(&[e.key, 96, which]); let t0 = ta + (tb - ta) * if ring { r.range(0.02, 0.18) } else { r.range(0.1, 0.9) }; let (p, w0) = e.at(t0); let dir = flat(e.at(t0 + 0.02).0 - e.at(t0 - 0.02).0).normalize_or(Vec3::X); let side = dir.cross(Vec3::Y) * sd;
    let node = |p: Vec3, k: u32, room: Room, rr: f32, h: f32| Node { p, key: hash(&[key, k]), net: e.a.net, room, r: rr, h, yaw: 0.0 }; let a = node(p, 1, Room::Junction, w0 * 0.8, 2.0); let k = r.f(); let (way, w, sq) = if k < 0.36 { (Way::Tube, r.range(1.45, 1.9), r.range(0.78, 0.95)) } else if k < 0.68 { (Way::Crawl, r.range(2.4, 2.9), 0.35) } else { (Way::Keyhole, r.range(0.95, 1.1), r.range(1.8, 2.1)) }; let mut st = vec![];
    let b = if ring { let t1 = ta + (tb - ta) * r.range(0.8, 0.98); let (q, w1) = e.at(t1); let out = (w0.max(w1) + w + r.range(2.2, 6.0)).max(flat(q - p).length() * r.range(0.22, 0.42)); let lift = r.range(-0.9, 1.6); let n = 6; for i in 0..=n { let t = i as f32 / n as f32; let s = (t * PI).sin().max(0.0); let v = p.lerp(q, t + if i > 0 && i < n { r.range(-0.05, 0.05) } else { 0.0 }) + side * out * s.powf(0.6) * r.range(0.85, 1.15) + Vec3::Y * lift * s * s; st.push(St { p: v, w: w * if i > 0 && i < n { r.range(0.9, 1.25) } else { 1.0 } }); } node(q, 2, Room::Junction, w1 * 0.8, 2.0) }
        else { let l = r.range(6.0, 13.0) + w0; let turn = r.range(-0.7, 0.7); let d0 = (side + dir * turn).normalize(); let d1 = (d0 + dir * r.range(-0.8, 0.8)).normalize(); let n = 4; let mut v = p; let up = r.range(-0.08, 0.16); st.push(St { p, w }); for i in 1..=n { v += d0.lerp(d1, i as f32 / n as f32) * l / n as f32 + Vec3::Y * up * l / n as f32; st.push(St { p: v, w: w * r.range(0.85, 1.15) }); } let m = *r.pick(&[Room::Choke, Room::ClayEnd, Room::FlowEnd, Room::Choke]); let q = r.range(1.7, 2.6); node(v, 2, m, q, q * r.range(0.85, 1.1)) };
    Some(Edge { a, b, key, way, st, sq, day: false, smp: vec![] }.sealed())
}

/// do two ways run into one another where they should not?
fn clash(a: &Edge, b: &Edge) -> bool {
    let share = [a.a.key, a.b.key].iter().find(|k| **k == b.a.key || **k == b.b.key).copied(); let sp = share.map(|k| if a.a.key == k { a.a } else { a.b }); if share.is_none() && a.smp[8].0.distance_squared(b.smp[8].0) > (a.len() + b.len() + 24.0).powi(2) * 0.36 { return false; }
    for (p, w, h) in &a.smp { for (q, u, k) in &b.smp { if let Some(n) = sp { if flat(*p - n.p).length() < n.r * 1.25 + 2.5 { continue; } } if flat(*p - *q).length() < w + u + 1.6 && p.y - 1.4 < q.y + k + 1.2 && q.y - 1.4 < p.y + h + 1.2 { return true; } } } false
}
fn hits_room(e: &Edge, n: &Node) -> bool { n.key != e.a.key && n.key != e.b.key && flat(e.smp[8].0 - n.p).length() < 75.0 && e.smp.iter().any(|(p, w, h)| { let (p, w, h) = (*p, *w, *h); flat(p - n.p).length() < n.r * 1.35 + w + 1.0 && p.y - 1.5 < n.p.y + n.h + 1.2 && n.p.y - 2.5 < p.y + h + 1.0 }) }

fn make_tile(seed: u32, i: i32, j: i32) -> Tile {
    let lo = vec3(i as f32 * TILE, 0.0, j as f32 * TILE); let t = Aabb { lo, hi: lo + vec3(TILE, 0.0, TILE) }; let ar = t.grow(360.0);
    let giants = sites(seed ^ 0x11, 230.0, &ar.grow(65.0)); let gems: Vec<_> = sites(seed ^ 0x12, 150.0, &ar.grow(65.0)).into_iter().filter(|g| giants.iter().all(|h| h.0.distance(g.0) > 62.0)).collect();
    let mut nets: Vec<Vec<Node>> = vec![]; let mut edges: Vec<Edge> = vec![];
    for net in 0..3u8 { let gap = [23.0, 24.5, 31.0][net as usize]; let mut s = sites(seed ^ (0x21 + net as u32), gap, &ar); s.retain(|q| hash(&[q.1, 55]) % 100 < (90.0 + 34.0 * noise(q.0 / 130.0, seed ^ 5)) as u32 && giants.iter().all(|g| g.0.distance(q.0) > 44.0)); // some country is riddled, some is nearly whole
        if net == 1 { s.retain(|q| gems.iter().all(|g| g.0.distance(q.0) > 17.0)); s.extend(gems.iter().filter(|g| ar.hits(g.0, g.0))); } if net == 0 { s.extend(giants.iter().filter(|g| ar.hits(g.0, g.0))); }
        let wide = |g: &(Vec3, u32)| { let mut r = Rng::new(&[g.1, 3]); r.f(); r.range(23.0, 29.0) }; let mut ledges = vec![]; if net == 1 { for g in giants.iter().filter(|g| ar.hits(g.0, g.0)) { let mut r = Rng::new(&[g.1, 61]); let a = r.f() * 6.28; for i in 0..if r.chance(0.5) { 2 } else { 1 } { let t = a + i as f32 * r.range(1.7, 2.9); let k = hash(&[g.1, 62, i]); ledges.push(k); s.push((g.0 + vec3(t.cos(), 0.0, t.sin()) * wide(g) * 0.8, k)); } } } // where an old way was cut through by the great room, it ends in the air
        let mut ls = ways_between(&s, 98.0); if net > 0 { ls.retain(|(a, b)| giants.iter().all(|g| { let (p, q) = (s[*a].0, s[*b].0); let d = q - p; let t = ((g.0 - p).dot(d) / d.length_squared()).clamp(0.0, 1.0); let near = (p + d * t).distance(g.0); near > wide(g) * 1.25 + 4.0 || (ledges.contains(&s[*a].1) || ledges.contains(&s[*b].1)) && near > wide(g) * 0.74 })); } let mut deg = vec![0; s.len()]; for (a, b) in &ls { deg[*a] += 1; deg[*b] += 1; }
        let ns: Vec<Node> = s.iter().enumerate().map(|(n, (p, key))| { let mut r = Rng::new(&[*key, 3]); let giant = net == 0 && giants.iter().any(|g| g.1 == *key); let gem = net == 1 && gems.iter().any(|g| g.1 == *key); let k = r.f(); let up = [0.0, 13.2, 26.0][net as usize] + if net > 0 { 1.3 * noise(*p / 60.0, seed ^ net as u32) } else { 0.0 };
            let room = if giant { Room::Giant } else if gem { Room::Jewel } else if ledges.contains(key) { Room::Balcony } else if deg[n] <= 1 { match net { 0 => if k < 0.55 { Room::Sump } else if k < 0.8 { Room::Aven } else { Room::Choke }, 1 => if k < 0.4 { Room::ClayEnd } else if k < 0.75 { Room::FlowEnd } else { Room::Choke }, _ => if k < 0.7 { Room::Choke } else { Room::FlowEnd } } } else { match net { 0 => if k < 0.60 { Room::Junction } else if k < 0.73 { Room::Mud } else if k < 0.88 { Room::Breakdown } else { Room::Aven }, 1 => if k < 0.60 { Room::Junction } else if k < 0.80 { Room::Decorated } else if k < 0.91 { Room::Breakdown } else { Room::Mud }, _ => if k < 0.52 { Room::Junction } else if k < 0.80 { Room::Decorated } else { Room::Breakdown } } };
            let (rr, h) = match room { Room::Giant => (r.range(23.0, 29.0), r.range(18.0, 23.0)), Room::Balcony => (r.range(2.4, 3.0), r.range(2.4, 3.0)), Room::Jewel => (r.range(2.6, 3.4), r.range(2.6, 3.3)), Room::Breakdown => (r.range(7.0, 10.5), r.range(5.5, 8.2)), Room::Mud => (r.range(5.0, 8.0), r.range(3.2, 5.2)), Room::Decorated => (r.range(4.2, 7.5), r.range(3.4, 6.5)), Room::Aven => (r.range(3.0, 4.6), r.range(3.5, 5.0)), Room::Sump => (r.range(3.2, 4.4), r.range(2.3, 3.2)), Room::Choke | Room::ClayEnd | Room::FlowEnd => (r.range(3.0, 4.4), r.range(2.8, 4.0)), Room::Junction => if r.chance(0.3) { (r.range(3.0, 4.6), r.range(2.8, 5.0)) } else { (r.range(1.5, 2.3), r.range(2.2, 2.9)) } };
            Node { p: vec3(p.x, table(*p) + up + r.about(0.0, 0.35), p.z), key: *key, net, room, r: rr, h, yaw: r.f() * PI } }).collect();
        for (a, b) in ls { edges.push(make_edge(ns[a], ns[b], seed)); } nets.push(ns); }
    // the ways down. Each must be gentle enough to walk, leave its rooms by a clear wall, and pass through no other passage
    let mut ramps: Vec<Edge> = vec![]; let reach = t.grow(200.0);
    for up in 1..3usize { for b in &nets[up] { if matches!(b.room, Room::Jewel | Room::Balcony) || !reach.hits(flat(b.p), flat(b.p)) || hash(&[b.key, 91]) % 100 > 78 { continue; } let mut c: Vec<&Node> = nets[up - 1].iter().filter(|a| { let l = flat(a.p - b.p).length(); a.room != Room::Jewel && a.room != Room::Giant && a.room != Room::Sump && a.room != Room::Aven && l < 62.0 && (b.p.y - a.p.y) / (l - 1.25 * (a.r + b.r)).max(0.1) < 0.56 }).collect(); c.sort_by_key(|a| hash(&[a.key, b.key, 9]));
        for a in c { let e = make_edge(*a, *b, seed); let ang = |n: &Node, d: Vec3| edges.iter().filter(|x| x.a.key == n.key || x.b.key == n.key).all(|x| { let o = if x.a.key == n.key { x.b.p } else { x.a.p }; flat(o - n.p).normalize().dot(d) < 0.72 }); let d = flat(b.p - a.p).normalize(); if !ang(a, d) || !ang(b, -d) { continue; } if edges.iter().any(|x| flat(x.a.p - a.p).length() < 170.0 && clash(&e, x)) || nets.iter().flatten().any(|n| hits_room(&e, n)) { continue; } ramps.push(e); break; } } }
    let keep: Vec<bool> = ramps.iter().map(|e| !ramps.iter().any(|f| f.key > e.key && flat(f.a.p - e.a.p).length() < 130.0 && clash(e, f))).collect(); let mut k = keep.iter(); ramps.retain(|_| *k.next().unwrap()); edges.extend(ramps);
    let mut dirs: HashMap<u32, Vec<Vec3>> = HashMap::new(); for e in &edges { let d = flat(e.b.p - e.a.p).normalize(); dirs.entry(e.a.key).or_default().push(d); dirs.entry(e.b.key).or_default().push(-d); }
    // side ways: rings and pockets, so that there is seldom one way only
    let near = t.grow(135.0); let mut more: Vec<(u32, Edge)> = vec![]; let parents: Vec<&Edge> = edges.iter().filter(|e| near.hits(flat(e.a.p.min(e.b.p)), flat(e.a.p.max(e.b.p)))).collect();
    for e in &parents { for which in 0..2 { if let Some(q) = side_way(e, which, seed) { if edges.iter().any(|x| x.key != e.key && flat(x.a.p - q.a.p).length() < 130.0 && clash(&q, x)) || nets.iter().flatten().any(|n| hits_room(&q, n)) { continue; } more.push((e.key, q)); } } }
    let good: Vec<bool> = more.iter().map(|(_, q)| !more.iter().any(|(_, x)| x.key > q.key && flat(x.a.p - q.a.p).length() < 90.0 && clash(q, x))).collect(); let mut ends: Vec<Node> = vec![]; for ((_, q), g) in more.into_iter().zip(good) { if !g { continue; } if q.b.room != Room::Junction { let n = q.st.len(); dirs.entry(q.b.key).or_default().push(flat(q.st[n - 2].p - q.b.p).normalize_or(Vec3::X)); ends.push(q.b); } edges.push(q); } nets.push(ends);
    let mut out = vec![]; let mut put = |key: u32, what: What, mut body: Plan| { for p in &mut body.prims { *p = roomy(*p); } let (mut l, mut h) = (Vec3::splat(1e9), Vec3::splat(-1e9)); for p in &body.prims { l = l.min(p.lo); h = h.max(p.hi); } l -= 2.0; h += 2.0; if l.x <= t.hi.x && h.x >= t.lo.x && l.z <= t.hi.z && h.z >= t.lo.z { out.push(Arc::new(Feat { key, what, body, lo: l, hi: h })); } };
    let near = t.grow(75.0); let mut es: Vec<Edge> = edges.into_iter().filter(|e| near.hits(flat(e.a.p.min(e.b.p)), flat(e.a.p.max(e.b.p)))).collect(); es.sort_by_key(|e| e.key);
    for mut e in es { e.day = e.a.net > 0 && matches!(e.way, Way::Tube | Way::Fallen) && hash(&[e.key, 71]) % 100 < 16; let mut b = Plan::default(); body_edge(&e, &mut b); put(e.key, What::E(e), b); }
    let near = t.grow(50.0); for n in nets.iter().flatten() { if !near.hits(flat(n.p), flat(n.p)) { continue; } let ways = dirs.get(&n.key).map(|v| { let mut v = v.clone(); v.sort_by(|a, b| a.x.total_cmp(&b.x)); v }).unwrap_or_default(); let mut b = Plan::default(); body_node(n, &ways, &mut b); put(n.key ^ 0x5a5a5a, What::N(*n, ways), b); }
    out
}
fn tile(seed: u32, i: i32, j: i32) -> Arc<Tile> { static C: OnceLock<Mutex<HashMap<(u32, i32, i32), Arc<Tile>>>> = OnceLock::new(); let c = C.get_or_init(Default::default); if let Some(t) = c.lock().unwrap().get(&(seed, i, j)) { return t.clone(); } let t = Arc::new(make_tile(seed, i, j)); let mut c = c.lock().unwrap(); if c.len() > 400 { c.clear(); } c.insert((seed, i, j), t.clone()); t }
fn feats(seed: u32, a: &Aabb) -> Vec<Arc<Feat>> { let f = |v: f32| (v / TILE).floor() as i32; let mut o: Vec<Arc<Feat>> = vec![]; for j in f(a.lo.z)..=f(a.hi.z) { for i in f(a.lo.x)..=f(a.hi.x) { for q in tile(seed, i, j).iter() { if a.hits(q.lo, q.hi) && !o.iter().any(|x| x.key == q.key) { o.push(q.clone()); } } } } o.sort_by_key(|x| x.key); o }
fn field(seed: u32, lo: Vec3, hi: Vec3) -> Field { let a = Aabb { lo, hi }; let mut p = Plan::default(); for f in feats(seed, &a) { p.prims.extend(f.body.prims.iter().cloned()); } p.lights.clear(); p.finish(&a); Field { ps: p.prims } }

include!("caverns_dress.rs");

impl Scene for Caverns {
    fn ground(&self, m: u32, _: Vec3) -> Ground { match m { MUD => Ground::Silt, COBBLE => Ground::Gravel, SAND => Ground::WetSand, BLOCK | RUBBLE => Ground::Rubble, DRIP | CURTAIN | FLOW | FALL | BOOTS => Ground::WetRock, IRON => Ground::Plate, WOOD => Ground::Wood, ROPE => Ground::Cloth, _ => Ground::WetRock } }
    fn id(&self) -> &'static str { "caverns" } fn title(&self) -> &'static str { "The Caverns" } fn shader(&self) -> &'static str { "caverns.wgsl" }
    fn env(&self) -> Env { Env { ambient: 0.0006, fog: vec3(0.95, 0.97, 1.0), fog_density: 0.0025, torch: vec3(1.0, 0.94, 0.85), torch_power: 16.0, ..Env::default() } }
    fn spawn(&self, seed: u32) -> (Vec3, f32) { let v = self.views(seed); (v[0].1, v[0].2) }
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan) {
        for f in feats(seed, a) { out.prims.extend(f.body.prims.iter().filter(|p| a.hits(p.lo, p.hi)).cloned()); let d = dressed(seed, &f); out.prims.extend(d.prims.iter().filter(|p| a.hits(p.lo, p.hi)).cloned()); out.waters.extend(d.waters.iter().cloned()); out.alive.extend(d.alive.iter().cloned()); let has = |p: Vec3| a.grow(1.0).has(p); out.sounds.extend(d.sounds.iter().filter(|s| has(s.pos)).cloned()); out.notes.extend(d.notes.iter().filter(|s| has(s.pos)).cloned()); }
        for f in feats(seed, &a.grow(45.0)) { out.lights.extend(f.body.lights.iter().cloned()); }
    }
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { find_views(seed) }
}

#[cfg(test)] mod tests { use super::*;
    /// shader and program must agree on the broad shape of the rock, or things set on it float
    #[test] fn mirror() { let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let n = 640usize; let mut r = Rng::new(&[5]); let ps: Vec<Vec4> = (0..n).map(|_| vec4(r.range(-700.0, 700.0), r.range(-15.0, 45.0), r.range(-700.0, 700.0), 0.0)).collect();
        let src = Caverns.source() + "\n@group(0) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(0) @binding(1) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var h: Hit; h.mat = 1u; let m = scene_macro(p, h); let q = lay(p) + fault(p).x + 4.0 * gn(vec3f(p.x * 0.007, 0.0, p.z * 0.007) + 3.5) + 0.1 * gn(p * 0.17); to[g.x] = vec4f(m, q, f32(bedAt(q).rock), fault(p).y); }";
        let pl = g.compute(&src, "tm").unwrap(); let u = wgpu::BufferUsages::STORAGE; let (a, b) = (g.buf(&ps, u), g.zeros(n as u64 * 16, u)); let bg = g.bind(&pl.get_bind_group_layout(0), &[&a, &b]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); c.set_pipeline(&pl); c.set_bind_group(0, &bg, &[]); c.dispatch_workgroups(n as u32 / 64, 1, 1); } g.queue.submit([e.finish()]);
        let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&b)).to_vec(); let (mut bad, mut worst) = (0, 0f32); let mut kinds = [0; 14]; for (p, o) in ps.iter().zip(&o) { let p = p.truncate(); let m = rock(p); let b = strata::strata(p); kinds[b.rock as usize] += 1; worst = worst.max((m - o.x).abs()); if (m - o.x).abs() > 0.004 { bad += 1; if bad < 6 { println!("{p} rust {m} {} {} shader {o}", strata::height(p), b.rock); } } } println!("{bad} of {n} differ, worst {worst}; rocks {kinds:?}"); assert!(bad < 4); }
    /// how steep the broad shape is: over about 0.6 the splats tear
    #[test] fn slope() { let mut r = Rng::new(&[6]); let mut v: Vec<f32> = (0..200_000).map(|_| { let p = vec3(r.range(-700.0, 700.0), r.range(-15.0, 45.0), r.range(-700.0, 700.0)); let e = 0.004; vec3(rock(p + Vec3::X * e) - rock(p), rock(p + Vec3::Y * e) - rock(p), rock(p + Vec3::Z * e) - rock(p)).length() / e }).collect(); v.sort_by(f32::total_cmp); println!("slope median {:.2} 90% {:.2} 99% {:.2} 99.9% {:.2} worst {:.2}", v[100_000], v[180_000], v[198_000], v[199_800], v[199_999]); }
    #[test] fn count() { let a = Aabb::around(vec3(0.0, 14.0, 0.0), vec3(90.0, 45.0, 90.0)); let p = crate::trace::plan(&Caverns, 7, &a); let mut m = [0; 24]; for q in &p.prims { m[q.mat as usize] += 1; } println!("kinds {m:?}"); }
    /// how long a piece of country takes to lay out
    #[test] fn time() { let t = std::time::Instant::now(); for i in 0..6 { make_tile(7, i * 3, 40); } println!("tile {:?}", t.elapsed() / 6); let t = std::time::Instant::now(); let a = Aabb::around(vec3(900.0, 14.0, 900.0), vec3(40.0, 30.0, 40.0)); let fs = feats(9, &a); println!("tiles {:?}", t.elapsed()); let t = std::time::Instant::now(); for f in &fs { dressed(9, f); } println!("dress {} in {:?}", fs.len(), t.elapsed()); let s = std::time::Instant::now(); sites(5, 23.0, &Aabb::around(Vec3::ZERO, Vec3::splat(400.0))); println!("sites {:?}", s.elapsed()); }
    /// walk down the middle of every way near four far-apart places: headroom, width, steps; and count solids by kind in the fullest cells
    #[test] fn walk() { for (seed, x, z) in [(7, 0.0, 0.0), (7, 520.0, -700.0), (3, 0.0, 0.0), (11, -900.0, 300.0)] { let c = vec3(x, 14.0, z); let a = Aabb::around(c, vec3(70.0, 45.0, 70.0)); let p = crate::trace::plan(&Caverns, seed, &a); let fl = Field { ps: p.prims.clone() };
        let (mut ways, mut bad, mut low, mut minh) = (0, vec![], 0, 9f32); for f in feats(seed, &a) { let What::E(e) = &f.what else { continue }; if !a.grow(-3.0).has(e.a.p) || !a.grow(-3.0).has(e.b.p) { continue; } ways += 1; let n = (e.len() / 0.3) as i32; let mut last: Option<(Vec3, f32)> = None; for i in 0..=n { let (q, w) = e.at(i as f32 / n as f32); let d = flat(e.at((i as f32 + 0.5) / n as f32).0 - e.at((i as f32 - 0.5) / n as f32).0).normalize_or(Vec3::X); let sd = d.cross(Vec3::Y);
            // the best footing across the way that can be reached from the last one
            let from = last.map(|l| l.1).unwrap_or(0.0); let mut best: Option<(Vec3, f32, f32)> = None; for k in 0..=12 { let s = (k as f32 / 12.0 * 2.0 - 1.0) * (w * 0.75).min(from.abs() + 0.8); let o = q + sd * s; let o = vec3(o.x, last.map(|l| l.0.y).unwrap_or(q.y) + 1.0, o.z); if fl.d(o) < 0.24 { continue; } let Some(g) = fl.floor(o) else { continue }; let Some(r) = fl.roof(o) else { continue }; let h = r.y - g.y; if h < 0.95 { continue; } let step = last.map(|l: (Vec3, f32)| (g.y - l.0.y).abs()).unwrap_or(0.0); let cost = step * 3.0 + (s - from).abs() + s.abs() * 0.1; if step < 0.62 && best.map(|b| cost < b.2).unwrap_or(true) { best = Some((g, s, cost)); minh = minh.min(h); } } match best { Some(b) => last = Some((b.0, b.1)), None => { low += 1; if bad.len() < 6 && last.is_some() { bad.push(format!("{:?} {:.1},{:.1},{:.1}", e.way, q.x, q.y, q.z)); } last = None; } } } }
        let g = crate::grid::Grid::build(&p.prims, &a); let mut top: Vec<usize> = (0..g.cells.len()).collect(); top.sort_by_key(|i| std::cmp::Reverse(g.cells[*i][1])); let over = g.cells.iter().filter(|c| c[1] > 110).count(); let used = g.cells.iter().filter(|c| c[1] > 0).count(); println!("seed {seed} {x},{z}: {ways} ways, {low} steps lost {bad:?}, least headroom {minh:.2}; {} solids, cells over 110: {over} of {used}", p.prims.len()); for t in top.iter().take(1) { let mut m = [0; 24]; for k in 0..g.cells[*t][1] { m[p.prims[g.idx[(g.cells[*t][0] + k) as usize] as usize].mat as usize] += 1; } let q = [*t as u32 % g.dim[0], *t as u32 / g.dim[0] % g.dim[1], *t as u32 / g.dim[0] / g.dim[1]]; println!("  fullest {} at {},{},{} {m:?}", g.cells[*t][1], (q[0] as i32 + g.org[0]) * 2, (q[1] as i32 + g.org[1]) * 2, (q[2] as i32 + g.org[2]) * 2); } } }
}
