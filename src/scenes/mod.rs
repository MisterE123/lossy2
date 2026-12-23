use crate::plan::*;
/// The air, the dark, the torch.
#[derive(Clone, Copy)] pub struct Env { /// the world begins as solid rock and is hollowed out (true), or begins as open air (false)
    pub solid: bool, /// light where no surface is hit (sky), and a whisper of light in the last bounce
    pub sky: Vec3, pub ambient: f32, /// dust: colour, density per metre
    pub fog: Vec3, pub fog_density: f32, /// hand torch: colour, strength (12 is a good LED torch)
    pub torch: Vec3, pub torch_power: f32 }
impl Default for Env { fn default() -> Self { Env { solid: true, sky: Vec3::ZERO, ambient: 0.002, fog: vec3(0.9, 0.93, 1.0), fog_density: 0.008, torch: vec3(1.0, 0.93, 0.82), torch_power: 14.0 } } }
pub trait Scene: Send + Sync {
    fn id(&self) -> &'static str; fn title(&self) -> &'static str; fn env(&self) -> Env { Env::default() }
    /// eye position and yaw (0 looks toward -z, positive turns left) of the first view
    fn spawn(&self, seed: u32) -> (Vec3, f32);
    /// everything whose bounds touch `a`. Called again and again for neighbouring boxes: must give the same solids every time.
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan);
    /// scene_macro, scene_micro, scene_material: file name in shaders/
    fn shader(&self) -> &'static str;
    /// (engine) solids, toolbox and scene as one text
    fn source(&self) -> String { [crate::gpu::shader("prim.wgsl"), crate::gpu::shader("common.wgsl"), crate::gpu::shader(self.shader())].join("\n") }
    /// points worth judging: name, eye, yaw, pitch
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { let (p, y) = self.spawn(seed); vec![("spawn".into(), p, y, 0.0)] }
}
mod proof; mod sewers; mod bunker; mod caverns; mod dark;
pub fn all() -> Vec<Box<dyn Scene>> { vec![Box::new(caverns::Caverns), Box::new(bunker::Bunker), Box::new(sewers::Sewers), Box::new(dark::Dark), Box::new(proof::Proof)] }
pub fn get(id: &str) -> Option<Box<dyn Scene>> { all().into_iter().find(|s| s.id() == id) }
