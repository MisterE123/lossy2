// A plain limestone room: only there to have something round the bodies
fn scene_macro(p: vec3f, h: Hit) -> f32 { return 0.010 * gn(p * 2.3) + 0.004 * gn(p * 7.0 + 3.0); }
fn scene_micro(p: vec3f, n: vec3f, h: Hit) -> f32 { if (netOnly_) { netK_ = mudBreak(netQ_, netD_.x, netD_.y, netD_.z, FOOT_); return 0.0; } return 0.0030 * fbm(p * vec3f(11.0, 17.0, 13.0), 4) + 0.0007 * gn(p * 140.0); }
fn scene_material(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat { let g = fbm(p * 2.1, 4); let a = mix(srgb(vec3f(0.47, 0.44, 0.39)), srgb(vec3f(0.58, 0.52, 0.43)), sat(0.5 + 1.2 * g)) * (0.85 + 0.35 * gn(p * 41.0) + 0.25 * gn(p * 190.0)); return wetten(mat0(a, 0.82), 0.25 * sat(g * 2.0)); }
