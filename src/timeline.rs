//! A development tool: with TRACE=file every order to the graphics card is written down there with the times it was given, begun and done, and what the processor did meanwhile. Without it nothing is done here but handing on.
use crate::gpu::Gpu; use std::{io::Write, sync::{Mutex, OnceLock}, time::Instant}; use wgpu::BufferUsages as Bu;
const MOST: u32 = 1024;
struct Tl { q: wgpu::QuerySet, r: wgpu::Buffer, b: wgpu::Buffer, t0: Instant, v: Vec<(&'static str, f64)>, file: std::fs::File }
static TL: OnceLock<Option<Mutex<Option<Tl>>>> = OnceLock::new();
fn tl() -> Option<&'static Mutex<Option<Tl>>> { TL.get_or_init(|| std::env::var("TRACE").ok().map(|_| Mutex::new(None))).as_ref() }
/// hands an order to the card
pub fn send(g: &Gpu, e: wgpu::CommandEncoder, what: &'static str) {
    let Some(m) = tl() else { g.queue.submit([e.finish()]); return; }; let mut m = m.lock().unwrap();
    let t = m.get_or_insert_with(|| Tl { q: g.dev.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: MOST * 2 }), r: g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: MOST as u64 * 16, usage: Bu::QUERY_RESOLVE | Bu::COPY_SRC, mapped_at_creation: false }), b: g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: MOST as u64 * 16, usage: Bu::MAP_READ | Bu::COPY_DST, mapped_at_creation: false }), t0: Instant::now(), v: vec![], file: std::fs::File::create(std::env::var("TRACE").unwrap()).unwrap() });
    let i = t.v.len() as u32; let (mut a, mut z) = (g.dev.create_command_encoder(&Default::default()), g.dev.create_command_encoder(&Default::default())); a.write_timestamp(&t.q, i * 2); z.write_timestamp(&t.q, i * 2 + 1); let last = i + 1 == MOST;
    if last { z.resolve_query_set(&t.q, 0..MOST * 2, &t.r, 0); z.copy_buffer_to_buffer(&t.r, 0, &t.b, 0, MOST as u64 * 16); }
    t.v.push((what, t.t0.elapsed().as_secs_f64())); g.queue.submit([a.finish(), e.finish(), z.finish()]);
    if last { t.b.slice(..).map_async(wgpu::MapMode::Read, |_| {}); let _ = g.dev.poll(wgpu::PollType::wait_indefinitely()); let v = bytemuck::cast_slice::<u8, u64>(&t.b.slice(..).get_mapped_range().unwrap()).to_vec(); t.b.unmap(); let k = g.queue.get_timestamp_period() as f64 * 1e-6;
        for (i, (n, c)) in t.v.iter().enumerate() { let _ = writeln!(t.file, "G {n} {:.3} {:.3} {:.3}", c * 1e3, v[i * 2] as f64 * k, v[i * 2 + 1] as f64 * k); } let _ = t.file.flush(); t.v.clear(); let c = t.t0.elapsed().as_secs_f64() * 1e3; let _ = writeln!(t.file, "C emptied {c:.3}"); }
}
/// the processor is at this point now
pub fn mark(what: &'static str) { /* SLOW=ms: whatever took longer than that between two of these points is told at once */ static SLOW: OnceLock<Option<f32>> = OnceLock::new(); if let Some(most) = *SLOW.get_or_init(|| std::env::var("SLOW").ok().and_then(|v| v.parse().ok())) { thread_local! { static AT: std::cell::Cell<(&'static str, Option<Instant>)> = const { std::cell::Cell::new(("start", None)) }; } AT.with(|a| { let (n, t) = a.get(); let ms = t.map_or(0.0, |t| t.elapsed().as_secs_f32() * 1e3); if ms > most { crate::play::aside(move || println!("SLOW {n} > {what}: {ms:.0} ms")); } a.set((what, Some(Instant::now()))); }); }
    if let Some(m) = tl() { if let Some(t) = m.lock().unwrap().as_mut() { let c = t.t0.elapsed().as_secs_f64() * 1e3; let _ = writeln!(t.file, "C {what} {c:.3}"); } } }
