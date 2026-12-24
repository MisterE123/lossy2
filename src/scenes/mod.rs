use crate::plan::*;
/// The air, the dark, the torch.
#[derive(Clone, Copy)] pub struct Env { /// the world begins as solid rock and is hollowed out (true), or begins as open air (false)
    pub solid: bool, /// light where no surface is hit (sky), and a whisper of light in the last bounce
    pub sky: Vec3, pub ambient: f32, /// dust: colour, density per metre
    pub fog: Vec3, pub fog_density: f32, /// hand torch: colour, strength (12 is a good LED torch)
    pub torch: Vec3, pub torch_power: f32, /// light the air itself holds (fog by day): what distance fades into. 0 = dark air. scene_haze(d) may vary it with direction
    pub haze: Vec3 }
impl Default for Env { fn default() -> Self { Env { solid: true, sky: Vec3::ZERO, ambient: 0.002, fog: vec3(0.9, 0.93, 1.0), fog_density: 0.008, torch: vec3(1.0, 0.93, 0.82), torch_power: 14.0, haze: Vec3::ZERO } } }
pub trait Scene: Send + Sync {
    fn id(&self) -> &'static str; fn title(&self) -> &'static str; fn env(&self) -> Env { Env::default() }
    /// eye position and yaw (0 looks toward -z, positive turns left) of the first view
    fn spawn(&self, seed: u32) -> (Vec3, f32);
    /// everything whose bounds touch `a`. Called again and again for neighbouring boxes: must give the same solids every time.
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan);
    /// scene_macro, scene_micro, scene_material: file name in shaders/
    fn shader(&self) -> &'static str;
    /// (engine) solids, toolbox and scene as one text
    fn source(&self) -> String { with_defaults([crate::gpu::shader("prim.wgsl"), crate::gpu::shader("common.wgsl"), crate::gpu::shader(self.shader())].join("\n")) }
    /// points worth judging: name, eye, yaw, pitch
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { let (p, y) = self.spawn(seed); vec![("spawn".into(), p, y, 0.0)] }
}
#[cfg(test)] mod walk; mod proof; mod sample; mod sewers; mod bunker; mod caverns; mod dark; mod aquarium;
pub fn all() -> Vec<Box<dyn Scene>> { vec![Box::new(caverns::Caverns), Box::new(bunker::Bunker), Box::new(sewers::Sewers), Box::new(dark::Dark), Box::new(aquarium::Aquarium), Box::new(proof::Proof), Box::new(sample::Sample)] }
#[cfg(test)] mod walk; mod pools; mod proof; mod sample; mod sewers; mod bunker; mod caverns; mod dark;
pub fn all() -> Vec<Box<dyn Scene>> { vec![Box::new(caverns::Caverns), Box::new(bunker::Bunker), Box::new(sewers::Sewers), Box::new(dark::Dark), Box::new(pools::Pools), Box::new(proof::Proof), Box::new(sample::Sample)] }
#[cfg(test)] mod walk; mod proof; mod sample; mod sewers; mod bunker; mod caverns; mod dark; mod beach;
pub fn all() -> Vec<Box<dyn Scene>> { vec![Box::new(caverns::Caverns), Box::new(bunker::Bunker), Box::new(sewers::Sewers), Box::new(dark::Dark), Box::new(proof::Proof), Box::new(sample::Sample), Box::new(beach::Beach)] }
#[cfg(test)] mod walk; mod proof; mod sample; mod sewers; mod bunker; mod caverns; mod dark; mod rig;
pub fn all() -> Vec<Box<dyn Scene>> { vec![Box::new(caverns::Caverns), Box::new(bunker::Bunker), Box::new(sewers::Sewers), Box::new(dark::Dark), Box::new(rig::Rig), Box::new(proof::Proof), Box::new(sample::Sample)] }
pub fn get(id: &str) -> Option<Box<dyn Scene>> { all().into_iter().find(|s| s.id() == id) }

/// what a scene does not say about itself
pub fn with_defaults(mut t: String) -> String {
    for (f, d) in [("fn scene_sky(", "fn scene_sky(d: vec3f) -> vec3f { return vec3f(0.0); }"), ("fn scene_haze(", "fn scene_haze(d: vec3f) -> vec3f { return scene_sky(d); }"), ("fn scene_lit(", "fn scene_lit(p: vec3f, n: vec3f, t: f32) -> vec3f { return vec3f(0.0); }"),
        ("fn scene_alive(", "fn scene_alive(q: Alive, i: u32, n: u32, t: f32) -> Soft { var s: Soft; return s; }"), ("fn scene_leaf(", "fn scene_leaf(q: Alive, i: u32, n: u32, t: f32) -> Leaf { var s: Leaf; s.n = vec3f(0.0, 1.0, 0.0); return s; }")] { if !t.contains(f) { t += "\n"; t += d; } } t + "\n"
}
