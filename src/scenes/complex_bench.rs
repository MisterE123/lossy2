//! A bench, not a place: one furnishing of The Complex in a plain vaulted room, to look at it as the game draws it. Left out of the menu (BENCHES in mod.rs).
//! `lossy2 splat --scene bench --seed 7 --view far,mid,near,close,back --w 1280 --h 720 --out x.png`. BENCH_DARK=1: only the lamp in the hand.
use super::*;
include!("complex_things.rs");
/// the floor lies off the border between two pieces of the world (at y = 0 it had black holes: docs/LATER.md)
const UP: Vec3 = vec3(0.0, 0.37, 0.0);
pub struct Bench;
impl Scene for Bench {
    fn id(&self) -> &'static str { "bench" } fn title(&self) -> &'static str { "Bench" } fn shader(&self) -> &'static str { "complex.wgsl" }
    fn env(&self) -> Env { Env { ambient: 0.0015, fog: vec3(0.95, 0.94, 0.90), fog_density: 0.0045, torch: vec3(1.0, 0.92, 0.80), torch_power: if std::env::var("BENCH_DARK").is_ok() { 17.0 } else { 5.0 }, ..Env::default() } }
    fn spawn(&self, _: u32) -> (Vec3, f32) { (vec3(2.0, 1.62, 5.2) + UP, 0.35) }
    fn plan(&self, seed: u32, _: &Aabb, o: &mut Plan) {
        let mut s = S { o, r: R::new(&[seed, 77]) }; let f = Fr::new(UP, 0.0); let k = sd(LIMEWASH, 5, &s.r);
        s.hollow(&f, [0.0, 1.7, 0.0], [3.1, 1.7, 7.0], k);
        if std::env::var("BENCH_DARK").is_err() { for (x, z) in [(-1.2, -4.5), (0.9, -0.2), (-0.8, 4.2)] { let g = Fr { o: vec3(x, 3.4, z) + UP, q: Quat::from_rotation_x(PI / 2.0) }; s.lamp(&g, true); } }
        genset(&mut s, &f.on(0.3, 0.0, 0.0, 0.0));
        for p in &mut s.o.prims { if p.layer > 0 { p.layer += 3; } }
    }
    /// the piece stands round (0.3, 0, 0), its long side along z
    fn views(&self, _: u32) -> Vec<(String, Vec3, f32, f32)> { let look = |n: &str, e: Vec3, t: Vec3| { let d = (t - e).normalize(); (n.to_string(), e + UP, (-d.x).atan2(-d.z), d.y.asin()) };
        vec![look("far", vec3(-2.2, 1.62, 5.4), vec3(0.4, 0.8, 0.0)), look("mid", vec3(-2.1, 1.62, 2.2), vec3(0.3, 0.75, 0.0)), look("near", vec3(-1.25, 1.35, 0.7), vec3(0.2, 0.85, 0.1)), look("close", vec3(-0.75, 1.15, -0.55), vec3(0.1, 0.85, -0.75)), look("back", vec3(2.5, 1.62, -2.7), vec3(0.3, 0.7, 0.0)) ] }
}
