// Turns the solid field inside one cube of space into splats lying on its surface.
struct Chunk { lo: vec3f, delta: f32, bricks: u32, cap: u32, first: u32, lit: u32 }
struct Ctr { bricks: atomic<u32>, splats: atomic<u32>, a: atomic<u32>, b: atomic<u32> }
@group(1) @binding(0) var<uniform> ch: Chunk;
@group(1) @binding(1) var<storage, read_write> ctr: Ctr;
@group(1) @binding(2) var<storage, read_write> blist: array<u32>;
@group(1) @binding(3) var<storage, read_write> args: array<u32>;
@group(1) @binding(4) var<storage, read_write> outs: array<Splat>;
@group(1) @binding(6) var<storage, read_write> soft: array<u32>;
const BMAX = 24000u;
@compute @workgroup_size(4, 4, 4) fn bricks(@builtin(global_invocation_id) g: vec3u) {
  let s = ch.delta * 8.0; let c = ch.lo + (vec3f(g) + 0.5) * s; let d = dist(c); if (abs(d) < s * 1.05 + 0.02) { let k = atomicAdd(&ctr.bricks, 1u); if (k < BMAX) { blist[k] = g.x | (g.y << 8u) | (g.z << 16u); } }
}
@compute @workgroup_size(1) fn prep() { args[0] = min(atomicLoad(&ctr.bricks), BMAX); args[1] = 2u; args[2] = 1u; }
fn tb(n: vec3f) -> mat3x3f { let t = normalize(cross(n, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9))); return mat3x3f(t, cross(n, t), n); }
// first: where is there surface? One point for every small cube the surface passes through, moved a little off the lattice
@compute @workgroup_size(8, 8, 4) fn voxels(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_id) l: vec3u) {
  let b = blist[w.x]; let v = vec3f(f32((b & 255u) * 8u + l.x), f32(((b >> 8u) & 255u) * 8u + l.y), f32(((b >> 16u) & 255u) * 8u + l.z + w.y * 4u)); let D = ch.delta; let c = ch.lo + (v + 0.5) * D;
  let d = dist(c); if (abs(d) > D * 1.2) { return; } gather(c, 0.05 + D * 3.5); let n = gradc(c, D * 0.5); var p = c - n * d; let r = h33(c * 977.0 / max(D, 0.001) + vec3f(3.0)); let m = tb(n);
  for (var i = 0; i < 2; i++) { p -= n * dist(p); if (i == 0) { let q = (p - ch.lo) / D - v; if (any(q < vec3f(0.0)) || any(q >= vec3f(1.0))) { return; } p += (m[0] * (r.x - 0.5) + m[1] * (r.y - 0.5)) * D * 0.6; } }
  let at = atomicAdd(&ctr.splats, 1u); if (at < ch.cap) { outs[at] = Splat(p, octE(n), 0u, 0u, 0u, 0u); }
}
@compute @workgroup_size(1) fn prep2() { args[0] = (min(atomicLoad(&ctr.splats), ch.cap) + 63u) / 64u; args[1] = 1u; args[2] = 1u; }
// then: what is it like there?
@compute @workgroup_size(64) fn dress(@builtin(global_invocation_id) g: vec3u) {
  let at = g.x; if (at >= min(atomicLoad(&ctr.splats), ch.cap)) { return; } let D = ch.delta; let c = outs[at].p; gather(c, 0.85 + D * 2.0); let n = gradc(c, max(D, 0.02)); let m = tb(n); let h0 = local(map(c), c); let p = c + n * scene_micro(c, n, h0); let fnn = gradf(p, n, max(D * 0.5, 0.0009));
  let lap = bend(p, m[0], m[1], max(0.045, D)); let ctx = Ctx(sat(lap), sat(-lap), sat(dist(p + n * 0.05 + vec3f(0.0, 0.35, 0.0)) / 0.35), 0.0);
  var mt = Mat(vec3f(0.0), 0.0, 0.0, 0.0, vec3f(0.0), 0.0); let N = select(1, 4, D > 0.007); for (var i = 0; i < N; i++) { var o = h33(c * 313.0 / D + f32(i) * 17.0) - 0.5; if (i == 0) { o = vec3f(0.0); } let k = scene_material(p + (m[0] * o.x + m[1] * o.y) * D * 1.3, fnn, n, h0, ctx); mt.albedo += k.albedo; mt.rough += k.rough; mt.metal += k.metal; mt.wet += k.wet; mt.glow += k.glow; mt.sss += k.sss; } let iN = 1.0 / f32(N); mt.albedo *= iN; mt.rough *= iN; mt.metal *= iN; mt.wet *= iN; mt.glow *= iN; mt.sss *= iN;
  var ao = 1.0; var k = 1.0; for (var i = 1; i <= 5; i++) { let s = 0.03 * f32(i * i); ao -= k * max(0.0, s - dist(p + n * s)) / s * 0.42; k *= 0.62; } ao = clamp(ao, 0.04, 1.0);
  let gl = max(mt.glow.x, max(mt.glow.y, mt.glow.z)); if (gl > 0.02) { mt.albedo = mix(mt.albedo, mt.glow / gl, sat(gl * 4.0)); mt.glow = vec3f(gl); }
  let a = sqrt(clamp(mt.albedo, vec3f(0.0), vec3f(1.0))); outs[at] = Splat(p, octE(fnn), pack4x8unorm(vec4f(a, clamp(mt.rough, 0.03, 1.0))), 0u, pack4x8unorm(vec4f(sat(mt.metal), sat(lap * 0.5 + 0.5), ao, sat(ctx.sky))), pack2x16float(vec2f(gl, clamp(1.0 / max(abs(dot(fnn, n)), 0.01), 1.0, 2.2)))); // a splat on a steep face of the fine relief must reach further to meet its neighbours
}
// ---- standing lights: what reaches each splat directly and after one bounce
fn lamp(p: vec3f, n: vec3f, steps: i32) -> vec3f { var L = vec3f(0.0); for (var i = 0u; i < fld.cnt.y; i++) { let q = lights[i]; let w = q.pos - p; let r = length(w); if (r > q.reach || dot(w, n) <= 0.0) { continue; } let l = w / r; var s = dot(n, l) / (4.0 * PI * (r * r + q.radius * q.radius)); if (q.kind == 1u) { s *= 6.0 * smoothstep(q.cone, mix(q.cone, 1.0, 0.35), dot(-l, q.dir)); } if (s * lum(q.color) < 1e-4) { continue; } L += q.color * s * vis(p + n * 0.006, q.pos - l * q.radius * 1.05, steps); } return L; }
@compute @workgroup_size(64) fn bake(@builtin(global_invocation_id) g: vec3u) {
  let i = ch.first + g.x; if (i >= min(atomicLoad(&ctr.splats), ch.cap)) { return; } let s = outs[i]; let n = octD(s.n); var L = lamp(s.p, n, 48); let N = 4u; var I = vec3f(0.0); let m = tb(n);
  for (var k = 0u; k < N; k++) { let r = h33(s.p * 1931.0 + f32(k) * 7.0); let a = (f32(k) + r.x) * 2.39996; let z = sqrt((f32(k) + r.y) / f32(N)); let d = m * vec3f(z * cos(a), z * sin(a), sqrt(max(0.0, 1.0 - z * z))); var t = 0.03; var hit = false; for (var j = 0; j < 36; j++) { let e = dist(s.p + d * t); if (e < 0.004 + t * 0.003) { hit = true; break; } t += min(e, 1.2); if (t > 18.0) { break; } }
    if (hit) { let q = s.p + d * t; let qn = gradc(q, 0.02); let h = local(map(q), q); let mt = scene_material(q, qn, qn, h, Ctx(0.0, 0.0, 1.0, 0.0)); let b = lamp(q, qn, 28) * mt.albedo; I += b * min(1.0, 0.16 / max(lum(b), 1e-5)); } }
  outs[i].irr = hdrE(L); soft[i] = hdrE(I / f32(N) * 1.35);
}
// neighbours were made one after another, so they lie side by side: sixteen of them share what their few rays found
@compute @workgroup_size(64) fn share(@builtin(global_invocation_id) g: vec3u) {
  let i = g.x; let M = min(atomicLoad(&ctr.splats), ch.cap); if (i >= M) { return; } let n = octD(outs[i].n); let p = outs[i].p; var s = hdrD(soft[i]); var w = 1.0; let a = u32(max(i32(i) - 12, 0)); for (var k = a; k < min(a + 25u, M); k++) { if (k == i) { continue; } let q = sat(dot(n, octD(outs[k].n))) * sat(1.0 - distance(p, outs[k].p) / (ch.delta * 14.0)); s += hdrD(soft[k]) * q; w += q; }
  outs[i].irr = hdrE(hdrD(outs[i].irr) + s / w);
}
// ---- a small block of the field round the walker, for feet and shoulders
@group(1) @binding(5) var<storage, read_write> probe: array<f32>;
@compute @workgroup_size(4, 4, 4) fn feel(@builtin(global_invocation_id) g: vec3u) { probe[g.x + 32u * (g.y + 32u * g.z)] = dist(ch.lo + vec3f(g) * ch.delta); }
