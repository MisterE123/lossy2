//! Real paintings (all in the public domain, from museums that give their pictures away under CC0) for places with walls.
//! assets/art.bin: "ART1", u32 n, then n times { u32 length of the line, the line: kind \t aspect \t height in metres \t year \t artist \t title \t number \t page, u32 length, JPEG of 512 x 512 }. Made by tools/art.py.
use crate::gpu::Gpu;
use std::sync::OnceLock;
pub const SIDE: u32 = 512;
pub struct Work { pub kind: &'static str, /// width over height
    pub aspect: f32, /// true height in metres
    pub high: f32, pub year: i32, pub artist: &'static str, pub title: &'static str, pub page: &'static str, jpeg: &'static [u8] }
static BIN: &[u8] = include_bytes!("../assets/art.bin");
pub fn all() -> &'static [Work] {
    static L: OnceLock<Vec<Work>> = OnceLock::new(); L.get_or_init(|| { let mut o = vec![]; let mut at = 8; let num = |at: usize| u32::from_le_bytes(BIN[at..at + 4].try_into().unwrap()) as usize; if BIN.len() < 8 || &BIN[..4] != b"ART1" { return o; }
        for _ in 0..num(4) { let n = num(at); let line = std::str::from_utf8(&BIN[at + 4..at + 4 + n]).unwrap(); at += 4 + n; let m = num(at); let jpeg = &BIN[at + 4..at + 4 + m]; at += 4 + m; let f: Vec<&'static str> = line.split('\t').collect(); o.push(Work { kind: f[0], aspect: f[1].parse().unwrap(), high: f[2].parse().unwrap(), year: f[3].parse().unwrap_or(0), artist: f[4], title: f[5], page: f.get(7).copied().unwrap_or(""), jpeg }); } o })
}
/// which painting hangs here: its number for art() in the shader. `kinds`: any of these ("landscape", "sea", "still", "animal", "portrait", "interior", "ship", "building", "odd"); empty: any at all. None while there are no paintings.
pub fn pick(seed: u32, kinds: &[&str]) -> Option<(u32, &'static Work)> { let v: Vec<(usize, &Work)> = all().iter().enumerate().filter(|(_, w)| kinds.is_empty() || kinds.contains(&w.kind)).collect(); if v.is_empty() { return None; } let (i, w) = v[(crate::plan::hash(&[seed, 0xa27]) as usize) % v.len()]; Some((i as u32, w)) }
/// all of them as layers of one texture with smaller and smaller copies; a single grey dot where a place has no use for them
pub fn texture(g: &Gpu, wanted: bool) -> wgpu::TextureView {
    let works = if wanted { all() } else { &[] }; let (side, mips) = if works.is_empty() { (1, 1) } else { (SIDE, 9) };
    let t = g.dev.create_texture(&wgpu::TextureDescriptor { label: Some("art"), size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: works.len().max(1) as u32 }, mip_level_count: mips, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2Array) });
    let put = |layer: u32, mip: u32, s: u32, px: &[u8]| g.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &t, mip_level: mip, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All }, px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(s * 4), rows_per_image: Some(s) }, wgpu::Extent3d { width: s, height: s, depth_or_array_layers: 1 });
    if works.is_empty() { put(0, 0, 1, &[70, 56, 40, 255]); }
    for (i, w) in works.iter().enumerate() { let mut d = zune_jpeg::JpegDecoder::new(w.jpeg); let rgb = d.decode().expect("a painting"); let mut px: Vec<u8> = rgb.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(); let mut s = SIDE;
        for m in 0..mips { put(i as u32, m, s, &px); let h = (s / 2).max(1); px = (0..h * h).flat_map(|k| { let (x, y) = (k % h * 2, k / h * 2); std::array::from_fn::<u8, 4, _>(|c| { let at = |x: u32, y: u32| (px[((y * s + x) * 4) as usize + c] as f32 / 255.0).powi(2); (((at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1)) * 0.25).sqrt() * 255.0 + 0.5) as u8 }) }).collect(); s = h; } }
    t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}
#[cfg(test)] mod tests { #[test] fn paintings() { let v = super::all(); println!("{} paintings", v.len()); for w in v { assert!(w.aspect > 0.2 && w.aspect < 5.0 && w.high > 0.1 && w.high < 3.0, "{}", w.title); let mut d = zune_jpeg::JpegDecoder::new(w.jpeg); assert_eq!(d.decode().unwrap().len(), 512 * 512 * 3, "{}", w.title); } } }
