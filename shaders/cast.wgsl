// Grown bodies given as small volumes (solid kind 19). Mirrors src/casts.rs, which also says how a body lies in the buffer.
// This file, and every line that begins with //CAST in the others, is only there for scenes that have such bodies (crate::gpu::with_bodies): all other scenes get the very same program as before.
@group(0) @binding(13) var<storage, read> casts: array<u32>;
// a hit on a body carries its number in place of a material
const CASTS = 0x80000000u;
// ---- The air round the eye (src/air.rs): how far it is to the rock, kept at places 12, 25 and 50 cm apart in bricks of 8 x 8 x 8, at the end of this same store. A line of sight crosses open air with it at the price of a look into memory, instead of asking dozens of solids at every step. -1: not known here
const AIR_N = 24; const AIR_W = 516u; const AIR_L = 3u; const AIR_B = 13824u;
fn airBrick(b: vec3i, l: u32, base: u32) -> u32 { let m = ((b % AIR_N) + AIR_N) % AIR_N; let at = base + (l * AIR_B + u32(m.x + AIR_N * (m.y + AIR_N * m.z))) * AIR_W; return select(at + 4u, 0u, casts[at + 3u] != 1u || casts[at] != bitcast<u32>(b.x) || casts[at + 1u] != bitcast<u32>(b.y) || casts[at + 2u] != bitcast<u32>(b.z)); }
fn airAt(p: vec3f) -> f32 { let n = arrayLength(&casts); let all_ = AIR_W * AIR_L * AIR_B; if (n <= all_ + 64u) { return -1.0; }
  for (var l = 0u; l < AIR_L; l++) { let s = 0.125 * f32(1u << l); let v = vec3i(floor(p / s)); let at = airBrick(v >> vec3u(3u), l, n - all_); if (at == 0u) { continue; }
    let q = vec3u(v & vec3i(7)); let d = bitcast<f32>(casts[at + q.x + 8u * (q.y + 8u * q.z)]); /* what is known is the middle of the small cube; the relief of the rock and its flatter slopes are allowed for */ return d * 0.92 - distance(p, (vec3f(v) + 0.5) * s) - 0.03; }
  return -1.0; }
// The same, read smoothly between the places it is kept at: not on the safe side, but true to a few centimetres, and that is all that light needs which has come some way. -1e3: not known here
// light on its way that comes to the water goes on mirrored: what lies under this height is asked over it instead (gen.wgsl, bake)
var<private> fold_: f32 = -1e9;
fn folded(p: vec3f) -> vec3f { return vec3f(p.x, max(p.y, 2.0 * fold_ - p.y), p.z); }
fn airSoft(p0: vec3f) -> f32 { let p = folded(p0); let n = arrayLength(&casts); let all_ = AIR_W * AIR_L * AIR_B; if (n <= all_ + 64u) { return -1e3; }
  for (var l = 0u; l < AIR_L; l++) { let q = p / (0.125 * f32(1u << l)) - 0.5; let v = vec3i(floor(q)); let f = q - floor(q); let b0 = v >> vec3u(3u); let one = all((v & vec3i(7)) < vec3i(7)); var at = airBrick(b0, l, n - all_); if (at == 0u) { continue; } var o = 0.0; var i = 0u;
    for (; i < 8u; i++) { let c = v + vec3i(vec3u(i & 1u, (i >> 1u) & 1u, i >> 2u)); if (!one) { at = airBrick(c >> vec3u(3u), l, n - all_); if (at == 0u) { break; } } let k = vec3u(c & vec3i(7)); let w = mix(1.0 - f, f, vec3f(c - v)); /* how deep the rock is does not matter, and would eat away what is thin */ o += max(bitcast<f32>(casts[at + k.x + 8u * (k.y + 8u * k.z)]), -0.06) * w.x * w.y * w.z; } if (i == 8u) { return o; } }
  return -1e3; }
// a ray of light through it, from o to e: 1 it arrives, 0 it meets rock (at metT_, counted from o), -1 it comes to where nothing is known (after metT_)
var<private> metT_: f32;
fn airWalk(o: vec3f, e: vec3f) -> f32 { let v = e - o; let L = length(v); let d = v / max(L, 1e-6); var t = 0.0; for (var k = 0; k < 96; k++) { if (t > L - 0.15) { return 1.0; } let a = airSoft(o + d * t); if (a < -900.0) { metT_ = t; return -1.0; } if (a < 0.0) { metT_ = t; return 0.0; } t += clamp(a * 0.9, 0.05, 2.0); } metT_ = t; return 0.0; }
// what the last map() saw: how far the nearest body was, which one, and how far everything before it
var<private> castD_: f32 = 1e3; var<private> castK_: u32 = 0u; var<private> castR_: f32 = 1e3; var<private> castC_: f32 = 0.0;
fn matOf(k: u32) -> u32 { if (prims[k].kind == 19u) { return CASTS | k; } return prims[k].mat; }
// big cube c and the place in it (0 to 16 cells), k: the first word of its data or 0; b: block in it, f: place in that (0 to 4), r: how it is written, d: its first word
struct CSeek { at: u32, nb: vec3u, c: vec3u, g: vec3f, out: f32, cell: f32, k: u32, b: vec3u, f: vec3f, r: u32, d: u32 }
fn castSeek(at: u32, l: vec3f) -> CSeek {
  var s: CSeek; s.at = at; s.nb = vec3u(casts[at], casts[at + 1u], casts[at + 2u]); s.cell = bitcast<f32>(casts[at + 3u]); let q = (l - bitcast<vec3f>(vec3u(casts[at + 4u], casts[at + 5u], casts[at + 6u]))) / s.cell; let c = clamp(q, vec3f(0.0), vec3f(s.nb * 16u));
  s.c = min(vec3u(c) >> vec3u(4u), s.nb - 1u); s.g = c - vec3f(s.c * 16u); s.out = length(q - c); let i = casts[at + casts[at + 9u] + s.c.x + s.nb.x * (s.c.y + s.nb.y * s.c.z)]; s.r = 0xffffu;
  if (i > 0u) { s.k = at + casts[at + 10u] + i - 1u; s.b = min(vec3u(s.g) >> vec3u(2u), vec3u(3u)); s.f = s.g - vec3f(s.b * 4u); let j = s.b.x + 4u * (s.b.y + 4u * s.b.z); s.r = extractBits(casts[s.k + (j >> 1u)], (j & 1u) * 16u, 16u); s.d = s.k + (s.r & 4095u) * 2u; }
  return s;
}
fn cnib(a: u32, i: u32) -> f32 { return f32(extractBits(casts[a + (i >> 3u)], (i & 7u) * 4u, 4u)); }
// distance; l: from where it holds on, turned into its own axes, in metres of the world
fn sdCast(p: Prim, l: vec3f) -> f32 {
  let at = p.seed; if (at == 0u) { return 1e3; } let s = castSeek(at, l / p.round); var e = array<f32, 8>(); var g = s.g / 16.0; var plane = 0.0; let how = select(s.r / 20480u, 0u, s.r == 0xffffu);
  if (s.k == 0u) { let ex = s.nb.xy + 1u; let c = at + casts[at + 8u] + 2u * (s.c.x + ex.x * (s.c.y + ex.y * s.c.z)); for (var i = 0u; i < 8u; i++) { e[i] = bitcast<f32>(casts[c + 2u * ((i & 1u) + ex.x * (((i >> 1u) & 1u) + ex.y * (i >> 2u)))]); } }
  else if (how == 0u) { g = s.f / 4.0; let j0 = s.b.x + 5u * (s.b.y + 5u * s.b.z); for (var i = 0u; i < 8u; i++) { let j = j0 + (i & 1u) + 5u * ((i >> 1u) & 1u) + 25u * (i >> 2u); e[i] = f32(extractBits(bitcast<i32>(casts[s.k + 32u + (j >> 2u)]), (j & 3u) * 8u, 8u)) / 6.0; } }
  else {
    let q = min(floor(s.f), vec3f(3.0)); g = s.f - q; let u = vec3u(q); let a = bitcast<i32>(casts[s.d]); let c = bitcast<i32>(casts[s.d + 1u]); plane = f32(extractBits(a, 0u, 12u)) / 128.0 + dot(vec3f(vec3i(extractBits(a, 12u, 10u), extractBits(a, 22u, 10u), extractBits(c, 0u, 10u))), s.f - 2.0) / 256.0;
    let r = f32(extractBits(casts[s.d + 1u], 10u, 8u)) / 255.0; let j0 = u.x + 5u * (u.y + 5u * u.z); if (how == 1u) { for (var i = 0u; i < 8u; i++) { e[i] = r * r * 0.6 * cnib(s.d + 2u, j0 + (i & 1u) + 5u * ((i >> 1u) & 1u) + 25u * (i >> 2u)); } } else { for (var i = 0u; i < 8u; i++) { let j = j0 + (i & 1u) + 5u * ((i >> 1u) & 1u) + 25u * (i >> 2u); e[i] = r * r * 0.08 * f32(extractBits(casts[s.d + 2u + (j >> 2u)], (j & 3u) * 8u, 8u)); } }
  }
  let x = mix(vec4f(e[0], e[2], e[4], e[6]), vec4f(e[1], e[3], e[5], e[7]), g.x); let y = mix(x.xz, x.yw, g.y); var v = plane + mix(y.x, y.y, g.z); if (s.out > 0.0) { v = length(vec2f(s.out, max(v, 0.0))); } return v * s.cell * p.round;
}
fn clin(c: vec3f) -> vec3f { return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)); }
struct CSkin { c: vec3f, clear: f32, wet: f32 }
fn crgb(w: u32) -> vec3f { return vec3f(vec3u(w, w >> 8u, w >> 16u) & vec3u(255u)); }
fn ccw(w: u32) -> vec2f { return vec2f(f32((w >> 24u) & 31u), f32(w >> 29u)); }
// what it looks like there; foot: how much of the body one question stands for. Far off the middling look of the big cubes' corners answers, so that fine bands do not flicker
fn castSkin(p: Prim, l: vec3f, foot: f32) -> CSkin {
  var c = vec3f(0.0); var m = vec2f(0.0); let at = p.seed; if (at == 0u) { return CSkin(c, 0.0, 0.0); } let s = castSeek(at, l / p.round); var far = smoothstep(4.0, 10.0, foot / (s.cell * p.round)); if (s.r == 0xffffu) { far = 1.0; }
  if (far > 0.0) { let ex = s.nb.xy + 1u; let ca = at + casts[at + 8u] + 1u; let h = s.g / 16.0; for (var i = 0u; i < 8u; i++) { let k = vec3u(i & 1u, (i >> 1u) & 1u, i >> 2u); let g = mix(1.0 - h, h, vec3f(k)); let b = s.c + k; let w = casts[ca + 2u * (b.x + ex.x * (b.y + ex.y * b.z))]; let q = g.x * g.y * g.z * far; c += crgb(w) * q; m += ccw(w) * q; } }
  if (far < 1.0) {
    let how = (s.r >> 12u) % 5u; let a = s.d + select(select(0u, 18u, s.r >= 20480u), 34u, s.r >= 40960u); let e0 = casts[a]; if (how == 0u) { c += crgb(e0) * (1.0 - far); m += ccw(e0) * (1.0 - far); }
    else { let e1 = casts[a + 1u]; let half = how == 1u || how == 4u; let f = select(s.f, s.f * 0.5, half); let side = select(5u, 3u, half); let q = min(floor(f), vec3f(f32(side) - 2.0)); let u = vec3u(q); var two = 0u; if (how == 3u) { two = 16u; } else if (how == 4u) { two = 4u; } var t = vec2f(0.0);
      for (var i = 0u; i < 8u; i++) { let k = vec3u(i & 1u, (i >> 1u) & 1u, i >> 2u); let g = mix(1.0 - (f - q), f - q, vec3f(k)); let b = u + k; let j = b.x + side * (b.y + side * b.z); let n = cnib(a + 2u, j); t += vec2f(n, select(n, cnib(a + 2u + two, j), two > 0u)) * (g.x * g.y * g.z / 15.0); }
      c += mix(crgb(e0), crgb(e1), t.x) * (1.0 - far); m += mix(ccw(e0), ccw(e1), t.y) * (1.0 - far); } }
  let k = 1.0 - m.x / 31.0; return CSkin(clin(c / 255.0), 1.0 - k * k, m.y / 7.0);
}
fn castL(k: u32, p: vec3f) -> vec3f { return unrot(p - prims[k].pos, prims[k].rot); }
fn castAt(k: u32, p: vec3f) -> f32 { return sdCast(prims[k], castL(k, p)); }
fn castCell(k: u32) -> f32 { return bitcast<f32>(casts[prims[k].seed + 3u]) * prims[k].round; }
// the stone of a body: a film of water darkens it a little and makes it shine (the numbers of forms/src/look.rs)
// Before weathering, w is the fraction occupied by a grown body.
// Afterwards it is opacity of the film, xyz its change of normal.
var<private> corrosion_: vec4f;
fn castMat(k: u32, p: vec3f, n: vec3f) -> Mat {
  let s = castSkin(prims[k], castL(k, p - n * castCell(k) * 0.3), FOOT_); castC_ = s.clear; var m = mat0(s.c * mix(vec3f(1.0), vec3f(0.70, 0.69, 0.66), s.wet), 0.5 - 0.42 * s.wet); m.wet = s.wet;
  if (prims[k].mat == 7u) {
    // The cast carries the same soil load as neighbouring dripstone.
    // In marble the host supplies white lime. Keep the value of each band.
    var lime = s.c;
    if (prims[k].par.w > 1024.0) {
      let water = mineralWater(prims[k].par.w);
      lime = water.rgb * dot(s.c, vec3f(0.32, 0.56, 0.12)) * 1.45;
      m.wet *= sqrt(water.w);
    }
    // The film lies in runs on both faces. Old, cloudy calcite stays
    // dull between them. Clear layers return less diffuse light.
    m.rough = mix(0.53, 0.085, smoothstep(0.10, 0.68, m.wet));
    m.albedo = lime * (0.72 - 0.19 * m.wet);
  } else if (prims[k].par.w > 1024.0) {
    let water = mineralWater(prims[k].par.w);
    let relief = clamp(dot(s.c, vec3f(0.24, 0.62, 0.14)) * 1.65 + 0.47, 0.50, 1.32);
    m.wet = water.w * (0.42 + 0.58 * s.wet);
    // Preserve the iron-rich growth rings relative to this source.
    let ring = clamp(s.c.r - s.c.b, 0.0, 0.48);
    m.albedo = water.rgb * (vec3f(1.0) + ring * vec3f(0.34, -0.30, -0.72)) * relief * (1.0 - 0.22 * m.wet);
    m.rough = mix(0.75, 0.14, m.wet);
  }
  // a splat cannot be looked into: clear stone in a dark cave is darker than its own colour
  if (all(EYE == vec3f(0.0))) { m.albedo *= 1.0 - 0.55 * s.clear; }
  return m;
}
fn plain(h: Hit) -> Hit { var o = h; if (h.tag.x >= 10.0 && h.tag.x < 100.0) { o.tag.x = 0.0; } return o; } // from 10 on the tag names a covering (cover.wgsl), which is not the scene's business; from 100 on it is the number of a board, which is
fn any_macro(p: vec3f, h: Hit) -> f32 { var o = 0.0; if (h.mat < CASTS && !based) { o = scene_macro(p, plain(h)); } covR_ = o; if (plain_ && h.mat < CASTS && covL_ == 0) { return o + select(plainT_, -plainM_, plainM_ > 0.0 && h.d + o > plainM_ + min(0.12, care_)); } /* a grown body never wears the covering of the wall behind it */ if (covN_ == covL_ || covW_ < 0 || h.mat >= CASTS) { return o; } return o + coverLift(p, h.d, o); }
// the fine relief of the rock runs out where the body begins, so that there is no step at its foot
fn any_micro(p: vec3f, n: vec3f, h: Hit) -> f32 { if (h.mat >= CASTS) { return 0.0; } var m = 0.0; /* what is hidden is not worked out */ mudK_ = 1.0; let mud = smoothstep(0.05, 0.30, covA_) * step(0.002, mudT_); /* the ground first, then the cracks of the mud on it (two rounds of one loop are quicker than both in one) */ var g = -1.0; let last = select(1, 2, mud > 0.0); for (var i = select(0, 1, covA_ >= 0.985); i < last; i++) { netOnly_ = i == 1; if (i == 1) { mudAsk(p); } let v = scene_micro(p, n, plain(h)); if (i == 0) { g = v; m = v * (1.0 - covA_); } }
  netOnly_ = false; if (mud > 0.0) { m = mix(m, mudOver(p, g), mud); mudK_ *= mud; } m += coverGrain(p); return m * smoothstep(0.0, 0.02, castD_ - h.d); }
// and the stone of the body thins out over the rock as a crust, some millimetres wide and never twice the same
fn any_material(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  corrosion_ = vec4f(0.0);
  var m = bodyMaterial(p, n, ng, h, c);
  let fraction = corrosion_.w;
  if (fraction > 0.0 && fld.more.w != 0u) {
    m = scene_calcite(m, p, n);
    castC_ *= 1.0 - corrosion_.w;
  }
  return m;
}
fn bodyMaterial(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  if (h.mat >= CASTS) { corrosion_.w = 1.0; return castMat(h.mat & 0x7fffffffu, p, n); } var m = mat0(vec3f(0.2), 0.7); if (covA_ < 0.985) { m = scene_material(p, n, ng, plain(h), c); } if (covN_ > 0 && covA_ > 0.0) { m = coverSkin(m, p); } castC_ = 0.0; let near = castD_ - h.d; if (near > 0.03) { return m; }
  let w = 1.0 - smoothstep(0.0, 0.010 + 0.007 * gn(p * 37.0) + 0.005 * gn(p * 110.0), near); if (w <= 0.0) { return m; } let b = castMat(castK_, p, n); castC_ = 0.0;
  corrosion_.w = mix(corrosion_.w, 1.0, w);
  return Mat(mix(m.albedo, b.albedo, w), mix(m.rough, b.rough, w), m.metal * (1.0 - w), mix(m.wet, b.wet, w), m.glow * (1.0 - w), m.sss);
}
