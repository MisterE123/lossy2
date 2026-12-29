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
fn visible(vp: Mat4, lo:Vec3, hi:Vec3) -> bool {
    let c=((lo+hi)*0.5).extend(1.);
    let d=(hi-lo)*0.5;
    [vp.row(3)+vp.row(0),vp.row(3)-vp.row(0),vp.row(3)+vp.row(1),vp.row(3)-vp.row(1)]
        .iter().all(|p|p.dot(c)>=-p.truncate().abs().dot(d))
}
fn texture(g:&Gpu,layout:&wgpu::BindGroupLayout,view:&wgpu::TextureView) -> BindGroup {
    g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None,layout,entries:&[
        wgpu::BindGroupEntry {binding:0,resource:wgpu::BindingResource::TextureView(view)}] })
}
pub struct Card {
    ground: Vec<(u32,Resident)>, caster: wgpu::RenderPipeline, lamp: wgpu::BindGroupLayout,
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
        let lamp=g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {label:None,entries:&[
            wgpu::BindGroupLayoutEntry {binding:0,visibility:Stage::COMPUTE,count:None,
                ty:wgpu::BindingType::Texture {sample_type:wgpu::TextureSampleType::Depth,
                    view_dimension:wgpu::TextureViewDimension::D2,multisampled:false}}]});
        let pl = g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&main), Some(&level),Some(&lamp)], immediate_size: 0 });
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
        let m_shadow=module(shader("ground_shadow.wgsl"));
        let caster=g.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label:Some("ground shadow"),layout:None,vertex:wgpu::VertexState {module:&m_shadow,entry_point:Some("vertex"),
                compilation_options:Default::default(),buffers:&[]},
            primitive:wgpu::PrimitiveState {topology:wgpu::PrimitiveTopology::TriangleStrip,..Default::default()},
            depth_stencil:Some(wgpu::DepthStencilState {format:wgpu::TextureFormat::Depth32Float,
                depth_write_enabled:Some(true),depth_compare:Some(wgpu::CompareFunction::Greater),stencil:Default::default(),bias:Default::default()}),
            multisample:Default::default(),fragment:Some(wgpu::FragmentState {module:&m_shadow,entry_point:Some("fragment"),
                compilation_options:Default::default(),targets:&[]}),multiview_mask:None,cache:g.cache()});
        Self { ground:vec![],caster,lamp,layout: main, level, cut: compute("cut"), scan: compute("scan"), base: compute("base"), scatter: compute("scatter"), render,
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
        depth: &wgpu::TextureView, lamp:&wgpu::TextureView, rock:&wgpu::TextureView, times: Option<&wgpu::QuerySet>) {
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
            self.paint(g,encoder,t,view,&obj,color,depth,lamp,rock,times,j,shown.len());
        }
    }
    // Ground is already in breadth-first order. Keep it in world space.
    fn plant(&self, g: &Gpu, grove: &growth::Grove) -> Resident {
        let mut groups=0;
        let mut first=0;
        let knots=g.dev.create_buffer(&wgpu::BufferDescriptor {
            label:Some("grown knots"),size:grove.len() as u64*40,
            usage:Usage::STORAGE,mapped_at_creation:true,
        });
        // Fill the initial mapping directly, without a second set of
        // per-level staging buffers living until the next submission.
        let mut bytes=knots.slice(..).get_mapped_range_mut().unwrap();
        let levels=grove.layers.iter().enumerate().filter(|(_,l)|!l.is_empty()).map(|(j,l)| {
            let start=first as usize*40;
            bytes.slice(start..start+40*l.len()).copy_from_slice(bytemuck::cast_slice(l));
            let range=[first,l.len() as u32,groups,j as u32];
            let n=range[1].div_ceil(256);
            groups+=n;
            first+=range[1];
            (n,g.bind(&self.level,&[&g.buf(&[range],Usage::UNIFORM)]))
        }).collect();
        drop(bytes);
        knots.unmap();
        let density=g.buf(&grove.shade,Usage::STORAGE);
        Resident { knots,density,levels,groups,object:g.zeros(std::mem::size_of::<Object>() as u64,Usage::UNIFORM) }
    }

    pub fn prepare(&mut self,g:&Gpu,plan:&Plan,eye:Vec3) {
        let mut near:Vec<_>=plan.groves.iter().map(|s|(eye.distance(eye.clamp(s.lo,s.hi)),s))
            .filter(|(d,_)|*d<26.).collect();
        near.sort_by(|a,b|a.0.total_cmp(&b.0));
        // Share a byte budget. Three full openings fit, or more small
        // stands. The largest sort scratch is shared across them.
        let mut left=growth::RESIDENT_BYTES;
        near.retain(|(_,s)| {
            let size=40*s.len()+8*s.shade.len()+1024;
            if size>left {return false}
            left-=size;
            true
        });
        self.ground.retain(|(key,_)|near.iter().any(|(_,s)|s.key==*key));
        for (_,s) in near {
            if !self.ground.iter().any(|(key,_)|s.key==*key) {
                let t=self.plant(g,s);
                self.ground.push((s.key,t));
            }
        }
    }

    pub fn cast(&self,g:&Gpu,pass:&mut wgpu::RenderPass<'_>,plan:&Plan,view:&Buffer,eye:Vec3,vp:Mat4,torch:Mat4) {
        for s in &plan.groves {
            let Some((_,t))=self.ground.iter().find(|(key,_)|*key==s.key) else {continue};
            // A caster must intersect the beam and the hull of the
            // visible receivers and torch. Allow for the hand offset.
            if eye.distance(eye.clamp(s.lo,s.hi))>10. || !s.bounds.iter().any(|&(lo,hi)|
                eye.distance(eye.clamp(lo,hi))<10. && visible(torch,lo,hi)
                && visible(vp,lo-0.4,hi+0.4)) {continue}
            let bind=g.bind(&self.caster.get_bind_group_layout(0),&[view,&t.knots]);
            pass.set_pipeline(&self.caster);
            pass.set_bind_group(0,&bind,&[]);
            // Use the same pinnae, clods and tufts at the intermediate cut.
            pass.draw(0..4,0..(s.layers[0].len()+s.layers[1].len()) as u32);
        }
    }

    pub fn garden(&mut self,g:&Gpu,encoder:&mut wgpu::CommandEncoder,plan:&Plan,view:&Buffer,
        vp:Mat4,eye:Vec3,fwd:Vec3,ambient:f32,color:&wgpu::TextureView,depth:&wgpu::TextureView,
        lamp:&wgpu::TextureView,rock:&wgpu::TextureView,times:Option<&wgpu::QuerySet>) {
        let mut shown:Vec<_>=plan.groves.iter().filter_map(|s| {
            let (_,t)=self.ground.iter().find(|(key,_)|*key==s.key)?;
            if !visible(vp,s.lo,s.hi) || !s.bounds.iter().any(|&(lo,hi)|
                eye.distance(eye.clamp(lo,hi)) < 25. && visible(vp,lo,hi)) {return None}
            let c=(s.lo+s.hi)*0.5;
            Some((s,t,c,(c-eye).dot(fwd)))
        }).collect();
        shown.sort_by(|a,b|b.3.total_cmp(&a.3));
        let max=shown.iter().map(|(s,..)|s.len() as u32).max().unwrap_or(1);
        if self.scratch.n<max {self.scratch=Scratch::new(g,max);}
        for (j,&(s,t,c,z)) in shown.iter().enumerate() {
            let mut lights:Vec<_>=plan.lights.iter().filter(|l|l.pos.distance(l.pos.clamp(s.lo,s.hi))<l.reach).collect();
            lights.sort_by(|a,b| {
                let rank=|l:&Light| if l.seed==Light::SKY { -1. } else {l.pos.distance_squared(eye)/l.color.length().max(0.001)};
                rank(a).total_cmp(&rank(b))
            });
            let mut obj=Object {origin:Vec3::ZERO.extend(1.),center:c.extend(z),
                extent:((s.hi-s.lo)*0.5).extend(ambient),sizes:[s.len() as u32,t.groups,lights.len().min(4) as u32,u32::MAX],
                lights:[Light::zeroed();4]};
            for (to,from) in obj.lights.iter_mut().zip(lights) {*to=*from;}
            self.paint(g,encoder,t,view,&obj,color,depth,lamp,rock,times,j,shown.len());
        }
    }

    fn paint(&self,g:&Gpu,encoder:&mut wgpu::CommandEncoder,t:&Resident,view:&Buffer,obj:&Object,
        color:&wgpu::TextureView,depth:&wgpu::TextureView,lamp:&wgpu::TextureView,rock:&wgpu::TextureView,
        times:Option<&wgpu::QuerySet>,j:usize,number:usize) {
        let work=&self.scratch;
        let light=texture(g,&self.lamp,lamp);
        let surface=texture(g,&self.render.get_bind_group_layout(1),rock);
        g.queue.write_buffer(&t.object, 0, bytemuck::bytes_of(obj));
        let bind = g.bind(&self.layout, &[view, &t.object, &t.knots, &work.state, &work.hist, &work.indirect, &work.out, &t.density]);
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("cut and sort"),
                timestamp_writes: times.filter(|_|j == 0).map(|query_set|wgpu::ComputePassTimestampWrites { query_set,
                beginning_of_pass_write_index: Some(18), end_of_pass_write_index: None }) });
            pass.set_pipeline(&self.cut);
            pass.set_bind_group(2,&light,&[]);
            pass.set_bind_group(0, &bind, &[]);
            for (count, bg) in &t.levels {
                pass.set_bind_group(1, bg, &[]);
                pass.dispatch_workgroups(*count, 1, 1);
            }
            for (pipeline, count) in [(&self.scan, 256), (&self.base, 1), (&self.scatter, obj.sizes[0].div_ceil(256))] {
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
            timestamp_writes: times.filter(|_|j + 1 == number).map(|query_set|wgpu::RenderPassTimestampWrites { query_set,
                beginning_of_pass_write_index: None, end_of_pass_write_index: Some(19) }), ..Default::default() });
        pass.set_pipeline(&self.render);
        pass.set_bind_group(1,&surface,&[]);
        pass.set_bind_group(0, &draw, &[]);
        pass.draw_indirect(&work.indirect, 0);
    }
}

#[cfg(test)]
impl Card {
    pub(super) fn results(&self, g: &Gpu) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        (g.read(&self.scratch.state), g.read(&self.scratch.indirect), g.read(&self.scratch.out))
    }
}
