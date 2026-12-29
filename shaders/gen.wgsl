// Turns the solid field inside one cube of space into splats lying on its surface.
struct Chunk { lo: vec3f, delta: f32, bricks: u32, cap: u32, first: u32, lit: u32 }
const PARTS = 4u; // engine.rs says the same
struct Ctr { bricks: atomic<u32>, splats: atomic<u32>, a: atomic<u32>, b: atomic<u32> }
@group(1) @binding(0) var<uniform> ch: Chunk;
@group(1) @binding(1) var<storage, read_write> ctr: Ctr;
@group(1) @binding(2) var<storage, read_write> blist: array<u32>;
@group(1) @binding(3) var<storage, read_write> args: array<u32>;
@group(1) @binding(4) var<storage, read_write> outs: array<Splat>;
@group(1) @binding(6) var<storage, read_write> soft: array<u32>;
const BMAX = 24000u;
// Blocks of two by two by two are asked first, and only those near which there is surface are looked at one by one: that is a third of the work
var<workgroup> some_: array<u32, 64>;
var<workgroup> someN_: atomic<u32>;
@compute @workgroup_size(8, 8, 4) fn bricks(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) li: u32) {
  let s = ch.delta * 8.0; let v0 = w * 8u;
  if (li < 64u) { let q = vec3u(li & 3u, (li >> 2u) & 3u, li >> 4u); let c = ch.lo + (vec3f(v0 + q * 2u) + 1.0) * s; let r = s * 2.4 + min(0.02, s * 0.3); gather(c, r + 0.40 + REACH_); care_ = s * 3.2 + 0.04; if (abs(dist(c)) < r) { some_[atomicAdd(&someN_, 1u)] = q.x | (q.y << 8u) | (q.z << 16u); } }
  workgroupBarrier(); let n = atomicLoad(&someN_) * 8u;
  for (var j = li; j < n; j += 256u) { let b = some_[j >> 3u]; let g = v0 + vec3u(b & 255u, (b >> 8u) & 255u, b >> 16u) * 2u + vec3u(j & 1u, (j >> 1u) & 1u, (j >> 2u) & 1u); let c = ch.lo + (vec3f(g) + 0.5) * s; gather(c, s * 1.3 + 0.40 + REACH_); care_ = s * 2.6 + 0.04; let d = dist(c); if (abs(d) < s * 1.3 + min(0.02, s * 0.3)) { let k = atomicAdd(&ctr.bricks, 1u); if (k < BMAX) { blist[k] = g.x | (g.y << 8u) | (g.z << 16u); } } }
}
@compute @workgroup_size(1) fn prep() { /* in parts, every fourth one: ch.first says which */ args[0] = (min(atomicLoad(&ctr.bricks), BMAX) + PARTS - 1u) / PARTS; args[1] = 2u; args[2] = 1u; }
fn tb(n: vec3f) -> mat3x3f { let t = normalize(cross(n, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9))); return mat3x3f(t, cross(n, t), n); }
// first: where is there surface? One point for every small cube the surface passes through, moved a little off the lattice
// The card works in rows of 32: if one of a row has more to do, all the others wait for it. So the few cubes that hold surface are gathered up first, and only then followed further. Blocks of two by two by two are asked before their cubes are
var<workgroup> held_: array<vec2u, 256>;
var<workgroup> heldN_: atomic<u32>;
var<workgroup> part_: array<u32, 32>;
var<workgroup> partN_: atomic<u32>;
// What a block found it stores in one go: so splats that follow one another are neighbours. When each drew its own number, those of all blocks under way at once were mixed, and four that were to share one ray of light to a lamp (bake) lay metres apart and never did
var<workgroup> keptP_: array<vec3f, 256>; var<workgroup> keptO_: array<u32, 256>; var<workgroup> keptN_: atomic<u32>; var<workgroup> base_: u32;
var<workgroup> told_: array<f32, 256>; // what each cube was told; 0: not asked
fn toldAt(q: vec3i) -> f32 { if (any(q < vec3i(0)) || any(q > vec3i(7, 7, 3))) { return 0.0; } return told_[q.x + 8 * (q.y + 8 * q.z)]; }
// The solids near a whole block, looked up once by all its cubes together. Each cube used to read the list of its cell for itself, 133 solids in a hall and three times over, and that took longer than all it asked them afterwards. The order stays: later solids go before earlier ones
var<workgroup> bits_: array<atomic<u32>, 16>;
var<workgroup> all_: array<u32, 128>;
var<workgroup> allN_: atomic<u32>; // 0: not known (too many, or the block too large)
fn cellList(p: vec3f) -> vec2u { let c = vec3i(floor(p / CS)) - fld.org.xyz; if (any(c < vec3i(0)) || any(c >= vec3i(fld.dim.xyz))) { return vec2u(0u); } return cellv[u32(c.x) + fld.dim.x * (u32(c.y) + fld.dim.y * u32(c.z))]; }
fn among(p: vec3f, r: f32) { let m = atomicLoad(&allN_); if (m == 0u) { gather(p, r); return; } var n = 0; nn = -1; for (var i = 0u; i < m; i++) { let k = all_[i]; if (all(p > prims[k].lo - r) && all(p < prims[k].hi + r)) { if (n >= NEARMAX) { return; } nl[n] = k; n++; } } nn = n; }
@compute @workgroup_size(8, 8, 4) fn voxels(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) li: u32) {
  let at0 = w.x * PARTS + ch.first; let on = at0 < min(atomicLoad(&ctr.bricks), BMAX); let b = blist[select(0u, at0, on)]; let v0 = vec3u((b & 255u) * 8u, ((b >> 8u) & 255u) * 8u, ((b >> 16u) & 255u) * 8u + w.y * 4u); let D = ch.delta; let near = 0.05 + REACH_ + D * 3.5;
  let mid = ch.lo + (vec3f(v0) + vec3f(4.0, 4.0, 2.0)) * D; let wide = near + D * 6.0; let cv = cellList(mid); let shared_ = on && wide < 1.45 && cv.y > 0u && cv.y <= 512u;
  if (shared_) { for (var i = li; i < cv.y; i += 256u) { let k = idx[cv.x + i]; if (all(mid > prims[k].lo - wide) && all(mid < prims[k].hi + wide)) { /* here each can be asked for its true distance: once for 256 cubes that costs nothing. A grown body is taken by its box, a cut (op 3) counts everywhere */ var on_ = true; if (prims[k].op != 3u && prims[k].kind != 19u) { on_ = sdPrim(prims[k], mid) <= (wide + select(prims[k].blend, 0.0, prims[k].op == 2u)) * 1.35; } if (on_) { atomicOr(&bits_[i >> 5u], 1u << (i & 31u)); } } } }
  workgroupBarrier();
  if (li == 0u && shared_) { var n = 0u; for (var w = 0u; w < 16u; w++) { var b = atomicLoad(&bits_[w]); while (b != 0u) { let i = firstTrailingBit(b); b &= b - 1u; if (n < 128u) { all_[n] = idx[cv.x + w * 32u + i]; } n++; } } if (n <= 128u) { atomicStore(&allN_, n); } }
  workgroupBarrier();
  if (on && li < 32u) { let q = vec3u(li & 3u, (li >> 2u) & 3u, li >> 4u) * 2u; let c = ch.lo + (vec3f(v0 + q) + 1.0) * D; among(c, near); care_ = D * 3.2; if (abs(dist(c)) <= D * 2.5) { part_[atomicAdd(&partN_, 1u)] = q.x | (q.y << 3u) | (q.z << 6u); } }
  workgroupBarrier(); let mine = li < atomicLoad(&partN_) * 8u; let e0 = part_[li >> 3u] + ((li & 1u) | ((li & 2u) << 2u) | ((li & 4u) << 4u)); let v1 = vec3u(e0 & 7u, (e0 >> 3u) & 7u, e0 >> 6u);
  if (mine) { let c = ch.lo + (vec3f(v0 + v1) + 0.5) * D; among(c, near); care_ = D * 2.6; let d = dist(c); told_[e0] = select(d, 1e-9, d == 0.0); }
  workgroupBarrier();
  /* which way the rock lies is known from the neighbours, and with it roughly where: most cubes see at once that it is not in them */
  if (mine) { let d = told_[e0]; if (abs(d) <= D * 1.2) { var gr = vec3f(0.0); let v = vec3i(v1); for (var i = 0; i < 3; i++) { var u = vec3i(0); u[i] = 1; let a = toldAt(v - u); let z = toldAt(v + u); gr[i] = select(select(z - d, 0.0, z == 0.0), select((z - a) * 0.5, d - a, z == 0.0), a != 0.0); } let L = length(gr); let n = gr / max(L, 1e-9); let o = abs(n * d / clamp(L / D, 0.45, 2.0)) / D; if (max(o.x, max(o.y, o.z)) < 0.85) { held_[atomicAdd(&heldN_, 1u)] = vec2u(e0, octE(n)); } } }
  workgroupBarrier();
  if (li < atomicLoad(&heldN_)) { let h = held_[li]; let v = vec3f(v0 + vec3u(h.x & 7u, (h.x >> 3u) & 7u, h.x >> 6u)); let d = told_[h.x]; let c = ch.lo + (v + 0.5) * D; care_ = 1e9; among(c, near);
  /* the first step was in the direction the neighbours gave; what is found on the way says how fast the field really climbs there */ let n = octD(h.y); var p = c - n * d; let r = h33(c * 977.0 / max(D, 0.001) + vec3f(3.0)); var gk = 1.0; var in_ = true;
  for (var i = 0; i < 2; i++) { let e = dist(p); if (i == 0 && abs(d) > D * 0.1) { gk = clamp(d / select(d - e, 1e-9, d == e), 0.5, 2.2); } p -= n * e * gk; if (i == 0) { let o = (p - ch.lo) / D - v; /* a floor can lie right on the border of two cubes; each finds it with its own rounding, so the border and a little below it belong to the upper one, or neither takes it */ if (any(o < vec3f(-0.01)) || any(o >= vec3f(0.99))) { in_ = false; break; } let m = tb(n); p += (m[0] * (r.x - 0.5) + m[1] * (r.y - 0.5)) * D * 0.6; } }
  /* in which of the 4 x 4 x 4 parts of the piece there is any surface, with some room: the finer pieces of the others need not be made */
  if (in_) { let edge = max(D * 1.5, 0.03) / (D * 64.0); let w4 = (p - ch.lo) / (D * 64.0); let a4 = vec3i(clamp(floor(w4 - edge), vec3f(0.0), vec3f(3.0))); let b4 = vec3i(clamp(floor(w4 + edge), vec3f(0.0), vec3f(3.0)));
  for (var z = a4.z; z <= b4.z; z++) { for (var y = a4.y; y <= b4.y; y++) { for (var x = a4.x; x <= b4.x; x++) { let bit = u32(x + 4 * (y + 4 * z)); if (bit < 32u) { if ((atomicLoad(&ctr.a) & (1u << bit)) == 0u) { atomicOr(&ctr.a, 1u << bit); } } else if ((atomicLoad(&ctr.b) & (1u << (bit - 32u))) == 0u) { atomicOr(&ctr.b, 1u << (bit - 32u)); } } } }
  let k = atomicAdd(&keptN_, 1u); keptP_[k] = p; keptO_[k] = octE(n); } }
  workgroupBarrier(); let kept = atomicLoad(&keptN_); if (li == 0u && kept > 0u) { base_ = atomicAdd(&ctr.splats, kept); } workgroupBarrier();
  if (li < kept && base_ + li < ch.cap) { outs[base_ + li] = Splat(keptP_[li], keptO_[li], 0u, 0u, 0u, 0u); }
}
// how much wider than its spacing a splat on even rock is: the fine relief tilts and lifts them, and through a gap a line of sight would find what lies deeper in the rock
const WIDE = 0.45;
// then: what is it like there?
var<private> lastD_: f32;
@compute @workgroup_size(64) fn dress(@builtin(global_invocation_id) g: vec3u) {
  let at = g.x + ch.first; if (at >= min(atomicLoad(&ctr.splats), ch.cap)) { return; } let D = ch.delta; let c = outs[at].p; FOOT_ = D; gather(c, 0.85 + REACH_ + D * 2.0);
  // everything there is to learn round this point, in one loop with one question in it
  var n = vec3f(1e-9); var fnn = vec3f(1e-9); var p = c; var m = mat3x3f(); var h0 = Hit(0.0, 0u, 0u, vec2f(0.0), vec3f(0.0), vec3f(0.0)); var lap = 0.0; /* how far the air reaches in under the rim of the splat */ /* how much farther it falls away to one side of the splat than to the other: at an edge the splat must not stick out. Round a slender body it falls away to both sides alike, and there the splats have to meet: drawn in, they left holes, and stubs came apart into floating pieces */ var hang = 0.0; var side = 0.0; var off = 0.0; var lift = 0.0; var sky = 0.0; var ao = 1.0; var ak = 1.0; let e1 = max(D, 0.02); let e2 = max(D * 0.5, 0.0009); let b = max(0.045, D);
  var o1 = 0.03; var o2 = 0.42; var o3 = 0.62;
  // in the caves each pixel looks for its surface itself (shade.wgsl), as far as the lamp shines: a splat says roughly where it is. Which way it faces was found with it (voxels), its fine relief is not asked for
  //CAST n = octD(outs[at].n); fnn = n; o1 = 0.06; o2 = 0.54; o3 = 0.55;
  for (var i_ = 0; i_ < 20; i_++) { var i = i_;
    /* there the place itself is asked about last: then how near the grown body is there is known as well */
    //CAST if (i_ < 4 || (i_ > 4 && i_ < 10) || i_ > 18) { continue; } if (i_ == 18) { i = 9; }
    var q = c; var o = 0.0; var fineq = false;
    if (i < 4) { q = c + tet(i) * e1; } else if (i == 4) { n = normalize(n); m = tb(n); fineq = true; } else if (i < 9) { q = p + tet(i - 5) * e2; fineq = true; } else if (i < 14) { if (i == 9 && D > 0.02) { /* far off the rim is felt in the plane of the splat itself */ let own = normalize(fnn); m = tb(select(n, own, dot(own, n) > 0.05)); } if (i > 9) { q = p + select(m[0], m[1], i > 11) * select(b, -b, (i & 1) == 0); } else { q = p; } } else if (i == 14) { q = p + n * 0.05 + vec3f(0.0, 0.35, 0.0); } else { o = o1 * f32((i - 14) * (i - 14)); q = p + n * o; }
    //CAST plain_ = i > 13; liftT_ = 0.0; liftM_ = 0.0;
    let H = map(q); var v = H.d; lastD_ = v; var mic = 0.0; if (fineq) { let L = local(H, q); mic = scene_micro(q, n, L); if (i == 4) { h0 = L; } v -= mic; }
   
    //CAST if (i == 4) { plainT_ = liftT_; plainM_ = liftM_; plainN_ = covN_; }
    if (i < 4) { n += tet(i) * v; } else if (i == 4) { p = c + n * mic; lift = mic; } else if (i < 9) { fnn += tet(i - 5) * v; } else if (i < 14) { lap += select(1.0, -4.0, i == 9) * v; if (i > 9) { if ((i & 1) == 0) { side = v; } else { hang = max(hang, abs(v - side)); } } else { /* the middle of the splat may still stand off the rock: it is set down on it, and where that is too far it is left out below */ off = v - lift; if (D > 0.02) { p -= n * clamp(off, -0.5 * D, 0.5 * D); } } } else if (i == 14) { sky = sat(v / 0.35); } else { ao -= ak * max(0.0, o - v) / o * o2; ak *= o3; } }
  fnn = normalize(fnn); lap = lap / (b * 2.0); ao = clamp(ao, 0.04, 1.0); /* a wide splat stands for more than the crack its middle fell into */ let wide = smoothstep(0.012, 0.05, D); ao = mix(ao, max(ao, 0.45), wide); lap *= 1.0 - 0.6 * wide; let ctx = Ctx(sat(lap), sat(-lap), sky, 0.0);
  // how near the grown body is here: the last question asked far off
  //CAST castD_ += h0.d - lastD_;
  var mt = Mat(vec3f(0.0), 0.0, 0.0, 0.0, vec3f(0.0), 0.0); var N = select(1, 4, D > 0.007);
  //CAST N = 1;
  var spread = clamp(1.0 / max(abs(dot(fnn, n)), 0.01), 1.0, mix(2.2, 1.25, smoothstep(0.012, 0.024, D)));
  //CAST spread = 1.0 + WIDE * smoothstep(0.013, 0.022, D) * (1.0 - smoothstep(0.2, 0.7, lap));
  for (var i = 0; i < N; i++) { var o = h33(c * 313.0 / D + f32(i) * 17.0) - 0.5; if (i == 0) { o = vec3f(0.0); } let k = scene_material(p + (m[0] * o.x + m[1] * o.y) * D * 1.3, fnn, n, h0, ctx); mt.albedo += k.albedo; mt.rough += k.rough; mt.metal += k.metal; mt.wet += k.wet; mt.glow += k.glow; mt.sss += k.sss; } let iN = 1.0 / f32(N); mt.albedo *= iN; mt.rough *= iN; mt.metal *= iN; mt.wet *= iN; mt.glow *= iN; mt.sss *= iN;
  let gl = max(mt.glow.x, max(mt.glow.y, mt.glow.z)); if (gl > 0.02) { mt.albedo = mix(mt.albedo, mt.glow / gl, sat(gl * 4.0)); mt.glow = vec3f(gl); }
  let a = sqrt(clamp(mt.albedo, vec3f(0.0), vec3f(1.0))); outs[at] = Splat(p, octE(fnn), pack4x8unorm(vec4f(a, clamp(mt.rough, 0.03, 1.0))), 0u, pack4x8unorm(vec4f(sat(mt.metal), sat(lap * 0.5 + 0.5), ao, sat(ctx.sky))), pack2x16float(vec2f(gl, spread * (1.0 - 0.6 * smoothstep(0.012, 0.024, D) * smoothstep(0.25, 0.8, hang / b)) * (1.0 - smoothstep(0.02, 0.05, D) * smoothstep(0.2, 0.55, abs(off) / D))))); // a splat on a steep face of the fine relief must reach further to meet its neighbours
}
// ---- standing lights: what reaches each splat directly and after one bounce
// (rays of light take the coverings of walls for even: their relief costs most of the reading, and from the first hand's breadth on nobody sees it in the light)
var<private> even_: f32 = 0.0;
// what a wide light shows of itself changes slowly from splat to splat: one of four neighbours asks, the others hear it (asked_: which lamps have been asked, seen_: how much of each was seen)
var<private> asked_: u32 = 0u; var<private> seen_: array<f32, 32>;
// The ray that is being walked: from o_ towards d_, L_ long, now at t_, so many steps left. lim_: how near the rock counts as met (and how much more of it for each metre), stride_: what part of the way to the rock is taken at once, at least, at most. rest_: what is said when the steps are used up
var<private> o_: vec3f; var<private> d_: vec3f = vec3f(0.0, 1.0, 0.0); var<private> L_: f32; var<private> t_: f32; var<private> left_: i32; var<private> lim_: vec2f; var<private> stride_: vec3f; var<private> rest_: f32;
fn ray(o: vec3f, d: vec3f, L: f32, t: f32, n: i32, lim: vec2f, stride: vec3f, rest: f32) { o_ = o; d_ = d; L_ = L; t_ = t; left_ = n; lim_ = lim; stride_ = stride; rest_ = rest; }
// light that comes by way of another surface: only the lamp that matters most there is asked whether it really gets through. False: none
var<private> DAY_: bool; var<private> by_: vec3f;
fn lamp1(p: vec3f, n: vec3f) -> bool { var best = 0.0; var day = false; var c = vec3f(0.0); var to = vec3f(0.0); let near = lampsAt(p); for (var i = 0u; i < near.y; i++) { let q = lights[idx[near.x + i]]; let sun = q.kind == 3u; let w = select(q.pos - p, -q.dir * 58.0, sun); let r = length(w); if ((!sun && r > q.reach) || dot(w, n) <= 0.0) { continue; } let l = w / r; var s = dot(n, l) * select(1.0 / (4.0 * PI * (r * r + q.radius * q.radius)), 1.0, sun); if (q.kind == 1u) { s *= 6.0 * smoothstep(q.cone, mix(q.cone, 1.0, 0.35), dot(-l, q.dir)); } let v = s * lum(q.color); if (v > best) { best = v; day = sun; c = q.color * s; to = select(q.pos - l * q.radius * 1.05, p + l * 58.0, sun); } }
  DAY_ = day; by_ = c; if (best < 1e-4) { return false; } let o = p + n * 0.012; let v = to - o; let L = length(v); ray(o, v / L, L, 0.015, select(28, 40, day), vec2f(0.0006, 0.0003), vec3f(0.92, 0.008, 1.3), select(0.0, 1.0, day)); return true; }
// Four splats together ask the lamps, each for itself, and the first of them looks round for bounced light, one way only: some hundred of these are averaged afterwards (share).
// All of it is one loop with one question to the field in it. The card does 32 of these side by side, and with a loop for each ray all of them waited at every ray for the longest of the 32, and then again at the next: in a hall with its power on a share took 170 ms, most of it waiting, and the light six times as long as all else about a piece. Now who is done with a ray begins the next. And under the ground the way goes through the air that is known round the eye (airWalk in cast.wgsl): 5 to 28 ms, and no ray gives up half way any more, which made recesses black that light does reach
const UNSEEN = 0xffffffffu; var<private> foldY_: f32 = -1e9; var<private> look_: vec3f;
@compute @workgroup_size(64) fn bake(@builtin(global_invocation_id) g: vec3u) {
  //CAST rough_ = true; even_ = 0.06;
  alone_ = true;
  let end = min(atomicLoad(&ctr.splats), ch.cap); let at = ch.first + g.x * 4u; if (at >= end) { return; } let last = min(at + 4u, end); let dark = fld.dim.w == 1u; var W = 0.0; var sea = false; var way = -1.0; var met = false; var long = 18.02; var steps = 24;
  /* splats from 2.4 cm on ask the air for all of the way, finer ones after the first 25 cm */
  //CAST if (ch.delta > 0.02) { W = ch.delta; }
   let off = clamp(W * 3.0, 0.06, 0.15);
  /* the day over the sea reaches some way into its caves; there no lamp is needed for something to be seen, and one has to look farther */
  //CAST if (seaHere() && seaOff(waters[0], outs[at].p.xz) < 70.0) { sea = true; long = 42.02; steps = 44; }
  // ph: 0 look for the next ray, 1 on the way to a lamp, 2 looking round, 3 which way that surface faces, 4 from there to a lamp, 5 done
  var ph = 0; let s0 = outs[at]; let n0 = octD(s0.n); var q = at; var fresh = true; var i = 0u; var near = vec2u(0u); var p = s0.p; var n = n0; var sum = vec3f(0.0); var with_ = vec3f(0.0); var told = 32u; var hp = vec3f(0.0); var hn = vec3f(1e-9); var hk = 0; var I = vec3f(0.0); var got = false; var asked1_ = false; /* has the air been asked for the rest of this way? */
  for (var it = 0; it < 20000; it++) {
    loop { if (ph != 0) { break; }
      if (fresh) {
        if (q >= last) { /* under the ground, and no lamp reaches here: nothing to look for */ if (dark && !sea && lampsAt(s0.p).y == 0u) { ph = 5; continue; }
          // sixteen neighbours look sixteen different ways each four times over; together they see the whole room evenly
          let j0 = f32(((at >> 2u) * 37u) & 63u); let a = j0 * 2.39996 + 0.7; let z = sqrt((j0 + 0.5) / 64.0); ray(s0.p + n0 * 0.4 * W, tb(n0) * vec3f(z * cos(a), z * sin(a), sqrt(max(0.0, 1.0 - z * z))), long, 0.03 + even_, steps, vec2f(0.004, 0.003), vec3f(1.0, 0.5 * W, 1.2), 1.0); ph = 2; look_ = d_;
          /* only a ray that looks round goes on from the water as from a mirror, and only where it does come to water: so each says so for itself. What goes to a lamp goes straight */
          //CAST if (sea && s0.p.y > waters[0].level && seaMeets(s0.p, d_)) { fold_ = waters[0].level; foldY_ = fold_; }
          //CAST { let a = airWalk(s0.p + n0 * off, s0.p + n0 * off + d_ * (long + 0.28)); if (a > 0.0) { t_ = L_; } else if (a == 0.0) { way = metT_; met = true; hp = folded(s0.p + n0 * off + d_ * metT_); ph = 3; } }
          continue; }
        let s = outs[q]; p = s.p; n = octD(s.n); sum = vec3f(0.0); i = 0u; fresh = false; if (distance(p, s0.p) > ch.delta * 6.0) { asked_ = 0u; } near = lampsAt(p); soft[q] = select(UNSEEN, hdrE(vec3f(0.0)), q == at || (dark && !sea && near.y == 0u)); }
      if (i >= near.y) { outs[q].irr = hdrE(sum); q++; fresh = true; continue; }
      let k = i; i++; let a = lights[idx[near.x + k]]; let sun = a.kind == 3u; let w = select(a.pos - p, -a.dir * 58.0, sun); let r = length(w); let l = w / r; let c = dot(l, n); told = 32u; if (c <= 0.0) { continue; }
      if (sun) { with_ = a.color * c; ray(p + n * 0.012, normalize(l + (h33(p * 777.0) - 0.5) * a.radius), 60.02, 0.02, 48, vec2f(0.0005, 0.0003), vec3f(0.95, 0.012, 1.35), 1.0); ph = 1; continue; }
      if (r > a.reach) { continue; } var s = c / (4.0 * PI * (r * r + a.radius * a.radius)); if (a.kind == 1u) { s *= 6.0 * smoothstep(a.cone, mix(a.cone, 1.0, 0.35), dot(-l, a.dir)); } if (s * lum(a.color) < max(0.0008, lum(fld.amb.rgb) * 0.004)) { continue; }
      /* wide splats, far from the eye, share the answer for any lamp */ if ((a.radius > 0.5 || ch.delta > 0.04) && k < 32u) { if ((asked_ & (1u << k)) != 0u) { sum += a.color * s * seen_[k]; continue; } told = k; }
      with_ = a.color * s; let o = p + n * (0.006 + 0.4 * W); let v = a.pos - l * a.radius * 1.05 - o; let L = length(v); asked1_ = false; ray(o, v / L, L, 0.015 + even_, 48, vec2f(0.001, 0.0), vec3f(0.9, 0.008 + 0.3 * even_ + 0.5 * W, 1.2), 0.0); ph = 1;
      /* far from the eye the ray goes through the air that is known there (airSoft): a look into memory for each step instead of a hundred solids */
      //CAST if (W > 0.0) { let a = airWalk(p + n * off, o_ + d_ * L_); if (a >= 0.0) { if (told < 32u) { asked_ |= 1u << told; seen_[told] = a; } sum += with_ * a; ph = 0; } }
      }
    if (ph == 5) { break; }
    //CAST if (ph == 1 && t_ > 0.25 && !asked1_) { asked1_ = true; let a = airWalk(o_ + d_ * t_, o_ + d_ * L_); if (a >= 0.0) { if (told < 32u) { asked_ |= 1u << told; seen_[told] = a; } sum += with_ * a; ph = 0; continue; } }
    //CAST if (ph == 3 && hk == 0) { var ok = true; var u = vec3f(1e-9); for (var k = 0; k < 4; k++) { let a = airSoft(hp + tet(k) * 0.12); ok = ok && a > -900.0; u += tet(k) * a; } if (ok) { hn = normalize(u); ph = select(5, 4, lamp1(hp, hn)); fold_ = -1e9; foldY_ = fold_; if (ph == 4) { let a = airWalk(hp + hn * 0.12, o_ + d_ * L_); if (a >= 0.0) { got = a > 0.0; ph = 5; } } continue; } }
    //CAST if (ph != 3) { for (var k = 0; k < 24; k++) { let a = airAt(folded(o_ + d_ * t_)); if (a < 0.08) { break; } t_ += a; if (t_ > L_) { break; } } }
    var v = -1.0; if (ph != 3 && t_ > L_ - 0.02) { v = 1.0; } else { let x = select(o_ + d_ * t_, hp + tet(hk) * 0.02, ph == 3); let e = dist(vec3f(x.x, max(x.y, 2.0 * foldY_ - x.y), x.z));
      if (ph == 3) { hn += tet(hk) * e; hk++; if (hk == 4) { hn = normalize(hn); ph = select(5, 4, lamp1(hp, hn));
        //CAST fold_ = -1e9; foldY_ = fold_; if (ph == 4) { let a = airWalk(hp + hn * off, o_ + d_ * L_); if (a >= 0.0) { got = a > 0.0; ph = 5; } }
        } continue; }
      if (e < lim_.x + t_ * lim_.y) { v = 0.0; } else { t_ += clamp(e * stride_.x, stride_.y, stride_.z); left_--; if (left_ <= 0) { v = rest_; } } }
    if (v < 0.0) { continue; }
    if (ph == 1) { if (told < 32u) { asked_ |= 1u << told; seen_[told] = v; } sum += with_ * v; ph = 0; } else if (ph == 2) { if (v > 0.0) { I = min(scene_sky(d_), vec3f(2.5)) * PI; way = 90.0; ph = 5; } else { way = t_; met = true; hp = o_ + d_ * t_;
        //CAST hp = folded(hp);
        ph = 3; } } else { got = v > 0.0; ph = 5; } }
  if (got) { let mt = scene_material(hp, hn, hn, local(map(hp), hp), Ctx(0.0, 0.0, 1.0, 0.0)); let b = by_ * mt.albedo; I = b * min(1.0, select(0.045, 0.16, DAY_) / max(lum(b), 1e-5)); }
  /* In a cave of the sea all day comes through its mouth, which one ray in a hundred meets: walls stood in blotches. So six more go out through the air that is known here, three of them towards the sea, and each counts by how likely any of the seven was to go that way */
  //CAST if (sea) { let to = seaTo(s0.p); let nk = select(0.0, 3.0, to.w < 0.999); let nc = 7.0 - nk; let j0 = f32(((at >> 2u) * 37u) & 63u); var E = vec3f(0.0); let o = s0.p + n0 * max(off, 0.12);
  //CAST for (var s = 0; s < 7; s++) { var d = look_; var T = way; var hit = met; var wet = s == 0 && seaMeets(s0.p, d); if (s > 0) { let u = fract((j0 + 0.5) / 64.0 + f32(s) * 0.618034); let a = (j0 + f32(s) * 64.0) * 2.39996 + 0.7; if (f32(s) > 6.0 - nk) { let z = mix(to.w, 1.0, u); let r = sqrt(1.0 - z * z); d = tb(to.xyz) * vec3f(r * cos(a), r * sin(a), z); } else { let r = sqrt(u); d = tb(n0) * vec3f(r * cos(a), r * sin(a), sqrt(1.0 - u)); } let c = dot(d, n0); if (c <= 0.0) { continue; } wet = seaMeets(s0.p, d); fold_ = select(-1e9, waters[0].level, wet && s0.p.y > waters[0].level); let w = airWalk(o, o + d * 42.0); /* what is not known out over the water is air */ hit = w == 0.0 || (w < 0.0 && seaOff(waters[0], o.xz + d.xz * metT_) > 0.0); T = select(90.0, metT_, hit); }
  //CAST if (T < 0.0) { continue; } let c = max(dot(d, n0), 0.0); let p = nc * c / PI + select(0.0, nk / (2.0 * PI * (1.0 - to.w)), dot(d, to.xyz) > to.w); E += seaLook(s0.p, d, T, hit, wet) * c / max(p, 1e-4); }
  //CAST I += E; }
  if (dark && !sea && lampsAt(s0.p).y == 0u) { return; } soft[at] = hdrE(I * 1.35);
}
// what the few rays of each splat found is poured together in coarse cells, one for each of six ways a surface can face, and every splat takes its bounced light from the cells round it
@group(1) @binding(2) var<storage, read_write> sums: array<atomic<u32>>;
@compute @workgroup_size(64) fn cellwash(@builtin(global_invocation_id) g: vec3u) { if (g.x < arrayLength(&sums)) { atomicStore(&sums[g.x], 0u); } }
fn cellAt(c: vec3i, face: u32) -> u32 { let q = vec3u(clamp(c, vec3i(0), vec3i(31))); return ((q.x + 32u * (q.y + 32u * q.z)) * 6u + face) * 4u; }
@compute @workgroup_size(64) fn cellpour(@builtin(global_invocation_id) g: vec3u) {
  let i = g.x; if (i >= min(atomicLoad(&ctr.splats), ch.cap)) { return; } if (soft[i] == UNSEEN) { return; } let n = octD(outs[i].n); let a = abs(n); var f = 0u; if (a.y >= a.x && a.y >= a.z) { f = 2u; } else if (a.z >= a.x) { f = 4u; } if (n[f / 2u] < 0.0) { f += 1u; }
  let at = cellAt(vec3i(floor((outs[i].p - ch.lo) / (ch.delta * 8.0))), f); let v = vec3u(min(hdrD(soft[i]), vec3f(8.0)) * 65536.0); atomicAdd(&sums[at], v.x); atomicAdd(&sums[at + 1u], v.y); atomicAdd(&sums[at + 2u], v.z); atomicAdd(&sums[at + 3u], 1u); }
@compute @workgroup_size(64) fn share(@builtin(global_invocation_id) g: vec3u) {
  let i = g.x; if (i >= min(atomicLoad(&ctr.splats), ch.cap)) { return; } let n = octD(outs[i].n); let q = (outs[i].p - ch.lo) / (ch.delta * 8.0) - 0.5; let b = floor(q); let r = q - b; var s = vec3f(0.0); var w = 0.0;
  for (var k = 0u; k < 8u; k++) { let o = vec3u(k & 1u, (k >> 1u) & 1u, k >> 2u); let c = vec3i(b) + vec3i(o); let e = mix(1.0 - r, r, vec3f(o)); let u = e.x * e.y * e.z + 0.002; for (var x = 0u; x < 3u; x++) { let m = n[x] * n[x] * u; if (m < 0.01 * u) { continue; } let at = cellAt(c, x * 2u + select(0u, 1u, n[x] < 0.0)); let h = f32(atomicLoad(&sums[at + 3u])); if (h < 0.5) { continue; } s += m * vec3f(f32(atomicLoad(&sums[at])), f32(atomicLoad(&sums[at + 1u])), f32(atomicLoad(&sums[at + 2u]))) / 65536.0; w += m * h; } }
  outs[i].irr = hdrE(hdrD(outs[i].irr) + select(select(hdrD(soft[i]), vec3f(0.0), soft[i] == UNSEEN), s / max(w, 1e-6), w > 0.0));
}
// ---- a small block of the field round the walker, for feet and shoulders
@group(1) @binding(5) var<storage, read_write> probe: array<u32>;
// the air round the eye (airAt in cast.wgsl): blist holds which bricks (three numbers) and how wide their cells are; eight groups for each
@compute @workgroup_size(4, 4, 4) fn airmap(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_id) l: vec3u) { let a = w.x >> 3u; let o = vec3u(w.x & 1u, (w.x >> 1u) & 1u, (w.x >> 2u) & 1u) * 4u + l; let b = vec3i(bitcast<i32>(blist[a * 4u]), bitcast<i32>(blist[a * 4u + 1u]), bitcast<i32>(blist[a * 4u + 2u])); let c = (vec3f(b * 8 + vec3i(o)) + 0.5) * bitcast<f32>(blist[a * 4u + 3u]); let w0 = a * 516u; if (all(o == vec3u(0u))) { probe[w0] = bitcast<u32>(b.x); probe[w0 + 1u] = bitcast<u32>(b.y); probe[w0 + 2u] = bitcast<u32>(b.z); probe[w0 + 3u] = 1u; } probe[w0 + 4u + o.x + 8u * (o.y + 8u * o.z)] = bitcast<u32>(map(c).d); }
@compute @workgroup_size(4, 4, 4) fn feel(@builtin(global_invocation_id) g: vec3u) { probe[g.x + 32u * (g.y + 32u * g.z)] = bitcast<u32>(dist(ch.lo + vec3f(g) * ch.delta)); }
