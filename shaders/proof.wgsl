fn scene_macro(p: vec3f, h: Hit) -> f32 { if (h.mat == 2u) { return 0.10 * fbm(p * 1.3, 3) + 0.05 * (ridged(p * 2.1, 2) - 0.4); } if (h.mat == 1u) { return 0.012 * gn(p * 1.1); } return 0.0; }
fn scene_micro(p: vec3f, n: vec3f, h: Hit) -> f32 {
  if (h.mat == 1u) { if (n.y > 0.7) { return 0.004 * fbm(p * 9.0, 4); } let r = floor(p.y / 0.075); let c = vec2f((p.z + p.x * 0.3) / 0.225 + 0.5 * fract(r * 0.5) * 2.0 + 0.05 * gn(vec3f(r, 1.0, 2.0)), p.y / 0.075); let f = abs(fract(c) - 0.5); let e = min((0.5 - f.x) * 0.225, (0.5 - f.y) * 0.075); let id = h12(floor(c)); return smoothstep(0.003, 0.009, e + 0.004 * gn(p * 60.0)) * (0.006 + 0.004 * (id - 0.5)) + 0.0016 * fbm(p * 70.0, 3) - 0.006 * smoothstep(0.35, 0.6, gn(p * 21.0 + id * 9.0)); }
  if (h.mat == 2u) { return 0.012 * fbm(p * 11.0, 4) + 0.003 * gn(p * 90.0); } if (h.mat == 3u) { let g = p * vec3f(1.0, 9.0, 9.0); return 0.0010 * gn(g * 14.0) - 0.0012 * smoothstep(0.55, 0.8, gn(g * 5.0)); } if (h.mat == 4u) { return 0.0008 * fbm(p * 130.0, 3); } return 0.0;
}
fn scene_material(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  let g = fbm(p * 1.7, 4);
  if (h.mat == 1u) { if (ng.y > 0.7) { let w = smoothstep(0.05, 0.3, gn(p * 0.8) + 0.1); return wetten(mat0(srgb(vec3f(0.36, 0.33, 0.29)) * (0.8 + 0.7 * fbm(p * 14.0, 3)), 0.9), w * 0.9); }
    let r = floor(p.y / 0.075); let q = vec2f((p.z + p.x * 0.3) / 0.225 + 0.5 * fract(r * 0.5) * 2.0 + 0.05 * gn(vec3f(r, 1.0, 2.0)), p.y / 0.075); let f = abs(fract(q) - 0.5); let e = min((0.5 - f.x) * 0.225, (0.5 - f.y) * 0.075); let id = h12(floor(q)); let b = smoothstep(0.004, 0.009, e + 0.003 * gn(p * 60.0));
    var a = mix(srgb(vec3f(0.55, 0.52, 0.47)), mix(srgb(vec3f(0.50, 0.27, 0.20)), srgb(vec3f(0.36, 0.20, 0.17)), id) * (0.85 + 0.5 * gn(p * 38.0)), b); a = mix(a, srgb(vec3f(0.72, 0.70, 0.64)), smoothstep(0.1, 0.5, fbm(p * 2.6 + 4.0, 5)) * 0.6); a *= 1.0 - 0.5 * smoothstep(0.0, 0.5, gn(vec3f(p.x * 3.0, p.y * 0.3, p.z * 3.0))); return mat0(a, 0.88); }
  if (h.mat == 2u) { var a = mix(srgb(vec3f(0.52, 0.45, 0.35)), srgb(vec3f(0.33, 0.29, 0.25)), sat(0.5 + g)); a *= 0.8 + 0.5 * gn(p * 24.0); return wetten(mat0(a, 0.85), smoothstep(0.0, 0.35, gn(p * 0.9 + 3.0))); }
  if (h.mat == 3u) { let k = gn(p * vec3f(3.0, 60.0, 60.0)); var a = srgb(vec3f(0.40, 0.31, 0.22)) * (0.75 + 0.5 * k + 0.4 * g); a = mix(a, srgb(vec3f(0.50, 0.45, 0.38)), c.edge * 0.7); return mat0(a * (1.0 - 0.6 * c.cav), 0.75); }
  if (h.mat == 4u) { let r = smoothstep(-0.15, 0.25, fbm(p * 13.0, 4)); var m = mat0(mix(srgb(vec3f(0.33, 0.34, 0.33)), srgb(vec3f(0.36, 0.19, 0.10)) * (0.6 + 0.9 * gn(p * 80.0)), r), mix(0.42, 0.95, r)); m.metal = 1.0 - r; return m; }
  if (h.mat == 5u) { var m = mat0(vec3f(1.0), 0.3); m.glow = vec3f(90.0, 52.0, 24.0); return m; } return mat0(vec3f(0.3), 0.8);
}
