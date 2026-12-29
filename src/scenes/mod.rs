use crate::plan::*; pub use crate::sound::Ground;
/// The air, the dark, the torch.
#[derive(Clone, Copy)] pub struct Env { /// the world begins as solid rock and is hollowed out (true), or begins as open air (false)
    pub solid: bool, /// light where no surface is hit (sky), and a whisper of light in the last bounce
    pub sky: Vec3, pub ambient: f32, /// dust: colour, density per metre
    pub fog: Vec3, pub fog_density: f32, /// hand torch: colour, strength (12 is a good LED torch)
    pub torch: Vec3, pub torch_power: f32, /// light the air itself holds (fog by day): what distance fades into. 0 = dark air. scene_haze(d) may vary it with direction
    pub haze: Vec3, /// does mist hang over its water (mist.rs)?
    pub mist: bool }
impl Default for Env { fn default() -> Self { Env { solid: true, sky: Vec3::ZERO, ambient: 0.002, fog: vec3(0.9, 0.93, 1.0), fog_density: 0.008, torch: vec3(1.0, 0.93, 0.82), torch_power: 14.0, haze: Vec3::ZERO, mist: false } } }
pub type Seek = Box<dyn FnMut(&dyn Fn() -> bool) -> Option<(String, Vec3, f32, f32)> + Send>;
/// a flood is on its way: from now on the plan says where it will reach. Working that out takes longer than all other water, so it is not done before
pub static RAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// surveys run beside the game: with few hands, so that the game keeps its pace
pub static GENTLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub trait Scene: Send + Sync {
    fn surface(&self,_seed:u32)->Option<desert::Desert>{None}
    fn exterior(&self,_seed:u32,_eye:Vec3)->bool{false}
    fn surface_plan(&self,_seed:u32,_at:glam::DVec2)->crate::far::Plan{Default::default()}
    fn field_span(&self,_seed:u32,_eye:Vec3)->Vec3{self.span()}
    fn pump_gauges(&self) -> bool { false }
    fn revision(&self) -> u64 { 0 }
    fn id(&self) -> &'static str; fn title(&self) -> &'static str; fn env(&self) -> Env { Env::default() }
    /// eye position and yaw (0 looks toward -z, positive turns left) of the first view
    fn spawn(&self, seed: u32) -> (Vec3, f32);
    /// everything whose bounds touch `a`. Called again and again for neighbouring boxes: must give the same solids every time.
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan);
    /// once a plan is made: what the next ones will need that takes long, so that nobody waits for it later (one thread, nobody asks for the result)
    fn soon(&self, _seed: u32, _a: &Aabb) {}
    /// how far the line of sight is followed to the exact surface (metres; 0: as the engine thinks best). Less is faster.
    fn near(&self) -> f32 { 0.0 }
    /// Depth below an ordinary box face guaranteed opaque after surface relief.
    /// Unknown materials, panes and perforated sheets offer no such guarantee.
    fn opaque_depth(&self, _mat: u32) -> Option<f32> { None }
    /// places worth a visit inside this one, to jump to from the menu: name, eye, yaw, pitch. By default the views for test pictures; better: one for every kind of surroundings there is, with a name that says what it is
    fn spots(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { self.views(seed).into_iter().filter(|v| !["-close", "-up", "-floor", "-steps"].iter().any(|e| v.0.ends_with(e))).map(|(n, p, y, t)| { let far = n.starts_with("far"); let n = n.trim_start_matches("far-").replace(['-', '_'], " "); let cut = n.trim_end_matches(|c: char| c.is_ascii_digit()).len(); let (a, b) = n.split_at(cut); let mut c = a.trim().chars(); let mut o: String = c.next().map(|x| x.to_uppercase().collect::<String>()).unwrap_or_default() + c.as_str(); if !b.is_empty() { o += &format!(" {b}"); } if far { o += ", far off"; } (o, p, y, t) }).collect() }
    /// does this place hang paintings? Then `art(layer, uv, height in metres)` in its shader shows those of art.rs (choose with art::pick)
    fn paintings(&self) -> bool { false }
    /// flooded passages: the level the water stands at round p, where no open sheet of water lies over it (sumps). Sheets in the plan are found by themselves.
    fn flooded(&self, _seed: u32, _p: Vec3) -> Option<f32> { None }
    /// half size of the box round the walker that is planned at once (it is planned anew when he has gone 11 m). Smaller where walls hide everything beyond: at least 40 sideways, 20 up and down.
    fn span(&self) -> Vec3 { vec3(74.0, 40.0, 74.0) }
    /// which way is up at p (one of the six axis directions). Must be the same at the same place whoever asks. The player's body turns when he crosses into a region with another up; give him a quarter-round of more than 1.2 m or a stair there.
    fn up(&self, _seed: u32, _p: Vec3) -> Vec3 { Vec3::Y }
    /// scene_macro, scene_micro, scene_material: file name in shaders/
    fn shader(&self) -> &'static str;
    /// do grown bodies (casts.rs, Prim::cast) stand here? Only then the shaders know of them
    fn bodies(&self) -> bool { false }
    /// (engine) solids, toolbox and scene as one text
    fn source(&self) -> String { with_defaults([crate::gpu::shader("prim.wgsl"), crate::gpu::shader("common.wgsl"), crate::gpu::shader(self.shader())].join("\n")) }
    /// (sound) what a material is to the foot and the ear; p = where
    fn ground(&self, _mat: u32, _p: Vec3) -> Ground { Ground::Rock }
    /// somebody at this place reaches for a switch: where it is, and whether lamps changed (then the engine plans anew, Engine::relight). None: there is none in reach
    fn pull(&self, _seed: u32, _eye: Vec3) -> Option<(Vec3, bool)> { None }
    /// (sound) a lamp's own material, where lamps hum
    fn hums(&self, _mat: u32) -> bool { false }
    /// points worth judging: name, eye, yaw, pitch
    /// what a material is called, for the notes on the screen
    fn called(&self, m: u32) -> String { format!("material {m}") }
    /// a development tool: the lines and rooms of the place as numbers, to draw its map from and to compare it with surveys of real ones
    fn chart(&self, _seed: u32, _half: f32, _new: bool) -> String { String::new() }
    /// the same for the game, place after place: kind, words, eye, yaw, pitch. None: there is no such place
    fn finds_at(&self, _seed: u32, _i: usize) -> Option<Vec<(String, String, Vec3, f32, f32)>> { None }
    /// a development tool: what an analysis of the finished place finds in it, with a spot to look at each from (caverns_survey.rs). `half`: how far round each centre (m)
    fn finds(&self, _seed: u32, _half: f32, _only: Option<&str>, _say: &mut dyn FnMut(String)) -> Vec<(String, Vec3, f32, f32)> { vec![] }
    /// the finder: everything one can be taken to, as group and name; and who looks for one of them, example after example (words, eye, yaw, pitch), as long as `go` says so
    fn goals(&self) -> Vec<(String, String)> { vec![] }
    fn seeker(&self, _seed: u32, _k: usize) -> Option<Seek> { None }
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { let (p, y) = self.spawn(seed); vec![("spawn".into(), p, y, 0.0)] }
}
mod walk; pub mod stroll; mod proof; mod sample; mod sewers; mod bunker; pub mod caverns; mod dark; pub mod aquarium; mod beach; mod rig; mod lot; mod meadow; mod forest; mod school; mod playcastle; mod library; mod castle; mod forms; mod museum;
// keys 1 to 9 and 0 in the game, in this order; page up and page down go through all of them
pub fn all() -> Vec<Box<dyn Scene>> { let mut scenes: Vec<Box<dyn Scene>> = vec![Box::new(caverns::Caves), Box::new(complex::Complex), Box::new(sewers::Sewers), Box::new(dark::Dark), Box::new(aquarium::Aquarium), Box::new(beach::Beach), Box::new(rig::Rig), Box::new(lot::Lot), Box::new(meadow::Meadow), Box::new(forest::Forest), Box::new(lot::Trailer), Box::new(school::School), Box::new(playcastle::PlayCastle), Box::new(library::Library), Box::new(castle::Castle), Box::new(proof::Proof), Box::new(sample::Sample), Box::new(forms::Forms), Box::new(bunker::bench::Bench), Box::new(bunker::Bunker)];
    scenes.push(Box::new(desert::Level));
    if crate::menu::MUSEUM { scenes.push(Box::new(museum::Museum::default())); }
    scenes
}
/// benches, not places: left out of the menu and of leafing through
pub const BENCHES: [&str; 5] = ["proof", "sample", "forms", "bench", "bunker"];
mod pumpbench;
pub fn get(id: &str) -> Option<Box<dyn Scene>> {
    if id=="pumpbench" {return Some(Box::new(pumpbench::Basin));}
    all().into_iter().find(|s| s.id() == id) }

/// what a scene does not say about itself
pub fn with_defaults(mut t: String) -> String {
    for (f, d) in [("fn scene_sky(", "fn scene_sky(d: vec3f) -> vec3f { return vec3f(0.0); }"), /* how far scene_macro may set a surface back outside the box of the solid it belongs to */ ("var<private> EYE", "var<private> EYE: vec3f;"), ("const REACH_", "const REACH_: f32 = 0.10;"), /* does this material bear the broad shape of scene_macro (y: par.y)? Then what lies on such a wall gets it from the wall */ ("fn scene_rock(", "fn scene_rock(m: u32, y: f32) -> bool { return false; }"), /* what water can stir up from the floor here (flow.wgsl) */ ("fn scene_bed(", "fn scene_bed(p: vec3f, h: Hit) -> u32 { return 0u; }"), ("fn scene_haze(", "fn scene_haze(d: vec3f) -> vec3f { return scene_sky(d); }"), ("fn scene_exposure(", "fn scene_exposure(p: vec3f) -> f32 { return 0.0; }"), ("fn scene_lit(", "fn scene_lit(p: vec3f, n: vec3f, t: f32) -> vec3f { return vec3f(0.0); }"),
        ("fn scene_calcite(", "fn scene_calcite(m: Mat, p: vec3f, n: vec3f) -> Mat { return m; }"),
        ("fn scene_alive(", "fn scene_alive(q: Alive, i: u32, n: u32, t: f32) -> Soft { var s: Soft; return s; }"), ("fn scene_caus(", "fn scene_caus(p: vec3f, n: vec3f, t: f32) -> f32 { return 1.0; }"), ("fn scene_leaf(", "fn scene_leaf(q: Alive, i: u32, n: u32, t: f32) -> Leaf { var s: Leaf; s.n = vec3f(0.0, 1.0, 0.0); return s; }")] { if !t.contains(f) { t += "\n"; t += d; } } t + "\n"
}
pub mod complex_map;
pub mod desert;
/// Shared opt-in for the game and the picture queue.
pub fn landscape(id:&str,seed:u32)->Option<desert::Desert> {
    match id {"desert"=>Some(desert::Desert(seed)),_=>None}
}
mod complex;
