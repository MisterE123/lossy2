//! Grown bodies given as small volumes (solid kind 19): packed so that program and shader read the very same words, made by threads beside the game, kept within a limit of memory. The shader's half is shaders/cast.wgsl.
//! No two bodies need be alike: each lies on the card only as fine as one can see from where one stands (four levels, each with cells twice as large as the one before), so that hundreds of different ones find room.
use crate::plan::*;
use forms::base::{Cast, Hold};
use std::{cell::RefCell, collections::{HashMap, HashSet}, sync::{atomic::{AtomicU64, Ordering::SeqCst}, Arc, Mutex, RwLock}};

/// all bodies together on the card
pub const BUDGET: usize = 256 << 20;
/// all levels of all bodies in the program: what was made once is kept as long as there is room, so that coming back does not grow it anew
pub const STORE: usize = 512 << 20;
/// one body. A larger one is taken at half its fineness until it fits
pub const MOST: usize = 24 << 20;
/// words of a body's head; steps of fineness
pub const HEAD: usize = 16; pub const LEVELS: usize = 4;
const FAR: f32 = 1e3;
/// a surface at a distance of 1 m is shown with cells of this size (m), rounded to the level next finer: about two thirds of a pixel of 1080 rows
pub const SHARP: f32 = 0.00075;
/// the level that a body needs at this distance; `cell`: its finest cells in the world (m), `k`: SHARP, or more when room is short
pub fn level_for(far: f32, cell: f32, k: f32) -> u32 { ((far * k / cell).max(1.0).log2() as u32).min(LEVELS as u32 - 1) }

/// What is to be grown: the same recipe always gives the same body. `key` names it for ever (hash of form, causes and seed): prims name their body by it. `make` is asked for a level (0 = finest) and says which it gave: a finer one than asked for is made coarse here
type Make = dyn Fn(u32) -> Option<(Cast, u32)> + Send + Sync;
#[derive(Clone)] pub struct Recipe { pub key: u32, pub make: Arc<Make> }
impl Recipe {
    fn form_key(name: &str, why: &forms::base::Why, seed: u32) -> Vec<u32> {
        let mut v: Vec<u32> = name.bytes().map(u32::from).collect();
        v.extend(why.0.iter().map(|x| x.to_bits()));
        v.push(seed);
        v
    }
    pub fn curtain(name: &str, why: forms::base::Why, seed: u32, thread: u32, roof: Vec<Vec3>, depth: f32) -> Recipe {
        let mut key = vec![hash(&Self::form_key(name, &why, seed))];
        key.extend([thread, depth.to_bits()]);
        for p in &roof { key.extend(p.to_array().map(f32::to_bits)); }
        let name = name.to_owned();
        Recipe { key: hash(&key), make: Arc::new(move |l| {
            coarser(l, || forms::sheet::on_roof(&name, &why, seed, thread, &roof, depth))
        }) }
    }

    pub fn limit_drop(&mut self, limit: f32) {
        self.key = hash(&[self.key, limit.to_bits(), 0x2a1]);
        let make = self.make.clone();
        self.make = Arc::new(move |l| {
            let (mut c, level) = make(l)?;
            if -c.lo.y > limit {
                let k = limit / -c.lo.y;
                c.lo *= k;
                c.cell *= k;
                c.glow *= k;
                for v in &mut c.d { *v *= k; }
                for (p, _) in &mut c.drops { *p *= k; }
            }
            Some((c, level))
        });
    }

    /// `make` gets the factor by which its cells are to be larger than its finest: 1, 2, 4 or 8
    pub fn new(key: u32, make: impl Fn(f32) -> Option<Cast> + Send + Sync + 'static) -> Recipe { Recipe { key, make: Arc::new(move |l| make((1 << l) as f32).map(|c| (c, l))) } }
    /// a form of the library `forms` by its name, from its causes
    pub fn form(name: &str, why: &forms::base::Why, seed: u32) -> Recipe { let v = Self::form_key(name, why, seed); let (n, w) = (name.to_string(), *why); Recipe { key: hash(&v), make: Arc::new(move |l| { let f = forms::families().into_iter().find(|f| f.1.contains(&n.as_str()))?; coarser(l, || (f.2)(&n, &w, seed)) }) } }
}
/// the library is asked for larger cells; a form that does not heed it gives the finest, and the rest is made from that
fn coarser(l: u32, f: impl FnOnce() -> Option<Cast>) -> Option<(Cast, u32)> { let (c, heard) = forms::base::with_coarse((1 << l) as f32, f); c.map(|c| (c, if heard { l } else { 0 })) }

// ---- the grid a body is packed from
/// distances in cells. `raw`: as the grower gave them, true only near the surface; what lies further off is then read from the next coarser grid
struct Vol { n: [usize; 3], lo: Vec3, cell: f32, d: Vec<f32>, look: Vec<[u8; 4]>, wet: Vec<u8>, raw: bool, /// up to here (cells) a grower's distances are true. Each stops at some height, and what stands there means "that much or more": taken for true it fills the empty air round a body with a skin, so that from afar it looked like a box
    known: f32, near: std::cell::OnceCell<Vec<f32>> }
impl Vol {
    fn at(&self, x: usize, y: usize, z: usize) -> usize { x + self.n[0] * (y + self.n[1] * z) }
    fn of(c: Cast) -> (Vol, Hold, f32, Vec<(Vec3, f32)>) { let k = 1.0 / c.cell; let mut d = c.d; for v in &mut d { *v *= k; } let top = d.iter().fold(0.0f32, |a, v| a.max(*v)); Vol::honest(c.n, &mut d); (Vol { n: c.n, lo: c.lo, cell: c.cell, d, look: c.look, wet: c.wet, raw: true, near: Default::default(), known: top.min(2.0) - 0.05 }, c.hold, c.glow, c.drops) }
    /// Many a grower tells of a surface where there is no stone: along the lid of its grid, or where something would be thinner than a cell. Lines of sight creep along that until their steps are used up, and a pale shell stood in the air over every crystal bush. So: whoever says the stone is within two cells must have some within three, or he is not believed and the coarser grid is asked (dist)
    fn honest(n: [usize; 3], d: &mut [f32]) { const R: usize = 3; let [nx, ny, nz] = n; let w = nx.div_ceil(64); let mut m = vec![0u64; w * ny * nz];
        for (row, m) in d.chunks(nx).zip(m.chunks_mut(w)) { for (x, v) in row.iter().enumerate() { m[x >> 6] |= ((*v < 0.0) as u64) << (x & 63); } let o: Vec<u64> = m.to_vec(); for i in 0..w { let l = if i > 0 { o[i - 1] } else { 0 }; let h = if i + 1 < w { o[i + 1] } else { 0 }; for k in 1..=R { m[i] |= o[i] << k | l >> (64 - k) | o[i] >> k | h << (64 - k); } } }
        let mut spread = |step: usize, len: usize, every: &dyn Fn(usize) -> usize| { let o = m.clone(); for i in 0..m.len() { let at = every(i); for k in 1..=R { if at >= k { m[i] |= o[i - k * step]; } if at + k < len { m[i] |= o[i + k * step]; } } } };
        spread(w, ny, &|i| i / w % ny); spread(w * ny, nz, &|i| i / (w * ny));
        for (row, m) in d.chunks_mut(nx).zip(m.chunks(w)) { for (x, v) in row.iter_mut().enumerate() { if *v >= 0.0 && *v < 2.0 && m[x >> 6] >> (x & 63) & 1 == 0 { *v = 1e3; } } } }
    fn slope(&self, x: usize, y: usize, z: usize) -> Vec3 { let n = self.n; let i = self.at(x, y, z); let g = |a: usize, e: usize, s: usize| -> f32 { let (l, h) = (if a > 0 { i - s } else { i }, if a + 1 < e { i + s } else { i }); if h == l { 0.0 } else { (self.d[h] - self.d[l]) * if a > 0 && a + 1 < e { 0.5 } else { 1.0 } } }; vec3(g(x, n[0], 1), g(y, n[1], n[0]), g(z, n[2], n[0] * n[1])) }
    /// how steep it is, by true distances only: where the band ends in which a grower knows them they jump, and that jump is no steep surface
    fn rise(&self, x: usize, y: usize, z: usize) -> f32 { let n = self.n; let i = self.at(x, y, z); let o = self.d[i]; let g = |a: usize, e: usize, s: usize| -> f32 { let l = if a > 0 { o - self.d[i - s] } else { 0.0 }; let h = if a + 1 < e { self.d[i + s] - o } else { 0.0 }; let ok = |j: usize| self.d[j].abs() <= 2.6; match (a > 0 && ok(i - s), a + 1 < e && ok(i + s)) { (true, true) => (l + h) * 0.5, (true, false) => l, (false, true) => h, _ => 0.0 } }; vec3(g(x, n[0], 1), g(y, n[1], n[0]), g(z, n[2], n[0] * n[1])).length() }
    /// near the surface: put right where it rises too steeply
    fn near(&self) -> &[f32] { if !self.raw { return &self.d; } self.near.get_or_init(|| {
        let mut v = self.d.clone(); let [nx, ny, nz] = self.n; let band = Vec4::splat(2.6);
        for z in 0..nz { for y in 0..ny { let i = self.at(0, y, z); let row = &mut v[i..i + nx]; let mut x = 0;
            while x < nx {
                if x > 0 && x + 4 < nx && y > 0 && y + 1 < ny && z > 0 && z + 1 < nz {
                    let j = i + x; let o = Vec4::from_slice(&row[x..]); let far = o.abs().cmpgt(band);
                    if !far.all() { let g = |s: usize| { let l = Vec4::from_slice(&self.d[j - s..]); let h = Vec4::from_slice(&self.d[j + s..]); let a = l.abs().cmple(band); let b = h.abs().cmple(band);
                        let lo = Vec4::select(a, o - l, Vec4::ZERO); let hi = Vec4::select(b, h - o, Vec4::ZERO); Vec4::select(a & b, (lo + hi) * 0.5, lo + hi) };
                        let (a, b, c) = (g(1), g(nx), g(nx * ny)); let rise = Vec4::from_array((a * a + b * b + c * c).to_array().map(f32::sqrt));
                        Vec4::select(far, o, o / rise.clamp(Vec4::ONE, Vec4::splat(4.0))).write_to_slice(&mut row[x..]); }
                    x += 4;
                } else { if !(row[x].abs() > 2.6) { row[x] /= self.rise(x, y, z).clamp(1.0, 4.0); } x += 1; }
            }
        } } v
    }) }
    /// how much of its surface belongs to limbs thinner than two splats of the ordinary finest kind (24 mm): only for those are finer ones needed, the shape of the rest is found by the light itself (shade.wgsl, closer)
    fn slender(&self) -> f32 { let n = self.n; let far = 0.024 / self.cell; let step = (self.d.len() / 400_000).max(1); let (mut all, mut thin) = (0u32, 0u32); for i in (0..self.d.len()).step_by(step) { let d = self.d[i]; if d > 0.0 || d < -0.9 { continue; } let (x, y, z) = (i % n[0], i / n[0] % n[1], i / n[0] / n[1]); let g = self.slope(x, y, z).normalize_or(Vec3::ZERO); if g == Vec3::ZERO { continue; } all += 1; let q = (vec3(x as f32, y as f32, z as f32) - g * far).round(); let out = q.x < 0.0 || q.y < 0.0 || q.z < 0.0 || q.x as usize >= n[0] || q.y as usize >= n[1] || q.z as usize >= n[2]; if out || self.d[self.at(q.x as usize, q.y as usize, q.z as usize)] > 0.0 { thin += 1; } } if all == 0 { 1.0 } else { thin as f32 / all as f32 } }
    /// true distance anywhere; `h`: the next coarser grid
    fn dist(&self, d: f32, h: Option<&Vol>, x: usize, y: usize, z: usize) -> f32 {
        let Some(h) = h.filter(|_| self.raw && d.abs() > self.known) else { return d }; let i = h.at(x >> 1, y >> 1, z >> 1); let sy = h.n[0]; let sz = sy * h.n[1]; let mut s = 0.0;
        for z in 0..=(z & 1) { for y in 0..=(y & 1) { let j = i + z * sz + y * sy; s += h.d[j]; if x & 1 != 0 { s += h.d[j + 1]; } } }
        let v = s / (1 << ((x & 1) + (y & 1) + (z & 1))) as f32 * 2.0; if d < 0.0 { v.min(-self.known) } else { v.max(self.known) }
    }
    /// The same body with cells twice as large, distances true everywhere. What is thinner than the new cells is made a little thicker, or needles would fall apart into dots from afar; colours are the mean of the stone round about, so that fine bands do not flicker
    fn halve(&self) -> Vol {
        let n = self.n.map(|v| (v - 1).div_ceil(2) + 1); let m = self.n; let mut o = Vol { n, lo: self.lo, cell: self.cell * 2.0, d: vec![FAR; n[0] * n[1] * n[2]], look: vec![[0; 4]; n[0] * n[1] * n[2]], wet: vec![0; n[0] * n[1] * n[2]], raw: false, near: Default::default(), known: 0.0 }; let mut side = Vec::with_capacity(o.d.len()); let near = self.near();
        for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] {
            let i = o.at(x, y, z); let p = [(x * 2).min(m[0] - 1), (y * 2).min(m[1] - 1), (z * 2).min(m[2] - 1)]; let j = self.at(p[0], p[1], p[2]); let mut d = near[j]; o.look[i] = self.look[j]; o.wet[i] = self.wet[j];
            if d.abs() <= 3.0 { d -= self.thin(near, p, d);
                let mut s = Vec4::ZERO; let (mut wet, mut k) = (0.0, 0.0); let range = |a: usize| p[a].saturating_sub(1)..=(p[a] + 1).min(m[a] - 1);
                for z in range(2) { for y in range(1) { let row = self.at(0, y, z); let w = (1 << ((z == p[2]) as usize + (y == p[1]) as usize)) as f32;
                    for x in range(0) { let t = row + x; let e = self.d[t]; if e > 0.7 { continue; } let l = self.look[t]; if e < -1.6 && l[3] < 24 { continue; }
                        let w = if x == p[0] { w * 2.0 } else { w }; let v = Vec4::from_array(l.map(|a| a as f32)); s += v * v.with_w(1.0) * w; wet += self.wet[t] as f32 * w; k += w; } } }
                if k > 0.0 { o.look[i] = [(s[0] / k).sqrt() as u8, (s[1] / k).sqrt() as u8, (s[2] / k).sqrt() as u8, (s[3] / k) as u8]; o.wet[i] = (wet / k) as u8; } }
            o.d[i] = if !self.raw { d * 0.5 } else if d.abs() <= self.known { -(d.abs() * 0.5) - 1.0 } else { FAR }; side.push(d < 0.0); } } } // below 0: fixed, and that much + 1
        if self.raw { sweep(n, &mut o.d); for (v, s) in o.d.iter_mut().zip(side) { if s { *v = -*v; } } } o
    }
    /// by how much a thin place is made thicker (cells)
    fn thin(&self, near: &[f32], p: [usize; 3], d: f32) -> f32 { if d <= -1.0 { return 0.0; } let m = self.n; let g = self.slope(p[0], p[1], p[2]).normalize_or_zero(); let q = vec3(p[0] as f32, p[1] as f32, p[2] as f32); let mut deep = -d; for s in [0.5f32, 1.0, 1.6, 2.2] { let r = q - g * (d + s); deep = deep.max(-near[self.at(grid(r.x, m[0]), grid(r.y, m[1]), grid(r.z, m[2]))]); if deep >= 1.0 { return 0.0; } } if deep > 0.0 && deep < 1.0 { (1.0 - deep) * 0.7 } else { 0.0 } }
}
/// distances worked out from the fixed ones near the surface, eight sweeps through the grid
fn sweep(n: [usize; 3], o: &mut [f32]) {
    // One place of padding, so every place has six neighbours. Unmark fixed distances once.
    let [nx, ny, nz] = n; let sy = nx + 2; let sz = sy * (ny + 2); let mut d = vec![FAR; sz * (nz + 2)];
    let chunks = nx.div_ceil(64); let stride = chunks * (ny + 2); let mut free = vec![0u64; stride * (nz + 2)];
    let row = |y, z| 1 + sy * (y + 1) + sz * (z + 1);
    for z in 0..nz { for y in 0..ny { let i = row(y, z); let j = nx * (y + ny * z); for (v, &q) in d[i..i + nx].iter_mut().zip(&o[j..j + nx]) { *v = if q < 0.0 { -q - 1.0 } else { q }; } for x in 0..nx { if o[j + x] >= 0.0 { free[(z + 1) * stride + (y + 1) * chunks + x / 64] |= 1 << (x % 64); } } } }
    // Start at fixed neighbours. Elsewhere all six distances are still FAR.
    let mut due = vec![0u64; free.len()];
    for z in 0..nz { for y in 0..ny { for b in 0..chunks { let i = (z + 1) * stride + (y + 1) * chunks + b; let f = free[i];
        due[i] = !((f << 1) & (f >> 1) & free[i - chunks] & free[i + chunks] & free[i - stride] & free[i + stride]); } } }
    let min = |a, b| if a < b { a } else { b }; let max = |a, b| if a > b { a } else { b };
    for pass in 0..8 { let r = |b: i32, e: usize| (0..e).map(move |i| if pass >> b & 1 == 0 { i } else { e - 1 - i });
        for z in r(2, nz) { for y in r(1, ny) { for block in r(0, chunks) {
            let at = (z + 1) * stride + (y + 1) * chunks + block; let open = free[at]; let mut todo = due[at] & open; if todo == 0 { continue; }
            let start = row(y, z) + block * 64; let mut changed = 0u64;
            while todo != 0 { let x = if pass & 1 == 0 { todo.trailing_zeros() } else { 63 - todo.leading_zeros() }; let bit = 1u64 << x; todo ^= bit;
                let i = start + x as usize; let least = |s| min(d[i - s], d[i + s]);
                let (a, b, c) = (least(1), least(sy), least(sz)); let lo = min(min(a, b), c); if lo + 0.577 >= d[i] { continue; } let hi = max(max(a, b), c); let mid = a + b + c - lo - hi; let mut t = lo + 1.0; if t > mid { t = 0.5 * (lo + mid + (2.0 - (mid - lo) * (mid - lo)).max(0.0).sqrt()); if t > hi { let s = lo + mid + hi; t = (s + (s * s - 3.0 * (lo * lo + mid * mid + hi * hi - 1.0)).max(0.0).sqrt()) / 3.0; } } if t < d[i] { d[i] = t; changed |= bit;
                    todo |= open & if pass & 1 == 0 { bit << 1 } else { bit >> 1 };
                } }
            // Only places next to a change need another try.
            due[at] = if pass & 1 == 0 { changed >> 1 } else { changed << 1 };
            if changed != 0 { for j in [at - chunks, at + chunks, at - stride, at + stride] { due[j] |= changed; }
                if block > 0 { due[at - 1] |= changed << 63; } if block + 1 < chunks { due[at + 1] |= changed >> 63; } }
        } } } }
    for z in 0..nz { for y in 0..ny { let i = row(y, z); let j = nx * (y + ny * z); o[j..j + nx].copy_from_slice(&d[i..i + nx]); } }
}

// ---- how one block of 4 cells each way (5 x 5 x 5 places, the borders shared) is written down
/// words of the distances by their way of writing (none: the big cube's lattice answers; a plane and 4 bits a place; a plane and 8 bits), and of the looks (one for all; two and a mix of 4 bits at every second place; two and a mix at every place; the same with a second mix for clearness and wetness; every second place with two mixes)
const DWORDS: [usize; 3] = [0, 18, 34];
/// no block here
const NONE: u32 = 0xffff;
/// clearness in 5 bits, by the root of what it lacks, so that the steps are finest where the stone is clearest; wetness in 3
fn clear5(v: u8) -> f32 { 31.0 * (1.0 - (1.0 - v as f32 / 255.0).sqrt()) }
fn word(v: [f32; 5]) -> u32 { let q = |x: f32, m: f32| (x.clamp(0.0, m) + 0.5) as u32; q(v[0], 255.0) | q(v[1], 255.0) << 8 | q(v[2], 255.0) << 16 | q(v[3], 31.0) << 24 | q(v[4], 7.0) << 29 }
fn unword(w: u32) -> [f32; 5] { [(w & 255) as f32, (w >> 8 & 255) as f32, (w >> 16 & 255) as f32, (w >> 24 & 31) as f32, (w >> 29) as f32] }
fn nib(v: &[u32], i: usize) -> u32 { v[i >> 3] >> ((i & 7) * 4) & 15 }
type Look = [f32; 5];
/// the two ends of the line on which a cloud of points lies best; only the numbers a..b count
#[inline(always)]
fn line(s: &[Look], a: usize, b: usize, scale: Look) -> (Look, Look) {
    let mut m = [0.0f32; 5]; for v in s { for i in a..b { m[i] += v[i]; } } for v in &mut m { *v /= s.len() as f32; } let mut cov = [[0.0f32; 5]; 5]; for v in s { for i in a..b { let x = (v[i] - m[i]) * scale[i]; for j in a..b { cov[i][j] += x * (v[j] - m[j]) * scale[j]; } } }
    let mut ax = [0.0f32; 5]; for (i, v) in ax.iter_mut().enumerate().take(b).skip(a) { *v = 1.0 + 0.1 * i as f32; } for _ in 0..6 { let mut t = [0.0f32; 5]; for i in a..b { for j in a..b { t[i] += cov[i][j] * ax[j]; } } let l = t.iter().map(|v| v * v).sum::<f32>().sqrt(); if l < 1e-6 { break; } for i in 0..5 { ax[i] = t[i] / l; } }
    let (mut lo, mut hi) = (1e9f32, -1e9f32); for v in s { let mut p = 0.0; for i in a..b { p += (v[i] - m[i]) * scale[i] * ax[i]; } lo = lo.min(p); hi = hi.max(p); } let e = |t: f32| { let mut o = m; for i in a..b { o[i] = m[i] + ax[i] * t / scale[i]; } o }; (e(lo), e(hi))
}
// Nonnegative, rounded to the nearest integer. Just below 0.5, adding 0.5 can round up to 1.
fn quant(v: f32, top: u32) -> u32 { if v < 0.5 { 0 } else { ((v + 0.5) as u32).min(top) } }
fn grid(v: f32, n: usize) -> usize { if n > 1 << 23 { v.round().clamp(0.0, n as f32 - 1.0) as usize } else { quant(v, (n - 1) as u32) as usize } }
/// where between two ends does each place lie: 0 to 15
#[inline(always)]
fn mix16(s: &[Look; 125], e0: Look, e1: Look, a: usize, b: usize, scale: Look) -> [u8; 125] { let mut l = 0.0; for i in a..b { l += ((e1[i] - e0[i]) * scale[i]).powi(2); } std::array::from_fn(|j| { let mut p = 0.0; for i in a..b { p += (s[j][i] - e0[i]) * (e1[i] - e0[i]) * scale[i] * scale[i]; } if l > 0.0 { quant(p / l * 15.0, 15) as u8 } else { 0 } }) }
/// s: looks at the 125 places (colour 0-255, clearness 0-31, wetness 0-7), on: where one can see them. The shortest way of writing that nobody can tell from the truth
fn looks(s: &[Look; 125], on: &[bool; 125], w: &mut Vec<u32>) -> usize {
    let sc = [1.0, 1.0, 1.0, 6.0, 12.0]; let mut list = [0usize; 125]; let mut few = [[0.0; 5]; 125]; let mut n = 0;
    for i in 0..125 { if on[i] { list[n] = i; few[n] = s[i]; n += 1; } } let (list, few, k) = (&list[..n], &few[..n], n as f32);
    // 0 fits, 1 misses clearness or wetness, 2 misses colour.
    fn error(list: &[usize], few: &[Look], f: impl Fn(usize) -> Look) -> usize {
        let k = list.len() as f32; let most = vec4(25.0, 25.0, 42.0, 1.7) * k; let mut e = Vec4::ZERO; let mut wet = 0.0;
        for (&i, t) in list.iter().zip(few) { let v = f(i); let q = (Vec4::from_slice(&v) - Vec4::from_slice(t)).abs(); e += q * q; let d = v[4] - t[4]; wet += d * d;
            let bad = (e.cmpgt(most) | q.cmpgt(vec4(22.0, 22.0, 26.0, 5.0))).bitmask(); if bad & 7 != 0 { return 2; } if bad != 0 || wet > 0.36 * k || d.abs() > 9.0 { return 1; } } 0
    }
    let mut mean = [0.0f32; 5]; for v in few { for a in 0..5 { mean[a] += v[a] / k; } } let v = word(mean); let u = unword(v); if error(list, few, |_| u) == 0 { w.extend([v, 0]); return 0; }
    // colour on its line; clearness and wetness follow the same mix, or have one of their own
    let (a, b) = line(few, 0, 3, sc); let (a, b) = (unword(word(a)), unword(word(b))); let t = mix16(s, a, b, 0, 3, sc); let (mut st, mut sv, mut stt, mut stv) = (0.0f32, [0.0f32; 2], 0.0f32, [0.0f32; 2]); for &i in list { let x = t[i] as f32 / 15.0; st += x; stt += x * x; for q in 0..2 { sv[q] += s[i][3 + q]; stv[q] += x * s[i][3 + q]; } } let det = k * stt - st * st;
    let (mut a1, mut b1) = (a, b); for q in 0..2 { let g = if det > 1e-4 { (k * stv[q] - st * sv[q]) / det } else { 0.0 }; let c = (sv[q] - g * st) / k; a1[3 + q] = c; b1[3 + q] = c + g; } let (a1, b1) = (unword(word(a1)), unword(word(b1)));

    let val = |e0: &Look, e1: &Look, x: f32, y: f32| -> Look { std::array::from_fn(|q| e0[q] + (e1[q] - e0[q]) * if q < 3 { x } else { y }) };
    const HALF: [[u8; 8]; 125] = { let mut h = [[0; 8]; 125]; let mut i = 0; while i < 125 { let mut k = 0; while k < 8 {
        let x = (i % 5 + (k & 1)) & !1; let y = (i / 5 % 5 + (k >> 1 & 1)) & !1; let z = (i / 25 + (k >> 2)) & !1; h[i][k] = (x + 5 * (y + 5 * z)) as u8; k += 1; } i += 1; } h };
    let half = |t: &[u8; 125], i: usize| HALF[i].iter().map(|&j| t[j as usize] as u32).sum::<u32>() as f32 / 120.0; let full = |t: &[u8; 125], i: usize| t[i] as f32 / 15.0;
    let put = |w: &mut Vec<u32>, t: &[u8; 125], half: bool| { let b = w.len(); if half { w.resize(b + 4, 0); for i in 0..27 { let j = (i % 3) * 2 + 5 * ((i / 3 % 3) * 2 + 5 * (i / 9) * 2); w[b + (i >> 3)] |= (t[j] as u32) << ((i & 7) * 4); } } else { for a in t.chunks(8) { let mut v = 0; for (i, &q) in a.iter().enumerate() { v |= (q as u32) << (i * 4); } w.push(v); } } };
    let miss = error(list, few, |i| { let x = half(&t, i); val(&a1, &b1, x, x) }); if miss == 0 { w.extend([word(a1), word(b1)]); put(w, &t, true); return 1; }
    // A second mix cannot mend the colour.
    let colour = miss != 2;
    let full_ok = || error(list, few, |i| { let x = full(&t, i); val(&a1, &b1, x, x) }) == 0;
    if !colour && full_ok() { w.extend([word(a1), word(b1)]); put(w, &t, false); return 2; }
    let (c, d) = line(few, 3, 5, sc); let (mut a2, mut b2) = (a, b); for q in 3..5 { a2[q] = c[q]; b2[q] = d[q]; } let (a2, b2) = (unword(word(a2)), unword(word(b2))); let u = mix16(s, a2, b2, 3, 5, sc);
    if colour && error(list, few, |i| val(&a2, &b2, half(&t, i), half(&u, i))) == 0 { w.extend([word(a2), word(b2)]); put(w, &t, true); put(w, &u, true); return 4; }
    if colour && full_ok() { w.extend([word(a1), word(b1)]); put(w, &t, false); return 2; }
    w.extend([word(a2), word(b2)]); put(w, &t, false); put(w, &u, false); 3
}
fn sbits(v: u32, at: u32, n: u32) -> f32 { ((v << (32 - at - n)) as i32 >> (32 - n)) as f32 }
/// distances (cells) at the 125 places: a plane, and what is left in 4 or 8 bits
fn dists(d: &[f32; 125], w: &mut Vec<u32>) -> usize {
    const P: [Vec3; 125] = { let mut p = [Vec3::ZERO; 125]; let mut i = 0; while i < 125 { p[i] = Vec3::new((i % 5) as f32 - 2.0, (i / 5 % 5) as f32 - 2.0, (i / 25) as f32 - 2.0); i += 1; } p };
    let mut g = Vec4::ZERO; for (p, v) in P.iter().zip(d) { g += p.extend(0.0) * *v / 250.0; } let g = g.truncate(); let g = (g * 256.0).round().clamp(Vec3::splat(-511.0), Vec3::splat(511.0)) / 256.0;
    let mut r = [0.0; 125]; for i in 0..125 { r[i] = d[i] - g.dot(P[i]); }
    // only what lies near the surface must fit well; the rest must not promise more way than there is, nor change sides
    let (mut lo, mut hi) = (1e9f32, -1e9f32); for (i, v) in d.iter().enumerate() { if v.abs() < 2.2 { let r = r[i]; lo = lo.min(r); hi = hi.max(r); } } let plain = lo < hi + 1.0 && d.iter().enumerate().all(|(i, v)| { if v.abs() < 2.2 { return true; } let a = g.dot(P[i]); let q = a + (v - a).clamp(lo, hi); q * v > 0.0 && q.abs() > 1.0 && q.abs() < v.abs() + 0.3 }); if !plain { for &r in &r { lo = lo.min(r); hi = hi.max(r); } }
    let b = (lo * 128.0).floor().clamp(-2048.0, 2047.0); let lo = b / 128.0; let four = (hi - lo) / 15.0 < 0.085; let top = if four { 15.0 } else { 255.0 }; let unit = if four { 0.6 } else { 0.08 }; let s = (((hi - lo).max(0.0) / top / unit).sqrt() * 255.0).ceil().clamp(1.0, 255.0); let step = (s / 255.0).powi(2) * unit;
    let f = |v: f32, m: u32| v as i32 as u32 & m; let at = w.len(); w.extend([f(b, 4095) | f(g.x * 256.0, 1023) << 12 | f(g.y * 256.0, 1023) << 22, f(g.z * 256.0, 1023) | (s as u32) << 10]); w.resize(at + DWORDS[if four { 1 } else { 2 }], 0); let w = &mut w[at..];
    let mut q = [0u32; 128]; for i in 0..125 { q[i] = quant((r[i] - lo) / step, top as u32); }
    if four { for (v, t) in w[2..].iter_mut().zip(q.chunks_exact(8)) { *v = t[0] | t[1] << 4 | t[2] << 8 | t[3] << 12 | t[4] << 16 | t[5] << 20 | t[6] << 24 | t[7] << 28; } 1 }
    else { for (v, t) in w[2..].iter_mut().zip(q.chunks_exact(4)) { *v = t[0] | t[1] << 8 | t[2] << 16 | t[3] << 24; } 2 }
}

/// A body as it lies in the card's buffer. Head: 0-2 big cubes each way, 3 cell (m), 4-6 corner of the grid (m), 7 glow (m), 8 where the corners begin, 9 the index, 10 the data, 11 how many blocks, 12 how many cubes with data.
/// Corners of the big cubes (16 cells each way): distance in cells, middling look round about. Index: 0 = nothing near (only the corners speak), else 1 + the first word of the cube's data. A cube's data: 32 words with one half word for each of its 4 x 4 x 4 blocks (where its words begin, in pairs, 12 bits; how it is written, 4 bits: 5 x distance + look; all ones: no block), 32 words with the distance at the 5 x 5 x 5 corners of the blocks (a byte each, sixths of a cell), then the blocks.
pub struct Body { pub key: u32, pub level: u32, pub hold: Hold, pub words: Vec<u32>, pub lo: Vec3, pub hi: Vec3, pub cell: f32, /// what share of it is thin (Vol::slender)
    pub thin: f32, pub drops: Vec<(Vec3, f32)> }
impl Body {
    /// all levels from `from` on, the finest first; `level`: what c itself is. Empty: there is no surface in it
    pub fn pack(key: u32, c: Cast, level: u32, from: u32) -> Vec<Body> {
        let (mut v, hold, glow, drops) = Vol::of(c); let hi = v.lo + vec3(v.n[0] as f32 - 1.0, v.n[1] as f32 - 1.0, v.n[2] as f32 - 1.0) * v.cell; let thin = v.slender(); let mut o = vec![]; for l in level..LEVELS as u32 { let last = l + 1 == LEVELS as u32; let h = if !last || v.raw { Some(v.halve()) } else { None }; if l >= from { let Some(w) = pack1(&v, h.as_ref(), glow) else { break }; if w.len() * 4 <= MOST || last { o.push(Body { key, level: l, hold, words: w, lo: v.lo, hi, cell: v.cell, thin, drops: drops.clone() }); } } let Some(h) = h else { break }; v = h; } o
    }
    pub fn size(&self) -> usize { self.words.len() * 4 }
    /// for a place in the body's own metres: which big cube, how far into it (cells, 0 to 16), how far outside the grid (cells)
    fn seek(&self, l: Vec3) -> ([usize; 3], Vec3, f32) { let w = &self.words; let nb = [w[0] as usize, w[1] as usize, w[2] as usize]; let q = (l - self.lo) / self.cell; let s = q.clamp(Vec3::ZERO, vec3(nb[0] as f32, nb[1] as f32, nb[2] as f32) * 16.0); let b = [(s.x as usize >> 4).min(nb[0] - 1), (s.y as usize >> 4).min(nb[1] - 1), (s.z as usize >> 4).min(nb[2] - 1)]; (b, s - vec3(b[0] as f32, b[1] as f32, b[2] as f32) * 16.0, (q - s).length()) }
    /// in a big cube with data: the block, how far into it (0 to 4), how it is written, its first word
    fn block(&self, k: usize, f: Vec3) -> ([usize; 3], Vec3, u32, usize) { let w = &self.words; let b = [(f.x as usize >> 2).min(3), (f.y as usize >> 2).min(3), (f.z as usize >> 2).min(3)]; let i = b[0] + 4 * (b[1] + 4 * b[2]); let r = w[k + (i >> 1)] >> ((i & 1) * 16) & 0xffff; (b, f - vec3(b[0] as f32, b[1] as f32, b[2] as f32) * 4.0, r, k + (r & 4095) as usize * 2) }
    /// distance in the body's own metres, as sdCast in shaders/cast.wgsl. Outside its grid never more than the truth
    pub fn dist(&self, l: Vec3) -> f32 {
        let w = &self.words; let (c, f, out) = self.seek(l); let k = w[w[9] as usize + c[0] + w[0] as usize * (c[1] + w[1] as usize * c[2])] as usize; let mut e = [0.0f32; 8]; let mut g = f / 16.0; let mut plane = 0.0;
        if k == 0 { let (ex, ey) = (w[0] as usize + 1, w[1] as usize + 1); for (i, v) in e.iter_mut().enumerate() { *v = f32::from_bits(w[w[8] as usize + 2 * (c[0] + (i & 1) + ex * (c[1] + (i >> 1 & 1) + ey * (c[2] + (i >> 2))))]); } }
        else { let k = w[10] as usize + k - 1; let (b, f, r, at) = self.block(k, f); let how = if r == NONE { 0 } else { (r >> 12) / 5 }; if how == 0 { g = f / 4.0; for (i, v) in e.iter_mut().enumerate() { let j = b[0] + (i & 1) + 5 * (b[1] + (i >> 1 & 1) + 5 * (b[2] + (i >> 2))); *v = sbits(w[k + 32 + (j >> 2)], (j & 3) as u32 * 8, 8) / 6.0; } }
            else { let q = f.floor().min(Vec3::splat(3.0)); g = f - q; let (a, c) = (w[at], w[at + 1]); plane = sbits(a, 0, 12) / 128.0 + vec3(sbits(a, 12, 10), sbits(a, 22, 10), sbits(c, 0, 10)).dot(f - 2.0) / 256.0; let s = (c >> 10 & 255) as f32 / 255.0; let step = s * s * if how == 1 { 0.6 } else { 0.08 }; for (i, v) in e.iter_mut().enumerate() { let j = q.x as usize + (i & 1) + 5 * (q.y as usize + (i >> 1 & 1) + 5 * (q.z as usize + (i >> 2))); *v = step * if how == 1 { nib(&w[at + 2..], j) } else { w[at + 2 + (j >> 2)] >> ((j & 3) * 8) & 255 } as f32; } } }
        let m = |a: f32, b: f32, t: f32| a + (b - a) * t; let mut v = plane + m(m(m(e[0], e[1], g.x), m(e[2], e[3], g.x), g.y), m(m(e[4], e[5], g.x), m(e[6], e[7], g.x), g.y), g.z); if out > 0.0 { v = (out * out + v.max(0.0) * v.max(0.0)).sqrt(); } v * self.cell
    }
    /// colour (linear), clearness, wetness; `foot` = how much of the body one question stands for (m)
    pub fn skin(&self, l: Vec3, foot: f32) -> (Vec3, f32, f32) {
        let w = &self.words; let (c, f0, _) = self.seek(l); let k = w[w[9] as usize + c[0] + w[0] as usize * (c[1] + w[1] as usize * c[2])] as usize; let t = ((foot / self.cell - 4.0) / 6.0).clamp(0.0, 1.0); let mut far = t * t * (3.0 - 2.0 * t); let mut o = [0.0f32; 5]; let mut add = |v: Look, g: f32| for a in 0..5 { o[a] += v[a] * g; };
        let (mut f, mut r, mut at) = (f0, NONE, 0); if k > 0 { let q = self.block(w[10] as usize + k - 1, f0); f = q.1; r = q.2; at = q.3; } if r == NONE { far = 1.0; }
        let wt = |c: [usize; 3], g: Vec3| (0..3).map(|a| if c[a] == 1 { g[a] } else { 1.0 - g[a] }).product::<f32>(); let of = |i: usize| [i & 1, i >> 1 & 1, i >> 2];
        if far > 0.0 { let (ex, ey) = (w[0] as usize + 1, w[1] as usize + 1); for i in 0..8 { let b = of(i); add(unword(w[w[8] as usize + 1 + 2 * (c[0] + b[0] + ex * (c[1] + b[1] + ey * (c[2] + b[2])))]), wt(b, f0 / 16.0) * far); } }
        if far < 1.0 { let how = r >> 12; let at = at + DWORDS[how as usize / 5]; let how = how % 5; let e0 = unword(w[at]); if how == 0 { add(e0, 1.0 - far); } else {
            let e1 = unword(w[at + 1]); let half = how == 1 || how == 4; let (g, side, top) = if half { (f * 0.5, 3, 1.0) } else { (f, 5, 3.0) }; let q = g.floor().min(Vec3::splat(top)); let two = match how { 3 => 16, 4 => 4, _ => 0 }; let (mut x, mut y) = (0.0, 0.0); for i in 0..8 { let b = of(i); let j = q.x as usize + b[0] + side * (q.y as usize + b[1] + side * (q.z as usize + b[2])); let m = wt(b, g - q); x += nib(&w[at + 2..], j) as f32 / 15.0 * m; y += nib(&w[at + 2 + two..], j) as f32 / 15.0 * m; }
            add(std::array::from_fn(|q| e0[q] + (e1[q] - e0[q]) * if q < 3 { x } else { y }), 1.0 - far); } }
        let lin = |v: f32| { let c = v / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }; (vec3(lin(o[0]), lin(o[1]), lin(o[2])), 1.0 - (1.0 - o[3] / 31.0).powi(2), o[4] / 7.0)
    }
}
fn pack1(c: &Vol, h: Option<&Vol>, glow: f32) -> Option<Vec<u32>> {
    let n = c.n; let nm = n.map(|v| (v.max(2) - 1).div_ceil(16)); let e = nm.map(|v| v + 1); let nb = nm.map(|v| v * 4); let cl = |x: usize, y: usize, z: usize| (x.min(n[0] - 1), y.min(n[1] - 1), z.min(n[2] - 1)); let near = c.near(); let dd = |x: usize, y: usize, z: usize| { let (x, y, z) = cl(x, y, z); c.dist(near[c.at(x, y, z)], h, x, y, z) };
    let clear: [f32; 256] = std::array::from_fn(|i| clear5(i as u8)); let wet: [f32; 256] = std::array::from_fn(|i| i as f32 / 255.0 * 7.0);
    let seen = |i: usize| c.d[i] < 0.0 && c.look[i][3] > 24; let corners = HEAD; let index = corners + e[0] * e[1] * e[2] * 2; let data = index + nm[0] * nm[1] * nm[2]; let mut w = vec![0u32; data];
    // which blocks does the surface run through (1), into which can one look (2), where is it so near that a cube wants its lattice (4)? And the middling look round each corner of the big cubes
    let mut need = vec![0u8; nb[0] * nb[1] * nb[2]]; let mut m = vec![([0.0f32; 5], 0.0f32); e[0] * e[1] * e[2]];
    let mut sums = vec![(Vec4::ZERO, 0.0f32, 0.0f32); m.len() + 1 + e[0] * (1 + e[1])];
    for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { let i = c.at(x, y, z); let d = c.d[i]; if d >= 5.0 { continue; } let s = seen(i); let t = near[i].abs(); let bits = (t < 0.6) as u8 | (s as u8) << 1 | (t < 5.0) as u8 * 4; if bits == 0 { continue; }
        let x0 = (x >> 2).min(nb[0] - 1); let y0 = (y >> 2).min(nb[1] - 1); let z0 = (z >> 2).min(nb[2] - 1);
        let mark = |row: &mut [u8]| { row[x0] |= bits; if x & 3 == 0 && x > 0 { row[(x >> 2) - 1] |= bits; } };
        let mut plane = |k: usize| { let row = nb[0] * nb[1] * k; mark(&mut need[row + nb[0] * y0..]); if y & 3 == 0 && y > 0 { mark(&mut need[row + nb[0] * ((y >> 2) - 1)..]); } };
        plane(z0); if z & 3 == 0 && z > 0 { plane((z >> 2) - 1); }
        // Padding takes the zero weights past the last corner.
        if (t > 1.2 && !s) || d > 0.6 { continue; } let l = c.look[i]; let v = vec4(l[0] as f32, l[1] as f32, l[2] as f32, clear[l[3] as usize]); let wet = wet[c.wet[i] as usize]; let g0 = if t < 1.2 { 1.0 } else { 0.05 };
        let f = |p: usize| (p & 15) as f32 / 16.0; let (a, b, c) = (f(x), f(y), f(z)); let base = (x >> 4) + e[0] * ((y >> 4) + e[1] * (z >> 4));
        let mut add = |i: usize, g: f32| { let t = &mut sums[base + i]; t.0 += v * g; t.1 += wet * g; t.2 += g; };
        let mut pair = |i, g: f32| { add(i, g * (1.0 - c)); add(i + e[0] * e[1], g * c); };
        let (l, r) = (g0 * (1.0 - a), g0 * a); pair(0, l * (1.0 - b)); pair(1, r * (1.0 - b)); pair(e[0], l * b); pair(e[0] + 1, r * b);
    } } }
    for (t, (v, wet, k)) in m.iter_mut().zip(sums) { *t = ([v.x, v.y, v.z, v.w, wet], k); }
    if m.iter().all(|t| t.1 <= 0.0) { return None; } for t in &mut m { if t.1 > 0.0 { for a in 0..5 { t.0[a] /= t.1; } t.1 = 1.0; } }
    let mut was = vec![([0.0; 5], 0.0); m.len()]; loop { was.copy_from_slice(&m); let mut open = false; for z in 0..e[2] { for y in 0..e[1] { for x in 0..e[0] { let i = x + e[0] * (y + e[1] * z); if was[i].1 > 0.0 { continue; } let mut s = ([0.0f32; 5], 0.0f32); let mut add = |j: usize| { let q = was[j]; if q.1 > 0.0 { for a in 0..5 { s.0[a] += q.0[a]; } s.1 += 1.0; } }; if x > 0 { add(i - 1); } if x + 1 < e[0] { add(i + 1); } if y > 0 { add(i - e[0]); } if y + 1 < e[1] { add(i + e[0]); } if z > 0 { add(i - e[0] * e[1]); } if z + 1 < e[2] { add(i + e[0] * e[1]); } if s.1 > 0.0 { for a in 0..5 { s.0[a] /= s.1; } m[i] = (s.0, 1.0); } else { open = true; } } } } if !open { break; } }
    for z in 0..e[2] { for y in 0..e[1] { for x in 0..e[0] { let i = x + e[0] * (y + e[1] * z); w[corners + i * 2] = dd(x * 16, y * 16, z * 16).to_bits(); w[corners + i * 2 + 1] = word(m[i].0); } } }
    let (mut count, mut cubes) = (0u32, 0u32); for mz in 0..nm[2] { for my in 0..nm[1] { for mx in 0..nm[0] {
        let id = |b: usize| (mx * 4 + (b & 3)) + nb[0] * ((my * 4 + (b >> 2 & 3)) + nb[1] * (mz * 4 + (b >> 4))); if (0..64).all(|b| need[id(b)] == 0) { continue; }
        cubes += 1; let at = w.len(); w[index + mx + nm[0] * (my + nm[1] * mz)] = (at - data) as u32 + 1; w.resize(at + 64, 0); let mut lat = [0.0f32; 125]; for (j, v) in lat.iter_mut().enumerate() { let d = dd(mx * 16 + j % 5 * 4, my * 16 + j / 5 % 5 * 4, mz * 16 + j / 25 * 4); let q = (d * 6.0).clamp(-127.0, 127.0) as i32; w[at + 32 + (j >> 2)] |= (q as u32 & 255) << ((j & 3) * 8); *v = q as f32 / 6.0; }
        for b in 0..64 { let how = need[id(b)]; let mut r = NONE; if how != 0 {
            let o = [mx * 16 + (b & 3) * 4, my * 16 + (b >> 2 & 3) * 4, mz * 16 + (b >> 4) * 4]; let mut face = how & 1 == 1;
            // near a thin or sharp thing the lattice alone would promise too much way
            if !face && how & 4 == 4 { let c0 = (b & 3) + 5 * ((b >> 2 & 3) + 5 * (b >> 4)); face = (0..27).any(|j| { let q = [j % 3 * 2, j / 3 % 3 * 2, j / 9 * 2]; if q.iter().all(|v| v & 3 == 0) { return false; } let d = dd(o[0] + q[0], o[1] + q[1], o[2] + q[2]); let f = vec3(q[0] as f32, q[1] as f32, q[2] as f32) / 4.0; let mut v = 0.0; for k in 0..8usize { let (x, y, z) = (k & 1, k >> 1 & 1, k >> 2); v += lat[c0 + x + 5 * (y + 5 * z)] * if x == 1 { f.x } else { 1.0 - f.x } * if y == 1 { f.y } else { 1.0 - f.y } * if z == 1 { f.z } else { 1.0 - f.z }; } v.abs() > d.abs() * 1.35 + 0.6 || v * d < 0.0 }); }
            if !face && how & 2 == 0 { w[at + (b >> 1)] |= r << ((b & 1) * 16); continue; }
            let mut d = [0.0; 125]; let mut s = [[0.0f32; 5]; 125]; let mut on = [false; 125]; let mut any = 0;
            for dz in 0..5 { for dy in 0..5 { let (_, y, z) = cl(o[0], o[1] + dy, o[2] + dz); let row = c.at(0, y, z);
                for dx in 0..5 { let j = dx + 5 * (dy + 5 * dz); let x = (o[0] + dx).min(n[0] - 1); let i = row + x; d[j] = c.dist(near[i], h, x, y, z); on[j] = d[j].abs() < 1.3 || seen(i); any += on[j] as usize;
                // the air has no colour of its own: it takes that of the stone it lies on, or the stone would fade towards its surface
                let mut t = i; if c.d[i] > 0.4 && d[j] < 4.0 { let v = c.slope(x, y, z).normalize_or_zero() * (d[j] + 0.4); let r = |a: usize, v: f32, e: usize| grid(a as f32 - v, e); let q = c.at(r(x, v.x, n[0]), r(y, v.y, n[1]), r(z, v.z, n[2])); if c.d[q] < c.d[i] { t = q; } } let l = c.look[t]; s[j] = [l[0] as f32, l[1] as f32, l[2] as f32, clear[l[3] as usize], wet[c.wet[t] as usize]]; } } }
            if any == 0 { on = [true; 125]; } let mut deep = false;
            // deep inside clear stone the big cube's corners may say it well enough
            if !face { let mut worst = 0.0f32; for j in [0usize, 4, 20, 24, 62, 100, 104, 120, 124] { let p = [(b & 3) * 4 + j % 5, (b >> 2 & 3) * 4 + j / 5 % 5, (b >> 4) * 4 + j / 25]; let mut v = [0.0f32; 5]; for k in 0..8usize { let mut g = 1.0; let mut q = [mx, my, mz]; for a in 0..3 { let f = p[a] as f32 / 16.0; let up = k >> a & 1; q[a] += up; g *= if up == 1 { f } else { 1.0 - f }; } let t = m[q[0] + e[0] * (q[1] + e[1] * q[2])].0; for a in 0..5 { v[a] += t[a] * g; } } for a in 0..3 { worst = worst.max((v[a] - s[j][a]).abs() / 16.0); } worst = worst.max((v[3] - s[j][3]).abs() / 2.0); } deep = worst < 1.0; }
            if !deep { let a = w.len() - at; let dh = if face { dists(&d, &mut w) } else { 0 }; let lh = looks(&s, &on, &mut w); count += 1; r = (a / 2) as u32 | ((dh * 5 + lh) as u32) << 12; } }
            w[at + (b >> 1)] |= r << ((b & 1) * 16); } } } }
    for (i, v) in [nm[0] as u32, nm[1] as u32, nm[2] as u32, c.cell.to_bits(), c.lo.x.to_bits(), c.lo.y.to_bits(), c.lo.z.to_bits(), glow.to_bits(), corners as u32, index as u32, data as u32, count, cubes].into_iter().enumerate() { w[i] = v; } Some(w)
}

// ---- where the bodies are kept, and who makes them
/// what was made of one recipe; `asked`: the finest level it was made for; `cell`: its finest cells (m)
struct Kept { level: [Option<Arc<Body>>; LEVELS], asked: u32, cell: f32 }
impl Kept { fn size(&self) -> usize { self.level.iter().flatten().map(|b| b.size()).sum() }
    /// the best there is for this level: itself, or the next coarser, or the next finer
    fn fit(&self, l: u32) -> Option<&Arc<Body>> { self.level[l as usize..].iter().flatten().next().or_else(|| self.level[..l as usize].iter().rev().flatten().next()) } }
#[derive(Default)] struct Shelf { kept: HashMap<u32, Kept>, /// nothing grew from these
    none: HashSet<u32>, /// what lies on the card just now: program and shader measure with the same words
    shown: HashMap<u32, Arc<Body>>, queue: Vec<(Recipe, u32)>, busy: Vec<(u32, u32)>, hands: usize, wanted: HashMap<u32, u32>, told: Vec<String> }
impl Shelf { fn held(&self) -> usize { self.kept.values().map(|b| b.size()).sum() }
    fn settled(&self, key: u32, l: u32) -> bool { self.none.contains(&key) || self.kept.get(&key).is_some_and(|k| k.asked <= l) }
    fn put(&mut self, key: u32, asked: u32, v: Vec<Body>) { if v.is_empty() { self.none.insert(key); return; } let k = self.kept.entry(key).or_insert_with(|| Kept { level: Default::default(), asked, cell: 0.0 }); k.asked = k.asked.min(asked); k.cell = v[0].cell / (1 << v[0].level) as f32; for b in v { let l = b.level as usize; k.level[l] = Some(Arc::new(b)); }
        // what nobody wants just now makes room: first its fine levels, then levels finer than wanted; the coarse ones are kept to the last, so that a body that was seen once stays what it is
        let mut held = self.held(); if held > STORE { let mut v: Vec<u32> = self.kept.keys().copied().collect(); v.sort(); for pass in 0..3 { for k in &v { if held <= STORE * 7 / 8 { break; } let l = match (pass, self.wanted.get(k).copied()) { (0, None) => FIRST, (1, Some(l)) => l, (2, None) => { held -= self.kept.remove(k).unwrap().size(); continue; } _ => continue }; { let q = self.kept.get_mut(k).unwrap(); for i in 0..l { if let Some(b) = q.level[i as usize].take() { held -= b.size(); } } q.asked = q.asked.max(l); } } } } } }
static SHELF: RwLock<Option<Shelf>> = RwLock::new(None);
/// changes whenever something came to the shelf
static TURN: AtomicU64 = AtomicU64::new(1);
fn shelf<T>(f: impl FnOnce(&mut Shelf) -> T) -> T { let r = f(SHELF.write().unwrap().get_or_insert_with(Shelf::default)); TURN.fetch_add(1, SeqCst); r }
fn seen<T: Default>(f: impl FnOnce(&Shelf) -> T) -> T { SHELF.read().unwrap().as_ref().map(f).unwrap_or_default() }
pub fn turn() -> u64 { TURN.load(SeqCst) }
/// the body as it is shown now, else the finest there is
pub fn get(key: u32) -> Option<Arc<Body>> { seen(|s| s.shown.get(&key).or_else(|| s.kept.get(&key)?.fit(0)).cloned()) }
/// the best there is for this level
pub fn fit(key: u32, level: u32) -> Option<Arc<Body>> { seen(|s| s.kept.get(&key)?.fit(level).cloned()) }
/// its finest cells (m), and how many bytes it takes at each level, as far as known (0: not)
pub fn known(key: u32) -> Option<(f32, [usize; LEVELS])> { seen(|s| s.kept.get(&key).map(|k| (k.cell, std::array::from_fn(|i| k.level[i].as_ref().map_or(0, |b| b.size()))))) }
/// from now on the card draws this one
pub fn show(b: &Arc<Body>) { let b = b.clone(); shelf(|s| s.shown.insert(b.key, b)); }
/// it no longer lies on the card
pub fn hide(key: u32) { shelf(|s| s.shown.remove(&key)); }
/// how many bodies are still being made or wait for it
pub fn pending() -> usize { seen(|s| s.queue.len() + s.busy.len()) }
pub fn told() -> Vec<String> { if !seen(|s| !s.told.is_empty()) { return vec![]; } shelf(|s| std::mem::take(&mut s.told)) }
/// seconds spent growing, packing, and how many bodies, all threads together
pub fn spent() -> [f32; 3] { *SPENT.lock().unwrap() }
static SPENT: Mutex<[f32; 3]> = Mutex::new([0.0; 3]);
/// so many threads work beside the game: a third of the processor. Only one of them grows at the finest level at a time (the library itself takes 3 threads for each body, FORMS_THREADS), the others pack: so half is left to the game. Besides, the unpacked grid of a body is large (9 bytes a cell, up to some hundred megabytes)
pub fn hands() -> usize { let n = std::thread::available_parallelism().map_or(4, |n| n.get()); let n = std::env::var("CAST_HANDS").ok().and_then(|v| v.parse().ok()).unwrap_or(n / 3).clamp(1, 6); n }
static GROWING: Mutex<()> = Mutex::new(());
/// this thread gives way to the game, except while it holds the shelf: or the game would have to wait for one that is itself kept waiting
pub fn humble(low: bool) { let _ = low; #[cfg(windows)] { #[link(name = "kernel32")] unsafe extern "system" { fn GetCurrentThread() -> isize; fn SetThreadPriority(h: isize, p: i32) -> i32; } unsafe { SetThreadPriority(GetCurrentThread(), if low { -2 } else { 0 }); } } }
fn make1(r: &Recipe, l: u32) -> Vec<Body> { let (c, a) = { let _one = (l == 0).then(|| GROWING.lock()); let t = std::time::Instant::now(); let c = (r.make)(l); (c, t.elapsed().as_secs_f32()) }; let t = std::time::Instant::now(); let mut say = String::new(); let v = c.map(|(c, had)| { say = format!("{:?} level {had} {:.1} mm", c.n, c.cell * 1000.0); Body::pack(r.key, c, had, l) }).unwrap_or_default(); let b = t.elapsed().as_secs_f32(); if std::env::var("PROF").is_ok() { eprintln!("PROF body {:08x} level {l}: grown {a:.3} packed {b:.3}, {} levels, cell {:.1} mm, came as {say}", r.key, v.len(), v.first().map_or(0.0, |b| b.cell * 1000.0)); } if let Ok(mut s) = SPENT.lock() { s[0] += a; s[1] += b; s[2] += 1.0; } v }
/// These are wanted now, each at least as fine as its level, the most urgent first; what was asked for before and is no longer wanted is not made
pub fn want(v: Vec<(Recipe, u32)>) {
    let go = shelf(|s| { s.wanted = v.iter().map(|r| (r.0.key, r.1)).collect(); let mut had = HashSet::new(); s.queue = v.into_iter().filter(|(r, l)| had.insert(r.key) && !s.settled(r.key, *l) && !s.busy.iter().any(|b| b.0 == r.key && b.1 <= *l)).collect(); let go = hands().min(s.queue.len() + s.hands).saturating_sub(s.hands); s.hands += go; go });
    for _ in 0..go { std::thread::spawn(|| { loop { humble(false); let Some((r, l)) = shelf(|s| { let busy = &s.busy; let Some(i) = s.queue.iter().position(|q| !busy.iter().any(|b| b.0 == q.0.key)) else { s.hands -= 1; return None; }; let r = s.queue.remove(i); s.busy.push((r.0.key, r.1)); Some(r) }) else { return }; humble(true); let v = make1(&r, l); humble(false); shelf(|s| { s.busy.retain(|b| b.0 != r.key); s.put(r.key, l, v); }); } }); }
}
/// the same at once, for pictures and tests: waits until all are made
pub fn make(v: &[Recipe]) { for r in v { if seen(|s| s.settled(r.key, 0)) { continue; } let b = make1(r, 0); shelf(|s| { s.wanted.insert(r.key, 0); s.put(r.key, 0, b); }); } }
/// as fine as a body is made before the place it stands in is shown: cells of about 8 mm. That costs a hundredth of the finest, so that everything stands there in its own shape from the first moment, and only grows sharper as one comes nearer
pub const FIRST: u32 = 2;
/// these must be there now, each at least as fine as its level: made on several threads, waits until all are done. The same recipe may stand in the row more than once
pub fn ensure(v: &[(Recipe, u32)]) -> usize { let mut had = HashSet::new(); let v: Vec<&(Recipe, u32)> = shelf(|s| v.iter().filter(|r| had.insert(r.0.key) && !s.settled(r.0.key, r.1)).collect()); if v.is_empty() { return 0; } let next = std::sync::atomic::AtomicUsize::new(0); let k = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(3).clamp(1, v.len()); let done = Mutex::new(vec![]);
    std::thread::scope(|t| for _ in 0..k { t.spawn(|| loop { let i = next.fetch_add(1, SeqCst); if i >= v.len() { return; } let b = make1(&v[i].0, v[i].1); done.lock().unwrap().push((v[i].0.key, v[i].1, b)); }); }); let n = v.len(); shelf(|s| for (k, l, b) in done.into_inner().unwrap() { s.put(k, l, b); }); n }
/// is there anything of it yet, or known that there is nothing?
pub fn there(key: u32) -> bool { seen(|s| s.none.contains(&key) || s.kept.contains_key(&key)) }
/// a body that comes ready packed (from a job of the lab)
pub fn lay(key: u32, words: Vec<u32>) { let f = |i: usize| f32::from_bits(words[i]); let lo = vec3(f(4), f(5), f(6)); let b = Body { key, level: 0, thin: 1.0, hold: Hold::Hang, lo, hi: lo + vec3(words[0] as f32, words[1] as f32, words[2] as f32) * 16.0 * f(3), cell: f(3), words, drops: vec![] }; shelf(|s| { s.wanted.insert(key, 0); s.put(key, 0, vec![b]); }); }
type Last = (u32, u64, Option<Arc<Body>>);
thread_local! { static LAST: RefCell<Last> = const { RefCell::new((0, 0, None)) }; }
/// distance to a body in the world, for sdf::prim. As long as it is not made, it is not there
pub fn prim(p: &Prim, l: Vec3) -> f32 { let t = turn(); LAST.with(|c| { let mut c = c.borrow_mut(); if c.0 != p.seed || c.1 != t { *c = (p.seed, t, get(p.seed)); } match &c.2 { Some(b) => b.dist(l / p.round) * p.round, None => 1e3 } }) }
/// all bodies of a plan in one row, each as fine as it is seen from `eye`, as the card wants them, and where each begins. The first words stay free: 0 means "not there"
pub fn row(prims: &[Prim], eye: Option<Vec3>) -> (Vec<u32>, HashMap<u32, u32>) { let mut o = vec![0u32; HEAD]; let mut at = HashMap::new(); for (key, _, l) in goals(prims, &[], eye.unwrap_or_default(), if eye.is_some() { 1.0 } else { 0.0 }, |_| None) { if let Some(b) = fit(key, l) { at.insert(key, o.len() as u32); o.extend(&b.words); } } (o, at) }
/// how fine each body of a plan should be seen from here, so that all together find room: key, distance (m), level. `now`: the level it has, which is given up for a coarser one only a little further off. The nearest first
pub fn goals(prims: &[Prim], bodies: &[Recipe], eye: Vec3, sharp: f32, now: impl Fn(u32) -> Option<u32>) -> Vec<(u32, f32, u32)> {
    let mut far: HashMap<u32, (f32, f32)> = HashMap::new(); for p in prims.iter().filter(|p| p.kind == Kind::Cast as u32) { let d = eye.clamp(p.lo, p.hi).distance(eye); let q = far.entry(p.seed).or_insert((1e6, 1e6)); q.0 = q.0.min(d); q.1 = q.1.min(d / p.round); } for r in bodies { far.entry(r.key).or_insert((1e3, 1e3)); }
    let mut v: Vec<(u32, f32, f32, f32, [usize; LEVELS])> = far.into_iter().map(|(k, d)| { let (cell, size) = known(k).unwrap_or((0.0010, [0; LEVELS])); (k, d.0, d.1, cell, size) }).collect(); v.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    let guess = [4 << 20, 1 << 20, 1 << 18, 1 << 16]; let mut k = SHARP * sharp; loop { let mut sum = 0; let o: Vec<_> = v.iter().map(|(key, d, own, cell, size)| { let mut l = level_for(*own, *cell, k); if let Some(n) = now(*key) { if n < l { l = level_for(*own * 0.8, *cell, k).max(n); } } sum += size[l as usize..].iter().copied().find(|s| *s > 0).unwrap_or(guess[l as usize]); (*key, *d, l) }).collect(); if sum <= BUDGET / 10 * 8 || k > 1.0 || k == 0.0 { return o; } k *= 1.2; }
}
/// on the card a prim names its body by the place where it begins
pub fn laid(prims: &[Prim], at: &HashMap<u32, u32>) -> Vec<Prim> { prims.iter().map(|p| { let mut p = *p; if p.kind == Kind::Cast as u32 { p.seed = at.get(&p.seed).copied().unwrap_or(0); } p }).collect() }
#[cfg(test)] mod tests {
    use super::*;
    /// PACKS=1: how long packing takes, stage by stage, over all forms as they are first made; and one number that is the same as long as the packed words are
    #[test] fn packs() { if std::env::var("PACKS").is_err() { return; } let why = forms::base::Why::of(""); let mut t = [0.0f64; 6]; let mut h = 7u32; let mut cells = 0; let mut n = 0; for f in forms::families() { for name in f.1 { let Some((c, at)) = coarser(FIRST, || (f.2)(name, &why, 1)) else { continue }; n += 1; cells += c.d.len(); let q = std::time::Instant::now(); let c2 = c.clone(); t[5] += q.elapsed().as_secs_f64();
            let q = std::time::Instant::now(); let (v, ..) = Vol::of(c2); t[0] += q.elapsed().as_secs_f64(); let q = std::time::Instant::now(); v.slender(); t[1] += q.elapsed().as_secs_f64(); let q = std::time::Instant::now(); let hv = v.halve(); t[2] += q.elapsed().as_secs_f64(); let q = std::time::Instant::now(); pack1(&v, Some(&hv), 0.0); t[3] += q.elapsed().as_secs_f64(); let q = std::time::Instant::now(); let o = Body::pack(1, c, at, FIRST); t[4] += q.elapsed().as_secs_f64(); for b in &o { let mut w = b.words.clone(); w.push(b.thin.to_bits()); w.push(h); h = hash(&w); } } } println!("PACKS {n} forms, {cells} cells, print {h:08x}; ms each: of {:.2}, slender {:.2}, halve {:.2}, pack1 {:.2}, all {:.2}, copy {:.2}", t[0] * 1e3 / n as f64, t[1] * 1e3 / n as f64, t[2] * 1e3 / n as f64, t[3] * 1e3 / n as f64, t[4] * 1e3 / n as f64, t[5] * 1e3 / n as f64); }
    /// however coarse a body is, it is the same body: empty where the fine one leaves empty air, stone where that is stone
    #[test] fn coarse_bodies_are_the_same_body() {
        let why = forms::base::Why::of(""); let jobs: Vec<_> = forms::families().into_iter().flat_map(|f| f.1.iter().map(move |n| (f.2, *n))).collect(); let next = std::sync::atomic::AtomicUsize::new(0); let bad = Mutex::new(vec![]);
        std::thread::scope(|t| for _ in 0..4 { t.spawn(|| while let Some((grow, name)) = jobs.get(next.fetch_add(1, SeqCst)) {
            let grow = |l: u32| coarser(l, || grow(name, &why, 1)); let Some((c, _)) = grow(0) else { continue }; let fine = Body::pack(1, c, 0, 0); let Some(fine) = fine.first() else { continue };
            for l in 1..LEVELS as u32 { let Some((c, at)) = grow(l) else { continue }; for b in Body::pack(1, c, at, l).iter().filter(|b| b.level == l) {
                let mut r = crate::plan::Rng::new(&[l, 5]); let (mut air, mut veil, mut stone, mut lost) = (0, 0, 0, 0); for _ in 0..6000 { let p = b.lo + (b.hi - b.lo) * vec3(r.f(), r.f(), r.f()); let d = fine.dist(p); let e = b.dist(p); if d > b.cell * 5.0 { air += 1; if e < d * 0.4 { veil += 1; } } else if d < -b.cell { stone += 1; if e > b.cell { lost += 1; } } }
                if air > 50 && veil * 8 > air { bad.lock().unwrap().push(format!("{name}, level {l}: stone in {veil} of {air} empty places")); } if stone > 50 && lost * 2 > stone { bad.lock().unwrap().push(format!("{name}, level {l}: nothing in {lost} of {stone} places of stone")); } } } }); });
        let bad = bad.into_inner().unwrap(); assert!(bad.is_empty(), "{bad:#?}");
    }
}
