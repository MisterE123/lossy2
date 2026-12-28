//! Where mist lies in a cave. It hangs where damp air is cooled: over water that comes in colder than the rock, where a stream falls and drags the air along, and sometimes under a hole to the day. Whether a place has any goes by a slow noise of place and seed (the air of one reach is damp, that of the next is not); most have none.
//! What comes out is a map of cells of one metre round the walker, which the light pass reads (shade.wgsl, `mistAt`).
use crate::plan::*;
use crate::sdf::gn;
/// The map. `cells`: two layers (a stream over a lake), row by row along x. Bits 0-13: how high the water stands over `base` (5 mm), 14-19: how much mist (0..63), 20-23: how high it reaches (0.2 m, from 0.2), 24-27 and 28-31: how the air goes along x and z (0.04 m/s, from -0.28)
#[derive(Clone, Default)] pub struct Mist { pub cells: Vec<u32>, pub lo: Vec3, pub nx: u32, pub nz: u32, /// 2 if anything lies in the second layer, else 1
    pub layers: u32 }
/// what lies over one cell at one height
#[derive(Clone, Copy, Default)] struct Bit { w: f32, y: f32, run: f32, cold: f32 }
impl Mist { /// between which heights there is mist within sight of the eye, the flood having risen so far: the light pass lays its steps there (`airy` in shade.wgsl). One answer for the whole picture: asked for each line of sight, it jumped from cell to cell
    pub fn band(&self, eye: Vec3, rise: f32) -> Option<(f32, f32)> { let (nx, nz) = (self.nx as i32, self.nz as i32); let c = |v: f32, n: i32| (v.floor() as i32).clamp(0, n); let (x0, x1, z0, z1) = (c(eye.x - self.lo.x - SIGHT, nx), c(eye.x - self.lo.x + SIGHT, nx), c(eye.z - self.lo.z - SIGHT, nz), c(eye.z - self.lo.z + SIGHT, nz)); let mut o: Option<(f32, f32)> = None;
        for l in 0..self.layers as i32 { for z in z0..z1 { for e in &self.cells[(x0 + nx * (z + nz * l)) as usize..(x1.max(x0) + nx * (z + nz * l)) as usize] { if *e == 0 { continue; } let y = self.lo.y + rise + (e & 0x3fff) as f32 * 0.005; let (a, b) = (y - 0.9, y + ((e >> 20 & 15) as f32 * 0.2 + 0.2) * (1.0 + 0.35 * rise) * 2.1); if a > eye.y + SIGHT || b < eye.y - SIGHT { continue; } o = Some(o.map_or((a, b), |q| (q.0.min(a), q.1.max(b)))); } } } o } }
/// farther than this no mist is looked for (m; 26 in shade.wgsl)
const SIGHT: f32 = 27.0;
const FAR: i32 = 3;
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// a development tool: MIST=0 none at all, up to 1: everywhere over water so much
fn forced() -> Option<f32> { static ALL: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new(); *ALL.get_or_init(|| std::env::var("MIST").ok().and_then(|v| v.parse().ok())) }
/// how damp the air is here: 0 for most places
fn damp(seed: u32, p: Vec3, more: f32) -> f32 { if let Some(v) = forced() { return v; } let o = (seed % 991) as f32 * 1.71 + 0.37; let n = 2.6 * gn(vec3(p.x / 90.0, p.y / 60.0 + o, p.z / 90.0)) + 0.9 * gn(vec3(p.x / 31.0 + o, p.y / 25.0, p.z / 31.0)); smooth(0.15, 1.35, n + more) }
/// the mist of a plan, `None` where there is none
pub fn lay(p: &Plan, a: &Aabb, seed: u32) -> Option<Mist> { if forced() == Some(0.0) { return None; } let t0 = std::time::Instant::now();
    let lo = a.lo.floor(); let (nx, nz) = ((a.hi.x - lo.x).ceil() as i32, (a.hi.z - lo.z).ceil() as i32); let base = lo.y - 1.0; let top = (a.hi.y - base).min(80.0);
    // how much of each square metre is open water, and how high it stands
    let mut open: Vec<[Bit; 2]> = vec![Default::default(); (nx * nz) as usize];
    let add = |v: &mut [Bit], b: Bit| { for q in v.iter_mut() { if q.w == 0.0 || (q.y / q.w - b.y / b.w).abs() < 1.5 { q.w += b.w; q.y += b.y; q.run += b.run; q.cold += b.cold; return; } } };
    for w in &p.waters { let m = w.mask; if m[3] & HIGH != 0 { continue; } let run = if m[3] & 0xffff > 0 { 1.0 } else { 0.0 }; let cold = if w.tint.z > w.tint.y { 1.0 } else { 0.0 };
        if m[0] == 0 { for z in (w.lo.z - lo.z).max(0.0) as i32..((w.hi.z - lo.z).ceil() as i32).min(nz) { for x in (w.lo.x - lo.x).max(0.0) as i32..((w.hi.x - lo.x).ceil() as i32).min(nx) { add(&mut open[(x + nx * z) as usize], Bit { w: 1.0, y: w.level, run, cold }); } } continue; }
        for j in 0..m[2] { let z = (w.lo.z + (j as f32 + 0.5) * WET - lo.z).floor() as i32; if z < 0 || z >= nz { continue; } for i in 0..m[1] { let c = p.marks[(m[0] - 1 + i + m[1] * j) as usize]; if c >> 24 & 3 != 3 { continue; } let x = (w.lo.x + (i as f32 + 0.5) * WET - lo.x).floor() as i32; if x < 0 || x >= nx { continue; } let y = w.level + ((c & 0xffff) as f32 - 32768.0) * 0.001; add(&mut open[(x + nx * z) as usize], Bit { w: 0.0625, y: y * 0.0625, run: run * 0.0625, cold: cold * 0.0625 }); } } }
    // it spreads over the banks, and a puddle has none
    let mut near: Vec<[Bit; 2]> = vec![Default::default(); open.len()]; let k: Vec<f32> = (0..=FAR).map(|i| (-(i * i) as f32 / 4.0).exp()).collect(); let all: f32 = (-FAR..=FAR).map(|i| k[i.unsigned_abs() as usize]).sum();
    for z in 0..nz { for x in 0..nx { for b in open[(x + nx * z) as usize].iter().filter(|b| b.w > 0.0) { for dz in -FAR..=FAR { for dx in -FAR..=FAR { let (i, j) = (x + dx, z + dz); if i < 0 || j < 0 || i >= nx || j >= nz { continue; } let g = k[dx.unsigned_abs() as usize] * k[dz.unsigned_abs() as usize] / (all * all); add(&mut near[(i + nx * j) as usize], Bit { w: b.w * g, y: b.y * g, run: b.run * g, cold: b.cold * g }); } } } } }
    let days: Vec<(Vec3, f32)> = p.lights.iter().filter(|l| l.kind == 1 && l.dir.y < -0.9 && l.color.y > 90.0).map(|l| { /* caverns_new.rs: the light of a hole to the day hangs 1.4 m under it and reaches 5 m farther than to the floor */ (vec3(l.pos.x, l.pos.y + 6.4 - l.reach, l.pos.z), l.radius) }).collect(); let falls: Vec<&Sound> = p.sounds.iter().filter(|s| s.kind == "waterfall").collect();
    let mut cells = vec![0u32; open.len() * 2]; let mut any = false; let n = open.len();
    let mut put = |at: usize, y: f32, much: f32, high: f32, v: Vec2| { let y = y - base; if much < 0.016 || y < 0.0 || y > top { return; } let c = (y / 0.005) as u32 & 0x3fff | ((much * 63.0).round().min(63.0) as u32) << 14 | ((high / 0.2 - 1.0).round().clamp(0.0, 15.0) as u32) << 20 | ((v.x / 0.04).round().clamp(-7.0, 7.0) as i32 + 7) as u32 * (1 << 24) | ((v.y / 0.04).round().clamp(-7.0, 7.0) as i32 + 7) as u32 * (1 << 28); let l = if cells[at] == 0 { at } else if (cells[at] >> 14 & 63) as f32 >= much * 63.0 && cells[at + n] == 0 { at + n } else if cells[at + n] == 0 { cells[at + n] = cells[at]; at } else { return }; cells[l] = c; any = true; };
    for z in 0..nz { for x in 0..nx { let at = (x + nx * z) as usize; let (px, pz) = (lo.x + x as f32 + 0.5, lo.z + z as f32 + 0.5);
        for b in near[at].iter().filter(|b| b.w > 0.03) { let y = b.y / b.w; let run = b.run / b.w; let q = vec3(px, y, pz);
            // which way the water falls: the air goes with it, far more slowly
            let there = |i: i32, j: i32| if i < 0 || j < 0 || i >= nx || j >= nz { y } else { near[(i + nx * j) as usize].iter().filter(|c| c.w > 0.01).map(|c| c.y / c.w).find(|v| (v - y).abs() < 1.5).unwrap_or(y) }; let down = vec2(there(x - 1, z) - there(x + 1, z), there(x, z - 1) - there(x, z + 1)) * 0.5; let steep = down.length();
            let day = days.iter().map(|d| if (d.0.y - y).abs() < 12.0 { smooth(28.0, 8.0, vec2(d.0.x - px, d.0.z - pz).length()) } else { 0.0 }).fold(0.0f32, f32::max); let much = damp(seed, q, 0.30 * run + 0.5 * day + 0.5 * smooth(0.10, 0.5, steep)) * smooth(0.07, 0.36, b.w); let tall = 0.5 + 0.22 * gn(q / 6.0 + 3.3) * 1.5 + 0.5 * smooth(0.10, 0.6, steep) + 0.3 * day; let cold = b.cold / b.w; /* it lies in banks, thin or gone between them */ let bank = gn(vec3(q.x * 0.31, y * 0.3 + 1.9, q.z * 0.31)); let (much, tall) = (much * smooth(-0.62, 0.30, bank), tall * (1.0 + 0.7 * bank)); /* a draught of its own where the water stands */ let own = vec2(gn(q / 14.0 + 7.7), gn(q / 14.0 + 31.1)) * 0.09;
            put(at, y, much, tall * (1.0 - 0.45 * cold), own + down / (steep + 0.01) * 0.16 * run * smooth(0.0, 0.02, steep)); } 
        // spray hangs where a fall comes down, always: a trickle makes next to none
        for f in &falls { let r = vec2(f.pos.x - px, f.pos.z - pz); let d = r.length(); if d < 4.5 { let big = smooth(0.30, 0.95, f.gain); put(at, f.pos.y - 1.0, 0.85 * smooth(1.6 + 2.9 * big, 0.6, d) * (0.05 + 0.90 * big), 0.5 + 1.1 * big, -r / d.max(0.5) * 0.2); } }
        // cold air that sinks in from outside: a haze as high as a room, thin
        for d in &days { let r = vec2(d.0.x - px, d.0.z - pz); let s = r.length(); let wide = 5.0 + 2.0 * d.1; if s < wide { put(at, d.0.y, 0.22 * smooth(wide, wide * 0.3, s) * damp(seed ^ 0x5a1, d.0, 0.7), 3.2, -r / s.max(0.5) * 0.06); } } } }
    if std::env::var("PROF").is_ok() { eprintln!("PROF mist: {} cells of {}, {} falls, {} holes to the day, {:.1?}", cells.iter().filter(|c| **c != 0).count(), n, falls.len(), days.len(), t0.elapsed()); }
    let layers = if cells[n..].iter().any(|c| *c != 0) { 2 } else { 1 }; if layers == 1 { cells.truncate(n); }
    any.then_some(Mist { layers, cells, lo: vec3(lo.x, base, lo.z), nx: nx as u32, nz: nz as u32 })
}
