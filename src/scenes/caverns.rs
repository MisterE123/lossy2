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
const ROPE: u32 = 11; const IRON: u32 = 12; const WAX: u32 = 13; const WOOD: u32 = 14; const CHALK: u32 = 15; const SOOT: u32 = 16; const FALL: u32 = 17; const CRYSTAL: u32 = 18; const BOOTS: u32 = 19; const RUBBLE: u32 = 20; const WORN: u32 = 21; const ARROW: u32 = 22; const FOSSIL: u32 = 23; const GYPR: u32 = 24; const MARB: u32 = 25; const LAVA: u32 = 26; const ICE: u32 = 27; const GLOW: u32 = 28;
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
fn macro_of(q: &Prim, p: Vec3) -> f32 { match q.mat { WORN if q.par.y == 0.5 => { let k = (((p.y - q.par.w).abs() - 0.10) / 0.7).clamp(0.0, 1.0); 1.2 * rock(p) * k * k * (3.0 - 2.0 * k) } LIME | SKIN | SHAFT | FOSSIL | GYPR | MARB => rock(p), LAVA | ICE if q.par.y < 0.5 => (1.0 - 0.7 * q.par.w.clamp(0.0, 1.0)) * rock(p), _ => 0.0 } }

/// bodies near a place, for casting rays at
struct Field { ps: Vec<Prim> }
impl Field {
    fn d(&self, w: Vec3) -> f32 { let mut d = -50.0f32; let mut m: Option<&Prim> = None; let mut based = false; for grown in [false, true] { if grown { if let (true, Some(q)) = (d.abs() < 0.5, m) { d += macro_of(q, w); based = true; } } for p in &self.ps { if (p.layer >= L_FILL) != grown || w.cmplt(p.lo - 1.5).any() || w.cmpgt(p.hi + 1.5).any() { continue; } let e = crate::sdf::prim(p, w); match p.op { 0 => { if e < d { m = Some(p); based = false; } d = crate::sdf::smin(d, e, p.blend); } 1 => { if -e > d { m = Some(p); based = false; } d = -crate::sdf::smin(-d, e, p.blend); } _ => if e < 0.0 { m = Some(p); } } } } match m { Some(q) if d.abs() < 0.5 && !based => d + macro_of(q, w), _ => d } }
    fn cast(&self, o: Vec3, dir: Vec3, max: f32) -> Option<Vec3> { let mut t = 0.0; for _ in 0..140 { let p = o + dir * t; let d = self.d(p); if d < 0.004 { return if t > 0.01 { Some(p) } else { None }; } t += (d * 0.75).clamp(0.004, 0.8); if t > max { return None; } } None }
    fn n(&self, p: Vec3) -> Vec3 { let e = 0.06; vec3(self.d(p + Vec3::X * e) - self.d(p - Vec3::X * e), self.d(p + Vec3::Y * e) - self.d(p - Vec3::Y * e), self.d(p + Vec3::Z * e) - self.d(p - Vec3::Z * e)).normalize_or(Vec3::Y) }
    fn floor(&self, p: Vec3) -> Option<Vec3> { self.cast(p, Vec3::NEG_Y, 30.0) } fn roof(&self, p: Vec3) -> Option<Vec3> { self.cast(p, Vec3::Y, 40.0) }
}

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

include!("caverns_make.rs");

fn tile(seed: u32, i: i32, j: i32) -> Arc<Tile> { static C: OnceLock<Mutex<HashMap<(u32, i32, i32), Arc<Tile>>>> = OnceLock::new(); let c = C.get_or_init(Default::default); if let Some(t) = c.lock().unwrap().get(&(seed, i, j)) { return t.clone(); } let t = Arc::new(make_tile(seed, i, j)); let mut c = c.lock().unwrap(); if c.len() > 400 { c.clear(); } c.insert((seed, i, j), t.clone()); t }
fn feats(seed: u32, a: &Aabb) -> Vec<Arc<Feat>> { let f = |v: f32| (v / TILE).floor() as i32; let mut o: Vec<Arc<Feat>> = vec![]; for j in f(a.lo.z)..=f(a.hi.z) { for i in f(a.lo.x)..=f(a.hi.x) { for q in tile(seed, i, j).iter() { if a.hits(q.lo, q.hi) && !o.iter().any(|x| x.key == q.key) { o.push(q.clone()); } } } } o.sort_by_key(|x| x.key); o }
fn field(seed: u32, lo: Vec3, hi: Vec3) -> Field { let a = Aabb { lo, hi }; let mut p = Plan::default(); for f in feats(seed, &a) { p.prims.extend(f.body.prims.iter().cloned()); } p.lights.clear(); p.finish(&a); Field { ps: p.prims } }

include!("caverns_dress.rs");

impl Scene for Caverns {
    fn id(&self) -> &'static str { "caverns" } fn title(&self) -> &'static str { "The Caverns" } fn shader(&self) -> &'static str { "caverns.wgsl" }
    fn env(&self) -> Env { Env { ambient: 0.0006, fog: vec3(0.95, 0.97, 1.0), fog_density: 0.0025, torch: vec3(1.0, 0.94, 0.85), torch_power: 16.0, ..Env::default() } }
    fn spawn(&self, seed: u32) -> (Vec3, f32) { let v = self.views(seed); (v[0].1, v[0].2) }
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan) {
        for f in feats(seed, a) { out.prims.extend(f.body.prims.iter().filter(|p| a.hits(p.lo, p.hi)).cloned()); let d = dressed(seed, &f); out.prims.extend(d.prims.iter().filter(|p| a.hits(p.lo, p.hi)).cloned()); out.waters.extend(d.waters.iter().cloned()); out.alive.extend(d.alive.iter().cloned()); out.tufts.extend(d.tufts.iter().cloned()); let has = |p: Vec3| a.grow(1.0).has(p); out.sounds.extend(d.sounds.iter().filter(|s| has(s.pos)).cloned()); out.notes.extend(d.notes.iter().filter(|s| has(s.pos)).cloned()); }
        for f in feats(seed, &a.grow(45.0)) { out.lights.extend(f.body.lights.iter().cloned()); }
    }
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { find_views(seed) }
}

#[cfg(test)] mod tests { use super::*;
    /// shader and program must agree on the broad shape of the rock, or things set on it float
    #[test] fn mirror() { let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let n = 640usize; let mut r = Rng::new(&[5]); let ps: Vec<Vec4> = (0..n).map(|_| vec4(r.range(-700.0, 700.0), r.range(-15.0, 45.0), r.range(-700.0, 700.0), 0.0)).collect();
        let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var h: Hit; h.mat = 1u; let m = scene_macro(p, h); let q = lay(p) + fault(p).x + 4.0 * gn(vec3f(p.x * 0.007, 0.0, p.z * 0.007) + 3.5) + 0.1 * gn(p * 0.17); to[g.x] = vec4f(m, q, f32(bedAt(q).rock), fault(p).y); }";
        let pl = g.compute(&src, "tm").unwrap(); let u = wgpu::BufferUsages::STORAGE; let (a, b) = (g.buf(&ps, u), g.zeros(n as u64 * 16, u)); let bg = g.bind(&pl.get_bind_group_layout(1), &[&a, &b]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); c.set_pipeline(&pl); c.set_bind_group(1, &bg, &[]); c.dispatch_workgroups(n as u32 / 64, 1, 1); } g.queue.submit([e.finish()]);
        let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&b)).to_vec(); let (mut bad, mut worst) = (0, 0f32); let mut kinds = [0; 14]; for (p, o) in ps.iter().zip(&o) { let p = p.truncate(); let m = rock(p); let b = strata::strata(p); kinds[b.rock as usize] += 1; worst = worst.max((m - o.x).abs()); if (m - o.x).abs() > 0.004 { bad += 1; if bad < 6 { println!("{p} rust {m} {} {} shader {o}", strata::height(p), b.rock); } } } println!("{bad} of {n} differ, worst {worst}; rocks {kinds:?}"); assert!(bad < 4); }
    /// what is really there where a picture shows a hole: distances along a fan of rays. POS=x,y,z YAW= PITCH=
    #[test] fn peek() { let g = |k: &str| std::env::var(k).ok(); let Some(p) = g("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let a = Aabb::around(eye, vec3(16.0, 16.0, 16.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let fl = Field { ps: pl.prims };
        for j in 0..22 { let mut s = String::new(); for i in 0..32 { let d = (f + r * ((i as f32 + 0.5) / 32.0 * 2.0 - 1.0) * 1.068 + u * (1.0 - (j as f32 + 0.5) / 22.0 * 2.0) * 0.601).normalize(); s += &match fl.cast(eye, d, 15.0) { Some(h) => { let (_, m) = crate::sdf::map(&fl.ps, true, h - d * -0.02); format!("{:4.1}{:<2}", h.distance(eye), m) } None => "   -  ".into() }; } println!("{s}"); } }
    /// the same fan, asked of the shader: is there a number that is none, or a cliff, in the fine relief? (as living rock)
    #[test] fn pry() { let g0 = |k: &str| std::env::var(k).ok(); let Some(p) = g0("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g0(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let a = Aabb::around(eye, vec3(12.0, 12.0, 12.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let fl = Field { ps: pl.prims };
        let (w, h) = (64, 44); let mut ps: Vec<Vec4> = vec![]; let mut ns: Vec<Vec4> = vec![]; for j in 0..h { for i in 0..w { let d = (f + r * ((i as f32 + 0.5) / w as f32 * 2.0 - 1.0) * 1.068 + u * (1.0 - (j as f32 + 0.5) / h as f32 * 2.0) * 0.601).normalize(); let q = fl.cast(eye, d, 11.0).unwrap_or(eye); ps.push(q.extend(0.0)); ns.push(fl.n(q).extend(0.0)); } }
        let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> tn: array<vec4f>; @group(1) @binding(2) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var h: Hit; h.mat = 1u; h.dim = vec3f(1.0); let n = tn[g.x].xyz; let m = scene_micro(p, n, h); let c = scene_material(p, n, n, h, Ctx(0.0, 0.0, 1.0, 0.0)); to[g.x] = vec4f(m, c.albedo.x, scene_macro(p, h), f32(LYB.rock)); }";
        let pl = g.compute(&src, "tm").unwrap(); let us = wgpu::BufferUsages::STORAGE; let (a, b, c) = (g.buf(&ps, us), g.buf(&ns, us), g.zeros(ps.len() as u64 * 16, us)); let bg = g.bind(&pl.get_bind_group_layout(1), &[&a, &b, &c]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut k = e.begin_compute_pass(&Default::default()); k.set_pipeline(&pl); k.set_bind_group(1, &bg, &[]); k.dispatch_workgroups(ps.len() as u32 / 64, 1, 1); } g.queue.submit([e.finish()]); let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&c)).to_vec();
        for j in 0..h { let mut s = String::new(); for i in 0..w { let v = o[j * w + i]; let dm = rock(ps[j * w + i].truncate()) - v.z; s.push(if v.is_nan() { 'N' } else if dm.abs() > 0.01 { '!' } else { let k = ((v.x + 0.03) * 150.0).clamp(0.0, 9.0) as u8; (b'0' + k) as char }); } println!("{s}"); } }
    /// and the whole field, as the shader sees it: how fast it changes at the surface ('!' it jumps, '?' it is not where the program thinks)
    #[test] fn pull() { let g0 = |k: &str| std::env::var(k).ok(); let Some(p) = g0("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let eye = vec3(q[0], q[1], q[2]); let n = |k: &str| g0(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); let (y, t) = (n("YAW"), n("PITCH")); let f = vec3(-y.sin() * t.cos(), t.sin(), -y.cos() * t.cos()); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let a = Aabb::around(eye, vec3(12.0, 12.0, 12.0)); let mut pl = Plan::default(); Caverns.plan(7, &a, &mut pl); pl.finish(&a); let gr = crate::grid::Grid::build(&pl.prims, &a); let fl = Field { ps: pl.prims };
        let (w, h) = (64, 44); let mut ps: Vec<Vec4> = vec![]; for j in 0..h { for i in 0..w { let d = (f + r * ((i as f32 + 0.5) / w as f32 * 2.0 - 1.0) * 1.068 + u * (1.0 - (j as f32 + 0.5) / h as f32 * 2.0) * 0.601).normalize(); ps.push(fl.cast(eye, d, 11.0).unwrap_or(eye).extend(0.0)); } }
        let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None); let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + "\n@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>; @group(1) @binding(1) var<storage, read_write> to: array<vec4f>;\n@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) { let p = tp[g.x].xyz; var o = vec4f(0.0); var d0 = 0.0; for (var i = 0; i < 7; i++) { var q = p; if (i > 0) { q[(i - 1) / 2] += select(-0.005, 0.005, (i & 1) == 0); } let k = map(q); if (i == 0) { d0 = k.d; o.x = k.d; o.z = f32(k.mat); } else { o.y = max(o.y, abs(k.d - d0) / 0.005); } } to[g.x] = o; }";
        let pi = g.compute(&src, "tm").unwrap(); let us = wgpu::BufferUsages::STORAGE; #[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct F { a: [i32; 4], b: [u32; 4], c: [u32; 4], d: [f32; 4], e: [u32; 4] } let fb = g.buf(&[F { a: [gr.org[0], gr.org[1], gr.org[2], 0], b: [gr.dim[0], gr.dim[1], gr.dim[2], 1], c: [fl.ps.len() as u32, 0, 0, 0], d: [0.0; 4], e: [0; 4] }], wgpu::BufferUsages::UNIFORM); let (pb, cb, ib) = (g.buf(&fl.ps, us), g.buf(&gr.cells, us), g.buf(&gr.idx, us)); let (a, c) = (g.buf(&ps, us), g.zeros(ps.len() as u64 * 16, us)); let b0 = g.bind(&pi.get_bind_group_layout(0), &[&fb, &pb, &cb, &ib]); let bg = g.bind(&pi.get_bind_group_layout(1), &[&a, &c]); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut k = e.begin_compute_pass(&Default::default()); k.set_pipeline(&pi); k.set_bind_group(0, &b0, &[]); k.set_bind_group(1, &bg, &[]); k.dispatch_workgroups(ps.len() as u32 / 64, 1, 1); } g.queue.submit([e.finish()]); let o: Vec<Vec4> = bytemuck::cast_slice(&g.read(&c)).to_vec();
        for j in 0..h { let mut s = String::new(); for i in 0..w { let v = o[j * w + i]; s.push(if v.is_nan() { 'N' } else if v.x.abs() > 0.03 { '?' } else if v.y > 3.0 { '!' } else { (b'0' + (v.y * 3.0).min(9.0) as u8) as char }); } s += "   "; for i in (0..w).step_by(4) { s += &format!("{} ", o[j * w + i].z); } println!("{s}"); } }
    /// how steep the broad shape is: over about 0.6 the splats tear
    #[test] fn slope() { let mut r = Rng::new(&[6]); let mut v: Vec<f32> = (0..200_000).map(|_| { let p = vec3(r.range(-700.0, 700.0), r.range(-15.0, 45.0), r.range(-700.0, 700.0)); let e = 0.004; vec3(rock(p + Vec3::X * e) - rock(p), rock(p + Vec3::Y * e) - rock(p), rock(p + Vec3::Z * e) - rock(p)).length() / e }).collect(); v.sort_by(f32::total_cmp); println!("slope median {:.2} 90% {:.2} 99% {:.2} 99.9% {:.2} worst {:.2}", v[100_000], v[180_000], v[198_000], v[199_800], v[199_999]); }
    #[test] fn count() { let a = Aabb::around(vec3(0.0, 14.0, 0.0), vec3(90.0, 45.0, 90.0)); let p = crate::trace::plan(&Caverns, 7, &a); let mut m = [0; 32]; for q in &p.prims { m[q.mat as usize] += 1; } println!("kinds {m:?}"); }
    /// how long a piece of country takes to lay out
    #[test] fn time() { let t = std::time::Instant::now(); for i in 0..6 { make_tile(7, i * 3, 40); } println!("tile {:?}", t.elapsed() / 6); let t = std::time::Instant::now(); let a = Aabb::around(vec3(900.0, 14.0, 900.0), vec3(40.0, 30.0, 40.0)); let fs = feats(9, &a); println!("tiles {:?}", t.elapsed()); let t = std::time::Instant::now(); for f in &fs { dressed(9, f); } println!("dress {} in {:?}", fs.len(), t.elapsed()); let s = std::time::Instant::now(); sites(5, 23.0, &Aabb::around(Vec3::ZERO, Vec3::splat(400.0))); println!("sites {:?}", s.elapsed()); }
    /// walk down the middle of every way near four far-apart places: headroom, width, steps; and count solids by kind in the fullest cells
    #[test] fn walk() { for (seed, x, z) in [(7, 0.0, 0.0), (7, 520.0, -700.0), (3, 0.0, 0.0), (11, -900.0, 300.0)] { let c = vec3(x, 14.0, z); let a = Aabb::around(c, vec3(70.0, 45.0, 70.0)); let p = crate::trace::plan(&Caverns, seed, &a); let fl = Field { ps: p.prims.clone() };
        let (mut ways, mut bad, mut low, mut minh) = (0, vec![], 0, 9f32); for f in feats(seed, &a) { let What::E(e) = &f.what else { continue }; if !a.grow(-3.0).has(e.a.p) || !a.grow(-3.0).has(e.b.p) { continue; } ways += 1; let n = (e.len() / 0.3) as i32; let mut last: Option<(Vec3, f32)> = None; for i in 0..=n { let (q, w) = e.at(i as f32 / n as f32); let d = flat(e.at((i as f32 + 0.5) / n as f32).0 - e.at((i as f32 - 0.5) / n as f32).0).normalize_or(Vec3::X); let sd = d.cross(Vec3::Y);
            // the best footing across the way that can be reached from the last one
            let from = last.map(|l| l.1).unwrap_or(0.0); let mut best: Option<(Vec3, f32, f32)> = None; for k in 0..=12 { let s = (k as f32 / 12.0 * 2.0 - 1.0) * (w * 0.75).min(from.abs() + 0.8); let o = q + sd * s; let o = vec3(o.x, last.map(|l| l.0.y).unwrap_or(q.y) + 1.0, o.z); if fl.d(o) < 0.24 { continue; } let Some(g) = fl.floor(o) else { continue }; let Some(r) = fl.roof(o) else { continue }; let h = r.y - g.y; if h < 0.95 { continue; } let step = last.map(|l: (Vec3, f32)| (g.y - l.0.y).abs()).unwrap_or(0.0); let cost = step * 3.0 + (s - from).abs() + s.abs() * 0.1; if step < 0.62 && best.map(|b| cost < b.2).unwrap_or(true) { best = Some((g, s, cost)); minh = minh.min(h); } } match best { Some(b) => last = Some((b.0, b.1)), None => { low += 1; if bad.len() < 6 && last.is_some() { bad.push(format!("{:?} {:.1},{:.1},{:.1}", e.way, q.x, q.y, q.z)); } last = None; } } } }
        let g = crate::grid::Grid::build(&p.prims, &a); let mut top: Vec<usize> = (0..g.cells.len()).collect(); top.sort_by_key(|i| std::cmp::Reverse(g.cells[*i][1])); let over = g.cells.iter().filter(|c| c[1] > 110).count(); let used = g.cells.iter().filter(|c| c[1] > 0).count(); println!("seed {seed} {x},{z}: {ways} ways, {low} steps lost {bad:?}, least headroom {minh:.2}; {} solids, cells over 110: {over} of {used}", p.prims.len()); for t in top.iter().take(1) { let mut m = [0; 32]; for k in 0..g.cells[*t][1] { m[p.prims[g.idx[(g.cells[*t][0] + k) as usize] as usize].mat as usize] += 1; } let q = [*t as u32 % g.dim[0], *t as u32 / g.dim[0] % g.dim[1], *t as u32 / g.dim[0] / g.dim[1]]; println!("  fullest {} at {},{},{} {m:?}", g.cells[*t][1], (q[0] as i32 + g.org[0]) * 2, (q[1] as i32 + g.org[1]) * 2, (q[2] as i32 + g.org[2]) * 2); } } }
}
