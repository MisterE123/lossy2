//! Coverings: stone, ice, lava or mud that lies on whole walls, floors and roofs, or was eaten out of them. Each is worked out once, on low threads beside the game, from the `cover` functions of the library (forms/): a square of some four metres, with its thickness, colour, wetness and clearness. The shader only reads it (shaders/cover.wgsl): out of many random windows into the square, so that nothing is seen twice.
//! A scene says where with solids it has anyway. 1. A coat over part of the rock: `Prim::ellipsoid(..).mat(9).paint().tag(covers::tag("Flowstone sheet", 0.8), 0.0)`. 2. A whole floor or wall: the same tag.x on the solid itself. tag.x = 10 + the number of the covering + strength (0 to 0.99): at 0.3 only its highest islands stand on the rock, at 0.99 it is closed; the edge follows the pattern. A coat thins out over the outer third of its ellipsoid. Up to three may overlap: the thickest shows, and what was eaten out of the rock lies under what was laid on it.
//! Until a square is ready the rock is bare there. Finished squares are kept beside the program in the folder "coverings" (6 MB each); the name of the file holds the causes and a few probes of the function itself, so that a changed function makes a new one.
//! The feet and the ears do not know of coverings: they go by the rock beneath (a few centimetres).
use crate::plan::*; use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicU32, AtomicUsize, Ordering::SeqCst}};
use ::forms::{self as lib, base::Why};
/// which way the square is laid while it is worked out
#[derive(Clone, Copy, PartialEq)] enum Lie { Wall, Floor }
type Skin = (f32, [f32; 3], f32, f32);
type F = fn(&str, Vec3, Vec3, Vec3, &Why, u32) -> Option<Skin>;
struct Kind { name: &'static str, f: F, lie: Lie, why: &'static str, /// one cell of the square (m)
    cell: f32, /// the finest grain, which no cell holds: how high (m)
    grain: f32 }
fn v(s: (f32, Vec3, f32, f32)) -> Skin { (s.0, s.1.to_array(), s.2, s.3) }
const LAVA: F = |a, p, n, d, w, s| lib::lava::cover(a, p, n, d, w, s).map(v); const SHEET: F = |a, p, n, d, w, s| Some(v(lib::sheet::cover(a, p, n, d, w, s))); const CARVED: F = |a, p, n, d, w, s| lib::carved::cover(a, p, n, d, w, s); const AIR: F = |a, p, n, d, w, s| lib::air::cover(a, p, n, d, w, s); const COLD: F = |a, p, n, d, w, s| lib::cold::cover(a, p, n, d, w, s).map(v); const UNDER: F = |a, p, n, d, w, s| lib::under::cover(a, p, n, d, w, s);
/// their numbers are their places in this list: scenes know them by number, so add only at the end
const KINDS: [Kind; 14] = [
    Kind { name: "Lava floor: ropes, cauliflower crust, clinker", f: LAVA, lie: Lie::Floor, why: "", cell: 0.004, grain: 0.0006 }, Kind { name: "Lava lining and peeling lining", f: LAVA, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0004 },
    Kind { name: "Flowstone sheet", f: SHEET, lie: Lie::Wall, why: "a=170 q=0.1 i=0.2", cell: 0.004, grain: 0.0002 }, Kind { name: "Scallops", f: CARVED, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0003 },
    Kind { name: "Mud cracks and curled mud plates", f: CARVED, lie: Lie::Floor, why: "d=0.95", cell: 0.004, grain: 0.0002 }, Kind { name: "Evaporative popcorn", f: AIR, lie: Lie::Wall, why: "", cell: 0.003, grain: 0.0003 },
    Kind { name: "Floor ice", f: COLD, lie: Lie::Floor, why: "", cell: 0.004, grain: 0.0 }, Kind { name: "Scalloped glacier wall", f: COLD, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0 },
    Kind { name: "Gypsum crust", f: AIR, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0003 }, Kind { name: "Calcite moonmilk", f: AIR, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0002 },
    Kind { name: "Petromorph, chert ledges", f: CARVED, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0004 }, Kind { name: "Spongework", f: CARVED, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0004 },
    Kind { name: "Boxwork", f: CARVED, lie: Lie::Wall, why: "", cell: 0.004, grain: 0.0003 }, Kind { name: "Mammillary crust", f: UNDER, lie: Lie::Wall, why: "a=170 i=0.3", cell: 0.004, grain: 0.0002 }];
pub const COUNT: usize = KINDS.len();
pub const SIDE: usize = 1024; pub const MIPS: usize = 8; const SEED: u32 = 7;
/// the thickest that is let through, up or down (m): the engine looks for walls this much farther than they are (gpu::compose, field.wgsl)
const MOST: f32 = 0.30;
/// what to write into tag.x (par.y) of a solid
#[allow(dead_code)] pub fn tag(name: &str, strength: f32) -> f32 { 10.0 + KINDS.iter().position(|k| k.name.starts_with(name)).unwrap_or_else(|| panic!("no covering is called {name}")) as f32 + strength.clamp(0.0, 0.99) }
pub fn known(name: &str) -> bool { KINDS.iter().any(|k| k.name.starts_with(name)) }
/// which covering a solid carries
pub fn of(p: &Prim) -> Option<usize> { if p.kind == 19 || p.op == 3 || p.layer >= 6 || (p.op == 2 && p.mat != 9) || p.par.y < 10.0 { return None; } let k = p.par.y as usize - 10; (k < COUNT).then_some(k) }

/// what the card is told of one: see CovHead in cover.wgsl
#[repr(C)] #[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)] pub struct Head { ready: f32, cell: f32, lo: f32, hi: f32, slope: f32, sign: f32, grain: f32, top: f32, /// the highest of all (m); then the heights (0 to 1 from the lowest to the highest) under which 0, 1/15, 2/15 ... of the square lie
    rank: [f32; 16] }
pub struct Square { pub head: Head, /// thickness (m) and clearness as half floats, colour and wetness as bytes, each from the finest to the coarsest copy
    pub shape: Vec<Vec<[u16; 2]>>, pub look: Vec<Vec<[u8; 4]>> }
fn half(x: f32) -> u16 { let b = x.to_bits(); let s = (b >> 16 & 0x8000) as u16; let e = (b >> 23 & 255) as i32 - 112; if e <= 0 { if e < -10 { return s; } let m = (b & 0x7fffff) | 0x800000; return s | ((m + (1 << (13 - e))) >> (14 - e)) as u16; } if e >= 31 { return s | 0x7bff; } let r = (b & 0x7fffffff) + 0x1000; s | (((r >> 23) as i32 - 112) << 10) as u16 | (r >> 13 & 0x3ff) as u16 }
fn whole(h: u16) -> f32 { let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 }; let e = (h >> 10 & 31) as i32; let m = (h & 0x3ff) as f32; s * if e == 0 { m * 2f32.powi(-24) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) } }
impl Square {
    fn build(cell: f32, grain: f32, shape: Vec<[u16; 2]>, look: Vec<[u8; 4]>) -> Square {
        let h: Vec<f32> = shape.iter().map(|s| whole(s[0])).collect(); let mut o = h.clone(); o.sort_by(f32::total_cmp); let q = |f: f32| o[((o.len() - 1) as f32 * f) as usize]; /* a few crumbs that stand out must not set the measure */ let (lo, hi) = (q(0.001), q(0.999)); let sign = if q(0.5) < -0.0005 && -lo > hi { -1.0 } else { 1.0 }; let wide = (hi - lo).max(1e-4); let mut rank = [0.0; 16]; for (i, r) in rank.iter_mut().enumerate() { let f = i as f32 / 15.0; *r = if sign > 0.0 { (q(f) - lo) / wide } else { (hi - q(1.0 - f)) / wide }; }
        let n = SIDE; let mut g: Vec<f32> = (0..n * n / 7).map(|i| { let i = i * 7; let (x, y) = (i % n, i / n); if x + 2 >= n || y + 2 >= n { return 0.0; } let (a, b) = (h[i + 2] - h[i], h[i + 2 * n] - h[i]); (a * a + b * b).sqrt() / (2.0 * cell) }).collect(); g.sort_by(f32::total_cmp); let g = g[g.len() * 96 / 100]; let slope = (1.0 / (1.0 + g * g).sqrt()).clamp(0.42, 1.0);
        let (mut shape, mut look) = (vec![shape], vec![look]); for l in 1..MIPS { let m = n >> l; let (a, b) = (&shape[l - 1], &look[l - 1]); let four = |i: usize| { let (x, y) = (i % m * 2, i / m * 2); [y * m * 2 + x, y * m * 2 + x + 1, (y + 1) * m * 2 + x, (y + 1) * m * 2 + x + 1] }; let s = (0..m * m).map(|i| { let f = four(i); [0, 1].map(|c| half(f.iter().map(|j| whole(a[*j][c])).sum::<f32>() * 0.25)) }).collect(); let k = (0..m * m).map(|i| { let f = four(i); [0, 1, 2, 3].map(|c| { let g = if c < 3 { 2.0 } else { 1.0 }; ((f.iter().map(|j| (b[*j][c] as f32).powf(g)).sum::<f32>() * 0.25).powf(1.0 / g) + 0.5) as u8 }) }).collect(); shape.push(s); look.push(k); }
        Square { head: Head { ready: 1.0, cell, lo, hi, slope, sign, grain, top: q(1.0).max(0.0), rank }, shape, look }
    }
    #[cfg(test)] fn picture(&self, f: &std::path::Path) { let n = SIDE; let h = &self.shape[0]; let c = self.head.cell; let mut o = vec![0u8; n * n * 3]; for y in 0..n { for x in 0..n { let at = |x: usize, y: usize| whole(h[y.min(n - 1) * n + x.min(n - 1)][0]); let g = vec3(at(x, y) - at(x + 1, y), at(x, y) - at(x, y + 1), c).normalize(); let l = g.dot(vec3(-0.5, 0.55, 0.67).normalize()).max(0.0) * 1.2 + 0.12; let k = self.look[0][y * n + x]; let clear = whole(h[y * n + x][1]); for i in 0..3 { o[((n - 1 - y) * n + x) * 3 + i] = ((k[i] as f32 * (1.0 - clear) + 110.0 * clear) * l.powf(0.45)).min(255.0) as u8; } } } std::fs::write(f, [format!("P6 {n} {n} 255\n").as_bytes(), &o].concat()).unwrap(); }
}

static DONE: [OnceLock<Arc<Square>>; COUNT] = [const { OnceLock::new() }; COUNT];
static ASKED: AtomicU32 = AtomicU32::new(0); static LEFT: AtomicUsize = AtomicUsize::new(0);
static TOLD: Mutex<Vec<String>> = Mutex::new(vec![]);
pub fn get(k: usize) -> Option<&'static Arc<Square>> { DONE[k].get() }
/// how many are still being made
pub fn pending() -> usize { LEFT.load(SeqCst) }
pub fn told() -> Vec<String> { std::mem::take(&mut *TOLD.lock().unwrap()) }
/// these (a bit for each) are wanted: they are fetched or made one after the other, beside the game
pub fn want(set: u32) {
    let new = set & !ASKED.fetch_or(set, SeqCst); if new == 0 { return; } LEFT.fetch_add(new.count_ones() as usize, SeqCst);
    std::thread::spawn(move || { crate::casts::humble(true); static ONE: Mutex<()> = Mutex::new(()); let _one = ONE.lock(); for k in (0..COUNT).filter(|k| new >> k & 1 == 1) { let t = std::time::Instant::now(); let (s, kept) = fetch(k); let _ = DONE[k].set(Arc::new(s)); LEFT.fetch_sub(1, SeqCst); if !kept { TOLD.lock().unwrap().push(format!("covering {} made in {:.1} s", KINDS[k].name, t.elapsed().as_secs_f32())); } } });
}
fn place(l: Lie, x: f32, y: f32) -> (Vec3, Vec3) { match l { Lie::Wall => (vec3(x, y, 0.0), Vec3::Z), Lie::Floor => (vec3(x, 0.0, y), Vec3::Y) } }
fn ask(k: &Kind, w: &Why, x: f32, y: f32) -> Skin { let (p, n) = place(k.lie, x, y); (k.f)(k.name, p, n, Vec3::NEG_Y, w, SEED).unwrap_or_else(|| panic!("the library lost {}", k.name)) }
fn key(k: usize) -> u64 { let q = &KINDS[k]; let w = Why::of(q.why); let mut key = 0xcbf29ce484222325u64; let mut mix = |b: &[u8]| for x in b { key = (key ^ *x as u64).wrapping_mul(0x100000001b3); }; mix(q.name.as_bytes()); mix(q.why.as_bytes()); mix(&[2]); mix(bytemuck::bytes_of(&q.cell)); for i in 0..96 { let s = ask(q, &w, (i as f32 * 0.6180340).fract() * 4.0, (i as f32 * 0.7548777).fract() * 4.0); mix(bytemuck::bytes_of(&[s.0, s.1[0], s.1[1], s.1[2], s.2, s.3])); } key }
fn kept(k: usize, key: u64) -> Option<std::path::PathBuf> { std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("coverings").join(format!("{k:02}-{key:016x}.bin")))) }
/// all that lie ready in the folder, on several threads, before anybody has asked: unpacked by one thread that gives way to all others they came two to three seconds apart, and with each its walls were made anew
pub fn early() { for part in 0..4 { std::thread::spawn(move || for k in (0..COUNT).filter(|k| k % 4 == part) { if !kept(k, key(k)).is_some_and(|f| f.exists()) || ASKED.fetch_or(1 << k, SeqCst) >> k & 1 == 1 { continue; } LEFT.fetch_add(1, SeqCst); let (s, _) = fetch(k); let _ = DONE[k].set(Arc::new(s)); LEFT.fetch_sub(1, SeqCst); }); } }
/// makes all of them beside the program, for a package that is given away, and takes away what fits no longer: whoever starts it the first time finds them there. Making them takes some 20 s each, and until then the rock is bare
pub fn all() { let mut good = vec![]; for k in 0..COUNT { let t = std::time::Instant::now(); let (_, had) = fetch(k); let f = kept(k, key(k)).unwrap(); assert!(f.exists(), "{} was not written", f.display()); println!("{} {} {:.0} s", KINDS[k].name, if had { "was there" } else { "made" }, t.elapsed().as_secs_f32()); good.push(f); } for f in std::fs::read_dir(good[0].parent().unwrap()).unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "bin") && !good.contains(&p) { let _ = std::fs::remove_file(p); } } }
fn fetch(k: usize) -> (Square, bool) {
    let q = &KINDS[k]; let w = Why::of(q.why); let key = key(k);
    let n = SIDE * SIDE; let file = kept(k, key); if let Some(b) = file.as_ref().and_then(|f| std::fs::read(f).ok()).filter(|b| b.len() == n * 8) { return (Square::build(q.cell, q.grain, bytemuck::pod_collect_to_vec(&b[..n * 4]), bytemuck::pod_collect_to_vec(&b[n * 4..])), true); }
    // four places in each cell, or what is finer than a cell would come out as sand
    let next = AtomicUsize::new(0); let rows: Mutex<Vec<(usize, Vec<([u16; 2], [u8; 4])>)>> = Mutex::new(vec![]); std::thread::scope(|s| for _ in 0..crate::casts::hands() { s.spawn(|| { crate::casts::humble(true); loop { let y = next.fetch_add(1, SeqCst); if y >= SIDE { return; } let row = (0..SIDE).map(|x| { let mut o = [0f32; 6]; for i in 0..4 { let s = ask(q, &w, (x as f32 + 0.25 + 0.5 * (i & 1) as f32) * q.cell, (y as f32 + 0.25 + 0.5 * (i >> 1) as f32) * q.cell); for (a, b) in o.iter_mut().zip([s.0, s.1[0], s.1[1], s.1[2], s.2, s.3]) { *a += 0.25 * b; } } ([half(o[0].clamp(-MOST, MOST)), half(o[4].clamp(0.0, 1.0))], [o[1], o[2], o[3], o[5]].map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)) }).collect(); rows.lock().unwrap().push((y, row)); } }); });
    let mut rows = rows.into_inner().unwrap(); rows.sort_by_key(|r| r.0); let (shape, look): (Vec<[u16; 2]>, Vec<[u8; 4]>) = rows.into_iter().flat_map(|r| r.1).unzip();
    if let Some(f) = file { let _ = std::fs::create_dir_all(f.parent().unwrap()); let mut b: Vec<u8> = bytemuck::cast_slice(&shape).to_vec(); b.extend_from_slice(bytemuck::cast_slice(&look)); let t = f.with_extension(format!("{}", std::process::id())); if std::fs::write(&t, b).is_ok() { let _ = std::fs::rename(&t, &f); } } (Square::build(q.cell, q.grain, shape, look), false)
}

/// the squares on the card, for one engine
pub struct Card { shape: wgpu::Texture, look: wgpu::Texture, views: [wgpu::TextureView; 2], smp: wgpu::Sampler, heads: wgpu::Buffer, /// which lie there, and which is on its way: how many rows of its copies are sent
    pub laid: u32, going: Option<(usize, usize)> }
/// group 0 of the engine: thickness and clearness, colour and wetness, how they are read, the heads
pub const AT: [u32; 4] = [14, 15, 16, 17];
/// so many rows a frame (8 kB each)
const ROWS: usize = 128;
impl Card {
    pub fn new(g: &crate::gpu::Gpu) -> Card {
        let t = |f| g.dev.create_texture(&wgpu::TextureDescriptor { label: Some("coverings"), size: wgpu::Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: COUNT as u32 }, mip_level_count: MIPS as u32, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: f, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2Array) }); let v = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }); let (shape, look) = (t(wgpu::TextureFormat::Rg16Float), t(wgpu::TextureFormat::Rgba8UnormSrgb)); let views = [v(&shape), v(&look)];
        let l = wgpu::FilterMode::Linear; Card { views, shape, look, smp: g.dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: l, min_filter: l, mipmap_filter: wgpu::MipmapFilterMode::Linear, ..Default::default() }), heads: g.zeros((COUNT * std::mem::size_of::<Head>()) as u64, wgpu::BufferUsages::UNIFORM), laid: 0, going: None }
    }
    pub fn layout(vis: wgpu::ShaderStages) -> Vec<(u32, wgpu::ShaderStages, wgpu::BindingType)> { let t = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }; vec![(AT[0], vis, t), (AT[1], vis, t), (AT[2], vis, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)), (AT[3], vis, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })] }
    pub fn entries(&self) -> [wgpu::BindGroupEntry<'_>; 4] { [wgpu::BindGroupEntry { binding: AT[0], resource: wgpu::BindingResource::TextureView(&self.views[0]) }, wgpu::BindGroupEntry { binding: AT[1], resource: wgpu::BindingResource::TextureView(&self.views[1]) }, wgpu::BindGroupEntry { binding: AT[2], resource: wgpu::BindingResource::Sampler(&self.smp) }, wgpu::BindGroupEntry { binding: AT[3], resource: self.heads.as_entire_binding() }] }
    /// is one half way there?
    pub fn busy(&self) -> bool { self.going.is_some() }
    /// sends some rows of what is ready and wanted; Some(k): covering k lies there now, and the walls that carry it are to be made anew
    pub fn send(&mut self, g: &crate::gpu::Gpu, set: u32) -> Option<usize> {
        let (k, from) = match self.going { Some(x) => x, None => ((0..COUNT).find(|k| (set & !self.laid) >> k & 1 == 1 && get(*k).is_some())?, 0) }; let s = get(k)?; let (mut l, mut y) = (0, from); while l < MIPS && y >= SIDE >> l { y -= SIDE >> l; l += 1; }
        if l < MIPS { let m = SIDE >> l; let n = ROWS.min(m - y); let mut put = |t: &wgpu::Texture, b: &[u8]| g.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: t, mip_level: l as u32, origin: wgpu::Origin3d { x: 0, y: y as u32, z: k as u32 }, aspect: wgpu::TextureAspect::All }, b, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(m as u32 * 4), rows_per_image: None }, wgpu::Extent3d { width: m as u32, height: n as u32, depth_or_array_layers: 1 }); put(&self.shape, bytemuck::cast_slice(&s.shape[l][y * m..(y + n) * m])); put(&self.look, bytemuck::cast_slice(&s.look[l][y * m..(y + n) * m])); self.going = Some((k, from + n)); return None; }
        g.queue.write_buffer(&self.heads, (k * std::mem::size_of::<Head>()) as u64, bytemuck::bytes_of(&s.head)); self.laid |= 1 << k; self.going = None; Some(k)
    }
}
#[cfg(test)] mod tests { use super::*;
    /// COVERS_OUT=folder: pictures of the squares as they lie on the card
    #[test] fn squares() { let only = std::env::var("COVERS_ONLY").ok(); for (k, q) in KINDS.iter().enumerate() { if only.as_ref().is_some_and(|o| !o.split(',').any(|o| o == k.to_string())) { continue; } let t = std::time::Instant::now(); let (s, kept) = fetch(k); let h = &s.head; println!("{k:2} {:45} {:5.1} s{} {:7.4} to {:.4} m, slope {:.2}, sign {}, rank {:.2?}", q.name, t.elapsed().as_secs_f32(), if kept { " kept" } else { "" }, h.lo, h.hi, h.slope, h.sign, [h.rank[2], h.rank[7], h.rank[13]]); if let Ok(d) = std::env::var("COVERS_OUT") { s.picture(&std::path::Path::new(&d).join(format!("c{k:02}.ppm"))); } } }
    #[test] fn halves() { for x in [0.0, 0.1234, -0.0301, 1.0, 0.00003, -0.29, 0.00000012] { let e = (whole(half(x)) - x).abs(); assert!(e <= x.abs() * 0.0006 + 4e-8, "{x} {e}"); } }
}
