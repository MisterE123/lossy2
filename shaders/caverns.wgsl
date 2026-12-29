// The Caverns. The numbers of the materials are those in src/scenes/caverns.rs; table() and scene_macro() are mirrored there: change both or neither.
// Written by tools/caverns_gen.py from caverns.src.wgsl: all noise goes through one call in a loop over the tables below, so the program stays small.
const MIC_T = array<vec4f, 74>(vec4f(0.007, 0.0, 0.007, 3.5), vec4f(0.17, 0.17, 0.17, 0.0), vec4f(0.111, 0.111, 0.111, 41.0), vec4f(1.3, 1.3, 1.3, 0.0), vec4f(5.1, 5.1, 5.1, 0.0), vec4f(10.4, 10.4, 10.4, 105.0), vec4f(21.0, 21.0, 21.0, 9.0), vec4f(38.0, 38.0, 38.0, 102.0), vec4f(77.0, 77.0, 77.0, 6.0), vec4f(175.0, 175.0, 175.0, 100.0), vec4f(1.3, 1.3, 1.3, 121.0), vec4f(13.0, 13.0, 13.0, 5.0), vec4f(0.33, 0.45, 0.33, 160.0), vec4f(6.5, 6.5, 6.5, 113.0), vec4f(0.45, 0.45, 0.45, 77.0), vec4f(7.0, 2.0, 7.0, 0.0), vec4f(24.0, 24.0, 24.0, 0.0), vec4f(1.9, 1.9, 1.9, 5.0), vec4f(6.0, 1.6, 6.0, 0.0), vec4f(13.0, 4.0, 13.0, 3.0), vec4f(210.0, 210.0, 210.0, 100.0), vec4f(60.0, 40.0, 60.0, 100.0), vec4f(0.11, 0.11, 0.11, 70.0), vec4f(4.0, 4.0, 4.0, 0.0), vec4f(8.3, 8.3, 8.3, 103.0), vec4f(17.0, 17.0, 17.0, 7.0), vec4f(190.0, 190.0, 190.0, 100.0), vec4f(5.0, 5.0, 5.0, 117.0), vec4f(0.6, 0.6, 0.6, 0.0), vec4f(0.9, 0.9, 0.9, 6.0), vec4f(3.0, 3.0, 3.0, 0.0), vec4f(3.0, 3.0, 3.0, 113.0), vec4f(9.0, 9.0, 9.0, 0.0), vec4f(20.0, 20.0, 20.0, 103.0), vec4f(150.0, 150.0, 150.0, 100.0), vec4f(0.13, 0.13, 0.13, 0.0), vec4f(1.5, 1.5, 1.5, 0.0), vec4f(5.0, 5.0, 5.0, 100.0), vec4f(0.35, 0.35, 0.35, 22.0), vec4f(3.0, 3.0, 3.0, 1.0), vec4f(30.0, 30.0, 30.0, 100.0), vec4f(260.0, 260.0, 260.0, 0.0), vec4f(5.0, 5.0, 5.0, 300.0), vec4f(11.0, 11.0, 11.0, 305.0), vec4f(23.0, 23.0, 23.0, 302.0), vec4f(1.4, 33.0, 1.4, 300.0), vec4f(90.0, 90.0, 90.0, 100.0), vec4f(12.0, 12.0, 12.0, 331.0), vec4f(180.0, 180.0, 180.0, 0.0), vec4f(1.1, 1.1, 1.1, 15.0), vec4f(3.0, 3.0, 3.0, 0.0), vec4f(3.0, 3.0, 3.0, 113.0), vec4f(6.0, 6.0, 6.0, 0.0), vec4f(14.0, 14.0, 14.0, 103.0), vec4f(110.0, 110.0, 110.0, 0.0), vec4f(11.0, 3.6, 11.0, 400.0), vec4f(24.0, 8.0, 24.0, 403.0), vec4f(34.0, 26.0, 34.0, 400.0), vec4f(6.0, 38.0, 6.0, 400.0), vec4f(20.0, 1.6, 20.0, 400.0), vec4f(190.0, 190.0, 190.0, 100.0), vec4f(9.0, 3.0, 9.0, 0.0), vec4f(230.0, 230.0, 230.0, 100.0), vec4f(140.0, 140.0, 140.0, 0.0), vec4f(300.0, 300.0, 300.0, 100.0), vec4f(170.0, 25.0, 170.0, 0.0), vec4f(160.0, 9.6, 160.0, 300.0), vec4f(85.0, 5.1, 85.0, 304.0), vec4f(240.0, 240.0, 240.0, 0.0), vec4f(3.0, 3.0, 3.0, 0.0), vec4f(8.0, 8.0, 8.0, 102.0), vec4f(30.0, 30.0, 30.0, 0.0), vec4f(65.0, 65.0, 65.0, 101.0), vec4f(220.0, 220.0, 220.0, 0.0));
const MIC_I = array<vec2u, 32>(vec2u(0u, 0u), vec2u(0u, 15u), vec2u(22u, 6u), vec2u(28u, 7u), vec2u(35u, 7u), vec2u(42u, 7u), vec2u(55u, 6u), vec2u(61u, 2u), vec2u(15u, 7u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(63u, 2u), vec2u(65u, 1u), vec2u(66u, 3u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(49u, 6u), vec2u(69u, 5u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u));
const MAT_T = array<vec4f, 85>(vec4f(0.007, 0.0, 0.007, 3.5), vec4f(0.17, 0.17, 0.17, 0.0), vec4f(0.111, 0.111, 0.111, 41.0), vec4f(0.55, 0.55, 0.55, 3.0), vec4f(1.2, 1.2, 1.2, 109.0), vec4f(2.7, 2.7, 2.7, 1.0), vec4f(7.0, 7.0, 7.0, 100.0), vec4f(15.0, 15.0, 15.0, 4.0), vec4f(33.0, 33.0, 33.0, 102.0), vec4f(62.0, 62.0, 62.0, 0.0), vec4f(240.0, 240.0, 240.0, 100.0), vec4f(0.31, 0.31, 0.31, 12.0), vec4f(1.1, 0.7, 1.1, 31.0), vec4f(2.4, 1.7, 2.4, 107.0), vec4f(5.3, 5.3, 5.3, 11.0), vec4f(2.6, 0.21, 2.6, 0.0), vec4f(1.1, 1.1, 1.1, 100.0), vec4f(0.23, 0.23, 0.23, 50.0), vec4f(1.3, 1.3, 1.3, 0.0), vec4f(1.3, 1.3, 1.3, 121.0), vec4f(13.0, 13.0, 13.0, 5.0), vec4f(0.33, 0.45, 0.33, 160.0), vec4f(9.0, 9.0, 9.0, 103.0), vec4f(0.45, 0.45, 0.45, 77.0), vec4f(2.2, 0.8, 2.2, 500.0), vec4f(5.0, 1.9, 5.0, 503.0), vec4f(11.0, 5.0, 11.0, 501.0), vec4f(3.0, 0.6, 3.0, 509.0), vec4f(1.3, 1.3, 1.3, 508.0), vec4f(23.0, 23.0, 23.0, 0.0), vec4f(130.0, 130.0, 130.0, 100.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(6.0, 0.9, 6.0, 540.0), vec4f(0.7, 0.7, 0.7, 3.0), vec4f(31.0, 1.5, 31.0, 500.0), vec4f(0.9, 0.9, 0.9, 0.0), vec4f(2.0, 2.0, 2.0, 103.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(17.0, 17.0, 17.0, 105.0), vec4f(90.0, 90.0, 90.0, 0.0), vec4f(0.45, 0.45, 0.45, 9.0), vec4f(0.11, 0.11, 0.11, 70.0), vec4f(1.3, 1.3, 1.3, 0.0), vec4f(3.0, 3.0, 3.0, 103.0), vec4f(330.0, 330.0, 330.0, 0.0), vec4f(8.0, 8.0, 8.0, 100.0), vec4f(0.4, 0.4, 0.4, 19.0), vec4f(0.6, 0.6, 0.6, 0.0), vec4f(0.9, 0.9, 0.9, 6.0), vec4f(3.0, 3.0, 3.0, 0.0), vec4f(3.0, 3.0, 3.0, 113.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(17.0, 17.0, 17.0, 103.0), vec4f(70.0, 70.0, 70.0, 0.0), vec4f(0.5, 0.5, 0.5, 2.0), vec4f(1.1, 1.1, 1.1, 15.0), vec4f(3.0, 3.0, 3.0, 0.0), vec4f(3.0, 3.0, 3.0, 113.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(17.0, 17.0, 17.0, 103.0), vec4f(0.3, 0.3, 0.3, 5.0), vec4f(4.0, 4.0, 4.0, 300.0), vec4f(9.0, 9.0, 9.0, 302.0), vec4f(19.0, 19.0, 19.0, 305.0), vec4f(60.0, 60.0, 60.0, 0.0), vec4f(1.0, 24.0, 1.0, 300.0), vec4f(9.0, 9.0, 9.0, 330.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(17.0, 17.0, 17.0, 102.0), vec4f(0.35, 0.35, 0.35, 27.0), vec4f(3.0, 0.5, 3.0, 0.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(60.0, 60.0, 60.0, 0.0), vec4f(125.0, 125.0, 125.0, 102.0), vec4f(210.0, 210.0, 210.0, 0.0), vec4f(90.0, 4.5, 90.0, 300.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(8.0, 8.0, 8.0, 0.0), vec4f(700.0, 700.0, 700.0, 100.0), vec4f(150.0, 150.0, 150.0, 0.0), vec4f(90.0, 90.0, 90.0, 100.0), vec4f(210.0, 210.0, 210.0, 0.0), vec4f(60.0, 60.0, 60.0, 100.0), vec4f(30.0, 30.0, 30.0, 0.0), vec4f(30.0, 30.0, 30.0, 109.0));
const MAT_I = array<vec2u, 32>(vec2u(0u, 0u), vec2u(0u, 24u), vec2u(35u, 7u), vec2u(47u, 8u), vec2u(42u, 5u), vec2u(61u, 9u), vec2u(0u, 0u), vec2u(70u, 2u), vec2u(24u, 11u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(77u, 2u), vec2u(72u, 3u), vec2u(0u, 0u), vec2u(75u, 2u), vec2u(79u, 6u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(55u, 6u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u), vec2u(0u, 0u));

// ---- the pile of rock. Mirrored in src/scenes/strata.rs, number for number: change both or neither
// rocks: 0 massive pale limestone 1 platy limestone 2 dolomite 3 bituminous 4 marl 5 limestone with chert 6 sandy, cross-bedded 7 shell bed 8 reef 9 conglomerate 10 ironstone 11 old soil 12 stromatolites 13 crinoid bed
const TYP = array<u32, 16>(0u, 1u, 2u, 3u, 1u, 0u, 4u, 2u, 1u, 5u, 6u, 3u, 0u, 4u, 2u, 1u);
const THK = array<f32, 7>(1.9, 0.72, 0.34, 0.95, 0.5, 9.0, 0.4);
const RKS = array<u32, 42>(0u, 0u, 0u, 13u, 0u, 2u, 0u, 5u, 5u, 7u, 13u, 1u, 1u, 1u, 4u, 1u, 3u, 1u, 2u, 2u, 2u, 12u, 2u, 2u, 6u, 6u, 7u, 6u, 6u, 13u, 8u, 8u, 8u, 8u, 8u, 8u, 3u, 3u, 1u, 3u, 5u, 3u);
const RES = array<f32, 18>(0.55, -0.05, 0.35, -0.35, -1.0, 0.25, -0.15, 0.45, 0.6, 0.1, 0.5, -0.9, 0.3, 0.5, 0.1, 0.1, 0.0, 0.0);
fn edgeAt(i: f32, n: f32, key: f32) -> f32 { if (n > 0.5) { if (i <= 0.0) { return 0.0; } if (i >= n) { return n; } } return i + (cp(vec3f(i, key, 3.0)).x - 0.5) * 0.72; }
// lo..hi cut into n uneven parts (n = 0: an endless row of parts as long as lo..hi). Gives number, lower and upper end
fn split(q: f32, lo: f32, hi: f32, n: f32, key: f32) -> vec3f {
  let u = (hi - lo) / max(n, 1.0); let x = (q - lo) / u; var i = floor(x); if (n > 0.5) { i = clamp(i, 0.0, n - 1.0); } var a = edgeAt(i, n, key); var b = edgeAt(i + 1.0, n, key);
  if (x < a) { i -= 1.0; b = a; a = edgeAt(i, n, key); } else if (x >= b) { i += 1.0; a = b; b = edgeAt(i + 1.0, n, key); } return vec3f(i, lo + a * u, lo + b * u); }
struct Bed { lo: f32, hi: f32, r: f32, m: f32, b: f32, rock: u32, h: f32 }
var<private> lm_B: Bed;
fn bedAt(q: f32) -> Bed {
  if (q >= lm_B.lo && q < lm_B.hi) { return lm_B; }
  let a = split(q, 0.0, 5.2, 0.0, 3.0); let hm = cp(vec3f(a.x, 71.0, 5.0)); let ty = TYP[u32(hm.x * 15.99)]; let n = max(1.0, floor((a.z - a.y) / THK[ty] + 0.5)); let b = split(q, a.y, a.z, n, a.x * 7.0 + 1.0); let hb = cp(vec3f(a.x, b.x, 9.0));
  var rk = RKS[ty * 6u + u32(hb.x * 5.99)]; if (b.x > n - 1.5 && n > 2.5 && cp(vec3f(a.x + 1.0, 71.0, 5.0)).y > 0.70) { rk = 11u; }
  let t = b.z - b.y; lm_B = Bed(b.y, b.z, clamp(RES[rk] + (hb.y - 0.5) * 1.1, -1.0, 1.0) * 0.16 * min(t, 0.9), a.x, b.x, rk, hb.z); return lm_B; }
// how far the broad shape of the wall stands out at this height; keeps the bed it met. Slope never above a half
var<private> LYB: Bed; var<private> LYN: Bed; var<private> LYA: f32; var<private> LYT: bool; // the bed beyond the nearer edge, how far that edge is, and whether it is the upper one
fn relief(q: f32) -> f32 { let b = bedAt(q); LYB = b; let up = b.hi - q < q - b.lo; let a = max(min(b.hi - q, q - b.lo), 0.0); let t = min(b.hi - b.lo, 0.9); LYA = a; LYT = up; LYN = b; if (a > 0.5 * t) { return b.r; } let c = bedAt(select(b.lo - 0.004, b.hi + 0.004, up)); lm_B = b; LYN = c; let tc = min(c.hi - c.lo, 0.9); let v = (b.r * tc + c.r * t) / (t + tc); return mix(v, b.r, smoothstep(0.0, 0.5 * t, a)); }
// faults: the country is broken into long blocks that slipped. x = how far this block went, y = metres to the break
var<private> lm_Q: vec4f; var<private> lm_O: f32; // where it was last asked for, how far the break was, how far this block slipped
fn fault(p: vec3f) -> vec2f { let far = lm_Q.w - 1.05 * distance(p, lm_Q.xyz); if (far > 0.5) { return vec2f(lm_O, far); } var o = 0.0; var d = 99.0; for (var k = 0; k < 2; k++) { let t = 0.68 + 1.47 * f32(k); let s = dot(p, vec3f(cos(t), 0.24 - 0.44 * f32(k), sin(t))); let c = split(s, 0.0, 88.0 + 47.0 * f32(k), 0.0, 31.0 + f32(k)); o += (cp(vec3f(c.x, 41.0 + f32(k), 7.0)).x - 0.5) * (2.6 + 1.6 * f32(k)); d = min(d, min(s - c.y, c.z - s)); } lm_Q = vec4f(p, d); lm_O = o; return vec2f(o, max(d, 0.0)); }
fn lay(p: vec3f) -> f32 { return p.y + 0.07 * p.x - 0.045 * p.z; }
fn table(p: vec3f) -> f32 { return 9.0 * gn(vec3f(p.x / 210.0, 0.5, p.z / 210.0)); }
// what the floods left lies the same over a stretch of country, not from room to room: 2 mud over 4 silt over 3 cobbles. x = which, y = metres from its edge (near enough). ground() in caverns.rs says the same, less finely
var<private> TT: f32;
fn bed(p: vec3f) -> vec3f { // z: what lies beyond the edge
  var a = 0.0; for (var i = 0; i < 5; i++) { var w = vec3f(p.x / 210.0, 0.5, p.z / 210.0); if (i == 1) { w = vec3f(p.x / 52.0, (p.y - TT) / 45.0, p.z / 52.0) + 3.7; } else if (i > 1) { w = p * array<f32, 6>(0.0, 0.0, 1.1, 4.3, 14.0, 37.0)[i] + f32(i); } let v = gn(w); if (i == 0) { TT = 9.0 * v; } else { a += v * array<f32, 6>(0.0, 1.0, 0.10, 0.032, 0.014, 0.006)[i]; } }
  let ts = mix(0.10, -0.17, smoothstep(8.0, 6.0, p.y - TT)); let two = 0.10 - ts < 0.01; if (a > 0.10) { return vec3f(2.0, (a - 0.10) / 0.20, select(3.0, 4.0, two)); } if (a < ts) { return vec3f(4.0, (ts - a) / 0.20, select(3.0, 2.0, two)); } return vec3f(3.0, min(0.10 - a, a - ts) / 0.20, select(4.0, 2.0, 0.10 - a < a - ts)); }
// the colour of what lies there, seen from far enough: for the metres where one sediment gives way to another, and the film that climbs the foot of a wall
fn soil(k: f32, a: f32, f: f32) -> vec3f { if (k < 2.5) { return mix(srgb(vec3f(0.435, 0.345, 0.235)), srgb(vec3f(0.54, 0.445, 0.325)), smoothstep(-0.22, 0.26, a)) * (1.0 + 0.4 * f); } if (k > 3.5) { return mix(srgb(vec3f(0.57, 0.485, 0.36)), srgb(vec3f(0.48, 0.40, 0.305)), smoothstep(-0.2, 0.25, a)) * (1.0 + 0.3 * f); } return srgb(vec3f(0.46, 0.375, 0.265)) * (1.0 + 0.4 * f); }
// One column of country under every hollow. The field's fourth count
// points past its indices, water and mist to geology() in caverns_new.rs.
// Sample only at a surface, never inside the distance search.
struct CountryRock { family: u32, edge: f32, high: f32 }
fn countryRock(p: vec3f) -> CountryRock {
  let base = fld.cnt.w;
  let origin = bitcast<vec2i>(vec2u(idx[base], idx[base + 1u]));
  let size = vec2u(idx[base + 2u], idx[base + 3u]);
  let q = p.xz * 0.5;
  let cell = vec2u(clamp(vec2i(floor(q)) - origin, vec2i(0), vec2i(size) - 2));
  let i = base + 5u + cell.x + cell.y * size.x;
  let m = vec4u(idx[i], idx[i + 1u], idx[i + size.x], idx[i + size.x + 1u]);
  let f = fract(q);
  let w = vec4f(1.0 - f.x, f.x, 1.0 - f.x, f.x) * vec4f(1.0 - f.y, 1.0 - f.y, f.y, f.y);
  let heights = vec4f(bitcast<vec4i>(m) >> vec4u(16u)) * 0.001;
  let family = m & vec4u(255u);
  let distances = vec4f((m >> vec4u(8u)) & vec4u(255u)) / 16.0;
  var host = family.x;
  var edge = dot(w, distances);
  if (any(family != vec4u(host))) {
    // At a contact interpolate signed distance, not material numbers.
    let votes = w * (distances + 0.03125);
    var best = -1.0;
    for (var j = 0u; j < 4u; j++) {
      let score = dot(votes, select(vec4f(-1.0), vec4f(1.0), family == vec4u(family[j])));
      if (score > best) { best = score; host = family[j]; }
    }
    edge = max(best, 0.0);
  }
  return CountryRock(host, sat((edge - 1.0) / 14.0), p.y - dot(w, heights));
}

// A cut can carry sediment on its bottom. At its sides and on the
// underside of a bank we see the country again. Keep individual stones,
// fallen blocks, grown bodies, path materials and applied coatings intact.
fn exposed(p: vec3f, up: f32, raw: Hit) -> Hit {
  var h = raw;
  let m = h.mat;
  let sediment = m >= 2u && m <= 4u;
  if (fld.cnt.w == 0u || !(sediment || m == 1u || m == 10u || (m >= 24u && m <= 27u))) { return h; }
  if (h.tag.y < -15.0) {
    if (m == 27u) { h.mat = 3u; }
    return h;
  }
  // A detached block retains the material it fell with.
  if (m == 27u && h.tag.x == 1.0 && h.tag.y >= 0.0) { h.tag = vec2f(0.0, 1.0); return h; }
  let rock = countryRock(p);
  if (rock.family == 27u) {
    // Till dies away at the foot. A negative first tag denotes the scoured
    // rock surface. Ice stores height over the bed, and how it was polished.
    let high = rock.high;
    if (high <= 0.0) {
      h.mat = 1u;
      h.tag = vec2f(-1.0, high);
    } else {
      h.mat = 27u;
      let polished = select(0.0, 1.0, sediment || (m == 27u && h.tag.y < 0.0));
      h.tag = vec2f(select(polished, 2.0, m == 27u && raw.tag.y == -2.0), high);
    }
    if (up > 0.48 && high < 0.40 && (sediment || m == 27u)) {
      let thickness = 0.145 + 0.23 * gn(p * 1.9) + 0.085 * gn(p * 9.0);
      if (high < thickness - 0.42 * (1.0 - up) && up > 0.63 - thickness) { h.mat = 3u; h.tag = vec2f(2.0, 0.0); }
    }
    return h;
  }
  if (sediment && !isTill(h) && up > 0.40) {
    if (up >= 0.72 || up > 0.55 + 0.23 * gn(p * 3.1) + 0.08 * gn(p * 19.0)) { return h; }
  }
  h.mat = select(rock.family, 10u, m == 10u && rock.family == 1u);
  h.tag = vec2f(0.0, rock.edge);
  return h;
}
// what water can stir up from a floor (flow.wgsl): 0 nothing, for it is rock; 1 mud, 2 silt, 3 sand between gravel and rolled stones, 4 clay between blocks and in till
fn scene_bed(p: vec3f, raw: Hit) -> u32 { let h = exposed(p, 1.0, raw); var m = h.mat; if (m >= 2u && m <= 4u) { if (h.tag.y < -15.0) { return 3u; } if (m == 3u && h.tag.x > 1.5 && h.tag.x < 2.5) { return 4u; } if (h.tag.x < 0.5) { m = u32(bed(p).x); } return select(select(3u, 2u, m == 4u), 1u, m == 2u); } if (m == 20u) { return 4u; } return 0u; }
fn blendsoil(m0: Mat, b: vec3f, a: f32, f: f32) -> Mat { var m = m0; let k = smoothstep(0.55, 0.0, b.y + 0.30 * f) * 0.5; if (k > 0.0) { m.albedo = mix(m.albedo, soil(b.z, a, f), k); m.rough = mix(m.rough, 0.88, k); } return m; }
fn isSoot(h: Hit) -> bool { return h.mat == 16u && h.tag.x < 0.5; } // a wick: a thing, not a mark
fn isRock(m: u32) -> bool { return m == 1u || m == 9u || m == 10u || m == 15u || m == 16u || (m >= 22u && m <= 27u); }
fn scene_rock(m: u32, y: f32) -> bool { return isRock(m) && m != 10u && (m != 16u || y >= 0.5) && !(m >= 26u && y > 0.5 && y < 10.0); }
fn coastFace(p: vec3f) -> bool {
  //CAST if (seaHere()) { return seaOff(waters[0], p.xz) < 12.0; }
  return false;
}
fn scene_macro(p: vec3f, h: Hit) -> f32 {
  // only what is hewn out of the living rock is shaped here: where two solids of different macro meet, the field would jump and the surface tear
  if (!isRock(h.mat) || isSoot(h)) { return 0.0; }
  var d = 0.0; var o = p * 0.62; var a = 0.10; let ft = fault(p); var q = lay(p) + ft.x;
  for (var i = 0; i < 7; i++) { var w = o; if (i == 0) { w = vec3f(p.x * 0.007, 0.0, p.z * 0.007) + 3.5; } else if (i == 1) { w = p * 0.17; } else if (i == 5) { w = rot3(p) * 2.9; } else if (i == 6) { w = p * 6.3; } else { o = rot3(o) * 2.03 + vec3f(17.1, 3.7, 9.2); }
    let v = gn(w); if (i == 0) { q += 4.0 * v; } else if (i == 1) { q += 0.10 * v; } else if (i > 4) { d += v * select(0.020, 0.045, i == 5); } else { d += a * v; a *= 0.5; } }
  d += 0.06 * (1.0 - smoothstep(0.0, 0.35, ft.y)) - relief(q) * smoothstep(0.0, 0.45, ft.y);
  if (h.mat == 26u || h.mat == 27u) { d *= select(1.0, 0.0, h.tag.x > 0.5); } d *= mixA_;
  return d;
}
var<private> B: array<f32, 24>; // the layers of the last bank
var<private> Q: f32; var<private> FT: vec2f; var<private> SD: f32 = 1.0; var<private> DRY: f32; var<private> CRK: f32 = 0.0; var<private> STN: f32 = 0.5; var<private> RID: f32 = 0.5; var<private> SB: vec3f = vec3f(4.0, 1.0, 2.0);
fn bank(t: vec4f, i: u32, p: vec3f, l: vec3f, o: f32) { let k = u32(floor(t.w * 0.01)); let f = t.w - f32(k) * 100.0; var w = p; if (k == 1u) { w = rot3(p); } else if (k == 2u) { w.y = Q; } else if (k == 3u) { w = l + o; } else if (k == 4u || k == 5u) { w = p + o; } let v = gn(w * t.xyz + f); B[i] = v; if (i == 0u) { Q = lay(p) + FT.x + 4.0 * v; } else if (i == 1u) { Q += 0.10 * v; } }
// joints are planes, because that is what they are. x = distance to the nearest one, y = its strength here. warp comes from the bank
struct Fracture {
  source: f32, bed: f32, leaf: f32, spacing: vec2f, angle: f32,
  wear: f32, splitChance: f32, mode: u32
}
// The caller already has the bed on a wall. Keep this out of stackD.
fn breaking(q: f32, b: Bed, family: u32, age: f32) -> Fracture {
  var rock = b.rock;
  if (family >= 24u && family <= 27u) { rock = family - 10u; }
  let t = b.hi - b.lo;
  let n = max(1.0, floor(SUBN[rock] * (0.55 + 0.9 * b.h) + 0.5));
  let part = split(q, b.lo, b.hi, n, b.m * 11.0 + b.b * 3.0 + 2.0);
  var leaf = part.z - part.y;
  var span = t;
  var mode = 0u;
  var soft = 0.0;
  switch family {
    case 24u: { mode = 1u; leaf = min(leaf, 0.035 + 0.06 * b.h); soft = 0.14; }
    case 25u: { mode = 2u; span = max(t, 1.45); leaf = span; }
    case 26u: {
      mode = select(3u, 4u, t > 1.05);
      span = sqrt(t);
      leaf = select(0.055 + 0.15 * t, span * 0.78, mode == 4u);
    }
    case 27u: { mode = 5u; leaf = 0.06 + 0.19 * b.h; span = 1.1 + t * 0.5; soft = 0.19; }
    default: {}
  }
  let spacing = clamp(vec2f(0.78 + 0.26 * b.h, 1.48 - 0.31 * b.h) * span, vec2f(0.30), vec2f(3.0));
  return Fracture(q, t, leaf, spacing, 1.31, 0.012 + soft + age * 0.105, sat(1.0 - leaf / span), mode);
}
fn breakAt(p: vec3f, family: u32, age: f32) -> Fracture {
  let q = lay(p) + fault(p).x + 4.0 * gn(vec3f(p.x * 0.007, 0.0, p.z * 0.007) + 3.5) + 0.10 * gn(p * 0.17);
  return breaking(q, bedAt(q), family, age);
}
fn joint(p: vec3f, w1: f32, w2: f32, w3: f32, on: f32, m: f32) -> vec3f {
  let family = select(1u, LYB.rock + 10u, LYB.rock >= 14u);
  let cracks = breaking(Q, LYB, family, 0.0);
  var best = vec3f(9.0, 0.0, 0.0); let w = p + 0.06 * vec3f(w1, 0.0, w2) + 0.007 * w3;
  for (var k = 0; k < 2; k++) { let t = 0.75 + f32(k) * cracks.angle; let n = normalize(vec3f(cos(t), 0.10 - 0.22 * f32(k), sin(t))); let g = cracks.spacing[k]; let s = dot(w, n) / g; let i = floor(s); for (var j = -1.0; j < 1.5; j += 1.0) { let c = i + j; let r = h33(vec3f(c, f32(k), 5.0)); let r2 = cp(vec3f(c, f32(k) + 20.0, m)); let d = abs(s - c - r.x) * g; let u = smoothstep(0.0, 0.3, on * select(1.0, -1.0, r.z > 0.5) + 0.05) * r.y * step(r2.x, 0.72); if (d < best.x && u > 0.04) { best = vec3f(d, u, r2.y); } } }
  return best;
}
fn tone(x: f32) -> f32 { return h33(vec3f(floor(x * 971.0), 7.0, 3.0)).x; }
fn skinR(p: vec3f, h: Hit) -> f32 { let r = length(h.lp / h.dim); return r; }
// calcite over rock: it lies on or it does not, in tongues that run downward; thin and broken on a roof. Above 0.5 one sees calcite only, so only one of the two is worked out
fn glaze(p: vec3f, n: vec3f, h: Hit) -> f32 { return skinK(p, h, gn(p * 1.3 + 4.0), gn(p * vec3f(6.5, 1.7, 6.5) + 9.0)) - 0.30 * smoothstep(-0.45, -0.9, n.y); }
fn skinK(p: vec3f, h: Hit, a: f32, b: f32) -> f32 { return smoothstep(1.0, 0.72, length(h.lp / h.dim) + 0.42 * abs(a) + 0.16 * abs(b)) * sat((h.tag.x - 2.0 * floor(h.tag.x * 0.5)) * smoothstep(1.0, 0.45, length(h.lp / h.dim) + 0.34 * a + 0.16 * b) * 1.3); }
// a boot sole in its own frame: x = how surely inside the print, y = the rim it pushed up
fn boot(h: Hit) -> vec2f { let z = h.lp.z; let w = 0.043 + 0.010 * smoothstep(-0.02, 0.07, z) - 0.006 * smoothstep(-0.04, -0.02, z) * smoothstep(0.02, 0.0, z); let k = vec2f(h.lp.x - 0.012 * h.tag.y * smoothstep(-0.05, 0.12, z), max(abs(z + 0.0) - 0.095, 0.0)); let d = length(vec2f(k.x, k.y)) - w; return vec2f(smoothstep(0.004, -0.004, d), smoothstep(0.0, 0.006, d) * smoothstep(0.03, 0.008, d)); }
// cells() of the toolbox at half the price: the border (y) is taken toward the second nearest seed only, found in the same round
var<private> CG: vec3f; // the way from the place to the middle of its cell
fn cellsn(p: vec3f) -> vec3f {
  let i = floor(p); let f = p - i; var d1 = 9.0; var d2 = 9.0; var g1 = vec3f(0.0); var g2 = vec3f(3.0); var c1 = vec3f(0.0);
  for (var q = 0; q < 27; q++) { let g = vec3f(f32(q % 3), f32((q / 3) % 3), f32(q / 9)) - 1.0; let r = g + cp(i + g) - f; let d = dot(r, r); if (d < d1) { d2 = d1; g2 = g1; d1 = d; g1 = r; c1 = i + g; } else if (d < d2) { d2 = d; g2 = r; } }
  CG = g1; /* how much further the second one is: the distance to the wall between the two would jump where another becomes the second, and the ground tears there */ return vec3f(sqrt(d1), (sqrt(d2) - sqrt(d1)) * 0.56, cp(c1 + vec3f(31.0, 5.0, 2.0)).x); }
// ---- what lived there. True solid bodies lying in the rock; the wall cuts them as it happens to pass. l in metres in the body's own frame, y its axis; s its half size. x = metres inside (< 0 outside), y = tone: 1 pale spar, 0 dark line
fn body(kind: u32, l: vec3f, s: f32, h: vec3f) -> vec2f {
  let ang = atan2(l.z, l.x); let rr = length(l.xz); let W = 1.85 + 0.75 * h.x; let lw = log(W); let turn = ang / (2.0 * PI) + 0.5;
  switch (kind) {
    case 0u: { let R = s * (0.13 + 0.17 * h.x); let x = l.x + 0.5 * (h.y - 0.5) * l.y * l.y / s; let r = length(vec2f(x, l.z)); let a = atan2(l.z, x); let seg = abs(fract(l.y / (R * (0.5 + 0.4 * h.z))) - 0.5) * 2.0; let bulge = R * (1.0 + 0.10 * (1.0 - seg * seg)); var t = 0.92 - 0.55 * smoothstep(0.72, 0.95, seg) - 0.35 * smoothstep(0.55, 0.9, r / R) * step(0.5, fract(a * 3.501)); if (r < R * (0.20 + 0.08 * cos(a * 5.0))) { t = 0.05; } return vec2f(min(bulge - r, s - abs(l.y)), t); }
    case 1u: { let q = rr / s; if (q > 1.0) { return vec2f(-1.0, 0.0); } let rib = 1.0 + 0.07 * cos(24.0 * atan2(l.x, l.z + 1.15 * s)); let up = l.y > 0.0; let ys = s * sqrt(1.0 - q * q) * rib * select(0.24, 0.42, up); let th = 0.0007 + 0.045 * s; let e = abs(abs(l.y) - ys); if (!up && h.z > 0.55) { return vec2f(-1.0, 0.0); } if (e < th) { return vec2f(min(th - e, s - rr) + 0.0004, 0.90 - 0.5 * smoothstep(0.6, 1.0, e / th)); } if (h.z > 0.55 || abs(l.y) > ys) { return vec2f(-1.0, 0.0); } return vec2f(ys - abs(l.y), select(0.98, 0.30, l.y < s * (h.x - 0.45) * 0.4)); }
    case 2u: { let t = clamp((l.y + s) / (2.0 * s), 0.0, 1.0); let R = s * (0.40 + 0.18 * h.x) * pow(t, 0.75) + 0.0005; let x = l.x - s * (0.25 + 0.3 * h.y) * (t * t - 0.4); let r = length(vec2f(x, l.z)); let a = atan2(l.z, x); let n = floor(18.0 + 22.0 * h.z); let sep = abs(fract(a * n / (2.0 * PI)) - 0.5) * 2.0; var e = min(R - r, s - abs(l.y)); if (t > 0.78) { e = min(e, r - R * 0.75 * sqrt((t - 0.78) * 4.5)); } let mn = step(0.5, fract(a * n / (4.0 * PI))); var k = mix(0.22, 0.95, smoothstep(0.55, 0.80, sep) * step(R * mix(0.45, 0.16, mn), r)); if (r > R * 0.90) { k = 0.95; } if (r < R * 0.13) { k = 0.85; } return vec2f(e, k); }
    case 3u: { let v = vec2f(rr, s - l.y); let rho = max(length(v) / (2.0 * s), 1e-4); let k0 = floor(log(pow(W, turn - 1.0) * 0.82 / rho) / lw); var best = vec2f(-1.0, 0.0); for (var i = 0.0; i < 1.5; i += 1.0) { let n = max(k0 + i, 0.0); let rc = 0.82 * pow(W, turn - 1.0 - n); let c = rc * vec2f(0.40, 0.916); let d = length(v / (2.0 * s) - c); let R = rc * 0.24; let e = (R - d) * 2.0 * s; if (e > best.x) { best = vec2f(e, select(select(0.95, 0.35, h.y + 0.13 * n < 0.7), 0.98, d > R * 0.86)); } } return best; }
    case 4u: { let t = (l.y + s) / (2.0 * s); let R = s * (0.10 + 0.07 * h.x) * clamp(t, 0.0, 1.0) * 2.0 + 0.0004; let q = rr / R; let e = min(R - rr, s - abs(l.y)); if (t > 0.72 + 0.1 * h.y) { return vec2f(e, select(0.32, 0.95, q > 0.90)); } let c = (l.y - R * 0.35 * q * q) / (R * (0.5 + 0.3 * h.z)); let f = fract(c); if (length(l.xz - vec2f(R * 0.25, 0.0)) < R * 0.13) { return vec2f(e, 0.15); } var k = mix(0.75, 0.22, step(0.62, tone(floor(c) * 0.37 + h.x))); if (f < 0.13 || q > 0.92) { k = 0.98; } return vec2f(e, k); }
    case 5u: { let q = rr / s; let Ro = pow(W, turn - 1.0); let k = log(Ro / max(q, 1e-3)) / lw; if (k < 0.0 || k > 7.0) { return vec2f(-1.0, 0.0); } let i = floor(k); let f = k - i; let T = turn - i; let hf = 0.36 * q * s * sqrt(max(4.0 * f * (1.0 - f), 0.0)) * (1.0 + 0.10 * cos(T * 2.0 * PI * floor(14.0 + 16.0 * h.y)) * (1.0 - f)); let e = min(hf - abs(l.y), q * s * min(f, 1.0 - f) * 0.5 + 0.0003); var t = 0.30; if (i > 0.5 || turn < 0.45) { let c = T * 17.0 + 0.45 * sin(PI * f); t = mix(0.80, 0.28, step(0.60, tone(floor(c) * 0.41 + h.z))); if (fract(c) < 0.15) { t = 0.98; } } if (f < 0.09 || f > 0.93 || hf - abs(l.y) < 0.05 * q * s) { t = 0.95; } return vec2f(e, t); }
    case 6u: { let g = l + 0.10 * s * sin(l.zxy * 7.0 / s + h * 6.0); let e = s - length(g * vec3f(1.0, 1.45, 1.0)); if (e < 0.0) { return vec2f(e, 0.0); } let o = l + vec3f(0.0, s * 1.1, 0.0); let w = 0.0022 + 0.0030 * h.x; var u = o.xz / max(o.y, 0.02) * s * 1.5 / w; let row = floor(u.y / 0.866); let A = vec2f(u.x - 0.5 * (row % 2.0), u.y); // a honeycomb of tubes, all growing outward from one foot
      let hx = vec2f(1.0, 1.732); let a = u - hx * floor(u / hx) - hx * 0.5; let b0 = u - hx * 0.5; let b = b0 - hx * floor(b0 / hx) - hx * 0.5; let c = abs(select(b, a, dot(a, a) < dot(b, b))); let wall = 0.5 - max(c.x, dot(c, vec2f(0.5, 0.866))); let tab = step(0.80, fract(length(o) / (w * 0.9))); return vec2f(e, select(mix(0.20, 0.42, tab), 0.88, wall < 0.13) - 0.12 * step(0.86, fract(length(o) / (s * 0.13)))); }
    case 7u: { let y = l.y - 0.12 * s * sin(l.x * 3.0 / s + h.x * 6.0) - 0.08 * s * sin(l.z * 4.0 / s); let u = l.xz / 0.0021; let c = abs(fract(vec2f(u.x + 0.5 * step(0.5, fract(u.y * 0.5)), u.y)) - 0.5); return vec2f(min(0.0011 - abs(y), s - rr), select(0.85, 0.05, max(c.x, c.y * 1.3) < 0.27)); }
    default: {}
  }
  let u = l / (s * vec3f(0.62, 0.20, 1.0)); let q = dot(u, u); if (q > 1.0) { return vec2f(-1.0, 0.0); } let ax = abs(u.x) - 0.34 * (1.0 - 0.35 * u.z); let head = u.z > 0.42; let tail = u.z < -0.55; let seg = abs(fract(u.z * 6.5 + abs(u.x) * 0.5) - 0.5) * 2.0; var t = 0.62 - 0.5 * smoothstep(0.07, 0.02, abs(ax)); if (!head) { t -= select(0.42, 0.22, tail) * smoothstep(0.72, 0.95, seg); } t -= 0.5 * smoothstep(0.05, 0.02, abs(u.z - 0.42)); return vec2f((1.0 - sqrt(q)) * s * 0.2, t);
}
struct Fos { e: f32, t: f32, pr: f32, s: f32 } // inside by, tone, how it was kept, size
fn irot3(p: vec3f) -> vec3f { return vec3f(-0.8 * p.y - 0.6 * p.z, 0.8 * p.x + 0.36 * p.y - 0.48 * p.z, 0.6 * p.x - 0.48 * p.y + 0.64 * p.z); }
// chance of finding something in one small cube of each size, by rock: 5 cm, 17 cm, 80 cm
const FCH = array<vec3f, 18>(vec3f(0.05, 0.09, 0.08), vec3f(0.04, 0.10, 0.02), vec3f(0.02, 0.03, 0.03), vec3f(0.03, 0.22, 0.06), vec3f(0.06, 0.08, 0.0), vec3f(0.07, 0.11, 0.06), vec3f(0.05, 0.03, 0.0), vec3f(0.97, 0.50, 0.03), vec3f(0.42, 0.42, 0.80), vec3f(0.0), vec3f(0.0), vec3f(0.0), vec3f(0.0, 0.02, 0.0), vec3f(0.98, 0.30, 0.02), vec3f(0.0), vec3f(0.0), vec3f(0.0), vec3f(0.0));
fn fossil(p: vec3f, b: Bed, rich: f32) -> Fos {
  var o = Fos(-1.0, 0.0, 0.0, 0.0); let packed = b.rock == 7u || b.rock == 13u; let u = rot3(p);
  for (var k = 0; k < 3; k++) { let S = array<f32, 3>(0.043, 0.17, 0.80)[k]; let ch = FCH[b.rock][k] * select(rich, 0.6 + 0.4 * rich, packed || b.rock == 8u); if (ch < 0.012) { continue; }
    let c = floor(u / S); let r = cp(c + vec3f(f32(k) * 57.0, 3.0, 11.0)); if (r.x > ch) { continue; } let r2 = cp(c + vec3f(9.0, f32(k) * 31.0, 77.0)); let r3 = cp(c + vec3f(101.0, 7.0, f32(k) * 13.0));
    let s = S * (0.24 + 0.22 * r2.x * r2.x); let l = irot3(u - (c + 0.5 + (r3 - 0.5) * 0.10) * S); if (dot(l, l) > s * s * 1.3) { continue; }
    var kd = 0u; let g = r.y; if (k == 0) { if (b.rock == 13u) { kd = select(0u, 1u, g > 0.93); } else if (b.rock == 7u) { kd = select(1u, select(0u, 3u, g > 0.90), g > 0.72); } else { kd = select(0u, select(1u, 3u, g > 0.88), g > 0.70); } }
    else if (k == 1) { if (b.rock == 3u) { kd = select(4u, select(5u, 1u, g > 0.86), g > 0.42); } else if (b.rock == 8u) { kd = select(2u, select(6u, 0u, g > 0.8), g > 0.45); } else if (b.rock == 7u) { kd = select(1u, select(3u, 2u, g > 0.82), g > 0.50); } else if (b.rock == 13u) { kd = select(0u, select(2u, 1u, g > 0.9), g > 0.66); } else { kd = array<u32, 12>(0u, 0u, 0u, 2u, 2u, 1u, 1u, 3u, 4u, 5u, 7u, 8u)[u32(g * 11.99)]; } }
    else { kd = select(6u, select(4u, 5u, g > 0.62), g > 0.80 || b.rock == 3u); if (b.rock != 8u && b.rock != 3u && g < 0.5) { continue; } }
    // most lie as the current left them, flat in their bed; corals stand
    let a = r3.x * 6.2832; let tl = (r3.y - 0.5) * 0.35; var ax = vec3f(cos(a), tl, sin(a)); if (kd == 1u || kd == 5u || kd == 7u || kd == 8u || kd == 6u) { ax = vec3f(tl, 1.0, r3.z * 0.3 - 0.15); if (kd != 6u && r2.y > 0.52) { ax = vec3f(cos(a), 1.4 * (r2.z - 0.5), sin(a)); } } else if (kd == 2u && r2.y > 0.5) { ax = vec3f(0.5 * cos(a), 1.0, 0.5 * sin(a)); }
    ax = normalize(ax); let x = normalize(cross(ax, vec3f(0.31, 0.17, 0.93))); let q = body(kd, vec3f(dot(l, x), dot(l, ax), dot(l, cross(x, ax))), s, r2); if (q.x > o.e && q.x > 0.0) { o = Fos(q.x, q.y, r2.z, s); }
  } return o; }
// something great, set in the rock by hand of chance (caverns_dress.rs): height and tone over a patch of wall. tag.x: 0 ammonite, 0.3 the bones of a sea reptile, 0.6 footprints
fn seg2(p: vec2f, a: vec2f, b: vec2f, ra: f32, rb: f32) -> f32 { let v = b - a; let t = clamp(dot(p - a, v) / dot(v, v), 0.0, 1.0); return length(p - a - v * t) - mix(ra, rb, t); }
fn great(h: Hit, w: vec2f) -> vec2f {
  let id = f32(h.seed % 977u); let l = h.lp.xy + w;
  if (h.tag.x < 0.2) { let s = h.dim.x * 0.93; let q = length(l) / s; let turn = atan2(l.y, l.x) / (2.0 * PI) + 0.5; let W = 2.05; let k = log(pow(W, turn - 1.0) / max(q, 1e-3)) / log(W); if (k < 0.0 || k > 6.0) { return vec2f(0.0, -1.0); } let i = floor(k); let f = k - i; let T = turn - i; let rib = 0.5 + 0.5 * cos(T * 2.0 * PI * 34.0 + 1.6 * f * f); let c = T * 19.0 + 0.10 * sin(f * 22.0) + 0.35 * sin(f * PI); let sut = smoothstep(0.10, 0.03, abs(fract(c) - 0.5)) * step(0.5, i + step(turn, 0.4)); let lost = step(0.80, tone(floor(T * 11.0) * 0.13 + id)); let hi = pow(4.0 * f * (1.0 - f), 0.5); return vec2f(0.026 * hi * mix(0.50 + 0.50 * rib * (1.0 - 0.6 * f), 0.30, lost) * smoothstep(0.0, 0.10, q), sat(0.35 + 0.35 * hi - 0.40 * sut + 0.22 * rib) * mix(1.0, 0.6, lost)); }
  if (h.tag.x < 0.5) { let L = h.dim.x; let sp = 0.062 * L / 1.3; let sy = 0.10 * L * sin(l.x * 2.1 / L + id) + 0.22 * h.dim.y; let y = l.y - sy; var d = 9.0; var t = 0.0; let ix = floor(l.x / sp); let tp = sat(1.05 - abs(l.x) / L); let r = tp * sp;
    for (var j = -1.0; j < 1.5; j += 1.0) { let r2 = h33(vec3f(ix + j, id, 5.0)); if (r2.x < 0.10 || abs((ix + j) * sp) > L * 0.94) { continue; } let c = vec2f((ix + j + 0.5) * sp, (r2.y - 0.5) * 0.35 * sp); let q = vec2f(l.x - c.x, y - c.y); let v = max(abs(q.x) - 0.41 * sp + 0.07 * sp * cos(clamp(q.y / max(r, 0.004), -1.5, 1.5) * 2.6), abs(q.y) - r * (0.62 + 0.14 * r2.z)); d = min(d, max(v, -0.02)); if (r2.z > 0.35) { d = min(d, seg2(q, vec2f(0.0, r * 0.5), vec2f(-0.5 * sp, r * (1.1 + 0.5 * r2.y)), 0.17 * sp, 0.10 * sp)); } }
    if (y < 0.0) { let yy = -y; let x0 = l.x - 0.55 * yy + 0.9 * yy * yy / h.dim.y; let ir = floor(x0 / sp); let r3 = h33(vec3f(ir, id, 8.0)); let xr = (ir + 0.5 + (r3.x - 0.5) * 0.5 + (r3.y - 0.5) * 2.0 * yy) * sp; let len = 1.25 * h.dim.y * smoothstep(0.80, 0.1, abs(xr + 0.1 * L) / L) * (0.35 + 0.65 * r3.z); if (r3.y > 0.12 && yy < len) { d = min(d, abs(x0 - xr) * 0.86 - sp * mix(0.13, 0.07, yy / max(len, 0.01))); } }
    let k = smoothstep(0.0, 0.016, -d + 0.004); return vec2f(0.015 * sqrt(k), select(-1.0, 0.25 + 0.5 * k, d < 0.003)); }
  let st = 0.52; let i = floor(l.x / st + 0.5); let r = h33(vec3f(i, id, 3.0)); let sd = select(-1.0, 1.0, (i32(i) & 1) == 0); let q0 = l - vec2f(i * st + (r.x - 0.5) * 0.06, sd * 0.13 + (r.y - 0.5) * 0.04); let an = -0.12 * sd + (r.z - 0.5) * 0.2; let q = vec2f(q0.x * cos(an) + q0.y * sin(an), -q0.x * sin(an) + q0.y * cos(an)); let z = 0.135; var d = seg2(q, vec2f(-0.03, 0.0), vec2f(z, 0.0), 0.040, 0.020); d = min(d, seg2(q, vec2f(-0.035, 0.015), vec2f(z * 0.60, 0.100), 0.035, 0.017)); d = min(d, seg2(q, vec2f(-0.035, -0.015), vec2f(z * 0.60, -0.100), 0.035, 0.017)); d = min(d, length(q + vec2f(0.050, 0.0)) - 0.050); if (abs(i * st) > h.dim.x * 0.9) { d = 9.0; } return vec2f(0.026 * smoothstep(0.012, -0.022, d) - 0.005 * smoothstep(0.05, 0.015, abs(d - 0.012)), -1.0);
}
// ---- where in the pile this spot lies: bed (LYB), layer within the bed (LYU, LYH), broad relief (LYR), whether solution pits or broken faces rule here (LYP)
const SUBN = array<f32, 18>(2.0, 7.0, 2.0, 8.0, 7.0, 4.0, 4.0, 2.0, 1.0, 1.0, 3.0, 2.0, 1.0, 2.0, 3.0, 1.0, 1.0, 1.0);
const SUBR = array<f32, 18>(0.008, 0.026, 0.010, 0.020, 0.016, 0.014, 0.012, 0.010, 0.0, 0.0, 0.016, 0.010, 0.0, 0.008, 0.008, 0.0, 0.0, 0.0);
const PITS = array<f32, 18>(0.25, -0.7, -0.55, -0.9, -0.4, 0.0, 0.1, 0.1, 0.35, 0.0, -0.6, 0.3, 0.3, 0.1, 0.5, 0.8, 0.3, 0.9);
const ROUG = array<f32, 18>(1.0, 0.45, 0.9, 0.40, 0.35, 0.8, 0.55, 0.6, 0.9, 0.5, 0.7, 0.45, 0.35, 0.6, 0.55, 0.16, 0.7, 0.10);
var<private> LYU: vec3f; var<private> LYM: f32; var<private> LYH: vec3f; var<private> LYR: f32; var<private> LYP: f32; var<private> FLT: f32; // FLT: 0 on roofs and floors, which follow one bed and are not ruled with the lines of many
const LAMT = array<f32, 18>(0.03, 0.014, 0.02, 0.007, 0.010, 0.02, 0.009, 0.03, 0.05, 0.05, 0.012, 0.02, 0.008, 0.03, 0.022, 0.085, 0.05, 0.05);
// What fell lies in the country it fell from: a block and a pile are of
// the rock of the walls there, one of the beds that stood above them.
fn hostRock(p: vec3f) -> u32 { if (fld.cnt.w == 0u) { return 1u; } return countryRock(p).family; }
fn hostBed(p: vec3f, id: f32) -> Bed {
  // Tagged fragments carry the source height, including fold and fault.
  // Untagged till has no surviving roof scar.
  var b = bedAt(select(lay(p) + 2.5, id - 4096.0, id > 512.0));
  let f = hostRock(p);
  if (f >= 24u && f <= 26u) { b.rock = f - 10u; }
  return b;
}
fn look(p: vec3f, h: Hit, w1: f32, w2: f32) { Q += 0.022 * w1 + (0.007 + 0.030 * abs(w1)) * w2; if (h.mat == 20u || h.mat == 5u) { Q = select(lay(p) + 2.5, h.tag.y - 4096.0, h.tag.x < 0.0) + h.lp.y + 0.02 * w1; } LYR = relief(Q); if (h.mat == 5u) { let f = hostRock(p); if (f >= 24u && f <= 26u) { LYB.rock = f - 10u; } } if (h.mat >= 24u && h.mat <= 27u && (h.mat == 27u || 0.5 + 0.9 * w1 + 0.25 * w2 < 2.0 * h.tag.y || h.tag.x > 0.5)) { LYB.rock = h.mat - 10u; } if (h.mat == 9u && h.tag.x >= 2.0) { LYB.rock = select(15u, 14u, h.tag.x >= 4.0); } let n = max(1.0, floor(SUBN[LYB.rock] * (0.55 + 0.9 * LYB.h) + 0.5)); LYM = n; LYU = split(Q, LYB.lo, LYB.hi, n, LYB.m * 11.0 + LYB.b * 3.0 + 2.0); LYH = cp(vec3f(LYB.m * 9.0 + LYB.b, LYU.x, 50.0)); LYP = smoothstep(-0.05, 0.20, B[2] + 0.35 * PITS[LYB.rock]); }
// flint: lumps strung along one level of the bed, here and there run together into a band. > 0 inside, about 0..1
fn flint(p: vec3f, w1: f32, w2: f32) -> f32 { if (LYB.rock != 5u || LYH.y < 0.30) { return -1.0; } let mid = mix(LYU.y, LYU.z, 0.35 + 0.3 * LYH.z); let y = Q - mid + 0.010 * w1; if (LYH.y > 0.86) { return 1.0 - abs(y) / (0.018 + 0.016 * sat(0.5 + w1)); }
  let u = vec2f(p.x * 0.83 + p.z * 0.56, p.z * 0.83 - p.x * 0.56) / 0.27; let c = floor(u); let r = cp(vec3f(c, LYB.m * 5.0 + LYB.b + LYU.x * 13.0)); if (r.x > 0.62) { return -1.0; } let r2 = cp(vec3f(c, 90.0 + LYU.x)); let l = (u - c - 0.5 - (vec2f(r.y, r.z) - 0.5) * 0.34) * 0.27; let k = length(vec3f(l.x / (0.030 + 0.062 * r2.x), y / (0.013 + 0.024 * r2.y), l.y / (0.030 + 0.062 * r2.z))); return 1.0 - k + 0.55 * w1 + 0.35 * w2; }
// fine laminae: x = tone of this one -0.5..0.5, y = how near its edge. Sand lies in slanting sets, each cut off by the next; the slime of old seas in domes
fn lamina(p: vec3f, t: f32, dome: f32) -> vec2f { var q = Q - dome; if (LYB.rock == 6u) { let a = LYH.x * 6.2832; q += 0.42 * (LYH.y - 0.2) * dot(p.xz, vec2f(cos(a), sin(a))); } let x = q / t; let i = floor(x); let f = x - i; return vec2f(mix(cp(vec3f(i, 5.0, LYB.m)).x, cp(vec3f(i + 1.0, 5.0, LYB.m)).x, smoothstep(0.72, 1.0, f)) - 0.5, smoothstep(0.75, 0.93, f) * smoothstep(1.0, 0.95, f)); }
// where a pebble bed asks its cells: pebbles lie flat, leaning on one another up the stream, sorted into coarse and fine bands. x = is this near the edge of a band
var<private> PBE: f32;
fn pebq(p: vec3f, w1: f32, w3: f32) -> vec3f { let u = LYQ() / 0.34 + 0.15 * w1; let i = floor(u); let f = u - i; let r = cp(vec3f(i, LYB.m, 61.0)); let z = array<f32, 4>(1.0, 2.1, 0.72, 1.45)[u32(r.x * 3.99)]; PBE = smoothstep(0.0, 0.09 * z, min(f, 1.0 - f)); let a = p.x * 0.8 + p.z * 0.6; let b = p.z * 0.8 - p.x * 0.6; return vec3f(a + 0.010 * w3 / z, (LYQ() - 0.32 * a + 0.008 * w3 / z) * 1.75, b - 0.010 * w3 / z) * vec3f(8.5, 8.5, 10.0) * z + r.y * 17.0; }
fn LYQ() -> f32 { return Q; }
fn pebble(c: vec3f) -> f32 { let r = 0.40 + 0.22 * tone(c.z * 0.7); return min(1.0 - c.x * c.x / (r * r), c.y * 5.0) * step(0.10, tone(c.z * 0.93)) * PBE; }
fn rich(c: f32) -> f32 { return 2.2 * smoothstep(0.35, 0.95, LYB.h) * smoothstep(0.0, 0.38, c); }
// stones a stream has rolled: round, flat side down, sorted by size from place to place, small ones where silt lies between
fn lm_ft() -> f32 { return FT.y; }
fn scr(p: vec3f, a: f32, b: f32) -> vec3f { let k = a + 0.7 * b; return p * vec3f(1.0, 1.35, 0.8) / select(select(0.075, 0.13, k > -0.12), 0.25, k > 0.14); }
// how much of single stones there is still to see, the splats being as wide as they are
fn fewer(a: f32, b: f32) -> f32 { let k = a + 0.7 * b; return 1.0 - smoothstep(0.14, 0.42, FOOT_ / select(select(0.075, 0.13, k > -0.12), 0.25, k > 0.14)); }
fn cob(p: vec3f, a: f32, b: f32, s0: f32, silt: f32) -> vec3f { let q = p + 0.03 * vec3f(a, 0.5 * b, a - b); return q * vec3f(1.0, 1.25, 0.86) / 0.030; }
// grit between the stones: grains that lie clear of one another, each whole
fn grain(c: vec3f) -> f32 { let r = 0.22 + 0.20 * tone(c.z * 0.7); return max(1.0 - c.x * c.x / (r * r), 0.0); }
fn blunt(a: f32, b: f32, k: f32) -> f32 { let r = max(k - abs(a - b), 0.0); return min(a, b) - r * r / (4.0 * k); }
fn foot(p: vec3f, h: Hit) -> f32 {
  if (h.tag.x >= -3.0 && h.tag.x <= -2.0) { return 0.91+0.23*(h.tag.x+2.0); }
  if (h.tag.x > 0.5) { return h.tag.y + 0.35 * gn(p * 0.8); } return smoothstep(-0.02, 0.55, p.y - h.tag.y + 0.25 * gn(p * 0.8)) * 1.05; } // how thick the stones of a heap lie: none at its very foot
fn round_(c: vec3f) -> f32 { let r = 0.42 + 0.26 * tone(c.z * 0.7); return max(min(1.0 - c.x * c.x / (r * r), c.y * 4.5), 0.0); }
// Distance back from the parent planes, in the frame of this piece.
// Bedding, the surviving joint and the newly exposed interior.
fn breakFace(h: Hit) -> vec3f {
  let l = h.lp;
  let s = h.dim;
  let k = clamp(min(0.15*min(s.x,s.z),0.42*s.y),0.008,0.17);
  let bed = abs(l.y) - s.y;
  let side = max(abs(l.x) - s.x,abs(0.25785004*l.x + 0.96618495*l.z) - s.z);
  let new_ = smoothstep(0.13*k,0.85*k,-max(bed,side));
  let top = (1.0-new_) * smoothstep(-0.3*k,0.3*k,bed-side);
  return vec3f(top,1.0-top-new_,new_);
}
fn microOf(m: u32, p: vec3f, n: vec3f, h: Hit) -> f32 {
  let id = f32(h.seed % 977u); let r = MIC_I[m]; if (m == 1u) { FT = fault(p); TT = table(p); } let o = select(0.0, id * 0.37, m == 6u || m == 5u || m == 14u); for (var i = 0u; i < r.y; i++) { bank(MIC_T[r.x + i], i, p, h.lp, o); }
  // two looks at scattered cells, each wherever this material needs it
  var c0 = p; var c1 = p; var nc = 0; let w = vec3f(B[2], B[3], B[2] - B[3]);
  if (m == 1u) { look(p, h, B[3], B[11]); FLT = (1.0 - smoothstep(0.72, 0.93, abs(n.y))) * step(f32(LYB.rock), 15.5); } let ph = LYP;
  switch (m) {
    case 1u: { nc = 2; let q = vec3f(B[13], B[11], B[4]); if (LYB.rock == 9u) { c0 = pebq(p, B[3], B[11]); c1 = p * 90.0; } else if (LYB.rock == 12u) { c0 = vec3f(p.x + 0.03 * B[4], LYB.b * 3.7 * 0.3, p.z + 0.03 * B[5]) / 0.30; c1 = (p + 0.012 * q) / 0.052; } else if (ph > 0.5) { c0 = (p + 0.035 * q) / select(0.11, 0.17, B[12] > 0.0); c1 = (p + 0.012 * q) / 0.052; } else { c0 = (p + 0.03 * q) * vec3f(4.0, 7.5, 4.0); c1 = (p + 0.02 * q) * vec3f(13.0, 19.0, 13.0); } }
    case 8u: { nc = 1; c0 = (p + 0.02 * vec3f(B[1], 0.0, B[4])) * vec3f(24.0, 4.0, 24.0); }
    case 2u: { nc = 1; DRY = smoothstep(0.02, 0.24, B[0] + 0.10 * B[5]) * step(0.6, n.y) * smoothstep(3.8, 5.0, p.y - TT) * smoothstep(0.0, 0.05, SD); CRK = 0.0; if (DRY > 0.02) { nc = 0; } else { c0 = (p + 0.03 * vec3f(B[5], B[2], B[1])) * vec3f(17.0, 9.0, 14.0); } }
    case 3u: { nc = 1; c0 = cob(p, B[2], B[3], B[0], smoothstep(0.05, 0.40, B[1])); }
    case 20u: { nc = 1; let q = 0.04 * vec3f(B[1], B[2], B[1] - B[2]); c0 = scr(p + q, B[0], B[1]); c1 = (p + 0.3 * q + 7.0) / 0.05; }
    case 5u: { nc = 1; c0 = (h.lp + id * 0.37 + 0.07 * vec3f(B[0], B[5], B[1])) * vec3f(5.0, 8.0, 6.5); }
    default: {}
  }
  var pop = 0.0; if (m == 1u && h.mat != 27u && LYB.rock < 14u) { let z = p.y - TT; pop = smoothstep(1.36, 1.46, z + 0.03 * B[4]) * smoothstep(2.7, 1.9, z + 0.3 * B[3]) * smoothstep(0.24, 0.38, B[14] + 0.30 * B[13] + 0.12 * B[4]) * smoothstep(0.85, 0.5, abs(n.y)); if (pop > 0.02) { c1 = (p + 0.004 * vec3f(B[11], B[7], B[13])) / 0.019; } }
  if (m == 1u && pop <= 0.02 && lm_ft() > 0.4 && LYB.rock != 9u) { nc = 1; }
  var c = array<vec3f, 2>(vec3f(0.5, 0.5, 0.5), vec3f(0.5, 0.5, 0.5)); for (var k = 0; k < nc; k++) { c[k] = cellsn(select(c1, c0, k == 0)); }
  switch (m) {
    case 1u: { let rk = LYB.rock; let gr = ROUG[rk]; let fz = smoothstep(0.02, 0.30, FT.y); var d = gr * (0.0050 * B[4] + 0.0034 * B[5]) + (0.35 + 0.65 * gr) * (0.0020 * B[6] + 0.0014 * B[7] + 0.0009 * B[8]) + 0.0006 * B[9];
      // how this rock gives way: spoon-shaped pits, or faces broken along its cracks; pebbles; domes
      let e = abs(ph - 0.5) * 2.0; if (rk == 9u) { let k = sqrt(max(pebble(c[0]), 0.0)); let gone = step(0.90, tone(c[0].z * 0.57)); let sand = 0.0022 * (c[1].z - 0.5) + 0.0025 * B[7]; d = 0.35 * d * (1.0 - k) + mix(sand - 0.010, 0.017 * (0.5 + 0.5 * tone(c[0].z * 0.31)) * k - 0.006 + 0.10 * d, smoothstep(0.0, 0.2, k)) - gone * 0.024 * k; } else if (rk != 12u) { if (ph > 0.5) { d += gr * e * (0.021 * (min(c[0].x * c[0].x, 0.75) - 0.3) + 0.0030 * (0.5 - abs(B[6]) * 1.8)); } else { d += gr * e * (0.024 * (c[0].z - 0.5) * smoothstep(0.0, 0.16, c[0].y) * smoothstep(-0.3, 0.25, B[3] + B[13]) + 0.0030 * clamp(B[6] * 3.0, -1.0, 1.0) + 0.0020 * clamp(B[7] * 3.0, -1.0, 1.0)); } }
      let dome = select(select(0.0, 0.10 * (c[0].x * c[0].x), rk == 12u), 0.32 * B[14] + 0.10 * B[3], rk == 15u); let lm = lamina(p, LAMT[rk], dome); d += FLT * lm.x * array<f32, 18>(0.0, 0.0030, 0.0008, 0.0024, 0.0026, 0.0010, 0.0030, 0.0, 0.0, 0.0, 0.0030, 0.0, 0.0040, 0.0, 0.0040, 0.0012, 0.0, 0.0)[rk];
      // beds: true steps, and the seams between them where the soft clay has gone
      let wob = 0.006 * B[4] + 0.004 * B[5] + 0.0018 * B[7]; let a1 = min(Q - LYB.lo, LYB.hi - Q) + wob; let a2 = min(Q - LYU.y, LYU.z - Q) + wob * 0.7; let up = LYB.hi - Q < Q - LYB.lo; let hb = cp(vec3f(LYB.m, LYB.b + select(0.0, 1.0, up), 33.0)); let hs = cp(vec3f(LYB.m * 5.0 + LYB.b, LYU.x + select(0.0, 1.0, LYU.z - Q < Q - LYU.y), 34.0)); let open = smoothstep(-0.05, 0.55, B[3] + 0.6 * B[13] + 0.35 * B[14] + 0.12 * (hb.z - 0.5) + select(0.0, 0.22, LYN.rock != rk)); let subo = smoothstep(0.0, 0.5, B[13] + 0.8 * B[14] + 0.5 * (hs.z - 0.5));
      d += fz * FLT * (clamp(0.75 * (LYB.r - LYR), -0.017, 0.015) * mix(0.35, 1.0, smoothstep(-0.25, 0.2, B[3] + 0.5 * B[4])) + (LYH.x - 0.5) * SUBR[rk] * smoothstep(-0.002, 0.004, a2) - (0.005 + 0.010 * hb.x) * open * smoothstep(0.004 + 0.020 * hb.y * hb.y, 0.0, a1) - 0.010 * hs.x * subo * step(0.25, hs.y) * smoothstep(0.003 + 0.007 * hs.z, 0.0, a2) * step(0.001, SUBR[rk]));
      if (rk == 16u && n.y > 0.5) { let c1 = p - h.lp; let dr = normalize((h.dim - c1) * vec3f(1.0, 0.0, 1.0) + vec3f(1e-3, 0.0, 0.0)); let sd = dot(h.lp, vec3f(dr.z, 0.0, -dr.x)); let u = (dot(p, dr) - 0.35 * sd * sd + 0.10 * B[3] + 0.02 * B[13]) / 0.075; let f = fract(u) - 0.5; d = d * 0.5 + 0.019 * (sqrt(max(0.27 - f * f, 0.0)) - 0.28) * smoothstep(-0.05, 0.2, B[14] + 0.3 * B[3]) + 0.0012 * B[8]; }
      let fl = flint(p, B[4], B[6]); if (fl > 0.0) { d = mix(d, 0.45 * d + 0.013 * sqrt(min(fl, 1.0)), smoothstep(0.0, 0.12, fl)); }
      let F = fossil(p, LYB, rich(B[14])); if (F.e > 0.0) { let kp = smoothstep(0.0, 0.0008, F.e); let am = min(0.22 * F.s, 0.007); let rise = am * sqrt(sat(F.e / (0.35 * F.s))); if (F.pr < 0.36) { d += kp * (0.0004 + 0.0004 * F.t); } else if (F.pr < 0.84) { d = mix(d, 0.4 * d + 0.0012 + rise + 0.0009 * F.t, kp); } else { d -= kp * (0.0010 + rise) * 0.8; } }
      let jq = step(f32(rk), 15.5); let j = jq * joint(p, B[3], B[10], B[11] + 0.8 * B[4], B[12], LYB.m); let jo = sat(1.2 * B[11] + 0.7); if (j.z > 0.70) { d += 0.0016 * smoothstep(0.0035 + 0.005 * j.y, 0.002, j.x) * fz; } else { d -= 0.018 * j.y * jo * smoothstep(0.002 + 0.013 * j.y * jo, 0.0, j.x + 0.002 * B[5]) + 0.010 * smoothstep(0.35, 0.8, jo) * smoothstep(0.10, 0.02, j.x + 0.03 * B[5]) * j.y; }
      if (coastFace(p)) {
        let lip = smoothstep(0.006, 0.11, LYN.r - LYB.r) * open * FLT * fz;
        let under = 1.0 - smoothstep(0.005, 0.095, a1);
        d -= select(0.0, 0.022 * lip * under, up);
        var above = 2.0;
        //CAST above = p.y - waters[0].level;
        d *= mix(0.48, 1.18, smoothstep(0.12, 1.55, above + 0.2 * B[3]));
      }
      // ground rock in a fault, and the skin of a slipped face
      if (FT.y < 0.40) { let k = smoothstep(0.38, 0.10, FT.y + 0.10 * B[13] + 0.06 * B[4]); d += k * (0.014 * (c[1].z - 0.5) * smoothstep(0.0, 0.2, c[1].y)) - 0.012 * smoothstep(0.03, 0.0, FT.y + 0.008 * B[4]); }
      if (pop > 0.02) { let r1 = select(0.10, 0.24 + 0.36 * tone(c[1].z), tone(c[1].z * 0.37) > 0.35); d = mix(d, d * 0.8 + 0.0085 * sqrt(max(1.0 - c[1].x * c[1].x / (r1 * r1), 0.0)), pop); }
      return clamp(d, -0.036, 0.026); }
    case 8u: { let slope = smoothstep(0.985, 0.90, n.y); let v = p.y * 52.0 + 0.9 * B[0] + 0.6 * B[1]; let s = fract(v); let ter = smoothstep(0.0, 0.75, s) * smoothstep(1.0, 0.86, s); let on = slope * smoothstep(-0.05, 0.35, B[2] + 0.4 * B[1]); return 0.0020 * ter * on + (1.0 - slope) * 0.0036 * smoothstep(0.14, 0.02, c[0].y) + 0.0075 * B[3] + 0.0035 * B[4] + 0.0006 * B[5] + 0.0007 * B[6]; }
    // what is smaller than a splat must sink into its mean: else each splat would show whatever happens to lie at its middle
    case 2u: { let f = 1.0 - smoothstep(0.12, 0.45, FOOT_ * 14.0); let base = 0.0055 * B[1] + 0.003 * B[2] + 0.0018 * B[3] + 0.0006 * B[4]; if (DRY < 0.02) { let grit = step(0.93 - 0.5 * B[1] - 0.4 * B[5], c[0].z) * smoothstep(0.0, 0.34, c[0].y - 0.20 * (1.0 - tone(c[0].z))) * (0.003 + 0.006 * tone(c[0].z)); /* pits where drops fall */ let pit = step(fract(c[0].z * 7.0), 0.22) * smoothstep(0.34, 0.06, c[0].x + 0.12 * B[3]) * smoothstep(0.0, 0.10, c[0].y) * smoothstep(0.30, 0.0, B[0]); return base + f * (grit * smoothstep(0.0, -0.1, B[0]) - 0.006 * pit); }
      netAsk(p.xz + 0.05 * vec2f(B[5], B[1]) + 0.009 * vec2f(B[3], B[2]), DRY, 0.45 + 1.1 * sat(0.5 + 1.3 * B[5]), 0.7 * B[3] + 0.5 * B[4]); return base * 0.9; }
    case 3u: { let silt = smoothstep(0.05, 0.40, B[1]); let k = grain(c[0]); let sunk = step(tone(c[0].z * 0.41), 0.25 + 0.6 * silt); let few = step(tone(c[0].z * 0.77), smoothstep(0.0, 0.30, SD) * 1.05); return few * (1.0 - smoothstep(0.004, 0.012, FOOT_)) * mix(0.009, 0.005, silt) * k * (0.45 + 0.55 * tone(c[0].z * 0.53)) * (1.0 - 0.75 * sunk) - 0.012 * (1.0 - silt) * smoothstep(0.0, 0.3, SD) + 0.004 * B[4] * (1.0 - 0.6 * k) + 0.0012 * B[5] + 0.0007 * B[6]; }
    case 4u: { let u = dot(p.xz, vec2f(0.62, 0.785)) * 11.0 + 2.2 * B[0] + 1.3 * B[1] + 0.45 * B[2]; /* ripples lie on what is nearly level */ let on = smoothstep(0.02, 0.26, B[3]) * smoothstep(0.90, 0.975, n.y); let s = fract(u); let q = select(1.0 - (s - 0.68) / 0.32, s / 0.68, s < 0.68); return on * smoothstep(0.02, 0.35, SD) * 0.009 * q * q * (3.0 - 2.0 * q) + 0.005 * B[4] - 0.004 * smoothstep(0.45, 0.65, B[5]) + 0.0009 * B[6]; }
    case 5u: { if (h.tag.x > 0.5) { if (h.tag.y < -15.0) { /* pocked where one stone struck the other */ return 0.0024 * B[1] + 0.0016 * B[2] - 0.0022 * smoothstep(0.18, 0.42, gn(p * 48.0)) + 0.0010 * B[6]; } return 0.0022 * B[1] + 0.0012 * B[2] + 0.0007 * B[6]; } let side = 1.0 - smoothstep(0.45, 0.8, abs(n.y)); let ly = h.lp.y + 0.02 * B[5]; let code = u32(max(-h.tag.x, 0.0));
      let mode = code & 7u;
      let leaf = max(0.008, 0.001 * f32(code >> 13u));
      if (mode == 2u) { return 0.0028 * B[6] + 0.002 * abs(B[4]) + 0.004 * B[1]; }
      if (mode == 3u || mode == 4u) {
        let lining = smoothstep(0.68, 0.98, h.lp.y / h.dim.y);
        let bubble = smoothstep(0.13, 0.47, B[2] + 0.5 * B[4]);
        return mix(0.008 * B[1] - 0.017 * bubble + 0.003 * B[6], 0.0013 * B[1], lining);
      }
      if (code != 0u) {
        let face = breakFace(h);
        let grain = 0.0014*B[4] + 0.0009*B[6];
        let shell = 0.013*(min(c[0].x*c[0].x,0.74)-0.32) + 0.005*B[0] + 0.003*B[3];
        let bedding = 0.0028*B[1] + 0.0014*B[2];
        let crust = 0.004*B[0] + 0.002*B[1] + 0.002*abs(B[3]);
        return grain + dot(face,vec3f(bedding,crust,shell));
      }
      let bd = (ly + h.dim.y) / leaf; let step_ = mix(h33(vec3f(floor(bd), id, 3.0)).x, h33(vec3f(floor(bd) + 1.0, id, 3.0)).x, smoothstep(0.86, 1.0, fract(bd))); return min(0.022, leaf * 0.18) * (step_ - 0.5) * side + 0.020 * (min(c[0].x * c[0].x, 0.8) - 0.35) + 0.006 * (0.5 - abs(B[1]) * 2.0) + 0.0035 * B[0] + 0.002 * B[2] + 0.0045 * clamp(B[3] * 2.0, -1.0, 1.0) + 0.0008 * B[4] + 0.0006 * B[6] - 0.010 * smoothstep(0.0, 0.5, B[5]) * sat(0.5 - n.y); }
    // broken stones: each a lump cut by three planes. Clay has been washed in between them up to some level, higher in some places than in others: what stands higher looks out. A stone smaller than two splats or so is no longer a stone but a rough, even slope
    case 20u: { let f = fewer(B[0], B[1]); let id = c[0].z; RID = id; let t1 = fract(id * vec2f(31.0, 57.0)) - 0.5; let t2 = fract(id * vec2f(83.0, 17.0)) - 0.5;
      /* the edges are worn and the broken faces rough: no facet meets another in a line */ /* where their size changes (scr) they lie deeper, out of sight */ let ks = B[0] + 0.7 * B[1]; let seam = smoothstep(0.06, 0.012, min(abs(ks - 0.14), abs(ks + 0.12))); let e3 = 3.4 * (c[0].y - 0.03 - 0.09 * fract(id * 43.0) + smoothstep(0.02, 0.16, c[0].y) * (0.12 * B[4] + 0.05 * B[5])); let top = (blunt(blunt(0.80 + 1.4 * dot(CG.xz, t1) + 0.10 * B[3], 0.98 + 2.3 * dot(CG.xz, t2), 0.30), e3, 0.34) + smoothstep(0.02, 0.16, c[0].y) * (0.05 * B[3] + 0.03 * B[4] + 0.02 * B[5])) * (0.45 + 0.95 * fract(id * 71.0)) - 0.8 * step(foot(p, h), fract(id * 47.0)) - 2.0 * seam; let lvl = 0.045 + 0.31 * smoothstep(-0.15, 0.45, B[0] + 0.5 * B[1]) + 0.08 * B[3] + 0.91 * smoothstep(0.35, 0.98, muddy(h));
      let d = top - lvl; STN = mix(0.42, smoothstep(-0.03, 0.20, d + 0.10 * B[4] + 0.08 * B[5]), f); /* the clay lies up against them */ let r = max(0.17 - abs(d), 0.0); let high = lvl + max(d, 0.0) + r * r * 1.47; /* (never more than 4 cm from the smooth ground: beyond that the light pass gives up) */ return 0.036 * mix(0.45, clamp(high, 0.0, 1.05), f) - 0.017 + mix(0.0085, 0.0030, STN) * sat(0.5 + 1.9 * B[4]) + 0.002 * B[4] + 0.0018 * B[5]; }
    case 6u: { if (h.tag.x > 0.5) { return 0.0; } let k = sat(max(h.dim.x, 0.004) * 14.0); return k * (0.0120 * B[0] + 0.0055 * B[1] + 0.0016 * B[3] + 0.0050 * (0.5 - abs(B[4]) * 2.2) + 0.0040 * (0.5 - abs(B[2]) * 2.0)) + 0.0007 * B[5]; }
    case 7u: { return 0.0010 * B[0] + 0.0003 * B[1]; }
    case 11u: { return 0.0005 * abs(sin((p.x + p.z) * 260.0 + p.y * 330.0)); }
    case 12u: { return 0.0006 * B[0] + 0.0003 * B[1]; }
    case 13u: { return 0.0007 * B[0] * step(abs(n.y), 0.6); }
    case 14u: { if (h.tag.x > 8.5) { let t = timber(h); return 0.0010 * t.x - 0.0045 * t.y - 0.0025 * t.z; } return 0.0016 * B[0] - 0.0022 * smoothstep(0.3, 0.6, B[1]) + 0.0007 * B[2]; }
    case 21u: { return 0.004 * B[0] + 0.002 * B[1] + 0.0009 * B[2] + 0.0005 * B[3] + 0.0003 * B[4]; }
    default: { return 0.0; }
  }
}
// how deep the ground has crept over the edge of a path that lies low (h.tag.x), in metres of its slope: under 0 it is not there. Now a hand wide, now half the path
fn silt(p: vec3f, h: Hit) -> f32 { if (h.tag.x < 0.5 || h.tag.y > 0.5) { return -1.0; } let e = max(h.dim.x - abs(h.lp.x), 0.0); return 0.07 + 0.42 * gn(p * 0.45 + 60.0) + 0.24 * gn(p * 1.3 + 5.0) + 0.15 * gn(p * 3.7) + 0.06 * gn(p * 11.0) + 0.022 * gn(p * 38.0) - e; }
// h.tag.y of concrete: 1 broken open, 2 mud lying on it, 3 worn by feet, 4 rust ran over it, 5 lime round a drip
// old concrete: x its relief, y how much of the gravel in it is laid bare, z cracks, w mud on it
fn conc(p: vec3f, n: vec3f, h: Hit) -> vec4f {
  let up = smoothstep(0.5, 0.85, n.y); let a = gn(p * 0.9); let b = gn(p * 4.3 + 7.0); let c = gn(p * 17.0); let raw = select(0.0, 1.0, h.tag.y > 0.5 && h.tag.y < 1.5); let worn = select(0.0, 1.0, h.tag.y > 2.5 && h.tag.y < 3.5); let box = h.dim.x > 0.4 && h.tag.y < 0.5;
  let rim = select(0.0, smoothstep(0.17, 0.01, h.dim.x - abs(h.lp.x) + 0.10 * b + 0.04 * c), box); let mid = select(0.0, smoothstep(1.0, 0.2, abs(h.lp.x) / max(h.dim.x, 0.1) + 0.5 * a), box) * up;
  let bare = max(raw, smoothstep(0.05, 0.45, 0.55 * mid + 0.75 * rim + 0.7 * b + 0.45 * a + 0.3 * c - 0.18));
  let l1 = gn(p * vec3f(0.8, 0.8, 0.8) + 80.0) + 0.22 * gn(p * 3.7 + 11.0) + 0.05 * c; let l2 = gn(p * 2.1 + 21.0) + 0.16 * c; let w1 = 0.006 + 0.010 * sat(b + 0.3); let crack = max(smoothstep(w1, w1 * 0.25, abs(l1)), 0.8 * smoothstep(0.012, 0.002, abs(l2)) * smoothstep(0.05, 0.35, a + 0.4 * b)) * (1.0 - raw);
  var mud = up * sat(max(smoothstep(-0.05, 0.50, 0.85 * rim + 0.9 * b + 0.5 * a + 0.35 * c - 0.08), 0.80 * smoothstep(-0.7, 0.25, a + 0.6 * c))) * (1.0 - 0.75 * raw) * (1.0 - 0.55 * worn); if (h.tag.y > 1.5 && h.tag.y < 2.5) { mud = max(mud, up * smoothstep(1.02, 0.45, length(h.lp.xz / h.dim.xz) + 0.35 * b + 0.18 * c)); }
  let st = cellsn(p * 62.0 + 0.4 * vec3f(gn(p * 38.0), gn(p * 170.0), 0.0)); let peb = 0.0040 * smoothstep(0.0, 0.30, st.y) * (0.4 + 0.6 * st.z) - 0.0028;
  var d = 0.0035 * a + 0.0030 * b + 0.0016 * c + 0.0007 * gn(p * 60.0) + 0.0005 * gn(p * 190.0); d += bare * (peb - 0.0030) * (1.0 - 0.7 * mud) * (1.0 - 0.5 * worn); d -= rim * (0.004 + 0.007 * sat(0.5 + c + b)); d -= 0.007 * crack; d -= 0.0045 * smoothstep(0.30, 0.50, gn(p * 27.0 + 3.0)) * (1.0 - mud); /* the ground on it fills all that and lies over it, thinner and thinner */ let sl = silt(p, h); if (sl > -0.02) { d = mix(d, 0.0015 * c + 0.0008 * gn(p * 60.0), smoothstep(0.0, 0.10, sl)) + 0.024 * sat(sl * 4.0); }
  return vec4f(d + 0.0035 * mud, bare, crack, mud); }
// what a laid path is made of (deck_of in caverns_show.rs reads the same bits of its key): 0 concrete, 1 boards, 2 steel grating, 3 gravel, 4 the ground cut down for it, 5 mud on it
fn deckOf(h: Hit) -> u32 { if (h.seed == 0u) { return 0u; } let k = array<u32, 8>(0u, 0u, 0u, 1u, 1u, 2u, 3u, 3u)[(h.seed >> 20u) & 7u]; if (h.tag.y > 5.5) { return 4u; } if (k > 0u && h.tag.y > 1.5) { return 5u; } return k; }
// x its relief, y the open gap between boards or bars, z the number of the board or the tone of the stone, w how much of a stone's middle this is. Boards lie across the way, h.lp.z runs along it
// the wood of one board (boardD in prim.wgsl), h.lp its own place: x along it. No daylight ever greyed it: it is dark, wet, soft at its ends, black round its nails; the yearly rings stand out where the soft wood between them has gone
struct Plank { d: f32, ring: f32, split: f32, nail: f32, knot: f32, mud: f32, rot: f32 }
// a squared timber: its fibres run along its longest side. x: the grain, y: cracks from drying, z: soft rotten places
fn timber(h: Hit) -> vec3f { let d = h.dim; var l = h.lp; if (d.y > d.x && d.y > d.z) { l = l.yzx; } else if (d.z > d.x) { l = l.zxy; } let id = f32(h.seed % 977u) * 0.37; let bow = 0.012 * gn(vec3f(l.x * 1.7 + id, id, 0.0)); let q = vec3f(l.x, l.y + bow, l.z + bow * 0.7);
  let g = 0.6 * gn(vec3f(q.x * 2.0 + id, q.y * 130.0, q.z * 130.0)) + 0.6 * gn(vec3f(q.x * 5.0, q.y * 300.0 + id, q.z * 300.0)); let c = gn(vec3f(q.x * 1.6 + id * 3.0, q.y * 34.0, q.z * 34.0)) + 0.25 * gn(vec3f(q.x * 9.0, q.y * 90.0, q.z * 90.0 + id)); let r = gn(vec3f(q.x * 3.0 + id, q.y * 12.0, q.z * 12.0));
  return vec3f(g, smoothstep(0.42, 0.55, c), smoothstep(0.25, 0.55, r)); }
fn plank(p: vec3f, n: vec3f, h: Hit) -> Plank { var o: Plank; let l = h.lp; let id = (h.tag.x - 100.0) * 61.0; let hx = h.dim.x; let up = smoothstep(0.45, 0.85, n.y); let near = smoothstep(0.0060, 0.0015, FOOT_); let end = hx - abs(l.x);
  let kx = (fract(id * 3.7) - 0.5) * 1.7 * hx; let kz = (fract(id * 7.3) - 0.5) * 1.4 * h.dim.z; let kq = vec2f((l.x - kx) / 0.055, (l.z - kz) / 0.016); let kn = exp(-dot(kq, kq)) * step(fract(id * 5.1), 0.62); o.knot = smoothstep(0.30, 0.75, kn);
  let wave = gn(vec3f(l.x * 1.3 + id * 9.0, id, l.z * 7.0)); let fr = mix(85.0, 210.0, fract(id * 1.9)); let ph = l.z * fr * (1.0 + 0.25 * sin(l.z * 30.0 + id)) + 3.2 * wave + 4.5 * kn * sign(l.z - kz) + 0.35 * gn(vec3f(l.x * 9.0 + id, id, l.z * 60.0)); let w = abs(fract(ph) - 0.5) * 2.0; o.ring = mix(0.5, smoothstep(0.25, 0.95, w), near);
  o.rot = sat(h.tag.y * (0.35 + 0.9 * smoothstep(0.22, 0.0, end)) + 0.55 * gn(vec3f(l.x * 3.0 + id * 7.0, id, l.z * 9.0)) * (0.3 + h.tag.y));
  let c = gn(vec3f(l.x * 1.5 + id * 13.0, id * 3.0, l.z * 40.0)) + 0.30 * gn(vec3f(l.x * 7.0 + id, id, l.z * 110.0)); o.split = smoothstep(0.46 - 0.22 * smoothstep(0.20, 0.0, end) - 0.14 * o.rot, 0.62, c);
  /* two nails over each of the two beams, 10 cm from the edge of the way */ let nq = vec2f(abs(l.x) - (hx - 0.092), abs(l.z) - 0.46 * h.dim.z); let nr = length(nq); o.nail = smoothstep(0.0052, 0.0040, nr); let run = exp(-abs(nq.x) / 0.045 - nq.y * nq.y / 0.00006) ;
  let lane = exp(-pow(l.x / (0.50 * hx), 2.0)); let b = gn(p * 4.3 + 7.0); let f = gn(p * 38.0); o.mud = up * smoothstep(0.10, 0.62, 0.42 * lane + 0.45 * b + 0.35 * gn(p * 1.1 + 3.0) + 0.22 * f + 0.25 * (1.0 - o.ring) - 0.10);
  o.d = 0.0013 * (o.ring - 0.5) * (0.5 + o.rot) - 0.0045 * near * o.split + 0.0010 * o.knot - 0.0022 * lane * up + 0.0016 * o.mud + near * (0.0004 * f - 0.0030 * o.rot * smoothstep(0.10, 0.45, gn(vec3f(l.x * 30.0, id, l.z * 60.0)))) + 0.0012 * o.nail; o.nail = max(o.nail, 0.85 * run * (0.6 + 0.8 * f)); return o; }
fn deck(p: vec3f, n: vec3f, h: Hit, k: u32) -> vec4f {
  if (k == 1u && h.tag.x >= 100.0) { return vec4f(plank(p, n, h).d, 0.0, 0.5, 0.0); }
  let l = h.lp; let up = smoothstep(0.5, 0.85, n.y); let far = smoothstep(0.004, 0.016, FOOT_);
  if (k == 1u) { let w = 0.112 + 0.050 * tone(f32((h.seed >> 5u) % 97u) * 0.13); let i = floor(l.z / w); let f = 0.5 * w - abs(l.z - (i + 0.5) * w); let t = tone(i * 1.37 + f32(h.seed % 61u)); let gap = up * smoothstep(0.0048 + 0.5 * FOOT_, 0.0018, f + 0.0016 * gn(vec3f(l.x * 5.0, i, 3.0)));
    let g = gn(vec3f(l.x * 2.2 + t * 40.0, i * 7.3, l.z * 52.0)); let fine = gn(vec3f(l.x * 5.0 + t * 90.0, i * 3.1, l.z * 150.0)); let split = smoothstep(0.30, 0.50, g + 0.35 * gn(vec3f(l.x * 0.9, i * 5.0, l.z * 24.0)));
    return vec4f((1.0 - far) * (-0.016 * gap - 0.0030 * split) + 0.0050 * (t - 0.5) + 0.0011 * g + 0.0005 * fine - 0.0030 * smoothstep(0.022, 0.004, f) * up, gap * (1.0 - 0.55 * far), t, split); }
  if (k == 2u) { let bx = 0.017 - abs(fract(l.x / 0.034) - 0.5) * 0.034; let bz = 0.050 - abs(fract(l.z / 0.100) - 0.5) * 0.100; let e = 0.5 * FOOT_; let hole = up * smoothstep(0.0024 - e, 0.0036 + e, bx) * smoothstep(0.0030 - e, 0.0042 + e, bz); return vec4f(-0.015 * hole * (1.0 - far), mix(hole, 0.66 * up, far), 0.5, 0.0); }
  if (k == 5u) { return vec4f(0.004 * gn(p * 9.0) + 0.0015 * gn(p * 37.0), 0.0, 0.5, 0.0); }
  let z = select(44.0, 17.0, k == 4u); let c = cellsn(p * z + 0.35 * vec3f(gn(p * 26.0), gn(p * 90.0), 0.0)); let c2 = cellsn(p * z * 2.7 + 9.0); let s = smoothstep(0.0, 0.28, c.y); return vec4f((0.0065 * s * (0.35 + 0.65 * c.z) + 0.0022 * smoothstep(0.0, 0.25, c2.y)) * 44.0 / (z + 14.0) + 0.006 * gn(p * 1.7), 0.0, c.z, s);
}
// nothing loose stays on a wall: there it is rock. Only mud and sand stand steep where water cut them, in the sides of a gully and the edge of a bank; and a mound that mud has covered is mud all through
fn loose(m: u32, y: f32, mud: f32) -> bool { return y < select(0.40, 0.17, m == 2u || m == 4u) && (m == 2u || m == 3u || m == 4u || (m == 20u && mud < 0.45)); }
// a stone on the floor (strewn in prim.wgsl, marked by local in field.wgsl) is a block that water has rolled
fn rolled(h: Hit) -> bool { return h.tag.y < -15.0 && h.mat >= 2u && h.mat <= 4u; }
// how much of a pile lies under mud here (pileSilt in prim.wgsl), 0 to 1
fn muddy(h: Hit) -> f32 { return select(0.0, -1.0 - h.dim.x, h.mat == 20u && h.dim.x < 0.0); }
// The tag and the span in more.w come from Light::sky_span. They travel
// with the actual shadow-casting lamps, independently of the winning solid.
fn discSky(l: Light, p: vec3f, n: vec3f) -> vec2f {
  let v = l.pos + vec3f(0.0, 1.4, 0.0) - p;
  let r = l.radius / 0.6;
  let d = max(length(v), 0.01);
  let side = length(v.xz);
  let down = max(v.y, 0.0);
  let rim = (side - 0.65 * r) / (0.28 * down + 0.6 * r);
  let throat = 1.0 - smoothstep(0.12, 1.28, rim);
  let foot = 1.0 - smoothstep(l.reach - 4.0, l.reach, distance(l.pos, p));
  let disc = r * r / (d * d + r * r) * sat((down + r * 0.28) / d);
  let light = disc * throat * foot * smoothstep(0.0, 0.6, down) * sat(dot(n, v) / d + 0.12);
  let drip = (side - r) / (0.22 + 0.025 * down);
  return vec2f(light, 1.0 / (1.0 + drip * drip));
}
fn skylit(p: vec3f, n: vec3f) -> vec2f {
  var best = vec2f(0.0);
  for (var i = fld.more.w & 65535u; i < (fld.more.w >> 16u); i++) {
    let l = lights[i];
    if (l.seed == 0x534b5900u && l.kind == 1u) {
      let q = discSky(l, p, n);
      if (q.x > best.x) { best = q; }
    }
  }
  return best;
}
// A fresh fall and rain from above expose the rock under older flowstone
// and scallops. Use the catchment facing up before the normal is known.
fn scene_exposure(p: vec3f) -> f32 {
  let day = skylit(p, vec3f(0.0, 1.0, 0.0));
  return smoothstep(0.001, 0.018, day.x) * (0.96 + 0.04 * day.y);
}
// Rain cuts the same grooves that hold the last moisture. Broad seep
// paths end in finer threads, broken by the bed's own grain and relief.
struct Patina { cut: f32, soil: f32, moss: f32, film: f32, rain: f32, stain: f32, grain: f32, tone: f32, fines: f32 }
fn patina(p: vec3f, n: vec3f, mat: u32) -> Patina {
  var a: Patina;
  let sky = skylit(p, n);
  if (sky.x < 0.0001) { return a; }
  let sun = smoothstep(0.0001, 0.012, sky.x);
  let slope = smoothstep(0.14, 0.89, n.y);
  let stone = mat == 5u;
  var v: array<f32, 7>;
  let freq = array<vec3f, 7>(vec3f(1.7, 0.18, 1.7), vec3f(8.1, 0.57, 8.1), vec3f(2.9), vec3f(14.5), vec3f(77.0), vec3f(323.0), vec3f(984.0));
  // Two long seep scales, then patches, hollows and soil grain.
  let fine = mat == 20u && FOOT_ < 0.003;
  let bands = select(5u, select(6u, 7u, FOOT_ < 0.001), fine);
  for (var i = 0u; i < bands; i++) { v[i] = gn(p * freq[i] + 7.0); }
  let wet = sat(0.32 + 0.54 * sky.y + 0.65 * v[0]);
  let run = sat(0.38 + v[1] + 0.34 * v[0]);
  let pores = 0.64 * v[2] + 0.52 * v[3] + 0.43 * v[4];
  let ledge = smoothstep(0.03, 0.94, slope + 0.43 * pores);
  let wall = 1.0 - slope;
  // A joint drains at a permeable parting. Its threads die away down
  // the face. On loose debris it is the drip ring that washes fines out.
  var feed = sky.y;
  if (mat == 1u || mat == 10u) {
    let below = max(0.0, LYB.hi - Q);
    feed = (1.0 - smoothstep(0.06, 0.21 + 1.17 * LYB.h, below)) *
        smoothstep(-0.18, 0.23, v[0] + 0.32 * (LYB.h - 0.5));
  }
  let channel = run * run * wet * sun * (0.08 + 0.92 * feed);
  a.rain = wet * sun;
  a.cut = channel * (wall + 1.42 * slope * sky.y);
  a.stain = channel * (0.35 + 0.65 * wall);
  a.film = smoothstep(0.0001, 0.004, sky.x) * wet * sat(0.04 + 0.91 * run * feed + pores);
  // Millimetres of trapped humus and cushions. Grit protrudes through
  // shallow deposits. Little earth stays on the caps of loose blocks.
  let splash = smoothstep(0.54, 0.94, sky.y + 0.19 * pores);
  let trap = max(0.0, 0.38 + 0.74 * ledge + 0.67 * pores - 0.37 * run);
  let earth = sun * ledge * select(1.0, 0.23, stone) * (1.0 - 0.95 * splash);
  a.soil = earth * trap * max(0.0, 4.7 + 9.6 * pores - 2.4 * run);
  let light = smoothstep(0.002, 0.021, sky.x);
  a.moss = light * wet * (0.31 + 0.69 * ledge) * (1.0 - splash) *
      max(0.0, 15.0 * (wet - 0.52 + pores) + 1.6 * run * feed);
  if (mat == 2u) { a.moss = 0.0; }
  a.tone = sat(0.46 + v[2] + 0.52 * v[3]);
  a.grain = sat(0.5 + v[4] + 0.42 * v[3]);
  // Mould breaks into black flecks amongst the lighter mineral grains.
  // Keep their contrast where the washed clay itself is almost level.
  a.fines = sun * (v[5] * (1.0 - smoothstep(0.0006, 0.003, FOOT_)) +
                   v[6] * (1.0 - smoothstep(0.0002, 0.001, FOOT_)));
  return a;
}
fn weather(m0: Mat, p: vec3f, n: vec3f, mat: u32) -> Mat {
  var m = m0;
  let a = patina(p, n, mat);
  if (a.rain + a.soil == 0.0) { return m; }
  let wash = a.rain * (1.0 - a.stain);
  m.albedo = mix(m.albedo, vec3f(lum(m.albedo) * 1.48), 0.38 * wash);
  let oxide = mix(vec3f(0.14, 0.055, 0.021), vec3f(0.014, 0.010, 0.008), a.tone);
  m.albedo = mix(m.albedo, oxide, 0.74 * a.stain);
  m.albedo = mix(m.albedo, mix(vec3f(0.009, 0.017, 0.016), vec3f(0.029, 0.048, 0.016), a.tone), 0.87 * a.film);
  let soil = a.soil / (0.84 + a.soil);
  m.albedo = mix(m.albedo, mix(vec3f(0.005, 0.003, 0.002), vec3f(0.108, 0.054, 0.021), a.grain * (0.19 + 0.84 * a.tone)), soil);
  m = wetten(m, sat(0.33 * a.rain + 0.6 * a.cut) * (1.0 - m.wet));
  m.rough = mix(m.rough, 0.86 - 0.21 * a.rain, soil);
  m.wet *= 1.0 - 0.86 * soil;
  if (mat == 20u) {
    let detritus = soil * (1.0 - 0.32 * STN) * sat(1.0 - a.cut);
    let mulch = mix(vec3f(0.009, 0.004, 0.002), vec3f(0.073, 0.032, 0.009), a.tone * a.grain);
    m.albedo = mix(m.albedo, mulch, detritus * 0.79);
    let flake = smoothstep(0.18, 0.58, -a.fines) * detritus;
    m.albedo *= clamp(1.0 + a.fines * (0.56 + detritus) - flake * 0.44, 0.19, 1.78);
    m.rough = mix(m.rough, 0.91, detritus);
  }
  let matting = smoothstep(0.0, 5.0, a.moss);
  // Low wet lobes lie flat under the taller, drier cushion tips.
  let thallus = vec3f(0.009, 0.026, 0.015) * (0.68 + 0.6 * a.tone);
  let tuft = mix(vec3f(0.009, 0.021, 0.008), vec3f(0.046, 0.060, 0.012), a.tone);
  let green = mix(thallus, tuft, smoothstep(0.6, 5.0, a.moss - 1.4 * a.rain));
  m.albedo = mix(m.albedo, green * (0.48 + 0.9 * a.grain), 0.89 * matting);
  m.rough = mix(m.rough, mix(0.39, 0.88, smoothstep(0.0, 6.0, a.moss)), matting);
  return m;
}
// Frost breaks damp aggregates in sheltered pockets. A drop carries
// off the fines, leaving a low collar under resistant gravel and roots.
// B[0..5] here is the six-entry rubble bank. Nothing reads beyond it.
fn duff(p: vec3f, sky: vec2f, base: f32) -> f32 {
  let wash = smoothstep(0.18, 0.85, sky.y + 0.29 * B[2] - 0.31 * B[3]);
  let hollow = sat(0.46 + B[1] - 0.52 * B[2] + 0.57 * B[4]);
  let frost = (1.0 - wash) * (0.35 + 0.65 * hollow);
  // Only a stone that clears the deposit projects above it. Mixing
  // heights on the sharp material mask draws a line round every chip.
  var s = 0.052;
  var crumbs = 0.0;
  var pits = 0.0;
  var u = p.xz;
  for (var i = 0u; i < 4u; i++) {
    if (FOOT_ >= 0.52 * s) { break; }
    u = vec2f(0.8 * u.x + 0.6 * u.y, 0.8 * u.y - 0.6 * u.x);
    let grid = u / s + vec2f(B[4], B[3]) + 0.14 * vec2f(B[5], -B[5]);
    let seed = h33(vec3f(floor(grid), f32(i)));
    let radius = 0.11 + 0.29 * seed.z;
    let v = (fract(grid) - 0.5 - (seed.xy - 0.5) * (0.93 - 2.0 * radius)) / radius;
    let r2 = dot(v, v) + 1.38 * v.x * v.x * fract(seed.y * 19.0);
    let cap = max(0.0, 1.0 - r2);
    let visible = 1.0 - smoothstep(0.13, 0.52, FOOT_ / s);
    let cluster = smoothstep(0.28, 0.71, hollow + seed.x - 0.4 + 0.25 * B[3]);
    crumbs += visible * s * radius * cap * cap * (0.035 + 0.35 * cluster);
    if (i <= 1u) {
      pits += visible * s * radius * (0.12 * cap - 0.53 * cap * cap * cap) * smoothstep(0.33, 0.64, seed.y);
    }
    s *= 0.31;
  }
  let humus = 0.016 + 0.010 * B[2] + 0.0040 * B[3] + 0.0031 * B[4];
  let grit = 0.00118 * B[5] * (1.0 - smoothstep(0.001, 0.005, FOOT_));
  let thread = (1.0 - smoothstep(0.001, 0.024, abs(B[2] + 0.11 * B[3]))) * smoothstep(0.04, 0.39, B[1]);
  let scour = wash * (1.0 - 0.88 * thread) * (0.006 + 0.004 * B[3]);
  let ground = humus + frost * (crumbs + grit) + wash * pits - scour;
  let stone = base * 0.70 - 0.005;
  let fillet = max(0.0, 0.008 - abs(ground - stone));
  return max(ground, stone) + 31.25 * fillet * fillet;
}
fn scene_micro(p: vec3f, n: vec3f, raw: Hit) -> f32 {
  let h1 = exposed(p, n.y, raw);
  if (h1.mat == 27u && fld.cnt.w != 0u) {
    let polish = h1.tag.x;
    let skin = 0.003 * gn(p * 5.0) + 0.0012 * gn(p * 29.0) + 0.00085 * gn(p * 112.0);
    let skinH = 0.012 + skin * select(1.0, select(0.65, 0.25, polish > 1.5), polish > 0.5);
    let cap = iceCap(p + n * (skinH - raw.d), n);
    return skinH + cap.w;
  }
  if (h1.mat == 1u && h1.tag.x < 0.0) {
    let top = smoothstep(0.12, 0.65, n.y);
    return 0.012 + mix(0.002 * gn(p * 41.0), planed(p, true).y, top);
  }
  var h = h1; if (rolled(h)) { h.mat = 5u; } var d = 0.0; if (!netOnly_) { netOn_ = false; /* one call only: written twice it doubles the longest function there is */ var k = vec2f(0.0); if (isTill(h1) && h.mat == 3u) { h.mat = 20u; h.tag = vec2f(0.0, -1e4); h.dim = vec3f(1.0); k = planed(p, false); } d = micro0(p, n, h); d = mix(d, 0.024 + k.y, k.x);
    // The normal is differenced three times inside the cover loop.
    // Use the rock's existing noise samples here. The full catchment
    // and fine organic grain are only needed on the resolved face.
    if (fld.more.w != 0u && daylightSurface(h.mat)) {
      let sky = skylit(p, n);
      let sun = smoothstep(0.0004, 0.016, sky.x);
      let pocket = sat(0.51 + B[3] + 0.42 * B[4]);
      let fill = sun * smoothstep(0.14, 0.88, n.y) * (1.0 - sky.y);
      if (h.mat == 20u && !isTill(h1) && n.y > 0.40 && muddy(h) <= 0.90) {
        let soil = sun * smoothstep(0.40, 0.75, n.y);
        if (soil > 0.0) { d = mix(d, duff(p, sky, d), soil); }
      } else {
        d += 0.016 * fill * pocket - 0.009 * sun * sky.y * smoothstep(0.08, 0.49, B[4]);
      }
    }
  }
  if (netOn_) { netK_ = mudBreak(netQ_, netD_.x, netD_.y, netD_.z, FOOT_); if (!netOnly_) { CRK = netK_.dark; d += 0.75 * netK_.t; } } return d; }
fn micro0(p: vec3f, n: vec3f, h: Hit) -> f32 {
  if (h.mat == 31u) { return 0.0; }
  if (h.mat == 32u || h.mat == 33u) { /* rust stands in scales */ return 0.0003 * gn(p * 90.0) + 0.0002 * gn(p * 260.0) + 0.0009 * smoothstep(0.05, 0.35, gn(p * 5.0) + 0.5 * gn(p * 31.0)) * gn(p * 150.0); }
  if (h.mat == 30u) { let dk = deckOf(h); if (dk > 0u) { return deck(p, n, h, dk).x; } return conc(p, n, h).x; }
  let rk = (isRock(h.mat) && !isSoot(h)) || loose(h.mat, n.y, muddy(h)) || h.mat == 21u; var d = 0.0; /* what crept over the edge of a path lies there in lobes and runs out into nothing */ if (h.tag.y > 8.5 && h.mat <= 4u) { d = 0.017 * gn(p * 3.6) + 0.011 * gn(p * 9.5) + 0.006 * gn(p * 24.0) + 0.003 * gn(p * 60.0); } var k = 1.0; var m = h.mat; if (rk) { m = 1u; } SD = 1.0; if ((m >= 2u && m <= 4u) || m == 19u) { let b = bed(p); if (m == 19u || h.tag.x < 0.5) { m = u32(b.x); SD = b.y; } } let sunk = muddy(h); if (sunk > 0.90 && m == 20u) { m = select(4u, 2u, bed(p).x < 2.5); SD = 0.3; }
  if (h.mat == 9u && h.tag.y < 0.5) { k = glaze(p, n, h); if (k > 0.5) { m = 8u; } } d = microOf(m, p, n, h); if (h.mat == 20u && m != 20u && m != 1u) { /* as high as the clay between the stones is, where this begins */ d += 0.036 * mix(0.45, 1.05, 1.0 - smoothstep(0.018, 0.055, FOOT_)) - 0.013; } if (h.mat == 9u && m == 8u) { d = clamp(d + 0.013 * smoothstep(0.5, 0.60, k), -0.03, 0.03); }
  if (h.mat == 19u && m != 3u) { let b = boot(h); d = mix(d, -0.016 + 0.3 * d + 0.0045 * step(0.45, fract(h.lp.z * 46.0 + abs(h.lp.x) * 16.0)) * step(0.012, abs(h.lp.z + 0.028)), b.x) + 0.005 * b.y; }
  if (h.mat == 23u) { let g = great(h, 0.004 * vec2f(B[4], B[5])); let bare = smoothstep(-0.22, 0.02, B[3] + 0.4 * B[13] + 0.3 * B[4] + 0.10); d = mix(d, d * 0.6 + g.x * bare, sat(abs(g.x) * 300.0) * bare); }
  if (h.mat == 21u) { d *= select(1.0, 0.45, h.dim.y > 1.02 && h.dim.y < 1.04); }
  if (h.mat == 10u) { d = d * 0.93 + 0.011 * (1.0 - 2.5 * abs(gn(p * vec3f(3.6, 0.22, 3.6)))); } if (h.mat <= 10u || h.mat >= 19u) { d += 0.012; } return d; // raised a little, so that hollows do not lie behind the broad shape the shadows know
}
fn lineSeg(p: vec2f, a: vec2f, b: vec2f) -> f32 { let v = b - a; let t = clamp(dot(p - a, v) / dot(v, v), 0.0, 1.0); return length(p - a - v * t); }
// ---- Ice is looked into, not at. Two numbers make all its colours: air (s: how strongly bubbles turn the light about, per metre) and dirt (c: what rock dust takes, per metre of green). Ice itself takes red fifty times as strongly as blue (Warren and Brandt 2008), so where air is missing the light goes far and comes back blue; where dust lies in it, green-grey, brown, black. docs/ICE.md 2.5
fn iceTakes(c: f32) -> vec3f { return vec3f(0.212, 0.056, 0.016) + c * vec3f(0.82, 1.0, 1.32); }
// what a wall of it, thicker than the light goes, throws back
fn iceTone(s: f32, c: f32) -> vec3f { let q = 2.67 * iceTakes(c) / s; let R = 1.0 + q - sqrt(q * q + 2.0 * q); return 0.49 * R / (1.0 - 0.5 * R); }
// The two lattices are world anchored. A clast fits inside its own cell.
// Both the relief pass (including shadow splats) and the transmitted ray
// intersect this very same clipped ellipsoid. No body list for buried rock.
struct Clast { centre: vec3f, radii: vec3f, axis: vec2f, tone: vec3f, key: u32, bevel: f32, angle: f32 }
struct CutStone { enter: f32, leave: f32, n: vec3f }
fn iceSeed() -> u32 { return idx[fld.cnt.w + 4u]; }
fn iceDice(cell: vec3i, salt: u32) -> vec3u {
  return pcg3(bitcast<vec3u>(cell) ^ vec3u(iceSeed(), salt, 0x9252d7u));
}
fn iceRand(v: vec3u) -> vec3f { return vec3f(v >> vec3u(8u)) * (1.0 / 16777216.0); }
fn stoneIn(cell: vec3i, span: f32, p: vec3f, d: vec3f) -> Clast {
  let id = iceDice(cell, u32(1000.0 * span));
  let a = iceRand(id);
  var stone: Clast;
  stone.key = id.x;
  let large = span > 0.4;
  let pick = f32(id.y & 65535u) / 65536.0;
  if (pick > select(0.56, 0.19, large)) { return stone; }
  let o = (vec3f(cell) + 0.5 + 0.36 * (a - 0.5)) * span;
  // Cull before reading the four bed columns. For the melting skin d
  // is zero and the original point itself must lie inside the sphere.
  let b = iceRand(pcg3(id));
  let radius = span * (0.063 + 0.25 * b.x * b.x);
  let offset = o - p;
  let across = offset - d * dot(offset,d);
  if (dot(across,across) > radius * radius) { return stone; }
  let base = countryRock(o);
  let foot = 1.0 - smoothstep(0.2, 1.85, base.high);
  if (base.family != 27u || base.high < 0.0 || pick > select(0.016 + foot * 0.54, foot * 0.19, large)) { return stone; }
  stone.centre = o;
  // The same curved clast and clipped cleavage faces in the surface
  // and transmitted ray. The enclosing sphere still fits its cell.
  let fracture = breakAt(o, base.family, b.y);
  let plate = min(radius * (0.19 + 0.40 * b.z), 0.5 * fracture.leaf);
  stone.radii = vec3f(radius, plate, radius * fracture.spacing.x / fracture.spacing.y);
  stone.bevel = fracture.wear + 0.14 * b.z;
  stone.angle = fracture.angle;
  stone.axis = normalize(a.xz - 0.5 + vec2f(1e-5));
  stone.tone = mix(vec3f(0.025, 0.029, 0.032), vec3f(0.27, 0.245, 0.21), b.y * b.y);
  if (b.z < 0.17) { stone.tone *= vec3f(1.40, 0.78, 0.41); }
  return stone;
}
fn stoneCut(s: Clast, p: vec3f, d: vec3f) -> CutStone {
  let u = vec3f(s.axis.x, 0.0, s.axis.y);
  let v = vec3f(-s.axis.y, 0.0, s.axis.x);
  let rot = mat3x3f(u, vec3f(0.0, 1.0, 0.0), v);
  let a = ((p - s.centre) * rot) / s.radii;
  let b = (d * rot) / s.radii;
  let aa = dot(b, b);
  let ab = dot(a, b);
  let det = ab * ab - aa * (dot(a, a) - 1.0);
  if (det <= 0.0) { return CutStone(1e3, -1e3, vec3f(0.0)); }
  let root = sqrt(det);
  var start = (-ab - root) / aa;
  var end = (-ab + root) / aa;
  var n = a + start * b;
  let plane = vec3f(s.bevel, 0.94, -0.13);
  let z = dot(plane, b);
  let base = dot(plane, a);
  if (abs(z) > 1e-5) {
    let t0 = (-0.54 - base) / z;
    let t1 = (0.61 - base) / z;
    if (min(t0, t1) > start) { n = -sign(z) * plane; }
    start = max(start, min(t0, t1));
    end = min(end, max(t0, t1));
  } else if (base < -0.54 || base > 0.61) { end = -1e3; }
  let face = vec3f(-sin(s.angle), s.bevel, cos(s.angle));
  let speed = dot(face, b);
  let side = dot(face, a);
  if (abs(speed) > 1e-5) {
    let t0 = (-0.72 - side) / speed;
    let t1 = (0.56 - side) / speed;
    if (min(t0, t1) > start) { n = -sign(speed) * face; }
    start = max(start, min(t0, t1));
    end = min(end, max(t0, t1));
  } else if (side < -0.72 || side > 0.56) { end = -1e3; }
  return CutStone(start, end, normalize(rot * (n / s.radii)));
}
// The original skin must cut the stone. Never lift a detached chip.
fn iceCap(p: vec3f, n: vec3f) -> vec4f {
  var cap = vec4f(0.0);
  for (var i = 0; i < 2; i++) {
    let span = select(0.16, 0.76, i == 1);
    let s = stoneIn(vec3i(floor(p / span)), span, p, vec3f(0.0));
    if (s.radii.x <= 0.0) { continue; }
    let cut = stoneCut(s, p, -n);
    if (cut.enter < 0.0 && cut.leave >= 0.0) {
      let lift = min(-cut.enter, min(cut.leave * 1.4, 0.053));
      if (lift > cap.w) { cap = vec4f(s.tone, lift); }
    }
  }
  return cap;
}

var<private> iceWindow_: f32;
var<private> iceFoot_: f32;
// how the glacier lies: one number that is the same all over one leaf of it. One tilt for a region, folds of tens of metres, small ones in them
fn iceLie(p: vec3f) -> f32 { return dot(p, vec3f(0.46, 0.74, 0.27)) + 52.0 * gn(p / 190.0 + 9.0) + 2.4 * gn(p / 17.0 + 2.0) + 0.16 * gn(p / 2.9 + 5.0); }
// healed crevasses: water froze in them, or they were pressed shut: clear bands, steep, running on for tens of metres, a few centimetres thick, one in some twenty a good deal more. x: metres from the middle of the nearest (over the wall's own measure: 1 at its edge), y: its half thickness
fn iceScar(q: f32, gap: f32, key: f32, thin: f32) -> vec2f { let i = floor(q / gap); let h = h33(vec3f(i, key, 3.0)); let w = (0.007 + 0.030 * h.y * h.y + select(0.0, 0.05 + 0.22 * h.y, h.z > 0.94)) * thin; return vec2f(abs(q - (i + 0.2 + 0.6 * h.x) * gap), w); }
// Bubbly ice and the distant fallback. Cache only the opening in the skin.
// The view through that opening is evaluated afresh in ice_view.wgsl.
fn iceDeep(p: vec3f, n: vec3f, high: f32, polish: f32) -> Mat {
  // inwards from the wall as a whole: from each little hollow by its own slope the bands broke off at every crest, like feathers
  var d = -n;
  // (what map() found out just now; to call coverOut here once more made the driver work on the shaders for minutes)
  //CAST if (DEEP == 3) { let c = select(0, 1, laid); let o = p - covQ_[c]; if (dot(o, o) < 0.04 && dot(covD_[c], n) > 0.3) { d = normalize(-covD_[c] - 0.15 * n); } }
  // the slices it is looked into: how deep the middle of each lies, and how thick it is
  let at = array<vec2f, 5>(vec2f(0.012, 0.024), vec2f(0.09, 0.13), vec2f(0.50, 0.70), vec2f(0.03, 0.06), vec2f(0.32, 0.50));
  // the leaves bend with the glacier: known at the face and at one place inside, between them a straight line
  let l0 = iceLie(p); let lk = (iceLie(p + d * 0.4) - l0) / 0.4; let zone = gn(p / 47.0 + 4.0) + 0.5 * gn(p / 13.0 + 11.0); let hand = gn(p * 0.55 + 21.0);
  let c0 = dot(p, vec3f(0.83, 0.20, -0.52)) + 3.0 * gn(p / 31.0 + 7.0) + 0.10 * gn(p * 0.9 + 1.0); let ck = dot(d, vec3f(0.83, 0.20, -0.52)); let e0 = dot(p, vec3f(0.35, 0.14, 0.93)) + 2.0 * gn(p / 23.0 + 17.0) + 0.06 * gn(p * 1.1 + 9.0); let ek = dot(d, vec3f(0.35, 0.14, 0.93)); let thin = clamp(0.9 + 2.0 * hand, 0.0, 1.7);
  // the foot of the glacier froze to its bed and took up dust, grit and stones: thick here, thin there
  let foot = 1.0 - smoothstep(0.0, 0.20 + 0.80 * smoothstep(-0.30, 0.45, zone + 0.4 * hand), high);
  let bedl = high + 0.35 * gn(p * 0.7 + 3.0) + 0.05 * gn(p * 4.0);
  let veil = 0.45 * smoothstep(0.03, 0.40, gn(p / 29.0 + 33.0)); let w2 = 1.0 - smoothstep(0.03, 0.10, FOOT_); let w3 = 1.0 - smoothstep(0.008, 0.026, FOOT_);
  var T = vec3f(1.0); var L = vec3f(0.0); var face = 0.0;
  iceFoot_ = 1.0 - smoothstep(0.0, 2.0, high);
  for (var i = 0; i < DEEP; i++) { let z = at[i + select(0, 3, DEEP == 2)]; let q = p + d * z.x; let l = l0 + lk * z.x; let far = 1.0 / (1.0 + 5.0 * z.y);
    // white ice full of air and blue leaves without it, each scale of leaf wedging out along its way
    let v = gn(vec3f(l * 2.9, 0.14 * q.x, 1.7 + 0.14 * q.z)) + 0.85 * far * w2 * gn(vec3f(l * 9.7, 0.31 * q.z, 8.1 + 0.2 * q.x)) + 0.55 * far * far * w3 * gn(vec3f(l * 34.0, 0.6 * q.x, 4.4 + 0.6 * q.z));
    var air = 0.70 + 0.45 * zone + 0.20 * v - 0.62 * smoothstep(-0.03, -0.20, v + 0.45 * zone + 0.05);
    let a = iceScar(c0 + ck * z.x, 5.3, 7.0, thin); let b = iceScar(e0 + ek * z.x, 9.7, 13.0, thin); let near = select(b, a, a.x - a.y < b.x - b.y); let soft = 0.002 + 0.5 * FOOT_ + 0.15 * z.y; let band = smoothstep(soft, -soft, near.x - near.y) * sat(near.y * 2.0 / (soft + 0.001)); let line = smoothstep(0.0012 + FOOT_, 0.0, near.x - 0.0012) * band * step(0.012, near.y);
    if (i == 0) {
      // Pressure folds the clear leaves into lenses above the dirty sole.
      let lens = smoothstep(0.08, 0.23, high) * (1.0 - smoothstep(0.92, 1.82, high))
        * smoothstep(-0.23, 0.12, hand + 0.15 * gn(vec3f(l * 3.0, p.xz * 0.35)));
      let leaf = 1.0 - smoothstep(-0.24, -0.065, v + 0.22 * zone);
      let frozen = max(select(0.0, 0.97, polish > 1.5), smoothstep(0.55, 0.98, n.y) * smoothstep(-0.05, 0.29, hand + 0.12 * polish));
      iceWindow_ = max(max(leaf, band * (1.0 - line)), max(lens, frozen));
    }
    air = mix(air, 0.06 + 0.45 * line, band);
    // Ordinary cuts polish the skin, leaving the same leaves inside it.
    air *= select(1.0, 0.38, polish > 1.5);
    let s = exp(mix(-1.2, 3.4, clamp(air, 0.0, 1.0)));
    var c = veil * (0.4 + 0.6 * smoothstep(-0.2, 0.2, v)) * (1.0 - 0.8 * band);
    if (foot > 0.02) { let y = bedl + d.y * z.x; let g = gn(vec3f(y * 11.0, 0.5 * q.x, 0.5 * q.z)) + 0.6 * w3 * gn(vec3f(y * 43.0, 1.3 * q.z, 1.3 * q.x)); c += foot * (0.35 + 26.0 * foot * smoothstep(0.30 - 0.75 * foot, 0.62, g + 0.35 * gn(q * 19.0) * w3)); }
    // ash of an old eruption, or the dust of one summer: a dark leaf through the whole hill
    let ai = floor(l / 11.0); let ah = h33(vec3f(ai, 5.0, 1.0)); let ad = abs(l - (ai + 0.2 + 0.6 * ah.x) * 11.0 + 0.012 * gn(q * 7.0)); let aw = 0.006 + 0.028 * ah.y * ah.y; if (ah.z > 0.45) { c += 13.0 * smoothstep(aw + 0.5 * FOOT_, aw * 0.3, ad) * (0.55 + 0.9 * gn(q * 33.0) * w3) * min(1.0, 2.0 * aw / (FOOT_ + 1e-4)); }
    let k = 1.0 - exp(-(1.3 * s + 1.5 * c) * z.y); L += T * iceTone(s, c) * k / (1.0 + z.x); T *= (1.0 - k) * exp(-2.4 * iceTakes(c) * z.y); if (i == 0) { face = k; } }
  // what gets through all that comes to ice of the middling kind; the lamp's spot has spread wide by then
  let s1 = exp(mix(-0.4, 1.9, sat(0.5 + zone)));
  var color = L + T * iceTone(s1, 0.4 * veil + 1.5 * foot) * s1 / (s1 + 1.2);
  // Resolve actual inclusions at the skin in scene_material.
  if (polish > 1.5) { color *= vec3f(0.63, 1.12, 1.13); }
  return mat0(color, select(0.12 + 0.10 * face, 0.085 + 0.04 * face, polish > 0.5));
}
// the colour a rock has of itself, by its number
const ROCC = array<vec3f, 18>(vec3f(0.655, 0.615, 0.54), vec3f(0.58, 0.54, 0.47), vec3f(0.50, 0.49, 0.465), vec3f(0.325, 0.305, 0.285), vec3f(0.475, 0.41, 0.325), vec3f(0.605, 0.57, 0.50), vec3f(0.59, 0.52, 0.425), vec3f(0.60, 0.55, 0.47), vec3f(0.655, 0.62, 0.55), vec3f(0.50, 0.425, 0.34), vec3f(0.43, 0.335, 0.265), vec3f(0.465, 0.37, 0.295), vec3f(0.56, 0.53, 0.475), vec3f(0.615, 0.565, 0.49), vec3f(0.665, 0.64, 0.59), vec3f(0.74, 0.735, 0.715), vec3f(0.33, 0.31, 0.295), vec3f(0.60, 0.70, 0.755));
fn ownC(b: Bed) -> vec3f { return srgb(ROCC[b.rock]) * (0.84 + 0.32 * b.h); }
// one layer is paler than the next, and here and there one is stained by iron
fn layC(h: vec3f, rk: u32) -> vec3f { let s = (0.88 + 0.24 * h.y * step(1.5, SUBN[rk]) + 0.12 * step(SUBN[rk], 1.5)); return select(vec3f(s), s * srgb(vec3f(0.95, 0.90, 0.83)), h.z < 0.10 && rk != 3u); }
const PATI = array<f32, 18>(0.55, 0.45, 0.5, 0.35, 0.4, 0.45, 0.45, 0.30, 0.35, 0.3, 0.4, 0.4, 0.25, 0.25, 0.20, 0.06, 0.0, 0.0);
fn rockOf(m: u32, p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  let s = f32(h.seed % 1013u); let id = s / 1013.0; let r = MAT_I[m]; if (m == 1u) { FT = fault(p); } let o = select(0.0, s * 0.37, m == 5u || m == 14u || (m == 8u && h.mat == 6u)); for (var i = 0u; i < r.y; i++) { bank(MAT_T[r.x + i], i, p, h.lp, o); }
  var cc = p; if (m == 3u) { cc = cob(p, B[2], B[3], B[0], smoothstep(0.05, 0.40, B[1])); } var e = vec3f(0.5); if (m == 3u) { e = cellsn(cc); }
  let mud = srgb(vec3f(0.435, 0.345, 0.235));
  switch (m) {
    case 1u: { look(p, h, B[18], B[20]); FLT = (1.0 - smoothstep(0.72, 0.93, abs(ng.y))) * step(f32(LYB.rock), 15.5); let rk = LYB.rock; let g = 0.5 * B[3] + 0.27 * B[4] + 0.15 * B[5]; let f = 0.5 * B[6] + 0.28 * B[7] + 0.16 * B[8]; let ph = LYP; let fz = smoothstep(0.02, 0.30, FT.y);
      // the rock's own colour, bed by bed and layer by layer
      // where two beds or two layers meet, water and weather have carried the colour of each over the other: here within a finger's breadth, there within two hands, and the upper one ran down over the lower in tongues. Half and half at the edge itself, so that no line is left but the seam
      var a = ownC(LYB); var over = 0.0; let steep0 = sqrt(max(1.0 - ng.y * ng.y, 0.0)); let lean = max(steep0, 0.22); let rag = 0.030 * B[14] + 0.016 * B[6]; if (rk < 14u && LYN.rock < 14u && LYA < 0.40) { let x = max(LYA / lean + rag * smoothstep(0.0, 0.05, LYA), 0.0); /* never past the middle of a bed, where the other edge is the nearer one */ let half = 0.5 * (LYB.hi - LYB.lo); over = smoothstep(min(mix(0.025, 0.24, smoothstep(-0.25, 0.30, B[13] + 0.6 * B[18])), half / lean), 0.0, x); if (LYT) { over = max(over, steep0 * smoothstep(-0.12, 0.30, B[15] + 0.25 * B[14]) * smoothstep(min(0.38, half), 0.0, LYA)); } over *= 0.5; a = mix(a, ownC(LYN), over); }
      var lc = layC(LYH, rk); if (LYU.x >= 0.0 && rk < 14u) { let hi = LYU.z - Q < Q - LYU.y; let j = LYU.x + select(-1.0, 1.0, hi); let y = min(LYU.z - Q, Q - LYU.y); if (y < 0.16 && j >= 0.0 && j < LYM) { let x = max(y / lean + 0.5 * rag * smoothstep(0.0, 0.03, y), 0.0); lc = mix(lc, layC(cp(vec3f(LYB.m * 9.0 + LYB.b, j, 50.0)), rk), 0.5 * smoothstep(min(mix(0.030, 0.16, smoothstep(-0.2, 0.3, B[23] + 0.6 * B[13])), 0.5 * (LYU.z - LYU.y) / lean), 0.0, x)); } } a *= lc;
      var dome = 0.0; if (rk == 12u || rk == 9u) { var cc = vec3f(p.x + 0.03 * B[14], LYB.b * 1.11, p.z + 0.03 * B[6]) / 0.30; if (rk == 9u) { cc = pebq(p, B[18], B[20]); } let e = cellsn(cc); if (rk == 12u) { dome = 0.10 * e.x * e.x; } else { let t = tone(e.z); let pb = smoothstep(0.02, 0.14, pebble(e)) * step(tone(e.z * 0.57), 0.90); a = mix(a * (1.0 + 0.5 * f), mix(srgb(vec3f(0.40, 0.375, 0.345)), srgb(vec3f(0.66, 0.60, 0.50)), t) * select(vec3f(1.0), vec3f(0.62, 0.40, 0.30), tone(e.z * 0.7) > 0.82) * (1.0 + 0.3 * f), pb); } }
      if (rk == 15u) { dome = 0.32 * B[23] + 0.10 * B[18]; }
      let lm = lamina(p, LAMT[rk], dome); let la = array<f32, 18>(0.05, 0.22, 0.12, 0.45, 0.22, 0.08, 0.38, 0.05, 0.0, 0.0, 0.35, 0.10, 0.50, 0.06, 0.40, 0.10, 0.0, 0.0)[rk]; a *= 1.0 + mix(0.25, 1.0, FLT) * la * lm.x * (0.7 + 0.6 * sat(0.5 + B[13])); let gg = array<f32, 18>(0.8, 0.6, 1.0, 0.45, 0.5, 0.8, 1.2, 1.0, 0.8, 1.0, 0.9, 0.9, 0.5, 1.2, 0.7, 0.35, 0.8, 0.2)[rk]; a *= 1.0 + gg * (0.42 * f + 0.20 * B[9] + 0.16 * B[10]); if (rk == 11u) { a = mix(a, srgb(vec3f(0.56, 0.52, 0.43)), smoothstep(0.10, 0.30, B[14] + 0.4 * B[6]) * 0.7); }
      let a1 = min(Q - LYB.lo, LYB.hi - Q); let seam = smoothstep(0.022, 0.002, a1 + 0.008 * B[14] + 0.003 * B[8]); a = mix(a, srgb(vec3f(0.40, 0.335, 0.25)), seam * 0.45 * fz * FLT * smoothstep(-0.05, 0.55, B[18] + 0.5 * B[13] + 0.35 * B[23])); var rough = 0.88 - 0.14 * ph;
      if (rk >= 14u) { let z0 = p.y - table(p); let dust = smoothstep(0.55, 0.95, n.y + 0.3 * f); if (rk == 14u) { let e = cellsn((p + 0.004 * vec3f(B[14], B[20], B[6])) / 0.021); let gl = tone(e.z); a *= 0.85 + 0.3 * gl; a = mix(a, srgb(vec3f(0.42, 0.37, 0.30)), smoothstep(0.30, 0.42, lm.x) * 0.55); rough = mix(0.75, 0.16, step(0.86, gl)); a = mix(a, srgb(vec3f(0.50, 0.42, 0.32)), dust * 0.7); return wetten(mat0(max(a, vec3f(0.03)), rough), 0.25 * smoothstep(0.0, 0.3, B[17])); }
        if (rk == 15u) {
          if (h.mat == 5u) { a *= 1.0 + 0.39 * abs(B[10]) + 0.25 * B[9]; }
          let fx = (Q - dome) / 0.019 + 0.6 * B[13]; let fi = floor(fx); let fine = mix(cp(vec3f(fi, 8.0, 1.0)).x, cp(vec3f(fi + 1.0, 8.0, 1.0)).x, smoothstep(0.3, 1.0, fx - fi)) - 0.5; let wide = cp(vec3f(floor((Q - dome) / 0.9 + 0.3 * B[18]), 3.0, 9.0)).x; let k = smoothstep(-0.55, 0.45, lm.x * 1.1 + 0.55 * fine + 0.5 * (wide - 0.35) + 0.22 * B[13] + 0.1 * B[14]); a = mix(srgb(vec3f(0.485, 0.51, 0.535)), a, k) * (1.0 + 0.16 * f); a = mix(a, srgb(vec3f(0.55, 0.49, 0.40)), smoothstep(0.15, 0.40, B[12] + 0.3 * f) * 0.35); a = mix(a, mud * (1.0 + 0.4 * f), dust * 0.6); return wetten(mat0(a, 0.34), sat(0.35 + 1.4 * B[17]) * 0.8); }
        if (rk == 16u) {
          if (h.mat == 5u && h.tag.x < 0.0) {
            let lining = smoothstep(0.68, 0.98, h.lp.y / h.dim.y);
            a *= mix(0.82 + 0.46 * B[8], 1.14, lining);
            return wetten(mat0(a, mix(0.88, 0.42, lining)), 0.1);
          }
          a = mix(a, srgb(vec3f(0.36, 0.27, 0.215)), smoothstep(0.05, 0.45, B[12] + 0.3 * f) * 0.5); a = mix(a, srgb(vec3f(0.36, 0.345, 0.32)), smoothstep(0.25, 0.45, B[13] + 0.3 * B[14]) * 0.35); return wetten(mat0(a, mix(0.62, 0.34, smoothstep(0.0, 0.3, B[3]))), 0.3 * smoothstep(0.0, 0.3, B[17])); }
        return mat0(a, rough); }
      let fl = flint(p, B[14] * 0.9, B[7]); if (fl > 0.0) { let k = smoothstep(0.02, 0.10, fl); a = mix(a, mix(srgb(vec3f(0.44, 0.415, 0.375)), srgb(vec3f(0.27, 0.255, 0.24)) * (1.0 + 0.7 * f + 0.4 * B[5]), smoothstep(0.02, 0.16, fl + 0.10 * B[7])), k); rough = mix(rough, 0.42, smoothstep(0.12, 0.25, fl)); }
      let F = fossil(p, LYB, rich(B[23])); if (F.e > 0.0) { let dk = rk == 3u; let glassy = !dk && fract(F.pr * 7.3) < 0.55; let lo = select(select(a * 0.42, a * 1.12, glassy), a * 0.55, dk); let hi = select(select(min(a * 1.45, vec3f(0.58, 0.54, 0.46)), a * srgb(vec3f(0.68, 0.655, 0.63)), glassy), vec3f(0.44, 0.415, 0.37), dk); let con = select(select(0.80, 0.55, F.pr > 0.36), 0.45, F.pr > 0.84); a = mix(a, mix(lo, hi, F.t), con * smoothstep(0.0, 0.0006, F.e)); if (F.pr < 0.36) { rough = mix(rough, 0.5, 0.6); } }
      let j = joint(p, B[18], B[19], B[20] + 0.8 * B[14], B[21], LYB.m); let jo = sat(1.2 * B[20] + 0.7); if (j.z > 0.70) { a = mix(a, srgb(vec3f(0.79, 0.75, 0.68)), smoothstep(0.0035 + 0.005 * j.y, 0.0022, j.x) * 0.85 * fz); } else { a = mix(a, a * srgb(vec3f(0.80, 0.70, 0.58)), j.y * smoothstep(0.30, 0.0, j.x + 0.25 * B[22]) * smoothstep(0.0, 0.3, B[13]) * 0.5); a = mix(a, a * 0.45, j.y * jo * smoothstep(0.007, 0.0, j.x)); }
      // A resistant roof leaves a broad shadow on the softer bed below.
      // Other contacts can disappear before the next joint. Use the same
      // parting on both sides, including where a new group of beds begins.
      var feed = 1.0;
      if (coastFace(p)) {
        let upper = select(LYB.lo, LYB.hi, LYT);
        let key = cp(vec3f(floor(upper * 64.0), 74.0, 9.0));
        let ledge = sat(0.38 + 5.5 * select(LYB.r - LYN.r, LYN.r - LYB.r, LYT));
        let split = smoothstep(0.012, 0.13, j.x + 0.027 * B[14]);
        let exposedBed = smoothstep(-0.19, 0.32, 0.86 * B[3] + 0.52 * B[13] + key.y - 0.52);
        let span = 0.012 + 0.047 * key.x * key.x + select(0.0, 0.096 * ledge, LYT);
        let gap = a1 + 0.020 * B[14] + 0.008 * B[6];
        let lip = (1.0 - smoothstep(0.002, span, gap)) * exposedBed * split * FLT;
        let fine = (1.0 - smoothstep(0.002, 0.016, abs(Q - LYU.y))) * smoothstep(0.08, 0.48, B[13] + 0.43 * B[6]);
        let fracture = j.y * jo * (1.0 - step(0.7, j.z)) * (1.0 - smoothstep(0.004, 0.024 + 0.066 * key.z, j.x));
        seaSeam_ = max(fracture, max(0.48 * fine, lip * (0.32 + 0.68 * ledge)));
        // The source is the roof of this bed. A small seep dies out
        // before it reaches the floor. Only open cracks feed broad runs.
        let drop = max(LYB.hi - Q, 0.0);
        let spring = cp(vec3f(floor(LYB.hi * 64.0), 31.0, 19.0));
        let supply = smoothstep(0.21, 0.86, spring.x + 0.28 * B[3] + 0.23 * jo);
        feed = supply * (1.0 - smoothstep(0.04, 0.13 + 2.8 * spring.y, drop));
        feed *= smoothstep(-0.18, 0.23, B[15] + 0.31 * B[14] + 0.23 * spring.z - 0.17);
        a *= 1.0 - 0.36 * feed * steep0;
      }
      if (FT.y < 0.45) { let k = smoothstep(0.30, 0.06, FT.y + 0.16 * B[13] + 0.10 * B[14]); let e = cellsn((p + 0.03 * vec3f(B[14], B[20], B[6])) * select(vec3f(16.0, 23.0, 19.0), vec3f(37.0, 45.0, 41.0), B[14] > 0.0)); let fill = smoothstep(-0.05, 0.35, B[13] + 0.5 * B[14]); a = mix(a, mix(mix(a * 0.62, srgb(vec3f(0.66, 0.615, 0.53)), fill), a * (0.68 + 0.5 * tone(e.z)), smoothstep(0.02, 0.09 + 0.10 * tone(e.z * 0.3), e.y)), k * 0.85); a = mix(a, a * srgb(vec3f(0.92, 0.80, 0.68)), k * smoothstep(-0.1, 0.35, B[5]) * 0.7); }
      // what the years laid over it: a grey-brown skin, black manganese, runs of clay water, mud
      let pat = smoothstep(-0.18, 0.30, g + 0.25 * B[13]) * mix(PATI[rk], PATI[LYN.rock], over); a = mix(a, mix(srgb(vec3f(0.47, 0.435, 0.38)), srgb(vec3f(0.56, 0.50, 0.415)), smoothstep(-0.2, 0.25, B[11] + 0.3 * B[4])) * (1.0 + 0.5 * f), pat);
      let mn = smoothstep(0.08, 0.36, 0.5 * B[12] + 0.3 * B[13] + 0.2 * B[14] + 0.1 * B[7]); a = mix(a, srgb(vec3f(0.22, 0.20, 0.18)), mn * 0.50); let steep = 1.0 - abs(ng.y); let run = smoothstep(0.05, 0.40, B[15] + 0.3 * f) * steep * feed; a = mix(a, a * srgb(vec3f(0.80, 0.72, 0.62)), run * 0.8);
      let z = p.y - table(p); let wob = 0.10 * B[16] + 0.03 * B[6]; let up = smoothstep(0.35, 0.85, n.y + 0.4 * f); let coat = smoothstep(1.35, 1.05, z + wob) * smoothstep(-0.3, 0.3, 0.6 * B[5] + 0.4 * B[14] + 0.12); let film = smoothstep(0.22, 0.68, ng.y + 0.35 * f + 0.25 * B[14] - 0.12); var sl = mud * (1.0 + 0.5 * f); if (max(film, up) > 0.02) { let b = bed(p); sl = mix(sl, soil(b.x, g, f), max(film, up)); } a = mix(a, mud * (1.0 + 0.5 * f), sat(coat * 0.8 + c.cav * 0.5)); a = mix(a, sl, max(up * 0.72, film * 0.92)); rough = mix(rough, 0.9, film); a = mix(a, a * 0.62, smoothstep(0.05, 0.0, abs(z + wob - 1.33)) * 0.6 * steep);
      let w = sat(smoothstep(-0.10, 0.30, B[17] + 0.3 * f) * 0.85 + run * 0.6 + 0.3 * coat); return wetten(mat0(max(a, vec3f(0.02)), sat(rough + 0.12 * f)), w * 0.75); }
    case 8u: { let q = 0.5 * B[0] + 0.28 * B[1] + 0.15 * B[2]; let f = B[7]; var a = mix(srgb(vec3f(0.70, 0.63, 0.51)), srgb(vec3f(0.62, 0.49, 0.335)), smoothstep(-0.16, 0.30, q + 0.3 * (id - 0.5))); a = mix(a, srgb(vec3f(0.60, 0.40, 0.235)), smoothstep(0.05, 0.60, B[3] + 0.4 * q) * 0.30); a = mix(a, srgb(vec3f(0.775, 0.75, 0.695)), smoothstep(0.12, 0.42, B[4]) * 0.55); a *= (1.0 + 0.30 * B[5] + 0.24 * B[6] + 0.34 * clamp(B[10] * 1.6, -0.6, 0.6) * smoothstep(0.85, 0.5, abs(ng.y)) + 0.22 * clamp(B[7] * 1.5, -0.5, 0.5)) * (1.0 - 0.38 * smoothstep(-0.05, 0.45, B[9] + 0.5 * B[7]));
      if (h.mat == 6u) { let old = smoothstep(0.42, 0.90, id); a = mix(a, srgb(vec3f(0.545, 0.485, 0.40)) * (1.0 + 0.4 * f + 0.3 * B[1]), old * 0.9); a = mix(a, mud, smoothstep(0.55, 0.95, n.y + 0.2 * f) * 0.35); a *= 1.0 - 0.4 * c.cav; a *= 1.0 - 0.30 * smoothstep(-0.1, 0.35, B[1] + 0.6 * B[7]); return wetten(mat0(a, mix(0.58, 0.82, old)), (1.0 - old) * 0.42 * smoothstep(0.0, 0.35, B[8])); }
      let rim = smoothstep(0.55, 0.98, length(h.lp.xz / h.dim.xz) + 0.35 * f + 0.25 * B[3]) * smoothstep(0.6, 0.9, ng.y); a = mix(a, mud, max(smoothstep(0.80, 0.99, ng.y + 0.2 * f) * smoothstep(-0.25, 0.3, B[9] + 0.15) * 0.7, rim * 0.95) * select(1.0, 0.0, h.mat == 9u)); a *= 1.0 - 0.4 * c.cav; return wetten(mat0(a, 0.44), sat(0.2 + B[9] * 1.6) * 0.8); }
    case 2u: { let f = 0.6 * B[2] + 0.35 * B[3]; var a = mix(mud, srgb(vec3f(0.54, 0.445, 0.325)), smoothstep(-0.22, 0.26, 0.6 * B[0] + 0.35 * B[1])); a *= 1.0 + 0.5 * f + 0.16 * B[4]; a *= (1.0 - 0.5 * c.cav) * (1.0 - 0.80 * CRK); let w = sat(0.15 + 1.7 * B[5] + 0.4 * f); return wetten(blendsoil(mat0(a, 0.82), SB, 0.6 * B[0] + 0.35 * B[1], f), w * 0.85); }
    case 4u: { var a = mix(srgb(vec3f(0.57, 0.485, 0.36)), srgb(vec3f(0.48, 0.40, 0.305)), smoothstep(-0.2, 0.25, 0.6 * B[0] + 0.35 * B[1])); a *= 1.0 + 0.35 * B[2] + 0.2 * B[3]; return wetten(blendsoil(mat0(a, 0.93), SB, 0.6 * B[0] + 0.35 * B[1], B[3]), sat(1.6 * B[4]) * 0.7); }
    case 3u: { let f = 0.6 * B[4] + 0.35 * B[5]; let silt = 1.0 - smoothstep(0.02, 0.16, grain(e)) * step(tone(e.z * 0.77), smoothstep(0.0, 0.30, SD) * 1.05) * step(0.25 + 0.6 * smoothstep(0.05, 0.40, B[1]), tone(e.z * 0.41) + 0.12); var a = mix(srgb(vec3f(0.40, 0.38, 0.35)), srgb(vec3f(0.62, 0.57, 0.48)), tone(e.z)); a = mix(a, srgb(vec3f(0.42, 0.30, 0.20)), step(0.82, tone(e.z * 0.7)) * 0.7); a = mix(a, srgb(vec3f(0.17, 0.16, 0.155)), step(0.90, tone(e.z * 0.37)) * 0.8); a *= 1.0 + 0.5 * f; a = mix(a, srgb(vec3f(0.46, 0.375, 0.265)) * (1.0 + 0.4 * B[6]), silt * 0.85); return wetten(blendsoil(mat0(a, 0.72), SB, B[1], f), sat(0.45 + 1.3 * B[7]) * 0.9); }
    /* which stone it is, and how much of it looks out of the clay, the fine relief has found out just before */
    case 20u: { let f = 0.6 * B[3] + 0.35 * B[4]; let see = fewer(B[0], B[1]); let clay = 1.0 - STN; var a = ownC(hostBed(p, mix(0.5, tone(RID), see))) * mix(0.90, 0.72 + 0.36 * tone(RID * 0.29), see) * (1.0 + 0.6 * f); let low = select(smoothstep(0.35, 0.0, p.y - h.tag.y + 0.2 * B[0]),0.0,h.tag.x >= -3.0 && h.tag.x <= -2.0); var sl = mud * (0.8 + 0.5 * f); let under = smoothstep(0.35, 0.90, muddy(h)); if (max(low, under) > 0.0) { let s = bed(p).x; sl = mix(sl, soil(select(s, select(4.0, 2.0, s < 2.5), under > low), B[1], f), max(low, under)); } /* dust and smears of clay on nearly all of them */ let lies = smoothstep(0.45, 0.93, n.y + 0.10 * B[4]); a = mix(a, sl, max(clay, 0.07 + 0.26 * lies + 0.15 * clamp(1.3 * B[2] + 0.9 * f, -1.0, 1.0))); return wetten(mat0(a * (1.0 - 0.4 * c.cav), 0.9), sat(B[5] * 1.4) * 0.6); }
    case 5u: { let f = 0.6 * B[6] + 0.35 * B[7]; let l = h.lp + o; let parent = hostBed(p, h.tag.y); var a = ownC(parent) * (0.93 + 0.14 * fract(id * 7.3)); a *= 1.0 + 0.30 * B[0] + 0.18 * B[1] + 0.12 * B[2] + 0.18 * B[3] + 0.16 * B[4]; let vd = dot(l, normalize(vec3f(0.8, 0.35, -0.5))); let wv = vd + 0.16 * gn(l * 1.7 + 3.0) + 0.05 * gn(l * 6.0) + 0.012 * B[5]; let vein = abs(wv - floor(wv * 1.3) / 1.3 - 0.3) + 0.006 * smoothstep(0.0, 0.35, gn(l * 2.6 + 9.0)); a = mix(a, srgb(vec3f(0.80, 0.77, 0.70)), smoothstep(0.006, 0.002, vein) * step(0.55, id) * 0.8); a = mix(a, srgb(vec3f(0.60, 0.56, 0.48)), c.edge * 0.3);
      let upper = smoothstep(0.70, 0.98, h.lp.y / h.dim.y);
      if (parent.rock == 5u || parent.rock == 3u || parent.rock == 4u) {
        a *= 1.0 - 0.32 * upper * smoothstep(0.12, 0.72, id + B[2]);
      }
      let round_ = h.tag.x > 0.5; if (round_) { a *= mix(0.45, 0.95, tone(id * 0.77)); if (h.tag.y < -15.0) { /* carried here from everywhere upstream */ let t = tone(id * 0.31); a = mix(a, srgb(vec3f(0.40, 0.32, 0.24)), 0.55 * step(0.84, t)); /* grain, and the beds of the rock it came from */ let u = gn(l * 34.0); let s = gn(vec3f(l.x * 3.0, l.y * 26.0 + 5.0 * l.z, l.z * 3.0) + 13.0); a *= 1.0 + 0.30 * u + 0.34 * s * step(0.4, fract(t * 9.0)) + 0.25 * gn(l * 95.0); a = mix(a, srgb(vec3f(0.20, 0.19, 0.18)), 0.7 * step(t, 0.12)); a = mix(a, mud * (1.0 + 0.4 * f), 0.22 + 0.5 * smoothstep(0.25, -0.75, h.lp.y / h.dim.y + 0.5 * B[1])); } } let silt = smoothstep(0.72, 0.97, n.y + 0.35 * f) * select(0.42, 0.25, round_); a = mix(a, mud * (1.05 + 0.4 * f), sat(silt + c.cav * 0.7)); return wetten(mat0(a, 0.84), sat(B[8] * 1.7 + select(0.05, 0.4, round_)) * 0.8); }
    case 7u: { let e = select(h.lp.y + h.dim.y, 0.0, h.tag.x > 0.5) + 0.006 * B[0]; let b = smoothstep(-0.05, 0.30, gn(vec3f(e * 34.0, id * 30.0, 1.0)) + 0.25 * B[1]) * 0.75 + 0.25 * smoothstep(0.0, 0.3, B[1]); let lower = smoothstep(0.10, 0.0, e); return wetten(mat0(mix(mix(srgb(vec3f(0.80, 0.71, 0.565)), srgb(vec3f(0.585, 0.385, 0.235)), b * 0.7), srgb(vec3f(0.85, 0.775, 0.65)), lower * 0.6) * (1.0 + 0.12 * B[1]), 0.36), 0.35); }
    case 11u: { return mat0(srgb(vec3f(0.42, 0.40, 0.355)) * (0.85 + 0.4 * B[0] + 0.4 * B[1]), 0.95); }
    case 12u: { let k = smoothstep(-0.30, 0.10, 0.6 * B[0] + 0.35 * B[1]); var q = mat0(mix(srgb(vec3f(0.42, 0.41, 0.39)), srgb(vec3f(0.40, 0.215, 0.115)) * (1.0 + 0.6 * B[2]), k), mix(0.45, 0.95, k)); q.metal = 1.0 - k; return q; }
    case 13u: { return mat0(srgb(vec3f(0.80, 0.76, 0.655)) * (1.0 - 0.2 * sat(n.y)), 0.45); }
    case 14u: { var a = mix(srgb(vec3f(0.36, 0.30, 0.235)), srgb(vec3f(0.50, 0.445, 0.365)), sat(0.5 + B[0])); a = mix(a, mud, smoothstep(0.0, 0.5, n.y + B[1]) * 0.6); if (h.tag.x > 8.5) { /* a rail that has stood in the wet for decades: grey, black at its foot and where it rots */ let t = timber(h); a = mix(srgb(vec3f(0.33, 0.29, 0.24)), srgb(vec3f(0.47, 0.43, 0.37)), sat(0.5 + 0.7 * t.x)); a = mix(a, mud, smoothstep(0.3, 0.9, n.y + 0.5 * gn(p * 7.0)) * 0.35); a = mix(a, mud * 0.7, smoothstep(0.05, 0.5, gn(p * 3.1 + 40.0) + 0.5 * gn(p * 17.0)) * 0.6); a = mix(a * vec3f(0.40, 0.34, 0.27), vec3f(0.018, 0.015, 0.012), 0.75 * smoothstep(-0.10, 0.40, gn(p * 2.3 + 9.0) + 0.5 * gn(p * 11.0) + 0.3 * t.x)); a = mix(a, vec3f(0.010, 0.008, 0.007), max(0.9 * t.y, 0.5 * t.z)); } return wetten(mat0(a, 0.85), 0.35); }
    case 17u: { return mat0(vec3f(0.55, 0.58, 0.60), 0.08); }
    case 18u: { return mat0(srgb(vec3f(0.78, 0.76, 0.71)) * (0.85 + 0.25 * id), 0.12); }
    default: { return mat0(vec3f(0.02), 0.9); }
  }
}
// The ground a glacier lies on (till() in caverns_new.rs marks it): it was ground from one grey rock, sharp grit and splinters, dark with wet; here and there a hump of the rock itself, planed, with scratches all one way for a whole country. x: how much of a hump is here, y: its scratches (m)
fn isTill(h: Hit) -> bool { return h.mat == 3u && h.tag.x > 1.5 && h.tag.x < 2.5; }
fn planed(p: vec3f, bare: bool) -> vec2f { let hump = select(smoothstep(0.20, 0.27, gn(vec3f(p.x, 0.0, p.z) * 0.42 + 3.0) + 0.30 * gn(p * 1.9) + 0.10 * gn(p * 9.0)), 1.0, bare); if (hump <= 0.0) { return vec2f(0.0); } let a = 2.4 * gn(vec3f(p.x, 0.0, p.z) / 700.0 + 31.0); let u = p.x * cos(a) + p.z * sin(a); let v = p.z * cos(a) - p.x * sin(a); let fine = 1.0 - smoothstep(0.002, 0.008, FOOT_); return vec2f(hump, hump * (0.0045 * gn(vec3f(u * 0.5, 7.0, v * 9.0)) - fine * 0.0016 * smoothstep(0.12, 0.42, gn(vec3f(u * 1.1, 3.0, v * 75.0))) + fine * 0.0006 * gn(vec3f(u * 2.0, 5.0, v * 210.0)))); }
fn tillTone(m0: Mat, p: vec3f, h: Hit) -> Mat { var m = m0; let stone = h.tag.y < -15.0; let l = lum(m.albedo); var a = mix(m.albedo, vec3f(l), 0.92) * vec3f(0.84, 0.89, 0.92); if (stone) { let id = fract(f32(h.seed % 4001u) * 0.6180339); a = min(a, vec3f(0.22)) * (0.21 + 1.45 * id * id); if (fract(id * 17.0) > 0.95) { a = mix(a, vec3f(0.26, 0.27, 0.27), 0.6); } } else { let k = planed(p, false); a = mix(a * 0.72, vec3f(0.072, 0.080, 0.084) * (1.0 + 0.45 * gn(p * 5.0) + 0.35 * gn(p * 41.0)) * (1.0 - 90.0 * min(k.y, 0.0)), k.x); m.rough = mix(m.rough, 0.45, k.x); }
  m.albedo = a; return wetten(m, 0.42 + 0.40 * smoothstep(-0.25, 0.30, gn(p * 0.8 + 13.0) + 0.3 * gn(p * 4.7))); }
var<private> seaSeam_: f32;
fn scoured(p: vec3f, up: f32) -> Mat {
  let cut = planed(p, true).y * smoothstep(0.12, 0.65, up);
  let a = vec3f(0.069, 0.078, 0.081) * (1.0 + 0.45 * gn(p * 5.0) + 0.35 * gn(p * 41.0)) * (1.0 - 90.0 * min(cut, 0.0));
  return wetten(mat0(a, 0.51), 0.50 + 0.32 * smoothstep(-0.2,0.25,gn(p*3.1)));
}
// A light-fed film dulls the wet polish and etches pores into the
// exposed face. The same rind covers ordinary and volume-grown calcite.
fn scene_calcite(m0: Mat, p: vec3f, n: vec3f) -> Mat {
  var m = m0;
  let sky = skylit(p, n);
  let day = smoothstep(0.00008, 0.0036, sky.x);
  var layer = 1.0;
  //CAST layer = corrosion_.w;
  var bite = vec3f(0.0);
  var skin = 0.0;
  if (day > 0.0) {
    let damp = sat(0.36 + 0.47 * sky.y + 0.39 * m.wet + gn(p * vec3f(8.0, 2.5, 8.0)));
    let cell = p * 122.0;
    let v = fract(cell) - 0.5 - 0.29 * (h33(cell) - 0.5);
    let pit = max(0.0, 1.0 - 8.0 * dot(v, v)) * (1.0 - smoothstep(0.001, 0.006, FOOT_));
    skin = layer * day * sat(0.62 + 0.49 * damp + 0.28 * (h33(cell * 0.3).x - 0.5));
    bite = -v * (3.9 * pit * skin);
    let algae = mix(vec3f(0.085, 0.094, 0.073), vec3f(0.015, 0.029, 0.018), damp);
    m.albedo = mix(m.albedo, algae * (1.0 - 0.53 * pit), 0.94 * skin);
    m.rough = mix(m.rough, 0.83, skin);
    m.wet *= 1.0 - 0.89 * skin;
  }
  //CAST corrosion_ = vec4f(bite - n * dot(n, bite), skin);
  return m;
}
fn daylightSurface(m: u32) -> bool {
  return (m >= 1u && m <= 10u) || m == 19u || m == 20u || m == 21u || (m >= 23u && m <= 27u);
}
// The wet rock shows through the last few centimetres of dirty ice.
fn scene_material(p: vec3f, n: vec3f, ng: vec3f, h0: Hit, c: Ctx) -> Mat {
  seaSeam_ = 0.0;
  let exposedHit = exposed(p, ng.y, h0);
  var h = exposedHit;
  var damp = 0.0; if (fld.cnt.w == 0u && winL_ < 4u && mixI_ > 0.01 && mixI_ < 0.99 && isRock(h0.mat) && h0.mat != 26u && h0.mat != 16u) { let t = mixI_; let k = t + 4.0 * t * (1.0 - t) * (1.5 * gn(p * 0.9 + 5.0) + 0.9 * gn(p * 3.1) + 0.40 * gn(p * 11.0) + 0.15 * gn(p * 45.0)); if (k > 0.5) { if (h.mat != 27u) { h.mat = 27u; h.tag = vec2f(0.0); } } else { if (h.mat == 27u) { h.mat = 1u; h.tag = vec2f(0.0); } damp = smoothstep(0.10, 0.48, k); } }
  if (h.mat == 27u) {
    if (fld.cnt.w != 0u) { mixI_ = 1.0; }
    let high = select(p.y - table(p), h.tag.y, fld.cnt.w != 0u);
    let polish = select(0.0, h.tag.x, fld.cnt.w != 0u);
    if (fld.cnt.w != 0u) {
      let cap = iceCap(p - ng * 0.0015, ng);
      if (cap.w > 0.0002) {
        mixI_ = 0.0;
        return wetten(mat0(cap.rgb * (0.93 + 0.36 * gn(p * 123.0)), 0.42), 0.65);
      }
    }
    var ice = iceDeep(p, ng, high, polish);
    if (fld.cnt.w != 0u && high < 0.14) {
      let depth = clamp(0.075 + 0.12 * gn(p * 3.0) + 0.06 * gn(p * 17.0), 0.015, 0.14);
      let through = 1.0 - smoothstep(0.0, depth, high);
      let base = scoured(p, ng.y);
      iceWindow_ *= 1.0 - through;
      ice.albedo = mix(ice.albedo, base.albedo, through);
      ice.rough = mix(ice.rough, base.rough, through);
      ice.wet = mix(ice.wet, base.wet, through);
    }
    if (ng.y > 0.45 && polish == 1.0) {
      // Long thin silt streaks in shallow depressions and a few trapped pebbles.
      let bend = gn(p * 1.7 + 5.0);
      let strand = gn(vec3f(p.x * 2.0, p.y * 38.0 + 1.7 * bend, p.z * 2.0));
      let silt = smoothstep(0.21, 0.54, strand + 0.5 * bend) * smoothstep(0.45, 0.90, ng.y);
      let chip = cellsn(p * 12.0 + bend * 0.32);
      let grit = smoothstep(0.19, 0.11, chip.x) * step(0.82, chip.z) * smoothstep(0.72, 0.96, ng.y);
      ice.albedo = mix(ice.albedo, vec3f(0.094, 0.083, 0.068), 0.52 * silt);
      ice.albedo = mix(ice.albedo, vec3f(0.046 + 0.08 * chip.z), grit);
      ice.rough = mix(ice.rough, 0.52, max(silt, grit));
    }
    return ice;
  }
  if (fld.cnt.w != 0u) {
    if (h.mat == 1u && h.tag.x < 0.0) {
      mixI_ = 0.0;
      return scoured(p, ng.y);
    }
    if (h.mat == 1u || h.mat == 10u || (h.mat >= 24u && h.mat <= 26u) || isTill(h)) { mixI_ = 0.0; }
  }
  if (h.mat == 5u && h.tag.x == 2.0 && fld.cnt.w != 0u) {
    mixI_ = 0.0;
    let grey = 0.035 + 0.17 * hash3(h.seed, 59u).x;
    return wetten(mat0(vec3f(grey) * (1.0 + 0.47 * gn(p * 27.0) + 0.32 * gn(p * 113.0)), 0.53), 0.73);
  }
  let grey = isTill(h); if (rolled(h)) { h.mat = 5u; } else if (grey) { h.mat = 20u; h.tag = vec2f(0.0, -1e4); h.dim = vec3f(1.0); } var m = stuff(p, n, ng, h, c); if (grey) { m = tillTone(m, p, exposedHit); }
  //CAST if (seaHere()) { m = tide(m, p, n, isRock(h.mat) || h.mat == 20u || h.mat == 5u, h.mat == 4u, h.tag.x == -7.0, seaSeam_); }
  if (damp > 0.0) { m = wetten(m, 0.8 * damp); }
  if (fld.more.w != 0u && daylightSurface(h.mat)) {
    if (h.mat >= 6u && h.mat <= 9u) {
      // The cover pass combines the body and its foot before weathering.
      var pending = false;
      //CAST pending = true; corrosion_.w = 1.0;
      if (!pending) { m = scene_calcite(m, p, ng); }
    }
    else { m = weather(m, p, ng, h.mat); }
  }
  return m;
}
fn stuff(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  if (h.mat == 28u) { var g = mat0(vec3f(0.8), 1.0); let haze = sat(0.41 + 0.55 * gn(p * 0.38) + 0.22 * gn(p * 0.95));
    g.glow = mix(vec3f(0.27, 0.48, 0.73), vec3f(0.76, 0.82, 0.87), haze); return g; }
  // the glass of a lamp: dusty and dead, or burning
  if (h.mat == 31u) { /* dust and dried splashes on it */ var g = mat0(srgb(vec3f(0.36, 0.34, 0.29)) * (0.8 + 0.4 * gn(p * 60.0) + 0.3 * gn(p * 19.0)), 0.42); let gel = u32(h.tag.y + 0.1) / 2u; if (gel > 0u) { g.albedo = array<vec3f, 4>(vec3f(0.20, 0.012, 0.010), vec3f(0.012, 0.10, 0.025), vec3f(0.010, 0.030, 0.17), vec3f(0.24, 0.10, 0.012))[min(gel, 4u) - 1u]; } if (h.tag.x > 0.5) { g.glow = vec3f(9.0, 5.8, 2.9); if (gel > 0u) { g.glow = g.albedo * 50.0; } } return g; }
  // zinc gone dull and white, with rust where it is worn through; and old enamel on sheet iron, chipped
  if (h.mat == 32u) { /* a rod rusts first where it was cut and screwed: at both its ends, and most at its foot (tag.y) */ let rod = h.dim.y > 0.15; let end = select(0.0, smoothstep(0.17, 0.0, h.dim.y - abs(h.lp.y)), rod) + 0.42 * h.tag.y; let a = gn(p * 5.0); let b = gn(p * 31.0); let c = gn(p * 120.0); let n = a + 0.5 * b + 0.25 * c + 0.34 * end; let r = smoothstep(0.26, 0.40, n); let hem = smoothstep(0.08, 0.30, n); let z = 0.5 + 0.5 * gn(p * 46.0);
    var al = mix(vec3f(0.115, 0.117, 0.114), vec3f(0.200, 0.199, 0.188), sat(z + 0.35 * a)); /* white rust of the zinc, in blooms */ al = mix(al, vec3f(0.30, 0.295, 0.275), 0.45 * smoothstep(0.22, 0.50, gn(p * 12.0 + 9.0) + 0.4 * c)); al = mix(al, vec3f(0.115, 0.066, 0.034), 0.55 * hem); /* clay from many hands and one flood */ al = mix(al, vec3f(0.105, 0.072, 0.043), 0.60 * smoothstep(-0.15, 0.45, gn(p * 3.1 + 4.0) + 0.5 * b));
    let rust = mix(vec3f(0.040, 0.019, 0.011), vec3f(0.105, 0.047, 0.020), sat(0.5 + 0.8 * c + 0.4 * b)); var g = mat0(mix(al, rust, r), mix(0.62, 0.96, max(r, 0.6 * hem))); g.metal = 0.20 * (1.0 - hem); return g; }
  if (h.mat == 33u) { let r = smoothstep(0.20, 0.26, gn(p * 17.0) + 0.45 * gn(p * 70.0) + 0.3 * gn(p * 4.0)); let halo = smoothstep(-0.05, 0.24, gn(p * 17.0) + 0.45 * gn(p * 70.0) + 0.3 * gn(p * 4.0)); var c = select(vec3f(0.026, 0.036, 0.027), vec3f(0.018, 0.016, 0.015), h.tag.x > 0.5); c = mix(c * (0.85 + 0.3 * gn(p * 9.0)), vec3f(0.070, 0.038, 0.020), 0.6 * halo); c = mix(c, vec3f(0.085, 0.060, 0.037), 0.45 * smoothstep(-0.2, 0.4, gn(p * 6.0 + 2.0) + 0.5 * gn(p * 33.0))); return mat0(mix(c, vec3f(0.070, 0.034, 0.018), r), mix(0.38, 0.95, r)); }
  // concrete, poured by hand long ago: sand and river gravel show where feet and water took the skin off; mud was carried along it and washed to its edges, water left dark tongues and crusts of lime
  if (h.mat == 30u && deckOf(h) > 0u) { let dk = deckOf(h); let k = deck(p, ng, h, dk); let up = smoothstep(0.5, 0.85, ng.y); let a = gn(p * 0.9); let b = gn(p * 4.3 + 7.0); let f = gn(p * 38.0); let g = gn(p * 170.0); let clay = vec3f(0.086, 0.060, 0.036) * (1.0 + 0.25 * f + 0.2 * b); var al = clay; var ro = 0.82;
    if (dk == 1u && h.tag.x >= 100.0) { let q = plank(p, ng, h); let id = (h.tag.x - 100.0) * 61.0; let t = fract(id * 2.3);
      /* no two boards are of one tree or one age */ al = mix(vec3f(0.044, 0.030, 0.019), mix(vec3f(0.098, 0.070, 0.045), vec3f(0.088, 0.077, 0.063), fract(id * 4.7)), t) * mix(0.62, 1.22, q.ring) * (1.0 + 0.25 * b + 0.14 * g); al = mix(al, vec3f(0.030, 0.018, 0.010), 0.8 * q.knot);
      al = mix(al, vec3f(0.013, 0.010, 0.008) * (1.0 + 0.6 * f), 0.88 * smoothstep(0.25, 0.75, q.rot)); al *= 1.0 - 0.80 * q.split; al = mix(al, vec3f(0.032, 0.014, 0.007) * (1.0 + 0.5 * g), sat(q.nail));
      /* threads of fungus where it is soft and nobody treads, and lime that drips left */ let fun = smoothstep(0.20, 0.46, gn(p * 7.0 + 31.0) + 0.45 * gn(p * 29.0) + 0.30 * g) * smoothstep(0.30, 0.60, q.rot) * (1.0 - q.mud); al = mix(al, vec3f(0.24, 0.215, 0.17), 0.34 * fun);
      /* damp climbs into it in patches that ask nothing of the single board, and mud was carried along on boots */ let damp = smoothstep(-0.12, 0.42, 0.8 * gn(p * 1.15 + 17.0) + 0.55 * b + 0.25 * gn(p * 13.0) + 0.35 * h.tag.y); al *= mix(1.0, 0.36, damp); let boots = up * smoothstep(0.05, 0.45, 0.55 * gn(p * 2.1 + 71.0) + 0.5 * b + 0.30 * f + 0.18 * g); al = mix(al, clay * mix(0.62, 1.0, sat(0.5 + f)), max(q.mud * 0.88, 0.92 * boots)); let wetw = smoothstep(-0.15, 0.35, a + 0.5 * b + 0.8 * h.tag.y - 0.35); ro = mix(0.86, mix(0.40, 0.62, q.ring), wetw) ; al *= mix(1.0, 0.66, wetw); ro = mix(ro, 0.9, fun); return mat0(al * mix(0.6, 1.0, up), ro); }
    if (dk == 1u) { /* grey where feet dried it, black where it rots */ al = mix(vec3f(0.050, 0.036, 0.024), vec3f(0.135, 0.112, 0.084), sat(0.25 + 0.6 * k.z + 0.35 * a + 0.25 * b)) * (1.0 + 0.35 * gn(vec3f(h.lp.x * 2.2 + k.z * 40.0, k.z * 50.0, h.lp.z * 52.0)) + 0.12 * g); let rot = smoothstep(0.05, 0.45, b + 0.7 * a + 0.3 * f - 0.05); al = mix(al, vec3f(0.017, 0.014, 0.011), 0.65 * rot); al *= 1.0 - 0.6 * k.w; ro = mix(0.80, 0.42, rot); }
    else if (dk == 2u) { let r = smoothstep(0.10, 0.42, gn(p * 5.0) + 0.5 * gn(p * 31.0) + 0.3 * b); al = mix(mix(vec3f(0.12), vec3f(0.21, 0.21, 0.20), sat(0.5 + 0.5 * f)), vec3f(0.075, 0.035, 0.017) * (1.0 + 0.5 * f), r); ro = mix(0.50, 0.92, r); }
    else if (dk < 5u) { al = mix(vec3f(0.034, 0.030, 0.025), mix(vec3f(0.060, 0.052, 0.042), vec3f(0.200, 0.172, 0.130), k.z * k.z), k.w) * (1.0 + 0.3 * g); if (dk == 4u) { /* a bank cut with the spade: clay, darker where it is damp, with some of the stones in it */ al = mix(clay * (0.55 + 0.35 * sat(0.5 + a + 0.4 * f)), al, 0.30 * k.w * k.z); } }
    if (dk < 5u) { let mud = up * smoothstep(0.02, 0.50, b + 0.6 * a + 0.35 * f + select(0.0, 0.25, dk > 2u)) * select(0.85, 0.35, dk == 2u); al = mix(al, clay, mud); ro = mix(ro, 0.80, mud); }
    al *= 1.0 - 0.93 * k.y; al *= mix(0.6, 1.0, up); var o = mat0(al, ro); if (dk == 2u) { o.metal = 0.25 * (1.0 - k.y); } return o; }
  if (h.mat == 30u) { let k = conc(p, ng, h); let up = smoothstep(0.5, 0.85, ng.y); let a = gn(p * 0.9); let b = gn(p * 4.3 + 7.0); let f = gn(p * 38.0); let g = gn(p * 170.0); let v = 0.5 + 0.8 * a + 0.5 * b;
    var al = mix(vec3f(0.044, 0.036, 0.026), vec3f(0.096, 0.079, 0.057), sat(v)) * (1.0 + 0.22 * f + 0.30 * g);
    let st = cellsn(p * 62.0 + 0.4 * vec3f(f, g, f)); let gravel = mix(vec3f(0.045, 0.040, 0.034), vec3f(0.190, 0.150, 0.105), st.z * st.z) * (0.75 + 0.5 * tone(st.z * 7.0)); al = mix(al, mix(al * 0.72, gravel, smoothstep(0.04, 0.14, st.y)), k.y);
    al *= 1.0 - 0.72 * k.z; al = mix(al, vec3f(0.22, 0.190, 0.145), 0.26 * smoothstep(0.30, 0.65, gn(p * 2.3 + 50.0) + 0.25 * gn(p * 11.0)) * (1.0 - k.w) * (0.25 + 0.75 * up)); al *= mix(0.56, 1.0, up);
    /* tongues that ran down the sides */ let run = (1.0 - up) * smoothstep(-0.05, 0.45, gn(vec3f(p.x * 9.0, p.y * 0.9, p.z * 9.0)) + 0.3 * b); al *= 1.0 - 0.6 * run;
    /* what lies on it: a film nearly everywhere, thick at the edges and in what is worn deep */ let mud = mix(vec3f(0.078, 0.050, 0.028), vec3f(0.140, 0.096, 0.057), sat(0.5 + 0.7 * b)) * (1.0 + 0.15 * g); al = mix(al, mud, sat(k.w * (0.82 + 0.35 * f)));
    /* boots and floods splashed the sides with it too, most near the ground */ al = mix(al, mud * 0.80, (1.0 - up) * 0.75 * smoothstep(-0.25, 0.45, 0.8 * b + 0.5 * a + 0.35 * f));
    var wet = smoothstep(-0.06, 0.32, gn(vec3f(p.x * 0.8, p.y * 0.3, p.z * 0.8) + 30.0) + 0.30 * b + 0.10 * f); var rough = 0.94;
    if (h.tag.y > 2.5 && h.tag.y < 3.5) { /* the troughs in the steps: rubbed dense and dark, and the damp stands in them */ al *= 0.80; wet = max(wet, 0.45); rough = 0.80; }
    let sl = silt(p, h) + 0.030 * f + 0.014 * g; if (sl > -0.03) { /* the same ground as beside it: single grains, then a film, then all */ SB = bed(p); SD = SB.y; let q = rockOf(u32(SB.x), p, n, vec3f(0.0, 1.0, 0.0), h, c); let on = smoothstep(-0.03, 0.045, sl); al = mix(al, q.albedo, on); rough = mix(rough, q.rough, on); wet = mix(wet, max(q.wet, 0.25 * wet), on); }
    if (h.tag.y > 3.5) { let e = length(h.lp / h.dim); let c = gn(p * 17.0); let k = smoothstep(1.02, 0.25, e + 0.30 * b + 0.34 * c + 0.12 * f);
      if (h.tag.y < 4.5) { /* rust: a brown heart, an orange hem, drawn out into threads where it ran down */ let thread = mix(1.0, smoothstep(-0.35, 0.35, gn(vec3f(p.x * 42.0, p.y * 3.0, p.z * 42.0))), 1.0 - up); al = mix(al, mix(vec3f(0.115, 0.050, 0.018), vec3f(0.050, 0.023, 0.012), smoothstep(0.55, 0.95, k)) * (1.0 + 0.35 * g), 0.72 * k * thread); }
      else { /* lime that splashed out of the cup: thickest in a ring about it, thin beyond, broken */ let ring = mix(0.45, 1.0, smoothstep(0.05, 0.40, e + 0.25 * c)) * k * smoothstep(-0.20, 0.30, c + 0.6 * f + 0.7 * b); al = mix(al, vec3f(0.30, 0.265, 0.205) * (1.0 + 0.25 * f + 0.2 * g), 0.62 * ring); wet = max(wet, 0.75 * k); } }
    return wetten(mat0(al, rough), 0.85 * wet); }
  var m = h.mat; let soot = isSoot(h); if ((isRock(m) && !soot) || m == 21u || loose(m, ng.y, muddy(h))) { m = 1u; } else if (m == 5u && hostRock(p) >= 24u && hostRock(p) <= 26u) { m = 1u; } else if (m == 6u) { m = 8u; } else if (m == 19u || (m >= 2u && m <= 4u && h.tag.x < 0.5)) { SB = bed(p); SD = SB.y; m = u32(SB.x); } else if (m == 20u && muddy(h) > 0.90) { SB = bed(p); m = select(4u, 2u, SB.x < 2.5); SB = vec3f(f32(m), 1.0, f32(m)); SD = 0.3; }
  if (h.mat == 6u && h.tag.x > 0.5) { return wetten(mat0(srgb(vec3f(0.72, 0.655, 0.54)) * (1.0 + 0.5 * gn(p * 40.0)), 0.25), 0.3); }
  var q = mat0(vec3f(0.0), 1.0); var k = 1.0; // a second pass lays calcite over the limestone, or a mark upon it
  if (h.mat == 9u && h.tag.y < 0.5) { k = glaze(p, ng, h); if (k > 0.5) { m = 8u; } } q = rockOf(m, p, n, ng, h, c); if (m == 1u && h.mat >= 24u && h.mat <= 26u) { let film = smoothstep(0.22, 0.68, ng.y + 0.35 * B[6] + 0.25 * B[14] - 0.12); if (film > 0.02) { q.albedo = mix(q.albedo, soil(bed(p).x, B[3], B[7]), film * 0.92); q.rough = mix(q.rough, 0.9, film); } } if (h.mat == 9u && h.tag.y < 0.5 && m == 1u && k > 0.30) { q.albedo *= 1.0 - 0.35 * smoothstep(0.30, 0.5, k); q = wetten(q, smoothstep(0.30, 0.48, k) * 0.7); }
  if (h.mat == 9u && m == 8u && h.tag.x >= 2.0) { q.albedo = mix(q.albedo, vec3f(lum(q.albedo) * 1.25), 0.6); }
  if (h.mat == 9u && h.tag.y > 0.5) { let g = 0.5 + 0.5 * B[6] + 0.4 * B[8]; k = smoothstep(0.15, 0.55, skinK(p, h, B[18], B[14]) + 0.35 * B[14] + 0.2 * B[6]); q.albedo = mix(q.albedo, mix(srgb(vec3f(0.60, 0.565, 0.50)), srgb(vec3f(0.80, 0.785, 0.745)), sat(g)), k * 0.9); q.rough = mix(q.rough, 0.8, k); q.wet *= 1.0 - k; }
  if (h.mat == 19u && m != 3u) { let b = boot(h); q.albedo *= 1.0 - 0.18 * b.x; q.rough *= 1.0 - 0.15 * b.x; return q; }
  if (h.mat == 23u) { let g = great(h, 0.004 * vec2f(B[6], B[7])); if (g.y >= 0.0) { let bone = h.tag.x > 0.2; let k = sat(g.y + 0.35 * B[8] + 0.3 * B[6]); let bare = smoothstep(-0.22, 0.02, B[18] + 0.4 * B[13] + 0.3 * B[14] + 0.10); q.albedo = mix(q.albedo, mix(select(vec3f(0.22, 0.17, 0.115), vec3f(0.075, 0.052, 0.036), bone), select(vec3f(0.50, 0.43, 0.32), vec3f(0.21, 0.145, 0.095), bone), k) * (1.0 + 0.5 * B[7]), select(0.55, 0.72, bone) * bare); q.rough = mix(q.rough, 0.5, 0.5 * bare); } return q; }
  if (h.mat == 5u && h.tag.x < 0.0) {
    let face = breakFace(h);
    let stain = vec3f(0.67,0.52,0.39) + 0.22*B[1];
    let dirt = smoothstep(0.46,1.0,ng.y + 0.18*B[3]);
    q.albedo *= mix(vec3f(1.0),stain,face.y);
    let age = f32((u32(-h.tag.x)>>9u)&15u)/15.0;
    let film = age*smoothstep(-0.16,0.74,ng.y+0.36*B[2]+0.31*B[7]);
    q.albedo *= 0.42 + (0.36-0.28*age)*face.z;
    q.albedo = mix(q.albedo,srgb(vec3f(0.40,0.315,0.225))*(0.96 + 0.35*B[2]),dirt*(0.11 + 0.24*age + 0.24*face.x));
    let lime = smoothstep(0.45,0.92,film+0.28*B[8]);
    q.albedo = mix(q.albedo,vec3f(0.22,0.164,0.103)*(0.9+0.42*B[4]),0.62*lime);
    q.rough = mix(q.rough,0.94,0.55 + face.z*0.30);
    q.wet = max(q.wet*(0.26+0.25*face.y),0.42*lime);
  }
  if (h.mat == 20u && h.tag.x >= -3.0 && h.tag.x <= -2.0) {
    let age = -h.tag.x-2.0;
    let powder = smoothstep(0.18,0.84,age+0.26*B[4]+0.18*B[3]);
    let dust = vec3f(0.097,0.069,0.044)*(1.0+0.45*B[2]);
    let grit = talusChip(vec2f(2.33*p.x+0.61*p.z,2.89*p.z-0.38*p.x));
    let rock = ownC(hostBed(p,h.tag.y));
    let clast = mix(q.albedo,rock*(0.71+0.38*B[1]),smoothstep(0.03,0.135,grit));
    q.albedo = mix(clast*(0.36+0.20*STN),dust,(0.11+0.55*powder)*sat(ng.y+0.2));
    q.rough = 0.9;
    q.wet *= 0.3;
  }
  if (h.mat == 10u) { return wetten(q, 0.7); } if (h.mat == 21u) { return q; }
  if (h.mat == 15u || h.mat == 22u) { let g1 = gn(p * 90.0); let g2 = gn(p * 210.0); if (h.mat == 15u) { let u = h.lp.xy / h.dim.xy; let tri = max(-u.y * 0.9 - 0.45, abs(u.x) * 0.87 + u.y * 0.5 - 0.42); let d = min(abs(tri) - 0.055, length(u) - 0.10) + 0.03 * g2; let v = smoothstep(0.03, -0.02, d) * (0.65 + 0.35 * smoothstep(-0.2, 0.2, g1)); q.albedo = mix(q.albedo, srgb(vec3f(0.60, 0.16, 0.10)), v * 0.8); return q; }
    let w = h.lp.xy + 0.0012 * vec2f(g1, g2); let a1 = min(lineSeg(w, vec2f(-0.11, 0.024), vec2f(0.10, 0.030)), min(lineSeg(w, vec2f(0.10, 0.030), vec2f(0.062, 0.058)), lineSeg(w, vec2f(0.10, 0.030), vec2f(0.066, 0.002)))); let a2 = min(lineSeg(w, vec2f(0.115, -0.030), vec2f(-0.105, -0.022)), min(lineSeg(w, vec2f(-0.105, -0.022), vec2f(-0.060, 0.008)), lineSeg(w, vec2f(-0.105, -0.022), vec2f(-0.066, -0.054)))); let grain = smoothstep(-0.25, 0.25, g2 + 0.5 * g1); let v = max(smoothstep(0.0062, 0.004, a1) * 0.20 * grain + smoothstep(0.045, 0.0, a1) * 0.16, smoothstep(0.0068, 0.0042, a2) * (0.35 + 0.6 * grain)); q.albedo = mix(q.albedo, vec3f(0.74, 0.73, 0.70), v); q.rough = mix(q.rough, 0.95, v); return q; }
  if (h.mat == 16u && !soot) { let u = h.lp / h.dim; let v = smoothstep(1.0, 0.1, length(u) + 0.12 * gn(p * 9.0)) * smoothstep(-1.0, -0.55, u.y); q.albedo *= 1.0 - 0.9 * v; q.rough = mix(q.rough, 0.9, v); return q; }
  return q;
}
// Falling water (caverns_fall.rs finds its way through the rock, fall.rs has the same law of flight and width: Leg::at, girth). par: half width where it leaves, how long it is in the air (s), the way it goes out (yaw), litres a second; color: how fast it leaves, level and down (m/s; less than 0: it leaps up first), and how far it falls before it is in pieces (m).
// Adjacent strips sample the full flight. They overlap at the lip,
// narrow into cords as they accelerate, then lose coherence in flight.
fn fallw(q: Alive, i: u32, n: u32, t: f32) -> Soft {
  let id = f32(q.seed % 4096u);
  let T = max(q.par.y, 0.01);
  let Q = q.par.w;
  let v = vec3f(sin(q.par.z), 0.0, cos(q.par.z));
  let side = vec3f(v.z, 0.0, -v.x);
  let lanes = min(n, u32(1.0 + floor(min(5.0 * sqrt(Q) + 8.0 * q.par.x, 6.0))));
  let lane = i % lanes;
  let count = f32(1u + (n - 1u - lane) / lanes);
  let line = h33(vec3f(f32(lane), id, 2.0));
  let stepT = T / count;
  let u = (f32(i / lanes) + fract(t / stepT + line.x)) / count;
  let tau = u * T;
  let born = t - tau;
  let pulse = sin(17.0 * born + id) + 0.54 * sin(43.0 * born + line.y * 5.0);
  let y = (q.color.y + 4.905 * tau) * tau;
  let down = q.color.y + 9.81 * tau;
  let speed = max(length(vec2f(q.color.x, down)), 0.2);
  let neck = clamp(sqrt(max(length(q.color.xy), 0.2) / speed), 0.30, 1.0);
  // A wave of the lip is carried by one cohort all the way down.
  // Its thinner margins pull into threads first. Neighbouring folds
  // gather and part before surface tension breaks the necks.
  let x = (2.0 * f32(lane) + 1.0) / f32(lanes) - 1.0;
  let fold = 7.1 * born + id + 2.6 * x;
  let gather = sin(fold + 1.3 * sin(2.1 * fold + x));
  let span = q.color.z * (0.91 - 0.43 * abs(x) + 0.14 * pulse + 0.18 * line.y);
  let cord = smoothstep(0.0, min(0.32 * span, 0.51), y);
  let torn = smoothstep(0.56 * span, 1.22 * span, y);
  let g = h33(vec3f(f32(lane), id, floor(t / stepT + line.x) - f32(i / lanes)));
  let width = q.par.x * neck;
  let strip = width / f32(lanes);
  let spread = 0.05 * max(y - q.color.z * 0.6, 0.0) * min(0.5 + 0.5 * sqrt(Q), 1.2);
  let off = width * (x + 0.29 * cord * gather) + cord * (0.012 * pulse + strip * (line.z - 0.5));
  var s: Soft;
  s.p = q.pos + side * (off + torn * spread * (g.x - 0.5))
      + v * (q.color.x * tau + 0.009 * cord * pulse + torn * spread * (g.y - 0.5))
      - vec3f(0.0, y, 0.0);
  let way = normalize(v * q.color.x - vec3f(0.0, down, 0.0) + side * (0.001 + 0.13 * cord * cos(fold)));
  let radius = sqrt(0.001 * Q / (PI * speed * f32(lanes)));
  let thread = min(strip, radius) * (1.0 + 0.26 * pulse);
  let thick = mix(mix(1.36 * strip, thread, cord), 0.0015 + 0.0036 * g.z, torn);
  let size = min(1.61 * stepT * speed, min(tau, T - tau) * speed + 0.011);
  s.a = (side + v * (0.54 * sin(fold + pulse))) * max(thick, 0.001);
  s.b = way * mix(size, min(size, 0.003 + 0.004 * speed), torn);
  let normal = normalize(cross(s.a, way) + 0.00001);
  let face = abs(dot(normal, normalize(EYE - s.p)));
  let flash = 0.34 * pow(1.0 - face, 5.0) + 2.2 * pow(face, 110.0);
  let rupture = torn + cord * (1.0 - torn) * max(0.0, -pulse) * 0.27;
  s.body = vec3f(0.035 + flash + rupture * (0.52 + g.z));
  s.alpha = mix(0.42, 0.67, torn) * (0.89 + 0.11 * pulse);
  s.cover = 0.78;
  s.lift = 0.012 * (1.0 - cord);
  return s;
}
// Water that runs down rock: a skin one hardly sees, with waves that roll down in it faster than itself, and threads that wander. par: the way of this piece, and half the width where it begins; size.y: half the width where it ends; color: the way out of the rock, as long as the water is fast; seed: from bit 12 how far it has come (cm)
fn filmw(q: Alive, i: u32, n: u32, t: f32) -> Soft {
  let id = f32(q.seed % 4096u); var s: Soft; let L = max(length(q.par.xyz), 1e-3); let d = q.par.xyz / L; let sp = max(length(q.color), 0.05); let nn = q.color / sp; let side = normalize(cross(d, nn) + vec3f(1e-5));
  // The distance along the whole run fixes the folds across the joins
  // of the rock contacts. A centre strip opens around each shoulder.
  let lanes = min(n, u32(2.0 + floor((q.par.w + q.size.y) * 14.0)));
  let lane = i % lanes;
  let count = f32(1u + (n - 1u - lane) / lanes);
  let u = (f32(i / lanes) + 0.5) / count;
  let W = mix(q.par.w, q.size.y, u);
  let x = (2.0 * f32(lane) + 1.0) / f32(lanes) - 1.0;
  let far = f32(q.seed >> 12u) * 0.01 + u * L;
  let phase = 8.5 * far + id + 0.38 * sin(2.8 * t + far);
  let fold = 0.22 * sin(phase) + 0.16 * sin(phase * 1.7 + x * 5.0);
  let at = W * (x + fold * (1.0 - x * x));
  let roll = sin(31.0 * (far - t * sp * 1.28) + 3.0 * x + phase);
  let along = normalize(d + side * (W * (1.7 * cos(phase) + 2.2 * cos(phase * 1.7 + x * 5.0))));
  s.p = q.pos + d * u * L + side * at + nn * (0.004 + 0.003 * roll);
  s.a = side * ((0.82 + 0.21 * roll) * W / f32(lanes));
  s.b = along * min(L * 1.55 / count, L * min(u, 1.0 - u) + 0.012);
  let curl = sin(phase + x * 9.0 + 0.7 * roll);
  let normal = normalize(nn + side * (0.49 * curl) + along * (0.34 * roll));
  let face = abs(dot(normal, normalize(EYE - s.p)));
  let flash = 2.1 * pow(face, 96.0) + 0.38 * pow(1.0 - face, 5.0);
  s.body = vec3f(0.033 + flash);
  s.alpha = (0.46 + 0.105 * roll) * (1.0 - 0.45 * abs(x));
  s.cover = 0.78;
  s.lift = 0.016;
  return s;
}
// Where it strikes. par: half width there, how hard (m/s), the way it came, litres a second; color.x: 1 on water, 0 on rock, then color.yz: which way that leans. Drops leap, more and higher the harder it strikes; the moving sheet takes the air driven in under the foot. Only much water from high up makes mist: none after a fall of a metre and a half, however much, all of it after six
fn strikew(q: Alive, i: u32, n: u32, t: f32) -> Soft {
  let id = f32(q.seed % 4096u); let r = h33(vec3f(f32(i), id, 13.0)); let r2 = h33(vec3f(f32(i), id, 14.0)); let k = (f32(i) + 0.5) / f32(n); let wet = q.color.x > 0.5; let W = q.par.x; let sp = q.par.y; let Q = q.par.w; let force = sqrt(Q) * sp; var s: Soft; let a0 = r.x * 6.2832; let e0 = vec3f(cos(a0), 0.0, sin(a0));
  let lean = vec3f(q.color.y, 0.0, q.color.z) * (1.0 - q.color.x); let foot = q.pos + e0 * W * 0.8 * sqrt(r.y);
  // Drops, with a small fraction of mist at powerful impacts.
  if (k < 0.93 || sp < 3.4 || force < 2.2) {
    let up = min(0.35 + 0.33 * sp, 2.6) * (0.35 + 0.65 * r2.x); let P = up / 4.905; let turn = floor(t / P + r.z); let tau = fract(t / P + r.z) * P; let g = h33(vec3f(f32(i), id, 15.0 + turn)); let a = g.x * 6.2832; let out = up * (0.15 + 0.65 * g.y); let e = vec3f(cos(a), 0.0, sin(a)); let vel = e * out + lean * up * 0.8 + vec3f(0.0, up - 9.81 * tau, 0.0); s.p = foot + (e * out + lean * up * 0.8) * tau + vec3f(0.0, up * tau - 4.905 * tau * tau, 0.0); let thin = 0.0012 + 0.0030 * g.z * g.z; s.b = vel * 0.006 + normalize(vel) * thin; s.a = normalize(cross(vel, vec3f(sin(a0), 0.2, cos(a0))) + vec3f(1e-5)) * thin; s.body = vec3f(0.65 + 2.8 * r2.y * r2.y); s.alpha = 0.55 * step(fract(r2.z + turn * 0.381), 0.45 + 0.2 * force); s.cover = 0.4; s.lift = 0.02; return s; }
  let P = 4.0 + 3.0 * r2.x; let f = fract(t / P + r.z); let big = smoothstep(2.2, 9.0, force) * smoothstep(3.4, 8.6, sp) * select(0.44, 1.0, wet); s.p = foot + e0 * (0.15 + 0.9 * f * r2.y) + vec3f(0.0, 0.05 + 0.55 * f * r2.z, 0.0); s.a = vec3f(0.08 + 0.26 * f); s.body = vec3f(0.78); s.alpha = 0.045 * big * smoothstep(0.0, 0.15, f) * smoothstep(1.0, 0.4, f); s.cover = 0.5; return s; }
// day falling through a hole: motes and thin mist in a widening shaft, turning slowly. par: radius above, height, how much wider below
fn shaft(q: Alive, i: u32, n: u32, t: f32) -> Soft { let id = f32(q.seed & 65535u); let r = h33(vec3f(f32(i), id, 3.0)); let r2 = h33(vec3f(f32(i), id, 4.0)); let f = fract(r.y + t * (0.004 + 0.004 * r2.x)); let R = q.par.x * (1.0 + (q.par.z - 1.0) * f); let a = r.x * 6.2832 + 0.02 * t * (r2.y - 0.5); let rr = R * sqrt(r.z); var s: Soft; s.p = q.pos + vec3f(cos(a) * rr + 0.05 * f * q.par.y, -f * q.par.y, sin(a) * rr + 0.05 * f * q.par.y); let sky = skylit(s.p, vec3f(0.0, 1.0, 0.0));
  let edge = smoothstep(0.0, 0.14, sky.x) * (1.0 - smoothstep(0.52, 1.0, rr / R)) * smoothstep(0.0, 0.07, f) * (1.0 - smoothstep(0.75, 1.0, f));
  if (i % 3u == 0u) { s.a = vec3f(0.004 + 0.004 * r2.z); s.glow = q.color * 0.9; s.alpha = 0.55 * edge * (0.5 + 0.5 * sin(t * 0.7 + r.x * 90.0)); s.cover = 0.1; } else { s.a = vec3f(1.1 + 1.5 * r2.z) * (0.7 + 0.8 * f); s.glow = q.color * (0.20 - 0.12 * f); s.alpha = 0.0032 * edge; s.cover = 0.05; } return s; }
// what flies up when someone jumps into water: a crown of fingers that breaks into drops, then the spout from the middle where the hollow falls shut, and a breath of spray. par: when, how hard, a turn
fn crown(q: Alive, i: u32, n: u32, t0: f32) -> Soft { let t = t0 - q.par.x; let F = q.par.y; let id = f32(q.seed); let r = h33(vec3f(f32(i), id, 3.0)); let r2 = h33(vec3f(f32(i), id, 4.0)); let k = f32(i) / f32(n); var s: Soft; s.body = q.color * (0.35 + 1.9 * r2.y * r2.y); s.cover = 0.45; let big = sqrt(F);
  if (k < 0.74) { /* the crown: some twenty fingers, each a string of drops, the first are the fastest */ let m = floor(r.x * 21.0); let g = h33(vec3f(m, id, 7.0)); let a = (m + 0.5 + (g.x - 0.5) * 0.9 + (r2.x - 0.5) * 0.55) / 21.0 * 6.2832 + q.par.z; let f = r.y; let start = 0.02 + 0.13 * f; let tau = t - start; let up = big * (1.5 + 2.1 * g.y) * (1.0 - 0.62 * f) * (0.85 + 0.3 * r2.z); let away = big * (0.75 + 0.9 * g.z) * (0.75 + 0.5 * r.z); let R0 = 0.20 + 0.16 * F * sqrt(start * 6.0); let e = vec3f(cos(a), 0.0, sin(a)); s.p = q.pos + e * (R0 + away * tau) + vec3f(0.0, up * tau - 4.9 * tau * tau, 0.0); let v = e * away + vec3f(0.0, up - 9.8 * tau, 0.0); let thin = 0.0026 + 0.0120 * pow(r2.y, 3.0); s.a = normalize(cross(v, vec3f(e.z, 0.0, -e.x) + 0.01)) * thin; s.b = v * (0.007 + 0.010 * r2.x) + normalize(v) * thin; s.alpha = 0.62 * step(0.0, tau) * smoothstep(-0.02, 0.01, s.p.y - q.pos.y); }
  else if (k < 0.90) { /* the spout */ let start = 0.30 + 0.05 * F + 0.10 * r.y; let tau = t - start; let up = big * (2.9 - 2.2 * r.y) * (0.75 + 0.4 * r2.z); let a = r.x * 6.2832; let away = 0.10 + 0.25 * r.z * r.z; s.p = q.pos + vec3f(cos(a), 0.0, sin(a)) * ((0.02 + 0.10 * sqrt(r2.x)) * (0.35 + 0.65 * r.y) + away * tau) + vec3f(0.0, up * tau - 4.9 * tau * tau, 0.0); let v = vec3f(cos(a) * away, up - 9.8 * tau, sin(a) * away); let w = r2.x * 12.566; s.a = normalize(cross(v, vec3f(sin(w), 0.03, -cos(w)))) * (0.003 + 0.012 * r2.y * r2.y); s.b = v * 0.014 + normalize(v) * 0.004; s.alpha = 0.60 * step(0.0, tau) * smoothstep(-0.02, 0.01, s.p.y - q.pos.y); }
  else { /* spray */ let a = r.x * 6.2832; let f = 1.0 - exp(-t * 3.0); s.p = q.pos + vec3f(cos(a), 0.0, sin(a)) * (0.25 + big * 0.8 * r.y * f) + vec3f(0.0, big * (0.10 + 0.75 * r.z) * f - 0.18 * t * t, 0.0); s.a = vec3f(0.07 + 0.22 * f); s.body = q.color; s.alpha = 0.0020 * smoothstep(0.0, 0.08, t) * smoothstep(1.6, 0.3, t) * min(F, 1.0); }
  if (dot(s.b, s.b) < 1e-9) { s.b = vec3f(0.0); } return s; }
// a drop from the roof (caverns_drops.rs; the law of its time is plan.rs, Drip). It swells at the tip, lets go, falls as a short streak, and bursts where it lands. par: seconds from drop to drop, phase, how far it falls, how large. color.x: what it lands on
fn dropw(q: Alive, i: u32, n: u32, t: f32) -> Soft {
  var s: Soft; s.cover = 0.35; s.alpha = 0.0; s.p = q.pos; s.a = vec3f(0.001); s.body = vec3f(2.2, 2.3, 2.3); /* the tip is under water now */ if (q.color.x > 4.5) { return s; } let P = q.par.x; let turn = floor(t / P - q.par.y); let since = fract(t / P - q.par.y) * P; let R = 0.0026 * q.par.w; let H = q.par.z; let T = sqrt(H / 4.905); let id = f32(q.seed);
  if (i == 0u) { /* what gathers at the tip: slow at first sight, and it draws a neck just before it goes */ let g = pow(clamp((since - 0.05 * P) / (0.95 * P), 0.0, 1.0), 0.3333); let neck = smoothstep(0.97, 1.0, since / P); let r = R * max(g, 0.25); s.p = q.pos - vec3f(0.0, r * (0.6 + 1.1 * neck), 0.0); s.a = vec3f(r, 0.0, 0.0); s.b = vec3f(0.0, r * (1.0 + 0.9 * neck), 0.0); s.a = vec3f(r * 1.2); s.b = vec3f(0.0); s.alpha = 0.55 * g; return s; }
  if (i <= 2u) { /* in the air: as long as it flies while one looks */ if (since > T) { return s; } let y = 4.905 * since * since; let len = max(9.81 * since * 0.007, R); s.p = q.pos - vec3f(0.0, y + R, 0.0); let to = normalize(cross(vec3f(0.0, 1.0, 0.0), s.p - EYE + vec3f(1e-4, 0.0, 0.0))); s.a = to * R * select(1.15, 0.5, i == 2u); s.b = vec3f(0.0, -len * select(1.0, 0.7, i == 2u), 0.0); s.body *= select(1.0, 1.8, i == 2u); s.alpha = 0.8 * min(1.0, 2.0 * R / len + 0.25); return s; }
  /* the burst. On sand there is hardly one; on hard ground it flies flat, out of water it rises */ let u = since - T; if (u < 0.0 || q.color.x > 3.5) { return s; } let w = h33(vec3f(f32(i), id, turn)); let wet = q.color.x > 1.5; let v0 = min(sqrt(H), 2.2); let up = v0 * select(0.35 + 0.35 * w.y, 0.55 + 0.45 * w.y, wet); let life = up / 4.905; if (u > life) { return s; } let a = (f32(i) + w.x) * 1.0472; let out = v0 * select(0.55, 0.22, wet) * (0.5 + w.z);
  s.p = q.pos + vec3f(cos(a) * out * u, -H + 0.004 + up * u - 4.905 * u * u, sin(a) * out * u); s.a = vec3f(R * (0.22 + 0.25 * w.z)); s.alpha = 0.55; return s; }
fn scene_alive(q: Alive, i: u32, n: u32, t: f32) -> Soft { if (q.kind == 3u) { return dropw(q, i, n, t); } if (q.kind == 2u) { return crown(q, i, n, t); } if (q.kind == 1u) { return shaft(q, i, n, t); } if (q.kind == 5u) { return filmw(q, i, n, t); } if (q.kind == 4u) { return strikew(q, i, n, t); } if (q.kind != 0u) { var s: Soft; return s; } return fallw(q, i, n, t); }
// The older, outer fronds lose their colour and collapse first. The younger
// ones unfurl toward the sky. Each segment and pair share one curved stem.
var<private> LEAF: bool;
fn scene_leaf(q: Alive, i: u32, n: u32, time: f32) -> Leaf {
  LEAF = true;
  let up = vec3f(0.0, 1.0, 0.0);
  let id = vec2f(f32(q.seed & 65535u), f32(q.seed >> 16u));
  let rnd = h33(vec3f(id, f32(i) + 80.0));
  var s: Leaf;
  if (q.kind == 5u || q.kind == 6u) {
    let dz = vec3f(sin(q.par.z), 0.0, cos(q.par.z));
    let N = dz * sqrt(max(0.0, 1.0 - q.par.y * q.par.y)) + up * q.par.y;
    let X = cross(up, dz);
    let Z = cross(N, X);
    let a = rnd.x * 6.2832;
    let radial = X * cos(a) + Z * sin(a);
    let scale = q.par.x;
    let stub = q.kind == 5u && i < 22u;
    let j = i - select(0u, 22u, q.kind == 5u && !stub);
    let d = sqrt(rnd.y);
    let mound = sqrt(1.0 - rnd.y);
    let axis = normalize(N + radial * (0.26 + 0.54 * d));
    s.n = axis;
    s.rough = 0.88;
    if (stub) {
      // Old stipe bases shelter the bud. Spent roots radiate into the seam.
      let root = i < 6u;
      s.b = select(axis * (0.010 + 0.022 * rnd.z), radial * scale * 0.85 - N * 0.033, root);
      s.a = cross(N, radial) * select(0.0068, 0.0024, root);
      s.p = q.pos + radial * 0.014 * d + s.b + N * select(-0.013, 0.019, root);
      s.shape = select(6u, 4u, root);
      s.alb = vec3f(0.10, 0.040, 0.012) * (0.24 + rnd.y);
    } else {
      let height = (0.012 + 0.40 * scale) * mound * (0.79 + 0.37 * rnd.z);
      let foot = q.pos + radial * scale * d * (0.91 + 0.23 * rnd.z);
      s.b = axis * (0.006 + 0.5 * height);
      s.a = X * (0.0023 + 0.0019 * rnd.z);
      s.p = foot + s.b - N * 0.009;
      s.alb = q.color * (0.57 + 0.73 * rnd.z);
      s.shape = 5u;
      if (j < 11u) {
        s.p = q.pos + (radial * d * 0.64 + N * mound * 0.25) * scale;
        s.a = cross(N, radial) * scale * 0.40;
        s.b = (radial - N * 0.37) * scale * 0.54;
        s.alb *= 0.28;
        s.shape = 6u;
      }
    }
    return s;
  }
  if (q.kind == 4u) {
    let j = i % 3u;
    let f = h33(vec3f(id, f32(j)));
    let t = (f32(i / 3u) + 0.5) / 8.0;
    let axis = vec3f(q.par.y, 0.0, q.par.z);
    let side = cross(axis, up);
    let d = axis * (0.15 + 0.33 * f.x) + side * (f.z - 0.5);
    let l = q.par.x * (0.5 + 0.6 * f.y);
    s.p = q.pos + l * (d * t * (1.5 - t) - up * t) + 0.018 * side * sin(10.0 * t + f.y);
    s.b = (l * (d * (1.5 - 2.0 * t) - up) + 0.18 * side * cos(10.0 * t + f.y)) * 0.070;
    s.a = side * (0.018 - 0.016 * t);
    s.n = axis;
    s.alb = q.color * (0.70 + 0.46 * rnd.x);
    s.rough = 0.85;
    s.shape = 4u;
    return s;
  }
  if (q.kind == 1u) {
    let N = vec3f(q.par.y, sqrt(max(0.01, 1.0 - dot(q.par.yz, q.par.yz))), q.par.z);
    let x = normalize(cross(N, vec3f(0.0, 0.0, 1.0)));
    let z = cross(x, N);
    let wind = h33(vec3f(id, 9.0));
    let a = wind.x * 6.2832;
    let axis = x * cos(a) + z * sin(a);
    let across = cross(axis, N);
    let size = q.par.x;
    if (i < 4u) {
      // The buried ends and exposed elbow share their junctions.
      let length = size * (0.12 + 0.19 * wind.z);
      let knee = axis * length * 0.26 + across * (wind.y - 0.5) * 0.074;
      let heel = -axis * length * 0.37 - N * 0.013;
      let start = select(heel, knee, i >= 2u);
      var end = knee;
      if (i == 0u) { end = -axis * length - across * 0.035 - N * 0.064; }
      if (i == 2u) { end = axis * length - N * 0.052; }
      if (i == 3u) { end += (axis - across * 0.83) * length * 0.38 - N * 0.021; }
      s.b = (end - start) * 0.53;
      s.shape = 8u;
      s.a = normalize(cross(N, s.b)) * (0.0047 - f32(i) * 0.00092) * size;
      s.p = q.pos + (start + end) * 0.5 - N * 0.003;
      s.alb = q.color * (0.22 + 0.33 * wind.y);
      s.n = N;
    } else {
      // All twelve panels share one seed, centre and frame.
      let leaf = f32((i - 4u) / 12u);
      let r = h33(vec3f(id, leaf + 93.0));
      let loc = h33(vec3f(id, leaf + 46.0)) - 0.5;
      let angle = a + 5.0 * r.x;
      let dir = x * cos(angle) + z * sin(angle);
      let l = (0.048 + 0.036 * r.y) * sqrt(size);
      s.p = q.pos + (axis * (0.118 * leaf - 0.055) + across * loc.z * 0.15) * size - N * (0.009 + 0.004 * loc.y);
      s.b = dir * l;
      s.shape = 7u;
      s.a = cross(N, dir) * l * (0.35 + 0.27 * r.z);
      s.n = N;
      s.alb = mix(q.color * 0.25, vec3f(0.098, 0.035, 0.008), r.z * r.z);
    }
    s.rough = 0.87;
    return s;
  }
  let F = u32(q.par.y);
  let f = i % F;
  let k = i / F;
  let pairs = (n / F - 12u) / 2u;
  let r = h33(vec3f(id, f32(f)));
  let bend = h33(vec3f(id, f32(f) + 20.0));
  let age = (f32(f) + r.z) / f32(F);
  let wood = q.kind == 0u;
  let isRound = q.kind == 3u;
  let dead = !isRound && f32(f + 1u) >= 0.92 * f32(F) && (wood || r.z > 0.46);
  let young = wood && f == 0u && bend.x > 0.47;
  let a = f32(f) * 2.39996 + 6.2832 * h33(vec3f(id, 40.0)).x + 0.66 * r.x;
  let wall = vec3f(sin(q.par.z), 0.0, cos(q.par.z));
  let along = cross(wall, up);
  var lift = up;
  var out = vec3f(cos(a), 0.0, sin(a));
  var arc = 1.37 + 1.17 * age + 0.57 * (bend.x - 0.5);
  var start = 0.02 + 0.31 * age + 0.2 * (bend.z - 0.5);
  var L = clamp(q.par.x * (0.75 + 0.47 * r.y), min(0.30, q.par.x), 0.70);
  if (dead) { start = 1.04; arc = 1.01; L *= 0.84; }
  if (young) { arc = 0.48; L *= 0.73; }
  if (!wood) {
    out = normalize(wall + along * sin(a) * 1.9);
    start = 0.61 + age * 0.96;
    arc = 1.42 + 0.76 * bend.x;
    L = clamp(q.par.x * (0.66 + 0.51 * r.y), 0.20, 0.50);
    if (dead) { start = 1.63; arc = 1.84; L *= 0.87; }
    if (isRound) {
      lift = wall;
      out = normalize(along * sin(a) + up * (cos(a) - 0.30));
      start = 0.90 + 0.40 * age;
      arc = 0.68 + 0.29 * bend.x;
      L = q.par.x * (0.70 + 0.32 * r.y);
    }
  }
  let side = cross(out, lift);
  let stem = k < 12u;
  let sd = select(-1.0, 1.0, k % 2u == 1u);
  let t0 = (floor((f32(k) - 12.0) * 0.5) + 0.40 + sd * (0.08 + 0.14 * r.x) + 0.14 * (rnd.z - 0.5)) / f32(pairs);
  let t = clamp(t0, 0.0, 1.0);
  let barePart = select(0.16, 0.24, wood);
  let u = select(barePart + (1.0 - barePart) * (1.18 * t - 0.18 * t * t), (f32(k) + 0.5) / 12.0, stem);
  let turn = start + u * arc;
  let sweep = 0.27 * (bend.z - 0.5);
  let pos = q.pos + L * ((lift * (sin(turn) - sin(start)) + out * (cos(start) - cos(turn))) / arc + side * sweep * u * u);
  let tangent = lift * cos(turn) + out * sin(turn) + side * (2.0 * sweep * u);
  let dir = normalize(tangent);
  let face = normalize(cross(side, dir));
  let twist = select((bend.y - 0.5) * (0.36 + 1.4 * u) + (r.x - 0.5) * u,
      0.63 * dot(side, wall) + (bend.y - 0.5) * 0.58, q.kind == 2u);
  let rank = normalize(cross(dir, face) + face * twist);
  let normal = normalize(cross(rank, dir));
  let tint = q.color * (0.66 + 0.51 * r.x + 0.29 * u);
  if (stem) {
    s.p = pos;
    s.b = tangent * (L * 0.044);
    s.a = rank * mix(select(0.0019, 0.00046, isRound), 0.00024, u);
    s.alb = mix(vec3f(0.061, 0.026, 0.009), tint * 1.32, smoothstep(0.06, 0.35, u));
    if (isRound) { s.alb = vec3f(0.009, 0.005, 0.003); }
    if (young && k >= 9u) {
      let angle = (f32(k) - 8.5) * 1.46;
      let tip = start + 0.75 * arc;
      let base = q.pos + L * ((lift * (sin(tip) - sin(start)) + out * (cos(start) - cos(tip))) / arc + side * sweep * 0.5625);
      s.p = base + 0.045 * L * (lift * sin(angle) + out * (1.0 - cos(angle)));
      s.b = (lift * cos(angle) + out * sin(angle)) * (0.037 * L);
      s.a = rank * 0.005;
    }
    s.shape = 4u;
  } else {
    let lance = (1.04 + 0.09 * sin(5.6 * t + 0.42)) * (1.0 - pow(t, 2.1));
    let outline = select(1.0 - 0.95 * pow(t, 1.55), lance, wood);
    let spread = select(0.155 * L, clamp(0.18 * L, min(0.061, 0.21 * L), 0.094), wood);
    var len = spread * max(0.048, outline) * (0.89 + 0.20 * rnd.x);
    var width = (select(0.64, 0.77, wood) - 0.24 * t) * L * (1.0 - barePart) / f32(pairs) * (0.87 + 0.22 * rnd.y);
    if (isRound) {
      len = mix(0.0031, 0.006, r.x) * (1.0 - 0.51 * t * t);
      width = min(len * 0.50, L * 0.40 / f32(pairs));
    }
    if (young) { len *= 0.24 * (1.0 - smoothstep(0.25, 0.68, t)); width *= 0.65; }
    let tilt = 0.12 + 0.28 * t + 0.40 * t * t + (rnd.y - 0.5) * 0.17;
    let cup = (rnd.z - 0.5) * 0.43 + 0.32 * (1.0 - u);
    s.b = normalize(rank * sd + dir * tilt + normal * cup - up * (0.07 + 0.19 * rnd.x)) * (0.5 * len);
    s.a = normalize(dir + normal * (rnd.z - 0.5) * 0.57) * width;
    s.p = pos + s.b * 0.98;
    s.alb = tint * (0.78 + 0.34 * rnd.y) * select(vec3f(1.13, 1.08, 0.84), vec3f(0.49, 0.60, 0.53), wood);
    s.shape = select(q.kind, 1u, wood);
  }
  let fading = smoothstep(0.49, 0.89, age) * smoothstep(0.04, 0.84, u + 0.22 * rnd.x);
  s.alb = mix(s.alb, vec3f(0.066, 0.047, 0.009), fading * 0.77);
  if (young) { s.alb *= vec3f(1.77, 1.41, 0.98); }
  if (dead) { s.alb = vec3f(0.076, 0.036, 0.013) * (0.38 + 0.67 * rnd.x); }
  s.n = select(normalize(cross(s.b, s.a) * sd + 0.001 * normal), normal, stem);
  s.rough = 0.48 + 0.27 * age;
  s.thru = select(select(0.36, 0.59, q.kind == 2u), 0.09, dead || stem);
  return s;
}
fn scene_lit(p: vec3f, n: vec3f, t: f32) -> vec3f {
  // The spot carries the shadow of the centre of the opening. The sky
  // around it is extended. Evaluate that part with the resolved normal,
  // since a splat's mean irradiance loses the relief at grazing incidence.
  if (fld.more.w == 0u) { return vec3f(0.0); }
  if (!LEAF) {
    let day = skylit(p, n);
    return vec3f(5.1, 6.3, 7.6) * day.x * (1.0 + 2.6 * smoothstep(0.025, 0.24, day.x));
  }
  let back = n.y < 0.0;
  let sky = skylit(p, select(n, -n, back));
  return select(vec3f(4.2, 5.4, 7.0), vec3f(7.2, 7.3, 3.7), back) * sky.x;
}
// How far the broad relief may set a surface back outside the box of its solid
const REACH_: f32 = 0.02;
