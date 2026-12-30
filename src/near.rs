//! The rock close about the body, every 5 cm (`Feel` has it every 12.5 cm in a wider block). Half way between two walls the field has a ridge, and read from a grid
//! that ridge is cut off by up to half a cell on either side: in a slot of 22 cm the coarse grid leaves a body room in one case out of six, this one always
//! (figure/tests.rs, `grids_blur`). The card makes it like the coarse one and hands it over a picture or two later; outside of it the coarse one goes on.
use crate::{engine::Feel, gpu::Gpu, plan::Pane};
use glam::*; use std::sync::mpsc;

pub const SIDE: usize = 48; pub const STEP: f32 = 0.05;
/// so far the body may go before the next is asked for (m)
const STALE: f32 = 0.25;
/// what is asked for lies this many seconds ahead of the body: it takes as long to come
const AHEAD: f32 = 0.06;

pub struct Fine { pub lo: Vec3, v: Vec<f32>, /// sheets of glass are no part of the field the card has: centre, half axes as directions, their lengths
    panes: Vec<(Vec3, Vec3, Vec3, f32, f32)>, turn: u32 }
impl Fine {
    pub fn new(lo: Vec3, v: Vec<f32>, panes: &[Pane], turn: u32) -> Fine { let mid = lo + SIDE as f32 * STEP * 0.5; let panes = panes.iter().filter(|q| (q.c - mid).length() < 2.3 + q.x.length() + q.y.length()).map(|q| { let (lx, ly) = (q.x.length().max(1e-3), q.y.length().max(1e-3)); (q.c, q.x / lx, q.y / ly, lx, ly) }).collect(); Fine { lo, v, panes, turn } }
    /// for tests: the block as the card would make it, from a formula
    #[cfg(test)] pub fn of(lo: Vec3, d: &dyn Fn(Vec3) -> f32) -> Fine { let v = (0..SIDE.pow(3)).map(|i| d(lo + vec3((i % SIDE) as f32, (i / SIDE % SIDE) as f32, (i / SIDE / SIDE) as f32) * STEP)).collect(); Fine { lo, v, panes: vec![], turn: 0 } }
    /// None: outside of the block
    pub fn at(&self, p: Vec3) -> Option<f32> {
        let q = (p - self.lo) / STEP; if q.min_element() < 0.0 || q.max_element() >= (SIDE - 1) as f32 { return None; } let i = q.floor(); let f = q - i; let n = i.x as usize + SIDE * (i.y as usize + SIDE * i.z as usize); let v = &self.v; let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let face = |n: usize| l(l(v[n], v[n + 1], f.x), l(v[n + SIDE], v[n + SIDE + 1], f.x), f.y); let mut d = l(face(n), face(n + SIDE * SIDE), f.z);
        for (c, x, y, lx, ly) in &self.panes { let p = p - *c; d = d.min(vec3((p.dot(*x).abs() - lx).max(0.0), (p.dot(*y).abs() - ly).max(0.0), p.dot(x.cross(*y))).length() - 0.02); } Some(d) }
}
impl Block for Fine { fn at(&self, p: Vec3) -> Option<f32> { Fine::at(self, p) } }
/// what the body asks: the block from the card, or (in tests) the same points worked out as they are needed
pub trait Block { fn at(&self, p: Vec3) -> Option<f32>; fn normal_step(&self) -> f32 { STEP*0.5 } }
/// the same grid without end, each point from a formula when it is first asked for
#[cfg(test)] pub struct Lazy<'a> { pub d: &'a dyn Fn(Vec3) -> f32, pub known: std::cell::RefCell<std::collections::HashMap<IVec3, f32>> }
#[cfg(test)] impl Block for Lazy<'_> { fn at(&self, p: Vec3) -> Option<f32> { let q = p / STEP; let i = q.floor(); let f = q - i; let mut m = self.known.borrow_mut(); if m.len() > 400000 { m.clear(); } let mut g = |x: i32, y: i32, z: i32| { let c = i.as_ivec3() + ivec3(x, y, z); *m.entry(c).or_insert_with(|| (self.d)(c.as_vec3() * STEP)) }; let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let mut face = |z: i32| l(l(g(0, 0, z), g(1, 0, z), f.x), l(g(0, 1, z), g(1, 1, z), f.x), f.y); Some(l(face(0), face(1), f.z)) } }
/// where a block begins whose middle is here, on whole cells: so the same rock is read the same way every time
pub fn begin(mid: Vec3) -> Vec3 { ((mid - SIDE as f32 * STEP * 0.5) / STEP).round() * STEP }

/// the block there is, and the one on its way
pub struct Near { ub: wgpu::Buffer, out: wgpu::Buffer, pipe: wgpu::ComputePipeline, coming: Option<(Vec3, u32, wgpu::Buffer, mpsc::Receiver<bool>)>, have: Option<Fine>, /// the middle of the body and how fast it goes (place); None: nobody walks
    pub body: Option<(Vec3, Vec3)>, /// how many blocks were made, ms the processor had with the last one and with the worst
    pub made: u32, pub cost: (f32, f32), /// how long the longest wait for the driver was until it took the work (ms); it is part of the above
    pub handed: f32 }
impl Near {
    pub fn new(g: &Gpu, pipe: wgpu::ComputePipeline) -> Near { Near { ub: g.zeros(32, wgpu::BufferUsages::UNIFORM), out: g.zeros((SIDE * SIDE * SIDE * 4) as u64, wgpu::BufferUsages::STORAGE), pipe, coming: None, have: None, body: None, made: 0, cost: (0.0, 0.0), handed: 0.0 } }
    pub fn fine(&self) -> Option<&Fine> { self.have.as_ref() }
    /// the body has gone elsewhere: nothing that is known, or on its way, is the rock there
    pub fn forget(&mut self) { self.have = None; self.coming = None; }
    /// Once a picture: take what has come, ask for what is wanted. turn: the number of the solids (ground.rs)
    pub fn tend(&mut self, g: &Gpu, turn: u32, panes: &[Pane], bind: impl Fn(&wgpu::Buffer, &wgpu::Buffer) -> wgpu::BindGroup, fields: &wgpu::BindGroup) {
        let t0 = std::time::Instant::now(); if let Some((_, _, b, rx)) = &self.coming { match rx.try_recv() { Err(mpsc::TryRecvError::Empty) => return, Ok(true) => { let v = bytemuck::cast_slice::<u8, f32>(&b.slice(..).get_mapped_range().unwrap()).to_vec(); let (lo, turn, ..) = self.coming.take().unwrap(); self.have = Some(Fine::new(lo, v, panes, turn)); self.made += 1; } _ => self.coming = None } }
        let Some((mid, vel)) = self.body else { return }; let lo = begin(mid + (vel * AHEAD).clamp_length_max(0.3)); if self.have.as_ref().is_some_and(|h| h.turn == turn && h.lo.distance(lo) < STALE) { return; }
        #[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct Ch { lo: Vec3, delta: f32, rest: [u32; 4] } g.queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&Ch { lo, delta: STEP, rest: [0; 4] }));
        let bg = bind(&self.ub, &self.out); let size = self.out.size(); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut p = e.begin_compute_pass(&Default::default()); p.set_pipeline(&self.pipe); p.set_bind_group(0, fields, &[]); p.set_bind_group(1, &bg, &[]); let n = SIDE as u32 / 4; p.dispatch_workgroups(n, n, n); }
        let b = g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); e.copy_buffer_to_buffer(&self.out, 0, &b, 0, size); let t1 = std::time::Instant::now(); crate::timeline::send(g, e, "near"); self.handed = self.handed.max(t1.elapsed().as_secs_f32() * 1e3); let (tx, rx) = mpsc::channel(); b.slice(..).map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r.is_ok()); }); self.coming = Some((lo, turn, b, rx));
        let ms = t0.elapsed().as_secs_f32() * 1e3; self.cost = (ms, self.cost.1.max(ms)); }
}

/// The rock as the body reads it, in its own upright world and from an origin of its own
pub struct Place<'a> { pub doors: Option<&'a crate::moving::Mechanisms>, pub wide: &'a Feel, pub fine: Option<&'a dyn Block>, pub q: Quat, pub home: Vec3, /// what the ground is at a place
    pub kind: &'a dyn Fn(Vec3) -> crate::sound::Ground }
impl Place<'_> { fn world(&self, p: Vec3) -> Vec3 { self.q * (p + self.home) } fn read(&self, w: Vec3) -> (f32, bool) { let (d,near)=match self.fine.and_then(|f| f.at(w)) { Some(d) => (d, true), None => (self.wide.at(w), false) }; (self.doors.map_or(d,|m|d.min(m.distance(w))),near) } }
impl crate::figure::Rock for Place<'_> {
    fn at(&self, p: Vec3) -> f32 { self.read(self.world(p)).0 }
    /// over half a cell to either side: less would only tell which cell one is in
    fn grad(&self, p: Vec3) -> Vec3 { let w = self.world(p); let e = if self.read(w).1 { self.fine.unwrap().normal_step() } else { 0.06 }; let d = |o: Vec3| self.read(w + o).0 - self.read(w - o).0; (self.q.inverse() * vec3(d(Vec3::X * e), d(Vec3::Y * e), d(Vec3::Z * e))).normalize_or(Vec3::Y) }
    fn stuff(&self, p: Vec3) -> crate::figure::Stuff { let g = (self.kind)(self.world(p)); let (mu, wet, jag) = matter(g); crate::figure::Stuff { ground: g as u8, mu, wet, jag } }
}
/// Friction of a dry boot sole, how wet, how sharp. Mud is 0.2 when one stands in it to the ankles; here it is a skin over rock and gravel, and one must be able to walk where one could before
fn matter(g: crate::sound::Ground) -> (f32, f32, f32) { use crate::sound::Ground::*; match g { Rock => (0.7, 0.0, 0.2), WetRock => (0.7, 1.0, 0.2), Silt => (0.55, 1.0, 0.0), Gravel => (0.6, 0.0, 0.1), Salt => (0.6, 0.0, 0.1), Rubble => (0.65, 0.0, 0.4), Concrete | Brick => (0.75, 0.0, 0.1), Plaster => (0.6, 0.0, 0.0), Plate => (0.5, 0.0, 0.0), Grating => (0.6, 0.0, 0.3), Tile | Glass => (0.5, 0.0, 0.0), Lino => (0.55, 0.0, 0.0), Carpet | Cloth => (0.7, 0.0, 0.0), Sand | WetSand | Litter | Grass => (0.6, 0.0, 0.0), Wood | Bone => (0.6, 0.0, 0.0), Rubber => (0.85, 0.0, 0.0), Water => (0.7, 1.0, 0.0) } }

#[cfg(test)] mod tests { use super::*;
    #[test] fn reads_what_was_written() { let d = |p: Vec3| p.x * 0.5 - p.y * 0.25 + p.z * 0.75 - 3.0; let lo = begin(vec3(10.0, 2.0, -7.0)); let f = Fine::of(lo, &d); let mut n = 0; for i in 0..2000 { let p = lo + vec3((i * 7 % 101) as f32, (i * 13 % 103) as f32, (i * 29 % 107) as f32) * 0.0229; if let Some(v) = f.at(p) { n += 1; assert!((v - d(p)).abs() < 1e-3); } } assert!(n > 1500 && f.at(lo - 0.01).is_none() && f.at(lo + 2.36).is_none()); }
}
