//! Not a place: one short example of everything that is not solid (sky, sun, haze, sea, leaves, living splats, glass). Read it, then do better.
use super::*;
pub struct Sample;
impl Scene for Sample {
    fn id(&self) -> &'static str { "sample" } fn title(&self) -> &'static str { "Sample" } fn shader(&self) -> &'static str { "sample.wgsl" }
    fn env(&self) -> Env { Env { solid: false, fog: Vec3::ONE, fog_density: 0.006, haze: Vec3::splat(1.0), torch_power: 0.0, ..Env::default() } }
    fn spawn(&self, _: u32) -> (Vec3, f32) { (vec3(0.0, 2.6, 6.0), 0.0) }
    fn plan(&self, seed: u32, a: &Aabb, o: &mut Plan) {
        o.add(Prim::slab(vec3(0.0, 0.0, 0.0), Quat::from_rotation_x(-0.05), vec3(400.0, 6.0, 400.0), 0.0).mat(1)); // a beach falling towards -z
        o.waters.push(Water { mask: [0; 4], lo: vec3(-9000.0, -30.0, -9000.0), hi: vec3(9000.0, 3.0, 9000.0), level: -0.35, murk: 0.5, tint: vec3(0.10, 0.45, 0.50), flow: 1.9 });
        o.lights.push(Light::sun(vec3(-0.5, -0.5, 0.75), 0.02, vec3(9.0, 7.6, 5.8)));
        for (p, k) in sites(seed, 0.55, &a.grow(1.0)) { if p.z > 0.8 + 1.4 * noise(p * 0.4, 3) && noise(p * 0.21, 9) > -0.35 { let mut r = Rng::new(&[k]); let g = vec3(p.x, p.z * 0.05, p.z); o.tufts.push(Alive { pos: g, kind: 0, size: vec3(0.5, 0.9, 0.5), count: 120, color: vec3(0.16, 0.19, 0.07) * r.range(0.8, 1.3), seed: k, par: vec4(r.about(0.62, 0.12), 0.0, 0.0, 7.0) }); } }
        for i in 0..5 { let mut r = Rng::new(&[seed, i, 5]); o.alive.push(Alive { pos: vec3(-3.0 + i as f32 * 1.1, 2.3 + r.f() * 0.8, 1.5 - r.f() * 2.0), kind: 1, size: Vec3::splat(1.4), count: 2600, color: vec3(0.25, 0.65, 1.0), seed: r.u() % 65536, par: vec4(r.about(0.26, 0.05), 0.0, 0.0, 0.0) }); }
        for i in 0..5 { let mut r = Rng::new(&[seed, i, 6]); let s = r.about(0.35, 0.15).max(0.08); o.add(Prim::block(vec3(r.range(-4.0, 4.0), s * 0.2, r.range(-1.0, 4.0)), Quat::from_rotation_y(r.f() * 6.0), vec3(s, s * 0.6, s * 0.8), 7, i, 0.02).mat(2)); }
        o.panes.push(Pane { c: vec3(3.2, 2.2, 2.0), murk: 0.12, x: vec3(1.2, 0.0, 0.5), dirt: 0.5, y: vec3(0.0, 1.1, 0.0), glow: 0.1, tint: vec3(0.35, 0.8, 0.85), kind: 0.0 }); o.add(Prim::cuboid(vec3(3.2, 1.02, 2.0), Quat::from_rotation_y(-0.395), vec3(1.34, 0.06, 0.06), 0.01).mat(2));
    }
}
