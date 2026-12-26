//! A development tool: nothing may float. The cave as the shaders see it, relief and coverings and grown bodies and all, is asked for on a fine grid in a cube round a place; every piece of it that is joined to nothing else is told: how large, where, of what, how far from the rest.
//! lossy2 isles --scene caves --seed 7 --pos x,y,z[;x,y,z..] --half 3.8 --cell 30 (mm). NOCOAT=1 without coverings, NOBODY=1 without grown bodies.
use super::*;
const ASK: &str = "
struct Ig { lo: vec4f, n: vec4u }
@group(1) @binding(0) var<uniform> ig: Ig;
@group(1) @binding(1) var<storage, read_write> io: array<u32>;
@compute @workgroup_size(4, 4, 4) fn isles(@builtin(global_invocation_id) g0: vec3u) {
  let g = g0 + vec3u(0u, 0u, ig.n.w); if (any(g >= ig.n.xyz)) { return; }
  FOOT_ = ig.lo.w; let h = map(ig.lo.xyz + vec3f(g) * ig.lo.w);
  var c = 0.0; var k = 63u;
  //CAST c = covA_; if (covN_ > 0) { var most = 0.0; for (var i = 0; i < covN_; i++) { if (covF_[i] > most) { most = covF_[i]; k = covK_[i]; } } }
  io[g.x + ig.n.x * (g.y + ig.n.y * g.z)] = u32(clamp(h.d * 2000.0 + 8192.0, 0.0, 16383.0)) | (min(h.mat & 0x7fffffffu, 63u) << 14u) | (select(0u, 1u, h.mat >= 0x80000000u) << 20u) | (k << 21u) | (u32(clamp(c, 0.0, 1.0) * 15.0) << 27u);
}";
pub struct Isle { pub n: usize, pub mid: Vec3, pub size: Vec3, pub gap: f32, pub mat: u32, pub grown: bool, pub coat: u32, pub coated: f32 }
impl Engine {
    /// the pieces that are joined to nothing, the largest first, and how much of the cube is solid
    /// and the wafers: litres of bare rock thinner than four cells with air on both sides (sideways only: the lip of a bed may be thin), and the middle of the largest
    pub fn isles(&mut self, eye: Vec3, half: f32, cell: f32) -> (Vec<Isle>, f32, (f32, Vec3, f32)) {
        self.field = None; self.plans = None; let t0 = std::time::Instant::now(); let long = std::env::var("GROW").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
        while self.field.is_none() || (!self.grown() && t0.elapsed().as_secs() < long) { self.want_field(eye); self.receive(eye); let _ = self.g.dev.poll(wgpu::PollType::Poll); std::thread::sleep(std::time::Duration::from_millis(2)); }
        let n = ((half * 2.0 / cell) as usize).next_multiple_of(4); let lo = eye - Vec3::splat(half); let g = self.g.clone(); let us = wgpu::BufferUsages::STORAGE; let c = wgpu::ShaderStages::COMPUTE;
        let ty = |t| wgpu::BindingType::Buffer { ty: t, has_dynamic_offset: false, min_binding_size: None }; let l = g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: c, ty: ty(wgpu::BufferBindingType::Uniform), count: None }, wgpu::BindGroupLayoutEntry { binding: 1, visibility: c, ty: ty(wgpu::BufferBindingType::Storage { read_only: false }), count: None }] });
        let bodies = self.scene.bodies(); let src = crate::gpu::compose("isles", &self.scene.source(), &["@", "field.wgsl"], bodies) + &if bodies { ASK.replace("//CAST ", "") } else { ASK.into() };
        let m = g.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("isles"), source: wgpu::ShaderSource::Wgsl(src.into()) }); let pl = g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&self.fields), Some(&l)], ..Default::default() });
        let pipe = g.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("isles"), layout: Some(&pl), module: &m, entry_point: Some("isles"), compilation_options: Default::default(), cache: None });
        let out = g.zeros((n * n * n * 4) as u64, us | wgpu::BufferUsages::COPY_SRC); let deep = 16u32;
        // thin slices, one after another: the card is never held for long
        for z in (0..n as u32).step_by(deep as usize) { #[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct U { lo: [f32; 4], n: [u32; 4] }
            let ub = g.buf(&[U { lo: [lo.x, lo.y, lo.z, cell], n: [n as u32, n as u32, n as u32, z] }], wgpu::BufferUsages::UNIFORM); let bg = g.bind(&l, &[&ub, &out]); let mut e = g.dev.create_command_encoder(&Default::default());
            { let mut p = e.begin_compute_pass(&Default::default()); p.set_pipeline(&pipe); p.set_bind_group(0, &self.field.as_ref().unwrap().bg, &[]); p.set_bind_group(1, &bg, &[]); p.dispatch_workgroups(n as u32 / 4, n as u32 / 4, deep / 4); } g.queue.submit([e.finish()]); let _ = g.dev.poll(wgpu::PollType::wait_indefinitely()); }
        let v: Vec<u32> = bytemuck::cast_slice(&g.read(&out)).to_vec(); let d = |i: usize| ((v[i] & 16383) as f32 - 8192.0) / 2000.0;
        // CUT=file: five level slices in millimetres, first as the shaders see it, then the plain solids without relief
        if let Ok(f) = std::env::var("CUT") { let near: Vec<Prim> = self.field.as_ref().unwrap().plan.prims.iter().filter(|q| q.op != 2 && (q.lo - 1.5).cmplt(eye + half).all() && (q.hi + 1.5).cmpgt(eye - half).all()).copied().collect(); let mut o: Vec<i16> = vec![n as i16]; let cut: Vec<usize> = (0..5).flat_map(|k| { let y = n / 10 + n * k / 5; (0..n * n).map(move |i| i % n + n * (y + n * (i / n))) }).collect(); o.extend(cut.iter().map(|&i| (d(i) * 1000.0) as i16)); o.extend(cut.iter().map(|&i| (crate::sdf::map(&near, self.env.solid, lo + vec3((i % n) as f32, (i / n % n) as f32, (i / n / n) as f32) * cell).0.clamp(-4.0, 4.0) * 1000.0) as i16)); let _ = std::fs::write(f, bytemuck::cast_slice::<i16, u8>(&o)); }
        // joined is what is solid, or as good as: a neck thinner than the grid still counts
        let near = cell * 0.35; let mut mark = vec![0u32; v.len()]; let mut stack: Vec<usize> = vec![]; let step = |i: usize| { let (x, y, z) = (i % n, i / n % n, i / n / n); [(x > 0).then(|| i - 1), (x + 1 < n).then(|| i + 1), (y > 0).then(|| i - n), (y + 1 < n).then(|| i + n), (z > 0).then(|| i - n * n), (z + 1 < n).then(|| i + n * n)] };
        for i in 0..v.len() { let (x, y, z) = (i % n, i / n % n, i / n / n); if (x == 0 || y == 0 || z == 0 || x + 1 == n || y + 1 == n || z + 1 == n) && d(i) < near && mark[i] == 0 { mark[i] = 1; stack.push(i); while let Some(q) = stack.pop() { for j in step(q).into_iter().flatten() { if mark[j] == 0 && d(j) < near { mark[j] = 1; stack.push(j); } } } } }
        let mut all = vec![]; let mut next = 2; for i in 0..v.len() { if mark[i] != 0 || d(i) >= 0.0 { continue; }
            mark[i] = next; stack.push(i); let mut own = vec![]; while let Some(q) = stack.pop() { own.push(q); for j in step(q).into_iter().flatten() { if mark[j] == 0 && d(j) < near { mark[j] = next; stack.push(j); } } } next += 1;
            let at = |q: usize| vec3((q % n) as f32, (q / n % n) as f32, (q / n / n) as f32); let (mut a, mut b) = (Vec3::splat(1e9), Vec3::splat(-1e9)); for q in &own { a = a.min(at(*q)); b = b.max(at(*q)); }
            // how far to the rest: shells of the grid round some of its cells
            let mut gap = 99.0f32; for q in own.iter().step_by((own.len() / 40).max(1)) { let c = at(*q).as_ivec3(); let r = 10; for z in -r..=r { for y in -r..=r { for x in -r..=r { let p = c + glam::ivec3(x, y, z); if p.min_element() < 0 || p.max_element() >= n as i32 { continue; } if mark[p.x as usize + n * (p.y as usize + n * p.z as usize)] == 1 { gap = gap.min((x * x + y * y + z * z) as f32); } } } } }
            let mut mats: HashMap<(u32, bool, u32), usize> = HashMap::new(); let mut cov = 0.0; for q in &own { *mats.entry((v[*q] >> 14 & 63, v[*q] >> 20 & 1 == 1, v[*q] >> 21 & 63)).or_default() += 1; cov += (v[*q] >> 27) as f32 / 15.0; } let w = *mats.iter().max_by_key(|m| m.1).unwrap().0;
            let solid = own.iter().filter(|q| d(**q) < 0.0).count(); all.push(Isle { n: solid, mid: lo + (a + b) * 0.5 * cell, size: (b - a + 1.0) * cell, gap: gap.sqrt() * cell, mat: w.0, grown: w.1, coat: w.2, coated: cov / own.len() as f32 }); }
        let litre = cell * cell * cell * 1000.0; let bare = |i: usize| d(i) < 0.0 && v[i] >> 20 & 1 == 0 && matches!(v[i] >> 14 & 63, 1 | 9 | 15 | 26 | 27); let mut thin = vec![false; v.len()]; for i in 0..v.len() { if !bare(i) { continue; } for s in [1usize, n * n] { let c = if s == 1 { i % n } else { i / n / n }; if c < 5 || c + 5 >= n { continue; } let a = (1..5).find(|k| d(i - k * s) > 0.0); let b = (1..5).find(|k| d(i + k * s) > 0.0); if let (Some(a), Some(b)) = (a, b) { if a + b < 6 { thin[i] = true; } } } }
        let mut wafer = (0.0f32, Vec3::ZERO, 0.0f32); let mut seen = vec![false; v.len()]; for i in 0..v.len() { if !thin[i] || seen[i] { continue; } seen[i] = true; stack.push(i); let mut own = vec![]; while let Some(q) = stack.pop() { own.push(q); for j in step(q).into_iter().flatten() { if thin[j] && !seen[j] { seen[j] = true; stack.push(j); } } } if own.len() < 12 { continue; } let l = own.len() as f32 * litre; wafer.0 += l; if l > wafer.2 { wafer.2 = l; let m: Vec3 = own.iter().map(|q| vec3((q % n) as f32, (q / n % n) as f32, (q / n / n) as f32)).sum(); wafer.1 = lo + m / own.len() as f32 * cell; } }
        all.sort_by_key(|i| std::cmp::Reverse(i.n)); let s = mark.iter().filter(|m| **m == 1).count() as f32 / v.len() as f32; (all, s, wafer)
    }
    /// the plain solids round a place, without relief: how far each skin is off, and what they make together
    pub fn solids(&self, p: Vec3, far: f32) -> String { let f = self.field.as_ref().unwrap(); let near: Vec<Prim> = f.plan.prims.iter().filter(|q| p.cmpgt(q.lo - 1.5).all() && p.cmplt(q.hi + 1.5).all()).copied().collect(); let mut o = format!("      together {:.3}", crate::sdf::map(&near, self.env.solid, p).0); let mut v: Vec<(f32, &Prim)> = near.iter().filter(|q| q.op != 2).map(|q| (crate::sdf::prim(q, p), q)).filter(|q| q.0.abs() < far).collect(); v.sort_by(|a, b| a.0.abs().total_cmp(&b.0.abs())); for (e, q) in v.iter().take(9) { o += &format!("\n      {e:6.3} op {} kind {} mat {} layer {} blend {:.2} round {:.2} size {:.2} at {:.2} rot {:.2} par {:.2}", q.op, q.kind, q.mat, q.layer, q.blend, q.round, q.size, q.pos, q.rot, q.par); } o }
}
