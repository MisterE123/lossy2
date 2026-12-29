//! The Caverns: an endless limestone cave, laid out by its own geology.
//! Three levels were dissolved one after another as the valley outside cut down: the lowest still carries the stream, the two above were left dry.
//! Each level is a net of junctions joined by passages; ramps and canyons, cut by the water as it found its way down, join the levels.
//! Order of making: `tile` (where everything is) -> `Feat.body` (the voids and the sediment in them) -> `dress` (all that is set upon those surfaces, found by casting rays at them).
use super::*;
use std::{collections::HashMap, f32::consts::PI, sync::{Arc, Mutex, OnceLock}};
#[path = "strata.rs"] mod strata;
#[path = "museum/loans.rs"] pub(super) mod loans;
pub struct Caverns;

// materials: the same numbers are used in shaders/caverns.wgsl
const LIME: u32 = 1; const MUD: u32 = 2; const COBBLE: u32 = 3; const SAND: u32 = 4; const BLOCK: u32 = 5; const DRIP: u32 = 6; const CURTAIN: u32 = 7; const FLOW: u32 = 8; const SKIN: u32 = 9; const SHAFT: u32 = 10;
const ROPE: u32 = 11; const IRON: u32 = 12; const WAX: u32 = 13; const WOOD: u32 = 14; const CHALK: u32 = 15; const SOOT: u32 = 16; const FALL: u32 = 17; const CRYSTAL: u32 = 18; const BOOTS: u32 = 19; const RUBBLE: u32 = 20; const WORN: u32 = 21; const ARROW: u32 = 22; const FOSSIL: u32 = 23; const GYPR: u32 = 24; const MARB: u32 = 25; const LAVA: u32 = 26; const ICE: u32 = 27; const GLOW: u32 = 28; const CONC: u32 = 30; const LENS: u32 = 31; const PIPE: u32 = 32; const ENAM: u32 = 33;
// building order
const L_SKIN: u32 = 1; const L_FILL: u32 = 4; const L_DUG: u32 = 5; const L_GROWN: u32 = 6; const L_THING: u32 = 7; const L_MARK: u32 = 8; // from 4 on, solids are set on the finished rock

// ---- the shader's noise, bit for bit, so that things can be set on the surface as it will really be
use crate::sdf::gn;
fn rot3(p: Vec3) -> Vec3 { vec3(0.8 * p.y + 0.6 * p.z, -0.8 * p.x + 0.36 * p.y - 0.48 * p.z, -0.6 * p.x - 0.48 * p.y + 0.64 * p.z) }
fn fbm(p0: Vec3, oct: i32) -> f32 { let (mut p, mut a, mut s) = (p0, 0.5, 0.0); for _ in 0..oct { s += a * gn(p); p = rot3(p) * 2.03 + vec3(17.1, 3.7, 9.2); a *= 0.5; } s }
/// height of the old water table: the whole cave drapes over it
/// the level of every sea: one for the whole world, for all seas are one water, and lower than the ground water anywhere, for that runs to it
const SEA_LEVEL: f32 = -10.0;
/// the ground water far from any sea (`Spot::table` has it where a coast may be near)
fn table(p: Vec3) -> f32 { 9.0 * gn(vec3(p.x / 210.0, 0.5, p.z / 210.0)) }
fn rock(p: Vec3) -> f32 { 0.20 * fbm(p * 0.62, 3) + strata::shape(p) + 0.045 * gn(rot3(p) * 2.9) + 0.020 * gn(p * 6.3) }
fn macro_of(q: &Prim, p: Vec3, amp: f32) -> f32 { match q.mat { WORN if q.par.y == 0.5 => { let k = (((p.y - q.par.w).abs() - 0.10) / 0.7).clamp(0.0, 1.0); 1.2 * rock(p) * k * k * (3.0 - 2.0 * k) } LIME | SKIN | SHAFT | FOSSIL | GYPR | MARB => amp * rock(p), LAVA | ICE if !(0.5..10.0).contains(&q.par.y) => amp * rock(p), _ => 0.0 } }
/// does it bear the broad shape of the rock? Then what lies on a shaped wall, or is cut into it, gets the shape from that wall
pub fn shaped(q: &Prim) -> bool { q.op < 2 && q.layer < L_GROWN && match q.mat { LIME | SKIN | SHAFT | FOSSIL | GYPR | MARB => true, LAVA | ICE => !(0.5..10.0).contains(&q.par.y), _ => false } }
/// how strong the broad shape is here: mixed where two hollows meet, that nothing jumps from one to the next (mixOn in field.wgsl)
pub fn mixed(amp: f32, p: &Prim, d: f32, e: f32) -> f32 { if p.layer >= L_FILL || p.op > 1 { return amp; } let o = if p.op == 0 { d - e } else { -e - d }; if o <= -0.30 { return amp; } let t = ((o + 0.30) / 0.60).clamp(0.0, 1.0); let t = t * t * (3.0 - 2.0 * t); let a = if matches!(p.mat, LAVA | ICE) { 1.0 - 0.7 * p.par.w.clamp(0.0, 1.0) } else { 1.0 }; amp + (a - amp) * t }

/// so many bodies beyond 52 m are made for one plan (about a second), the rest for the next
const FAR: usize = 350;
/// bodies near a place, for casting rays at: sorted into cells of two metres
use glam::{IVec3, ivec3};
/// what must be known of a solid before one asks it: `thick` is how deep a point can lie in it at most, and its fillet
#[derive(Clone, Copy)] struct Brief { lo: Vec3, thick: f32, hi: Vec3, op: u8, grown: bool, cut: u32 }
fn brief(p: &Prim) -> Brief { let thick = match p.kind { 1 if p.par.z < -9.0 => (-p.par.z - 10.0) * 0.4, 1 => p.size.max_element() + 0.3 + 2.4 * p.par.z.max(0.0), _ => 1e9 } + p.blend.max(0.0) + if shaped(p) { 2.0 } else { 0.0 }; Brief { lo: p.lo, thick, hi: p.hi, op: p.op as u8, cut: u32::MAX, grown: p.layer >= L_FILL } }
/// what can be seen from the middle of a plan, before anything grown stands in it
struct Sight { f: Field, eyes: Vec<Vec3>, a: Aabb }
impl Sight {
    fn new(p: &Plan, a: &Aabb) -> Sight { let f = Field::over(p.prims.iter().filter(|q| q.op != Op::Paint as u32).cloned().collect(), a.lo, a.hi); let m = (a.lo + a.hi) * 0.5; let mut eyes = vec![m]; for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] { if (1..=5).all(|i| f.d(m + d * i as f32 * 0.25) > 0.15) { eyes.push(m + d * 1.25); } } Sight { f, eyes, a: *a } }
    /// how far one sees from o towards d, at most l: and whether that is because the plan ends there
    fn far(&self, o: Vec3, d: Vec3, l: f32) -> (f32, bool) { let mut t = 0.05; for _ in 0..90 { if t >= l { return (l, false); } let w = o + d * t; if !self.a.grow(-0.5).has(w) { return (t, true); } let e = self.f.d(w); if e < 0.01 { return (t, false); } t += (e * 0.9).clamp(0.05, 4.0); } (t, false) }
    fn sees(&self, s: &crate::plan::Set) -> bool { let (mut lo, mut hi) = (s.pos - 0.3 * s.scale, s.pos + 0.3 * s.scale); for p in &s.until { lo = lo.min(p.lo); hi = hi.max(p.hi); } let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5); if self.eyes[0].distance(c) < 5.0 + h.length() { return true; } let near = h.max_element().min(3.0) * 0.8 + 0.45; let at = [c, c + vec3(0.0, h.y, 0.0), c - vec3(0.0, h.y, 0.0), c + vec3(h.x, 0.0, h.z) * 0.9, c - vec3(h.x, 0.0, h.z) * 0.9, c + vec3(h.x, 0.0, -h.z) * 0.9, c - vec3(h.x, 0.0, -h.z) * 0.9]; self.eyes.iter().any(|o| at.iter().any(|q| { let v = *q - *o; let l = v.length(); let (t, out) = self.far(*o, v / l, l); out || t > l - near })) }
    fn ends(&self) -> Vec<Vec3> { let n = crate::plan::SIGHTS; let hit = Mutex::new(vec![]); many(n / 50, &|q| for i in q * 50..q * 50 + 50 { let y = 1.0 - (2 * i + 1) as f32 / n as f32; let r = (1.0 - y * y).sqrt(); let a = i as f32 * 2.39996; let d = vec3(r * a.cos(), y, r * a.sin()); if self.far(self.eyes[0], d, 200.0).1 { hit.lock().unwrap().push(d); } }); hit.into_inner().unwrap() }
}
struct Field { ps: Vec<Prim>, bx: Vec<Brief>, cuts: Vec<(Vec3, f32)>, org: IVec3, dim: IVec3,
    /// what comes near each cube of 2 m: first the rock, then from the number on what lies and grows on it
    cells: Vec<(Vec<u32>, u32)>,
    /// what is known here ends there: beyond it all looks like rock, and is not. A look that ends outside has found nothing (stalactites hung from that false roof in mid-air)
    lo: Vec3, hi: Vec3 }
trait Put { fn put(&mut self, k: u32, grown: bool); } impl Put for (Vec<u32>, u32) { fn put(&mut self, k: u32, grown: bool) { if grown { self.0.push(k); } else { self.0.insert(self.1 as usize, k); self.1 += 1; } } }
impl Field {
    fn new(ps: Vec<Prim>) -> Self { let (mut l, mut h) = (Vec3::splat(1e9), Vec3::splat(-1e9)); for p in &ps { l = l.min(p.lo); h = h.max(p.hi); } if l.x > h.x { l = Vec3::ZERO; h = Vec3::ZERO; } let mut f = Field::over(ps, l, h); f.lo = Vec3::splat(-1e9); f.hi = Vec3::splat(1e9); f }
    /// only what lies between lo and hi can be asked for
    fn over(ps: Vec<Prim>, lo: Vec3, hi: Vec3) -> Self { let org = ((lo - 1.5) * 0.5).floor().as_ivec3(); let dim = ((hi + 1.5) * 0.5).floor().as_ivec3() - org + 1; let mut f = Field { ps: Vec::with_capacity(ps.len() + 64), bx: Vec::with_capacity(ps.len() + 64), cuts: vec![], org, dim, cells: vec![(vec![], 0); (dim.x * dim.y * dim.z) as usize], lo, hi }; for p in ps { f.push(p); } f }
    fn push(&mut self, p: Prim) { let k = self.ps.len() as u32; let mut br = brief(&p);
        // A block is asked about thousands of times. Its cutting planes depend only on the block.
        if p.kind == 7 && p.par.z >= 0.0 { br.cut = self.cuts.len() as u32; self.cuts.extend(crate::sdf::cuts(&p)); }
        let a = (((p.lo - 1.5) * 0.5).floor().as_ivec3() - self.org).max(IVec3::ZERO); let b = (((p.hi + 1.5) * 0.5).floor().as_ivec3() - self.org).min(self.dim - 1); for z in a.z..=b.z { for y in a.y..=b.y { for x in a.x..=b.x { self.cells[(x + self.dim.x * (y + self.dim.y * z)) as usize].put(k, br.grown); } } } self.bx.push(br); self.ps.push(p); }
    fn near(&self, w: Vec3) -> &[u32] { self.parts(w).0 }
    fn parts(&self, w: Vec3) -> (&[u32], usize) { let c = (w * 0.5).floor().as_ivec3() - self.org; if c.cmplt(IVec3::ZERO).any() || c.cmpge(self.dim).any() { return (&[], 0); } let c = &self.cells[(c.x + self.dim.x * (c.y + self.dim.y * c.z)) as usize]; (&c.0, c.1 as usize) }
    fn d(&self, w: Vec3) -> f32 { self.but(w, &|_| false) }
    /// the distance to everything except what `not` names
    fn but(&self, w: Vec3, not: &dyn Fn(usize) -> bool) -> f32 { self.who(w, not).0 }
    /// the same, and which solid it is that one meets there
    fn who(&self, w: Vec3, not: &dyn Fn(usize) -> bool) -> (f32, Option<&Prim>) { let mut d = -50.0f32; let mut m: Option<&Prim> = None; let mut based = false; let mut amp = 1.0f32; let mut mac: Option<f32> = None; let (near, split) = self.parts(w); /* first the rock and what was hewn out of it, then what lies and grows on it */
        for grown in [false, true] { if grown { if let (true, Some(q)) = (d.abs() < 0.5, m) { let v = macro_of(q, w, amp); d += v; mac = Some(v); based = true; } } for &i in if grown { &near[split..] } else { &near[..split] } { let b = &self.bx[i as usize]; let bd = (b.lo - w).max(w - b.hi).max(Vec3::ZERO); if bd.max_element() > 1.5 { continue; } let bd = bd.length(); if bd > 0.0 && (b.op == 0 && bd > d + 0.35 || b.op == 1 && 0.35 - bd < d || b.op == 2) { continue; } /* what the engine leaves out */ if b.op == 0 && d + b.thick < 0.0 { /* deeper in the rock than this body is thick: it changes nothing */ continue; } if not(i as usize) { continue; }
            let p = &self.ps[i as usize];
            // A cover marks the surface without becoming its substrate
            // (as in field.wgsl). Otherwise mud under a coat acquires
            // the rock's displacement a second time in contact queries.
            if p.op == Op::Paint as u32 && p.mat == SKIN && p.par.y >= 10.0 { continue; }
            let mut e = if p.kind == 9 && p.op < 2 && !shaped(p) {
                let limit = if p.op == 0 { d } else { -d };
                let v = crate::sdf::curve_d(p, w, limit + p.blend.max(0.30) + 0.001);
                if v == f32::INFINITY { continue; }
                v
            } else if p.kind == 1 && p.par.z < 0.0 && p.op == 0 && b.grown && !shaped(p)
                && p.size.y > p.par.x && p.round >= 0.0 && p.blend >= 0.0 {
                let v = crate::sdf::pile(p, w, d);
                if v == f32::INFINITY { continue; }
                v
            } else if b.cut == u32::MAX { crate::sdf::prim(p, w) } else {
                let start = b.cut as usize;
                let l = Quat::from_vec4(p.rot).conjugate() * (w - p.pos);
                crate::sdf::block(p, l, self.cuts[start..start + p.par.x as usize].iter().copied())
            };
            amp = mixed(amp, p, d, e); let mut keep = false; if let Some(v) = mac { if shaped(p) { keep = true; e += if p.op == 0 { v } else { -v }; } } match p.op { 0 => { if e < d { m = Some(p); based = keep; } d = crate::sdf::smin(d, e, p.blend); } 1 => { if -e > d { m = Some(p); based = keep; } d = -crate::sdf::smin(-d, e, p.blend); } _ => if e < 0.0 { m = Some(p); } } } }
        (match m { Some(q) if d.abs() < 0.5 && !based => d + macro_of(q, w, amp), _ => d }, m) }
    fn cast(&self, o: Vec3, dir: Vec3, max: f32) -> Option<Vec3> { self.cast_from(o, dir, max, self.d(o)) }
    // Often we have just asked whether the starting point is in the rock. The first step is known already.
    fn cast_from(&self, o: Vec3, dir: Vec3, max: f32, d0: f32) -> Option<Vec3> { let mut t = 0.0; for k in 0..140 { let p = o + dir * t; let d = if k == 0 && p.to_array().map(f32::to_bits) == o.to_array().map(f32::to_bits) { d0 } else { self.d(p) }; if d < 0.004 { return if t > 0.01 && p.cmpge(self.lo).all() && p.cmple(self.hi).all() { Some(p) } else { None }; } t += (d * 0.75).clamp(0.004, 0.8); if t > max { return None; } } None }
    fn n(&self, p: Vec3) -> Vec3 { let e = 0.06; vec3(self.d(p + Vec3::X * e) - self.d(p - Vec3::X * e), self.d(p + Vec3::Y * e) - self.d(p - Vec3::Y * e), self.d(p + Vec3::Z * e) - self.d(p - Vec3::Z * e)).normalize_or(Vec3::Y) }
    /// straight down on to the ground. Close to it the way that is left is told by how fast it came nearer, which takes half as many looks as to creep up to it
    fn floor(&self, p: Vec3) -> Option<Vec3> { self.floor_from(p, self.d(p)) }
    /// the same, with the distance at p known already
    fn floor_from(&self, p: Vec3, d0: f32) -> Option<Vec3> { let mut t = 0.0; let mut was: Option<(f32, f32)> = None; for k in 0..140 { let q = p - Vec3::Y * t; let d = if k == 0 { d0 } else { self.d(q) }; if d < 0.004 { return if t > 0.01 && q.cmpge(self.lo).all() && q.cmple(self.hi).all() { Some(if d < -0.004 { /* a little too deep: back to where the ground was crossed */ let (a, b) = was.unwrap_or((t, 0.004)); q + Vec3::Y * ((t - a) * -d / (b - d).max(1e-4)) } else { q }) } else { None }; } let step = match was { Some((a, b)) if d < 0.12 && b > d => { let k = ((b - d) / (t - a)).clamp(0.4, 1.0); d / k * 0.98 } _ => d * 0.75 }; was = Some((t, d)); t += step.clamp(0.004, 0.8); if t > 30.0 { return None; } } None } fn roof(&self, p: Vec3) -> Option<Vec3> { self.cast(p, Vec3::Y, 40.0) }
    fn roof_from(&self, p: Vec3, d0: f32) -> Option<Vec3> { self.cast_from(p, Vec3::Y, 40.0, d0) }
}

struct Feat { key: u32, what: What, body: Plan, heaps: Vec<Heap>, events: Vec<Rockfall>, lo: Vec3, hi: Vec3 }
impl Feat { /// what it is remembered by: its number alone could be that of another one somewhere else in the world
    fn id(&self) -> (u32, u32, u32) { (self.key, self.lo.x.to_bits(), self.hi.z.to_bits()) } }
type Tile = Vec<Arc<Feat>>;
const TILE: f32 = 96.0;

/// The relief of the beds (rock()) sets the wall back into the rock by up to a third of a metre: beyond the box of the solid that was hewn out. Close to, the engine asks only solids whose box is within a few centimetres,
/// finds none, and leaves a ragged hole. So the boxes of all that carries relief are made wider by as much.
fn roomy(mut p: Prim) -> Prim { if p.op != Op::Paint as u32 && p.layer < L_FILL && matches!(p.mat, LIME | SKIN | SHAFT | FOSSIL | GYPR | MARB | LAVA | ICE) && !p.lo.is_nan() && p.id == 0 { p.lo -= 0.36; p.hi += 0.36; p.id = 1; } p }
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

include!("caverns_make.rs");
include!("caverns_kinds.rs"); include!("caverns_sea.rs"); include!("caverns_basin.rs"); include!("caverns_grow.rs"); include!("caverns_net.rs"); include!("caverns_shore.rs");

// Who asks for a piece of the plan may need it again after all the neighbouring pieces have been made.
// Keep everything asked for since the oldest plan still at work. Only a full cache needs to ask when that was.
fn tick() -> u64 { static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }
static PLANS: Mutex<(Vec<u64>, Vec<Box<dyn FnOnce() + Send>>)> = Mutex::new((vec![], vec![]));
struct Planning(u64);
impl Planning { fn begin() -> Self { let mut p = PLANS.lock().unwrap(); let start = tick(); p.0.push(start); Self(start) } }
impl Drop for Planning {
    fn drop(&mut self) {
        let later = { let mut p = PLANS.lock().unwrap(); p.0.retain(|&t| t != self.0); std::mem::take(&mut p.1) };
        for trim in later { trim(); }
    }
}

/// what is worked out once and remembered. Where two threads want the same, one works and the other waits: they used to do the whole work side by side, up to ten times over
type Kept<K, V> = OnceLock<Mutex<Remember<K, V>>>;
struct Remember<K, V> { by: HashMap<K, (u64, Arc<OnceLock<V>>)>, age: std::collections::BTreeMap<u64, K>, later: bool }
impl<K: Copy + std::hash::Hash + Eq + Send + 'static, V: Send + Sync + 'static> Remember<K, V> {
    fn trim(cache: &'static Mutex<Self>, most: usize, again: bool) {
        let mut gone = vec![];
        let mut c = cache.lock().unwrap(); if c.later && !again { return; } c.later = false;
        if c.by.len() <= most { return; }
        let mut plans = PLANS.lock().unwrap(); let first = plans.0.first().copied().unwrap_or(u64::MAX);
        // A cell without an answer may be in somebody's hands. Passing it over costs less than doing the same work twice.
        let old: Vec<_> = c.age.range(..first).filter_map(|(&t, &k)| c.by[&k].1.get().map(|_| (t, k))).take(c.by.len() - most).collect();
        for (t, k) in old { c.age.remove(&t); gone.push(c.by.remove(&k).unwrap()); }
        if c.by.len() > most && !plans.0.is_empty() { c.later = true; plans.1.push(Box::new(move || Self::trim(cache, most, true))); }
        // A single map may own thousands of bodies. Let the next reader in before freeing them.
        drop(plans); drop(c); drop(gone);
    }
}
fn once<K: Copy + std::hash::Hash + Eq + Send + 'static, V: Clone + Send + Sync + 'static>(c: &'static Kept<K, V>, k: K, most: usize, f: impl FnOnce() -> V) -> V {
    let cache = c.get_or_init(|| Mutex::new(Remember { by: HashMap::new(), age: Default::default(), later: false }));
    let (cell, full) = {
        let mut c = cache.lock().unwrap(); let t = tick();
        let cell = if let Some((old, cell)) = c.by.get_mut(&k) { let last = std::mem::replace(old, t); let cell = cell.clone(); c.age.remove(&last); cell }
            else { let cell = Arc::new(OnceLock::new()); c.by.insert(k, (t, cell.clone())); cell };
        c.age.insert(t, k); (cell, c.by.len() > most)
    };
    if let Some(v) = cell.get() { return v.clone(); }
    let make = || { let prof = { static P: OnceLock<bool> = OnceLock::new(); *P.get_or_init(|| std::env::var("PROF").is_ok()) }; /* who waits for another keeps no core busy: a course may take it meanwhile */ let rest = std::cell::Cell::new(Busy::own().then(|| Busy::with(-1))); let f = || { rest.set(None); f() }; if !prof { return cell.get_or_init(f).clone(); } let t0 = std::time::Instant::now(); let mut mine = false; let v = cell.get_or_init(|| { mine = true; f() }).clone(); let t = t0.elapsed().as_secs_f32(); if t > 0.4 { eprintln!("PROF once {t:.2} s {}: {} for {}", if mine { "made" } else { "waited" }, std::any::type_name::<V>().rsplit("caverns::").next().unwrap_or(""), std::any::type_name::<K>()); } v };
    let v = make(); if full { Remember::trim(cache, most, false); } v
}
fn tile(seed: u32, i: i32, j: i32) -> Arc<Tile> { static C: Kept<(u32, i32, i32), Arc<Tile>> = OnceLock::new(); once(&C, (seed, i, j), 400, || Arc::new(if seed & GAME != 0 { net_tile(seed, i, j) } else { make_tile(seed, i, j) })) }
fn feats(seed: u32, a: &Aabb) -> Vec<Arc<Feat>> { let f = |v: f32| (v / TILE).floor() as i32; let mut o: Vec<Arc<Feat>> = vec![]; for j in f(a.lo.z)..=f(a.hi.z) { for i in f(a.lo.x)..=f(a.hi.x) { for q in tile(seed, i, j).iter() { if a.hits(q.lo, q.hi) && !o.iter().any(|x| x.key == q.key) { o.push(q.clone()); } } } } o.sort_by_key(|x| x.key); o }
fn field(seed: u32, lo: Vec3, hi: Vec3) -> Field { let a = Aabb { lo, hi }; let mut p = Plan::default(); for f in feats(seed, &a) { p.prims.extend(kept(seed, &f).iter().cloned()); } p.lights.clear(); p.finish(&a); Field::over(p.prims, lo, hi) }

include!("caverns_dress.rs");
include!("caverns_loose.rs");
include!("caverns_fall_event.rs");
include!("caverns_survey.rs");
include!("caverns_new.rs");
include!("caverns_brook.rs"); include!("caverns_dams.rs"); include!("caverns_fall.rs"); include!("caverns_water.rs"); include!("caverns_course.rs"); include!("caverns_drops.rs"); include!("caverns_show.rs"); include!("caverns_find.rs");

/// A way waits only for the rock it touches. Begin with what the longest jobs need, and among equals with what most others need.
fn ahead(seed: u32, fs: &[Arc<Feat>], a: &Aabb) {
    // A mouth just beyond the plan may send a fall into it.
    let mut courses = vec![]; for high in [false, true] { if high && !rains() { break; } courses.extend(squares_in(seed, a.lo - REACH, a.hi + REACH, high).into_iter().map(|(x, z)| (x, z, high))); }
    ordered_work(seed, fs, &courses, &tiles(a));
}
/// the same for certain ways, courses and tiles of water, wherever they lie
fn ordered_work(seed: u32, fs: &[Arc<Feat>], courses: &[(i32, i32, bool)], waters: &[(i32, i32)]) {
    let _plan = Planning::begin();
    #[derive(Clone, Copy, Hash, PartialEq, Eq)]
    enum Job { Keep(usize), Wet(usize), Lay(usize), Dress(usize), Raw(i32, i32, bool), Course(i32, i32, bool), Sea(i32, i32), Pond(i32, i32) }
    use Job::*;
    struct Work { seed: u32, rain: bool, fs: Vec<Arc<Feat>>, ids: HashMap<(u32, u32, u32), usize>, jobs: Vec<Job>, by: HashMap<Job, usize>, after: Vec<Vec<usize>>, need: Vec<usize>, cost: Vec<usize> }
    impl Work {
        fn feature(&mut self, f: Arc<Feat>) -> usize { *self.ids.entry(f.id()).or_insert_with(|| { self.fs.push(f); self.fs.len() - 1 }) }
        fn wet(&mut self, i: usize, before: &mut Vec<usize>) {
            if gets_wet(&self.fs[i]) { before.push(self.add(Wet(i))); }
        }
        fn sea(&mut self, lo: Vec3, hi: Vec3, before: &mut Vec<usize>) { let (a, b) = (home(lo), home(hi - 0.01)); for z in a.1..=b.1 { for x in a.0..=b.0 { if !sea_comes(self.seed, x, z).is_empty() { before.push(self.add(Sea(x, z))); } } } }
        fn add(&mut self, job: Job) -> usize {
            if let Some(&i) = self.by.get(&job) { return i; }
            let seed = self.seed; let mut before = vec![];
            let cost = match job {
                Keep(i) => self.fs[i].body.prims.len(),
                Wet(i) | Lay(i) | Dress(i) => {
                    let f = self.fs[i].clone(); let area = Aabb { lo: f.lo, hi: f.hi };
                    let area = if matches!(job, Lay(_)) { area } else { area.grow(3.0) };
                    // The sea and its cliffs touch everything round them, but ask only for the bare rock of one stretch.
                    let shore = if let What::S(b) = &f.what { Some(b) } else { None };
                    if let Some(b) = shore { if matches!(job, Lay(_)) && !b.open { for q in feats(seed, &b.looks()) { let j = self.feature(q); before.push(self.add(Keep(j))); } } }
                    else { for q in feats(seed, &area) {
                        let j = self.feature(q);
                        match job {
                            Wet(_) => before.push(self.add(Keep(j))),
                            Lay(_) => { before.push(self.add(Keep(j))); self.wet(j, &mut before); }
                            _ => { before.push(self.add(Lay(j))); self.wet(j, &mut before); }
                        }
                    } }
                    if matches!(job, Dress(_)) {
                        for (x,z) in fall_courses(seed,&f) { before.push(self.add(Course(x,z,false))); }
                    }
                    f.body.prims.len() * if matches!(job, Dress(_)) { 3 } else { 1 }
                }
                Raw(x, z, high) => {
                    let input = course_points(seed, x, z, high);
                    let (d, l, h) = &*input;
                    if !d.is_empty() {
                        let (lo, hi, _) = course_area(*l, *h); self.sea(lo, hi, &mut before); for q in feats(seed, &Aabb { lo, hi }) { let i = self.feature(q); before.push(self.add(Lay(i))); self.wet(i, &mut before); }
                        // The everyday water has built its dams before a flood comes.
                        if high && dammed() { for (u, v) in squares_in(seed, lo - 1.0, hi + 1.0, false) { before.push(self.add(Raw(u, v, false))); } }
                    }
                    d.len() * 12
                }
                Course(x, z, high) => {
                    let input = course_points(seed, x, z, high);
                    let d = &input.0;
                    if !d.is_empty() {
                        before.push(self.add(Raw(x, z, high)));
                        for (u, v) in RING {
                            let (i, j) = (x + u, z + v);
                            if d.iter().any(|q| if q.s.room { q.touches((i, j), OVER) } else { weigh(q.s.p, i, j) > 0.0 }) && !course_points(seed, i, j, high).0.is_empty() {
                                before.push(self.add(Raw(i, j, high)));
                            }
                        }
                        if high { for v in z-1..=z+1 { for u in x-1..=x+1 { before.push(self.add(Course(u, v, false))); } } }
                    }
                    d.len()
                }
                // the sea in one tile finds its way through the rock as it stands there
                Sea(x, z) => { for (q, _) in sea_comes(seed, x, z) { for f in feats(seed, &sea_rock(q.y, x, z)) { let j = self.feature(f); before.push(self.add(Lay(j))); self.wet(j, &mut before); } } 1 }
                Pond(x, z) => {
                    let lo = vec3(x as f32 * WT, 0.0, z as f32 * WT); let hi = lo + vec3(WT, 0.0, WT);
                    for high in [false, true] { if high && !self.rain { break; } for (u, v) in squares_in(seed, lo - WS, hi + WS, high) { before.push(self.add(Course(u, v, high))); } }
                    self.sea(lo, hi, &mut before);
                    1
                }
            };
            let i = self.jobs.len(); self.jobs.push(job); self.by.insert(job, i); self.after.push(vec![]); self.cost.push(cost); self.need.push(before.len());
            for b in before { self.after[b].push(i); } i
        }
    }
    let mut w = Work { seed, rain: rains(), fs: vec![], ids: HashMap::new(), jobs: vec![], by: HashMap::new(), after: vec![], need: vec![], cost: vec![] };
    for f in fs { let i = w.feature(f.clone()); w.add(Dress(i)); }
    for &(x, z, high) in courses { w.add(Course(x, z, high)); }
    for &(x, z) in waters { w.add(Pond(x, z)); }
    let n = w.jobs.len();
    // Count the longest way still to go from here. The number of solids and the length of a stream stand in for time.
    for i in (0..n).rev() { w.cost[i] += w.after[i].iter().map(|&j| w.cost[j]).max().unwrap_or(0); }
    let rank = |i: usize| (w.cost[i] * (8 + w.after[i].len().min(32)), i);
    let ready: std::collections::BinaryHeap<_> = (0..n).filter(|&i| w.need[i] == 0).map(rank).collect();
    let prof = std::env::var("PROF").is_ok(); let slow = Mutex::new((0.0f32, 0usize)); let sums = Mutex::new([(0usize, 0.0f32); 8]); let began = std::time::Instant::now();
    let queue = Mutex::new((ready, w.need, false)); let wake = std::sync::Condvar::new();
    // Every input was put in the list before its user. Thus the first unfinished job is running or ready, even with just one worker.
    // Nobody holds the queue while making anything. A lookup missed here makes its own inputs in the same order, never waiting for a queued job.
    many(n, &|_| {
        let i = {
            let mut q = queue.lock().unwrap();
            loop {
                if q.2 { return; }
                if let Some((_, i)) = q.0.pop() { break i; }
                // Lend the core to the columns of the remaining courses while no job is ready.
                let _idle = Busy::with(-1);
                q = wake.wait(q).unwrap();
            }
        };
        let start = std::time::Instant::now();
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match w.jobs[i] {
            Keep(k) => { kept(seed, &w.fs[k]); } Wet(k) => { wets(seed, &w.fs[k]); } Lay(k) => { laid(seed, &w.fs[k]); } Dress(k) => { dressed(seed, &w.fs[k]); }
            Raw(x, z, high) => { raw(seed, x, z, high); } Course(x, z, high) => { course(seed, x, z, high); } Sea(x, z) => { sea_ponds(seed, x, z); } Pond(x, z) => { ponds_in(seed, x, z, w.rain); }
        }));
        if prof { let s = match w.jobs[i] { Keep(_) => 0, Wet(_) => 1, Lay(_) => 2, Dress(_) => 3, Raw(..) => 4, Course(..) => 5, Pond(..) => 6, Sea(..) => 7 }; let mut c = sums.lock().unwrap(); c[s].0 += 1; c[s].1 += start.elapsed().as_secs_f32(); }
        if prof { if let Wet(k) | Lay(k) | Dress(k) = w.jobs[i] {
            let t = start.elapsed().as_secs_f32(); let f = &w.fs[k];
            let what = match w.jobs[i] { Wet(_) => "wet", Lay(_) => "laid", _ => { let mut s = slow.lock().unwrap(); if t > s.0 { *s = (t, k); } "dressed" } };
            if t > 0.5 { eprintln!("PROF {what} {t:.2} s: {} to {}, {} solids", f.lo, f.hi, f.body.prims.len()); }
        } }
        let mut q = queue.lock().unwrap();
        if let Err(e) = done { q.2 = true; drop(q); wake.notify_all(); std::panic::resume_unwind(e); }
        for &j in &w.after[i] { q.1[j] -= 1; if q.1[j] == 0 { q.0.push(rank(j)); wake.notify_one(); } }
    });
    if prof { let c = sums.into_inner().unwrap(); eprintln!("PROF ahead {:.2} s for {} asked: {}", began.elapsed().as_secs_f32(), fs.len(), ["kept", "wet", "laid", "dressed", "raw", "course", "pond", "sea"].iter().zip(c).map(|(n, (k, t))| format!("{n} {k} in {t:.1} s")).collect::<Vec<_>>().join(", ")); }
    if prof { let (t, i) = slow.into_inner().unwrap(); if t > 0.0 { let f = &w.fs[i]; eprintln!("PROF slowest {t:.2} s: {} to {}", f.lo, f.hi); } }
}
/// how many cores the planning keeps busy just now
static BUSY: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
thread_local! { static OWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
struct Busy(isize); impl Busy { /// a thread that is counted: only such a one has a core to lend
    fn own() -> bool { OWN.with(|o| o.get()) } fn with(n: isize) -> Busy { BUSY.fetch_add(n, std::sync::atomic::Ordering::Relaxed); Busy(n) } } impl Drop for Busy { fn drop(&mut self) { BUSY.fetch_sub(self.0, std::sync::atomic::Ordering::Relaxed); } }
fn many(n: usize, f: &(dyn Fn(usize) + Sync)) { let next = std::sync::atomic::AtomicUsize::new(0); let k = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).clamp(1, n.max(1)); std::thread::scope(|s| { for _ in 0..k { s.spawn(|| { let _b = Busy::with(1); OWN.with(|o| o.set(true)); loop { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= n { break; } f(i); } }); } }); }

/// A course can take hundreds of rounds. Start helpers only when cores are free,
/// then reuse them. All workers read one snapshot and return their columns in order.
fn rounds<'s, 'env: 's, D: Send + Sync + 's, T: Send + 's>(
    scope: &'s std::thread::Scope<'s, 'env>, f: &'s (dyn Fn(&D, usize) -> T + Sync),
) -> impl FnMut(D, usize) -> (D, Vec<T>) + 's + use<'s, 'env, D, T> {
    use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, mpsc};
    struct Round<D> { data: D, next: AtomicUsize, n: usize }
    let work = move |r: &Round<D>| {
        let mut v = vec![];
        loop {
            let i = r.next.fetch_add(4, Relaxed);
            if i >= r.n { break; }
            v.extend((i..(i + 4).min(r.n)).map(|j| (j, f(&r.data, j))));
        }
        v
    };
    let all = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2) as isize;
    let mut helpers = vec![];
    move |data, n: usize| {
        let ask = (n / 32).saturating_sub(1) as isize;
        let get = if ask == 0 { 0 } else {
            let before = BUSY.fetch_add(ask, Relaxed);
            let get = ask.min((all - before).max(0));
            BUSY.fetch_sub(ask - get, Relaxed);
            get
        };
        if get == 0 {
            let v = (0..n).map(|i| f(&data, i)).collect();
            return (data, v);
        }
        let _busy = Busy(get);
        let k = get as usize;
        while helpers.len() < k {
            let (send, input) = mpsc::channel::<Arc<Round<D>>>();
            let (output, recv) = mpsc::channel();
            scope.spawn(move || while let Ok(r) = input.recv() {
                let v = work(&r);
                drop(r);
                if output.send(v).is_err() { break; }
            });
            helpers.push((send, recv));
        }
        let r = Arc::new(Round { data, next: AtomicUsize::new(0), n });
        for (send, _) in &helpers[..k] { send.send(r.clone()).unwrap(); }
        let mut v = work(&r);
        for (_, recv) in &helpers[..k] { v.extend(recv.recv().unwrap()); }
        v.sort_unstable_by_key(|q| q.0);
        (Arc::try_unwrap(r).ok().unwrap().data, v.into_iter().map(|q| q.1).collect())
    }
}

/// solids that touch neither the rock nor anything that does: they hang in the air
pub fn floats(p: &Plan, a: &Aabb) -> Vec<String> { let cand: Vec<&Prim> = p.prims.iter().filter(|q| q.op == Op::Add as u32 && q.layer >= L_FILL && q.size.max_element() > 0.05 && a.has(q.lo) && a.has(q.hi)).collect(); let rest: Vec<Prim> = p.prims.iter().filter(|q| q.op != Op::Paint as u32 && !(q.op == Op::Add as u32 && q.layer >= L_FILL && q.size.max_element() > 0.05 && a.has(q.lo) && a.has(q.hi))).cloned().collect(); let f = Field::over(rest, a.lo, a.hi); let all = Field::over(cand.iter().map(|q| **q).collect(), a.lo, a.hi);
    let skin: Vec<Vec<Vec3>> = cand.iter().map(|q| { let mut v = vec![]; for x in 0..9 { for y in 0..9 { for z in 0..9 { let w = q.lo + (q.hi - q.lo) * (vec3(x as f32, y as f32, z as f32) + 0.5) / 9.0; if crate::sdf::prim(q, w) < 0.03 { v.push(w); } } } } v }).collect();
    let mut held: Vec<bool> = skin.iter().map(|v| v.is_empty() || v.iter().any(|w| f.d(*w) < 0.04)).collect(); let mut go: Vec<usize> = (0..cand.len()).filter(|i| held[*i]).collect(); let touch: Vec<Vec<u32>> = skin.iter().enumerate().map(|(i, v)| { let mut o: Vec<u32> = v.iter().flat_map(|w| all.near(*w).iter().copied().filter(|j| *j as usize != i && crate::sdf::prim(cand[*j as usize], *w) < 0.04).collect::<Vec<_>>()).collect(); o.sort(); o.dedup(); o }).collect(); let mut back: Vec<Vec<u32>> = vec![vec![]; cand.len()]; for (i, v) in touch.iter().enumerate() { for j in v { back[*j as usize].push(i as u32); } }
    while let Some(i) = go.pop() { for j in touch[i].iter().chain(&back[i]) { let j = *j as usize; if !held[j] { held[j] = true; go.push(j); } } }
    let whole = Field::over(p.prims.iter().filter(|q| q.op != Op::Paint as u32).cloned().collect(), a.lo, a.hi); let mut isles = vec![]; { /* pieces of the rock itself that joined ways have cut free on every side */ let st = 0.2; let n = ((a.hi - a.lo) / st).as_ivec3(); let at = |i: usize| { let i = i as i32; a.lo + vec3((i % n.x) as f32, (i / n.x % n.y) as f32, (i / (n.x * n.y)) as f32) * st + 0.1 }; let len = (n.x * n.y * n.z) as usize; let full: Vec<bool> = { let k = 10; let part = len.div_ceil(k); std::thread::scope(|s| { let h: Vec<_> = (0..k).map(|c| { let (whole, at) = (&whole, &at); s.spawn(move || (c * part..((c + 1) * part).min(len)).map(|i| whole.d(at(i)) < 0.0).collect::<Vec<_>>()) }).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() }) }; let mut seen = vec![false; len]; for s in 0..len { if !full[s] || seen[s] { continue; } let mut v = vec![s]; seen[s] = true; let mut k = 0; let mut edge = false; while k < v.len() { let i = v[k] as i32; k += 1; let c = ivec3(i % n.x, i / n.x % n.y, i / (n.x * n.y)); for d in [IVec3::X, -IVec3::X, IVec3::Y, -IVec3::Y, IVec3::Z, -IVec3::Z] { let e = c + d; if e.cmplt(IVec3::ZERO).any() || e.cmpge(n).any() { edge = true; continue; } let j = (e.x + n.x * (e.y + n.y * e.z)) as usize; if full[j] && !seen[j] { seen[j] = true; v.push(j); } } } if !edge && v.len() > 6 { let m = v.iter().map(|i| at(*i)).sum::<Vec3>() / v.len() as f32; let who = whole.who(m, &|_| false).1; isles.push(format!("a piece of {} of {:.2} m3 cut free at {:.1},{:.1},{:.1}", who.map(|p| stuff(p.mat)).unwrap_or("rock".into()), v.len() as f32 * st * st * st, m.x, m.y, m.z)); } } }
    (0..cand.len()).filter(|i| !held[*i] && (cand[*i].kind != 7 || { let (g, t) = stands(&whole, cand[*i], &|k| whole.ps[k].pos == cand[*i].pos && whole.ps[k].size == cand[*i].size); g > 0.012 || t < 4 })).map(|i| { let q = cand[i]; let m = (q.lo + q.hi) * 0.5; format!("{} kind {} layer {} at {:.1},{:.1},{:.1} size {:.2} {:.2} {:.2}, rock {:.2} away", stuff(q.mat), q.kind, q.layer, m.x, m.y, m.z, q.hi.x - q.lo.x, q.hi.y - q.lo.y, q.hi.z - q.lo.z, f.d(m)) }).chain(isles).collect() }

/// the broad relief of the rock at a solid, for those who walk the plan
pub fn relief(p: &Prim, w: Vec3, amp: f32) -> f32 { macro_of(p, w, amp) }

/// the map one walks in: a step on a walkway sounds of what its section is built of
static LAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
impl Scene for Caverns {
    fn ground(&self, m: u32, p: Vec3) -> Ground { match m { MUD => Ground::Silt, COBBLE => Ground::Gravel, SAND => Ground::WetSand, BLOCK | RUBBLE => Ground::Rubble, DRIP | CURTAIN | FLOW | FALL | BOOTS => Ground::WetRock, IRON | LENS | PIPE | ENAM => Ground::Plate, CONC => { let s = LAST.load(std::sync::atomic::Ordering::Relaxed); match section(s, p).map_or(0, deck_of) { 1 => Ground::Wood, 2 => Ground::Grating, 3 => Ground::Gravel, _ => Ground::Concrete } } WOOD => Ground::Wood, ROPE => Ground::Cloth, _ => Ground::WetRock } }
    fn id(&self) -> &'static str { "caverns" } fn title(&self) -> &'static str { "The Caverns" } fn shader(&self) -> &'static str { "caverns.wgsl" }
    fn env(&self) -> Env { Env { ambient: 0.0006, fog: vec3(0.95, 0.97, 1.0), fog_density: 0.0025, torch: vec3(1.0, 0.94, 0.85), torch_power: 16.0, mist: true, ..Env::default() } }
    fn spawn(&self, seed: u32) -> (Vec3, f32) { let v = start(seed); (v.1, v.2) }
    fn spots(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { find_spots(seed) }
    fn called(&self, m: u32) -> String { stuff(m).into() }
    fn chart(&self, seed: u32, half: f32, new: bool) -> String { if new { chart_net(seed, half) } else { chart(seed, half) } }
    fn finds_at(&self, seed: u32, i: usize) -> Option<Vec<(String, String, Vec3, f32, f32)>> { survey_at(seed, i) }
    fn finds(&self, seed: u32, half: f32, only: Option<&str>, say: &mut dyn FnMut(String)) -> Vec<(String, Vec3, f32, f32)> { survey(seed, half, only, say).into_iter().map(|(n, q)| (format!("{n}: {}", q.note), q.eye, q.yaw, q.pitch)).collect() }
    /// the map of the regions one may come to next: each takes a second or more, and used to be begun only when a plan stood waiting for it
    fn soon(&self, seed: u32, a: &Aabb) { if seed & GAME == 0 { return; } let b = a.grow(4.0 + 90.0); let mid = (a.lo + a.hi) * 0.5; let mut v = homes(seed, b.lo, b.hi); v.sort_by_key(|q| flat(vec3((q.0 as f32 + 0.5) * REG, 0.0, (q.1 as f32 + 0.5) * REG) - mid).length() as i32); for q in v { net_feats(seed, q.0, q.1); } }
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan) { let _plan = Planning::begin(); LAST.store(seed, std::sync::atomic::Ordering::Relaxed);
        let t0 = std::time::Instant::now(); if seed & GAME != 0 { first_regions(seed, a); } let fs = feats(seed, &if seed & GAME != 0 { a.grow(4.0) } else { *a }); let t1 = t0.elapsed(); if seed & GAME != 0 { ahead(seed, &fs, a); } if std::env::var("PROF").is_ok() { eprintln!("PROF {} feats: map {:.1?}, dress {:.1?}", fs.len(), t1, t0.elapsed() - t1); }
        let mut raw: Vec<Drip> = vec![]; /* the small pools of the dressing */ let mut small: Vec<usize> = vec![]; let mut sets: Vec<crate::plan::Set> = vec![]; for f in feats(seed, &if seed & GAME != 0 { a.grow(4.0) } else { *a }) { out.prims.extend(laid(seed, &f).iter().filter(|p| a.hits(p.lo, p.hi)).cloned()); let d = dressed(seed, &f); out.pour(&f.body); out.prims.extend(d.prims.iter().filter(|p| a.hits(p.lo, p.hi)).cloned()); let k = out.waters.len(); out.pour(&d); small.extend(k..out.waters.len()); sets.extend(d.sets.iter().cloned()); raw.extend(d.drips.iter().copied()); out.alive.extend(d.alive.iter().cloned()); out.tufts.extend(d.tufts.iter().cloned()); let has = |p: Vec3| a.grow(1.0).has(p); out.sounds.extend(d.sounds.iter().filter(|s| has(s.pos)).cloned()); out.notes.extend(d.notes.iter().filter(|s| has(s.pos)).cloned()); }
        /* the nearest are made first */ let mid = (a.lo + a.hi) * 0.5; if seed & GAME != 0 { let t = std::time::Instant::now(); pools_in(seed, a, out); /* nothing grows where water falls */ sets.retain(|s| !out.falls.iter().any(|f| f.passes(s.pos))); /* where the water of the map stands or runs already it fills a small hollow too */ { /* asked of the water at its middle, wherever the plan ends: else it would be there in one plan and not in the next */ let drop: std::collections::HashSet<usize> = small.iter().copied().filter(|i| { let w = &out.waters[*i]; /* what does not reach in is left out by finish anyway: to ask after it would work out the water of far places */ a.hits(w.lo, w.hi) && heights(seed, (w.lo + w.hi) * 0.5).iter().any(|l| *l > w.level - 0.06 && *l < w.level + 1.5) }).collect(); let mut i = 0; out.waters.retain(|_| { i += 1; !drop.contains(&(i - 1)) }); } /* the sea goes before all of them, so only now: `small` tells them by their places */ open_seas(seed, a, out); if std::env::var("PROF").is_ok() { eprintln!("PROF water: {} bodies, {:.2} MB of outlines, {:.1?}", out.waters.len(), out.marks.len() as f32 / 262144.0, t.elapsed()); } } sets.sort_by(|x, y| x.pos.distance_squared(mid).total_cmp(&y.pos.distance_squared(mid)).then(x.r.key.cmp(&y.r.key))); /* every body near enough to be seen is made here and now, coarse and in its own shape: nothing stands in for it that would have to change under one's eyes. Further off the torch does not reach; there the plain shapes stand, unless the body is known already */ let t2 = std::time::Instant::now(); /* beyond 30 m the coarsest is what is drawn */
        let arriving = out.arrive && seed & GAME != 0;
        let mut near: Vec<(crate::casts::Recipe, u32)> = if arriving { Vec::new() } else {
            sets.iter().map(|s| (s, s.pos.distance(mid))).filter(|s| s.1 < 52.0).map(|(s, r)| (s.r.clone(), if r < 30.0 { crate::casts::FIRST } else { crate::casts::FIRST + 1 })).collect()
        };
        /* who arrives waits in the dark until these are made: so first only those he can see from where he stands, and a step to each side of it. Two thirds stand behind rock */ let sight = out.arrive.then(|| Sight::new(out, a)); if let Some(v) = &sight { out.ends = v.ends(); out.open = out.ends.len() as f32 / crate::plan::SIGHTS as f32; if seed & GAME != 0 { let t = std::time::Instant::now(); let b = a.grow(2.5);
            // Set::lay rejects origins outside this margin. A hanging body
            // may slide up to clear a path, but never sideways. Leave the
            // rest for the following plan, even if a ray leaves this one.
            let look: Vec<_> = sets.iter().filter(|s| b.has(s.pos) ||
                (s.pos.y < b.lo.y && s.pos.distance(mid) < 52.0 &&
                 b.has(s.pos.with_y(b.lo.y)))).collect();
            let ok: Vec<std::sync::atomic::AtomicBool> = look.iter().map(|_| Default::default()).collect(); many(look.len(), &|i| ok[i].store(crate::casts::there(look[i].r.key) || v.sees(look[i]), std::sync::atomic::Ordering::Relaxed)); let n = look.len(); near = look.iter().zip(&ok).filter(|q| q.1.load(std::sync::atomic::Ordering::Relaxed)).map(|(s, _)| (s.r.clone(), if s.pos.distance(mid) < 30.0 { crate::casts::FIRST } else { crate::casts::FIRST + 1 })).collect(); out.rest = near.len() < n; if std::env::var("PROF").is_ok() { eprintln!("PROF sight: {} of {n} bodies, {:.0} % open, {:.2?}", near.len(), out.open * 100.0, t.elapsed()); } } } /* and those further off as well, the nearest first, so many in each plan: a plain shape that stood there while the splats were made was still seen from five metres, and then a formation twice as high grew before one's eyes */ if seed & GAME != 0 && !out.arrive { let b = a.grow(2.5); let mut had = std::collections::HashSet::new(); let far: Vec<_> = sets.iter().filter(|s| s.pos.distance(mid) >= 52.0 && b.has(s.pos) && !crate::casts::there(s.r.key) && had.insert(s.r.key)).collect(); out.rest |= far.len() > FAR; near.extend(far.into_iter().take(FAR).map(|s| (s.r.clone(), crate::casts::FIRST + 1))); } let new = crate::casts::ensure(&near); if std::env::var("PROF").is_ok() { eprintln!("PROF bodies: {} in the plan, {} near, {new} made in {:.2?}", sets.len(), near.len(), t2.elapsed()); } /* the bodies themselves are longer or stouter than the plain shapes that stood for them: measured once more against the paths */ let (slabs, lamps) = built(&out.prims); if !slabs.is_empty() { /* and no block out of a neighbouring region */ out.prims.retain(|p| p.mat != BLOCK || p.op != Op::Add as u32 || !in_way(&slabs, &lamps, p)); } for s in &sets { let mut s = s.clone(); if !slabs.is_empty() { if let Some(b) = crate::casts::get(s.r.key) { match room_for(&slabs, &lamps, &Prim::cast(s.r.key, s.pos, s.rot, s.scale, b.lo, b.hi)) { Some(d) => s.pos.y += d, None => continue } } } s.lay(a, out); }
        for f in feats(seed, &a.grow(45.0)) { out.lights.extend(f.body.lights.iter().filter(|l| l._p == 0 || is_lit(seed, l._p)).cloned()); }
        impact(&mut out.prims);
        // Secondary edge loss happens after the growth contacts are
        // fixed. The integer part remains the number of cutting planes.
        for p in &mut out.prims {
            if p.kind==7 && p.mat==BLOCK && p.par.y<0.0 && p.op==0 && -p.par.y as u32 & 7 != 4 {
                if p.par.x.fract()==0.0 { p.par.x += 0.25; }
            }
        }
        /* a development tool: DROP_PRIMS="mat,op,layer ..." leaves solids out, to see which of them makes a fault (-1: any) */ if let Ok(v) = std::env::var("DROP_PRIMS") { for t in v.split_whitespace() { let q: Vec<i32> = t.split(',').map(|x| x.parse().unwrap()).collect(); out.prims.retain(|p| !((q[0] < 0 || p.mat as i32 == q[0]) && (q[1] < 0 || p.op as i32 == q[1]) && (q[2] < 0 || p.layer as i32 == q[2]))); } }
        /* a lamp of the show cave that burns: its glass glows */ for p in out.prims.iter_mut().filter(|p| p.mat == LENS && p.par.w as i32 & 1 == 1) { if is_lit(seed, p.seed) { p.par.y = 1.0; } } if seed & GAME != 0 { turn_gels(seed, out); let t = std::time::Instant::now(); let n = raw.len(); drops_in(raw, a, out); if std::env::var("PROF").is_ok() { eprintln!("PROF drops: {} of {n} leaks, {:.1?}", out.drips.len(), t.elapsed()); } }
    }
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { find_views(seed) }
}

#[cfg(test)] mod same_tests {
    use super::*;
    use std::time::Instant;

    pub(super) fn hash64(bytes: &[u8]) -> u64 { bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3)) }
    const PLACES: [Vec3; 7] = [vec3(9.2, 9.3, -2.2), vec3(104.89, 6.12, 391.85), vec3(-91.6, 14.2, 35.7), vec3(82.3, 21.3, -570.8), vec3(283.09, 41.45, 176.19), vec3(-842.15, -6.36, 645.54), vec3(378.49, 8.87, -1516.64)];
    fn at(p: Vec3) -> Plan { crate::trace::plan(&*crate::scenes::get("caves").unwrap(), 7, &Aabb::around(p, vec3(26.0, 40.0, 26.0))) }

    #[test] fn same() { if std::env::var("SAME").is_err() { return; }
        let mut maps = vec![];
        for seed in [7, 18, 3] { for j in -1..=1 { for i in -1..=1 {
            let n = net(seed | GAME, i, j);
            let h = hash64(format!("{n:?}").as_bytes());
            println!("net {seed} {i} {j} {h:#018x}"); maps.push(h);
        } } }
        let solids = PLACES.map(|p| {
            let plan = at(p);
            let h = hash64(bytemuck::cast_slice(&plan.prims));
            println!("solids {p} {h:#018x}"); h
        });
        // For work that must change nothing: SAME=file writes the numbers down when there is no such file yet, and holds them against it when there is.
        let all = maps.iter().chain(&solids).map(|h| format!("{h:#018x}\n")).collect::<String>();
        if let Ok(f) = std::env::var("SAME") { match std::fs::read_to_string(&f) { Ok(was) => assert_eq!(was, all), Err(_) => std::fs::write(&f, all).unwrap() } }
    }

    // Run each by itself in a fresh process. The map is kept once it has been asked for.
    #[test] #[ignore] fn regions() {
        let mut time = std::time::Duration::ZERO;
        for j in -1..=1 { for i in -1..=1 {
            let t = Instant::now(); let n = net(7 | GAME, i, j); let map = t.elapsed(); time += map;
            let t = Instant::now(); let f = net_feats(7 | GAME, i, j);
            println!("region {i} {j} net {map:.3?} ({} runs), features {:.3?} ({})", n.runs.len(), t.elapsed(), f.len());
        } }
        println!("net per region {:.3?}", time / 9);
    }
    // By itself, since another plan at the same time may still have a claim on what we mean to forget.
    #[test] #[ignore] fn remembering() {
        static C: Kept<u32, u32> = OnceLock::new();
        let ask = |k| once(&C, k, 2, || k);
        let has = |k| C.get().unwrap().lock().unwrap().by.contains_key(&k);
        ask(1); ask(2); ask(1); ask(3); assert!(has(1) && !has(2) && has(3));
        { let _plan = Planning::begin(); ask(1); ask(4); ask(5); assert!(has(1) && !has(3) && has(4) && has(5)); }
        assert!(!has(1) && has(4) && has(5));
        once(&C, 6, 2, || { ask(7); ask(8); assert!(has(6) && has(8) && !has(7)); 6 });
        assert_eq!(C.get().unwrap().lock().unwrap().by.len(), 2);
    }
    // Across the twenty-four regions the map remembers, then back over the last three.
    #[test] #[ignore] fn revisit() {
        let get = |i| net_feats(7 | GAME, i, 0);
        for i in 0..26 { get(i); }
        let t = Instant::now(); let n: usize = (22..25).rev().map(|i| get(i).len()).sum();
        println!("revisit {n} features in {:.3?}", t.elapsed());
    }
    #[test] #[ignore] fn cold() { let t = Instant::now(); let plan = at(PLACES[0]); println!("cold plan {:.4?} ({} solids)", t.elapsed(), plan.prims.len()); }
}

#[cfg(test)] mod tests { use super::*;
    /// how crowded the regions are: rooms, and how many of them hold one and the same point. CROWD=radius in regions
    #[test] fn crowded() { let r: i32 = std::env::var("CROWD").ok().and_then(|v| v.parse().ok()).unwrap_or(0); if r == 0 { return; } let sd: u32 = std::env::var("SD").ok().and_then(|v| v.parse().ok()).unwrap_or(7); let s = sd | GAME; let v: Vec<(i32, i32)> = (-r..=r).flat_map(|z| (-r..=r).map(move |x| (x, z))).collect(); let out = Mutex::new(vec![]); many(v.len(), &|i| { let t = std::time::Instant::now(); let fs = net_feats(s, v[i].0, v[i].1); let t = t.elapsed().as_secs_f32(); let rooms: Vec<&Arc<Feat>> = fs.iter().filter(|f| matches!(f.what, What::C(_))).collect(); let mut g = Rng::new(&[3, i as u32]); let mut top = 0; let mut sum = 0; let mut n = 0; let mut at = Vec3::ZERO; for q in &rooms { for _ in 0..6 { let w = q.lo + (q.hi - q.lo) * vec3(g.range(0.25, 0.75), g.range(0.25, 0.75), g.range(0.25, 0.75)); let k = rooms.iter().filter(|o| w.cmpge(o.lo).all() && w.cmple(o.hi).all()).count(); sum += k; n += 1; if k > top { top = k; at = w; } } } let kind = rooms.first().map(|f| match &f.what { What::C(c) => format!("{:?}", c.h.prov), _ => String::new() }).unwrap_or_default(); let show = fs.iter().any(|f| f.body.prims.iter().any(|p| p.mat == CONC || p.mat == WOOD)); out.lock().unwrap().push((sum as f32 / n.max(1) as f32, format!("{:?} {kind} {} features, {} rooms, on the average {:.1} at a point, most {top} at {:.0}; {t:.1} s{}", v[i], fs.len(), rooms.len(), sum as f32 / n.max(1) as f32, at, if show { ", show" } else { "" }))); }); let mut o = out.into_inner().unwrap(); o.sort_by(|a, b| b.0.total_cmp(&a.0)); for q in o { println!("CROWD {}", q.1); } }
    /// how long the plan of a place takes: WHEN=x,y,z (seed 7), REACH_=metres round it (74 as in the game)
    #[test] fn planned() { let Ok(v) = std::env::var("WHEN") else { return }; let at: Vec<f32> = v.split(',').map(|x| x.trim().parse().unwrap()).collect(); let r: f32 = std::env::var("REACH_").ok().and_then(|v| v.parse().ok()).unwrap_or(74.0); let s = 7 | GAME; let a = Aabb::around(vec3(at[0], at[1], at[2]), vec3(r, 40.0, r)); let t = std::time::Instant::now(); let v = first_regions(s, &a); let map = t.elapsed(); let fs = feats(s, &a.grow(4.0)); ahead(s, &fs, &a); let all = t.elapsed(); let sets: usize = fs.iter().map(|f| dressed(s, f).sets.len()).sum(); println!("PLANNED {v:?} map {map:.2?}, all {all:.2?}, {} features, {sets} bodies, {} blades", fs.len(), BLADED.load(std::sync::atomic::Ordering::Relaxed)); let t = std::time::Instant::now(); let mut o = Plan::default(); pools_in(s, &a, &mut o); println!("water {:.0?}, {} bodies", t.elapsed(), o.waters.len());
        if std::env::var_os("PROF").is_some() {
            let hash = same_tests::hash64;
            println!("WATER {} {} {}", hash(bytemuck::cast_slice(&o.waters)), hash(bytemuck::cast_slice(&o.marks)), hash(bytemuck::cast_slice(&o.prims)));
        } }
    /// what one question to the rock costs in a crowded place: AT=x,y,z (seed 7), R=metres round it
    /// CUT=x,y,z,yaw: what stands across the line of sight, slice by slice (NEAR, FAR, STEP in metres): # rock, . air
    /* AT=x,y,z R=m: the floors there and which of them floods left stones on */
    #[test] fn stony() { let Ok(t) = std::env::var("AT") else { return }; let at: Vec<f32> = t.split(',').map(|x| x.trim().parse().unwrap()).collect(); let c = vec3(at[0], at[1], at[2]); let r: f32 = std::env::var("R").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0); let pl = crate::trace::plan(&*crate::scenes::get("caves").unwrap(), 7, &Aabb::around(c, Vec3::splat(r))); for p in pl.prims.iter().filter(|p| p.op == Op::Add as u32 && matches!(p.mat, MUD | COBBLE | SAND)) { println!("mat {} kind {} at {:.2} size {:.2} round {:.2} par {:.2} rot {:.2} blend {:.2} d {:.2}", p.mat, p.kind, p.pos, p.size, p.round, p.par, p.rot, p.blend, crate::sdf::prim(p, c)); } }
    /// the standing lamps of a place as the game would know them: how many, how far they reach
    #[test] fn lamps() { let Ok(t) = std::env::var("AT") else { return }; let at: Vec<f32> = t.split(',').map(|x| x.trim().parse().unwrap()).collect(); let c = vec3(at[0], at[1], at[2]); let sc = crate::scenes::get("caves").unwrap(); let sp = sc.span(); let pl = crate::trace::plan(&*sc, 7, &Aabb::around(c, sp)); println!("LAMPS {} in the plan, {} panes, mist {}", pl.lights.len(), pl.panes.len(), pl.mist.is_some()); let mut v: Vec<_> = pl.lights.iter().map(|l| (l.pos.distance(c), l.reach, l.kind, l.cone, l.color.max_element())).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); println!("reach this place: {}", v.iter().filter(|l| l.0 < l.1).count()); for l in v.iter().take(12) { println!("  {:.1} m off, reach {:.1}, kind {}, cone {:.2}, light {:.1}", l.0, l.1, l.2, l.3, l.4); } }
    #[test] fn cut() { let Ok(t) = std::env::var("CUT") else { return }; let at: Vec<f32> = t.split(',').map(|x| x.trim().parse().unwrap()).collect(); let num = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d); let eye = vec3(at[0], at[1], at[2]); let s = 7 | GAME; let f = vec3(-at[3].sin(), 0.0, -at[3].cos()); let side = f.cross(Vec3::Y); /* ZOOM=0.5: twice as close */ let z = num("ZOOM", 1.0); let r = num("FAR", 8.0) + 5.0; let fl = { /* the cave as it is in the end */ let pl = crate::trace::plan(&*crate::scenes::get("caves").unwrap(), 7, &Aabb::around(eye, Vec3::splat(r))); Field::over(pl.prims, eye - Vec3::splat(r), eye + Vec3::splat(r)) }; let mut d = num("NEAR", 2.0); while d <= num("FAR", 8.0) { println!("CUT {d:.2} m ahead, left to right 4 m, 3 m up to 2.5 m down"); for j in 0..28 { let mut l = String::new(); for i in 0..56 { let p = eye + f * d + side * ((i as f32 - 27.5) * 0.15 * z) + Vec3::Y * (num("UP", 3.0) - j as f32 * 0.2 * z); let (e, w) = fl.who(p, &|_| false); l.push(if e > 0.0 { '.' } else { w.map_or('#', |q| match (q.layer, q.mat) { (0..=3, _) => '#', (4 | 5, _) => 's', (_, BLOCK) => 'b', _ => 'g' }) }); } println!("CUT {l}"); } d += num("STEP", 1.0); } }
    #[test] fn asked() { let at: Vec<f32> = std::env::var("AT").unwrap_or("-73.0,15.0,-705.0".into()).split(',').map(|x| x.trim().parse().unwrap()).collect(); let c = vec3(at[0], at[1], at[2]); let r: f32 = std::env::var("R").ok().and_then(|v| v.parse().ok()).unwrap_or(10.0); let s = 7 | GAME; let a = Aabb::around(c, Vec3::splat(r)); let t = std::time::Instant::now(); let mut all = Plan::default(); let fs = feats(s, &a); for q in &fs { if std::env::var("LAID").is_ok() { all.prims.extend(laid(s, q).iter().cloned()); } else { all.prims.extend(q.body.prims.iter().cloned()); } } let map = t.elapsed(); all.finish(&a); let n = all.prims.len(); { if let Some(q) = fs.iter().filter(|q| matches!(q.what, What::P(_))).max_by_key(|q| q.body.prims.len()) { if let What::P(e) = &q.what { let ks = knots(&e.pts); println!("  {} points, bends {:?}", e.pts.len(), ks); for p in &e.pts { println!("  p {:.1} w {:.2} h {:.2} pile {:.2} water {:.2}", p.p, p.w, p.h, p.pile, p.water); } } for p in q.body.prims.iter().filter(|p| p.kind == 1 && p.layer == L_FILL && p.op == 0).take(12) { println!("  ball at {:.1} size {:.1} par {:.1} mat {}", p.pos, p.size, p.par, p.mat); } } let mut g = Rng::new(&[1]); let mut h: HashMap<String, usize> = HashMap::new(); let mut hf: HashMap<String, usize> = HashMap::new(); for _ in 0..2000 { let w = c + vec3(g.range(-r, r), g.range(-r, r), g.range(-r, r)); for q in &fs { let k = q.body.prims.iter().filter(|p| w.cmpge(p.lo).all() && w.cmple(p.hi).all()).map(|p| { let s = p.hi - p.lo; *h.entry(format!("{} {} kind {} layer {}", match &q.what { What::P(_) => "way", What::C(_) => "room", _ => "other" }, ["add", "carve", "paint", "keep"][p.op as usize], p.kind, p.layer)).or_default() += 1; s }).count(); if k > 0 { *hf.entry(format!("{} {:.0} to {:.0} of {} solids", match &q.what { What::P(_) => "way", What::C(c) => if c.h.why == Why::Giant { "giant" } else { "room" }, _ => "other" }, q.lo, q.hi, q.body.prims.len())).or_default() += k; } } } for h in [h, hf] { let mut v: Vec<_> = h.into_iter().collect(); v.sort_by(|a, b| b.1.cmp(&a.1)); for q in v.iter().take(9) { println!("  {:.1} x {}", q.1 as f32 / 2000.0, q.0); } } } let t = std::time::Instant::now(); let f = Field::over(all.prims, a.lo, a.hi); let made = t.elapsed(); let mut g = Rng::new(&[1]); let w: Vec<Vec3> = (0..100_000).map(|_| c + vec3(g.range(-r, r), g.range(-r, r), g.range(-r, r))).collect(); let near = w.iter().map(|w| f.near(*w).len()).sum::<usize>() as f32 / w.len() as f32; let hit = w.iter().map(|w| f.near(*w).iter().filter(|i| { let p = &f.ps[**i as usize]; w.cmpge(p.lo).all() && w.cmple(p.hi).all() }).count()).sum::<usize>() as f32 / w.len() as f32; let sum: f64 = w.iter().map(|w| f.d(*w) as f64).sum(); let one = (0..12).map(|_| { let t = std::time::Instant::now(); std::hint::black_box(w[..20_000].iter().map(|w| f.d(*w) as f64).sum::<f64>()); t.elapsed() * 5 }).min().unwrap(); { let mut h: HashMap<String, (f64, usize)> = HashMap::new(); for w in w.iter().take(6000) { for i in f.near(*w) { let p = &f.ps[*i as usize]; if w.cmpge(p.lo).all() && w.cmple(p.hi).all() { let t = std::time::Instant::now(); let mut s = 0.0; for _ in 0..8 { s += crate::sdf::prim(std::hint::black_box(p), std::hint::black_box(*w)); } std::hint::black_box(s); let q = h.entry(format!("{} kind {} mat {} {}", ["add", "carve", "paint", "keep"][p.op as usize], p.kind, p.mat, if p.kind == 1 && p.par.z < -9.0 { "stack" } else { "" })).or_default(); q.0 += t.elapsed().as_secs_f64() / 8.0; q.1 += 1; } } } let t = std::time::Instant::now(); for w in &w[..6000] { std::hint::black_box(rock(*w)); } println!("  relief {:.2} us", t.elapsed().as_secs_f64() / 6e-3); let mut v: Vec<_> = h.into_iter().collect(); v.sort_by(|a, b| b.1.0.total_cmp(&a.1.0)); for q in v.iter().take(8) { println!("  cost {:.2} us of a question ({:.1} x {:.3}) {}", q.1.0 / 6e-3, q.1.1 as f64 / 6e3, q.1.0 * 1e6 / q.1.1 as f64, q.0); } } let t = std::time::Instant::now(); let mut e = 0.0f64; for w in &w { for i in f.near(*w).iter().take(8) { e += crate::sdf::prim(&f.ps[*i as usize], *w) as f64; } } let p = t.elapsed(); println!("{} features, map {map:.2?}, {n} solids, field {made:.2?}, {near:.0} near, {hit:.1} boxes hold the point; {:.2} us a question; a solid {:.3} us; sum {sum:.4} {e:.0}", fs.len(), one.as_secs_f64() * 10.0, p.as_secs_f64() * 10.0 / 8.0); }
    /// shader and program must agree on the broad shape of the rock, or things set on it float
    /// the finder: the same twice over, and one always arrives in the open, near something
    #[test] fn finds_the_same_twice() { let (a, b) = (survey_at(7, 0).unwrap(), survey_at(7, 0).unwrap()); assert!(a.len() > 20 && a.len() == b.len()); assert!(a.iter().zip(&b).all(|(p, q)| p.1 == q.1 && p.2 == q.2)); assert!(a.iter().any(|q| q.0 == "Column shape")); let c = a[0].2; let r = Aabb { lo: a.iter().fold(c, |m, q| m.min(q.2)) - 2.0, hi: a.iter().fold(c, |m, q| m.max(q.2)) + 2.0 }; let f = Field::over(crate::trace::plan(&Caverns, 7, &r.grow(2.0)).prims, r.lo - 2.0, r.hi + 2.0); for q in &a { assert!(f.d(q.2) > 0.1, "{} stands in rock at {}", q.1, q.2); } }
    #[test] fn mirror() { let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let n = 640usize; let mut r = Rng::new(&[5]); let ps: Vec<Vec4> = (0..n).map(|_| vec4(r.range(-700.0, 700.0), r.range(-15.0, 45.0), r.range(-700.0, 700.0), 0.0)).collect();
        let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var h: Hit; h.mat = 1u; let m = scene_macro(p, h); let q = lay(p) + fault(p).x + 4.0 * gn(vec3f(p.x * 0.007, 0.0, p.z * 0.007) + 3.5) + 0.1 * gn(p * 0.17); to[g.x] = vec4f(m, q, f32(bedAt(q).rock), fault(p).y); }";
        let pl = g.compute(&src, "tm").unwrap(); let u = wgpu::BufferUsages::STORAGE; let (a, b) = (g.buf(&ps, u), g.zeros(n as u64 * 16, u)); let bg = g.bind(&pl.get_bind_group_layout(1), &[&a, &b]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); c.set_pipeline(&pl); c.set_bind_group(1, &bg, &[]); c.dispatch_workgroups(n as u32 / 64, 1, 1); } g.queue.submit([e.finish()]);
        let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&b)).to_vec(); let (mut bad, mut worst) = (0, 0f32); let mut kinds = [0; 14]; for (p, o) in ps.iter().zip(&o) { let p = p.truncate(); let m = rock(p); let b = strata::strata(p); kinds[b.rock as usize] += 1; worst = worst.max((m - o.x).abs()); if (m - o.x).abs() > 0.004 { bad += 1; if bad < 6 { println!("{p} rust {m} {} {} shader {o}", strata::height(p), b.rock); } } } println!("{bad} of {n} differ, worst {worst}; rocks {kinds:?}"); assert!(bad < 4); }
    // Keep exercising the old heap bound and both distance implementations.
    fn old_heap(v: &mut Vec<Prim>, at: Vec3, yaw: f32, half: (f32, f32), high: f32, deep: f32, tag: (f32, f32), g: f32, mud: f32, law: Fracture) {
    let (code, source) = law.tag();
    let g = if g < 0.22 { g } else { law.spacing.y.clamp(0.67 * g, 1.15 * g) };
    let p = Prim::ellipsoid(at - Vec3::Y * deep, yawq(yaw), vec3(half.0, deep + high, half.1)).mat(RUBBLE).layer(L_FILL).blend(0.35).tag(tag.0, tag.1).loose((high * 0.16).clamp(0.05, 0.24), deep); let mud = if mud < 0.06 { 0.0 } else { mud.min(0.99) }; let p = { let mut q = p; q.round = mud; q.seed(g.to_bits()).fit() }; v.push(p);
    let id = at.x.to_bits() ^ at.z.to_bits().rotate_left(13); for (k, g) in [g, g * 0.42].into_iter().enumerate() { if g < 0.22 { break; } /* in the layer of the rubble: what is dug through the one is dug through the other, and nothing is left hanging */ v.push(p.mat(BLOCK).tag(code, source).blocks(g, id.wrapping_mul(2654435761).wrapping_add(k as u32 * 977))); if k > 0 { v.last_mut().unwrap().round += 1.0; } } }
    #[test] fn piles_alike() { let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let mut v: Vec<Prim> = vec![]; for (i, mud) in [0.0, 0.3, 0.6, 0.95].into_iter().enumerate() { old_heap(&mut v, vec3(17.0 + 31.0 * i as f32, 3.0, -40.0), 0.7 + i as f32, (7.0, 5.2), 2.1, 2.4, (0.0, 3.0), 1.6, mud, breaking(vec3(17.0 + 31.0 * i as f32, 8.0, -40.0), [LIME, GYPR, MARB, LAVA][i], mud)); }
        for i in 0..20 {
            let at = vec3(i as f32, 1.0, 0.0);
            v.push(breaking(at, [LIME,GYPR,MARB,LAVA][i % 4], 0.3)
                .fragment(i as u32 * 1307, at, Q, 0.72));
        }
        v.push(talus_patch(Vec3::ZERO,[-0.24;16],std::array::from_fn(|i| (i%5) as f32*0.06),
            breaking(Vec3::Y*5.0,LIME,0.43)));
        impact(&mut v);
        let mut r = Rng::new(&[31]); let n = 64 * 60; let mut w: Vec<Vec4> = vec![]; for i in 0..n { let k = i % v.len(); let p = &v[k]; loop { let q = p.pos + if p.kind == 7 || p.kind == 12 { r.dir() * p.size * r.range(0.3,1.6) }
            else { vec3(r.range(-9.0, 9.0), r.range(0.5, 5.5), r.range(-9.0, 9.0)) }; if crate::sdf::prim(p, q).abs() < 0.06 { w.push(q.extend(k as f32)); break; } } }
        let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { to[g.x] = vec4f(sdPrim(prims[u32(tp[g.x].w)], tp[g.x].xyz), 0.0, 0.0, 0.0); }"; let pl = g.compute(&src, "tm").unwrap(); let u = wgpu::BufferUsages::STORAGE; let (a, b, c) = (g.buf(&w, u), g.zeros(n as u64 * 16, u), g.buf(&v, u));
        let b0 = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pl.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 1, resource: c.as_entire_binding() }] }); let b1 = g.bind(&pl.get_bind_group_layout(1), &[&a, &b]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut k = e.begin_compute_pass(&Default::default()); k.set_pipeline(&pl); k.set_bind_group(0, &b0, &[]); k.set_bind_group(1, &b1, &[]); k.dispatch_workgroups(n as u32 / 64, 1, 1); } g.queue.submit([e.finish()]); let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&b)).to_vec();
        let mut bad = [0; 8]; let mut worst = 0f32; for (q, o) in w.iter().zip(&o) { let k = q.w as usize; let m = crate::sdf::prim(&v[k], q.truncate()); worst = worst.max((m - o.x).abs()); if (m - o.x).abs() > 0.004 { bad[k % 8] += 1; } } println!("{} solids, {bad:?} of {n} differ, worst {worst}", v.len()); assert!(bad.iter().sum::<i32>() < 12); }
    /// what is really there where a picture shows a hole: distances along a fan of rays. POS=x,y,z YAW= PITCH=
    #[test] fn peek() { let g = |k: &str| std::env::var(k).ok(); let Some(p) = g("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let a = Aabb::around(eye, vec3(16.0, 16.0, 16.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let fl = Field::new(pl.prims);
        for j in 0..22 { let mut s = String::new(); for i in 0..32 { let d = (f + r * ((i as f32 + 0.5) / 32.0 * 2.0 - 1.0) * 1.068 + u * (1.0 - (j as f32 + 0.5) / 22.0 * 2.0) * 0.601).normalize(); s += &match fl.cast(eye, d, 15.0) { Some(h) => { let (_, m) = crate::sdf::map(&fl.ps, true, h - d * -0.02); format!("{:4.1}{:<2}", h.distance(eye), m) } None => "   -  ".into() }; } println!("{s}"); } }
    /// the same fan, asked of the shader: is there a number that is none, or a cliff, in the fine relief? (as living rock)
    #[test] fn pry() { let g0 = |k: &str| std::env::var(k).ok(); let Some(p) = g0("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g0(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let a = Aabb::around(eye, vec3(12.0, 12.0, 12.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let fl = Field::new(pl.prims);
        let (w, h) = (64, 44); let mut ps: Vec<Vec4> = vec![]; let mut ns: Vec<Vec4> = vec![]; for j in 0..h { for i in 0..w { let d = (f + r * ((i as f32 + 0.5) / w as f32 * 2.0 - 1.0) * 1.068 + u * (1.0 - (j as f32 + 0.5) / h as f32 * 2.0) * 0.601).normalize(); let q = fl.cast(eye, d, 11.0).unwrap_or(eye); ps.push(q.extend(0.0)); ns.push(fl.n(q).extend(0.0)); } }
        let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> tn: array<vec4f>; @group(1) @binding(2) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var h: Hit; h.mat = 1u; h.dim = vec3f(1.0); let n = tn[g.x].xyz; let m = scene_micro(p, n, h); let c = scene_material(p, n, n, h, Ctx(0.0, 0.0, 1.0, 0.0)); to[g.x] = vec4f(m, c.albedo.x, scene_macro(p, h), f32(LYB.rock)); }";
        let pl = g.compute(&src, "tm").unwrap(); let us = wgpu::BufferUsages::STORAGE; let (a, b, c) = (g.buf(&ps, us), g.buf(&ns, us), g.zeros(ps.len() as u64 * 16, us)); let bg = g.bind(&pl.get_bind_group_layout(1), &[&a, &b, &c]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut k = e.begin_compute_pass(&Default::default()); k.set_pipeline(&pl); k.set_bind_group(1, &bg, &[]); k.dispatch_workgroups(ps.len() as u32 / 64, 1, 1); } g.queue.submit([e.finish()]); let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&c)).to_vec();
        for j in 0..h { let mut s = String::new(); for i in 0..w { let v = o[j * w + i]; let dm = rock(ps[j * w + i].truncate()) - v.z; s.push(if v.is_nan() { 'N' } else if dm.abs() > 0.01 { '!' } else { let k = ((v.x + 0.03) * 150.0).clamp(0.0, 9.0) as u8; (b'0' + k) as char }); } println!("{s}"); } }
    /// which solids make the surface under one pixel of a picture: POS, YAW, PITCH as there, PX=x,y of 1600 x 900
    #[test] fn under() { let g = |k: &str| std::env::var(k).ok(); let (Some(p), Some(x)) = (g("POS"), g("PX")) else { return }; let l = |s: &str| -> Vec<f32> { s.split(',').map(|v| v.parse().unwrap()).collect() }; let (q, x) = (l(&p), l(&x)); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let seed = g("SEED").map(|v| v.parse().unwrap()).unwrap_or(7u32) | GAME;
        let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let h = 33f32.to_radians().tan(); let d = (f + r * ((x[0] / 1600.0) * 2.0 - 1.0) * h * 1600.0 / 900.0 + u * (1.0 - x[1] / 900.0 * 2.0) * h).normalize(); let far = n("FAR").max(30.0); let a = Aabb::around(eye + d * far * 0.5, d.abs() * far * 0.5 + 12.0); let pl = crate::trace::plan(&Caverns, seed, &a); let fl = Field::new(pl.prims);
        let Some(w) = fl.cast(eye, d, far) else { println!("nothing there"); return }; println!("at {w:.2?}, {:.2} m off, way out {:.2?}", w.distance(eye), fl.n(w)); let mut v: Vec<(f32, u32)> = fl.near(w).iter().map(|k| (crate::sdf::prim(&fl.ps[*k as usize], w), *k)).filter(|v| v.0.abs() < 0.12 || fl.ps[v.1 as usize].op == 2 && v.0 < 0.0).collect(); v.sort_by(|a, b| a.0.abs().total_cmp(&b.0.abs())); for (e, k) in v { let p = &fl.ps[k as usize]; println!("{e:7.3} kind {} op {} mat {} layer {} tag {:.2},{:.2} size {:.2?} at {:.2?}", p.kind, p.op, p.mat, p.layer, p.par.y, p.par.w, p.size, p.pos); } }
    /// and the whole field, as the shader sees it: how fast it changes at the surface ('!' it jumps, '?' it is not where the program thinks)
    #[test] fn pull() { let g0 = |k: &str| std::env::var(k).ok(); let Some(p) = g0("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g0(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let a = Aabb::around(eye, vec3(12.0, 12.0, 12.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let gr = crate::grid::Grid::build(&pl.prims, &a); let fl = Field::new(pl.prims);
        let (w, h) = (64, 44); let mut ps: Vec<Vec4> = vec![]; for j in 0..h { for i in 0..w { let d = (f + r * ((i as f32 + 0.5) / w as f32 * 2.0 - 1.0) * 1.068 + u * (1.0 - (j as f32 + 0.5) / h as f32 * 2.0) * 0.601).normalize(); ps.push(fl.cast(eye, d, 11.0).unwrap_or(eye).extend(0.0)); } }
        let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var o = vec4f(0.0); var d0 = 0.0; for (var i = 0; i < 7; i++) { var q = p; if (i > 0) { q[(i - 1) / 2] += select(-0.005, 0.005, (i & 1) == 0); } let k = map(q); if (i == 0) { d0 = k.d; o.x = k.d; o.z = f32(k.mat); } else { o.y = max(o.y, abs(k.d - d0) / 0.005); } } to[g.x] = o; }";
        let pi = g.compute(&src, "tm").unwrap(); let us = wgpu::BufferUsages::STORAGE; #[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct F { a: [i32; 4], b: [u32; 4], c: [u32; 4], d: [f32; 4], e: [u32; 4] } let fb = g.buf(&[F { a: [gr.org[0], gr.org[1], gr.org[2], 0], b: [gr.dim[0], gr.dim[1], gr.dim[2], 1], c: [fl.ps.len() as u32, 0, 0, 0], d: [0.0; 4], e: [0; 4] }], wgpu::BufferUsages::UNIFORM); let (pb, cb, ib) = (g.buf(&fl.ps, us), g.buf(&gr.cells, us), g.buf(&gr.idx, us)); let (a, c) = (g.buf(&ps, us), g.zeros(ps.len() as u64 * 16, us)); let b0 = g.bind(&pi.get_bind_group_layout(0), &[&fb, &pb, &cb, &ib]); let bg = g.bind(&pi.get_bind_group_layout(1), &[&a, &c]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut k = e.begin_compute_pass(&Default::default()); k.set_pipeline(&pi); k.set_bind_group(0, &b0, &[]); k.set_bind_group(1, &bg, &[]); k.dispatch_workgroups(ps.len() as u32 / 64, 1, 1); } g.queue.submit([e.finish()]); let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&c)).to_vec();
        let mut told = 0; for (q, v) in ps.iter().zip(&o) { let q = q.truncate(); if v.x.abs() > 0.03 && q.distance(eye) > 0.5 && told < 2 { told += 1; println!("at {q:?} shader {} program {}", v.x, fl.d(q)); for p in fl.ps.iter().filter(|p| q.cmpgt(p.lo - 1.5).all() && q.cmplt(p.hi + 1.5).all()) { let e = crate::sdf::prim(p, q); if e.abs() > 1.6 { continue; } let bd = (p.lo - q).max(q - p.hi).max(Vec3::ZERO).length(); println!("     layer {} op {} kind {} mat {} e {e:.3} box {bd:.3} blend {} size {}", p.layer, p.op, p.kind, p.mat, p.blend, p.size); } } }
        for j in 0..h { let mut s = String::new(); for i in 0..w { let v = o[j * w + i]; s.push(if v.is_nan() { 'N' } else if v.x.abs() > 0.03 { '?' } else if v.y > 3.0 { '!' } else { (b'0' + (v.y * 3.0).min(9.0) as u8) as char }); } s += "   "; for i in (0..w).step_by(4) { s += &format!("{} ", o[j * w + i].z); } println!("{s}"); } }
    /// floors of one way that stick out of the roof of another: where, and whose
    #[test] fn poke() { for (seed, x, z) in [(7, 0.0, 0.0), (7, 223.0, 530.0), (7, -240.0, -100.0), (3, 0.0, 0.0)] { let a = Aabb::around(vec3(x, 14.0, z), vec3(60.0, 45.0, 60.0)); let fs = feats(seed, &a); let fl = field(seed, a.lo, a.hi); let mut n = 0; let mut seen: HashMap<(u32, u32), (Vec3, String)> = HashMap::new(); for f in &fs { let mut at: Vec<Vec3> = vec![]; match &f.what { What::E(e) => at.extend((1..12).map(|i| e.at(i as f32 / 12.0).0)), What::N(q, _) => at.extend((0..6).map(|i| q.p + yawq(i as f32) * Vec3::X * q.r * 0.5)), _ => {} } for p in at { let o = p + Vec3::Y * 0.8; if !a.has(o) || fl.d(o) < 0.1 { continue; } n += 1; let Some(r) = fl.roof(o) else { continue }; let (_, m) = crate::sdf::map(&fl.ps, true, r); if (2..=4).contains(&m) || m == 20 || m == 26 || m == 27 { let who = fs.iter().filter(|g| g.key != f.key && g.body.prims.iter().any(|q| q.mat == m && q.layer >= L_FILL && crate::sdf::prim(q, r).abs() < 0.12)).map(|g| match &g.what { What::E(e) => format!("{:?} net{} at {:.1}", e.way, e.a.net, r.y), What::N(q, _) => format!("{:?} net{} floor {:.1}", q.room, q.net, q.p.y), _ => String::new() }).next().unwrap_or_default(); let me = match &f.what { What::E(e) => format!("{:?} net{}", e.way, e.a.net), What::N(q, _) => format!("{:?} net{} h{:.1}", q.room, q.net, q.h), _ => String::new() }; seen.entry((f.key, m)).or_insert((r, format!("{me} floor {:.1} roof {:.1} is the floor of {who}", p.y, r.y))); } } } println!("seed {seed} {x},{z}: {} of {} features, {n} looks", seen.len(), fs.len()); for (_, (r, w)) in seen.iter().take(9) { println!("   {:.0},{:.0} {w}", r.x, r.z); } } }
    /// Where the measured distance jumps close to a surface no square sees the rock, and splats are missing there. SPOTS="seed,x,y,z;..": looks round from each, tells which kinds of solid jump, how often and where
    #[test] fn tears() { let own = std::env::var("SPOTS").ok(); let v = own.clone().unwrap_or("7,103.2,14.4,105.0;7,9.2,9.3,-2.2;3,53.5,38.0,95.8".into()); let bad: f32 = std::thread::scope(|sc| { let hs: Vec<_> = v.split(';').map(|t| { let q: Vec<f32> = t.split(',').map(|x| x.trim().parse().unwrap()).collect(); let told = own.is_some(); sc.spawn(move || { let eye = vec3(q[1], q[2], q[3]); let a = Aabb::around(eye, vec3(14.0, 10.0, 14.0)); let fl = Field::new(crate::trace::plan(&Caverns, q[0] as u32 | GAME, &a).prims); let mut r = Rng::new(&[q[0] as u32, 4]); let (mut n, mut bad) = (0, 0); let mut by: std::collections::BTreeMap<(u32, u32, u32, u32), (u32, f32, Vec3)> = Default::default();
        for _ in 0..12000 { let d = vec3(r.about(0.0, 1.0), r.about(0.0, 1.0), r.about(0.0, 1.0)).normalize_or(Vec3::X); let Some(h) = fl.cast(eye, d, 13.0) else { continue }; for _ in 0..4 { let p = h + vec3(r.about(0.0, 1.0), r.about(0.0, 1.0), r.about(0.0, 1.0)) * 0.05; let e = [Vec3::X, Vec3::Y, Vec3::Z][r.int(0, 2) as usize] * 0.003; let (x, y) = (fl.d(p), fl.d(p + e)); if x.abs().min(y.abs()) > 0.10 { continue; } n += 1; if (x - y).abs() < 0.025 { continue; } bad += 1;
            let Some((g, k)) = fl.near(p).iter().map(|k| { let s = &fl.ps[*k as usize]; let (a, b) = (crate::sdf::prim(s, p), crate::sdf::prim(s, p + e)); (if a.abs().min(b.abs()) < 0.4 { (a - b).abs() } else { 0.0 }, *k) }).max_by(|a, b| a.0.total_cmp(&b.0)) else { continue }; let s = &fl.ps[k as usize]; let c = by.entry((s.kind, s.op, s.mat, s.layer)).or_insert((0, 0.0, p)); c.0 += 1; if g > c.1 { c.1 = g; c.2 = p; } } }
        let share = bad as f32 / n.max(1) as f32; if told { println!("TEAR {} {eye:.1}: {bad} of {n} = {:.3} %", q[0], share * 100.0); for (k, c) in by { println!("     kind {} op {} mat {} layer {}: {} times, up to {:.2} m, at {:.2}", k.0, k.1, k.2, k.3, c.0, c.1, c.2); } } share }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).fold(0.0, f32::max) }); println!("worst share {bad}"); assert!(own.is_some() || bad < 0.002, "{bad}"); }
    /// ABOVE=x,y,z;..: what hangs there, how far the roof is over it, and whose hollow is in between
    #[test] fn above() { let Ok(v) = std::env::var("ABOVE") else { return }; for t in v.split(';') { let q: Vec<f32> = t.split(',').map(|x| x.trim().parse().unwrap()).collect(); let p = vec3(q[0], q[1], q[2]); let a = Aabb::around(p, vec3(16.0, 24.0, 16.0)); let fl = Field::new(crate::trace::plan(&Caverns, 7 | GAME, &a).prims); let mut y = p; while fl.d(y) < 0.0 && y.y < p.y + 20.0 { y.y += 0.03; } let top = y; while fl.d(y) >= 0.0 && y.y < p.y + 22.0 { y.y += 0.03; } let m = (top + y) * 0.5; println!("ABOVE {p:.1}: top {:.2}, roof {:.2} higher; the middle:", top.y, y.y - top.y);
        for k in fl.near(m).iter() { let s = &fl.ps[*k as usize]; let e = crate::sdf::prim(s, m); if s.op == 1 && e < 0.3 { println!("    carve kind {} layer {} e {e:.2} blend {:.2} size {:.2} at {:.2} seed {}", s.kind, s.layer, s.blend, s.size, s.pos, s.seed); } }
        for f in feats(7 | GAME, &a) { let c = f.body.prims.iter().filter(|s| s.op == 1 && crate::sdf::prim(s, m) < 0.2).count(); let dr = dressed(7 | GAME, &f); let h = dr.prims.iter().chain(dr.sets.iter().flat_map(|s| s.until.iter())).chain(laid(7 | GAME, &f).iter()).filter(|s| s.op == 0 && crate::sdf::prim(s, top - Vec3::Y * 0.1) < 0.05 && s.layer >= L_GROWN).inspect(|s| println!("      {} hangs kind {} mat {} pos {:.2} size {:.2}", f.key, s.kind, s.mat, s.pos, s.size)).count(); if c + h > 0 { println!("    {} key {}: {c} hollows here, {h} things of its own hang here", match &f.what { What::E(e) => format!("way {:?} net {}", e.way, e.a.net), What::N(q, _) => format!("node {:?} net {} r {:.1} at {:.1}", q.room, q.net, q.r, q.p), What::P(_) => format!("piece {:.0} to {:.0}", f.lo, f.hi), What::C(_) => format!("chamber {:.0} to {:.0}", f.lo, f.hi), What::S(b) => format!("{b:?} {:.0} to {:.0}", f.lo, f.hi) }, f.key); } } } }
    /// MUDDY=seed: how much mud the piles bear, in ten steps from bare blocks to a mound; and where the greatest of each step lie
    #[test] fn muddy_piles() { let Ok(v) = std::env::var("MUDDY") else { return }; let seed = v.parse::<u32>().unwrap() | GAME; let mut n = [0; 10]; let mut big = [(0.0f32, Vec3::ZERO); 10]; for f in feats(seed, &Aabb::around(Vec3::ZERO, vec3(420.0, 90.0, 420.0))) { for p in f.body.prims.iter().filter(|p| p.kind == 1 && p.mat == RUBBLE && p.par.z < 0.0) { let k = ((p.round * 10.0) as usize).min(9); n[k] += 1; if p.size.x > big[k].0 { big[k] = (p.size.x, p.pos); } } } println!("{n:?}"); for (k, b) in big.iter().enumerate() { println!("0.{k} half width {:.1} at {:.1}", b.0, b.1); } }
    /// PILES=seed: where to stand to see the piles under fallen roofs
    #[test] fn piles() { let Ok(v) = std::env::var("PILES") else { return }; let seed = v.parse::<u32>().unwrap() | GAME; for f in feats(seed, &Aabb::around(Vec3::ZERO, vec3(420.0, 90.0, 420.0))) { if !matches!(f.what, What::C(_)) || f.heaps.is_empty() { continue; } let h = f.heaps.iter().max_by(|a, b| a.w.total_cmp(&b.w)).unwrap(); if h.w < 3.0 { continue; } let fl = field(seed, f.lo - 1.0, f.hi + 1.0); let mut best: Option<(f32, Vec3)> = None; for i in 0..24 { let a = i as f32 * 0.2618; let o = h.c + vec3(a.sin(), 0.0, a.cos()) * h.w * 1.45 + Vec3::Y * (h.w * 0.4 + 1.5); if fl.d(o) < 0.5 { continue; } let Some(g) = fl.floor(o) else { continue }; let e = g + Vec3::Y * 1.65; let t = h.c + Vec3::Y * h.w * 0.3; let see = fl.cast(e, (t - e).normalize(), 60.0).map_or(0.0, |x| x.distance(e)); if (g.y - h.c.y).abs() < 2.5 && best.map_or(true, |b| see > b.0) { best = Some((see, e)); } } if let Some((_, e)) = best { let d = (h.c + Vec3::Y * h.w * 0.12 - e).normalize(); println!("PILE w {:.1}: {:.2},{:.2},{:.2} {:.2} {:.2}", h.w, e.x, e.y, e.z, (-d.x).atan2(-d.z), d.y.asin()); } } }
    /// what fills the fullest cells near POS
    #[test] fn full() { let Ok(p) = std::env::var("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let a = Aabb::around(vec3(q[0], q[1], q[2]), vec3(40.0, 24.0, 40.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let g = crate::grid::Grid::build(&pl.prims, &a); let mut top: Vec<usize> = (0..g.cells.len()).collect(); top.sort_by_key(|i| std::cmp::Reverse(g.cells[*i][1])); println!("{} cells over 110", g.cells.iter().filter(|c| c[1] > 110).count()); for t in top.iter().take(12).step_by(4) { let mut m: std::collections::BTreeMap<(u32, u32, u32), u32> = Default::default(); for k in 0..g.cells[*t][1] { let q = pl.prims[g.idx[(g.cells[*t][0] + k) as usize] as usize]; *m.entry((q.mat, q.kind, q.layer)).or_default() += 1; } let i = *t as u32; println!("{} at {},{},{} {m:?}", g.cells[*t][1], (i % g.dim[0]) as i32 * 2 + g.org[0] * 2, (i / g.dim[0] % g.dim[1]) as i32 * 2 + g.org[1] * 2, (i / g.dim[0] / g.dim[1]) as i32 * 2 + g.org[2] * 2); } }
    /// the ground along a straight line: POS= YAW=, height and what solid it belongs to, printed where it steps
    #[test] fn tread() { let g = |k: &str| std::env::var(k).ok(); let Some(p) = g("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let y: f32 = g("YAW").and_then(|v| v.parse().ok()).unwrap_or(0.0); let a = Aabb::around(eye, vec3(14.0, 8.0, 14.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let fl = Field::new(pl.prims); let f = vec3(-y.sin(), 0.0, -y.cos()); let mut last = 0.0; let mut was = String::new(); for i in 0..300 { let o = eye + f * i as f32 * 0.03; if fl.d(o) < 0.05 { println!("{:.2} wall", i as f32 * 0.03); break; } let Some(h) = fl.floor(o) else { continue }; let who = fl.ps.iter().filter(|p| p.op != 2).min_by(|a, b| crate::sdf::prim(a, h).abs().total_cmp(&crate::sdf::prim(b, h).abs())).map(|p| format!("kind {} mat {} layer {} op {} size {:.2},{:.2},{:.2} at {:.1},{:.2},{:.1}", p.kind, p.mat, p.layer, p.op, p.size.x, p.size.y, p.size.z, p.pos.x, p.pos.y, p.pos.z)).unwrap_or_default(); if (h.y - last).abs() > 0.035 || who != was { println!("{:.2} m: y {:.3} ({:+.3}) {who}", i as f32 * 0.03, h.y, h.y - last); was = who; } last = h.y; } }
    /// everything within R metres of POS: what it is, whose
    #[test] fn here() { let g = |k: &str| std::env::var(k).ok(); let Some(p) = g("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let e = vec3(q[0], q[1], q[2]); let r: f32 = g("R").and_then(|v| v.parse().ok()).unwrap_or(2.0); let a = Aabb::around(e, Vec3::splat(r)); let seed = 7;
        for f in feats(seed, &a) { let name = match &f.what { What::E(e) => format!("{:?} net{} {:?} flow {} at {:.1?}", e.way, e.a.net, e.prov, e.flow, e.at(0.5).0), What::N(n, _) => format!("{:?} net{} {:?} r{:.1} h{:.1} at {:.1?}", n.room, n.net, n.prov, n.r, n.h, n.p), _ => String::new() }; println!("== {name}"); let d = dressed(seed, &f); for (w, ps) in [("body", &f.body.prims), ("dress", &d.prims)] { for p in ps.iter().filter(|p| a.hits(p.lo, p.hi)) { println!("   {w} layer {} op {} kind {} mat {} size {:.2} pos {:.2} blend {:.2}", p.layer, p.op, p.kind, p.mat, p.size, p.pos, p.blend); } } for w in d.waters.iter().filter(|w| a.hits(w.lo, w.hi)) { println!("   water level {:.2} lo {:.1} hi {:.1}", w.level, w.lo, w.hi); } } }
    /// nothing may float. Every loose stone: the largest gap under the rim of its lowest face, and how many points of it touch, against everything else that is there, relief included. Everything grown: is it joined to the rock? AT=seed,x,y,z for one place
    /// a development tool: what lies along one line of sight, and which solids make it so. RAY="7 63.15,9.72,-61.55 0.080 0.239 0.54 0.27" (seed, eye, yaw, pitch, how far right and down in the picture, 0 to 1)
    #[test] fn ray() { let Ok(v) = std::env::var("RAY") else { return }; let q: Vec<f32> = v.split([' ', ',']).map(|x| x.parse().unwrap()).collect(); let (o, yaw, pitch) = (vec3(q[1], q[2], q[3]), q[4], q[5]); let fov: f32 = std::env::var("FOV").ok().and_then(|v| v.parse().ok()).unwrap_or(62.0); let th = (fov.to_radians() * 0.5).tan();
        let f = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let d = (f + r * (q[6] * 2.0 - 1.0) * th * 16.0 / 9.0 - u * (q[7] * 2.0 - 1.0) * th).normalize(); let a = Aabb::around(o, vec3(34.0, 24.0, 34.0)); let p = crate::trace::plan(&crate::scenes::caverns::Caves, q[0] as u32, &a);
        let mut was = String::new(); let mut t = 0.0; while t < 30.0 { let w = o + d * t; let mut e = -50.0f32; let mut by: Vec<String> = vec![]; for (i, s) in p.prims.iter().enumerate() { if w.cmplt(s.lo - 3.0).any() || w.cmpgt(s.hi + 3.0).any() { continue; } let g = crate::sdf::prim(s, w); let n = match s.op { 0 => crate::sdf::smin(e, g, s.blend), 1 => -crate::sdf::smin(-e, g, s.blend), 3 => e.max(g), _ => e }; if (n - e).abs() > 0.02 && (n < 0.0) != (e < 0.0) || s.op != 2 && g.abs() < 0.05 { by.push(format!("#{i} op {} kind {} layer {} mat {} at {:.1} size {:.2} round {:.2} blend {:.2} par {:.1} says {g:.2}", s.op, s.kind, s.layer, s.mat, s.pos, s.size, s.round, s.blend, s.par)); } e = n; }
            let now = format!("{} {}", if e < 0.0 { "rock" } else { "air" }, by.iter().map(|b| b.split(" says").next().unwrap()).collect::<Vec<_>>().join("\n      ")); if now != was { println!("{t:5.2} m {w:.2} field {e:.2} {now}"); was = now; } t += e.abs().clamp(0.02, 0.25); } }
    /// what the lamps of a place cost (LIT=1 AT=x,y,z): how many of them each spot of rock asks, and how many steps each ray of light takes, walked as in `bake` (gen.wgsl)
    #[test] fn lamprays() { let Ok(t) = std::env::var("AT") else { return }; let q: Vec<f32> = t.split(',').map(|x| x.trim().parse().unwrap()).collect(); let c = vec3(q[0], q[1], q[2]); let pl = crate::trace::plan(&Caves, 7, &Aabb::around(c, vec3(44.0, 30.0, 44.0))); let fl = Field::new(pl.prims.clone()); let mut r = Rng::new(&[9]);
        let (mut spots, mut lit, mut listed) = (0, 0, 0); let (mut late, mut thru) = (0, 0); let mut steps: Vec<(u32, bool, f32, f32, usize)> = vec![]; let mut per: Vec<u32> = vec![]; let mut chain: Vec<u32> = vec![];
        for _ in 0..500 { let d = vec3(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)).normalize(); let mut t = 0.0; let mut e = 1.0; while t < 26.0 && e > 0.003 { e = fl.d(c + d * t); t += e.clamp(0.003, 1.0) * 0.9; } if t >= 26.0 { continue; } let p = c + d * t; let h = 0.02; let n = vec3(fl.d(p + Vec3::X * h) - fl.d(p - Vec3::X * h), fl.d(p + Vec3::Y * h) - fl.d(p - Vec3::Y * h), fl.d(p + Vec3::Z * h) - fl.d(p - Vec3::Z * h)).normalize_or_zero(); spots += 1; let mut m = 0; let mut all = 0;
            for (i, l) in pl.lights.iter().enumerate() { let w = l.pos - p; let g = w.length(); if g > l.reach + 7.0 { continue; } listed += 1; let u = w / g; let co = u.dot(n); if g > l.reach || co <= 0.0 { continue; } let mut s = co / (4.0 * std::f32::consts::PI * (g * g + l.radius * l.radius)); if l.kind == 1 { let k = ((-u.dot(l.dir) - l.cone) / ((1.0 - l.cone) * 0.35)).clamp(0.0, 1.0); s *= 6.0 * k * k * (3.0 - 2.0 * k); } let v = s * l.color.dot(vec3(0.2126, 0.7152, 0.0722)); if v < 0.0008 { continue; } m += 1;
                let o = p + n * 0.006; let v3 = l.pos - u * l.radius * 1.05 - o; let far = v3.length(); let d = v3 / far; let mut t = 0.075; let mut k = 0; let mut seen = false; while k < 48 { if t > far - 0.02 { seen = true; break; } let e = fl.d(o + d * t); k += 1; if e < 0.001 { break; } t += (e * 0.9).clamp(0.026, 1.2); } if k >= 48 && !seen { late += 1; while k < 4000 { if t > far - 0.02 { thru += 1; break; } let e = fl.d(o + d * t); k += 1; if e < 0.001 { break; } t += (e * 0.9).clamp(0.004, 1.2); } k = 48; } all += k; steps.push((k, seen, far, v, i)); }
            if m > 0 { lit += 1; } per.push(m); chain.push(all); }
        per.sort(); chain.sort(); steps.sort_by_key(|s| s.0); let at = |v: &Vec<u32>, f: f32| v[((v.len() - 1) as f32 * f) as usize]; println!("LAMPRAYS {} lamps, {spots} spots, {lit} of them ask; about {:.1} listed each. Asked each: middle {}, one in ten {}, most {}. Steps one after another: middle {}, one in ten {}, most {}", pl.lights.len(), listed as f32 / spots as f32, at(&per, 0.5), at(&per, 0.9), at(&per, 1.0), at(&chain, 0.5), at(&chain, 0.9), at(&chain, 1.0));
        let n = steps.len(); let used = steps.iter().filter(|s| s.0 >= 48).count(); println!("  of {late} rays that run out of steps {thru} would arrive"); println!("  {n} rays: steps middle {}, one in ten {}; {} arrive, {used} run out of steps", steps[n / 2].0, steps[n * 9 / 10].0, steps.iter().filter(|s| s.1).count()); for f in [0.002, 0.005, 0.01, 0.03] { println!("  brighter than {f}: {}", steps.iter().filter(|s| s.3 > f).count()); } }
    #[test] fn floats() {
        let mut at = vec![];
        if let Ok(p) = std::env::var("AT") {
            // GAME occupies bit 30. Parsing the seed as f32 loses the low bits.
            let (seed, pos) = p.split_once(',').unwrap();
            let q: Vec<f32> = pos.split(',').map(|x| x.parse().unwrap()).collect();
            at.push((seed.parse::<u32>().unwrap(), vec3(q[0], q[1], q[2])));
        } else { for seed in [7, 3, 11, 29] { for (x, z) in [(0.0, 0.0), (272.0, -107.0), (520.0, -700.0), (-240.0, -100.0), (223.0, 530.0), (-900.0, 300.0)] { at.push((seed, vec3(x, 14.0, z))); } } }
        let (mut all, mut bad, mut few, mut gone, mut wide) = (0, 0, 0, 0, 0f32); for (seed, c) in at { let a = Aabb::around(c, vec3(34.0, 45.0, 34.0)); let mut pl = Plan::default(); Caverns.plan(seed, &a.grow(6.0), &mut pl); pl.finish(&a.grow(6.0)); let fl = Field::new(pl.prims.iter().map(|p| *p).collect()); let (mut n, mut b, mut f, mut worst) = (0, 0, 0, 0f32);
            for (i, p) in fl.ps.iter().enumerate() { if p.mat != BLOCK || p.op != 0 || !a.has(p.pos) { continue; } n += 1; let (gap, touch, worst_at, normal) = stands_at(&fl, p, &|k| k == i); worst = worst.max(gap); if touch < 3 { f += 1; } if gap > 0.012 { b += 1; if b <= 3 { println!("   seed {seed} gap {gap:.3} touching {touch} at {worst_at:.2} size {:.2} normal {:.2}", p.size, normal); } } }
            // is everything that grew or was left here joined, piece by piece, to the rock?
            let grown = |p: &Prim| p.op == 0 && (p.layer >= L_GROWN || matches!(p.mat, FLOW | DRIP | CURTAIN));
            let g: Vec<usize> = (0..fl.ps.len()).filter(|i| grown(&fl.ps[*i])).collect(); let mut root: HashMap<usize, usize> = g.iter().map(|i| (*i, *i)).collect(); let mut held: Vec<usize> = vec![]; fn top(r: &HashMap<usize, usize>, mut i: usize) -> usize { while r[&i] != i { i = r[&i]; } i } let mut dice = Rng::new(&[5]);
            for &i in &g {
                let p = &fl.ps[i];
                // A cast is placed by its anchor. Its volume can lie
                // almost entirely to one side of that point.
                let cast = p.kind == crate::plan::Kind::Cast as u32;
                let offset = if cast { Quat::from_vec4(p.rot) * p.par.truncate() } else { Vec3::ZERO };
                for _ in 0..if cast { 1024 } else { 70 } {
                    let w = within(p, &mut dice) + offset;
                    if crate::sdf::prim(p, w) > 0.004 { continue; }
                    if held.last() != Some(&i) && fl.but(w, &|k| grown(&fl.ps[k])) < 0.006 { held.push(i); }
                    for &j in fl.near(w) {
                        let j = j as usize;
                        if j != i && root.contains_key(&j) && crate::sdf::prim(&fl.ps[j], w) < 0.004 {
                            let (x, y) = (top(&root, i), top(&root, j));
                            root.insert(x, y);
                        }
                    }
                }
            }
            let ok: std::collections::HashSet<usize> = held.iter().map(|i| top(&root, *i)).collect();
            for mat in [FLOW, DRIP, CURTAIN] {
                let mut total = 0;
                let mut unsupported = 0;
                for &i in &g {
                    let p = &fl.ps[i];
                    if p.mat == mat && a.grow(-1.0).has(p.pos) {
                        total += 1;
                        if ok.contains(&top(&root, i)) { continue; }
                        // A thin pendant can meet its backing in a sliver.
                        // Recheck uncertain contacts against the rock and
                        // components already known to be supported.
                        let mut probe = Rng::new(&[p.seed, i as u32, 302]);
                        let offset = if p.kind == crate::plan::Kind::Cast as u32 {
                            Quat::from_vec4(p.rot) * p.par.truncate()
                        } else { Vec3::ZERO };
                        let contact = (0..16384).any(|_| {
                            let w = within(p, &mut probe) + offset;
                            crate::sdf::prim(p, w) <= 0.004 && fl.but(w, &|k|
                                grown(&fl.ps[k]) && !ok.contains(&top(&root, k))) < 0.006
                        });
                        if !contact {
                            unsupported += 1;
                            println!("   check material {mat} kind {} at {:.3} size {:.3}", p.kind, p.pos, p.size);
                        }
                    }
                }
                println!("   material {mat}: {unsupported}/{total} without sampled contact after recheck");
            }
            let mut lost = std::collections::HashSet::new(); for &i in &g { let t = top(&root, i); if !ok.contains(&t) && a.grow(-1.0).has(fl.ps[i].pos) && lost.insert(t) && lost.len() <= 3 { println!("   seed {seed} held by nothing: mat {} kind {} at {:.2} size {:.3}", fl.ps[i].mat, fl.ps[i].kind, fl.ps[i].pos, fl.ps[i].size); } }
            // water stands only where the ground holds it: under and beside every shore
            let mut hang = 0; for w in &pl.waters { if !a.has((w.lo + w.hi) * 0.5) { continue; } for k in 0..60 { let q = vec3(w.lo.x + (w.hi.x - w.lo.x) * dice.f(), w.level - 0.01, w.lo.z + (w.hi.z - w.lo.z) * dice.f()); if fl.d(q) > 0.05 && fl.cast(q, Vec3::NEG_Y, (w.level - w.lo.y).max(0.1) + 0.3).is_none() { hang += 1; if hang == 1 { println!("   seed {seed} water over nothing at {q:.2}"); } } } }
            println!("seed {seed} {c:.0}: {n} stones, {b} with a gap (widest {worst:.3} m), {f} on fewer than 3 points; {} of {} grown things held by nothing; water over nothing {hang}", lost.len(), g.len()); all += n; bad += b; few += f; gone += lost.len() + hang; wide = wide.max(worst); }
        println!("ALL: {all} stones, {bad} with a gap over 12 mm, widest {wide:.3} m, {few} on fewer than 3 points, {gone} other things held by nothing"); }
    /// the floor is one field: along any line over it there is no sudden step between two gentle stretches (3 to 25 cm within 12 cm) that is not a stone, a heap or the bank of a pool
    #[test] fn sills() { let (mut all, mut len) = (0, 0.0f32); for (seed, x, z) in [(7, 0.0, 0.0), (7, 272.0, -107.0), (7, -240.0, -100.0), (3, 520.0, -700.0), (11, 223.0, 530.0), (29, -900.0, 300.0)] { let c = vec3(x, 14.0, z); let a = Aabb::around(c, vec3(48.0, 45.0, 48.0)); let fl = field(seed, a.lo, a.hi); let mut r = Rng::new(&[9]); let mut n = 0; let mut told = 0;
        for f in feats(seed, &a) { let mut at: Vec<Vec3> = vec![]; match &f.what { What::E(e) => at.extend((0..14).map(|_| { let (p, w) = e.at(r.f()); p + r.dir2() * w * 0.5 * r.f() })), What::N(q, _) => at.extend((0..10).map(|_| q.p + r.dir2() * q.r * r.f())), _ => {} } let name = match &f.what { What::E(e) => format!("{:?} {:?}", e.way, e.prov), What::N(q, _) => format!("{:?} {:?}", q.room, q.prov), _ => String::new() };
            for p in at { if !a.grow(-6.0).has(p) || fl.d(p + Vec3::Y * 0.9) < 0.3 { continue; } let d = r.dir2(); let mut h: Vec<f32> = vec![]; for i in 0..40 { let o = p + d * i as f32 * 0.06 + Vec3::Y * 0.9; if fl.d(o) < 0.25 { break; } let Some(g) = fl.floor(o) else { break }; let (_, m) = crate::sdf::map(&fl.ps, true, g - Vec3::Y * 0.02); if !(MUD..=SAND).contains(&m) && m != FLOW { break; } h.push(g.y); } len += h.len() as f32 * 0.06; for i in 6..h.len().saturating_sub(8) { let j = (h[i + 2] - h[i]).abs(); let (l, q) = ((h[i] - h[i - 6]).abs() / 0.36, (h[i + 8] - h[i + 2]).abs() / 0.36); if j > 0.03 && j < 0.25 && l < 0.12 && q < 0.12 { n += 1; if told < 3 { told += 1; println!("   {name}: step {j:.3} at {:.2}", p + d * i as f32 * 0.06); } break; } } } }
        println!("seed {seed} {x},{z}: {n} sills"); all += n; } println!("SILLS: {all} in {len:.0} m of floor"); }
    /// every way is open along its own line, from end to end: nothing that was filled in or left standing closes it. And no floor lies less than a centimetre over another
    #[test] fn open() { let (mut all, mut bad) = (0, 0); for (seed, x, z) in [(7, 0.0, 0.0), (7, 219.0, -57.0), (7, 272.0, -107.0), (7, -240.0, -100.0), (3, 520.0, -700.0), (11, 223.0, 530.0), (29, -900.0, 300.0)] { let a = Aabb::around(vec3(x, 14.0, z), vec3(48.0, 45.0, 48.0)); let fl = field(seed, a.lo, a.hi); let mut told = 0; for f in feats(seed, &a) { let What::E(e) = &f.what else { continue }; if e.day { continue; } all += 1; let n = (e.len() / 0.25) as i32; let mut shut: Option<(f32, Vec3)> = None; for i in 1..n { let t = i as f32 / n as f32; let (p, w) = e.at(t); let q = p + Vec3::Y * (e.height(w) * 0.45).min(0.75); if !a.grow(-4.0).has(q) || flat(p - e.a.p).length() < e.a.r * 1.15 || flat(p - e.b.p).length() < e.b.r * 1.15 { continue; } let d = fl.d(q); if d < 0.16 && shut.map(|s| d < s.0).unwrap_or(true) { shut = Some((d, q)); } } if let Some((d, q)) = shut { bad += 1; told += 1; if told <= 4 { let (_, m) = crate::sdf::map(&fl.ps, true, q); println!("   {:?} {:?} net{} shut at {q:.2}: {d:.2}, by {m}, flow {}", e.way, e.prov, e.a.net, e.flow); } } } println!("seed {seed} {x},{z}: {told} shut"); } println!("OPEN: {bad} of {all} ways shut"); }
    /// where a person can stand along the ways near POS, looking along them and a little down: poses for pictures
    #[test] fn poses() { let g = |k: &str| std::env::var(k).ok(); let Some(p) = g("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let c = vec3(q[0], q[1], q[2]); let r: f32 = g("R").and_then(|v| v.parse().ok()).unwrap_or(9.0); let seed = g("SEED").and_then(|v| v.parse().ok()).unwrap_or(7); let a = Aabb::around(c, Vec3::splat(r)); let fl = field(seed, a.lo - 3.0, a.hi + 3.0); let mut v = vec![]; for f in feats(seed, &a) { match &f.what { What::E(e) => for i in 1..12 { let t = i as f32 / 12.0; let (p, w) = e.at(t); if !a.has(p) { continue; } let d = flat(e.at((t + 0.03).min(1.0)).0 - e.at(t - 0.03).0).normalize_or(Vec3::X); v.push((p, d, format!("{:?} {:?} net{} w{w:.1} t{t:.2}", e.way, e.prov, e.a.net))); }, What::N(n, ways) if a.has(n.p) && n.room != Room::Pocket => { let d = ways.first().copied().unwrap_or(Vec3::X); v.push((n.p + d * n.r * 0.7, -flat(d).normalize_or(Vec3::X), format!("{:?} {:?} net{} r{:.1}", n.room, n.prov, n.net, n.r))); } _ => {} } }
        v.sort_by(|a, b| a.0.distance(c).total_cmp(&b.0.distance(c))); for (p, d, n) in v { let Some(h) = fl.floor(p + Vec3::Y * 0.6) else { continue }; let e = h + Vec3::Y * 1.55; if fl.d(e) < 0.15 { continue; } println!("{:.2},{:.2},{:.2} {:.2} -0.22   {n}", e.x, e.y, e.z, (-d.x).atan2(-d.z)); } }
    /// the tour: is there one of every kind, does one stand free, how long does it take
    #[test] fn tour() { for seed in [7, 3] { let t = std::time::Instant::now(); let v = Caverns.spots(seed); println!("seed {seed}: {} spots in {:?}; start {:?}", v.len(), t.elapsed(), Caverns.spawn(seed)); for (n, p, y, t) in &v { let a = Aabb::around(*p, Vec3::splat(6.0)); let fl = field(seed, a.lo, a.hi); println!("   {:.2},{:.2},{:.2} {y:.2} {t:.2} free {:.2} high {:.2}  {n}", p.x, p.y, p.z, fl.d(*p), p.y - fl.floor(*p).map(|f| f.y).unwrap_or(-99.0)); } } }
    /// how steep the broad shape is: over about 0.6 the splats tear
    #[test] fn slope() { let mut r = Rng::new(&[6]); let mut v: Vec<f32> = (0..200_000).map(|_| { let p = vec3(r.range(-700.0, 700.0), r.range(-15.0, 45.0), r.range(-700.0, 700.0)); let e = 0.004; vec3(rock(p + Vec3::X * e) - rock(p), rock(p + Vec3::Y * e) - rock(p), rock(p + Vec3::Z * e) - rock(p)).length() / e }).collect(); v.sort_by(f32::total_cmp); println!("slope median {:.2} 90% {:.2} 99% {:.2} 99.9% {:.2} worst {:.2}", v[100_000], v[180_000], v[198_000], v[199_800], v[199_999]); }
    #[test] fn count() { let a = Aabb::around(vec3(0.0, 14.0, 0.0), vec3(90.0, 45.0, 90.0)); let p = crate::trace::plan(&Caverns, 7, &a); let mut m = [0; 32]; for q in &p.prims { m[q.mat as usize] += 1; } println!("kinds {m:?}"); }
    /// how long a piece of country takes to lay out
    #[test] fn time() { let t = std::time::Instant::now(); for i in 0..6 { make_tile(7, i * 3, 40); } println!("tile {:?}", t.elapsed() / 6); let t = std::time::Instant::now(); let a = Aabb::around(vec3(900.0, 14.0, 900.0), vec3(40.0, 30.0, 40.0)); let fs = feats(9, &a); println!("tiles {:?}", t.elapsed()); let t = std::time::Instant::now(); for f in &fs { dressed(9, f); } println!("dress {} in {:?}", fs.len(), t.elapsed()); let s = std::time::Instant::now(); sites(5, 23.0, &Aabb::around(Vec3::ZERO, Vec3::splat(400.0))); println!("sites {:?}", s.elapsed()); }
    /// walk down the middle of every way near four far-apart places: headroom, width, steps; and count solids by kind in the fullest cells
    #[test] fn walk() { for (seed, x, z) in [(7, 0.0, 0.0), (7, 520.0, -700.0), (3, 0.0, 0.0), (11, -900.0, 300.0)] { let c = vec3(x, 14.0, z); let a = Aabb::around(c, vec3(70.0, 45.0, 70.0)); let p = crate::trace::plan(&Caverns, seed, &a); let fl = Field::new(p.prims.clone());
        let (mut ways, mut bad, mut low, mut minh) = (0, vec![], 0, 9f32); for f in feats(seed, &a) { let What::E(e) = &f.what else { continue }; if !a.grow(-3.0).has(e.a.p) || !a.grow(-3.0).has(e.b.p) { continue; } ways += 1; let n = (e.len() / 0.3) as i32; let mut last: Option<(Vec3, f32)> = None; for i in 0..=n { let (q, w) = e.at(i as f32 / n as f32); let d = flat(e.at((i as f32 + 0.5) / n as f32).0 - e.at((i as f32 - 0.5) / n as f32).0).normalize_or(Vec3::X); let sd = d.cross(Vec3::Y);
            // the best footing across the way that can be reached from the last one
            let from = last.map(|l| l.1).unwrap_or(0.0); let mut best: Option<(Vec3, f32, f32)> = None; for k in 0..=12 { let s = (k as f32 / 12.0 * 2.0 - 1.0) * (w * 0.75).min(from.abs() + 0.8); let o = q + sd * s; let o = vec3(o.x, last.map(|l| l.0.y).unwrap_or(q.y) + 1.0, o.z); if fl.d(o) < 0.24 { continue; } let Some(g) = fl.floor(o) else { continue }; let Some(r) = fl.roof(o) else { continue }; let h = r.y - g.y; if h < 0.95 { continue; } let step = last.map(|l: (Vec3, f32)| (g.y - l.0.y).abs()).unwrap_or(0.0); let cost = step * 3.0 + (s - from).abs() + s.abs() * 0.1; if step < 0.62 && best.map(|b| cost < b.2).unwrap_or(true) { best = Some((g, s, cost)); minh = minh.min(h); } } match best { Some(b) => last = Some((b.0, b.1)), None => { low += 1; if bad.len() < 6 && last.is_some() { bad.push(format!("{:?} {:.1},{:.1},{:.1}", e.way, q.x, q.y, q.z)); } last = None; } } } }
        let g = crate::grid::Grid::build(&p.prims, &a); let mut top: Vec<usize> = (0..g.cells.len()).collect(); top.sort_by_key(|i| std::cmp::Reverse(g.cells[*i][1])); let over = g.cells.iter().filter(|c| c[1] > 110).count(); let used = g.cells.iter().filter(|c| c[1] > 0).count(); println!("seed {seed} {x},{z}: {ways} ways, {low} steps lost {bad:?}, least headroom {minh:.2}; {} solids, cells over 110: {over} of {used}", p.prims.len()); for t in top.iter().take(1) { let mut m = [0; 32]; for k in 0..g.cells[*t][1] { m[p.prims[g.idx[(g.cells[*t][0] + k) as usize] as usize].mat as usize] += 1; } let q = [*t as u32 % g.dim[0], *t as u32 / g.dim[0] % g.dim[1], *t as u32 / g.dim[0] / g.dim[1]]; println!("  fullest {} at {},{},{} {m:?}", g.cells[*t][1], (q[0] as i32 + g.org[0]) * 2, (q[1] as i32 + g.org[1]) * 2, (q[2] as i32 + g.org[2]) * 2); } } }
}
