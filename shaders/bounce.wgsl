// The torch's light where it lands: 96 small sources that stand for everything it bounces off
struct Bounce { p: vec4f, n: vec4f, c: vec4f }
struct BU { tpos: vec4f, ax: vec4f, right: vec4f, up: vec4f, torch: vec4f, tvp: mat4x4f }
@group(1) @binding(0) var<uniform> bu: BU;
@group(1) @binding(1) var<storage, read_write> bnc: array<Bounce>;
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
@group(1) @binding(2) var shad: texture_depth_2d;
// a number that is none, or endless, must never get into the memory of these sources: every pixel adds up all of them, so one bad source makes the whole picture black, and for good
fn bad(v: vec4f) -> bool { return any((bitcast<vec4u>(v) & vec4u(0x7f800000u)) == vec4u(0x7f800000u)); }
fn spoilt(b: Bounce) -> bool { return bad(b.p) || bad(b.n) || bad(b.c); }
// four lanes to a source: each asks for one corner of its slope, the first goes on alone
var<workgroup> corner: array<vec3f, 32>;
@compute @workgroup_size(32) fn main(@builtin(global_invocation_id) g: vec3u, @builtin(local_invocation_index) li: u32) {
  let i = g.x / 4u; let N = 96.0; let u0 = (f32(i) + 0.5) / N; let q = 0.02 + 0.84 * u0 * sqrt(u0); let a = f32(i) * 2.399963; let dq = 0.84 * 1.5 * sqrt(u0) / N; let om = 2.0 * PI * sin(q) * dq;
  let d = normalize(bu.ax.xyz * cos(q) + (bu.right.xyz * cos(a) + bu.up.xyz * sin(a)) * sin(q)); let k4 = bu.tvp * vec4f(bu.tpos.xyz + d, 1.0); let sz = vec2f(textureDimensions(shad)); let z = textureLoad(shad, vec2i(clamp((k4.xy / k4.w * vec2f(0.5, -0.5) + 0.5) * sz, vec2f(0.0), sz - 1.0)), 0); let t = 0.05 / max(z, 1e-6) / k4.w; let hit = z > 0.0012; // the torch's own depth picture says where it lands
  let p = bu.tpos.xyz + d * t; if (hit) { gather(p, 0.14 + REACH_); care_ = 0.10; let e = tet(i32(li & 3u)); corner[li] = e * dist(p + e * 0.03); } workgroupBarrier(); if ((li & 3u) > 0u || i >= 96u) { return; }
  var o = Bounce(vec4f(0.0), vec4f(0.0), vec4f(0.0)); if (hit) { let n = normalize(corner[li] + corner[li + 1u] + corner[li + 2u] + corner[li + 3u] + vec3f(1e-9)); let h = local(map(p), p); let m = scene_material(p, n, n, h, Ctx(0.0, 0.0, 1.0, 0.0)); let fl = bu.torch.w * beam(q) * om; o = Bounce(vec4f(p + n * 0.02, 1.0), vec4f(n, 0.0), vec4f(m.albedo * bu.torch.rgb * fl / PI, 0.0)); }
  let none = Bounce(vec4f(0.0), vec4f(0.0), vec4f(0.0)); if (spoilt(o)) { o = none; }
  var was = bnc[i]; if (spoilt(was)) { was = none; }
  let k = bu.right.w; if (was.p.w > 0.0 && o.p.w > 0.0) { o.p = mix(was.p, o.p, k); o.n = vec4f(normalize(mix(was.n.xyz, o.n.xyz, k) + vec3f(1e-5)), 0.0); o.c = mix(was.c, o.c, k); } bnc[i] = o;
}
