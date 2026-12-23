//! Slow, true pictures of a scene: the target the splats are held to, and the way to judge a scene while it is being made.
use crate::{gpu::*, grid::Grid, plan::*, scenes::*};
#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct U { eye: Vec4, right: Vec4, up: Vec4, fwd: Vec4, res: [u32; 4], torch: Vec4, sky: Vec4, fog: Vec4, org: [i32; 4], dim: [u32; 4], cnt: [u32; 4] }
pub struct Shot { pub eye: Vec3, pub yaw: f32, pub pitch: f32, pub w: u32, pub h: u32, pub spp: u32, pub bounces: u32, pub fov: f32, pub torch: f32, pub ev: Option<f32>, pub reach: f32 }
pub fn plan(s: &dyn Scene, seed: u32, a: &Aabb) -> Plan { let mut p = Plan::default(); s.plan(seed, a, &mut p); p.finish(a); p }
/// one picture, ready to be taken anywhere: the solids round the eye, the shader text, the camera
pub struct Job { pub name: String, pub w: u32, pub h: u32, pub spp: u32, pub ev: f32, pub shader: String, prims: Vec<Prim>, cells: Vec<[u32; 2]>, idx: Vec<u32>, lights: Vec<Light>, waters: Vec<Water>, u: U }
impl Job {
    pub fn new(s: &dyn Scene, seed: u32, c: &Shot, name: &str) -> Job {
        let r = c.reach; let a = Aabb::around(c.eye, vec3(r, r.min(24.0), r)); let p = plan(s, seed, &a); let gr = Grid::build(&p.prims, &a); let env = s.env();
        let mut li = p.lights.clone(); li.sort_by(|x, y| x.pos.distance_squared(c.eye).total_cmp(&y.pos.distance_squared(c.eye))); li.truncate(48);
        let f = vec3(-c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), -c.yaw.cos() * c.pitch.cos()); let ri = f.cross(Vec3::Y).normalize(); let up = ri.cross(f); let th = (c.fov.to_radians() * 0.5).tan();
        println!("{name}: {} solids, {} in the fullest cell, {} lights, {} waters", p.prims.len(), gr.fullest(), li.len(), p.waters.len());
        let u = U { eye: c.eye.extend(th), right: ri.extend(0.0), up: up.extend(0.0), fwd: f.extend(c.bounces as f32), res: [c.w, c.h, 0, 0], torch: env.torch.extend(env.torch_power * c.torch), sky: env.sky.extend(env.ambient), fog: env.fog.extend(env.fog_density), org: [gr.org[0], gr.org[1], gr.org[2], 0], dim: [gr.dim[0], gr.dim[1], gr.dim[2], env.solid as u32], cnt: [p.prims.len() as u32, li.len() as u32, p.waters.len() as u32, 0] };
        Job { name: name.into(), w: c.w, h: c.h, spp: c.spp, ev: c.ev.unwrap_or(f32::NAN), shader: [shader("prim.wgsl"), shader("common.wgsl"), shader(s.shader())].join("\n"), prims: p.prims, cells: gr.cells, idx: gr.idx, lights: li, waters: p.waters, u }
    }
    pub fn write(&self, o: &mut Vec<u8>) { let mut put = |b: &[u8]| { o.extend((b.len() as u64).to_le_bytes()); o.extend(b); }; put(b"LOSSY2"); put(self.name.as_bytes()); put(bytemuck::cast_slice(&[self.w, self.h, self.spp, self.ev.to_bits()])); put(self.shader.as_bytes()); put(bytemuck::cast_slice(&self.prims)); put(bytemuck::cast_slice(&self.cells)); put(bytemuck::cast_slice(&self.idx)); put(bytemuck::cast_slice(&self.lights)); put(bytemuck::cast_slice(&self.waters)); put(bytemuck::bytes_of(&self.u)); }
    pub fn read(d: &[u8], at: &mut usize) -> Option<Job> {
        let mut get = || -> Option<&[u8]> { let n = u64::from_le_bytes(d.get(*at..*at + 8)?.try_into().ok()?) as usize; let r = d.get(*at + 8..(*at + 8).checked_add(n)?)?; *at += 8 + n; Some(r) }; fn v<T: bytemuck::Pod>(b: &[u8]) -> Vec<T> { bytemuck::pod_collect_to_vec(b) }
        if get()? != b"LOSSY2" { return None; } let name = String::from_utf8_lossy(get()?).into_owned(); let q: Vec<u32> = v(get()?); let shader = String::from_utf8_lossy(get()?).into_owned(); let (prims, cells, idx, lights, waters) = (v(get()?), v(get()?), v(get()?), v(get()?), v(get()?)); let u = *v::<U>(get()?).first()?;
        Some(Job { name, w: q[0].min(3840), h: q[1].min(2160), spp: q[2].min(4096), ev: f32::from_bits(q[3]), shader, prims, cells, idx, lights, waters, u })
    }
    /// strip: lines per submission; rest: milliseconds of rest between submissions, so that other work on the card is not starved
    pub fn render(&self, g: &Gpu, strip: u32, rest: u64) -> Result<Vec<u8>, String> {
        let src = [self.shader.as_str(), &shader("trace.wgsl")].join("\n"); let pipe = g.compute(&src, "main")?; let st = wgpu::BufferUsages::STORAGE; let acc = g.zeros((self.w * self.h * 16) as u64, st); let (b1, b2, b3, b4, b5) = (g.buf(&self.prims, st), g.buf(&self.cells, st), g.buf(&self.idx, st), g.buf(&self.lights, st), g.buf(&self.waters, st));
        for n in 0..self.spp { let mut y = 0; while y < self.h { let mut u = self.u; u.res[2] = y; u.res[3] = n; let ub = g.buf(&[u], wgpu::BufferUsages::UNIFORM); let bg = g.bind(&pipe.get_bind_group_layout(0), &[&ub, &b1, &b2, &b3, &b4, &b5, &acc]); let mut e = g.dev.create_command_encoder(&Default::default());
            { let mut q = e.begin_compute_pass(&Default::default()); q.set_pipeline(&pipe); q.set_bind_group(0, &bg, &[]); q.dispatch_workgroups(self.w.div_ceil(8), strip.div_ceil(8), 1); } g.queue.submit([e.finish()]); y += strip; let _ = g.dev.poll(wgpu::PollType::wait_indefinitely()); if rest > 0 { std::thread::sleep(std::time::Duration::from_millis(rest)); } } }
        let raw = g.read(&acc); let v: &[f32] = bytemuck::cast_slice(&raw); let k = 1.0 / self.spp as f32; let px: Vec<Vec3> = v.chunks(4).map(|q| vec3(q[0], q[1], q[2]) * k).collect(); Ok(develop(&px, self.w as usize, self.h as usize, if self.ev.is_nan() { None } else { Some(self.ev) }))
    }
}
/// a photograph from light: exposure for the lit part of the picture, a little glare, a film curve
pub fn develop(px: &[Vec3], w: usize, h: usize, ev: Option<f32>) -> Vec<u8> {
    let l = |c: Vec3| c.dot(vec3(0.2126, 0.7152, 0.0722)); let mut v: Vec<f32> = px.iter().map(|c| l(*c)).collect(); v.sort_by(f32::total_cmp); let hi = v[(v.len() as f32 * 0.92) as usize].max(1e-4); let ex = ev.map(|e| 2f32.powf(e)).unwrap_or((0.42 / hi).clamp(0.05, 60.0));
    let mut g: Vec<Vec3> = px.iter().map(|c| { let b = l(*c) * ex; *c * ex * ((b - 1.2).max(0.0) / b.max(1e-4)).min(1.0) }).collect(); let r = (h as f32 * 0.012).max(1.0) as i32; let mut t = g.clone(); // glare
    for _ in 0..3 { for (sx, sy) in [(1i32, 0i32), (0, 1)] { for y in 0..h as i32 { let mut s = Vec3::ZERO; let _ = y; for x in 0..w as i32 { if x == 0 || sy == 1 { s = Vec3::ZERO; for q in -r..=r { let (a, b) = ((x + q * sx).clamp(0, w as i32 - 1), (y + q * sy).clamp(0, h as i32 - 1)); s += g[(a + b * w as i32) as usize]; } } else { let (a, b) = ((x + r).min(w as i32 - 1), (x - r - 1).max(0)); s += g[(a + y * w as i32) as usize] - g[(b + y * w as i32) as usize]; } t[(x + y * w as i32) as usize] = s / (2 * r + 1) as f32; } } std::mem::swap(&mut g, &mut t); } }
    px.iter().zip(&g).flat_map(|(c, b)| { let x = *c * ex + *b * 0.10; let m = film(x); [m.x, m.y, m.z].map(|q| (q.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8) }).collect()
}
fn film(x: Vec3) -> Vec3 { // soft shoulder that lets bright colours go pale, as film does
    let m = Mat3::from_cols(vec3(0.8424, 0.0423, 0.0424), vec3(0.0784, 0.8784, 0.0784), vec3(0.0792, 0.0793, 0.8791)); let mi = Mat3::from_cols(vec3(1.1969, -0.0529, -0.0530), vec3(-0.0980, 1.1519, -0.0980), vec3(-0.0990, -0.0990, 1.1511)); let v = (m * x).max(Vec3::splat(1e-10));
    let q = |a: f32| { let t = ((a.log2() + 12.47393) / 16.5).clamp(0.0, 1.0); let t2 = t * t; let t4 = t2 * t2; 15.5 * t4 * t2 - 40.14 * t4 * t + 31.96 * t4 - 6.868 * t2 * t + 0.4298 * t2 + 0.1191 * t - 0.00232 }; let o = mi * vec3(q(v.x), q(v.y), q(v.z)); let o = o.max(Vec3::ZERO).powf(1.15); let l = o.dot(vec3(0.2126, 0.7152, 0.0722)); (Vec3::splat(l) + (o - l) * 1.12).max(Vec3::ZERO).powf(2.2)
}
pub fn save(path: &str, w: u32, h: u32, rgb: &[u8]) { if let Some(d) = std::path::Path::new(path).parent() { let _ = std::fs::create_dir_all(d); } let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w, h); e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight); e.write_header().unwrap().write_image_data(rgb).unwrap(); }
/// a surveyor's section through the scene, for judging a layout: open space light, rock dark, one colour per material at the edge. up = 'y' is a floor plan at height c.y, 'z' an upright section
pub fn map(s: &dyn Scene, seed: u32, c: Vec3, size: f32, px: u32, upright: bool) -> Vec<u8> {
    let env = s.env(); let ext = if upright { vec3(size * 0.5, size * 0.5, 0.3) } else { vec3(size * 0.5, 0.3, size * 0.5) }; let a = Aabb::around(c, ext + 1.0); let p = plan(s, seed, &a); let gr = Grid::build(&p.prims, &a); let mut o = Vec::with_capacity((px * px * 3) as usize);
    for y in 0..px { for x in 0..px { let (u, v) = ((x as f32 + 0.5) / px as f32 - 0.5, (y as f32 + 0.5) / px as f32 - 0.5); let w = if upright { c + vec3(u * size, -v * size, 0.0) } else { c + vec3(u * size, 0.0, v * size) };
        let q = [(w.x / 2.0).floor() as i32 - gr.org[0], (w.y / 2.0).floor() as i32 - gr.org[1], (w.z / 2.0).floor() as i32 - gr.org[2]]; let k = (q[0].clamp(0, gr.dim[0] as i32 - 1) as u32 + gr.dim[0] * (q[1].clamp(0, gr.dim[1] as i32 - 1) as u32 + gr.dim[1] * q[2].clamp(0, gr.dim[2] as i32 - 1) as u32)) as usize; let l: Vec<Prim> = (0..gr.cells[k][1]).map(|i| p.prims[gr.idx[(gr.cells[k][0] + i) as usize] as usize]).collect();
        let (d, m) = crate::sdf::map(&l, env.solid, w); let h = hash(&[m, 3]); let t = [(h & 255) as f32, (h >> 8 & 255) as f32, (h >> 16 & 255) as f32]; let e = (1.0 - d.abs() / (size / px as f32 * 1.6)).clamp(0.0, 1.0); let b = if d > 0.0 { 205.0 } else { 38.0 }; for i in 0..3 { o.push((b + (t[i] - b) * e) as u8); } } } o
}
