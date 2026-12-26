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
  var ev = A + (B + C * bt) * bt; bd = dot(ev, ev);
  // the ground of a passage where it stands out into another way: its sides are the rim of a ledge, its top stays as it is
  if (p.par.z > 0.0) { let R = mix(p.rot.w, p.round, bt); let k = 2.4 * p.par.z; let q = length(ev.xz); let out = (sqrt(bd) - R - k) * min(sq, 1.0); /* a lower bound does only where it cannot matter any more: anywhere else the ground would jump, and tear */ if (bd > (R + k + 0.4) * (R + k + 0.4) && out > soFar_) { return out; } let T = B + 2.0 * C * bt; let g = clamp(abs(dot(ev, T)) / (max(length(T), 1e-5) * R) / 0.45 - 0.33, 0.0, 1.0); if (g > 0.0 && q > 0.55 * R && bd > (R - 0.7) * (R - 0.7) * step(0.7, R)) { let f = R / max(R + p.par.z * rim(w) * g * smoothstep(0.55, 0.95, q / R), R * 0.6); ev = vec3f(ev.x * f, ev.y, ev.z * f); bd = dot(ev, ev); } }
  return (sqrt(bd) - mix(p.rot.w, p.round, bt)) * min(sq, 1.0);
}
fn hash3(a: u32, b: u32) -> vec3f { return vec3f(pcg3(vec3u(a, b, 77u)) >> vec3u(8u)) / 16777216.0; }
// A block that broke out of a bed, by hand of nobody: par.z = size of its larger chips in metres. Mirrored in src/sdf.rs, number for number.
// top and bottom are bedding planes, a little wavy; the sides are joints that broke back bed by bed, each by its own measure; along the edges flakes are gone, here none, there many; corners are lost; some blocks are cracked through
// what is already nearer than this hides the chips (set by map)
var<private> soFar_: f32 = 1e9;
// who asks only wants to know whether the surface is nearer than this: farther off the plain shape will do
var<private> care_: f32 = 1e9;
// how far the edge of one bed stands back, in chips
fn bedFace(q: vec3f, n1: f32, n2: f32) -> f32 { let w = q.y * 6.2831853; return 0.55 * q.z + 0.9 * abs(n1 * cos(w) + n2 * sin(w)); }
// where bed i of a block begins
fn bedEdge(p: Prim, i: f32, m: f32, th: f32) -> f32 { if (i < 0.5) { return -1e3; } if (i > m - 0.5) { return 1e3; } return (i + 0.6 * (hash3(p.seed, 100u + u32(i)).x - 0.5)) * th - p.size.y; }
// Inside, the border between two beds is no surface: what counts is how far it is to where the next bed ends. (Once it was taken for one: a skin of distance 0 through the middle of every hollow, which the relief of the rock blew up into slabs floating in the air, and slits that ran into the blocks)
fn bedNext(d: f32, h: f32, f: f32) -> f32 { if (d < 0.0) { let g = max(-f, 0.0); return max(d, -sqrt(h * h + g * g)); } return min(d, max(h, f)); }
fn broken(p: Prim, l: vec3f) -> f32 {
  let s = p.size; let k = p.par.z; let e0 = abs(l) - s; var a = max(e0.x, e0.z); var b = min(e0.x, e0.z); let c = e0.y; let n = u32(p.par.x);
  for (var i = 0u; i < n; i++) { let q = hash3(p.seed, i); let t = q.x * 6.2831853; let z = q.y * 2.0 - 1.0; let r = sqrt(1.0 - z * z); let nn = vec3f(r * cos(t), z, r * sin(t)); let e = dot(nn, l) - dot(abs(nn), s) * (0.42 + 0.3 * q.z); if (e > a) { b = a; a = e; } else if (e > b) { b = e; } }
  let whole = max(a, c); /* chips only ever take away: outside and deep inside the plain shape is enough. But not close by: there the true face may lie half a metre deeper, and where a hollow says that it begins just here, the relief of the rock (up to some 20 cm) breaks through and opens a slit along the plain shape. And whoever asks with little care must hear the same: else a square is passed over that holds surface */ if (whole > min(select(0.07, 0.30, p.op == 1u), min(soFar_, care_ + select(0.0, 0.25, p.op == 1u))) || whole < -3.0 * k) { return whole - p.round; }
  let o = hash3(p.seed, 91u) * 60.0 + p.pos.xzy * 0.37; let dice = hash3(p.seed, 92u); let f = 0.16 / k;
  let n1 = gn(vec3f(l.x, 0.0, l.z) * f * 1.5 + o); let n2 = gn(l * f * 3.1 + o.zxy);
  // the beds: 2 to 6 in a block
  let m = 2.0 + floor(dice.x * 4.99); let th = 2.0 * s.y / m; var side = 1e9;
  // a face is worked out only where it could be the outer one: gn stays within 0.9
  let least = whole - 0.33 * k; if (a + 1.70 * k < least) { side = least; } else { var j = clamp(floor((l.y + s.y) / th), 0.0, m - 1.0); var lo = bedEdge(p, j, m, th); var hi = bedEdge(p, j + 1.0, m, th); if (l.y < lo) { j -= 1.0; hi = lo; lo = bedEdge(p, j, m, th); } else if (l.y > hi) { j += 1.0; lo = hi; hi = bedEdge(p, j + 1.0, m, th); }
    let g = u32(j); side = a + k * bedFace(hash3(p.seed, 100u + g), n1, n2); if (hi - l.y < abs(side)) { side = bedNext(side, hi - l.y, a + k * bedFace(hash3(p.seed, 101u + g), n1, n2)); } if (l.y - lo < abs(side)) { side = bedNext(side, l.y - lo, a + k * bedFace(hash3(p.seed, 99u + g), n1, n2)); } }
  var d = max(c + k * (0.10 + 0.22 * n1 + 0.14 * n2), side);
  // edges and corners: far from them there is nothing to chip
  let ac = 0.5 * (a + c); let ab = 0.5 * (a + b); let abc = (a + b + c) / 3.0; if (ac + 1.80 * k > least || ab + 1.95 * k > least || abc + 4.9 * k > least) { let n3 = gn(l * f + o.yzx); let n4 = abs(n2) * 1.1;
  d = max(d, ac + k * (0.06 + 1.30 * max(n3 + 0.02, 0.0) + 0.55 * n4));
  d = max(d, ab + k * (0.10 + 1.50 * max(0.02 - n3, 0.0) + 0.45 * n4));
  d = max(d, abc + k * (0.15 + 2.4 * max(n1 + n3, 0.0) + 0.4 * n4)); }
  // a joint that opened when it came down: not in the hollow it left, there it would be a wall standing in the air
  if (p.op != 1u && dice.y < 0.45 && k > 0.03) { let t = dice.z * 6.2831853; let u = l.x * cos(t) + l.z * sin(t) - (fract(dice.z * 57.0) - 0.5) * min(s.x, s.z) + 0.06 * n1 + 0.03 * n2 + 0.10 * l.y; d = max(d, (0.05 + 0.10 * n1) * k - abs(u) * 0.9); }
  return d - p.round;
}
// the ground of a hollow where it stands out into another way: a ledge of rock, never a drum. Its rim runs in and out (outwards only, so that it still reaches the walls of its own hollow), bed by bed, and it draws in below. par.z: how much
var<private> rimP_: vec3f = vec3f(1e9); var<private> rimV_: f32 = 0.0;
fn rim(w: vec3f) -> f32 { if (all(w == rimP_)) { return rimV_; } rimP_ = w; let a = gn(w * 0.95); let b = gn(w * vec3f(2.9, 1.1, 2.9) + 7.0); let j = floor(w.y / 0.23 + 1.6 * gn(vec3f(w.x, 0.0, w.z) * 0.45 + 3.0)); rimV_ = clamp(2.0 * a + 0.8 * b - 0.8 + 0.75 * (hashv(bitcast<u32>(i32(j)), 77u) - 0.5), -1.6, 0.5); return rimV_; }
fn ledge(p: Prim, w: vec3f, under: f32, dr0: f32) -> f32 {
  let k = p.par.z; let dr = dr0 + 0.35 * max(under - 0.35, 0.0); if (dr < -0.7 || under < -0.6) { return dr; } if (dr > 2.4 * k + 0.4) { return dr - 2.4 * k; }
  return dr - k * rim(w);
}
fn sdPrim(p: Prim, w: vec3f) -> f32 {
  if (p.kind == 9u) { return sdBezier(p, w); }
  let l = unrot(w - p.pos, p.rot); let s = p.size;
  switch (p.kind) {
    case 0u: { return sdBox(l, s, p.round); }
    case 1u: { let k0 = length(l / s); let k1 = length(l / (s * s)); if (k1 < 1e-6) { return -min(s.x, min(s.y, s.z)); } return k0 * (k0 - 1.0) / k1; }
    case 2u: { let t = clamp((l.y + s.y) / max(2.0 * s.y, 1e-5), 0.0, 1.0); return length(vec3f(l.x, l.y + s.y - t * 2.0 * s.y, l.z)) - mix(s.x, p.par.x, t); }
    case 3u: { let r = length(l.xz); var dr = r - s.x; if (p.par.x > 0.0) { dr = abs(r - (s.x + p.par.x) * 0.5) - (s.x - p.par.x) * 0.5; } if (p.par.z > 0.0) { dr = ledge(p, w, s.y - l.y, dr); } return capEnd(dr + p.round, abs(l.y) - s.y + p.round, p.round); }
    case 4u: { let t = clamp((l.y + s.y) / (2.0 * s.y), 0.0, 1.0); let sl = (p.par.x - p.par.y) / (2.0 * s.y); return capEnd((length(l.xz) - mix(p.par.x, p.par.y, t)) / sqrt(1.0 + sl * sl) + p.round, abs(l.y) - s.y + p.round, p.round); }
    case 5u: { let a = abs(atan2(l.z, l.x)); if (a > p.par.z) { return length(vec3f(l.x, l.y, abs(l.z)) - vec3f(p.par.x * cos(p.par.z), 0.0, p.par.x * sin(p.par.z))) - p.par.y; } return length(vec2f(length(l.xz) - p.par.x, l.y)) - p.par.y; }
    case 6u: { let sp = p.par.x; let ri = p.par.y; var e = 0.0; if (l.y > sp) { let v = vec2f(l.x, l.y - sp); let r = vec2f(s.x, ri); let k0 = length(v / r); let k1 = length(v / (r * r)); if (k1 < 1e-6) { e = -min(r.x, r.y); } else { e = k0 * (k0 - 1.0) / k1; } } else { e = max(abs(l.x) - s.x, -l.y); } let z = abs(l.z) - s.z; if (e > 0.0 && z > 0.0) { return length(vec2f(e, z)); } return max(e, z); }
    case 7u: { if (p.par.z > 0.0) { return broken(p, l); } var d = sdBox(l, s, 0.0); let n = u32(p.par.x); for (var i = 0u; i < n; i++) { let a = hashv(p.seed, i * 3u) * 6.2831853; let z = hashv(p.seed, i * 3u + 1u) * 2.0 - 1.0; let r = sqrt(1.0 - z * z); let nn = vec3f(r * cos(a), z, r * sin(a)); d = max(d, dot(nn, l) - dot(abs(nn), s) * (0.42 + 0.3 * hashv(p.seed, i * 3u + 2u))); } return d - p.round; }
    case 8u: { return max(sdBox(l, s, 0.0), dot(normalize(vec3f(s.y, s.x, 0.0)), l)) - p.round; }
    case 10u: { let n = p.par.x; let g = p.par.y; let r = p.par.z; let i = clamp(floor(l.z / g), 0.0, n - 1.0); var d = 1e9; for (var k = -1.0; k < 1.5; k += 1.0) { let c = clamp(i + k, 0.0, n - 1.0); let top = (c + 1.0) * r; let h = top * 0.5 + 0.3; d = min(d, sdBox(l - vec3f(0.0, top - h, (c + 0.5) * g), vec3f(s.x, h, g * 0.5 + 0.004), 0.0)); } return d - p.round; }
    case 11u: { return sdBox(l + vec3f(0.0, s.y, 0.0), s, p.round); }
    //CAST case 19u: { return sdCast(p, l); }
    default: { return 1e3; }
  }
}
fn smin(a: f32, b: f32, k: f32) -> f32 { if (k <= 0.0) { return min(a, b); } let h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
