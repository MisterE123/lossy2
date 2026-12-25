//! What all families share: the grown body, the causes that made it, and dice and noise that always give the same.
#![allow(dead_code)]
pub use glam::*;

/// where the body holds on: its origin is the point of contact. Hang: roof above it, the body goes down (y < 0). Stand: floor below, the body goes up. Wall: the wall is the plane z = 0, the body comes out towards +z, y is up
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Hold { Hang, Stand, Wall }

/// A grown body on a grid. Cell (x, y, z) has its middle at lo + (x, y, z) * cell, in metres from the origin. It must reach 2 to 5 cm into the rock it holds on to
#[derive(Clone)] pub struct Cast { pub hold: Hold, pub lo: Vec3, pub cell: f32, pub n: [usize; 3],
    /// distance to the surface in metres, under 0 inside; true to size near the surface (slope about 1), and may stop growing 6 cells away from it
    pub d: Vec<f32>,
    /// what it looks like there: colour as in a photograph under white light (sRGB), and how clear the stone is, 0 opaque to 255 glass. Kept inside too, so that one can look into it
    pub look: Vec<[u8; 4]>,
    /// how wet: 0 dry and dull, 255 a running film of water
    pub wet: Vec<u8>,
    /// how far light gets in stone that is not clear, in metres: calcite about 0.012, ice 0.05, lava 0
    pub glow: f32,
    /// tips where drops hang, and seconds between drops
    pub drops: Vec<(Vec3, f32)> }
impl Cast {
    pub fn new(hold: Hold, lo: Vec3, hi: Vec3, cell: f32) -> Cast { let cell = cell * coarse(); let e = ((hi - lo) / cell).ceil(); let n = [e.x as usize + 1, e.y as usize + 1, e.z as usize + 1]; let l = n[0] * n[1] * n[2]; assert!(l < 90_000_000, "{l} cells: too fine or too large"); Cast { hold, lo, cell, n, d: vec![cell * 6.0; l], look: vec![[205, 192, 170, 0]; l], wet: vec![0; l], glow: 0.012, drops: vec![] } }
    pub fn at(&self, x: usize, y: usize, z: usize) -> usize { x + self.n[0] * (y + self.n[1] * z) }
    pub fn place(&self, x: usize, y: usize, z: usize) -> Vec3 { self.lo + vec3(x as f32, y as f32, z as f32) * self.cell }
    /// fill from a function, on several threads. f gives distance, look, wetness
    pub fn fill(&mut self, f: impl Fn(Vec3) -> (f32, [u8; 4], u8) + Sync) { let (nx, ny) = (self.n[0], self.n[1]); let (lo, c) = (self.lo, self.cell); let s = nx * ny; let f = &f; let mut v: Vec<_> = self.d.chunks_mut(s).zip(self.look.chunks_mut(s)).zip(self.wet.chunks_mut(s)).enumerate().collect(); let k = v.len().div_ceil(threads()); std::thread::scope(|t| { while !v.is_empty() { let part: Vec<_> = v.drain(..k.min(v.len())).collect(); t.spawn(move || for (z, ((d, l), w)) in part { for y in 0..ny { for x in 0..nx { let i = x + nx * y; let r = f(lo + vec3(x as f32, y as f32, z as f32) * c); d[i] = r.0; l[i] = r.1; w[i] = r.2; } } }); } }); }
    fn cell_of(&self, p: Vec3) -> ([usize; 3], Vec3) { let q = ((p - self.lo) / self.cell).max(Vec3::ZERO); let m = vec3(self.n[0] as f32 - 1.001, self.n[1] as f32 - 1.001, self.n[2] as f32 - 1.001); let q = q.min(m); let i = q.floor(); ([i.x as usize, i.y as usize, i.z as usize], q - i) }
    /// distance anywhere: outside the grid at least the way to the grid
    pub fn dist(&self, p: Vec3) -> f32 { let hi = self.lo + vec3(self.n[0] as f32 - 1.0, self.n[1] as f32 - 1.0, self.n[2] as f32 - 1.0) * self.cell; let out = (self.lo - p).max(p - hi).max(Vec3::ZERO).length(); let ([x, y, z], f) = self.cell_of(p); let g = |a: usize, b: usize, c: usize| self.d[self.at(x + a, y + b, z + c)]; let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let v = l(l(l(g(0, 0, 0), g(1, 0, 0), f.x), l(g(0, 1, 0), g(1, 1, 0), f.x), f.y), l(l(g(0, 0, 1), g(1, 0, 1), f.x), l(g(0, 1, 1), g(1, 1, 1), f.x), f.y), f.z); if out > 0.0 { out.max(v.min(self.cell * 4.0)) } else { v } }
    /// colour (linear), clearness, wetness, smoothed between cells
    pub fn skin(&self, p: Vec3) -> (Vec3, f32, f32) { let ([x, y, z], f) = self.cell_of(p); let (mut c, mut k, mut w, mut s) = (Vec3::ZERO, 0.0, 0.0, 0.0); for i in 0..8 { let (a, b, e) = (i & 1, i >> 1 & 1, i >> 2); let g = (if a == 1 { f.x } else { 1.0 - f.x }) * (if b == 1 { f.y } else { 1.0 - f.y }) * (if e == 1 { f.z } else { 1.0 - f.z }); let j = self.at(x + a, y + b, z + e); /* air has no colour of its own */ let g = g * if self.d[j] > self.cell { 0.02 } else { 1.0 } + 1e-6; let l = self.look[j]; c += g * vec3(lin(l[0]), lin(l[1]), lin(l[2])); k += g * l[3] as f32 / 255.0; w += g * self.wet[j] as f32 / 255.0; s += g; } (c / s, k / s, w / s) }
    /// checks that every family must pass: one piece that holds on, true distances, nothing cut off by the edge of the grid
    pub fn faults(&self) -> Vec<String> { let mut o = vec![]; let n = self.n; let solid = |i: usize| self.d[i] < 0.0; let mut seen = vec![false; self.d.len()]; let mut stack = vec![]; /* what touches the rock */ for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { let p = self.place(x, y, z); let deep = match self.hold { Hold::Hang => p.y, Hold::Stand => -p.y, Hold::Wall => -p.z }; let i = self.at(x, y, z); if solid(i) && deep >= 0.0 { seen[i] = true; stack.push(i); } } } }
        if stack.is_empty() { o.push("it does not touch the rock".into()); } let (sx, sy) = (n[0], n[0] * n[1]); while let Some(i) = stack.pop() { let (x, y, z) = (i % sx, i / sx % n[1], i / sy); let mut go = |j: usize| if solid(j) && !seen[j] { seen[j] = true; stack.push(j); }; if x > 0 { go(i - 1); } if x + 1 < n[0] { go(i + 1); } if y > 0 { go(i - sx); } if y + 1 < n[1] { go(i + sx); } if z > 0 { go(i - sy); } if z + 1 < n[2] { go(i + sy); } }
        let all = self.d.iter().filter(|d| **d < 0.0).count(); let on = seen.iter().filter(|s| **s).count(); if on < all { o.push(format!("{} cells of {all} float free", all - on)); }
        let mut cut = 0; for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { let e = x == 0 || y == 0 || z == 0 || x + 1 == n[0] || y + 1 == n[1] || z + 1 == n[2]; if e && solid(self.at(x, y, z)) { let p = self.place(x, y, z); let deep = match self.hold { Hold::Hang => p.y, Hold::Stand => -p.y, Hold::Wall => -p.z }; if deep < self.cell { cut += 1; } } } } } if cut > 0 { o.push(format!("cut off by the edge of the grid at {cut} cells")); }
        let (mut steep, mut near) = (0, 0); for z in 1..n[2] - 1 { for y in 1..n[1] - 1 { for x in 1..n[0] - 1 { let i = self.at(x, y, z); if self.d[i].abs() > self.cell * 1.5 { continue; } near += 1; let g = vec3(self.d[i + 1] - self.d[i - 1], self.d[i + sx] - self.d[i - sx], self.d[i + sy] - self.d[i - sy]).length() / (2.0 * self.cell); steep += (g > 1.6) as usize; } } } if near > 0 && steep * 20 > near { o.push(format!("distance rises too steeply at {} % of the surface", steep * 100 / near)); } o }
}
thread_local! { static COARSE: std::cell::Cell<(f32, bool)> = const { std::cell::Cell::new((1.0, false)) }; }
/// how many times larger than usual the cells are to be for what this thread grows just now: 2, 4 or 8 for a body seen from far off, which then costs an eighth, a 64th ... of the work. `Cast::new` heeds it by itself; a form that works out its grid without `Cast::new` multiplies its cell by this
pub fn coarse() -> f32 { COARSE.with(|c| { let v = c.get(); c.set((v.0, true)); v.0 }) }
/// grow something with cells k times as large; false: the form never asked, and its cells are as fine as ever
pub fn with_coarse<T>(k: f32, f: impl FnOnce() -> T) -> (T, bool) { let was = COARSE.with(|c| c.replace((k, false))); let r = f(); let heard = COARSE.with(|c| c.replace(was)).1; (r, heard) }
pub fn threads() -> usize { std::env::var("FORMS_THREADS").ok().and_then(|s| s.parse().ok()).unwrap_or(3) }
pub fn lin(v: u8) -> f32 { let c = v as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
pub fn srgb(c: f32) -> u8 { let c = c.clamp(0.0, 1.0); ((if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8 }

/// The causes at the spot, the same letters as in src/scenes/caverns_grow.rs and caverns_forms.txt, so that the map can ask for a form directly.
/// q seep in its wet times, power of ten of mL a minute   N the same today   d drying air -1 to 1   w draught m/s   l lime   m magnesium to calcium   g sulphate   j on a crack   x cracks cross   p share through pores   a age, thousand years
/// f floods   s depth of water, m   u hollow that holds water   k long full of water   F streams that ran here   h height of the roof, m   W half width, m   R height to width   y slope of the floor, degrees
/// t warmth, C   o daylight   D rock above, m   r roots   b bats   v sulphur gas   i ore   c mud   z sea   Z share of its life below freezing   V how unlike the times were   B strength of the stone   G grain   U share under water
pub const CAUSES: &str = "qdwlmgjxpafsukFhWRytoDrbviczZVBGNU";
#[derive(Clone, Copy, Debug)] pub struct Why(pub [f32; 34]);
impl Why {
    pub fn get(&self, c: char) -> f32 { self.0[CAUSES.find(c).expect("no such cause")] }
    /// a middling cave, then what is asked for: "q=-1.2 a=150"
    pub fn of(s: &str) -> Why { let mut w = Why([0.0; 34]); for (k, v) in [('q', -1.6), ('N', -1.8), ('d', 0.05), ('w', 0.03), ('l', 0.9), ('m', 0.4), ('g', 0.1), ('j', 0.5), ('p', 0.4), ('a', 120.0), ('k', 0.4), ('F', 1.0), ('h', 4.0), ('W', 2.0), ('R', 1.0), ('y', 3.0), ('t', 12.0), ('D', 40.0), ('V', 0.3), ('B', 1.2), ('G', 0.5)] { w.0[CAUSES.find(k).unwrap()] = v; } for t in s.split(|c: char| c == ' ' || c == ',').filter(|t| !t.is_empty()) { let (k, v) = t.split_once('=').expect("cause=number"); w.0[CAUSES.find(k).expect("no such cause")] = v.parse().expect("number"); } w }
}

pub fn hash(v: &[u32]) -> u32 { let mut h = 0x9e37_79b9u32; for &x in v { h ^= x; h = h.wrapping_mul(0x85eb_ca6b); h ^= h >> 13; h = h.wrapping_mul(0xc2b2_ae35); h ^= h >> 16; } h }
#[derive(Clone)] pub struct Rng(u64);
impl Rng {
    pub fn new(v: &[u32]) -> Self { let a = hash(v); let b = hash(&[a, 77]); Rng(((a as u64) << 32 | b as u64) | 1) }
    pub fn u(&mut self) -> u32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32 }
    pub fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn int(&mut self, a: i32, b: i32) -> i32 { a + (self.f() * (b - a + 1) as f32) as i32 }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
    /// bell curve: middle and spread
    pub fn about(&mut self, m: f32, sd: f32) -> f32 { let s: f32 = (0..6).map(|_| self.f()).sum::<f32>() - 3.0; m + s * sd * 1.414 }
    /// most small, few large: middle value, and spread as a factor (1.5 = most within half as much again)
    pub fn skew(&mut self, m: f32, by: f32) -> f32 { m * (self.about(0.0, 1.0) * by.ln()).exp() }
    pub fn dir(&mut self) -> Vec3 { let z = self.range(-1.0, 1.0); let a = self.f() * std::f32::consts::TAU; let r = (1.0 - z * z).sqrt(); vec3(r * a.cos(), z, r * a.sin()) }
}
/* gradient noise and cells: all neighbours are worked out side by side in plain loops, which the compiler turns into eight lanes where the processor has them (`wide!`: the same lines built twice; without fused steps, so no bit differs) */
#[inline(always)] fn low(v: f32) -> f32 { let i = v as i32 as f32; if i > v { i - 1.0 } else { i } }
#[inline(always)] fn mix(h: u32, x: u32) -> u32 { let mut h = h ^ x; h = h.wrapping_mul(0x85eb_ca6b); h ^= h >> 13; h = h.wrapping_mul(0xc2b2_ae35); h ^ h >> 16 }
macro_rules! wide { ($(#[$m:meta])* $name:ident, $body:ident, $out:ty) => { $(#[$m])* #[inline] pub fn $name(p: Vec3, seed: u32) -> $out { #[cfg(target_arch = "x86_64")] { #[target_feature(enable = "avx2")] unsafe fn eight(p: Vec3, seed: u32) -> $out { $body(p, seed) } /* asked once, then only looked up */ if std::is_x86_feature_detected!("avx2") { return unsafe { eight(p, seed) }; } } $body(p, seed) } } }
wide!(/** gradient noise, about -0.6 to 0.6, spread 0.26 */ gn, gn_by_hand, f32);
wide!(/** nearest and second nearest of points strewn one to a cell: distances in cells, and the nearest one's own number */ cells, cells_by_hand, (f32, f32, u32));
#[inline(always)] fn gn_by_hand(p: Vec3, seed: u32) -> f32 { let i = vec3(low(p.x), low(p.y), low(p.z)); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let (x, y, z) = (i.x as i32 as u32, i.y as i32 as u32, i.z as i32 as u32); let g = f - 1.0; let mut e = [0.0f32; 8];
    for k in 0..8u32 { let r = mix(mix(mix(mix(0x9e37_79b9, x.wrapping_add(k & 1)), y.wrapping_add(k >> 1 & 1)), z.wrapping_add(k >> 2)), seed) % 12; let (dx, dy, dz) = (if k & 1 == 0 { f.x } else { g.x }, if k & 2 == 0 { f.y } else { g.y }, if k & 4 == 0 { f.z } else { g.z }); /* the twelve slopes: two of the three ways, each with its sign */ let (a, b) = (if r < 8 { dx } else { dy }, if r < 4 { dy } else { dz }); e[k as usize] = f32::from_bits(a.to_bits() ^ (r & 1) << 31) + f32::from_bits(b.to_bits() ^ (r & 2) << 30); }
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(l(e[0], e[1], u.x), l(e[2], e[3], u.x), u.y), l(l(e[4], e[5], u.x), l(e[6], e[7], u.x), u.y), u.z) }
/// the way to the 27 cells round a place, in rows; five more fill up the lanes
const WAY: [[i32; 32]; 3] = { let mut o = [[0; 32]; 3]; let mut k = 0; while k < 27 { o[0][k] = k as i32 / 9 - 1; o[1][k] = k as i32 / 3 % 3 - 1; o[2][k] = k as i32 % 3 - 1; k += 1; } o };
#[inline(always)] fn cells_by_hand(p: Vec3, seed: u32) -> (f32, f32, u32) { let i = vec3(low(p.x), low(p.y), low(p.z)); let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32); let (mut h, mut d) = ([0u32; 32], [0u32; 32]); for k in 0..32 { let (a, b, c) = (WAY[0][k], WAY[1][k], WAY[2][k]); let e = mix(mix(mix(mix(0x9e37_79b9, x.wrapping_add(a) as u32), y.wrapping_add(b) as u32), z.wrapping_add(c) as u32), seed); let s = |e: u32| (e & 1023) as i32 as f32 / 1023.0; let (u, v, w) = (i.x + a as f32 + s(e) - p.x, i.y + b as f32 + s(e >> 10) - p.y, i.z + c as f32 + s(e >> 20) - p.z); h[k] = e; /* squares are never under 0, so their bits are in the same order as they are */ d[k] = (u * u + v * v + w * w).to_bits(); }
    for k in 27..32 { d[k] = u32::MAX; } let least = |d: &[u32; 32]| { let mut a = u32::MAX; for k in 0..32 { a = a.min(d[k]); } a }; let a = least(&d); let mut k = 31u32; for j in 0..32 { k = k.min(if d[j] == a { j as u32 } else { 31 }); } d[k as usize] = u32::MAX; let b = least(&d); (f32::from_bits(a).sqrt(), f32::from_bits(b).sqrt(), h[k as usize]) }
pub fn smin(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
pub fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// colour between two, as in a photograph
pub fn blend(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] { let t = t.clamp(0.0, 1.0); std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t + 0.5) as u8) }

/// the quick noise is to the last bit the one that all forms were grown with
#[cfg(test)] mod tests { use super::*;
    fn gn_plain(p: Vec3, seed: u32) -> f32 { let i = p.floor(); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let g = |x: i32, y: i32, z: i32| { let h = hash(&[(i.x as i32 + x) as u32, (i.y as i32 + y) as u32, (i.z as i32 + z) as u32, seed]); let d = f - vec3(x as f32, y as f32, z as f32); let v = [vec3(1., 1., 0.), vec3(-1., 1., 0.), vec3(1., -1., 0.), vec3(-1., -1., 0.), vec3(1., 0., 1.), vec3(-1., 0., 1.), vec3(1., 0., -1.), vec3(-1., 0., -1.), vec3(0., 1., 1.), vec3(0., -1., 1.), vec3(0., 1., -1.), vec3(0., -1., -1.)][(h % 12) as usize]; v.dot(d) }; let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(l(g(0, 0, 0), g(1, 0, 0), u.x), l(g(0, 1, 0), g(1, 1, 0), u.x), u.y), l(l(g(0, 0, 1), g(1, 0, 1), u.x), l(g(0, 1, 1), g(1, 1, 1), u.x), u.y), u.z) }
    fn cells_plain(p: Vec3, seed: u32) -> (f32, f32, u32) { let i = p.floor(); let (mut a, mut b, mut k) = (9.0f32, 9.0f32, 0); for x in -1..=1 { for y in -1..=1 { for z in -1..=1 { let c = i + vec3(x as f32, y as f32, z as f32); let h = hash(&[c.x as i32 as u32, c.y as i32 as u32, c.z as i32 as u32, seed]); let q = c + vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) / 1023.0; let d = q.distance_squared(p); if d < a { b = a; a = d; k = h; } else if d < b { b = d; } } } } (a.sqrt(), b.sqrt(), k) }
    #[test] fn noise_is_the_same() { let mut r = Rng::new(&[5]); for k in 0..400000 { let s = if k % 3 == 0 { 0.3 } else if k % 3 == 1 { 40.0 } else { 9000.0 }; let p = vec3(r.range(-s, s), r.range(-s, s), r.range(-s, s)); let p = if k % 50 == 0 { p.round() } else { p }; let q = r.u(); assert_eq!(gn(p, q), gn_plain(p, q), "{p}"); let (a, b) = (cells(p, q), cells_plain(p, q)); assert_eq!((a.0.to_bits(), a.1.to_bits(), a.2), (b.0.to_bits(), b.1.to_bits(), b.2), "{p}"); } }
}
