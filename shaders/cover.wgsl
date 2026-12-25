// Coverings: stone, ice, lava or mud over whole walls. src/covers.rs works each out once, as a square of some four metres; here it is only read, through many random windows, so that nothing is seen twice.
// map() notes which coverings are at a place and how strongly; the thickness comes in where the broad relief of the rock does, so that bodies stand on it.
struct CovHead { ready: f32, cell: f32, lo: f32, hi: f32, slope: f32, sign: f32, grain: f32, top: f32, rank: array<vec4f, 4> }
@group(0) @binding(14) var covT: texture_2d_array<f32>; // thickness (m), clearness
@group(0) @binding(15) var covC: texture_2d_array<f32>; // colour, wetness
@group(0) @binding(16) var covS: sampler;
@group(0) @binding(17) var<uniform> covH: array<CovHead, 14>;
const COVMOST = 0.36; // nothing stands out or goes in farther (covers::MOST, and some room)
// what the last map() met: up to three coverings and how strong each is here; the solid that is the wall, the one it melts into and by how much; then how much of the rock's own face is hidden, and how high the grain of the covering is
var<private> covN_: i32 = 0; var<private> covK_: array<u32, 3>; var<private> covF_: array<f32, 3>; var<private> covW_: i32 = -1; var<private> covO_: i32 = -1; var<private> covB_: f32 = 0.0; var<private> covA_: f32 = 0.0; var<private> covG_: f32 = 0.0;
// the way out of the wall, kept as long as the questions stay near one place: it only decides from which side the squares are laid on
var<private> covQ_: vec3f = vec3f(1e9); var<private> covD_: vec3f;
fn coverNote(x: f32, share: f32) { let k = u32(x) - 10u; let f = fract(x) * share; if (k >= 14u || f <= 0.0) { return; } if (covH[k].ready < 0.5) { return; } for (var i = 0; i < covN_; i++) { if (covK_[i] == k) { covF_[i] = max(covF_[i], f); return; } } if (covN_ < 3) { covK_[covN_] = k; covF_[covN_] = f; covN_++; } }
// a coat over part of the rock; e: distance to its own shape. It thins out over the outer third
fn coverCoat(k: u32, e: f32) { let s = prims[k].size; coverNote(prims[k].par.y, smoothstep(0.0, 0.36 * min(s.x, min(s.y, s.z)), -e)); }
// solid k with distance e is about to be joined to d: which one is the wall here? What was painted on the rock does not lie on the floor that is filled in later
fn coverOn(k: u32, d: f32, e: f32) { let op = prims[k].op; if (op > 1u || prims[k].kind == 19u) { return; } let o = select(d, -d, op == 1u) - e; let a = 0.5 * max(prims[k].blend - abs(o), 0.0) / max(prims[k].blend, 1e-6); if (o > 0.0) { covO_ = covW_; covW_ = i32(k); covB_ = a; if (prims[k].layer >= 4u) { covN_ = 0; } } else if (a > covB_) { covO_ = i32(k); covB_ = a; } }
fn coverOut(p: vec3f, near: f32) -> vec3f { let o = p - covQ_; let r = max(0.06, 0.5 * near); if (dot(o, o) < r * r) { return covD_; }
  var g = vec3f(1e-9); let two = covO_ >= 0 && covB_ > 0.02; for (var i = 0; i < select(4, 8, two); i++) { let k = u32(select(covW_, covO_, i > 3)); let t = tet(i & 3); g += t * sdWall(prims[k], p + t * 0.05) * select(1.0, -1.0, prims[k].op == 1u) * select(1.0 - covB_, covB_, i > 3); } covQ_ = p; covD_ = normalize(g); return covD_; }
fn covDie(v: vec2i, k: u32) -> vec3f { return vec3f(pcg3(vec3u(bitcast<vec2u>(v), k * 7919u + 13u)) >> vec3u(8u)) / 16777216.0; }
struct Cov { r: f32, t: f32, clear: f32, c: vec4f } // height from 0 (lowest) to 1, thickness in metres, clearness, colour and wetness
// One covering at p. Three sides of the world to lay it from, weighed by the way out; on each a net of triangles, each corner of which reads through its own window. Between them the higher one wins, in a narrow band, so that edges stay crisp. Down stays down
fn coverRead(k: u32, p: vec3f, n: vec3f, look: bool) -> Cov {
  let cell = covH[k].cell; let L = cell * 1024.0; let size = L * 0.30; let lod = clamp(log2(max(FOOT_, 1e-4) / cell), 0.0, 7.0); let wide = max(covH[k].hi - covH[k].lo, 1e-4); let a = abs(n); let top = max(a.x, max(a.y, a.z)); let side = max(a - 0.72 * top, vec3f(0.0)); var s: array<f32, 9>; var uv: array<vec2f, 9>; var g: array<vec3f, 9>; var most = 0.0; var m = 0;
  for (var j = 0; j < 3; j++) { if (side[j] <= 0.0) { continue; } let q = select(select(p.zy, p.xz, j == 1), p.xy, j == 2); let x = q / size; let y = vec2f(x.x - x.y * 0.57735027, x.y * 1.15470054); let b = floor(y); let f = y - b; let up = f.x + f.y > 1.0; let w = select(vec3f(1.0 - f.x - f.y, f.x, f.y), vec3f(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x), up);
    for (var i = 0; i < 3; i++) { if (w[i] < 0.004) { continue; } let c = b + select(select(vec2f(0.0), vec2f(1.0, 0.0), i == 1), vec2f(0.0, 1.0), i == 2); let v = select(c, b + select(select(vec2f(1.0), vec2f(1.0, 0.0), i == 1), vec2f(0.0, 1.0), i == 2), up); let at = vec2f(v.x + 0.5 * v.y, v.y * 0.8660254) * size; let h = covDie(vec2i(v), k * 3u + u32(j)); let o = (q - at) * vec2f(select(1.0, -1.0, h.z > 0.5), 1.0); let u = (o + size + h.xy * (L - 2.0 * size)) / L;
      let t = coverTap(u, k, lod); let r = clamp(select(covH[k].hi - t.x, t.x - covH[k].lo, covH[k].sign > 0.0) / wide, 0.0, 1.0); s[m] = w[i] * side[j] * (0.30 + r); uv[m] = u; g[m] = vec3f(r, t); most = max(most, s[m]); m++; } }
  var o = Cov(0.0, 0.0, 0.0, vec4f(0.0)); var all = 1e-9; for (var i = 0; i < m; i++) { let w = max(s[i] - 0.72 * most, 0.0); if (w <= 0.0) { continue; } all += w; o.r += g[i].x * w; o.t += g[i].y * w; o.clear += g[i].z * w; if (look) { o.c += w * textureSampleLevel(covC, covS, uv[i], k, lod); } } return Cov(o.r / all, o.t / all, o.clear / all, o.c / all); }
// near the eye a cell is larger than a pixel: there the heights are read as a smooth curve through the cells (four readings), or each cell would show as a little roof in low light
fn coverTap(u: vec2f, k: u32, lod: f32) -> vec2f { if (lod > 0.3) { return textureSampleLevel(covT, covS, u, k, lod).xy; }
  let x = u * 1024.0 - 0.5; let i = floor(x); let f = x - i; let w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0; let w3 = f * f * f / 6.0; let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0; let g0 = w0 + w1; let g1 = 1.0 - g0; let a = (i - 0.5 + w1 / g0) / 1024.0; let b = (i + 1.5 + w3 / g1) / 1024.0;
  return (textureSampleLevel(covT, covS, a, k, 0.0).xy * g0.x + textureSampleLevel(covT, covS, vec2f(b.x, a.y), k, 0.0).xy * g1.x) * g0.y + (textureSampleLevel(covT, covS, vec2f(a.x, b.y), k, 0.0).xy * g0.x + textureSampleLevel(covT, covS, b, k, 0.0).xy * g1.x) * g1.y; }
// How much of a covering stands at strength f (0: bare rock, 1: all of it), and how thick: only what is higher than so much of the square, and that lower, as if the rest had never grown
fn coverStands(k: u32, c: Cov, f: f32) -> vec2f { let x = clamp(1.0 - f / 0.95, 0.0, 1.0) * 15.0; let i = u32(min(x, 14.0)); let cut = mix(covH[k].rank[i >> 2u][i & 3u], covH[k].rank[(i + 1u) >> 2u][(i + 1u) & 3u], x - f32(i)); let full = smoothstep(0.80, 0.95, f); let a = max(sat((c.r - cut) / (0.30 * c.r + 0.02)), full);
  let low = 0.8 * (1.0 - full) * select(min(mix(covH[k].hi, covH[k].lo, cut), 0.0), max(mix(covH[k].lo, covH[k].hi, cut), 0.0), covH[k].sign > 0.0); return vec2f(a, a * select(c.t - low, select(min(c.t - low, 0.0), max(c.t - low, 0.0), covH[k].sign > 0.0), low != 0.0)); }
// what is added to the distance d + rock; d: to the smooth wall, rock: its own broad relief. Also says how much of the rock's own face is hidden
// on the way to a lamp the relief is not asked for, only how thick it is by and large
var<private> rough_: bool = false;
fn coverLift(p: vec3f, d: f32, rock: f32) -> f32 {
  if (rough_) { var t = 0.0; for (var i = 0; i < covN_; i++) { t = max(t, 0.5 * (covH[covK_[i]].lo + covH[covK_[i]].hi) * covF_[i]); } return -t; }
  covA_ = 0.0; covG_ = 0.0; let v = d + rock; var most = 0.0; for (var i = 0; i < covN_; i++) { most = max(most, covH[covK_[i]].top); } if (v > most + 0.12) { return -most; } if (v < -0.45) { return 0.0; }
  let n = coverOut(p, abs(v)); var under = 0.0; var over = 0.0; var on = 0.0; var slope = 1.0;
  for (var i = 0; i < covN_; i++) { let k = covK_[i]; let c = coverRead(k, p, n, false); let b = coverStands(k, c, covF_[i]); let a = b.x; let t = b.y; /* the rim of an island is steeper than the covering itself */ slope = min(slope, mix(1.0, covH[k].slope * mix(0.55, 1.0, smoothstep(0.80, 0.95, covF_[i])), sat(covF_[i] * 5.0))); if (covH[k].sign < 0.0) { under = min(under, t); } else if (t > over) { over = t; on = a; } let h = a * (1.0 - c.clear); if (h > covA_) { covA_ = h; covG_ = covH[k].grain; } }
  return (v - mix(under, max(over, under), on)) * slope - v;
}
fn coverGrain(p: vec3f) -> f32 { if (covG_ <= 0.0 || FOOT_ > 0.004) { return 0.0; } return covG_ * covA_ * (0.8 * gn(p * 130.0) + 0.5 * gn(p * 310.0)); }
// Where it is clear the rock is seen through it, darker, and under a film as smooth as the covering
fn coverSkin(m0: Mat, p: vec3f) -> Mat { var m = m0; let n = coverOut(p, 0.0);
  for (var j = 0; j < 2; j++) { for (var i = 0; i < covN_; i++) { let k = covK_[i]; if ((covH[k].sign < 0.0) != (j == 0)) { continue; } let c = coverRead(k, p, n, true); let a = coverStands(k, c, covF_[i]).x; if (a <= 0.0) { continue; } let w = c.c.a; let h = a * (1.0 - c.clear); let on = max(h, a * smoothstep(0.0005, 0.004, c.t));
    m = Mat(mix(m.albedo * (1.0 - 0.45 * (on - h)), c.c.rgb * mix(vec3f(1.0), vec3f(0.70, 0.69, 0.66), w), h), mix(m.rough, mix(0.85, 0.12, w * w * (3.0 - 2.0 * w)), on), m.metal * (1.0 - on), mix(m.wet, w * 0.8, on), m.glow * (1.0 - h), m.sss); } } return m; }
