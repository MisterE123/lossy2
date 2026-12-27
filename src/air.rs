//! The air round the eye: how far it is to the rock, at places 25 and 50 cm apart. Lines of sight that pass a crest have to cross the whole hall behind it, and at every step they asked fifty solids and more; the piles of blocks among them answer "34 centimetres" however far off they are. With this a step through open air is one look into memory (airAt in shaders/cast.wgsl).
//! It lies at the end of the store of grown bodies, in bricks of 8 x 8 x 8 numbers. Each brick says itself which place it is about, so nothing else has to be told when the eye moves: the ones left behind are written over.
use crate::gpu::Gpu; use crate::plan::Aabb; use glam::*; use wgpu::BufferUsages as Bu;
/// bricks along each side, levels, numbers in a brick (four in front say where it is and that it counts)
const N: i32 = 12; const LEVELS: usize = 2; const BRICK: usize = 516; const MOST: usize = 256;
pub const WORDS: usize = (N * N * N) as usize * LEVELS * BRICK;
const CELL: [f32; LEVELS] = [0.25, 0.5];
pub struct Air { base: usize, have: Vec<Option<[i32; 3]>>, list: wgpu::Buffer, out: wgpu::Buffer, near: Vec<[i32; 3]> }
fn slot(l: usize, b: [i32; 3]) -> usize { let m = b.map(|v| v.rem_euclid(N)); l * (N * N * N) as usize + (m[0] + N * (m[1] + N * m[2])) as usize }
impl Air {
    /// `words`: how large the store is
    pub fn new(g: &Gpu, words: u64) -> Air { let mut near: Vec<[i32; 3]> = (0..N * N * N).map(|i| [i % N - N / 2, i / N % N - N / 2, i / (N * N) - N / 2]).collect(); near.sort_by_key(|b| b.iter().map(|v| (2 * v + 1) * (2 * v + 1)).sum::<i32>());
        Air { base: words as usize - WORDS, have: vec![None; (N * N * N) as usize * LEVELS], list: g.zeros(MOST as u64 * 16, Bu::STORAGE), out: g.zeros(MOST as u64 * 2048, Bu::STORAGE), near } }
    /// something has grown here, or has another shape now
    pub fn spoil(&mut self, b: &Aabb) { let b = b.grow(1.6); for l in 0..LEVELS { let s = CELL[l] * 8.0; for (i, h) in self.have[l * (N * N * N) as usize..(l + 1) * (N * N * N) as usize].iter_mut().enumerate() { let _ = i; if let Some(q) = h { let lo = vec3(q[0] as f32, q[1] as f32, q[2] as f32) * s; if b.hits(lo, lo + s) { *h = None; } } } } }
    /// measures up to `most` bricks more, the nearest first
    pub fn step(&mut self, g: &Gpu, store: &wgpu::Buffer, eye: Vec3, known: &Aabb, most: usize, pipe: &wgpu::ComputePipeline, field: &wgpu::BindGroup, bind: impl Fn(&wgpu::Buffer, &wgpu::Buffer) -> wgpu::BindGroup) {
        let mut todo: Vec<(usize, [i32; 3], f32)> = vec![]; let most = most.min(MOST);
        'all: for d in &self.near { for l in 0..LEVELS { let s = CELL[l] * 8.0; let c = (eye / s).round(); let b = [c.x as i32 + d[0], c.y as i32 + d[1], c.z as i32 + d[2]]; let at = slot(l, b); if self.have[at] == Some(b) { continue; }
            /* what is not known yet would be taken for rock */ let lo = vec3(b[0] as f32, b[1] as f32, b[2] as f32) * s; if lo.cmplt(known.lo + 2.0).any() || (lo + s).cmpgt(known.hi - 2.0).any() { continue; } self.have[at] = Some(b); todo.push((at, b, CELL[l])); if todo.len() >= most { break 'all; } } }
        if todo.is_empty() { return; } let v: Vec<u32> = todo.iter().flat_map(|(_, b, c)| [b[0] as u32, b[1] as u32, b[2] as u32, c.to_bits()]).collect(); g.queue.write_buffer(&self.list, 0, bytemuck::cast_slice(&v)); let bg = bind(&self.list, &self.out); let mut e = g.dev.create_command_encoder(&Default::default());
        { let mut p = e.begin_compute_pass(&Default::default()); p.set_pipeline(pipe); p.set_bind_group(0, field, &[]); p.set_bind_group(1, &bg, &[]); p.dispatch_workgroups(todo.len() as u32 * 8, 1, 1); }
        for (i, (at, b, _)) in todo.iter().enumerate() { let to = (self.base + at * BRICK) as u64 * 4; g.queue.write_buffer(store, to, bytemuck::cast_slice(&[b[0] as u32, b[1] as u32, b[2] as u32, 1u32])); e.copy_buffer_to_buffer(&self.out, i as u64 * 2048, store, to + 16, 2048); }
        g.queue.submit([e.finish()]); }
}
#[cfg(test)] mod tests { use super::*;
    /// the bricks round the eye never share a place, wherever it is
    #[test] fn places() { for c in [[0, 0, 0], [-7, 3, 118], [-1, -12, 11]] { for l in 0..LEVELS { let mut s: Vec<usize> = (0..N * N * N).map(|i| slot(l, [c[0] + i % N, c[1] + i / N % N, c[2] + i / (N * N)])).collect(); s.sort(); s.dedup(); assert_eq!(s.len(), (N * N * N) as usize); } } }
}
