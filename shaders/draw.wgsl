// Splats to picture. 1) every splat as a small solid disc, depth only, set back a little: nothing behind a surface can ever show.
// 2) the splats that lie on that surface, blended together by their gaussian weights into colour, normal, gloss. 3) light, once per pixel (shade.wgsl).
struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f, haze: vec4f }
@group(0) @binding(0) var<uniform> vw: View;
@group(0) @binding(1) var<storage, read> splats: array<Splat>;
struct VO { @builtin(position) pos: vec4f, @location(0) q: vec2f, @location(1) @interpolate(flat) i: u32, @location(2) dist: f32 }
// one triangle round the disc: half the corners of a square, and there are millions of them
const Q = array<vec2f, 3>(vec2f(0.0, 2.0), vec2f(-1.7320508, -1.0), vec2f(1.7320508, -1.0));
fn corner(vi: u32, k: f32, back: f32, tor: bool, D: f32) -> VO {
  let i = vi / 3u; let s = splats[i]; var o: VO; /* the look out of the water: what lies under it is not there */ if (tor && vw.misc.y < -0.5 && s.p.y < vw.misc.x) { o.pos = vec4f(0.0, 0.0, -1.0, 0.0); return o; } var n = octD(s.n); var e = vw.eye.xyz; if (tor) { e = vw.tpos.xyz; } let v = e - s.p; let r = length(v); if (dot(n, v) < -0.12 * r) { o.pos = vec4f(0.0, 0.0, -1.0, 0.0); return o; }
  let curved = smoothstep(0.15, 0.6, unpack4x8unorm(s.mr).y * 2.0 - 1.0); if (tor) { n = normalize(mix(n, v / r, curved)); } // for the shadow of a rod its splats turn to the torch, so that they close up to a line instead of a row of dots
  let t = normalize(cross(n, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9))); let b = cross(n, t); let c = Q[vi % 3u]; var R = D * k * unpack2x16float(s.glow).y; let round = 0.5 * curved; if (!tor) { R *= 1.0 - round * smoothstep(0.015, 0.03, D); R = max(R, r * vw.px.z * 0.9 * k); } else { R *= 1.0 - 0.8 * round; } let p = s.p + (t * c.x + b * c.y) * R - v / r * (back * D * select(1.0, 1.0 + 1.6 * curved, tor) + select(0.0, 0.004, tor));
  if (tor) { o.pos = vw.tvp * vec4f(p, 1.0); } else { o.pos = vw.vp * vec4f(p, 1.0); } o.q = c; o.i = i; o.dist = r; return o;
}
// the splat spacing of a piece of the world comes in the instance number: spacing = 1 mm x instance
@vertex fn vs_solid(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VO { return corner(vi, 1.2, 2.2, false, f32(ii) * 0.001); }
@vertex fn vs_shadow(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VO { return corner(vi, 1.15, 0.5, true, f32(ii) * 0.001); }
@fragment fn fs_solid(v: VO) { if (dot(v.q, v.q) > 1.0) { discard; } }
@vertex fn vs_soft(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VO { return corner(vi, 1.75, 0.0, false, f32(ii) * 0.001); }
struct FO { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }
@fragment fn fs_soft(v: VO) -> FO {
  let r2 = dot(v.q, v.q); if (r2 > 1.0) { discard; } let w = exp(-r2 * 4.2) - 0.015; let s = splats[v.i]; let a = unpack4x8unorm(s.alb); let m = unpack4x8unorm(s.mr); var o: FO;
  o.a = vec4f(a.rgb * a.rgb * w, w); o.b = vec4f(octD(s.n) * w, a.a * w); o.c = vec4f((hdrD(s.irr) + unpack2x16float(s.glow).x * 3.14159265) * w, v.dist * w); o.d = vec4f(m.x * w, m.y * w, m.z * w, m.w * w); return o;
}
