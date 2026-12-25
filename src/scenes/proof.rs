//! A small vaulted store cut in rock: only here to prove the engine.
use super::*;
pub struct Proof;
impl Scene for Proof {
    fn id(&self) -> &'static str { "proof" } fn title(&self) -> &'static str { "Proof" } fn shader(&self) -> &'static str { "proof.wgsl" }
    fn spawn(&self, _: u32) -> (Vec3, f32) { (vec3(0.3, 1.62, 3.4), 0.12) }
    fn plan(&self, seed: u32, _a: &Aabb, o: &mut Plan) {
        let mut r = Rng::new(&[seed, 1]); let q = Quat::IDENTITY;
        o.add(Prim::vault(vec3(0.0, 0.0, 0.0), q, 2.1, 1.5, 1.1, 5.0).mat(1).carve()); o.add(Prim::bezier(vec3(0.0, 1.0, -4.5), vec3(1.0, 1.2, -9.0), vec3(6.0, 0.6, -11.0), 1.3, 1.7, 1.0).mat(2).carve().blend(0.25));
        for i in 0..14 { let p = vec3(r.range(-1.8, 1.8), 0.05, r.range(-9.0, 1.0)); let s = r.about(0.16, 0.08).max(0.05); o.add(Prim::block(p + Vec3::Y * s * 0.4, Quat::from_euler(glam::EulerRot::XYZ, r.f() * 3.0, r.f() * 6.0, r.f() * 3.0), vec3(s, s * 0.7, s * 0.9), 5, i, 0.006).mat(2)); }
        let c = vec3(-1.2, 0.0, 0.2); let cq = Quat::from_rotation_y(0.4); o.add(Prim::cuboid(c + vec3(0.0, 0.3, 0.0), cq, vec3(0.4, 0.3, 0.3), 0.004).mat(3).layer(2)); for s in [-0.27, 0.27] { o.add(Prim::cuboid(c + cq * vec3(0.0, 0.3 + s, 0.305), cq, vec3(0.41, 0.03, 0.012), 0.002).mat(3).seed(5).layer(2)); }
        o.add(Prim::pipe(vec3(1.75, 1.9, 4.9), vec3(1.75, 1.95, -4.9), 0.045, 0.0, 0.0).mat(4).layer(2)); for i in 0..5 { let z = 4.0 - i as f32 * 2.0; o.add(Prim::torus(vec3(1.75, 1.9, z), Quat::from_rotation_x(1.5708), 0.05, 0.007, 3.2).mat(4).layer(2)); o.add(Prim::cuboid(vec3(1.9, 1.9, z), q, vec3(0.13, 0.012, 0.02), 0.002).mat(4).layer(2)); }
        o.lights.push(Light::point(vec3(0.0, 2.25, -2.5), 0.05, vec3(9.0, 5.2, 2.4))); o.add(Prim::ellipsoid(vec3(0.0, 2.25, -2.5), q, Vec3::splat(0.045)).mat(5).layer(2)); o.add(Prim::rod(vec3(0.0, 2.3, -2.5), vec3(0.02, 2.62, -2.5), 0.005, 0.005).mat(4).layer(2));
        o.waters.push(Water { mask: [0; 4], lo: vec3(-2.0, -1.0, -14.0), hi: vec3(9.0, 0.06, -5.2), level: 0.02, murk: 0.6, tint: vec3(0.35, 0.55, 0.45), flow: 0.4 });
    }
}
