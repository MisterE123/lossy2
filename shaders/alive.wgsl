// What moves: soft splats that a scene's own rule sets in place anew for every frame (jellyfish, falling water, smoke, flames), and leaves: thin blades, each one opaque.
struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f, haze: vec4f }
@group(1) @binding(0) var<uniform> vw: View;
@group(1) @binding(1) var shad: texture_depth_2d;
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
fn torchOn(p: vec3f) -> f32 { let v = vw.tpos.xyz - p; let r = length(v); let q = acos(clamp(dot(-v / r, normalize(vw.fwd.xyz * 8.0 - (vw.tpos.xyz - vw.eye.xyz))), -1.0, 1.0)); let c = vw.tvp * vec4f(p, 1.0); var s = 1.0; if (c.w > 0.02) { let k = c.xy / c.w; if (all(abs(k) < vec2f(0.99))) { let sz = vec2f(textureDimensions(shad)); let z = 0.05 / max(textureLoad(shad, vec2i((k * vec2f(0.5, -0.5) + 0.5) * sz), 0), 1e-5); s = smoothstep(0.12, 0.02, c.w - z); } } return s * vw.torch.w * beam(q) / (r * r + 0.05); }
const QQ = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
struct AO { @builtin(position) pos: vec4f, @location(0) q: vec2f, @location(1) c: vec4f }
@vertex fn vs_alive(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> AO {
  let q = alive[ii]; let s = scene_alive(q, vi / 6u, q.count, vw.misc.w); let c = QQ[vi % 6u]; var a = s.a; var b = s.b; if (dot(b, b) < 1e-12) { let l = length(a); let f = normalize(s.p - vw.eye.xyz); let x = normalize(cross(f, vw.up.xyz)); a = x * l; b = cross(x, f) * l; }
  var o: AO; o.pos = vw.vp * vec4f(s.p + a * c.x + b * c.y, 1.0); o.q = c; let r = distance(s.p, vw.eye.xyz); let k = s.alpha * smoothstep(0.12, 0.6, r) * exp(-vw.fog.w * r); var L = s.glow; if (max(s.body.x, max(s.body.y, s.body.z)) > 0.0) { L += s.body * (vw.torch.rgb * torchOn(s.p) * 0.08 + s.sky); }
  o.c = vec4f(L * k, k * s.cover); return o;
}
@fragment fn fs_alive(v: AO) -> @location(0) vec4f { let r2 = dot(v.q, v.q); if (r2 > 1.0) { discard; } return v.c * ((exp(-r2 * 4.2) - 0.015) / 0.985); }
struct LO { @invariant @builtin(position) pos: vec4f, @location(0) q: vec2f, @location(1) alb: vec4f, @location(2) n: vec4f, @location(3) irr: vec4f }
fn many(q: Alive) -> f32 { let d = max(distance(q.pos, vw.eye.xyz) - max(q.size.x, q.size.z), 0.5); return min(1.0, pow(max(q.par.w, 4.0) / d, 1.3)); }
@vertex fn vs_leaf(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> LO {
  let q = tufts[ii]; let s = scene_leaf(q, vi / 6u, q.count, vw.misc.w); let c = QQ[vi % 6u]; var o: LO; let r = distance(s.p, vw.eye.xyz); let wide = max(1.0 / sqrt(many(q)), vw.px.z * r * 0.6 / max(length(s.a), 1e-5)); let p = s.p + s.a * c.x * min(wide, 6.0) + s.b * c.y; o.pos = vw.vp * vec4f(p, 1.0); o.q = c; var n = normalize(s.n); if (dot(n, vw.eye.xyz - p) < 0.0) { n = -n; }
  var irr = scene_sky(vec3f(0.0, 1.0, 0.0)) * 3.14159 * (0.5 + 0.5 * abs(n.y)) * s.open; for (var i = 0u; i < min(fld.cnt.y, 4u); i++) { let l = lights[i]; if (l.kind == 3u) { let k = dot(n, -l.dir); irr += l.color * (max(k, 0.0) + max(-k, 0.0) * s.thru) * s.open; } } irr += scene_lit(s.p, n, vw.misc.w);
  o.alb = vec4f(s.alb, s.rough); o.n = vec4f(n, s.thru); o.irr = vec4f(irr, r); return o;
}
fn inleaf(q: vec2f) -> bool { return abs(q.x) < (1.0 - q.y * q.y) * 0.9 + 0.08; }
@fragment fn fs_leaf_solid(v: LO) { if (!inleaf(v.q)) { discard; } }
struct FO { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }
@fragment fn fs_leaf(v: LO) -> FO { if (!inleaf(v.q)) { discard; } var o: FO; o.a = vec4f(v.alb.rgb, 1.0); o.b = vec4f(normalize(v.n.xyz), v.alb.w); o.c = vec4f(v.irr.rgb, v.irr.w); o.d = vec4f(-1.0, v.n.w, 1.0, 1.0); return o; }
