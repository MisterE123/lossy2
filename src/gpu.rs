use wgpu::util::DeviceExt;
pub struct Gpu { pub dev: wgpu::Device, pub queue: wgpu::Queue, pub name: String }
impl Gpu {
    pub fn new(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> (Self, wgpu::Adapter) {
        let ad = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: surface, force_fallback_adapter: false, ..Default::default() })).expect("no graphics adapter");
        let l = ad.limits(); let (dev, queue) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { label: Some("lossy2"), required_features: ad.features() & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::FLOAT32_FILTERABLE | wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES), required_limits: l, ..Default::default() })).expect("no device");
        (Gpu { dev, queue, name: ad.get_info().name }, ad)
    }
    pub fn buf<T: bytemuck::Pod>(&self, data: &[T], usage: wgpu::BufferUsages) -> wgpu::Buffer { let z = [0u8; 256]; let b: &[u8] = if data.is_empty() { &z } else { bytemuck::cast_slice(data) }; self.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: b, usage: usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC }) }
    pub fn zeros(&self, bytes: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer { self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false }) }
    pub fn compute(&self, src: &str, entry: &str) -> Result<wgpu::ComputePipeline, String> {
        let scope = self.dev.push_error_scope(wgpu::ErrorFilter::Validation); let m = self.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(entry), source: wgpu::ShaderSource::Wgsl(src.into()) });
        let p = self.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(entry), layout: None, module: &m, entry_point: Some(entry), compilation_options: Default::default(), cache: None }); match pollster::block_on(scope.pop()) { Some(e) => Err(e.to_string()), None => Ok(p) }
    }
    pub fn bind(&self, layout: &wgpu::BindGroupLayout, bufs: &[&wgpu::Buffer]) -> wgpu::BindGroup { let e: Vec<_> = bufs.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect(); self.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &e }) }
    pub fn read(&self, b: &wgpu::Buffer) -> Vec<u8> {
        let r = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: b.size(), usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); let mut e = self.dev.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(b, 0, &r, 0, b.size()); self.queue.submit([e.finish()]);
        r.slice(..).map_async(wgpu::MapMode::Read, |_| {}); let _ = self.dev.poll(wgpu::PollType::wait_indefinitely()); let v = r.slice(..).get_mapped_range().unwrap().to_vec(); r.unmap(); v
    }
}
/// shader text: from the shaders folder next to the program or the project if it is there (so it can be edited while running), else built in
pub fn shader(name: &str) -> String {
    for d in ["shaders", concat!(env!("CARGO_MANIFEST_DIR"), "/shaders")] { if let Ok(s) = std::fs::read_to_string(format!("{d}/{name}")) { return s; } }
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { if let Ok(s) = std::fs::read_to_string(d.join("shaders").join(name)) { return s; } } } match name { "trace.wgsl" => return include_str!("../shaders/trace.wgsl").into(), "prim.wgsl" => return include_str!("../shaders/prim.wgsl").into(), "common.wgsl" => return include_str!("../shaders/common.wgsl").into(), "field.wgsl" => return include_str!("../shaders/field.wgsl").into(), "pack.wgsl" => return include_str!("../shaders/pack.wgsl").into(), "gen.wgsl" => return include_str!("../shaders/gen.wgsl").into(), "draw.wgsl" => return include_str!("../shaders/draw.wgsl").into(), "shade.wgsl" => return include_str!("../shaders/shade.wgsl").into(), "bounce.wgsl" => return include_str!("../shaders/bounce.wgsl").into(), "film.wgsl" => return include_str!("../shaders/film.wgsl").into(), _ => {} } panic!("shader {name} is missing")
}
