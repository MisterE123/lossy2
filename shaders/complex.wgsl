// The Complex. Distances are in metres.
var<private> GL: array<u32,70> = array<u32,70>(0u,0u,3051068729u,4945u,55581u,0u,45144989u,0u,1366681550u,19u,11679187u,0u,1969735404u,4177u,39900909u,34344u,57806u,0u,551734796u,104u,3805179014u,32u,3000737033u,104u,1738983948u,8306u,831773165u,18u,3051080972u,4177u,40357388u,0u,6802956u,0u,831773165u,8857618u,6827532u,0u,29u,0u,6450700u,0u,704u,0u,3799959308u,0u,3064332u,0u,3051068729u,4945u,2263404044u,0u,2263404044u,114u,2187904748u,32u,53710u,0u,1578447299u,0u,7873u,0u,779225024u,0u,188622u,0u,104u,0u,4761704u,0u);
// VENT, POWER, WATER, STORE, STOP, STAIRS
var<private> WT: array<u32,18> = array<u32,18>(
  471273246u, 0u, 0u,
  253696025u, 26u, 0u,
  253496095u, 26u, 0u,
  437787675u, 15u, 0u,
  421010459u, 0u, 0u,
  319495195u, 6938u, 0u);
// stencilled words: strokes on a small net of points, so they have true edges at any size. q in letter heights from the lower left of the word; returns distance to paint
fn word(k: u32, q: vec2f) -> f32 {
  if (q.y < -0.2 || q.y > 1.2 || q.x < -0.3 || q.x > 9.6) { return 1.0; } let adv = 0.78; let i0 = i32(floor(q.x / adv)); var d = 1.0;
  for (var i = max(i0 - 1, 0); i <= min(i0 + 1, 11); i++) { let ch = (WT[k * 3u + u32(i) / 4u] >> ((u32(i) % 4u) * 8u)) & 255u; if (ch == 0u) { continue; } let o = vec2f(q.x - f32(i) * adv, q.y);
    for (var s = 0u; s < 8u; s++) { let g = (GL[ch * 2u + s / 4u] >> ((s % 4u) * 8u)) & 255u; if (g == 0u) { continue; } let a = g >> 4u; let b = g & 15u; let pa = vec2f(f32(a % 3u) * 0.25, f32(a / 3u) * 0.25); let pb = vec2f(f32(b % 3u) * 0.25, f32(b / 3u) * 0.25); let ab = pb - pa; let t = clamp(dot(o - pa, ab) / dot(ab, ab), 0.0, 1.0); let e = abs(o - pa - ab * t); d = min(d, max(max(e.x, e.y), (e.x + e.y) * 0.75) - 0.068); }
    // the bridges that hold the stencil together
    d = max(d, 0.022 - abs(o.x - 0.25 - 0.02 * f32(ch % 3u))); }
  return d;
}
fn dam(h: Hit) -> f32 { return f32((h.seed >> 4u) & 15u) / 14.0; }
fn rn(h: Hit, k: u32) -> f32 { return hashv((h.seed >> 8u) & 0xffffu, k); }
fn lh(i: f32, s: f32) -> f32 { var h = bitcast<u32>(i32(i)) * 0x27d4eb2du ^ bitcast<u32>(i32(s * 7.0)) * 0x165667b1u; h = (h ^ (h >> 15u)) * 0x2c1b3c6du; h = (h ^ (h >> 12u)) * 0x297a2d39u; return f32((h ^ (h >> 15u)) & 0xffffffu) / 16777216.0; }
// uneven division of a line: x = which part, y = metres to the nearest border, z = place within it 0..1
fn parts(x: f32, w: f32, s: f32) -> vec3f { let t = x / w; let i = floor(t); let j = i + 0.62 * (lh(i, s) - 0.5); let k = i + 1.0 + 0.62 * (lh(i + 1.0, s) - 0.5);
  if (t < j) { let a = i - 1.0 + 0.62 * (lh(i - 1.0, s) - 0.5); return vec3f(i - 1.0, min(t - a, j - t) * w, (t - a) / (j - a)); } if (t > k) { let b = i + 2.0 + 0.62 * (lh(i + 2.0, s) - 0.5); return vec3f(i + 1.0, min(t - k, b - t) * w, (t - k) / (b - k)); } return vec3f(i, min(t - j, k - t) * w, (t - j) / (k - j)); }
// where on the walls of a room are we: u along the wall (reading direction), v up the wall and over the vault, y height over the floor, face: 0 wall 1 floor 2 ceiling 3 end wall
struct Pl { way: f32, u: f32, v: f32, y: f32, face: u32, top: f32, len: f32 }
fn place(h: Hit, n: vec3f) -> Pl {
  var a: Pl; a.way = 1.0; if (h.mat == 4u) { a.y = h.lp.y + h.dim.y; a.v = a.y; a.u = h.lp.x + h.lp.z; a.top = 2.0 * h.dim.y; a.face = select(0u, 1u, n.y > 0.75); a.len = 0.0; return a; } if (h.mat == 2u) { let ri = h.tag.x; let sp = h.dim.y - ri; a.y = h.lp.y; a.top = h.dim.y; a.len = h.dim.z; let r = 0.5 * (h.dim.x + ri); let tot = 2.0 * (sp + 1.5708 * r); var v = h.lp.y; if (v > sp) { v = sp + r * atan2(h.lp.y - sp, abs(h.lp.x)); } if (h.lp.x < 0.0) { v = tot - v; } a.v = v; a.u = h.lp.z; a.way = select(-1.0, 1.0, h.lp.x > 0.0); a.face = 0u; if (n.y > 0.7) { a.face = 1u; } else if (abs(h.lp.z) > h.dim.z - 0.02) { a.face = 3u; a.u = h.lp.x + 40.0; a.way = -sign(h.lp.z); a.v = h.lp.y; } return a; }
  a.y = h.lp.y + h.dim.y; a.v = a.y; a.top = 2.0 * h.dim.y; a.face = 0u; a.len = h.dim.z; if (n.y > 0.7) { a.face = 1u; } else if (n.y < -0.7) { a.face = 2u; }
  if (abs(abs(h.lp.x) - h.dim.x) < abs(abs(h.lp.z) - h.dim.z)) { a.u = h.lp.z + sign(h.lp.x) * 9.0; a.way = sign(h.lp.x); } else { a.u = h.lp.x + 40.0 + sign(h.lp.z) * 11.0; a.way = -sign(h.lp.z); a.len = h.dim.x; } if (a.face == 2u) { a.u = h.lp.z; a.v = h.lp.x + 70.0; } return a;
}
// ---- one bank of noise. Every layer any surface needs has a number; co() says where it is looked up (w = octaves) and it is looked up at one place only, so the program stays small
var<private> bN_: array<f32, 96>;
var<private> bC_: array<vec3f, 2>;
var<private> bP_: vec3f; var<private> bU_: f32; var<private> bV_: f32; var<private> bY_: f32; var<private> bS_: f32; var<private> bI_: f32; var<private> bBX_: f32; var<private> bG_: vec3f; var<private> bAN_: f32; var<private> bCR: f32;
fn co(i: u32) -> vec4f {
  switch (i) {
    case 0u: { return vec4f(bU_ * 1.3, bV_ * 3.0, bS_, 1.0); } case 1u: { return vec4f(bU_ * 1.7 + bI_ * 91.0, bV_ * 34.0, bI_ * 17.0, 1.0); } case 2u: { return vec4f(bP_ * 55.0, 1.0); } case 3u: { return vec4f(bU_ * 0.9, bBX_ * 3.0, bS_, 1.0); }
    case 5u: { return vec4f(bP_ * 345.0, 1.0); }
    case 6u: { return vec4f(bU_ * 9.0, bV_ * 253.0 + 2.0 * bN_[0], bS_, 1.0); }
    case 4u: { return vec4f(bU_ * 1.3, bV_ * 2.6, bS_, 2.0); }  case 7u: { return vec4f(bS_, bV_ * 2.6, bU_ * 0.4, 3.0); }
    case 8u: { return vec4f(bU_ * 0.31, bV_ * 0.31, bS_ + 3.0, 1.0); } case 9u: { return vec4f(bU_ * 0.9, bV_ * 0.9, bS_ + 20.0, 3.0); } case 10u: { return vec4f(bU_ * 0.95, bV_ * 1.05, bS_ + 50.0, 5.0); } case 11u: { return vec4f(bP_ * 7.0, 2.0); }
    case 12u: { return vec4f(bP_ * 16.0, 1.0); } case 13u: { return vec4f(bU_ * 0.23, bS_ + 70.0, bV_ * 0.35, 1.0); } case 14u: { return vec4f(bU_ * 5.0, bV_ * 0.6, bS_, 1.0); } case 15u: { return vec4f(bP_ * 4.3, 1.0); }
    case 16u: { return vec4f(bU_ * 1.3, bV_ * 1.3, bS_ + 13.0, 4.0); } case 17u: { return vec4f(bU_ * 17.0, bV_ * 11.0, bS_, 1.0); } case 18u: { return vec4f(bP_ * 0.55 + 2.0, 3.0); } case 19u: { return vec4f(bU_ * 1.6, bV_ * 1.1, bS_ + 9.0, 4.0); } case 20u: { return vec4f(bU_ * 1.9, bY_ * 0.35, bS_ + 40.0, 3.0); }
    case 21u: { return vec4f(bU_ * 2.0, bY_ * 2.2, bS_, 1.0); } case 22u: { return vec4f(bU_ * 14.0, bY_ * 3.0, bS_, 1.0); } case 23u: { return vec4f(bP_ * 30.0, 1.0); } case 24u: { return vec4f(bP_ * 2.7, 1.0); } case 25u: { return vec4f(bP_ * 0.35 + 8.0, 1.0); } case 26u: { return vec4f(bP_ * 26.0, 3.0); } case 27u: { return vec4f(bY_ * 14.0, 0.0, bS_, 2.0); }
    // floors
    case 30u: { return vec4f(bP_.x * 0.7, 11.0, bP_.z * 0.7, 3.0); } case 31u: { return vec4f(bP_.x * 0.42, 5.0, bP_.z * 0.42, 1.0); } case 32u: { return vec4f(bP_ * 13.0, 1.0); } case 33u: { return vec4f(bP_ * 5.0, 3.0); } case 34u: { return vec4f(bP_ * 65.0, 1.0); }
    case 35u: { return vec4f(bP_ * 2.1, 4.0); } case 36u: { return vec4f(bP_ * 1.1 + 31.0, 3.0); } case 37u: { return vec4f(bP_ * 0.9, 1.0); } case 38u: { return vec4f(bP_ * 11.0, 2.0); } case 39u: { return vec4f(bP_ * 1.9 + 60.0, 4.0); }
    case 40u: { return vec4f(bG_.xz * 0.42, 4.0, 5.0); } case 41u: { return vec4f(bG_.x * 0.42 + 0.01, bG_.z * 0.42, 4.0, 5.0); } case 42u: { return vec4f(bG_.x * 0.42, bG_.z * 0.42 + 0.01, 4.0, 5.0); } case 43u: { return vec4f(bG_.xz * 0.34 + 7.0, 9.0, 2.0); }
    // rock: bG_ is leaned over along its beds
    case 45u: { return vec4f(bG_ * 5.3, 1.0); } case 46u: { return vec4f(rot3(bG_) * 9.0, 1.0); } case 47u: { return vec4f(bG_ * 19.0, 1.0); } case 48u: { return vec4f(rot3(bG_) * 31.0, 1.0); } case 49u: { return vec4f(bP_ * 198.0, 1.0); } case 50u: { return vec4f(bV_ * 0.55, bBX_ * 5.0, 2.0, 1.0); } case 51u: { return vec4f(bP_ * 9.0, 2.0); }
    case 52u: { return vec4f(bG_ * vec3f(0.5, 5.0, 0.5), 1.0); } case 53u: { return vec4f(bG_ * vec3f(1.5, 17.0, 1.5), 1.0); } case 54u: { return vec4f(bP_ * 0.45 + 9.0, 3.0); } case 55u: { return vec4f(bP_ * 3.1, 3.0); } case 56u: { return vec4f(bG_ * vec3f(1.1, 6.0, 1.1) + 3.0, 1.0); } case 57u: { return vec4f(bP_ * 21.0, 2.0); } case 58u: { return vec4f(bP_ * vec3f(0.7, 0.25, 0.7) + 3.0, 1.0); }
    // things
    case 60u: { return vec4f(bP_ * 8.0 + bS_, 5.0); } case 61u: { return vec4f(bP_ * vec3f(31.0, 5.0, 31.0), 1.0); } case 62u: { return vec4f(bP_ * 26.0, 3.0); } case 63u: { return vec4f(bP_ * 6.0, 1.0); } case 64u: { return vec4f(bP_ * 95.0, 1.0); } case 65u: { return vec4f(bP_ * 33.0, 1.0); } case 66u: { return vec4f(bP_ * vec3f(13.0, 0.9, 13.0), 1.0); } case 67u: { return vec4f(bP_ * 2.6 + bS_, 4.0); } case 68u: { return vec4f(bP_ * 11.0 + bS_, 1.0); }
    case 76u: { return vec4f(bP_ * 1.29, 1.0); }
    case 77u: { return vec4f(bP_ * 7.8, 1.0); }
    case 78u: { return vec4f(bP_ * 46.0, 1.0); }
    case 79u: { return vec4f(bP_ * 198.0, 1.0); }
    case 80u: { return vec4f(bP_ * vec3f(43.0,1.78,43.0), 1.0); }
    case 74u: { return vec4f(bP_ * vec3f(0.47, 0.18, 0.47), 3.0); }
    case 75u: { return vec4f(bP_ * vec3f(0.86, 0.48, 0.86), 1.0); }
    case 69u: { return vec4f(bG_.x * 2.2 + bS_, bG_.yz * 48.0, 1.0); } case 70u: { return vec4f(bG_.x * 1.2 + bS_, bG_.yz * 26.0, 1.0); } case 71u: { return vec4f(bG_.x * 5.0, bAN_ * 1.6, bS_, 1.0); } case 72u: { return vec4f(bG_.x * 0.9, bAN_ * 2.3, bS_, 1.0); } default: { return vec4f(bG_.x * 1.3, bAN_, bS_ + 4.0, 1.0); }
  }
}
fn fill(a: u32, b: u32) { for (var i = a; i < b; i++) { let c = co(i); var q = c.xyz; let n = i32(c.w); var w = select(0.5, 1.0, n == 1); var s = 0.0; for (var k = 0; k < n; k++) { s += w * gn(q); q = rot3(q) * 2.03 + vec3f(17.1, 3.7, 9.2); w *= 0.5; } bN_[i] = s; } }
fn pebbles(a: vec3f, b: vec3f, n: i32) { for (var k = 0; k < n; k++) { bC_[k] = cells(select(b, a, k == 0)); } }
fn rockh(p: vec3f, h: Hit) -> f32 { return select(h.lp.y, h.lp.y + h.dim.y, h.seed >= 0x80000000u); }
fn bed(p: vec3f) -> vec3f { return vec3f(p.x + 0.14 * p.y, p.y + 0.07 * p.x - 0.045 * p.z, p.z + 0.25 * p.y); }
fn isDeposit(m: u32) -> bool { return (m >= 37u && m <= 39u) || m == 41u; }
// The position and half extents of the original floor survive a paint hit.
fn substrate(hit: Hit) -> Hit {
  var h = hit;
  if (isDeposit(h.mat)) {
    let span = floor(h.tag / 32768.0);
    let offset = (h.tag - span * 32768.0 - 16384.0) * 0.001;
    h.lp += vec3f(offset.x,0.0,offset.y);
    h.tag = vec2f(0.0,clamp((h.dim.y - 0.024) / 0.012,0.0,1.0));
    h.dim = vec3f(span.x * 0.05,0.0,span.y * 0.05);
    h.mat = 1u;
  }
  return h;
}
// Use the same field as the caves outside the surveyed walking core.
fn rockFace(p: vec3f) -> f32 {
  var d = 0.0; var o = p * 0.62; var a = 0.10; let ft = fault(p); var q = lay(p) + ft.x;
  for (var i = 0; i < 7; i++) { var w = o; if (i == 0) { w = vec3f(p.x * 0.007, 0.0, p.z * 0.007) + 3.5; } else if (i == 1) { w = p * 0.17; } else if (i == 5) { w = rot3(p) * 2.9; } else if (i == 6) { w = p * 6.3; } else { o = rot3(o) * 2.03 + vec3f(17.1, 3.7, 9.2); }
    let v = gn(w); if (i == 0) { q += 4.0 * v; } else if (i == 1) { q += 0.10 * v; } else if (i > 4) { d += v * select(0.020, 0.045, i == 5); } else { d += a * v; a *= 0.5; } }
  d += 0.06 * (1.0 - smoothstep(0.0, 0.35, ft.y)) - relief(q) * smoothstep(0.0, 0.45, ft.y);
  return d;
}
fn scene_macro(p: vec3f, h: Hit) -> f32 {
  let m = h.mat;
  if (m == 42u) {
    // Adjacent sockets share the broken lip of each thin leaf.
    // Use world coordinates so changing the winning cut makes no seam.
    let leaf = gn(bed(p)*vec3f(3.7,13.0,3.7));
    let split = gn(rot3(p)*7.2);
    return 0.012*leaf+0.018*max(abs(split)-0.13,0.0);
  }
  if (m == 3u) {
    let y = rockh(p,h);
    let k = smoothstep(0.025,0.36,y);
    var floor = 0.0;
    if (k < 1.0) { floor = 0.026 * gn(p*1.1) + 0.012 * gn(p*4.0); }
    if (k == 0.0) { return floor; }
    let d = rockFace(p);
    return mix(floor,d * inverseSqrt(1.0 + 26.0*d*d),k);
  }
  if (m == 1u || m == 2u || isDeposit(m)) {
    let y = select(h.lp.y + h.dim.y,h.lp.y,m == 2u || isDeposit(m));
    if (y > 0.085) { return 0.010 * gn(p*0.8); }
    let q = vec3f(p.x,0.0,p.z);
    return 0.022 * gn(q*0.55+3.0) + 0.010 * gn(q*1.7+3.0);
  }
  if (m == 12u || m == 13u || m == 22u) {
    return select(0.010,0.022,m == 12u) * gn(p*5.0 + f32(h.seed%97u));
  }
  return 0.0;
}
// everything that happened to a concrete surface
struct Con { h: f32, spall: f32, bar: f32, honey: f32, hole: f32, crack: f32, id: f32, seam: f32, paint: f32, under: f32, iron: f32, run: f32 }
fn dado(h: Hit) -> f32 {
  let s = h.seed & 15u;
  let datum = select(select(1.31,0.83,s == 2u),1.67,s == 12u || s == 4u);
  return datum + 0.23 * rn(h,3u) + 0.012 * sin(bU_ * 2.1 + bS_)
       + 0.026 * bN_[0] + 0.008 * bN_[7] + 0.005 * bN_[2];
}
fn concrete(h: Hit, p: vec3f, y: f32, top: f32, d: f32, painted: bool, boards: bool, all: bool) -> Con {
  var c: Con; let u = bU_; let v = bV_; let sd = bS_; let lean = v + 0.006 * u * (lh(sd, 1.0) - 0.5); let b = parts(lean, 0.132, sd); let j = parts(u + b.x * 1.37, 2.7, sd + b.x * 7.0); let id = lh(b.x * 13.0 + j.x, sd + 5.0); c.id = id; c.seam = min(b.y, j.y); bI_ = id; bBX_ = b.x;
  fill(0u, select(16u, 28u, all)); pebbles(p * 42.0, vec3f(u, v, sd) * 23.0 + 0.3 * bN_[12], select(1, 2, painted));
  if (boards) { let kn = parts(u + id * 5.0, 0.83, b.x + sd); let kp = vec2f((kn.z - 0.5) * 0.83, (b.z - 0.35 - 0.3 * lh(kn.x, b.x)) * 0.132); let knot = smoothstep(0.024, 0.004, length(kp * vec2f(0.55, 1.0))) * step(0.55, lh(kn.x, b.x + 3.0));
    c.h += (id - 0.5) * 0.0045 + (b.z - 0.5) * (lh(b.x, sd + 9.0) - 0.5) * 0.004 + bN_[1] * 0.0008 + knot * 0.0012; let fin = smoothstep(0.05, 0.4, bN_[3] + 0.15); c.h += 0.0046 * smoothstep(0.0045, 0.0005, b.y) * fin - 0.0018 * smoothstep(0.004, 0.0, j.y); }
  // lifts of the pour: a line that slopes, and here and there, not everywhere, a nest of bare stones at its foot
  let lift = parts(v + 0.05 * u * (lh(sd, 2.0) - 0.5) + 0.05 * bN_[0], 0.95, sd + 6.0); c.h -= 0.0035 * smoothstep(0.006, 0.0, lift.y) * smoothstep(-0.3, 0.2, bN_[8]); let hm = smoothstep(0.02, 0.22, bN_[4] + 0.9 * bN_[13] * select(-1.0, 1.0, (i32(lift.x) & 1) == 0) - 0.24 + 0.12 * d) * smoothstep(0.42, 0.10, lift.z);
  c.honey = hm * smoothstep(0.5, 0.75, bC_[0].z + hm * 0.4); c.h -= c.honey * (0.004 + 0.008 * smoothstep(0.25, 0.6, bC_[0].x)); c.h -= 0.0028 * step(0.80, bC_[0].z) * smoothstep(0.24, 0.12, bC_[0].x);
  // wires that held the shutters, and the rust that runs down from them, never up
  let tu = parts(u, 1.05, sd + 11.0); let tv = parts(v, 0.78, sd + 12.0); let tz = vec2f(tu.z - 0.5, tv.z - 0.5); let tr = lh(tu.x * 31.0 + tv.x, sd + 13.0); c.hole = smoothstep(0.013, 0.009, length(tz * vec2f(1.05, 0.78))) * step(0.25, tr); c.h -= 0.009 * c.hole; c.iron = c.hole * step(0.70, tr);
  if (tr > 0.70) {
    let reverse = h.mat == 2u && h.lp.x < 0.0 && abs(h.lp.z) < h.dim.z - 0.02;
    let dn = select(-tz.y,tz.y,reverse) * 0.78;
    let du = tz.x * 1.05 + 0.03 * bN_[0] * smoothstep(0.0, 0.2, dn);
    c.run = smoothstep(0.0, 0.012, dn) * exp(-pow(abs(du) / (0.007 + 0.03 * max(0.0,dn)), 2.0)) * exp(-dn * mix(3.0, 12.0, fract(tr * 37.0))) * (tr - 0.4) * 1.9;
  }
  { let q = parts(u, 3.7, sd + 80.0); let on = lh(q.x, sd + 81.0); bCR = 9.0; if (on < 0.25 + 0.40 * d) { let a0 = lh(q.x, sd + 82.0) * 0.8 - 0.1; let len = 0.7 + 2.2 * lh(q.x, sd + 83.0); let up = select(v - a0, top - a0 - v, on < 0.2); let lean2 = (lh(q.x, sd + 84.0) - 0.5) * 1.1; let du = (q.z - 0.5) * 3.7 - lean2 * (v - 1.0) + 0.16 * bN_[7]; let w = 0.0030 * smoothstep(len, len * 0.3, up) * step(0.0, up); bCR = select(9.0, abs(du), w > 0.0002); c.crack = smoothstep(w + 0.0012, w * 0.4, abs(du)) * smoothstep(0.0, 0.0008, w); } } c.h -= 0.004 * c.crack;
  // spalls: the skin thrown off by rusting bars
  let sp = bN_[9] + 0.05 * bN_[12] - 0.40 + 0.26 * d + 0.05 * smoothstep(top - 0.5, top, y); c.spall = smoothstep(0.0, 0.028, sp);
  if (c.spall > 0.0) { var dp = 0.006 + 0.007 * smoothstep(0.0, 0.15, sp) - 0.004 * smoothstep(0.45, 0.2, bC_[0].x) + 0.003 * bN_[11]; let bu = parts(u + 0.01 * bN_[0], 0.185, sd + 31.0); let bv = parts(v, 0.24, sd + 32.0); let br = min((0.5 - abs(bu.z - 0.5)) * 0.185, (0.5 - abs(bv.z - 0.5)) * 0.24 + 0.003); let q = clamp(br / 0.0065, 0.0, 1.0); c.bar = smoothstep(1.0, 0.75, q) * smoothstep(0.03, 0.07, sp); dp = mix(dp, 0.008 - 0.0065 * sqrt(1.0 - q * q * 0.98), c.bar); c.h = mix(c.h, -dp, c.spall); c.honey *= 1.0 - c.spall; }
  c.h += 0.0004 * bN_[2] + 0.0016 * bN_[11];
  // coats of limewash and oil paint: thick, brittle, curling where they let go
  if (painted) {
    let damp = 0.20 * smoothstep(0.7 + 0.5 * bN_[13], 0.0, y)
             + 0.16 * smoothstep(top - 0.58, top, y) * smoothstep(-0.2, 0.18, bN_[14])
             + 0.14 * smoothstep(0.15, 0.0, bCR) + 0.12 * smoothstep(0.11, 0.0, length(tz)) * step(0.25, tr);
    // Sheets split at the weak points of the coat. Each edge tears
    // independently of the older coat below it.
    let seam = parts(u + v * 0.39, 0.42, sd);
    let strip = parts(v - 0.18 * u, 0.32, sd + seam.x);
    let corner = abs(seam.z - 0.5 + 0.24 * (strip.z - 0.5));
    let split = max(max(corner * 0.79, abs(strip.z - 0.5)), abs(seam.z - strip.z) * 0.52);
    let rag = 0.037 * bN_[2] + 0.043 * bN_[12] + 0.021 * (bC_[1].z - 0.5);
    let lap = smoothstep(0.044,0.002,abs(y - dado(h)));
    let weakness = lap * (0.113 + 0.31 * bN_[3]) + 0.26 * bN_[13] + 0.39 * bN_[10] + 0.16 * bN_[14] + 0.17 * d + damp;
    let e = 0.17 + 0.36 * split - weakness + rag + 0.14 * (lh(strip.x, seam.x + sd) - 0.5);
    c.paint = smoothstep(-0.003, 0.004, e) * (1.0 - c.spall);
    let old = 0.33 - weakness + 0.14 * bN_[11] - rag + 0.04 * strip.z;
    c.under = smoothstep(0.0, 0.009, old) * (1.0 - c.paint) * (1.0 - c.spall);
    let curl = smoothstep(0.025, 0.001, e) * smoothstep(-0.09, 0.22, bN_[15]);
    c.h = mix(c.h, c.h * 0.59 + 0.0045 * c.honey, c.paint)
        + c.paint * (0.0019 + 0.004 * curl) + 0.001 * c.under;
    c.honey *= 1.0 - 0.9 * c.paint;
  }
  // Grit in the render and the grain of sawn shutter boards.
  let pores = smoothstep(0.38, 0.53, bN_[5] + 0.34 * bN_[2]);
  c.h += 0.00023 * bN_[5] - 0.00048 * pores
       + mix(0.00035, 0.00016, c.paint) * bN_[6];
  return c;
}
fn mudk() -> f32 { return smoothstep(0.055, 0.02, bC_[0].y); }
// A receding waterline leaves silt in hollows. The walking line polishes
// the paste and exposes aggregate at its edges.
var<private> driftDust: f32;
var<private> pond: f32;
var<private> tread: f32;
var<private> fracture: f32;
fn siltw() -> f32 { return smoothstep(0.0, 0.014, pond); }
var<private> repairEdge: f32;
var<private> screed: f32;
fn route(p: vec2f, a: vec2f, b: vec2f) -> f32 {
  let d = b-a;
  return length(p-a-d*sat(dot(p-a,d)/max(0.001,dot(d,d))));
}

fn tileLoss(h: Hit, t: vec3f) -> f32 {
  let bedding = lh(floor(h.lp.x/0.584),floor(h.lp.z/0.584) + bS_);
  return step(1.01 - dam(h) * 0.11 - 0.14 * step(0.76,bedding), t.z);
}

fn slab(h: Hit, hit: Hit) {
  let side = h.dim.x - abs(h.lp.x);
  let end = h.dim.z - abs(h.lp.z);
  let panel = max(1.0, round(h.dim.z * 0.65));
  let run = 2.0 * h.dim.z / panel;
  let station = (h.lp.z + h.dim.z) / run;
  let joint = abs(fract(station + 0.5) - 0.5) * run;
  let source = lh(round(station), bS_ + 37.0);
  let angle = 0.26 + 0.82 * lh(floor(station) * 2.0 + sign(h.lp.x), bS_);
  let start = select(-1.0, 1.0, source > 0.5);
  let split = abs(side * angle - joint + min(side, 0.5) * (0.12 * bN_[33] + 0.041 * bN_[32]));
  fracture = max(0.68 * smoothstep(0.006, 0.002, joint),
                 smoothstep(0.006, 0.001, split) * smoothstep(1.54, 0.18, side) * step(0.0, start * h.lp.x));
  let drift = h.mat == 24u;
  let room = (h.mat == 1u || h.mat == 2u) && h.seed >= 0x80000000u;
  let style = h.seed & 15u;
  let stations = vec2f(f32((h.seed >> 24u) & 7u),f32((h.seed >> 27u) & 7u));
  let crossZ = (stations - 4.0) * (h.dim.z / 3.0);
  var hand = select(-1.0,1.0,(h.seed & 256u) == 0u);
  let p = h.lp.xz + vec2f(0.25 * bN_[31] + 0.046 * bN_[32],0.06 * bN_[33]);
  var path = abs(p.x);
  if (room) {
    if (max(stations.x,stations.y) > 0.0) {
      hand = select(-1.0,1.0,stations.y == 0.0 || (stations.x > 0.0 && stations.x < stations.y));
    }
    let door = vec2f(0.0,-h.dim.z);
    let counter = vec2f(hand * (h.dim.x-1.04),0.19*h.dim.z);
    var work = vec2f(0.0,h.dim.z - 0.64);
    if (style == 3u) {
      work = select(counter,vec2f(0.0,h.dim.z-1.57),h.dim.x>h.dim.z);
    }
    if (style == 5u) { work = counter; }
    if (style == 8u && h.dim.x>2.58 && h.dim.z>3.0) {
      work = vec2f(-hand*min(0.71,0.22*h.dim.x),h.dim.z-1.28);
    }
    let longMess = h.dim.z>h.dim.x*1.16 && h.dim.x>1.97 && max(stations.x,stations.y)==0.0;
    if (style == 12u) {
      work = select(vec2f(hand*0.18,h.dim.z-2.12),vec2f(-hand*0.64,h.dim.z-1.1),longMess);
    }
    path = select(route(p,door,work),99.0,(h.seed & 0x40000000u) != 0u);
    if (stations.x > 0.0) { path = min(path,route(p,vec2f(-h.dim.x,crossZ.x),vec2f(0.0,crossZ.x))); }
    if (stations.y > 0.0) { path = min(path,route(p,vec2f(h.dim.x,crossZ.y),vec2f(0.0,crossZ.y))); }
    if (max(stations.x,stations.y)>0.0) {
      path = min(path,route(p,vec2f(0.0,max(crossZ.x,crossZ.y)),work));
      if (min(stations.x,stations.y)>0.0) { path = min(path,route(p,vec2f(0.0,crossZ.x),vec2f(0.0,crossZ.y))); }
    }
    if (style == 12u) {
      let serving = vec2f(-hand*(h.dim.x-0.58),h.dim.z-1.08);
      path = min(path,route(p,work,serving));
    }
  }
  if (hit.mat == 41u) {
    let across = abs(hit.lp.z + 0.15 * bN_[31] + 0.063 * bN_[32]);
    path = min(path,across);
  }
  let scuff = 0.21*bN_[33] + 0.082*bN_[32] + 0.067*bN_[34];
  tread = smoothstep(0.51,0.23,path + scuff);
  // Cut out the failed corner of a pour and tamp a fresh screed flush.
  let bound = max(side - (0.56 + source),joint - 0.29 - source * 0.66) + 0.038*bN_[32] + 0.016*bN_[34];
  let patched = f32(room && style != 4u && style != 5u && source>0.34 && start*h.lp.x>0.0);
  repairEdge = patched * smoothstep(0.009,0.001,abs(bound));
  screed = patched * smoothstep(0.002,-0.003,bound);
  fracture = max(repairEdge,fracture * (1.0 - screed));
  let grain = 0.31 * bN_[34] + 0.24 * bN_[5];
  let sweep = smoothstep(1.2,0.0,h.lp.z + h.dim.z) * smoothstep(1.12,0.0,abs(h.lp.x));
  let lee = select(0.144,0.235,room) + 0.39 * dam(h) + 1.02 * bN_[30] + 0.21 * bN_[32]
          + 0.27 * bN_[33] - 0.23 * sweep;
  let bank = lee - min(side,end) + 0.52 * smoothstep(1.65,0.0,side + end) - 0.93 * tread;
  driftDust = smoothstep(-0.05,0.12,bank + grain) * (0.39 + 0.61 * sat(bank * 2.1 + grain));
  let corner = hand * h.lp.x / max(0.2,h.dim.x) + 0.58 * h.lp.z / max(0.25,h.dim.z);
  let outfall = select(0.18 * corner, -0.29 * hand * h.lp.x / h.dim.x, drift);
  let flood = max(h.tag.y,select(0.11 * dam(h),0.52,drift));
  pond = 0.39 * bN_[30] + 0.045 * bN_[32] + 0.027 * grain + outfall
       + 0.34 * flood - 0.293 - 0.11 * tread;
  if (flood < 0.08 || h.mat == 4u) { pond = -1.0; }
}
// A large, fractured shoulder and a matrix of screenings between sleepers.
fn ballast(p: vec3f, h: Hit) -> vec4f {
  pebbles(p * vec3f(22.0, 24.0, 27.0), p * 61.0, 2);
  let chip = smoothstep(0.015, 0.31, bC_[0].y) * (0.29 + 0.71 * bC_[0].z);
  let grit = smoothstep(0.024, 0.28, bC_[1].y) * bC_[1].z;
  let oil = smoothstep(0.55, 0.18, abs(h.lp.x) + 0.16 * bN_[67]) * smoothstep(-0.38, 0.18, bN_[60]);
  let grey = vec3f(0.373, 0.35, 0.312) * (0.52 + 0.59 * chip + 0.38 * grit + 0.29 * bN_[62] + 0.33 * bN_[67]);
  return vec4f(srgb(grey * (1.0 - 0.52 * oil)), 0.013 * chip + 0.005 * grit + 0.005 * bN_[60]);
}
// Three families of discontinuities persist across broken blocks.
// The cave column, slip planes, joint sets and colours from caverns.src.wgsl.
// Keep this in step with strata.rs, which estimates debris from the same beds.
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
// Interpolate to the neighbouring bed as in strata::relief.
fn relief(q: f32) -> f32 {
  let b = bedAt(q);
  let up = b.hi - q < q - b.lo;
  let a = max(min(b.hi - q, q - b.lo),0.0);
  let t = min(b.hi - b.lo,0.9);
  if (a > 0.5*t) { return b.r; }
  let c = bedAt(select(b.lo - 0.004,b.hi + 0.004,up));
  lm_B = b;
  let tc = min(c.hi - c.lo,0.9);
  let v = (b.r*tc + c.r*t)/(t+tc);
  return mix(v,b.r,smoothstep(0.0,0.5*t,a));
}
// faults: the country is broken into long blocks that slipped. x = how far this block went, y = metres to the break
var<private> lm_Q: vec4f; var<private> lm_O: f32;
fn fault(p: vec3f) -> vec2f { let far = lm_Q.w - 1.05 * distance(p, lm_Q.xyz); if (far > 0.5) { return vec2f(lm_O, far); } var o = 0.0; var d = 99.0; for (var k = 0; k < 2; k++) { let t = 0.68 + 1.47 * f32(k); let s = dot(p, vec3f(cos(t), 0.24 - 0.44 * f32(k), sin(t))); let c = split(s, 0.0, 88.0 + 47.0 * f32(k), 0.0, 31.0 + f32(k)); o += (cp(vec3f(c.x, 41.0 + f32(k), 7.0)).x - 0.5) * (2.6 + 1.6 * f32(k)); d = min(d, min(s - c.y, c.z - s)); } lm_Q = vec4f(p, d); lm_O = o; return vec2f(o, max(d, 0.0)); }
fn lay(p: vec3f) -> f32 { return p.y + 0.07 * p.x - 0.045 * p.z; }
fn joint(p: vec3f, w1: f32, w2: f32, w3: f32, on: f32, m: f32) -> vec3f {
  var best = vec3f(9.0, 0.0, 0.0); let w = p + 0.06 * vec3f(w1, 0.0, w2) + 0.007 * w3;
  for (var k = 0; k < 2; k++) { let t = 0.75 + f32(k) * 1.31 ; let n = normalize(vec3f(cos(t), 0.10 - 0.22 * f32(k), sin(t))); let g = 1.9 + 0.9 * f32(k); let s = dot(w, n) / g; let i = floor(s); for (var j = -1.0; j < 1.5; j += 1.0) { let c = i + j; let r = h33(vec3f(c, f32(k), 5.0)); let r2 = cp(vec3f(c, f32(k) + 20.0, m)); let d = abs(s - c - r.x) * g; let u = smoothstep(0.0, 0.3, on * select(1.0, -1.0, r.z > 0.5) + 0.05) * r.y * step(r2.x, 0.72); if (d < best.x && u > 0.04) { best = vec3f(d, u, r2.y); } } }
  return best;
}
const ROCC = array<vec3f, 18>(vec3f(0.655, 0.615, 0.54), vec3f(0.58, 0.54, 0.47), vec3f(0.50, 0.49, 0.465), vec3f(0.325, 0.305, 0.285), vec3f(0.475, 0.41, 0.325), vec3f(0.605, 0.57, 0.50), vec3f(0.59, 0.52, 0.425), vec3f(0.60, 0.55, 0.47), vec3f(0.655, 0.62, 0.55), vec3f(0.50, 0.425, 0.34), vec3f(0.43, 0.335, 0.265), vec3f(0.465, 0.37, 0.295), vec3f(0.56, 0.53, 0.475), vec3f(0.615, 0.565, 0.49), vec3f(0.665, 0.64, 0.59), vec3f(0.74, 0.735, 0.715), vec3f(0.33, 0.31, 0.295), vec3f(0.60, 0.70, 0.755));
fn ownC(b: Bed) -> vec3f { return srgb(ROCC[b.rock]) * (0.84 + 0.32 * b.h); }

fn cleavage(p: vec3f) -> vec3f {
  let q = lay(p) + fault(p).x + 4.0 * gn(vec3f(p.x * 0.007,0.0,p.z * 0.007) + 3.5)
        + 0.10 * gn(p * 0.17) + 0.009 * bN_[45] + 0.004 * bN_[51];
  let b = bedAt(q);
  let j = joint(p,bN_[45],bN_[51],bN_[49],bN_[45],b.m);
  let splitBed = min(q-b.lo,b.hi-q);
  let parting = smoothstep(0.014,0.001,splitBed) * sat(0.54 + bN_[45] + 0.41*bN_[51]);
  // Thin weak partings between competent layers. End them at the parent bed.
  let sheet = parts(q + 0.012*bN_[45], 0.09 + 0.14*b.h, b.m + 5.0*b.b);
  let shale = smoothstep(0.015,0.001,sheet.y) * smoothstep(0.01,0.05,splitBed)
            * sat(0.47 - 2.2*b.r + bN_[51] - 0.33*bN_[45]);
  let fissure = smoothstep(0.017,0.001,j.x) * j.y;
  return vec3f(max(parting,fissure),b.h,shale);
}
fn dryw() -> f32 { return smoothstep(0.02, 0.22, bN_[31]); }
fn gritk() -> f32 { return step(0.78,bC_[1].z) * smoothstep(0.17 + 0.12 * bN_[34],0.04,bC_[1].x + 0.09 * bN_[5]); }
fn floorset(p: vec3f, h: Hit, hit: Hit, b: u32) { fill(30u, b); fill(5u, 6u); slab(h,hit); pebbles(vec3f(p.x, 0.0, p.z) * 9.5 + 0.22 * vec3f(bN_[32], 0.0, -bN_[32]), p * 23.0, 2); }
fn paintstyle(h: Hit) -> bool { let s = h.seed & 15u; return h.mat != 4u && s != 0u && s != 6u && s != 9u; }
fn tile(u: f32, v: f32, w: f32, sd: f32) -> vec3f { let q = vec2f(u, v) / w; let i = floor(q); let f = q - i; let e = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) * w; let r = lh(i.x * 131.0 + i.y, sd + 3.0); return vec3f(e, r, fract(r * 61.7)); }
// x runs with the grain
fn grain(h: Hit) -> vec3f { let d = h.dim; var q = h.lp; if (d.x >= d.y && d.x >= d.z) { q = h.lp.xyz; } else if (d.y >= d.z) { q = h.lp.yxz; } else { q = h.lp.zyx; } return q; }
// instrument front: height, dark hole, white dial, needle
fn instr(h: Hit) -> vec4f {
  if (h.lp.z < h.dim.z - 0.02) { return vec4f(0.0); } let r = h.seed; let big = r % 3u; let w = select(0.034, 0.17, big == 0u); let q = (h.lp.xy + h.dim.xy) / w; let i = floor(q); let f = (q - i - 0.5) * w; if (any(h.lp.xy + h.dim.xy - (i + 1.0) * w > vec2f(0.0)) || any(2.0 * h.dim.xy < (i + 1.0) * w)) { return vec4f(0.0); } let k = hashv(r, u32(i.x) * 31u + u32(i.y)); let d = length(f);
  if (big == 0u) { if (k < 0.45) { let a = (k * 2.2 - 0.5) * 2.2; let nd = abs(dot(f, vec2f(cos(a), -sin(a)))); let on = f32(dot(f, vec2f(sin(a), cos(a))) > -0.01); return vec4f(0.012 * smoothstep(0.066, 0.063, d) * smoothstep(0.052, 0.055, d) + 0.004 * smoothstep(0.066, 0.063, d), 0.0, smoothstep(0.053, 0.051, d), max(smoothstep(0.0014, 0.0008, nd) * on * step(d, 0.042), step(abs(d - 0.043), 0.004) * step(0.6, fract(atan2(f.y, f.x) * 4.5)))); } if (k < 0.75) { return vec4f(0.014 * smoothstep(0.026, 0.022, d), smoothstep(0.027, 0.024, d) * 0.8, 0.0, 0.0); } return vec4f(-0.012 * smoothstep(0.018, 0.016, d), smoothstep(0.018, 0.016, d), 0.0, 0.0); }
  if (k < 0.12) { return vec4f(0.0); } return vec4f(0.003 * smoothstep(0.0085, 0.0075, d) - 0.012 * smoothstep(0.0046, 0.004, d), smoothstep(0.0046, 0.004, d), 0.0, 0.0);
}
// Clamp deep relief to the shadow tolerance.
fn scene_micro(p: vec3f, n: vec3f, h: Hit) -> f32 { let r = micro(p, n, h); return select(r, -0.005 - 0.0045 * (1.0 - exp((r + 0.005) / 0.0045)), r < -0.005); }
fn setup(p: vec3f, h: Hit) { bP_ = p; bS_ = f32(h.seed % 89u); }
fn wall(p: vec3f, h: Hit, a: Pl) { bU_ = a.u; bV_ = a.v; bY_ = a.y; bS_ = floor(rn(h, 1u) * 997.0); }
fn tiled(a: Pl, s: u32) -> bool { return s == 5u && a.y < 1.65 && a.face != 2u && a.face != 1u; }
fn tileoff(h: Hit) -> f32 { return 1.0 - 0.02 - (0.35 + 0.6 * dam(h)) * smoothstep(0.12, 0.42, bN_[37] + 0.12 * smoothstep(0.5, 0.0, bY_)); }
fn drill(p: vec3f, h: Hit, y: f32) -> f32 { let a = atan2(max(y - 1.0, 0.0), h.lp.x) * 1.6 + min(y, 1.0) * sign(h.lp.x); let b = parts(a, 0.55, f32(h.seed % 977u)); bBX_ = b.x; bV_ = h.lp.z; return abs(b.z - 0.5) * 0.55; }
// paint holds best in the open field
fn sound(h: Hit) -> f32 { let q = max(h.dim - abs(h.lp), vec3f(0.0)); var e = q.x + q.y + q.z - max(q.x, max(q.y, q.z)) - min(q.x, min(q.y, q.z)); if (abs(h.dim.x - h.dim.z) < 0.001) { e = q.y; } let size = max(h.dim.x, max(h.dim.y, h.dim.z)); return 0.34 * smoothstep(0.0, min(0.16, size * 0.5), e) + 0.12 * smoothstep(-h.dim.y, -h.dim.y + 0.35, h.lp.y) - 0.16; }
fn isMetal(m: u32) -> bool {
  return m == 5u || m == 6u || (m >= 31u && m <= 35u) || m == 40u;
}
struct Finish { colour: vec3f, relief: f32, rough: f32 }
fn metalSkin(h: Hit, n: vec3f) -> Finish {
  fill(76u, 81u);
  let m = h.mat;
  let wet = f32((h.seed >> 8u) & 15u) / 15.0;
  let above = bP_.y - select(h.tag.y, -h.tag.y, (h.seed & 4096u) != 0u);
  let foot = smoothstep(0.15 + 0.34 * wet, 0.0, above + 0.16 * bN_[77]) * step(-0.4, above);
  let age = 0.26 * dam(h) + 0.47 * wet;
  let dye = rn(h, 37u);
  let grit = bN_[79];
  let scale = 0.49 * bN_[78] + 0.33 * grit;
  let runoff = bN_[80] + 0.22 * bN_[77];
  let iron = vec3f(0.205, 0.19, 0.169) * (0.93 + 0.37 * bN_[76] + 0.31 * scale);
  let oxide = mix(vec3f(0.232, 0.173, 0.132), vec3f(0.48, 0.263, 0.134),
                  sat(wet * (0.47 + foot + runoff + scale)));
  var q = h.dim - abs(h.lp);
  var seam = 0.0;
  if (m == 31u && h.tag.x>1.5 && h.lp.z>0.0) {
    let pitch = 2.0*h.dim.x/h.tag.x;
    let cell = fract((h.lp.x+h.dim.x)/pitch);
    q.x = pitch * min(cell,1.0-cell);
    seam = smoothstep(0.008,0.002,q.x);
  }
  let edge = max(0.0, q.x + q.y + q.z - max(q.x,max(q.y,q.z)) - min(q.x,min(q.y,q.z)));
  // Cylinders wear at unions and exposed crowns. A thin tube's
  // bounding box has no corners on the actual metal.
  let tube = abs(h.dim.x-h.dim.z)<0.0001 && h.dim.y>1.2*h.dim.x;
  let rim = smoothstep(0.032,0.0,select(edge,q.y,tube));
  let heel = smoothstep(0.19+0.25*dye,0.02,above + 0.196*bN_[77]) * step(-0.25,above);
  let crest = smoothstep(0.25,0.92,n.y);
  let grip = smoothstep(0.43,0.11,abs(above - 1.08 + 0.18*bN_[77]));
  let rubbed = smoothstep(0.15,0.27,bN_[76] + 0.46*bN_[77] + 0.17*grit)
             * max(crest,grip) * (1.0 - 0.72*wet);
  // Impacts at the kick plate and trolley rail cut a horizontal scar.
  // The rain of oxide below it follows gravity in world space.
  let kick = smoothstep(0.17,0.02,abs(above - 0.165 + 0.095 * bN_[77]));
  let strike = max(kick, smoothstep(0.072,0.008,abs(above - 0.79 + 0.054 * bN_[77])));
  let nick = strike * smoothstep(0.06,0.25,scale + 0.18 * bN_[77] + 0.18 * rim);
  let leak = smoothstep(0.10,0.46,wet * 0.38 + bN_[76] - 0.06);
  let bleed = leak * smoothstep(0.13,0.44,runoff + 0.21 * grit) * (1.0 - abs(n.y));
  var b = iron;
  var relief = 0.00027 * grit;
  var r = 0.66;
  if (m == 35u) {
    let polish = max(rubbed,smoothstep(-0.24,0.71,n.y + 0.44*bN_[76] - wet*0.29));
    b = mix(iron,vec3f(0.536,0.524,0.487),polish);
    r = 0.47 - 0.28 * polish;
    relief *= 0.23;
  } else if (m == 34u) {
    b = vec3f(0.414,0.423,0.412) * (0.92 + 0.29 * scale + 0.21 * bN_[77]);
    b = mix(b, vec3f(0.556,0.548,0.51), smoothstep(0.38,0.53,age + scale - 0.22));
    b = mix(b, oxide, smoothstep(1.23,1.38,foot * wet + age + scale));
  } else if (m == 32u || m == 33u || m == 40u) {
    let heat = smoothstep(0.58,0.13,abs(above - 0.51 + 0.17 * bN_[76]));
    let paint = smoothstep(0.0,0.065,0.39 - age - 0.21 * rim - 0.22 * bleed - 0.41 * nick + 0.28 * bN_[76] + 0.25 * scale);
    b = mix(iron, vec3f(0.243,0.303,0.272), paint);
    if (m == 33u) { b = mix(iron, vec3f(0.374,0.258,0.216), heat * (0.88 + 0.34 * bN_[77])); }
    relief += 0.00068 * scale + paint * 0.00051;
    r = 0.73 - paint * 0.23;
    if (m == 40u) {
      let stepSize = 1.6 * h.dim.y / max(1.0,h.tag.x);
      let along = h.lp.y / stepSize + 0.5 * h.tag.x;
      let rib = smoothstep(0.019,0.008,abs(fract(along) - 0.5) * stepSize)
              * smoothstep(0.82,0.78,abs(h.lp.y) / h.dim.y);
      relief += rib * 0.014;
      let chip = smoothstep(0.34,0.46,0.24 * rib + 0.27 * nick + 0.48 * bleed + scale);
      b = mix(b * (0.94 + 0.11 * rib),oxide,chip);
      relief -= chip * 0.0013;
    }
  } else {
    var failure = 0.78 * age + 0.43 * rim + 0.52 * foot + 0.36 * bleed
                + 0.52 * scale + 0.23 * bN_[76] + 0.31 * bN_[77] + 0.48 * nick;
    var coat = mix(vec3f(0.285,0.315,0.299), vec3f(0.432,0.432,0.382), dye);
    if (m == 31u) {
      let bottom = h.dim.y + h.lp.y;
      let screw = vec2f(q.x - 0.038, q.y - 0.042);
      let head = smoothstep(0.010,0.007,length(screw));
      let stain = smoothstep(0.018,0.001,abs(screw.x + 0.018 * runoff)) *
                  smoothstep(0.39,0.01,h.dim.y - h.lp.y) * step(0.04,h.dim.y - h.lp.y);
      let base = smoothstep(0.23,0.0,bottom + 0.12 * runoff);
      failure += 0.61 * base + 0.44 * stain + 0.68 * head - 0.10;
      coat = mix(vec3f(0.356,0.404,0.371),vec3f(0.46,0.472,0.443),0.25 + dye * 0.32);
      coat *= 1.0 - 0.31 * stain;
      relief += 0.003 * head;
    }
    if (m == 5u || m == 6u) {
      let collar = max(rim,smoothstep(0.10,0.017,abs(q.y + 0.058*bN_[77])));
      let contact = max(0.77*heel,0.45*collar + 0.23*strike);
      failure = 0.24 + 0.47*age + contact + 0.36*bleed
              + 0.43*scale + 0.36*bN_[77] + 0.34*bN_[76];
      coat = mix(vec3f(0.242,0.296,0.257),vec3f(0.53,0.547,0.465),dye);
    }
    let lost = smoothstep(0.774,0.82,failure);
    let blister = smoothstep(0.066,0.0,abs(failure - 0.754));
    if (m == 6u) { coat = mix(iron*1.21,coat,0.33); }
    b = mix(coat * (0.97 + 0.19 * bN_[76] + 0.084 * runoff + 0.19 * scale), oxide, lost);
    if (m == 5u || m == 6u) {
      let rust = mix(vec3f(0.274,0.154,0.082),vec3f(0.53,0.281,0.139),
                     sat(0.28 + 0.37*heel + 0.38*wet + 0.81*scale + 0.33*runoff));
      let bare = max(grip*rim,rubbed) * smoothstep(0.38,0.76,failure);
      b = mix(b,rust * (0.88+0.42*grit),lost);
      b = mix(b,vec3f(0.52,0.506,0.45),bare);
      r = mix(0.62 + 0.21*lost,0.23,bare);
    }
    b *= 1.0 - 0.77 * seam;
    relief -= 0.006 * seam;
    relief += 0.0014 * blister + lost * (0.0017 * scale - 0.00086);
    if (m == 31u) { r = 0.46 + 0.26*lost; }
  }
  if (m != 35u) {
    let grease = smoothstep(0.53,0.97,n.y) * (0.56 + 0.56 * bN_[77] + 0.29 * grit);
    b = mix(b,oxide,0.57 * bleed * wet);
    b *= 1.0 - 0.39 * grease;
    r = mix(r,0.42,grease);
  }
  return Finish(srgb(b * (1.0 + 0.11 * grit)), relief, r);
}

fn wood(h: Hit) { bG_ = grain(h); bAN_ = atan2(bG_.y, bG_.z); }
fn rockcells(p: vec3f) {
  let w = 0.10 * vec3f(bN_[45], -bN_[45], bN_[45]);
  pebbles(p * vec3f(8.5, 11.0, 7.0) + w * 1.5, p * 31.0 + w * 4.0, 2);
}
// broken stone lies where it was tipped; between, clay has come up through it, and the middle is trodden down
fn tipped(h: Hit) -> f32 { return bN_[54] * 1.6 + 0.35 * bN_[45] + 0.12 - 0.35 * exp(-h.lp.x * h.lp.x * 6.0); }
fn stones(t: f32) -> f32 { let a = smoothstep(0.80 - 0.7 * t, 0.98 - 0.7 * t, bC_[0].z); let b = smoothstep(0.42 - 1.2 * t, 0.62 - 1.2 * t, bC_[1].z); return 0.020 * a * smoothstep(0.02, 0.10 + 0.25 * fract(bC_[0].z * 17.0), bC_[0].y) * (0.4 + 0.6 * fract(bC_[0].z * 7.0)) + 0.0065 * b * smoothstep(0.02, 0.3, bC_[1].y) * (0.3 + 0.7 * fract(bC_[1].z * 7.0)); }
// Below the spring, alternate headers with stretchers. Close the ring at
// the crown with an integer number of courses. The end wall has its own bond.
struct Course { relief: f32, colour: vec3f, wet: f32 }
fn courses(h: Hit) -> Course {
  let stone = h.mat == 25u;
  let infill = h.mat == 17u;
  let freight = (h.seed & 15u) == 9u;
  let early = (h.seed & 0x1000000u) != 0u;
  let pitch = select(0.075, 0.161, stone);
  let y = select(h.lp.y, h.lp.y + h.dim.y, infill);
  let sp = h.dim.y - h.tag.x;
  let back = abs(h.lp.z) > h.dim.z - 0.012;
  let ring = !infill && !back && y > sp;
  let rad = 0.5 * (h.dim.x + h.tag.x);
  let sweep = atan2(max(0.0, y - sp) / max(h.tag.x, 0.01), max(0.001, abs(h.lp.x) / h.dim.x));
  // Courses return to the line at the spring and close with a cut row.
  let arc = max(0.01,1.570796 * rad);
  let count = floor(arc / pitch + 0.28);
  let closing = max(0.0,count - 1.0) * pitch;
  let v = select(y - sp,sweep * rad,ring);
  let u = select(h.lp.z,h.lp.x,back);
  let hand = bS_ + 17.0 * sign(h.lp.x) * f32(!back);
  let pin = smoothstep(0.0,0.16,abs(v)) * select(1.0,smoothstep(arc,arc - 0.16,v),ring);
  let wave = sin(1.68 * u + hand + 1.73 * v) * sin(6.7 * v + bS_);
  let bed = v + pin * (0.009 * wave + 0.026 * bN_[75] + 0.009 * bN_[67] + 0.004 * bN_[63]);
  let row = floor(min(bed,select(bed,closing,ring)) / pitch + 0.00001);
  let base = row * pitch;
  let high = select(base + pitch,arc,ring && row >= count - 1.0);
  let head = !stone && early && !ring && fract(row * 0.5) > 0.1;
  let unit = select(select(0.225,0.1125,head),0.34,stone);
  let run = u + unit * fract(row * 0.5) + 0.048 * (lh(row,hand) - 0.5)
            + 0.028 * bN_[75] + 0.007 * bN_[63] + 0.002 * bN_[62];
  // The two faces on a joint share one displaced edge.
  let t = run / unit;
  let i = floor(t);
  let sd = hand + row * 7.0;
  let j = i + 0.18 * (lh(i,sd) - 0.5);
  let k = i + 1.0 + 0.18 * (lh(i + 1.0,sd) - 0.5);
  let col = i + select(select(0.0,1.0,t >= k),-1.0,t < j);
  let mid = t - col - 0.5;
  let id = lh(col,sd + 3.0);
  let burn = lh(col,sd + 4.0);
  let splitUnit = !stone && !head && burn < 0.072;
  let ends = min(abs(t - j),abs(t - k)) * unit;
  let perp = select(ends,min(ends,abs(mid) * unit),splitUnit);
  let tilt = (id - 0.5) * 0.007 * mid * pin;
  let bedEdge = min(bed - base,high - bed) + tilt + 0.0016 * bN_[62];
  let seam = min(perp,bedEdge);
  let hard = smoothstep(0.17,0.71,burn + 0.23 * mid - 0.31 * bN_[60]);
  let sand = bN_[64] + 0.37 * bN_[65] + 0.49 * bN_[5];
  let grain = mix(sand * 1.15 + 0.47 * bN_[62], 0.71 * sand + 0.33 * bN_[65],hard);
  let seep = smoothstep(0.085,0.38,bN_[74] + 0.25 * h.tag.y + 0.18 * bN_[67]);
  let tide = y - 0.29 - h.tag.y * 0.47 - 0.25 * bN_[75] - 0.14 * bN_[67] - 0.061 * bN_[60];
  let foot = smoothstep(0.076,-0.14,tide);
  let saltBand = smoothstep(0.063,0.006,abs(tide - 0.046 + grain * 0.038));
  let flow = bN_[66] + 0.54 * bN_[61] + 0.21 * bN_[62];
  let salts = max(saltBand * smoothstep(-0.1,0.09,bN_[67] + grain * 0.46),
    seep * smoothstep(0.26,0.33,flow + 0.23 * grain + 0.11 * bN_[60]) * smoothstep(0.0,0.2,sp - y));
  let repair = smoothstep(0.32,0.36,bN_[75] + 0.13 * id - 0.15 * dam(h));
  let wear = 0.34 * dam(h) + 0.37 * seep + 0.22 * foot - 0.34 * repair;
  let washout = smoothstep(0.04,0.42,wear + bN_[67] - 0.17);
  let corner = max(0.0,0.016 - max(perp,bedEdge));
  let broken = max(0.0,0.026 * (bN_[60] + 0.37 * grain + wear - 0.53) + 0.54 * corner);
  let spread = smoothstep(0.19,0.38,bN_[67] + 0.31 * repair - 0.46 * washout);
  let width = 0.0048 + 0.0021 * bN_[63] + 0.0016 * grain + 0.006 * spread + broken;
  let face = smoothstep(width - 0.0008,width + 0.0008,seam);
  let scab = smoothstep(0.48,0.69,wear + 0.17 * id + 0.34 * bN_[60] + 0.096 * grain + 0.26 * bN_[67]);
  let firing = sat(0.31 + 0.52 * id + 0.32 * mid + 0.44 * bN_[60] + 0.43 * bN_[67] - 0.19 * hard);
  var clay = mix(vec3f(0.224,0.175,0.151), vec3f(0.438,0.309,0.237), firing);
  clay += (burn - 0.5) * vec3f(0.038,0.089,0.097);
  clay = mix(clay,vec3f(0.337,0.245,0.202) * (0.86 + 0.38 * id),repair);
  if (stone) { clay = vec3f(0.456,0.425,0.38) * (0.78 + 0.43 * id); }
  let spot = smoothstep(0.594,0.692,grain + 0.17 * bN_[62] - 0.32 * burn + 0.11 * bN_[67]);
  clay *= 1.0 + 0.16 * grain - 0.36 * spot + scab * (0.82 * grain - 0.21);
  let lime = mix(vec3f(0.303,0.275,0.241),vec3f(0.245,0.213,0.189),washout);
  var tone = mix(lime * (0.94 + 0.23 * repair + 0.46 * sand),clay,face);
  // Earlier lamps hung at midspan. The plume spreads under the crown.
  let lamp = f32(early && ring) * smoothstep(1.31,0.16,abs(h.lp.z) + 0.34 * bN_[67])
           * smoothstep(0.94,0.11,abs(h.lp.x));
  let soot = smoothstep(sp - 0.26,h.dim.y,y + 0.4 * bN_[67])
           * (select(0.21,0.28,freight) + 0.18 * smoothstep(0.08,0.32,bN_[74]) + 0.23 * lamp);
  tone *= (1.0 - soot) * (1.0 - 0.41 * foot - 0.16 * seep) * (1.0 + 0.41 * bN_[74]);
  tone = mix(tone,vec3f(0.65,0.623,0.544),salts * (0.53 + 0.43 * grain));
  // Lime survives in the pores of the cooler faces and under the spring.
  let coat = smoothstep(0.31,0.49,bN_[75] + 0.48 * bN_[67] + 0.17 * sand
           + 0.092 * (1.0-hard) - 0.17 * washout) * (1.0 - foot) * (1.0 - soot);
  tone = mix(tone,vec3f(0.59,0.558,0.481),0.39 * coat);
  let recess = 0.0028 * (id - 0.5) + 0.002 * mid * (burn - 0.5);
  // The colour stops at a sharper edge than the worn arris.
  let rounded = smoothstep(width - 0.003,width + 0.004 + 0.003 * washout,seam);
  let joint = -0.00084 - 0.0024 * washout + 0.0011 * spread;
  let depth = mix(joint,recess - scab * (0.004 + 0.003 * grain),rounded);
  return Course(depth + 0.0011 * bN_[62] + 0.00063 * mix(sand,grain,rounded) + 0.002 * salts,
      srgb(max(vec3f(0.067),tone)), sat(0.69 * foot + 0.44 * seep + soot - salts));
}
// Small precast sections came out of steel moulds. They have a sand
// finish and blowholes but no shutter courses or wall paint.
fn precast(h: Hit) -> bool {
  return h.mat == 4u && min(min(h.dim.x, h.dim.y), h.dim.z) < 0.17;
}
fn castingSkin() -> f32 {
  fill(5u, 6u);
  fill(33u, 35u);
  return smoothstep(0.34, 0.47, bN_[34] + 0.31 * bN_[5]);
}
// Clipped by the actual slab, at bolted feet, pipe unions and dragged skids.
struct Fallout { colour: vec3f, height: f32, rough: f32, coverage: f32 }
fn floorMark(h: Hit) -> Fallout {
  fill(76u,80u);
  let q = h.lp.xz / h.dim.xz;
  let grain = bN_[79] + 0.76 * bN_[78];
  let d = length(q) + 0.56 * bN_[77] + 0.24 * grain;
  let field = smoothstep(0.75,0.67,d);
  let rim = smoothstep(0.072,0.012,abs(d - 0.67));
  var coverage = field;
  var b = vec3f(0.527,0.47,0.389) * (1.0 + 0.39 * grain);
  var height = 0.012 * sat(1.0 - d) + 0.0034 * grain;
  var rough = 0.87;
  if (h.mat == 36u) {
    let wet = smoothstep(-0.034,-0.049,h.lp.y + 0.011 * bN_[77]);
    b = mix(vec3f(0.284,0.247,0.203),vec3f(0.152,0.142,0.107),wet) * (0.94 + 0.41 * grain);
    rough -= 0.21 * wet;
    height = 0.003 * grain + 0.005 * bN_[77];
  } else if (h.mat == 37u) {
    coverage = max(field,rim);
    b = vec3f(0.321,0.261,0.187) * (1.0 + 0.42 * grain);
    b = mix(b,vec3f(0.669,0.638,0.53),rim);
    height = 0.0025 * rim + 0.001 * grain;
  } else if (h.mat == 38u) {
    let drag = select(q,q.yx,h.dim.x > h.dim.z);
    let line = abs(abs(drag.x + 0.019 * bN_[77] - 0.12 * drag.y) - 0.48);
    let groove = smoothstep(0.088,0.009,line) * smoothstep(0.97,0.53,abs(drag.y) + 0.27 * grain);
    coverage = groove;
    height = -0.004;
    b = vec3f(0.228,0.19,0.15);
    rough -= 0.46 * groove;
  }
  let guard = smoothstep(1.0,0.92,max(abs(q.x),abs(q.y)));
  return Fallout(srgb(b),height,rough,coverage * guard);
}
fn acrossPart(h: Hit) -> bool {
  let d = h.dim-abs(h.lp);
  let side = select(1u,2u,h.lp.x>0.0);
  // A bevel inside all six joint planes is itself a new break.
  return min(d.x,min(d.y,d.z))>0.035 || (d.x<min(d.y,d.z) && (u32(h.tag.x)&side)!=0u);
}
fn toe(margin: f32) -> f32 {
  return 0.75*smoothstep(0.32,0.051,margin+0.14*bN_[45])+0.84*bN_[45]-0.28;
}
fn micro(p: vec3f, n: vec3f, hit: Hit) -> f32 {
  let h = substrate(hit);
  setup(p, h); let m = h.mat;
  if (m == 36u) { return floorMark(h).height; }
  if (isMetal(m)) { return metalSkin(h, n).relief; }
  if (precast(h)) {
    let hole = castingSkin();
    return 0.00036 * bN_[5] + 0.0008 * bN_[34] + 0.0016 * bN_[33] - 0.002 * hole;
  }
  if (m == 1u || m == 2u || m == 4u || ((m == 24u || m == 25u) && n.y > 0.7)) { let a = place(h, n); let s = select(h.seed & 15u, 0u, m == 4u);
    if (a.face == 1u) { floorset(p, h, hit, 35u); if (m == 4u) { return 0.0015 * bN_[33] + 0.0005 * bN_[34] + 0.004 * gritk() * smoothstep(0.0, 0.4, bN_[31]); } let w = siltw(); let d = dryw() * w; var b = driftDust * (0.009 + 0.006 * bN_[32] + 0.002 * bN_[34]) + 0.00039 * bN_[5] + 0.0022 * bN_[33] + 0.0011 * bN_[34] - 0.006 * fracture - 0.0038 * tread + screed * (0.004 + 0.001 * bN_[32]); if (s == 5u || s == 4u) { let t = tile(h.lp.x, h.lp.z, 0.146, 1.0); b += 0.0016 * smoothstep(0.0012, 0.003, t.x) + (t.y - 0.5) * 0.0014 - 0.009 * tileLoss(h,t); } let level = mix(b, 0.003 + min(0.014,0.067 * max(0.0,pond)) - 0.006 * mudk() * d - 0.0016 * smoothstep(0.05, 0.16, bC_[0].y) * d + 0.0004 * bN_[34], w) + 0.004 * gritk() * smoothstep(-0.1, 0.4, bN_[31]);
      if (isDeposit(hit.mat) && hit.mat != 41u) {
        let mark = floorMark(hit);
        return level + mark.coverage * mark.height;
      }
      return level;
    }
    wall(p, h, a); if (tiled(a, s)) { fill(37u, 38u); let t = tile(a.u, a.y, 0.152, bS_); if (t.z < tileoff(h)) { return 0.009 + 0.0022 * smoothstep(0.0008, 0.0035, t.x) + (t.y - 0.5) * 0.0008; } return 0.0012 * sin(a.y * 420.0); }
    return concrete(h, p, a.y, a.top, dam(h), paintstyle(h), true, false).h; }
  if (m == 42u) {
    bG_ = bed(p);
    fill(45u,50u);
    let flags = u32(h.tag.x);
    let margin = h.dim.x - abs(h.lp.x);
    let floor = (flags & 4u)!=0u && h.dim.y+h.lp.y<0.083 && n.y>0.6;
    if (floor) {
      rockcells(p);
      return 0.004*bN_[46]+0.002*bN_[48]+0.00055*bN_[49]+0.84*stones(toe(margin));
    }
    // Bed seams fail in short shelves. A pointed bar leaves a few
    // tapering bites on a face split across the natural joint.
    let lamina = parts(lay(p)+0.016*bN_[46]+0.004*bN_[48],0.179,17.0);
    let parting = smoothstep(0.012,0.001,lamina.y)*smoothstep(-0.07,0.26,bN_[45]+0.32*bN_[47]);
    // Cleavage leaves small flat steps where a leaf tore away.
    let scale = bN_[47]+0.42*bN_[48]+0.11*bN_[49];
    let lip = smoothstep(0.08,0.14,scale)*smoothstep(-0.11,0.19,bN_[45]);
    var facet = 0.004*bN_[45]+0.003*bN_[46]+0.002*bN_[47]
              + 0.0013*bN_[48]+0.00052*bN_[49]-0.006*parting-0.0027*lip;
    if (acrossPart(h) && rn(h,12u)<0.32) {
      let lift = rn(h,5u)-0.5;
      let y = h.lp.y - h.dim.y*lift + 0.025*bN_[45];
      let rake = h.lp.z + (0.44+lift)*y + 0.006*bN_[46];
      let nick = parts(rake,0.087+0.04*lift,bS_);
      let stop = smoothstep(0.061,0.005,abs(y+0.029*bN_[47]));
      let struck = smoothstep(-0.07,0.18,bN_[45]+0.37*bN_[47]);
      facet -= 0.006*struck*stop*smoothstep(0.011,0.002,nick.y);
    }
    return facet;
  }
  if (m == 3u || m == 23u) { bG_ = bed(p); var y = 1.0; var dr = 1.0; if (m == 3u) { y = rockh(p, h); dr = drill(p, h, y); } fill(45u, 52u); let gravel = y < 0.10 && n.y > 0.5; if (gravel) { rockcells(p); fill(54u, 55u); let scatter = smoothstep(-0.38, 0.24, bN_[54] + 0.47 * bN_[51]);
      return 0.006 * bN_[51] + (0.31 + 0.61 * scatter) * stones(tipped(h)); }
    var planes = cleavage(p);
    // no paper-thin sheets on the dressed face of a pillar: they read as grain
    if (m == 23u) { planes.z = 0.0; }
    let r = 0.007 * (planes.y - 0.5) - 0.007 * planes.x - 0.0042 * planes.z
          + 0.006 * bN_[45] + 0.0042 * bN_[46]
          + 0.0026 * bN_[47] + 0.0019 * bN_[48] + 0.00034 * bN_[49];
    if (m == 23u) {
      // the face as the miners left it: half bores where the round was
      // drilled, short slanted strokes of the pick between them
      let across = h.lp.x + h.lp.z;
      let slot = across / 0.83 + 0.17 * gn(vec3f(across * 0.9, 2.0, 7.0));
      let col = abs(fract(slot) - 0.5) * 0.83;
      let half_bore = sqrt(max(1.0 - pow(col / 0.024, 2.0), 0.0)) * smoothstep(0.02, 0.2, gn(vec3f(floor(slot) * 3.7, h.lp.y * 0.55, 4.0)));
      let stroke = abs(fract(9.0 * (0.62 * h.lp.y + 0.55 * across) + 2.0 * bN_[46]) - 0.5);
      let pick = smoothstep(0.16, 0.03, stroke) * smoothstep(-0.05, 0.3, bN_[47] * 2.0 + gn(vec3f(across * 6.0, h.lp.y * 6.0, 9.0)));
      return r * 0.7 - 0.016 * half_bore - 0.006 * pick;
    }
    // Short cuts left by the point between the half-round drill holes.
    let stroke = h.lp.z + 0.63 * y + 0.023 * bN_[45];
    let mark = abs(fract(stroke * 15.0) - 0.5);
    let pick = smoothstep(0.11, 0.015, mark) * smoothstep(0.09, 0.38, bN_[46]);
    let bore = sqrt(max(1.0 - pow(dr / 0.019, 2.0), 0.0));
    return r - 0.0014 * pick - smoothstep(0.05, 0.25, bN_[50] - 0.05) * 0.005 * bore;
  }
  if (m == 10u) {
    fill(60u,61u);
    return -0.0023 * smoothstep(-0.185,-0.241,bN_[60]);
  }
  if (m == 9u || m == 16u || m == 19u || m == 20u) { return 0.0; }
  if (m == 7u) { wood(h); fill(69u, 74u); let pl = parts(bG_.y + bG_.z, 0.13, bS_); let big = f32(min(h.dim.x, h.dim.z) > 0.055 && h.dim.y > 0.4); let shake = smoothstep(0.05, 0.0, abs(bN_[72])) * smoothstep(-0.1, 0.25, bN_[73]); let wide = f32(min(h.dim.x, h.dim.z) > 0.15 || h.dim.y > 0.15); return big * (0.004 * bN_[71] - 0.010 * shake) + 0.0011 * bN_[69] - 0.0016 * smoothstep(0.30, 0.55, bN_[70]) - 0.006 * wide * smoothstep(0.003, 0.0008, pl.y); }
  if (m == 17u || m == 24u || m == 25u) {
    fill(60u, 69u);
    fill(74u, 76u);
    fill(5u, 6u);
    return courses(h).relief;
  }
  if (m == 27u) { fill(60u, 69u); return ballast(p, h).w; }
  if (m == 21u) { return instr(h).x; } if (m == 18u) { return 0.0; } if (m == 8u) { return 0.0; }
  fill(60u, 69u); if (m == 11u || m == 12u) { bC_[0] = cells(p * 44.0); }
  switch (m) {
    case 11u: { return 0.003 * smoothstep(0.45, 0.15, bC_[0].x) + 0.003 * bN_[62]; }
    case 12u: { return 0.006 * bN_[60] + 0.004 * smoothstep(0.4, 0.15, bC_[0].x) * step(0.5, bC_[0].z); }
    case 13u: { return 0.004 * bN_[60] + 0.003 * (abs(bN_[63]) - 0.2); }
    case 28u, 29u: {
      let rind = smoothstep(0.14,0.27,bN_[62] + 0.41*bN_[64]);
      return 0.0028 * bN_[62] + 0.0014 * bN_[64] + 0.0018 * rind;
    }
    case 22u: { return 0.0004 * sin(h.lp.x * 800.0) * sin(h.lp.z * 800.0) + 0.005 * (abs(bN_[63]) - 0.2) + 0.002 * bN_[65]; }
    default: { return 0.0; } }
}
fn wash(m: vec3f, c: vec3f, k: f32) -> vec3f { return mix(m, srgb(c), sat(k)); }
fn rustc(a: f32, f: f32) -> vec3f { return mix(srgb(vec3f(0.235, 0.165, 0.13)), srgb(vec3f(0.405, 0.28, 0.19)), smoothstep(-0.12, 0.42, a)) * (0.85 + 0.35 * f); }
// the floor of the command room: a coast no atlas knows
fn mapcolour(p: vec2f) -> vec3f {
  let z = bN_[40] + 0.03 * p.x; let sea = z < 0.0; var a = select(mix(srgb(vec3f(0.66, 0.63, 0.50)), srgb(vec3f(0.55, 0.48, 0.38)), smoothstep(0.05, 0.4, z)), srgb(vec3f(0.43, 0.48, 0.475)), sea); let g = max(length(vec2f(bN_[41] - bN_[40], bN_[42] - bN_[40])) * 42.0, 0.02);
  let ln = abs(fract(z / 0.055 + 0.5) - 0.5) * 0.055 / g; a = mix(a, a * 0.5, smoothstep(0.006, 0.003, ln) * select(0.75, 0.25, sea)); a = mix(a, vec3f(0.03), smoothstep(0.012, 0.007, abs(z) / g)); a = mix(a, srgb(vec3f(0.36, 0.20, 0.17)), smoothstep(0.012, 0.006, abs(bN_[43])) * f32(!sea)); let gr = abs(fract(p + 0.5) - 0.5); return mix(a, vec3f(0.05), 0.5 * smoothstep(0.005, 0.003, min(gr.x, gr.y))); }
fn dusty(a: vec3f, n: vec3f, k: f32) -> vec3f { return wash(a, vec3f(0.44, 0.40, 0.33), smoothstep(0.45, 0.92, n.y) * k); }
fn scene_material(p: vec3f, n: vec3f, ng: vec3f, hit: Hit, c: Ctx) -> Mat {
  let h = substrate(hit);
  setup(p, h); let m = h.mat; let cav = 1.0 - 0.42 * c.cav;
  if (m == 46u) {
    fill(49u,53u);
    let fines = sat(0.49+0.32*bN_[51]+0.18*bN_[49]+0.13*bN_[52]);
    return mat0(mix(vec3f(0.255,0.174,0.101),vec3f(0.54,0.38,0.245),fines)*cav,0.98);
  }
  if (m == 44u) { return mat0(vec3f(0.055,0.142,0.038)*cav,0.71); }
  if (m == 45u) { return mat0(vec3f(0.76,0.27,0.033)*cav,0.52); }
  if (m == 36u) {
    let mark = floorMark(h);
    return mat0(mark.colour * cav,mark.rough);
  }
  if (isMetal(m)) {
    let iron = metalSkin(h, ng);
    var finish = mat0(dusty(iron.colour * cav,ng,select(0.105,0.011,m == 35u)),iron.rough);
    finish.metal = select(0.0,0.64 * smoothstep(0.48,0.22,iron.rough),m == 35u) + select(0.0,0.18,m == 34u || m == 6u);
    return finish;
  }
  if (precast(h)) {
    let hole = castingSkin();
    let sand = bN_[5] * smoothstep(0.006, 0.001, FOOT_);
    let k = 0.85 + 0.45 * bN_[33] + 0.27 * bN_[34] + 0.30 * sand - 0.43 * hole;
    return mat0(srgb(vec3f(0.462, 0.44, 0.396)) * cav * k, 0.84);
  }
  if (m == 1u || m == 2u || m == 4u || ((m == 24u || m == 25u) && ng.y > 0.7)) { let a = place(h, ng); let s = select(h.seed & 15u, 0u, m == 4u); let dm = dam(h);
    if (a.face == 1u) { bG_ = h.lp; floorset(p, h, hit, select(39u, 44u, s == 7u)); let w = siltw(); let dry = dryw(); var b = srgb(vec3f(0.45, 0.43, 0.39)) * (0.85 + 0.6 * bN_[35] + 0.18 * bN_[34]); var r = 0.80; if (s == 7u) { let wr = smoothstep(-0.12, -0.10, bN_[39] + 0.25 * bN_[38] + 0.05); b = mix(b, mapcolour(h.lp.xz) * (0.8 + 0.3 * bN_[32]), wr); r = 0.5; }
      if (s == 5u || s == 4u) { let t = tile(h.lp.x, h.lp.z, 0.146, 1.0); let ch = fract(dot(floor(h.lp.xz / 0.146), vec2f(0.5))) > 0.25; let tc = select(srgb(vec3f(0.355, 0.275, 0.235)) * (0.85 + 0.3 * fract(t.y * 7.0)), select(srgb(vec3f(0.60, 0.565, 0.48)), srgb(vec3f(0.24, 0.23, 0.22)), ch), s == 4u) * (0.70 + 0.5 * t.y + 0.4 * bN_[35]); b = mix(srgb(vec3f(0.33, 0.31, 0.28)), tc, smoothstep(0.001, 0.0035, t.x) * (1.0 - tileLoss(h,t))); r = 0.35 + 0.48 * tileLoss(h,t); }
      if (m != 4u) {
        b = mix(b,srgb(vec3f(0.346,0.341,0.316)) * (0.96 + 0.49*bN_[32] + 0.29*bN_[34]),screed);
        b *= (0.87 + 0.21 * bN_[33]) * (1.0 - 0.67 * fracture);
        b *= 1.0 - 0.38 * smoothstep(0.023, 0.0, abs(pond));
        b = mix(b, srgb(vec3f(0.328, 0.268, 0.202)) * (0.89 + 0.81 * bN_[32] + 0.64 * bN_[34]), driftDust);
        // The aggregate shows through along the path. Dirt survives in
        // the saw cuts and where a boot could not reach the wall.
        let margin = min(h.dim.x-abs(h.lp.x),h.dim.z-abs(h.lp.z));
        let edge = smoothstep(1.21,0.04,margin + 0.34*bN_[30] + 0.18*bN_[32]);
        let traffic = tread * (1.0 - 0.62*fracture);
        b *= mix(0.63 - 0.31*edge,1.85,traffic);
        b = mix(b,srgb(vec3f(0.56,0.535,0.472)) * (0.94 + 0.41*bN_[34]),0.18 * traffic);
        r = mix(mix(r,0.94,max(edge,driftDust)),0.51 + 0.09*bN_[33],traffic);
      }
      if (m == 4u) { b *= 0.72 + 0.7 * bN_[33]; } let cover = w * select(select(0.92, 0.55, s == 7u), 0.6, m == 4u); var o = mat0(mix(b, srgb(vec3f(0.365, 0.295, 0.21)) * (0.82 + 0.6 * bN_[33]) * (1.0 - 0.6 * mudk() * w * dry), cover), mix(r, 0.93, cover)); o.albedo *= cav * (1.0 - 0.25 * gritk() + 0.43 * bN_[5] * smoothstep(0.005, 0.001, FOOT_)); if (isDeposit(hit.mat) && hit.mat != 41u) {
        let mark = floorMark(hit);
        o.albedo = mix(o.albedo,mark.colour * cav,mark.coverage);
        o.rough = mix(o.rough,mark.rough,mark.coverage);
      }
      return wetten(o, (1.0 - dry) * w * 0.8 * smoothstep(-0.2, 0.25, bN_[37])); }
    wall(p, h, a); if (tiled(a, s)) { fill(16u, 21u); fill(37u, 38u); bC_[0] = cells(vec3f(a.u, a.y, bS_) * 30.0); let t = tile(a.u, a.y, 0.152, bS_); if (t.z >= tileoff(h)) { return mat0(srgb(vec3f(0.52, 0.49, 0.44)) * (0.8 + 0.3 * bN_[17]), 0.9); } var b = srgb(vec3f(0.74, 0.72, 0.65)) * (0.86 + 0.2 * t.y); b *= 1.0 - 0.35 * smoothstep(0.03, 0.0, bC_[0].y) * step(0.5, t.z); b = mix(srgb(vec3f(0.34, 0.31, 0.27)), b, smoothstep(0.0008, 0.002, t.x)); let gr = smoothstep(-0.1, 0.35, bN_[20] + 0.3 * bN_[16] + 0.3 * smoothstep(0.6, 0.0, a.y)); return mat0(wash(b, vec3f(0.36, 0.30, 0.22), gr * 0.65) * cav, mix(0.14, 0.7, gr)); }
    let painted = paintstyle(h); let k = concrete(h, p, a.y, a.top, dm, painted, true, true); let sd = bS_; let u = bU_; let ru = rustc(bN_[26], bN_[2]);
    var b = mix(srgb(vec3f(0.455, 0.435, 0.39)), srgb(vec3f(0.56, 0.535, 0.465)), lh(sd, 71.0)) * (0.984 + 0.032 * k.id) * (1.0 + 0.23 * bN_[16] + 0.027 * bN_[1] + 0.13 * bN_[2]); b = mix(b, srgb(vec3f(0.40, 0.38, 0.35)) * (0.7 + 0.7 * bC_[0].z), k.honey * 0.7); b = mix(b, srgb(vec3f(0.58, 0.545, 0.48)) * (0.8 + 0.4 * bC_[0].z + 0.3 * bN_[23]), k.spall * 0.8); var r = 0.88;
    if (painted) {
      let line = dado(h); let low = a.y < line && a.face != 2u; let lime = vec3f(0.586, 0.556, 0.499)
        * clamp(0.88 + 0.14 * bN_[10] + 0.17 * bN_[11] + 0.12 * bN_[2], 0.47, 1.13); var lo = lime; var old = srgb(vec3f(0.45, 0.49, 0.42)); switch (s) { case 2u: { lo = srgb(vec3f(0.385, 0.42, 0.365)); old = srgb(vec3f(0.60, 0.55, 0.42)); } case 3u, 8u: { lo = srgb(vec3f(0.525, 0.445, 0.315)); } case 4u: { lo = srgb(vec3f(0.455, 0.485, 0.46)); old = srgb(vec3f(0.62, 0.60, 0.53)); } case 7u, 12u: { lo = srgb(vec3f(0.40, 0.42, 0.36)); } default: {} }
      var top = select(lime, lo * (0.86 + 0.12 * bN_[18]), low); if (s == 4u || s == 12u) { top = mix(top, vec3f(0.035), smoothstep(0.012, 0.010, abs(a.y - line)) * f32(a.face != 2u)); }
      let grime = sat(0.19 + 0.23 * bN_[16] + 0.13 * bN_[17] + 0.55 * smoothstep(1.1, 0.0, a.y) + 0.35 * smoothstep(a.top - 0.5, a.top, a.y)); top = mix(top, top * srgb(vec3f(0.72, 0.655, 0.56)), grime * 0.85); top = mix(top, lum(top) * vec3f(1.04, 1.0, 0.92), 0.22 + 0.3 * smoothstep(-0.1, 0.3, bN_[16])); top *= 1.0 - 0.3 * smoothstep(0.5, 0.0, abs(a.y - 1.05)) * smoothstep(0.1, 0.5, bN_[13]);
      old = mix(old, srgb(vec3f(0.63, 0.569, 0.425)), smoothstep(-0.046, -0.019, bN_[9] + 0.22 * bN_[12]));
      r = mix(r, mix(select(0.86, 0.46, low), 0.75, grime * 0.6), k.paint); b = mix(b, old * (0.77 + 0.25 * bN_[11]), k.under * 0.85); b = mix(b, top, k.paint); }
    if (s == 6u) {
      let wl = a.top * (0.39 + 0.28 * rn(h,4u));
      let q = a.y - wl + 0.021 * bN_[0] + 0.013 * bN_[2];
      let slime = smoothstep(0.003,-0.006,q) * (0.61 + 0.39 * bN_[27]);
      b = wash(b,vec3f(0.263,0.253,0.172),slime);
      let crust = smoothstep(0.018,0.01,abs(q - 0.009 + 0.019 * bN_[5]));
      b = wash(b,vec3f(0.699,0.671,0.59),crust * (0.73 + 0.49 * bN_[2]));
    }
    // water: tide marks low down, runs that begin at a seam or a crack, salts where it dries
    if (m != 4u) { let tl = 0.12 + 0.75 * rn(h, 10u) * dm; let ty = a.y + 0.03 * bN_[0]; for (var i = 0; i < 3; i++) { let t = tl * (1.0 - 0.27 * f32(i)); b *= 1.0 - 0.28 * smoothstep(0.018, 0.0, ty - t) * smoothstep(-0.10, 0.0, ty - t); } b = wash(b, vec3f(0.36, 0.31, 0.235), 0.5 * smoothstep(tl, 0.0, ty)); }
    var st = 0.0; for (var i = 0; i < 3; i++) { let w = array<f32, 3>(0.71, 0.31, 0.13)[i]; let q = parts(u + 0.025 * bN_[21], w, sd + 50.0 + f32(i)); let e = lh(q.x, sd + 60.0 + f32(i)); if (e < 0.05 + 0.24 * dm + 0.55 * bN_[13]) { let fall = mix(0.3, a.top + 0.3, lh(q.x, sd + 64.0)) - a.y; let wide = w * (0.05 + 0.24 * lh(q.x, sd + 67.0)) * (0.75 + 0.5 * bN_[21]); let off = abs(q.z - 0.3 - 0.4 * lh(q.x, sd + 70.0)) * w; let g = lh(q.x, sd + 73.0); st = max(st, (0.35 + 0.65 * lh(q.x, sd + 76.0)) * smoothstep(0.0, 0.02 + 0.3 * g, fall) * exp(-max(fall, 0.0) * mix(0.25, 4.0, g * g)) * (smoothstep(wide, wide * 0.72, off) * 0.6 + 0.4 * smoothstep(0.012, 0.0, abs(off - wide * 0.9)))); } } st *= 0.8 + 0.5 * bN_[22];
    // Salts crystallise at the drying front and on the edge of leaks.
    let front = a.y - (0.13 + 0.47 * dm + 0.31 * bN_[13] + 0.087 * bN_[0]);
    let wick = smoothstep(-0.13,0.21,bN_[13] + 0.45 * bN_[21] + h.tag.y * 0.34);
    let source = max((0.92 - abs(front) * 6.3) * wick,max(st,0.72 * smoothstep(0.024,0.0,bCR)));
    let salt = smoothstep(0.63,0.735,source + 0.38 * bN_[2] + 0.27 * bN_[5] + 0.41 * bN_[21]);
    b *= 1.0 - 0.44 * st;
    b = wash(b,vec3f(0.766,0.738,0.653),salt * (0.44 + 0.41 * bN_[23]));
    b = wash(b,vec3f(0.455,0.25,0.125),k.run * 0.85);
    b = mix(b,ru,max(k.bar,k.iron));
    b *= 1.0 - 0.75 * k.crack - 0.42 * k.hole;
    // Small air voids and the ridges left by a lime brush.
    let fine = smoothstep(0.006, 0.001, FOOT_);
    let voids = smoothstep(0.38, 0.53, bN_[5] + 0.34 * bN_[2]);
    let touch = smoothstep(0.38, 0.0, abs(a.y - 1.13)) * smoothstep(0.57, 0.0, a.len - abs(h.lp.z));
    b *= 1.0 + fine * (0.28 * bN_[5] + 0.079 * bN_[6] - 0.41 * voids)
       - touch * smoothstep(-0.12, 0.36, bN_[17] + bN_[13]) * 0.29;
    if (s == 8u) { b *=  mix(1.0, 0.20, smoothstep(0.7, 2.2, a.y + 0.9 * bN_[18])); } if (m == 4u) { b *= mix(vec3f(1.0), srgb(vec3f(0.80, 0.755, 0.69)), sat(0.55 + 1.3 * bN_[16] + 0.3 * bN_[17])); } b *= cav * (0.93 + 0.2 * bN_[18]); let wet = st * 0.55 * smoothstep(0.0, 0.3, bN_[25]) + 0.6 * smoothstep(0.25, 0.0, a.y) * f32(m != 4u) * (1.0 - k.paint * 0.4); return wetten(mat0(max(b, vec3f(0.008)), r), sat(wet) * 0.42); }
  if (m == 42u) {
    bG_ = bed(p);
    fill(45u,50u);
    fill(51u,59u);
    let planes = cleavage(p);
    let grain = 0.14*bN_[53]+0.19*bN_[47]+0.24*bN_[57]+0.15*bN_[48]+0.28*bN_[49];
    let stone = ownC(lm_B)*(0.46+grain+0.15*bN_[52]);
    let margin = h.dim.x - abs(h.lp.x);
    if ((u32(h.tag.x)&4u)!=0u && h.dim.y+h.lp.y<0.064 && ng.y>0.6) {
      rockcells(p);
      let grit = stones(toe(margin));
      let dust = srgb(vec3f(0.374,0.341,0.294))*(0.79+0.46*bN_[54]+0.61*bN_[55]+0.33*bN_[57]+0.3*bN_[49]);
      let broken = mix(dust,stone*(0.62+0.51*bC_[1].z),0.62);
      let floor = mix(dust,broken,smoothstep(0.0003,0.004,grit));
      return mat0(floor*cav,0.87);
    }
    let film = smoothstep(-0.41,0.27,bN_[54]+0.38*bN_[55]+0.28*bN_[46]);
    let old = mix(vec3f(0.97,0.94,0.86),vec3f(0.65,0.51,0.402),film);
    let breakage = select(0.0,0.80,acrossPart(h))*smoothstep(-0.61,-0.03,bN_[46]+0.48*bN_[57]);
    let face = mix(old,vec3f(1.11,1.09,1.065),breakage);
    let line = parts(lay(p)+0.016*bN_[46]+0.004*bN_[48],0.179,17.0);
    let seam = smoothstep(0.013,0.002,line.y)*smoothstep(-0.09,0.24,bN_[45]+0.31*bN_[47]);
    let iron = smoothstep(0.21,0.39,bN_[55]+0.37*bN_[46]+0.18*bN_[49]);
    let stain = mix(vec3f(1.0),vec3f(0.82,0.55,0.34),iron*(0.34+0.61*film));
    // Calcite catches on one lip of an old parting.
    let vein = smoothstep(0.023,0.008,line.y)*step(0.5,line.z)
             * smoothstep(0.02,0.29,bN_[51]-0.62*bN_[47])*(1.0-seam);
    let dry = stone*face*stain*(1.0-0.63*planes.x-0.44*planes.z-0.41*seam+0.51*vein);
    return wetten(mat0(max(dry*cav,vec3f(0.009)),0.81),0.14*smoothstep(0.19,0.48,bN_[58]));
  }
  if (m == 3u || m == 23u) { bG_ = bed(p); fill(45u, 46u); fill(49u, 50u); fill(51u, 59u); let y = select(1.0, rockh(p, h), m == 3u); let gravel = y < 0.12 && ng.y > 0.5; var planes = cleavage(p); if (m == 23u) { planes.z = 0.0; }
    if (gravel) { rockcells(p); }
    else { bC_[0].z = planes.y; bC_[1].z = planes.y; }
    var a = mix(srgb(vec3f(0.30, 0.29, 0.275)), srgb(vec3f(0.46, 0.43, 0.38)), smoothstep(-0.35, 0.40, bN_[52] * 0.35 + bN_[53] * 0.25 + 0.55 * (bC_[0].z - 0.5) + 0.25 * (bC_[1].z - 0.5))); a = wash(a, vec3f(0.51, 0.37, 0.225), smoothstep(0.02, 0.34, bN_[54] + 0.35 * bN_[55]) * 0.68); a = wash(a, vec3f(0.64, 0.61, 0.56), smoothstep(0.42, 0.55, bN_[56]) * 0.35); if (!gravel) {
      // a cut face shows its beds by colour, not by a grain
      let lamina = (0.18 * bN_[52] + 0.22 * bN_[53] + 0.17 * bN_[56]) * select(1.0, 0.3, m == 23u);
      a = mix(a,ownC(lm_B) * (0.39 + lamina),0.72) * (1.0 - 0.48 * planes.x - 0.47 * planes.z);
      let iron = smoothstep(0.12,0.33,bN_[55] + 0.36 * bN_[51] + 0.12 * bN_[49]);
      a *= mix(vec3f(1.0),vec3f(0.83,0.62,0.47),iron * smoothstep(-0.2,0.18,bN_[54]));
      if (m == 23u) {
        a *= vec3f(0.91,0.77,0.63) * (1.0 + 0.44*bN_[54]);
      }
    } if (m == 23u) { a *= 1.0 + 0.55 * gn(p * 2.3) + 0.3 * gn(p * 9.0); } a *= (0.74 + 0.64 * bN_[57] + 0.38 * bN_[49] * smoothstep(0.009, 0.001, FOOT_)) * cav; a = mix(a, a * 1.3, c.edge * 0.5); var w = 0.18 * smoothstep(0.1, 0.39, bN_[58]); if (gravel) { let t = tipped(h); let ka = smoothstep(0.80 - 0.7 * t, 0.98 - 0.7 * t, bC_[0].z) * smoothstep(0.03, 0.08, bC_[0].y); let kb = smoothstep(0.42 - 1.2 * t, 0.62 - 1.2 * t, bC_[1].z) * smoothstep(0.03, 0.10, bC_[1].y); a = srgb(vec3f(0.36, 0.315, 0.25)) * (0.8 + 0.5 * bN_[51] + 0.35 * bN_[55]); a = mix(a, srgb(vec3f(0.43, 0.405, 0.36)) * (0.55 + 0.75 * fract(bC_[1].z * 7.0)), kb * 0.7); a = mix(a, srgb(vec3f(0.45, 0.42, 0.37)) * (0.55 + 0.7 * fract(bC_[0].z * 7.0)), ka * 0.8) * (0.9 + 0.3 * bN_[51]); } else { a = dusty(a, ng, 0.5); } return wetten(mat0(max(a, vec3f(0.01)), 0.93), w*0.27); }
  if (m == 8u) {
    fill(68u,69u);
    return mat0(wash(vec3f(0.018), vec3f(0.36, 0.33, 0.28), smoothstep(0.0, 0.8, ng.y) * 0.5 + 0.2 * smoothstep(0.1, 0.4, bN_[68])), 0.72);
  }
  if (m == 19u) {
    fill(60u,61u);
    let t = smoothstep(-0.1, 0.3, bN_[60]); var o = mat0(mix(srgb(vec3f(0.52, 0.40, 0.23)), srgb(vec3f(0.25, 0.33, 0.27)), t), mix(0.38, 0.85, t)); o.metal = 1.0 - t; return o;
  }
  if (m == 7u) { wood(h); fill(60u, 71u); } else if (m == 9u) { var o = mat0(vec3f(1.0), 0.3); o.glow = vec3f(75.0, 41.0, 17.0); return o; } else { fill(60u, 69u); }
  let ru = rustc(bN_[62] + 0.25 * bN_[63], bN_[64]);
  switch (m) {
    case 7u: { let pl = parts(bG_.y + bG_.z, 0.13, bS_); var a = mix(srgb(vec3f(0.27, 0.23, 0.19)), srgb(vec3f(0.44, 0.395, 0.33)), sat(0.5 + 0.35 * bN_[69] + 0.5 * (lh(pl.x, bS_) - 0.5))); a *= 0.8 + 0.5 * bN_[67]; a = wash(a, vec3f(0.17, 0.15, 0.13), smoothstep(-0.1, 0.3, bN_[67] + 0.12 * bN_[69]) * 0.75); a = wash(a, vec3f(0.52, 0.50, 0.45), smoothstep(0.2, 0.36, bN_[60]) * 0.5); return mat0(dusty(a, ng, 0.4) * cav, 0.82); }
    case 10u: { let g = smoothstep(-0.1, 0.35, bN_[66] * 0.7 + bN_[60] * 0.5); var a = wash(srgb(vec3f(0.77, 0.75, 0.69)), vec3f(0.45, 0.33, 0.20), g * 0.6 + 0.3 * smoothstep(0.5, 0.9, ng.y));
      // Pans strike the rolled lip. Rust creeps under the glass.
      let soundness = bN_[60] + 0.22 - 0.40 * c.edge;
      let enamel = smoothstep(0.0,0.012,soundness);
      a = mix(ru * 0.60, a, enamel);
      return mat0(a * cav,mix(0.82,mix(0.20,0.75,g),enamel));
    }
    case 11u: { return mat0(dusty(srgb(vec3f(0.52, 0.50, 0.455)) * (0.85 + 0.35 * bN_[65] + 0.4 * bN_[60]), ng, 0.45) * cav, 0.92); }
    case 12u: { return wetten(mat0(srgb(vec3f(0.41, 0.37, 0.305)) * (0.8 + 0.6 * bN_[60] + 0.12 * bN_[64]) * cav, 0.94), 0.5 * smoothstep(0.0, 0.3, bN_[67])); }
    case 13u: { let s = h.seed; var a = srgb(vec3f(0.50, 0.465, 0.39)); if (s == 1u) { a = mix(srgb(vec3f(0.68, 0.66, 0.60)), srgb(vec3f(0.36, 0.40, 0.45)), 0.7 * step(0.72, fract(h.lp.x * 22.0))); } if (s == 2u) { a = wash(srgb(vec3f(0.33, 0.335, 0.32)) * (0.85 + 0.3 * bN_[64]), vec3f(0.58, 0.56, 0.49), smoothstep(0.036, 0.033, abs(abs(h.lp.z - h.dim.z * 0.72) - 0.06))); } if (s == 3u) { a = srgb(vec3f(0.72, 0.70, 0.64)); } if (s < 4u) { return mat0(wash(a, vec3f(0.55, 0.51, 0.43), 0.35 * smoothstep(0.0, 0.4, bN_[67])), 0.95); } a = mix(a, a * 0.45 * vec3f(1.0, 0.93, 0.8), smoothstep(-0.05, 0.25, bN_[67])); return mat0(wash(a, vec3f(0.23, 0.24, 0.20), smoothstep(0.12, 0.3, bN_[60]) * 0.7), 0.96); }
    case 16u: { let d = smoothstep(-0.2, 0.4, bN_[60] + 0.5 * ng.y); return mat0(wash(vec3f(0.035, 0.042, 0.036), vec3f(0.42, 0.39, 0.33), d * 0.6), mix(0.08, 0.6, d)); }
    case 17u, 24u, 25u: {
      fill(74u, 76u);
      fill(5u, 6u);
      let brick = courses(h);
      return wetten(mat0(brick.colour * cav, 0.93 - 0.17 * brick.wet), brick.wet*0.24);
    }
    case 26u: {
      let w = h.seed % 6u;
      let letters = array<f32,6>(4.0, 5.0, 5.0, 5.0, 4.0, 6.0)[w % 6u];
      let q = h.lp.xy / 0.081 + vec2f(0.39 * letters - 0.14, 0.5);
      let ink = smoothstep(0.021, -0.016, word(w, q) + 0.04 * bN_[64]);
      let edge = min(h.dim.x - abs(h.lp.x), h.dim.y - abs(h.lp.y));
      let loss = smoothstep(0.03, 0.13, bN_[60] + 0.4 * bN_[65] - 0.20 + 0.31 * smoothstep(0.018, 0.0, edge));
      let enamel = mix(vec3f(0.031, 0.045, 0.046), vec3f(0.47, 0.42, 0.32), ink);
      return mat0(mix(enamel, ru, loss) * cav * (0.86 + 0.39 * bN_[62]), 0.76);
    }
    case 27u: { return mat0(ballast(p, h).xyz * cav, 0.84); }
    case 28u: {
      let core = mix(vec3f(0.274,0.195,0.149),vec3f(0.418,0.289,0.221),rn(h,37u));
      let rind = smoothstep(0.14,0.27,bN_[62] + 0.41*bN_[64]);
      let broken = mix(core,vec3f(0.42,0.381,0.317),rind * 0.71);
      return mat0(srgb(broken) * (0.87 + 0.58*bN_[60] + 0.81*bN_[64]) * cav,0.9);
    }
    case 29u: { return mat0(srgb(vec3f(0.48, 0.465, 0.386)) * (0.85 + 0.54 * bN_[60]) * cav, 0.96); }
    case 30u: {
      let border = min(h.dim.x - abs(h.lp.x), h.dim.y - abs(h.lp.y));
      let stain = smoothstep(0.049, 0.0, border + 0.018 * bN_[60]);
      let old = mix(vec3f(0.163, 0.149, 0.093), vec3f(0.077, 0.061, 0.045), stain);
      return mat0(old * (0.85 + 0.54 * bN_[60] + 0.32 * bN_[66]) * cav, 0.94);
    }
    case 18u: { var o = mat0(srgb(vec3f(0.60, 0.565, 0.49)) * (0.85 + 0.3 * bN_[65]), 0.45); o.wet = 0.5; o.sss = 0.4; return o; }
    case 20u: { let l = step(0.45, fract(h.lp.z * 120.0)) * step(0.35, lh(floor(h.lp.x * 230.0) * 57.0 + floor(h.lp.z * 120.0), 3.0)) * f32(abs(h.lp.x) < h.dim.x - 0.016 && abs(h.lp.z) < h.dim.z - 0.02); var a = srgb(vec3f(0.62, 0.56, 0.44)) * (0.85 + 0.4 * bN_[60]); a = mix(a, a * 0.35, l * 0.7); return mat0(mix(a, a * 0.35, smoothstep(-0.1, 0.25, bN_[67])), 0.9); }
    case 21u: { let q = instr(h); let pe = 0.24 * dam(h) - 0.28 * bN_[67] + 0.31 * c.edge - sound(h) - 0.06 * bN_[65]; let e = smoothstep(0.32, 0.49, pe); var a = select(srgb(vec3f(0.17, 0.165, 0.155)), srgb(vec3f(0.35, 0.37, 0.345)), h.seed % 5u < 2u) * (0.85 + 0.4 * bN_[67]); a = mix(a, a * vec3f(0.75, 0.55, 0.42), smoothstep(-0.1, 0.15, pe) * 0.7); a = mix(a, ru, e); a = mix(a, vec3f(0.012), q.y); a = wash(a, vec3f(0.68, 0.64, 0.53), q.z); a = mix(a, vec3f(0.02), q.w); return mat0(dusty(a, ng, 0.6), mix(mix(0.5, 0.9, e), 0.12, q.z)); }
    default: { return mat0(wash(srgb(vec3f(0.50, 0.465, 0.405)) * (0.85 + 0.5 * bN_[60]), vec3f(0.55, 0.535, 0.50), smoothstep(0.02, 0.05, bN_[67])) * cav, 0.95); }
  }
}
// Bound the broken face, including the return at the foot.
const REACH_: f32 = 0.15;

fn dropw(q: Alive, i: u32, n: u32, t: f32) -> Soft {
  var s: Soft; s.cover = 0.35; s.alpha = 0.0; s.p = q.pos; s.a = vec3f(0.001); s.body = vec3f(2.2, 2.3, 2.3); /* the tip is under water now */ if (q.color.x > 4.5) { return s; } let P = q.par.x; let turn = floor(t / P - q.par.y); let since = fract(t / P - q.par.y) * P; let R = 0.0026 * q.par.w; let H = q.par.z; let T = sqrt(H / 4.905); let id = f32(q.seed);
  if (i == 0u) { /* what gathers at the tip: slow at first sight, and it draws a neck just before it goes */ let g = pow(clamp((since - 0.05 * P) / (0.95 * P), 0.0, 1.0), 0.3333); let neck = smoothstep(0.97, 1.0, since / P); let r = R * max(g, 0.25); s.p = q.pos - vec3f(0.0, r * (0.6 + 1.1 * neck), 0.0); s.a = vec3f(r, 0.0, 0.0); s.b = vec3f(0.0, r * (1.0 + 0.9 * neck), 0.0); s.a = vec3f(r * 1.2); s.b = vec3f(0.0); s.alpha = 0.55 * g; return s; }
  if (i <= 2u) { /* in the air: as long as it flies while one looks */ if (since > T) { return s; } let y = 4.905 * since * since; let len = max(9.81 * since * 0.007, R); s.p = q.pos - vec3f(0.0, y + R, 0.0); let to = normalize(cross(vec3f(0.0, 1.0, 0.0), s.p - EYE + vec3f(1e-4, 0.0, 0.0))); s.a = to * R * select(1.15, 0.5, i == 2u); s.b = vec3f(0.0, -len * select(1.0, 0.7, i == 2u), 0.0); s.body *= select(1.0, 1.8, i == 2u); s.alpha = 0.8 * min(1.0, 2.0 * R / len + 0.25); return s; }
  /* the burst. On sand there is hardly one; on hard ground it flies flat, out of water it rises */ let u = since - T; if (u < 0.0 || q.color.x > 3.5) { return s; } let w = h33(vec3f(f32(i), id, turn)); let wet = q.color.x > 1.5; let v0 = min(sqrt(H), 2.2); let up = v0 * select(0.35 + 0.35 * w.y, 0.55 + 0.45 * w.y, wet); let life = up / 4.905; if (u > life) { return s; } let a = (f32(i) + w.x) * 1.0472; let out = v0 * select(0.55, 0.22, wet) * (0.5 + w.z);
  s.p = q.pos + vec3f(cos(a) * out * u, -H + 0.004 + up * u - 4.905 * u * u, sin(a) * out * u); s.a = vec3f(R * (0.22 + 0.25 * w.z)); s.alpha = 0.55; return s; }

fn scene_alive(q: Alive, i: u32, n: u32, t: f32) -> Soft {
    if (q.kind == 3u) { return dropw(q,i,n,t); }
    var s: Soft;
    return s;
}

// One box of a door leaf (src/doors.rs). pos: the hinge line. par:
// angle, then x and y of the box in the leaf; size.y its z; color its
// half extents. The same live geometry reaches colour, depth and the
// torch shadows.
fn doorPaint(i:u32) -> vec3f {
    var c = array<vec3f,6>(vec3f(0.105,0.150,0.112), vec3f(0.105,0.155,0.172), vec3f(0.135,0.062,0.040),
        vec3f(0.34,0.29,0.18), vec3f(0.165,0.052,0.030), vec3f(0.135,0.145,0.138));
    return c[i % 6u];
}
fn scene_leaf(q: Alive, i: u32, n: u32, t: f32) -> Leaf {
    let x = vec3f(cos(q.par.x),0.0,-sin(q.par.x));
    let y = vec3f(0.0,1.0,0.0);
    let z = cross(x,y);
    let mat = q.seed & 15u;
    let roll = (f32((q.seed >> 8u) & 8191u) - 4000.0) * 0.001;
    let u = x*cos(roll) + y*sin(roll);
    let v = y*cos(roll) - x*sin(roll);
    let axes = mat3x3f(u,v,z);
    let b = q.color;
    let c = mat3x3f(x,y,z)*vec3f(q.par.y, q.par.z, q.size.y);
    let face = (i / 2u) % 3u;
    let j = (face+1u)%3u;
    let l = (j+1u)%3u;
    var s: Leaf;
    s.n = axes[face]*select(-1.0,1.0,(i & 1u)==1u);
    s.p = q.pos+c+s.n*b[face];
    s.a = axes[j]*b[j];
    s.b = axes[l]*b[l];
    var alb = doorPaint((q.seed >> 4u) & 15u);
    var rough = 0.58;
    if (mat == 2u) { alb = vec3f(0.035,0.031,0.028); rough = 0.46; }
    if (mat == 3u) { alb = vec3f(0.30,0.245,0.15); rough = 0.27; }
    if (mat == 4u) { alb = vec3f(0.016,0.022,0.021); rough = 0.07; }
    if (mat == 5u) { alb = vec3f(0.014); rough = 0.82; }
    if (mat == 6u) { alb = vec3f(0.24,0.245,0.24); rough = 0.40; }
    s.rough = rough;
    s.alb = alb;
    // what the wear needs: the material and the height in the leaf
    s.thru = f32(mat)*8.0 + q.par.z;
    s.shape = 20u;
    s.open = 0.008;
    return s;
}

fn scene_sky(d:vec3f) -> vec3f {
    let t = smoothstep(-0.1,0.72,d.y);
    return mix(vec3f(0.64,0.54,0.43),vec3f(0.17,0.3,0.49),t) * smoothstep(0.38,1.23,EYE.y);
}

// Only the exposed plain gets the temporary sky fill. Generation shaders
// have no camera, so base this on the receiving surface in world space.
fn scene_lit(p:vec3f, n:vec3f, t:f32) -> vec3f {
  let day = smoothstep(0.18,0.36,p.y);
  let sun = max(dot(n,normalize(vec3f(-0.46,0.78,0.35))),0.0);
  return day * (vec3f(0.27,0.31,0.38) * (0.6+0.4*n.y) + vec3f(2.49,2.16,1.62)*sun);
}
