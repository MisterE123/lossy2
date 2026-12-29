include!(concat!(env!("OUT_DIR"), "/built_in.rs"));
use wgpu::util::DeviceExt;
pub static LOST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub struct Gpu { pub dev: wgpu::Device, pub queue: wgpu::Queue, pub name: String, /// the programs in the card's own language, kept beside the game: to translate them takes the driver most of a minute, and its own store is shared with all other games and may be full
    pub kept: Option<(wgpu::PipelineCache, std::path::PathBuf, std::sync::atomic::AtomicUsize)> }
/// Which program this is: its own bytes. A store of finished shaders belongs to one build and to no other
fn build() -> Option<String> { let d = std::fs::read(std::env::current_exe().ok()?).ok()?; let mut h = 0xcbf29ce484222325u64; for w in d.chunks(8) { let mut b = [0u8; 8]; b[..w.len()].copy_from_slice(w); h = (h ^ u64::from_le_bytes(b)).wrapping_mul(0x100000001b3).rotate_left(23); } Some(format!("{h:016x}")) }
/// Where this build keeps its finished shaders. The stores of the two builds used last before it stay as well, older ones go: nothing in them would ever be read again
fn store(dir: &std::path::Path, key: &str, build: &str) -> std::path::PathBuf {
    let own = dir.join(format!("{key}_{build}.shaders"));
    let mut old: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| *p != own && p.extension().is_some_and(|x| x == "shaders") && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(key))).filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p))).collect();
    old.sort(); old.reverse(); for (_, p) in old.into_iter().skip(2) { let _ = std::fs::remove_file(p); } own
}
#[test] fn every_build_has_its_own_store() {
    let d = std::env::temp_dir().join(format!("lossy2-store-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    for (i, n) in ["card.shaders", "card_a.shaders", "card_b.shaders", "card_c.shaders", "other_x.shaders", "card_a.rgba"].iter().enumerate() { let f = std::fs::File::create(d.join(n)).unwrap(); f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i as u64)).unwrap(); }
    assert_eq!(store(&d, "card", "a"), d.join("card_a.shaders")); let mut v: Vec<String> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect(); v.sort();
    assert_eq!(v, ["card_a.rgba", "card_a.shaders", "card_b.shaders", "card_c.shaders", "other_x.shaders"]); std::fs::remove_dir_all(&d).unwrap();
}
impl Gpu {
    pub fn new(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> (Self, wgpu::Adapter) {
        let ad = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: surface, force_fallback_adapter: /* pictures on the processor, slowly, while the card is wanted for something else */ std::env::var("SOFT").is_ok(), ..Default::default() })).expect("no graphics adapter");
        let l = ad.limits(); let (dev, queue) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { label: Some("lossy2"), required_features: ad.features() & (wgpu::Features::PIPELINE_CACHE | wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS | wgpu::Features::FLOAT32_FILTERABLE | wgpu::Features::SUBGROUP | wgpu::Features::SUBGROUP_VERTEX | wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES), required_limits: l, ..Default::default() })).expect("no device");
        dev.set_device_lost_callback(|r, m| { if !matches!(r, wgpu::DeviceLostReason::Destroyed) { let t = format!("The graphics card stopped answering ({r:?}): {m}"); eprintln!("{t}"); let _ = std::fs::write("Lossy 2 error.txt", &t); LOST.store(true, std::sync::atomic::Ordering::SeqCst); } });
        TOGETHER.store(dev.features().contains(wgpu::Features::SUBGROUP | wgpu::Features::SUBGROUP_VERTEX) && std::env::var("NOSUB").is_err(), std::sync::atomic::Ordering::SeqCst); let kept = dev.features().contains(wgpu::Features::PIPELINE_CACHE).then(|| { let key = wgpu::util::pipeline_cache_key(&ad.get_info())?; let dir = std::env::current_exe().ok()?.parent()?.join("coverings"); let file = store(&dir, &key, &build()?); let data = std::fs::read(&file).ok(); let had = data.as_ref().map_or(0, |d| d.len());
            // Safety: the data was written by this very function (`keep`), and the driver checks its head; what does not fit is thrown away (fallback)
            Some((unsafe { dev.create_pipeline_cache(&wgpu::PipelineCacheDescriptor { label: Some("kept"), data: data.as_deref(), fallback: true }) }, file, std::sync::atomic::AtomicUsize::new(had))) }).flatten();
        (Gpu { dev, queue, name: ad.get_info().name, kept }, ad)
    }
    pub fn cache(&self) -> Option<&wgpu::PipelineCache> { self.kept.as_ref().map(|k| &k.0) }
    /// writes down what was translated, if there is anything new
    pub fn keep(&self) { let Some((c, file, had)) = &self.kept else { return }; let Some(d) = c.get_data() else { return }; if d.len() <= had.load(std::sync::atomic::Ordering::SeqCst) { return; } had.store(d.len(), std::sync::atomic::Ordering::SeqCst); let Some(dir) = file.parent() else { return }; let _ = std::fs::create_dir_all(dir); let new = file.with_extension(format!("new{}", std::process::id())); if std::fs::write(&new, &d).is_ok() && std::fs::rename(&new, file).is_err() { let _ = std::fs::remove_file(&new); } }
    pub fn buf<T: bytemuck::Pod>(&self, data: &[T], usage: wgpu::BufferUsages) -> wgpu::Buffer { let z = [0u8; 256]; let b: &[u8] = if data.is_empty() { &z } else { bytemuck::cast_slice(data) }; self.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: b, usage: usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC }) }
    pub fn zeros(&self, bytes: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer { self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false }) }
    pub fn compute(&self, src: &str, entry: &str) -> Result<wgpu::ComputePipeline, String> {
        let scope = self.dev.push_error_scope(wgpu::ErrorFilter::Validation); let m = self.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(entry), source: wgpu::ShaderSource::Wgsl(src.into()) });
        let p = self.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(entry), layout: None, module: &m, entry_point: Some(entry), compilation_options: Default::default(), cache: self.cache() }); /* KEEP=1: writes each down at once, for runs that may be cut short */ if std::env::var("KEEP").is_ok() { self.keep(); } match pollster::block_on(scope.pop()) { Some(e) => Err(e.to_string()), None => Ok(p) }
    }
    pub fn bind(&self, layout: &wgpu::BindGroupLayout, bufs: &[&wgpu::Buffer]) -> wgpu::BindGroup { let e: Vec<_> = bufs.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect(); self.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &e }) }
    pub fn read(&self, b: &wgpu::Buffer) -> Vec<u8> {
        let r = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: b.size(), usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); let mut e = self.dev.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(b, 0, &r, 0, b.size()); self.queue.submit([e.finish()]);
        r.slice(..).map_async(wgpu::MapMode::Read, |_| {}); let _ = self.dev.poll(wgpu::PollType::wait_indefinitely()); let v = r.slice(..).get_mapped_range().unwrap().to_vec(); r.unmap(); v
    }
}
/// Something the card gives back some pictures after it was asked for. Nobody waits for it: one looks whether it is there. Or it is lost, because the card had no room for it or has forgotten it: then nothing is read, and whoever asked asks again
pub struct Back { b: wgpu::Buffer, told: Told }
/// what the driver says about a buffer: true, it can be read
pub struct Told(pub std::sync::mpsc::Receiver<bool>);
impl Told { /// None: not yet
    pub fn come(&self) -> Option<bool> { match self.0.try_recv() { Ok(b) => Some(b), Err(std::sync::mpsc::TryRecvError::Empty) => None, /* he who should have said it is gone */ Err(_) => Some(false) } } }
impl Back {
    /// to be called when the copy into it is on its way
    pub fn of(b: &wgpu::Buffer) -> Back { let (tx, rx) = std::sync::mpsc::channel(); b.slice(..).map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r.is_ok()); }); Back { b: b.clone(), told: Told(rx) } }
    /// None: not yet. Some(None): lost. To be thrown away after either answer; the buffer itself can then be written to again
    pub fn come<T: bytemuck::Pod>(&self) -> Option<Option<Vec<T>>> { Some(if self.told.come()? { let v = self.b.slice(..).get_mapped_range().ok().map(|v| bytemuck::cast_slice::<u8, T>(&v).to_vec()); self.b.unmap(); v } else { None }) }
}
#[cfg(test)] mod back_tests { use super::*; #[test] fn lost_is_not_here() { let (tx, rx) = std::sync::mpsc::channel(); let t = Told(rx); assert_eq!(t.come(), None); tx.send(true).unwrap(); assert_eq!(t.come(), Some(true)); tx.send(false).unwrap(); assert_eq!(t.come(), Some(false)); drop(tx); assert_eq!(t.come(), Some(false), "it would be waited for for ever"); } }
/// shader text: from the shaders folder next to the program or the project if it is there (so it can be edited while running), else built in
/// the points a card works on in one row ask about the same solid at the same time (field.wgsl, map). NOSUB=1: each as its own list has it, as it was
pub static TOGETHER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// for measuring: which of several ways the light pass goes about it (0 to 9 instead of what the shader says)
pub static TRY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(99);
pub fn shader(name: &str) -> String { let t = TRY.load(std::sync::atomic::Ordering::SeqCst); let s = if name=="shade.wgsl" { std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"),"/shaders/shade.wgsl")).unwrap() } else { shader0(name) }; if name == "shade.wgsl" && t < 10 { s.replace("const TRY = 1u;", &format!("const TRY = {t}u;")) } else { s } }
/// field and light pass together: there the list of near solids is kept per square of the picture
/// (for trying things out: field_shade.wgsl in the folder SHADERS is taken for the picture alone, and nothing else has to be compiled again)
pub fn field_for_light() -> String { std::env::var("SHADERS").ok().and_then(|d| std::fs::read_to_string(std::path::Path::new(&d).join("field_shade.wgsl")).ok()).unwrap_or_else(|| shader("field.wgsl")).replace("fn noted(i: u32) -> u32 { return nl[i]; }", "") }
/// one program out of the scene's own text ("@") and parts of the engine. `bodies`: the scene has grown bodies (casts.rs), so the lines kept for them are let in and every question about a surface asks first whether it is a body. Without them not a word is changed
pub fn compose(name: &str, own: &str, parts: &[&str], bodies: bool) -> String {
    let v: Vec<String> = parts.iter().map(|p| if *p == "@" { if bodies { format!("{}\n{}\n{}\n{}{}{}", own.replace("//CAST ", ""), shader("cast.wgsl"), shader("cover.wgsl"), walls(), if name == "trace" { TET } else { "" }, if name == "shade" { shader("castlight.wgsl") } else { String::new() }) } else { own.to_string() } } else { let t = if *p == "field.wgsl" && name == "shade" { field_for_light() } else { shader(p) }; let t = if *p == "wave.wgsl" {
            let mut swell = shader("swell.wgsl");
            if name == "flow" { swell = swell.replace("wcs[SEA_PATCH+i]", "atomicLoad(&wcs[SEA_PATCH+i])"); }
            t + "\n" + &swell
        } else { t }; let t = if TOGETHER.load(std::sync::atomic::Ordering::SeqCst) { t.replace("//SUB ", "") } else { t }; if bodies { let t = with_bodies(&t); if *p == "field.wgsl" || *p == "trace.wgsl" { t + "\n" + &shader("sea.wgsl") } else { t } } else { t } }).collect();
    let mut src = v.join("\n");
    if bodies && name == "flow" {
        src.push('\n');
        src.push_str(&shader("sea_net.wgsl"));
    }
    if name == "shade" && own.contains("const ACRYLIC_") {
        src = src.replace("//ACRYLIC ", "");
        src.push_str(&shader("acrylic.wgsl"));
    }
    if bodies && name == "shade" && own.contains("fn iceDeep(") {
        src = src.replace("//GLACIER ", "");
        src.push('\n');
        src.push_str(&shader("ice_view.wgsl"));
    }
    src
}
const TET: &str = "\nfn tet(i: i32) -> vec3f { return vec3f(f32(((i + 3) >> 1u) & 1), f32((i >> 1u) & 1), f32(i & 1)) * 2.0 - 1.0; }\n";
/// the distance to one solid again, without the grown ones: for the way out of a wall (cover.wgsl), so that the reading of bodies is not copied there too
fn walls() -> String { let t = shader("prim.wgsl"); let a = t.find("fn sdPrim(").unwrap(); let b = a + t[a..].find("\n}").unwrap() + 2; t[a..b].lines().filter(|l| !l.trim_start().starts_with("//CAST")).collect::<Vec<_>>().join("\n").replace("fn sdPrim(", "fn sdWall(") + "\n" }
fn with_bodies(t: &str) -> String { let mut t = t.replace("//CAST ", ""); for (a, b) in [("scene_macro(", "any_macro("), ("scene_micro(", "any_micro("), ("scene_material(", "any_material("), ("prims[q].mat", "matOf(q)"), ("prims[win].mat", "matOf(u32(win))"), /* fine pieces are measured in tenths of a millimetre (Engine::unit) */ ("f32(ii) * 0.001", "f32(ii) * 0.0001"), /* round a body with many branches more small cubes may be needed than elsewhere: all there are */ ("const BMAX = 24000u;", "const BMAX = 32768u;")] { t = t.replace(a, b); } /* a covering stands out from its wall: solids are to be looked for that much farther */ t.replace("REACH_", "(REACH_ + 0.30)") }
/// a folder whose files are taken in place of the same ones (ask.rs)
pub static INSTEAD: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
fn shader0(name: &str) -> String {
    { let mut i = INSTEAD.lock().unwrap().clone(); /* for trying things out: SHADERS=folder */ if i.is_empty() { i = std::env::var("SHADERS").unwrap_or_default(); } if !i.is_empty() { if let Ok(t) = std::fs::read_to_string(std::path::Path::new(&*i).join(name)) { return t.replace('\r', ""); } } }
    // never from the folder it was built in: a finished game would then run with shaders that were changed after it
    if let Ok(s) = std::fs::read_to_string(format!("shaders/{name}")) { return s; }
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { if let Ok(s) = std::fs::read_to_string(d.join("shaders").join(name)) { return s; } } } if let Some(s) = built_in(name) { return s.into(); } panic!("shader {name} is missing")
}
