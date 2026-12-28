//! What the shares of making really cost: each one is timed by the card itself, and the times come back a few pictures later. Nothing here waits.
use crate::gpu::Gpu; use std::sync::{mpsc, Mutex}; use wgpu::BufferUsages as Bu;
const RINGS: usize = 6; const EACH: usize = 32;
struct St { ring: Option<usize>, now: Vec<(u8, i8, f32)>, away: Vec<(usize, Vec<(u8, i8, f32)>, mpsc::Receiver<()>)>, busy: [bool; RINGS] }
pub struct Clock { set: wgpu::QuerySet, res: wgpu::Buffer, back: Vec<wgpu::Buffer>, per: f32, st: Mutex<St> }
impl Clock {
    pub fn new(g: &Gpu) -> Clock { let b = |size, usage| g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false }); let one = (EACH * 16) as u64;
        Clock { set: g.dev.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: (RINGS * EACH * 2) as u32 }), res: b(one * RINGS as u64, Bu::QUERY_RESOLVE | Bu::COPY_SRC), back: (0..RINGS).map(|_| b(one, Bu::MAP_READ | Bu::COPY_DST)).collect(), per: g.queue.get_timestamp_period() * 1e-6, st: Mutex::new(St { ring: None, now: vec![], away: vec![], busy: [false; RINGS] }) } }
    /// a new picture begins
    pub fn open(&self) { let mut s = self.st.lock().unwrap(); if s.ring.is_none() { s.ring = (0..RINGS).find(|i| !s.busy[*i]); s.now.clear(); } }
    /// a place for one share: its kind, the level of its piece, how much there is of it
    pub fn take(&self, kind: u8, level: i32, n: f32) -> Option<u32> { let mut s = self.st.lock().unwrap(); let r = s.ring?; if s.now.len() >= EACH { return None; } s.now.push((kind, level as i8, n)); Some(((r * EACH + s.now.len() - 1) * 2) as u32) }
    pub fn span(&self, at: Option<u32>, first: bool, last: bool) -> Option<wgpu::ComputePassTimestampWrites<'_>> { let at = at?; if !first && !last { return None; } Some(wgpu::ComputePassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: first.then_some(at), end_of_pass_write_index: last.then_some(at + 1) }) }
    /// the picture is complete: its times are to be fetched
    pub fn close(&self, e: &mut wgpu::CommandEncoder) { let s = self.st.lock().unwrap(); if let (Some(r), n) = (s.ring, s.now.len()) { if n > 0 { let at = (r * EACH * 2) as u32; let to = (r * EACH * 16) as u64; e.resolve_query_set(&self.set, at..at + n as u32 * 2, &self.res, to); e.copy_buffer_to_buffer(&self.res, to, &self.back[r], 0, n as u64 * 16); } } }
    pub fn sent(&self) { let mut s = self.st.lock().unwrap(); if s.now.is_empty() { return; } if let Some(r) = s.ring.take() { let (tx, rx) = mpsc::channel(); self.back[r].slice(..).map_async(wgpu::MapMode::Read, move |_| { let _ = tx.send(()); }); let v = std::mem::take(&mut s.now); s.busy[r] = true; s.away.push((r, v, rx)); } }
    /// what has come back: kind, level, how much, ms; and for each picture the ms of all its shares together
    pub fn read(&self) -> (Vec<(u8, i32, f32, f32)>, Vec<f32>) { let mut s = self.st.lock().unwrap(); let (mut out, mut all) = (vec![], vec![]); let mut i = 0; while i < s.away.len() { if s.away[i].2.try_recv().is_err() { i += 1; continue; } let (r, v, _) = s.away.remove(i); { let t = bytemuck::cast_slice::<u8, u64>(&self.back[r].slice(..).get_mapped_range().unwrap()).to_vec(); let mut end = 0u64; let mut sum = 0.0;
            for (k, q) in v.iter().enumerate() { /* two shares may overlap: then each counts only from the end of the one before */ let ms = t[k * 2 + 1].saturating_sub(t[k * 2].max(end)) as f32 * self.per; end = end.max(t[k * 2 + 1]); if ms < 500.0 { sum += ms; out.push((q.0, q.1 as i32, q.2, ms)); } } all.push(sum); } self.back[r].unmap(); s.busy[r] = false; } (out, all) }
}
