use super::*;
use crate::{ gpu::{ Gpu, shader }, plan::{ Light, Plan }};
use glam::{ Mat4, Vec4 };
use wgpu::{ BufferUsages as Usage, ShaderStages as Stage, Buffer, BindGroup, ComputePipeline };

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Object {
    origin: Vec4, center: Vec4, extent: Vec4, sizes: [u32; 4],
    lights: [Light; 4],
}

// Orthographic optical depth from the skylight. Integrate it once, from
// the tips down to the stone. Only terminal splats contribute to it.
const N: usize = 128;
const HEIGHT: usize = 32;
fn shadow(tree: &Tree) -> Vec<f32> {
    let h = tree.header;
    let mut map = vec![0.; N * N * HEIGHT];
    let scale = vec3(N as f32, HEIGHT as f32, N as f32) / (h.hi - h.lo);
    for (k, links) in tree.knots.iter().zip(&tree.children) {
        if links[1] != 0 { continue }
        let c = (k.p - h.lo) * scale;
        let y = c.y.clamp(0., (HEIGHT - 1) as f32) as usize;
        let q = Mat4::from_quat(glam::Quat::from_array(k.q));
        let dx = k.axes * q.row(0).truncate() * scale.x;
        let dz = k.axes * q.row(2).truncate() * scale.z;
        let a = dx.length_squared();
        let b = dz.length_squared();
        let cross = dx.dot(dz);
        let area = (a * b - cross * cross).max(0.).sqrt();
        let radius = ((a + b) * 0.5 + 0.36).sqrt().min(18.);
        let power = (area / radius.powi(2)).min(1.) * k.cover.clamp(0., 1.) * (1. - 0.6 * k.through.clamp(0., 1.));
        let range = |t: f32| ((t - 2.5 * radius).max(0.) as usize)..(((t + 2.5 * radius).ceil() as usize).min(N));
        for z in range(c.z) { for x in range(c.x) {
            let d = (x as f32 + 0.5 - c.x).powi(2) + (z as f32 + 0.5 - c.z).powi(2);
            map[(y * N + z) * N + x]+=power * (-0.5 * d / (radius * radius)).exp();
        } }
    }
    let mut sum = vec![0.; N * N];
    for layer in map.chunks_exact_mut(N * N).rev() {
        for (s, d) in sum.iter_mut().zip(layer) {
            let above = *s + 0.32* *d;
            *s+=*d;
            *d = (-0.65f32 * above).exp();
        }
    }
    map
}

// The GPU order is breadth first, even for a file whose siblings are
// interleaved with other generations. The original spare word is untouched.
fn levels(tree: &Tree) -> Result<(Vec<Knot>, Vec<[u32; 4]>), String> {
    let mut knots = Vec::with_capacity(tree.knots.len());
    let mut queue: Vec<_>=(0..tree.header.roots).map(|i|(i, 0u32)).collect();
    let mut levels = vec![];
    let mut groups = 0;
    while knots.len()<queue.len() {
        if levels.len()>=128 { return Err("tree deeper than 128 levels".into()) }
        let start = knots.len();
        let n = (queue.len() - start) as u32;
        levels.push([start as u32, n, groups, levels.len() as u32]);
        groups+=n.div_ceil(256);
        for j in start..queue.len() {
            let (i, parent) = queue[j];
            let mut k = tree.knots[i as usize];
            let [first, n] = tree.children[i as usize];
            k.spare = parent | if n == 0 { 1<<31 } else { 0 };
            knots.push(k);
            if n>0 { queue.extend((first..first + n).map(|child|(child, j as u32))); }
        }
    }
    Ok((knots, levels))
}

struct Resident {
    knots: Buffer, density: Buffer, levels: Vec<(u32, BindGroup)>, groups: u32, object: Buffer,
}
struct Scratch {
    n: u32, state: Buffer, hist: Buffer, indirect: Buffer, out: Buffer,
}
impl Scratch {
    fn new(g: &Gpu, n: u32) -> Self {
        let st = Usage::STORAGE;
        Self { n, state: g.zeros(n as u64 * 16, st), hist: g.zeros((n as u64 + 256 * 129) * 4, st),
            indirect: g.zeros(16 + 256 * 4, st|Usage::INDIRECT), out: g.zeros(n as u64 * 48, st) }
    }
}
pub struct Card {
    layout: wgpu::BindGroupLayout, level: wgpu::BindGroupLayout,
    cut: ComputePipeline, scan: ComputePipeline, base: ComputePipeline, scatter: ComputePipeline,
    render: wgpu::RenderPipeline,
    trees: Vec<(Stamp, Option<Resident>)>, scratch: Scratch,
    loading: Option<std::thread::JoinHandle<(Stamp, Option<Resident>)>>,
}
fn layout(g: &Gpu, types: &[wgpu::BufferBindingType]) -> wgpu::BindGroupLayout {
    let entries: Vec<_>=types.iter().enumerate().map(|(i, &ty)| wgpu::BindGroupLayoutEntry {
        binding: i as u32, visibility: Stage::COMPUTE, ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None }).collect();
    g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("trials"), entries: &entries })
}
impl Card {
    pub fn new(g: &Gpu) -> Self {
        use wgpu::BufferBindingType::*;
        let ro = Storage { read_only: true };
        let rw = Storage { read_only: false };
        let main = layout(g, &[Uniform, Uniform, ro, rw, rw, rw, rw, ro]);
        let level = layout(g, &[Uniform]);
        let pl = g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&main), Some(&level)], immediate_size: 0 });
        let src = shader("trials.wgsl");
        let module = |s: String|g.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("trials"), source: wgpu::ShaderSource::Wgsl(s.into()) });
        let m = module(src.clone());
        let compute = |name|g.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(name),
            layout: Some(&pl), module: &m, entry_point: Some(name),
            compilation_options: Default::default(),
            cache: g.cache() });
        let drawing = module(format!("{}\n{}", src.split("// Cut bindings").next().unwrap(), shader("trials_draw.wgsl")));
        let render = g.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("trial Gaussians"), layout: None, vertex: wgpu::VertexState { module: &drawing, entry_point: Some("vertex"),
                compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false), depth_compare: Some(wgpu::CompareFunction::Greater), stencil: Default::default(), bias: Default::default() }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &drawing, entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba16Float, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::COLOR })] }),
            multiview_mask: None, cache: g.cache() });
        Self { layout: main, level, cut: compute("cut"), scan: compute("scan"), base: compute("base"), scatter: compute("scatter"), render,
            trees: vec![], loading: None, scratch: Scratch::new(g, 1) }
    }
    fn upload(level: &wgpu::BindGroupLayout, g: &Gpu, s: &Spec) -> Result<Resident, String> {
        let t = s.load()?;
        let (data, ranges) = levels(&t)?;
        let density = g.buf(&shadow(&t), Usage::STORAGE);
        let knots = g.buf(&data, Usage::STORAGE);
        let mut groups = 0;
        let levels = ranges.iter().map(|r| {
            let n = r[1].div_ceil(256);
            groups+=n;
            (n, g.bind(level, &[&g.buf(&[*r], Usage::UNIFORM)]))
        }).collect();
        Ok(Resident { knots, density, levels, groups, object: g.zeros(std::mem::size_of::<Object>() as u64, Usage::UNIFORM) })
    }
    pub fn draw(&mut self, g: &Arc<Gpu>, interactive: bool, encoder: &mut wgpu::CommandEncoder, plan: &Plan,
        view: &Buffer, vp: Mat4, eye: Vec3,
        fwd: Vec3,
        ambient: f32, color: &wgpu::TextureView,
        depth: &wgpu::TextureView, times: Option<&wgpu::QuerySet>) {
        let mut shown = vec![];
        let planes = [vp.row(3) + vp.row(0), vp.row(3) - vp.row(0), vp.row(3) + vp.row(1), vp.row(3) - vp.row(1)];
        for item in &plan.trials {
            let c = item.center();
            let d = item.spec.size() * item.spec.scale() * 0.5;
            let dz = eye.z - c.z;
            if dz.abs()>14. || (eye.x - c.x).abs()>11. { continue }
            // A visitor standing in the end aisle can still see around
            // the edge of the partition. Test the four corners of the bed.
            let wall: f32 = if dz<0. { -3.1 } else if c.z< -0.1 { 5.4 } else { 14. };
            if dz.abs()>wall.abs() && [-d.x, d.x].into_iter().all(|dx|
                [-d.z, d.z].into_iter().all(|z| {
                    let x = c.x + dx + (eye.x - c.x - dx) * (wall - z) / (dz - z);
                    (x - item.aisle).abs()<5.1
                })) { continue }
            if planes.iter().any(|p|p.dot(c.extend(1.)) < -p.truncate().abs().dot(d)) { continue }
            shown.push((item, (c - eye).dot(fwd), d));
        }
        self.trees.retain(|(key, _)|plan.trials.iter().any(|t|t.spec.file == *key && (t.foot.z - eye.z).abs()<=14.));
        shown.sort_by(|a, b|b.1.total_cmp(&a.1));
        // Only one read and upload at a time. During play it runs off
        // the render thread. A requested still waits for all its trees.
        if self.loading.as_ref().is_some_and(|task|task.is_finished() || !interactive) {
            if let Ok(pair) = self.loading.take().unwrap().join() { self.trees.push(pair); }
        }
        for (item, _, _) in shown.iter().rev() {
            let s = item.spec.clone();
            if self.trees.iter().any(|(f, _)|f == &s.file) { continue }
            if self.loading.is_some() { break }
            let gpu = g.clone();
            let level = self.level.clone();
            let load = move || {
                let loaded = Self::upload(&level, &gpu, &s).map_err(|e|eprintln!("Trials: {}: {e}", s.name)).ok();
                (s.file.clone(), loaded)
            };
            if interactive {
                self.loading = Some(std::thread::spawn(load));
            } else { self.trees.push(load()); }
        }
        shown.retain(|(i, _, _)|self.trees.iter().any(|(f, t)|*f == i.spec.file && t.is_some()));
        let max = shown.iter().map(|(i, _, _)|i.spec.count()).max().unwrap_or(1);
        if self.scratch.n<max { self.scratch = Scratch::new(g, max) }
        let work = &self.scratch;
        for (j, (item, z, d)) in shown.iter().enumerate() {
            let s = &item.spec;
            let t = self.trees.iter().find(|(f, _)|*f == s.file).unwrap().1.as_ref().unwrap();
            let c = item.center();
            let mut lights: Vec<_>=plan.lights.iter().filter(|l|l.kind == 3 || l.pos.distance(c)<l.reach && (l.pos.z - c.z).abs()<5.).collect();
            let rank = |l: &Light|if l.kind == 3 { 0. } else { l.pos.distance_squared(c) / l.color.length().max(0.001) };
            lights.sort_by(|a, b|rank(a).total_cmp(&rank(b)));
            let mut obj = Object { origin: item.origin().extend(s.scale()), center: c.extend(*z), extent: d.extend(ambient),
                sizes: [s.count(), t.groups, lights.len().min(4) as u32, item.sink.to_bits()], lights: [Light::zeroed(); 4] };
            for (to, from) in obj.lights.iter_mut().zip(lights) { *to = *from; }
            g.queue.write_buffer(&t.object, 0, bytemuck::bytes_of(&obj));
            let bind = g.bind(&self.layout, &[view, &t.object, &t.knots, &work.state, &work.hist, &work.indirect, &work.out, &t.density]);
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("cut and sort"),
                    timestamp_writes: times.filter(|_|j == 0).map(|query_set|wgpu::ComputePassTimestampWrites { query_set,
                    beginning_of_pass_write_index: Some(18), end_of_pass_write_index: None }) });
                pass.set_pipeline(&self.cut);
                pass.set_bind_group(0, &bind, &[]);
                for (count, bg) in &t.levels {
                    pass.set_bind_group(1, bg, &[]);
                    pass.dispatch_workgroups(*count, 1, 1);
                }
                for (pipeline, count) in [(&self.scan, 256), (&self.base, 1), (&self.scatter, s.count().div_ceil(256))] {
                    pass.set_pipeline(pipeline);
                    pass.dispatch_workgroups(count, 1, 1);
                }
            }
            let draw = g.bind(&self.render.get_bind_group_layout(0), &[view, &t.object, &work.out, &t.density]);
            let load = wgpu::LoadOp::Load;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("trial Gaussians"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: color, depth_slice: None, resolve_target: None,
                    ops: wgpu::Operations { load, store: wgpu::StoreOp::Store }})],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: times.filter(|_|j + 1 == shown.len()).map(|query_set|wgpu::RenderPassTimestampWrites { query_set,
                    beginning_of_pass_write_index: None, end_of_pass_write_index: Some(19) }), ..Default::default() });
            pass.set_pipeline(&self.render);
            pass.set_bind_group(0, &draw, &[]);
            pass.draw_indirect(&work.indirect, 0);
        }
    }
}

#[cfg(test)]
impl Card {
    pub(super) fn results(&self, g: &Gpu) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        (g.read(&self.scratch.state), g.read(&self.scratch.indirect), g.read(&self.scratch.out))
    }
}
