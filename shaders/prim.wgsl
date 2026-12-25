// Solids. Mirrors src/plan.rs and src/sdf.rs.
struct Prim { pos: vec3f, kind: u32, rot: vec4f, size: vec3f, round: f32, par: vec4f, mat: u32, op: u32, blend: f32, seed: u32, lo: vec3f, layer: u32, hi: vec3f, id: u32 }
struct Light { pos: vec3f, radius: f32, color: vec3f, kind: u32, dir: vec3f, cone: f32, reach: f32, flicker: f32, seed: u32, pad: u32 }
struct Water { lo: vec3f, level: f32, hi: vec3f, murk: f32, tint: vec3f, flow: f32, mask: vec4u } // mask: 1 + where its outline begins in idx (0: the whole box is water), cells along x and z
// what is here: signed distance, material, the prim's seed and two free tags, the prim's own local position (for grain, boards, courses)
struct Hit { d: f32, mat: u32, seed: u32, tag: vec2f, lp: vec3f, dim: vec3f }
fn unrot(v: vec3f, q: vec4f) -> vec3f { let u = -q.xyz; let t = 2.0 * cross(u, v); return v + q.w * t + cross(u, t); }
fn hashv(a: u32, b: u32) -> f32 { var h = 0x9e3779b9u; h ^= a; h *= 0x85ebca6bu; h ^= h >> 13u; h *= 0xc2b2ae35u; h ^= h >> 16u; h ^= b; h *= 0x85ebca6bu; h ^= h >> 13u; h *= 0xc2b2ae35u; h ^= h >> 16u; return f32(h >> 8u) / 16777216.0; }
fn sdBox(p: vec3f, h: vec3f, r: f32) -> f32 { let q = abs(p) - (h - r); return length(max(q, vec3f(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
fn capEnd(a: f32, b: f32, r: f32) -> f32 { return min(max(a, b), 0.0) + length(max(vec2f(a, b), vec2f(0.0))) - r; }
fn sdBezier(p: Prim, w: vec3f) -> f32 {
  let a = p.pos; let b = p.rot.xyz; let c = p.size; var sq = p.par.x; if (sq <= 0.0) { sq = 1.0; } var bd = 1e9; var bt = 0.0; let iv = vec3f(1.0, 1.0 / sq, 1.0);
  let A = (a - w) * iv; let B = 2.0 * (b - a) * iv; let C = (a - 2.0 * b + c) * iv;
  for (var i = 0; i <= 6; i++) { let t = f32(i) / 6.0; let v = A + (B + C * t) * t; let d = dot(v, v); if (d < bd) { bd = d; bt = t; } }
  let k3 = 2.0 * dot(C, C); let k2 = 3.0 * dot(B, C); let k1 = dot(B, B) + 2.0 * dot(A, C); let k0 = dot(A, B); // the nearest point exactly: anything less leaves a crease at every step
  for (var i = 0; i < 4; i++) { let f = ((k3 * bt + k2) * bt + k1) * bt + k0; let g = max((3.0 * k3 * bt + 2.0 * k2) * bt + k1, 0.12 * k1 + 1e-6); bt = clamp(bt - clamp(f / max(g, 1e-6), -0.12, 0.12), 0.0, 1.0); }
  let ev = A + (B + C * bt) * bt; bd = dot(ev, ev);
  return (sqrt(bd) - mix(p.rot.w, p.round, bt)) * min(sq, 1.0);
}
fn sdPrim(p: Prim, w: vec3f) -> f32 {
  if (p.kind == 9u) { return sdBezier(p, w); }
  let l = unrot(w - p.pos, p.rot); let s = p.size;
  switch (p.kind) {
    case 0u: { return sdBox(l, s, p.round); }
    case 1u: { let k0 = length(l / s); let k1 = length(l / (s * s)); if (k1 < 1e-6) { return -min(s.x, min(s.y, s.z)); } return k0 * (k0 - 1.0) / k1; }
    case 2u: { let t = clamp((l.y + s.y) / max(2.0 * s.y, 1e-5), 0.0, 1.0); return length(vec3f(l.x, l.y + s.y - t * 2.0 * s.y, l.z)) - mix(s.x, p.par.x, t); }
    case 3u: { let r = length(l.xz); var dr = r - s.x; if (p.par.x > 0.0) { dr = abs(r - (s.x + p.par.x) * 0.5) - (s.x - p.par.x) * 0.5; } return capEnd(dr + p.round, abs(l.y) - s.y + p.round, p.round); }
    case 4u: { let t = clamp((l.y + s.y) / (2.0 * s.y), 0.0, 1.0); let sl = (p.par.x - p.par.y) / (2.0 * s.y); return capEnd((length(l.xz) - mix(p.par.x, p.par.y, t)) / sqrt(1.0 + sl * sl) + p.round, abs(l.y) - s.y + p.round, p.round); }
    case 5u: { let a = abs(atan2(l.z, l.x)); if (a > p.par.z) { return length(vec3f(l.x, l.y, abs(l.z)) - vec3f(p.par.x * cos(p.par.z), 0.0, p.par.x * sin(p.par.z))) - p.par.y; } return length(vec2f(length(l.xz) - p.par.x, l.y)) - p.par.y; }
    case 6u: { let sp = p.par.x; let ri = p.par.y; var e = 0.0; if (l.y > sp) { let v = vec2f(l.x, l.y - sp); let r = vec2f(s.x, ri); let k0 = length(v / r); let k1 = length(v / (r * r)); if (k1 < 1e-6) { e = -min(r.x, r.y); } else { e = k0 * (k0 - 1.0) / k1; } } else { e = max(abs(l.x) - s.x, -l.y); } let z = abs(l.z) - s.z; if (e > 0.0 && z > 0.0) { return length(vec2f(e, z)); } return max(e, z); }
    case 7u: { var d = sdBox(l, s, 0.0); let n = u32(p.par.x); for (var i = 0u; i < n; i++) { let a = hashv(p.seed, i * 3u) * 6.2831853; let z = hashv(p.seed, i * 3u + 1u) * 2.0 - 1.0; let r = sqrt(1.0 - z * z); let nn = vec3f(r * cos(a), z, r * sin(a)); d = max(d, dot(nn, l) - dot(abs(nn), s) * (0.42 + 0.3 * hashv(p.seed, i * 3u + 2u))); } return d - p.round; }
    case 8u: { return max(sdBox(l, s, 0.0), dot(normalize(vec3f(s.y, s.x, 0.0)), l)) - p.round; }
    case 10u: { let n = p.par.x; let g = p.par.y; let r = p.par.z; let i = clamp(floor(l.z / g), 0.0, n - 1.0); var d = 1e9; for (var k = -1.0; k < 1.5; k += 1.0) { let c = clamp(i + k, 0.0, n - 1.0); let top = (c + 1.0) * r; let h = top * 0.5 + 0.3; d = min(d, sdBox(l - vec3f(0.0, top - h, (c + 0.5) * g), vec3f(s.x, h, g * 0.5 + 0.004), 0.0)); } return d - p.round; }
    case 11u: { return sdBox(l + vec3f(0.0, s.y, 0.0), s, p.round); }
    //CAST case 19u: { return sdCast(p, l); }
    default: { return 1e3; }
  }
}
fn smin(a: f32, b: f32, k: f32) -> f32 { if (k <= 0.0) { return min(a, b); } let h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
