// Coverings: stone, ice, lava or mud over whole walls. src/covers.rs works each out once, as a square of some four metres; here it is only read, through many random windows, so that nothing is seen twice.
// map() notes which coverings are at a place and how strongly; the thickness comes in where the broad relief of the rock does, so that bodies stand on it.
struct CovHead { ready: f32, cell: f32, lo: f32, hi: f32, slope: f32, sign: f32, grain: f32, top: f32, rank: array<vec4f, 4> }
@group(0) @binding(14) var covT: texture_2d_array<f32>; // thickness (m), clearness
@group(0) @binding(15) var covC: texture_2d_array<f32>; // colour, wetness
@group(0) @binding(16) var covS: sampler;
@group(0) @binding(17) var<uniform> covH: array<CovHead, 14>;
const COVER_DEPTH = 0.45;
const COVMOST = 0.36; // nothing stands out or goes in farther (covers::MOST, and some room)
// what the last map() met: up to three coverings and how strong each is here; the solid that is the wall, the one it melts into and by how much; then how much of the rock's own face is hidden, and how high the grain of the covering is
var<private> covN_: i32 = 0; var<private> covK_: array<u32, 3>; var<private> covF_: array<f32, 3>; var<private> covW_: i32 = -1; var<private> covO_: i32 = -1; var<private> covB_: f32 = 0.0; var<private> covA_: f32 = 0.0; var<private> covG_: f32 = 0.0;
// the way out of the wall, kept as long as the questions stay near one place: it only decides from which side the squares are laid on
var<private> covQ_: array<vec3f, 2> = array<vec3f, 2>(vec3f(1e9), vec3f(1e9)); var<private> covD_: array<vec3f, 2>;
// coverings from this one on have not yet been given their thickness: first those of the wall get it, later those of what lies on it. covR_: the shape of the rock alone at the last question
var<private> covL_: i32 = 0; var<private> covR_: f32 = 0.0;
fn coverNote(x: f32, share: f32) { let k = u32(x) - 10u; let f = fract(x) * share; if (k >= 14u || f <= 0.0) { return; } if (covH[k].ready < 0.5) { return; } for (var i = covL_; i < covN_; i++) { if (covK_[i] == k) { covF_[i] = max(covF_[i], f); return; } } if (covN_ < 3) { covK_[covN_] = k; covF_[covN_] = f; covN_++; return; } /* no room: the weakest makes way */ var w = -1; for (var i = covL_; i < 3; i++) { if (covF_[i] < f && (w < 0 || covF_[i] < covF_[max(w, 0)])) { w = i; } } if (w >= 0) { covK_[w] = k; covF_[w] = f; } }
// a coat over part of the rock; e: distance to its own shape. It thins out over the outer half, in tongues and bays: water never drew a circle
fn coverCoat(k: u32, p: vec3f, share: f32) { if (plain_) { return; } let x = length(unrot(p - prims[k].pos, prims[k].rot) / prims[k].size); let q = (1.0 - x) * (1.0 + 1.5 * gn(p * 1.3 + 7.0) + 0.7 * gn(p * 4.1)); if (q > 0.0) { coverNote(prims[k].par.y, share * smoothstep(0.0, 0.42, q)); } }
fn coatOn(ck: u32, on: u32) -> bool { let soft = (on >= 2u && on <= 5u) || on == 20u; return on != 30u && (ck == 12u || (ck == 14u && (on == 2u || on == 4u)) || (ck != 14u && !soft)); }
// solid k with distance e is about to be joined to d: which one is the wall here? What was painted on the rock does not lie on the floor that is filled in later
// what each of them is covered with goes over into the other within a hand's breadth (walls: two), or the surface would jump where they meet
fn coverOn(k: u32, d: f32, e: f32) { if (plain_) { return; } let op = prims[k].op; /* a grown body stands in what lies there and does not push it away */ if (op > 1u || prims[k].kind == 19u) { return; } let o = select(d, -d, op == 1u) - e; /* what grew on a coated wall has not bared it round its root */ let wide = select(select(max(prims[k].blend, 0.10), 0.006, prims[k].layer > 5u), 0.30, prims[k].layer < 4u); if (o + lap_ <= -wide && o <= -wide) { return; }
  let t = smoothstep(select(-wide, 0.0, prims[k].layer > 5u), wide, o + lap_); for (var i = 0; i < covN_; i++) { covF_[i] *= 1.0 - t; } covA_ *= 1.0 - t; let y = prims[k].par.y; if (y >= 10.0 && prims[k].layer < 6u) { let n = u32(y) - 10u; var had = 0.0; for (var i = covL_; i < covN_; i++) { if (covK_[i] == n) { had = covF_[i]; } } coverNote(floor(y) + min(had + fract(y) * t, 0.99), 1.0); }
  let a = 0.5 * (wide - abs(o)) / wide; if (o > 0.0) { covO_ = covW_; covW_ = i32(k); covB_ = max(a, 0.0); } else if (a > covB_) { covO_ = i32(k); covB_ = a; } }
// which way out of one solid; for the two shapes most walls are made of it is known without feeling around
fn coverWay(k: u32, p: vec3f) -> vec3f { let sg = select(1.0, -1.0, prims[k].op == 1u); let kd = prims[k].kind; var g = vec3f(0.0);
  if (kd < 2u) { let l = unrot(p - prims[k].pos, prims[k].rot); let s = prims[k].size; if (kd == 1u) { g = l / (s * s); } else { let q = abs(l) - (s - prims[k].round); let m = max(q, vec3f(0.0)); let top = max(q.x, max(q.y, q.z)); g = select(m, vec3f(q >= vec3f(top)), top <= 0.0) * select(vec3f(-1.0), vec3f(1.0), l >= vec3f(0.0)); } return unrot(normalize(g + vec3f(1e-9)), vec4f(-prims[k].rot.xyz, prims[k].rot.w)) * sg; }
  for (var i = 0; i < 4; i++) { let t = tet(i); g += t * sdWall(prims[k], p + t * 0.05); } return g * 5.0 * sg; }
fn coverOut(p: vec3f, near: f32) -> vec3f { let c = select(0, 1, laid); let o = p - covQ_[c]; let r = max(0.06, 0.5 * near); if (dot(o, o) < r * r) { return covD_[c]; }
  let wb = max((covB_ - 0.12) / 0.76, 0.0); var g = vec3f(1e-9); let two = covO_ >= 0 && covB_ > 0.12; g += coverWay(u32(covW_), p) * (1.0 - wb); if (two) { g += coverWay(u32(covO_), p) * wb; } covQ_[c] = p; covD_[c] = normalize(g); return covD_[c]; }
fn covDie(v: vec2i, k: u32) -> vec3f { return vec3f(pcg3(vec3u(bitcast<vec2u>(v), k * 7919u + 13u)) >> vec3u(8u)) / 16777216.0; }
struct Cov { r: f32, t: f32, clear: f32, c: vec4f } // height from 0 (lowest) to 1, thickness in metres, clearness, colour and wetness
// One covering at p. Three sides of the world to lay it from, weighed by the way out; on each a net of triangles, each corner of which reads through its own window. Between them the higher one wins, in a narrow band, so that edges stay crisp. Down stays down
// Mud has its own reader: a net of cracks may not be patched together from windows (the net itself: mudBreak in common.wgsl). Where the water stood longest it is still damp, smooth and pitted by drops; only where a puddle dried it broke.
// Here it is told only how thick it lies, by and large. Cracks, pits and crumbs are fine relief (mudFine): that is asked for less often, and with the width of the spot it is to stand for, so that no splat sinks into a crack narrower than itself
var<private> mudP_: vec3f = vec3f(1e9); var<private> mudV_: vec4f; var<private> mudF_: f32 = 1.0;
// mudT_: how thick it lies here (< 0: none); mudL_: how much of it lies open, nothing having grown on it; mudR_: how much of the ground beneath something else covers; mudK_: how much of the ground is hidden by mud, once the ground's own fine relief is known; mudB_: crack or not, and the numbers of the plates, as last seen
var<private> mudT_: f32 = -1.0; var<private> mudL_: f32 = 0.0; var<private> mudR_: f32 = 0.0; var<private> mudK_: f32 = 1.0; var<private> mudB_: vec3f = vec3f(0.0, 0.5, 0.5); var<private> mudJ_: f32 = 0.0;
fn mudDry() -> f32 { return smoothstep(0.24, 0.62, mudF_ * 0.52 + 0.85 * mudV_.x + 0.15 * mudV_.y); }
fn mudRead(p: vec3f, look: bool) -> Cov {
  // the slow bends are the same some millimetres away
  let mo = p - mudP_; if (dot(mo, mo) > 0.0002) { mudP_ = p; /* wide, a step, a hand, a finger */ mudV_ = vec4f(gn(p * 0.8 + 40.0), gn(p * 2.1 + 8.0), gn(p * 5.0 + 3.0), gn(p * 9.0 + 2.0)); }
  let b1 = mudV_.y; let b2 = mudV_.w * (1.0 - smoothstep(0.030, 0.090, FOOT_)); let stand = smoothstep(0.08, 0.30, mudF_ * (1.0 + b1 + 0.6 * b2)); var o = Cov(stand, clamp(0.030 + 0.0035 * b1 + 0.0035 * b2, 0.0, 0.045) * stand, 0.0, vec4f(0.0));
  if (look) { let dry = mudDry(); let damp = 1.0 - dry; let fine = 1.0 - smoothstep(0.002, 0.006, FOOT_); var g = 1.0 + 0.30 * mudJ_; if (fine > 0.0) { g += fine * (0.34 * gn(p * 260.0) + 0.30 * gn(p * 90.0)); } let v = sat(0.5 + 0.9 * b1 + 0.35 * b2 + dry * (0.45 * (mudB_.y - 0.5) + 0.45 * (mudB_.z - 0.5)));
    o.c = vec4f(mix(vec3f(0.150, 0.096, 0.049), vec3f(0.245, 0.168, 0.094), v) * g * mix(1.0, 0.80, damp) * (1.0 - 0.82 * mudB_.x), 0.10 + 0.45 * damp * sat(0.7 + 1.2 * b1 + 0.5 * b2)); }
  return o; }
fn mudBit() -> f32 { return 1.0 - smoothstep(0.010, 0.030, FOOT_); }
// the question goes out first; the answer is there (netK_) when mudFine is called
fn mudAsk(p: vec3f) { let b3 = gn(p * 29.0 + 5.0) * mudBit(); mudJ_ = b3; let dry = mudDry(); netAsk(p.xz + vec2f(0.05 * mudV_.y + 0.026 * mudV_.z + 0.015 * mudV_.w, 0.09 * mudV_.x - 0.024 * mudV_.z + 0.017 * mudV_.w + 0.008 * b3), dry, 0.45 + 1.1 * sat(0.5 + 1.3 * mudV_.z), b3); }
fn mudFine(p: vec3f) -> f32 {
  let dry = mudDry(); let damp = 1.0 - dry; let near = FOOT_ <= 0.004; let b3 = mudJ_; let k = netK_; mudB_ = vec3f(k.dark, k.a.id, k.b.id); var t = k.t + 0.0030 * b3 * (0.4 + 0.6 * dry);
  // the damp: drops have beaten small pits into it
  if (damp > 0.3 && fract(k.b.id * 11.0) > 0.5) { let r = 0.006 + 0.016 * fract(k.b.id * 5.0) * fract(k.b.id * 5.0); let x = length(k.b.g) / r + 0.8 * b3; let on = smoothstep(0.3, 0.8, damp) * sat(2.0 * r / FOOT_ - 0.5); t += on * r * (0.07 * smoothstep(0.7, 1.05, x) * smoothstep(1.7, 1.1, x) - 0.50 * smoothstep(1.0, 0.1, x)); mudB_.x = max(mudB_.x, 0.45 * on * smoothstep(1.0, 0.3, x)); }
  if (near) { t += 0.0017 * gn(p * 84.0 + 9.0); } return max(t, 0.002 + 0.002 * b3 - mudT_); }
// the ground's own fine relief (m) and that of the mud on it, from the level of the mud: mud lies level, so what stands higher looks out of it. A crack goes down to the ground at most
fn mudOver(p: vec3f, m: f32) -> f32 { let u = mudFine(p) * mudL_; let d = m * (1.0 - mudR_) - mudT_ - u + 0.004 * gn(p * 41.0 + 7.0); let r = max(0.004 - abs(d), 0.0); let w = 0.001 + 0.35 * FOOT_; /* a film of it stains what looks out, a centimetre up and thinning */ mudK_ = smoothstep(w + 0.012, -w, d); return u + max(d, 0.0) + r * r * 62.5; }
fn coverRead(k: u32, p: vec3f, n: vec3f, look: bool) -> Cov {
  if (k == 4u) { return mudRead(p, look); }
  let cell = covH[k].cell; let L = cell * 1024.0; let size = L * 0.30; let lod = clamp(log2(max(FOOT_, 1e-4) / cell), 0.0, 7.0); let wide = max(covH[k].hi - covH[k].lo, 1e-4); var most = 0.0;
  // (to look through the same few windows as the question before, unasked, was no quicker, and neighbouring pixels then saw different shapes: torn dark specks)
  var s: array<f32, 9>; var uv: array<vec2f, 9>; var g: array<vec3f, 9>; var own: array<f32, 9>; var m = 0;
  { let a = abs(n); let top = max(a.x, max(a.y, a.z)); let side = max(a - 0.72 * top, vec3f(0.0));
    for (var j = 0; j < 3; j++) { if (side[j] <= 0.0) { continue; } let q = covFlat(p, u32(j)); let x = q / size; let y = vec2f(x.x - x.y * 0.57735027, x.y * 1.15470054); let b = floor(y); let f = y - b; let up = f.x + f.y > 1.0; let w = select(vec3f(1.0 - f.x - f.y, f.x, f.y), vec3f(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x), up);
      for (var i = 0; i < 3; i++) { if (w[i] < 0.004) { continue; } let c = b + select(select(vec2f(0.0), vec2f(1.0, 0.0), i == 1), vec2f(0.0, 1.0), i == 2); let v = select(c, b + select(select(vec2f(1.0), vec2f(1.0, 0.0), i == 1), vec2f(0.0, 1.0), i == 2), up); let at = vec2f(v.x + 0.5 * v.y, v.y * 0.8660254) * size; let h = covDie(vec2i(v), k * 3u + u32(j)); let o = (q - at) * vec2f(select(1.0, -1.0, h.z > 0.5), 1.0); uv[m] = (o + size + h.xy * (L - 2.0 * size)) / L; own[m] = w[i] * side[j]; m++; } } }
  /* how sharply the higher one wins: ice was eaten smooth, there they go over into each other */ let lean = select(0.72, 0.40, k == 7u); var heavy = 0.0; for (var i = 0; i < m; i++) { heavy = max(heavy, own[i]); }
  for (var i = 0; i < m; i++) { /* it could not win even at its highest */ if (own[i] * 1.30 < lean * 0.30 * heavy) { continue; } let t = coverTap(uv[i], k, lod); let r = clamp(select(covH[k].hi - t.x, t.x - covH[k].lo, covH[k].sign > 0.0) / wide, 0.0, 1.0); s[i] = own[i] * (0.30 + r); g[i] = vec3f(r, t); most = max(most, s[i]); }
  var o = Cov(0.0, 0.0, 0.0, vec4f(0.0)); var all = 1e-9; for (var i = 0; i < m; i++) { let w = max(s[i] - lean * most, 0.0); if (w <= 0.0) { continue; } all += w; o.r += g[i].x * w; o.t += g[i].y * w; o.clear += g[i].z * w; if (look) { o.c += w * textureSampleLevel(covC, covS, uv[i], k, lod); } }
  /* on level ground flowstone spreads out: its ribs stand on what is steep. And chert lies in level layers: from a wall it stands out in ledges, on a ceiling or a floor one sees a patch of it. Laid on there with its full relief it hung down in blades, thinner than a splat: discs in the air */ var flat = select(1.0, mix(0.28, 1.0, smoothstep(0.25, 0.75, 1.0 - abs(n.y))), k == 2u); if (k == 10u) { flat = 1.0 - 0.92 * smoothstep(0.45, 0.72, abs(n.y)); } return Cov(o.r / all, o.t / all * flat, o.clear / all, o.c / all); }
fn covFlat(p: vec3f, j: u32) -> vec2f { return select(select(p.zy, p.xz, j == 1u), p.xy, j == 2u); }
// near the eye a cell is larger than a pixel: there the heights are read as a smooth curve through the cells (four readings), or each cell would show as a little roof in low light
fn coverTap(u: vec2f, k: u32, lod: f32) -> vec2f { if (lod > 0.3) { return textureSampleLevel(covT, covS, u, k, lod).xy; }
  let x = u * 1024.0 - 0.5; let i = floor(x); let f = x - i; let w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0; let w3 = f * f * f / 6.0; let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0; let g0 = w0 + w1; let g1 = 1.0 - g0; let a = (i - 0.5 + w1 / g0) / 1024.0; let b = (i + 1.5 + w3 / g1) / 1024.0;
  return (textureSampleLevel(covT, covS, a, k, 0.0).xy * g0.x + textureSampleLevel(covT, covS, vec2f(b.x, a.y), k, 0.0).xy * g1.x) * g0.y + (textureSampleLevel(covT, covS, vec2f(a.x, b.y), k, 0.0).xy * g0.x + textureSampleLevel(covT, covS, b, k, 0.0).xy * g1.x) * g1.y; }
// How much of a covering stands at strength f (0: bare rock, 1: all of it), and how thick: only what is higher than so much of the square, and that lower, as if the rest had never grown
fn coverStands(k: u32, c: Cov, f: f32) -> vec2f { /* mud has seen to it already: it thins out as a whole, cracks and all */ if (k == 4u) { return vec2f(c.r, c.t); } let x = clamp(1.0 - f / 0.95, 0.0, 1.0) * 15.0; let i = u32(min(x, 14.0)); let cut = mix(covH[k].rank[i >> 2u][i & 3u], covH[k].rank[(i + 1u) >> 2u][(i + 1u) & 3u], x - f32(i)); let full = smoothstep(0.80, 0.95, f); let a = max(sat((c.r - cut) / (0.30 * c.r + 0.02)), full);
  let low = 0.8 * (1.0 - full) * select(min(mix(covH[k].hi, covH[k].lo, cut), 0.0), max(mix(covH[k].lo, covH[k].hi, cut), 0.0), covH[k].sign > 0.0); return vec2f(a, a * select(c.t - low, select(min(c.t - low, 0.0), max(c.t - low, 0.0), covH[k].sign > 0.0), low != 0.0)); }
// what is added to the distance d + rock; d: to the smooth wall, rock: its own broad relief. Also says how much of the rock's own face is hidden
// on the way to a lamp the relief is not asked for, only how thick it is at the least: with the middling thickness a floor that lies lower stands in its own light, wherever something small throws a shadow on it
var<private> rough_: bool = false;
// how open it is round a splat (dress): there the covering is as thick as at the splat itself, and none is looked up
var<private> plain_: bool = false; var<private> plainT_: f32 = 0.0; var<private> liftT_: f32 = 0.0; var<private> plainN_: i32 = 0; var<private> liftM_: f32 = 0.0; var<private> plainM_: f32 = 0.0;
// scallops are eaten out of the wall by 2 to 9 cm. All that hangs and stands there was placed on the wall itself: so they are set forward by their middling depth and swing about it
const SWING = 0.055;
fn coverMid(i: i32) -> f32 { return select(0.0, SWING, covK_[i] == 3u); }
fn coverLift(p: vec3f, d: f32, rock: f32) -> f32 { let t = coverLift1(p, d, rock); if (covL_ == 0) { liftT_ = t; } return t; }
fn coverLift1(p: vec3f, d: f32, rock: f32) -> f32 { if (covL_ == 0) { mudT_ = -1.0; }
  if (rough_) { var t = 0.0; for (var i = covL_; i < covN_; i++) { t = min(t, (covH[covK_[i]].lo + coverMid(i)) * covF_[i]); } return -t; }
  let v = d + rock; var most = 0.0; for (var i = covL_; i < covN_; i++) { most = max(most, covH[covK_[i]].top + coverMid(i)); } if (covL_ == 0) { liftM_ = most; } if (v > most + min(0.12, care_) || (v > most + 0.03 && covN_ - covL_ == 1 && covK_[covL_] == 4u)) { return -most; }
  // A later smooth cut can bring this wall back to the surface. Even a
  // buried coating changes the blend. Use the same substrate depth for
  // generation, tracing and shading, independent of the voxel spacing.
  if (v < -COVER_DEPTH) { return 0.0; }
  // A washed surface loses both the thickness and the colour of the
  // old sheet. Keep one strength for coverStands, coverGrain and coverSkin.
  if (fld.more.w != 0u) {
    var exposure = -1.0;
    for (var i = covL_; i < covN_; i++) {
      if (covK_[i] == 2u || covK_[i] == 3u) {
        if (exposure < 0.0) { exposure = scene_exposure(p); }
        covF_[i] *= 1.0 - exposure;
      }
    }
  }
  /* dried mud lies level: it need not know the way out */ var n = vec3f(0.0, 1.0, 0.0); for (var i = covL_; i < covN_; i++) { if (covK_[i] != 4u && covF_[i] >= 0.05) { n = coverOut(p, abs(v)); break; } } var under = 0.0; var over = 0.0; var mudT = 0.0; var mudA = 0.0; mudR_ = covA_; var on = 0.0; var slope = 1.0; var mid = 0.0;
  for (var i = covL_; i < covN_; i++) { let k = covK_[i]; if (covF_[i] < 0.05) { continue; } mudF_ = covF_[i]; let c = coverRead(k, p, n, false); let b = coverStands(k, c, covF_[i]); let a = b.x; let t = b.y; /* the rim of an island is steeper than the covering itself */ if (k == 4u) { slope = min(slope, 0.75); mudT = t; mudA = a; covG_ = 0.0; covA_ = max(covA_, a); continue; } { slope = min(slope, mix(1.0, covH[k].slope * mix(0.55, 1.0, smoothstep(0.80, 0.95, covF_[i])), sat(covF_[i] * 5.0))); } if (covH[k].sign < 0.0) { under = min(under, t); mid = max(mid, coverMid(i) * a); } else if (t > over) { over = t; on = a; } let h = a * (1.0 - c.clear); mudR_ = max(mudR_, h); if (h > covA_) { covA_ = h; covG_ = covH[k].grain; } }
  /* what grew on the mud fills its cracks and stands on it */ if (mudA > 0.0) { let m = mix(mudT, 0.032, on) * mudA; mudT_ = m; mudL_ = 1.0 - on; return (v - max(m, under) - over * on) * slope - v; }
  // a crust follows what it grew on; only where it is thick it has filled the hollows
  return (v - (under + mid) * (1.0 - on * smoothstep(0.02, 0.10, over)) - over * on) * slope - v;
}
fn coverGrain(p: vec3f) -> f32 { if (covG_ <= 0.0 || FOOT_ > 0.004) { return 0.0; } return covG_ * covA_ * (0.8 * gn(p * 130.0) + 0.5 * gn(p * 310.0)); }
// Where it is clear the rock is seen through it, darker, and under a film as smooth as the covering
fn coverSkin(m0: Mat, p: vec3f) -> Mat { var m = m0; let n = coverOut(p, 0.0);
  for (var j = 0; j < 2; j++) { for (var i = 0; i < covN_; i++) { let k = covK_[i]; if ((covH[k].sign < 0.0) != (j == 0) || covF_[i] < 0.05) { continue; } mudF_ = covF_[i]; let c = coverRead(k, p, n, true); var a = coverStands(k, c, covF_[i]).x; if (k == 4u) { a = select(1.0, min(mudK_, smoothstep(0.02, 0.30, a)), a < 0.985); } /* what was eaten out of a wall is the same rock as what still stands between: the one takes on the colour of the other, evenly, or the rest looks like a patch stuck on */ if (covH[k].sign < 0.0 && a < 0.99) { let l = lum(m.albedo); m.albedo = mix(m.albedo, c.c.rgb * (0.75 + 0.5 * l / (l + 0.12)), 0.62 * smoothstep(0.12, 0.60, covF_[i])); } if (a <= 0.0) { continue; } let w = c.c.a; var tint = vec3f(1.0); if (k == 2u) { /* the water of one seep is rusty, that of the next one clean: over some metres the sheet goes from white to amber */ let q = clamp(gn(p / 6.5 + 3.7) * 2.6 + 0.8 * gn(p * vec3f(0.9, 0.22, 0.9) + 9.1), -1.0, 1.0); tint = select(mix(vec3f(1.0), vec3f(1.07, 1.10, 1.17), -q), mix(vec3f(1.0), vec3f(0.98, 0.76, 0.52), q), q > 0.0); } let h = a * (1.0 - c.clear); let on = max(h, a * smoothstep(0.0005, 0.004, c.t));
    /* ice on ice hides nothing and darkens nothing: its colour comes from what is in it (iceDeep) */ let dim = select(0.45, 0.0, k == 7u || k == 6u); m = Mat(mix(m.albedo * (1.0 - dim * (on - h)), c.c.rgb * tint * mix(vec3f(1.0), vec3f(0.70, 0.69, 0.66), w), h), mix(m.rough, mix(0.85, /* melting ice: a little blunter than a film on stone, or its fine steps glitter */ select(0.12, 0.20, k == 7u || k == 6u), w * w * (3.0 - 2.0 * w)), on), m.metal * (1.0 - on), mix(m.wet, w * 0.8, on), m.glow * (1.0 - h), m.sss); } } return m; }
