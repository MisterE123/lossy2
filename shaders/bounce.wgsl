// The torch's light where it lands: 96 small sources that stand for everything it bounces off
struct Bounce { p: vec4f, n: vec4f, c: vec4f }
struct BU { tpos: vec4f, ax: vec4f, right: vec4f, up: vec4f, torch: vec4f }
@group(1) @binding(0) var<uniform> bu: BU;
@group(1) @binding(1) var<storage, read_write> bnc: array<Bounce>;
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
@compute @workgroup_size(32) fn main(@builtin(global_invocation_id) g: vec3u) {
  let i = g.x; if (i >= 96u) { return; } let N = 96.0; let u0 = (f32(i) + 0.5) / N; let q = 0.02 + 1.08 * u0 * sqrt(u0); let a = f32(i) * 2.399963; let dq = 1.08 * 1.5 * sqrt(u0) / N; let om = 2.0 * PI * sin(q) * dq;
  let d = normalize(bu.ax.xyz * cos(q) + (bu.right.xyz * cos(a) + bu.up.xyz * sin(a)) * sin(q)); var t = 0.05; var hit = false; for (var k = 0; k < 56; k++) { let e = dist(bu.tpos.xyz + d * t); if (e < 0.003 + t * 0.002) { hit = true; break; } t += min(e * 0.95, 1.2); if (t > 40.0) { break; } }
  var o = Bounce(vec4f(0.0), vec4f(0.0), vec4f(0.0)); if (hit) { let p = bu.tpos.xyz + d * t; let n = gradc(p, 0.03); let h = local(map(p), p); let m = scene_material(p, n, n, h, Ctx(0.0, 0.0, 1.0, 0.0)); let fl = bu.torch.w * beam(q) * om; o = Bounce(vec4f(p + n * 0.02, 1.0), vec4f(n, 0.0), vec4f(m.albedo * bu.torch.rgb * fl / PI, 0.0)); }
  let was = bnc[i]; let k = bu.right.w; if (was.p.w > 0.0 && o.p.w > 0.0) { o.p = mix(was.p, o.p, k); o.n = vec4f(normalize(mix(was.n.xyz, o.n.xyz, k) + vec3f(1e-5)), 0.0); o.c = mix(was.c, o.c, k); } bnc[i] = o;
}
