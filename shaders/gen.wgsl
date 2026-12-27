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
  if (li >= atomicLoad(&heldN_)) { return; } let h = held_[li]; let v = vec3f(v0 + vec3u(h.x & 7u, (h.x >> 3u) & 7u, h.x >> 6u)); let d = told_[h.x]; let c = ch.lo + (v + 0.5) * D; care_ = 1e9; among(c, near);
  /* the first step was in the direction the neighbours gave; what is found on the way says how fast the field really climbs there */ let n = octD(h.y); var p = c - n * d; let r = h33(c * 977.0 / max(D, 0.001) + vec3f(3.0)); var gk = 1.0;
  for (var i = 0; i < 2; i++) { let e = dist(p); if (i == 0 && abs(d) > D * 0.1) { gk = clamp(d / select(d - e, 1e-9, d == e), 0.5, 2.2); } p -= n * e * gk; if (i == 0) { let o = (p - ch.lo) / D - v; if (any(o < vec3f(0.0)) || any(o >= vec3f(1.0))) { return; } let m = tb(n); p += (m[0] * (r.x - 0.5) + m[1] * (r.y - 0.5)) * D * 0.6; } }
  /* in which of the 4 x 4 x 4 parts of the piece there is any surface, with some room: the finer pieces of the others need not be made */
  let edge = max(D * 1.5, 0.03) / (D * 64.0); let w4 = (p - ch.lo) / (D * 64.0); let a4 = vec3i(clamp(floor(w4 - edge), vec3f(0.0), vec3f(3.0))); let b4 = vec3i(clamp(floor(w4 + edge), vec3f(0.0), vec3f(3.0)));
  for (var z = a4.z; z <= b4.z; z++) { for (var y = a4.y; y <= b4.y; y++) { for (var x = a4.x; x <= b4.x; x++) { let bit = u32(x + 4 * (y + 4 * z)); if (bit < 32u) { if ((atomicLoad(&ctr.a) & (1u << bit)) == 0u) { atomicOr(&ctr.a, 1u << bit); } } else if ((atomicLoad(&ctr.b) & (1u << (bit - 32u))) == 0u) { atomicOr(&ctr.b, 1u << (bit - 32u)); } } } }
  let at = atomicAdd(&ctr.splats, 1u); if (at < ch.cap) { outs[at] = Splat(p, octE(n), 0u, 0u, 0u, 0u); }
}
// how much wider than its spacing a splat on even rock is: the fine relief tilts and lifts them, and through a gap a line of sight would find what lies deeper in the rock
const WIDE = 0.45;
// then: what is it like there?
var<private> lastD_: f32;
@compute @workgroup_size(64) fn dress(@builtin(global_invocation_id) g: vec3u) {
  let at = g.x + ch.first; if (at >= min(atomicLoad(&ctr.splats), ch.cap)) { return; } let D = ch.delta; let c = outs[at].p; FOOT_ = D; gather(c, 0.85 + REACH_ + D * 2.0);
  // everything there is to learn round this point, in one loop with one question in it
  var n = vec3f(1e-9); var fnn = vec3f(1e-9); var p = c; var m = mat3x3f(); var h0 = Hit(0.0, 0u, 0u, vec2f(0.0), vec3f(0.0), vec3f(0.0)); var lap = 0.0; /* how far the air reaches in under the rim of the splat */ var hang = 0.0; var off = 0.0; var lift = 0.0; var sky = 0.0; var ao = 1.0; var ak = 1.0; let e1 = max(D, 0.02); let e2 = max(D * 0.5, 0.0009); let b = max(0.045, D);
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
    if (i < 4) { n += tet(i) * v; } else if (i == 4) { p = c + n * mic; lift = mic; } else if (i < 9) { fnn += tet(i - 5) * v; } else if (i < 14) { lap += select(1.0, -4.0, i == 9) * v; if (i > 9) { hang = max(hang, v); } else { /* the middle of the splat may still stand off the rock: it is set down on it, and where that is too far it is left out below */ off = v - lift; if (D > 0.02) { p -= n * clamp(off, -0.5 * D, 0.5 * D); } } } else if (i == 14) { sky = sat(v / 0.35); } else { ao -= ak * max(0.0, o - v) / o * o2; ak *= o3; } }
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
// is the sky open that way?
fn sunny(o: vec3f, d: vec3f, n: i32) -> f32 { var t = 0.02; for (var i = 0; i < n; i++) { let s = dist(o + d * t); if (s < 0.0005 + t * 0.0003) { return 0.0; } t += clamp(s * 0.95, 0.012, 1.35); if (t > 60.0) { return 1.0; } } return 1.0; }
// (rays of light take the coverings of walls for even: their relief costs most of the reading, and from the first hand's breadth on nobody sees it in the light)
var<private> even_: f32 = 0.0;
fn lampvis(o: vec3f, l: vec3f, n: i32) -> f32 { let v = l - o; let L = length(v); let d = v / L; var t = 0.015 + even_; for (var i = 0; i < n; i++) { if (t > L - 0.02) { return 1.0; } let s = dist(o + d * t); if (s < 0.001) { return 0.0; } t += clamp(s * 0.9, 0.008 + 0.3 * even_, 1.2); } return 0.0; }
// what a wide light shows of itself changes slowly from splat to splat: one of four neighbours asks, the others hear it (asked_: which lamps have been asked, seen_: how much of each was seen)
var<private> asked_: u32 = 0u; var<private> seen_: array<f32, 32>;
fn lamp(p: vec3f, n: vec3f, steps: i32) -> vec3f { var L = vec3f(0.0); let near = lampsAt(p); for (var i = 0u; i < near.y; i++) { let q = lights[idx[near.x + i]]; let sun = q.kind == 3u; let w = select(q.pos - p, -q.dir * 58.0, sun); let r = length(w); if (sun) { let c = dot(w, n) / r; if (c > 0.0) { let j = (h33(p * 777.0) - 0.5) * q.radius; let g = normalize(w / r + j); L += q.color * c * sunny(p + n * 0.012, g, steps); } continue; } if (r > q.reach || dot(w, n) <= 0.0) { continue; } let l = w / r; var s = dot(n, l) / (4.0 * PI * (r * r + q.radius * q.radius)); if (q.kind == 1u) { s *= 6.0 * smoothstep(q.cone, mix(q.cone, 1.0, 0.35), dot(-l, q.dir)); } if (s * lum(q.color) < max(0.0008, lum(fld.amb.rgb) * 0.004)) { continue; } let bit = 1u << (i & 31u); /* wide splats, far from the eye, share the answer for any lamp */ let wide = (q.radius > 0.5 || ch.delta > 0.04) && i < 32u; if (wide && (asked_ & bit) != 0u) { L += q.color * s * seen_[i]; continue; } let v = lampvis(p + n * 0.006, q.pos - l * q.radius * 1.05, steps); if (wide) { asked_ |= bit; seen_[i] = v; } L += q.color * s * v; } return L; }
// one march for both: to a lamp, or out into the sky
fn lets(o: vec3f, to: vec3f, n: i32, day: bool) -> f32 { let v = to - o; let L = length(v); let d = v / L; var t = 0.015; for (var i = 0; i < n; i++) { let s = dist(o + d * t); if (s < 0.0006 + t * 0.0003) { return 0.0; } t += clamp(s * 0.92, 0.008, 1.3); if (t > L - 0.02) { return 1.0; } } return select(0.0, 1.0, day); }
// the same for light that comes by way of another surface: only the lamp that matters most there is asked whether it really gets through
var<private> DAY_: bool;
fn lamp1(p: vec3f, n: vec3f, steps: i32) -> vec3f { var best = 0.0; var day = false; var c = vec3f(0.0); var to = vec3f(0.0); let near = lampsAt(p); for (var i = 0u; i < near.y; i++) { let q = lights[idx[near.x + i]]; let sun = q.kind == 3u; let w = select(q.pos - p, -q.dir * 58.0, sun); let r = length(w); if ((!sun && r > q.reach) || dot(w, n) <= 0.0) { continue; } let l = w / r; var s = dot(n, l) * select(1.0 / (4.0 * PI * (r * r + q.radius * q.radius)), 1.0, sun); if (q.kind == 1u) { s *= 6.0 * smoothstep(q.cone, mix(q.cone, 1.0, 0.35), dot(-l, q.dir)); } let v = s * lum(q.color); if (v > best) { best = v; day = sun; c = q.color * s; to = select(q.pos - l * q.radius * 1.05, p + l * 58.0, sun); } } DAY_ = day; if (best < 1e-4) { return vec3f(0.0); } return c * lets(p + n * 0.012, to, select(steps, 40, day), day); }
// Where the splats lie close, one of four looks round for bounced light, and one way only: some hundred of them are averaged afterwards (share). All four ask the lamps for themselves.
const UNSEEN = 0xffffffffu;
@compute @workgroup_size(64) fn bake(@builtin(global_invocation_id) g: vec3u) {
  //CAST rough_ = true; even_ = 0.06;
  /* since splats far off are poured together just as those near by, they too need only one in four */ let fine = true; let per = select(1u, 4u, fine); let end = min(atomicLoad(&ctr.splats), ch.cap); let at = ch.first + g.x * per; if (at >= end) { return; }
  for (var q = at; q < min(at + per, end); q++) { let s = outs[q]; outs[q].irr = hdrE(vec3f(0.0)); if (distance(s.p, outs[at].p) > ch.delta * 6.0) { asked_ = 0u; } soft[q] = select(UNSEEN, hdrE(vec3f(0.0)), q == at); if (fld.dim.w == 1u && lampsAt(s.p).y == 0u) { soft[q] = hdrE(vec3f(0.0)); continue; } outs[q].irr = hdrE(lamp(s.p, octD(s.n), 48)); }
  // under the ground, and no lamp reaches here: nothing to look for
  let s = outs[at]; if (fld.dim.w == 1u && lampsAt(s.p).y == 0u) { return; }
  let n = octD(s.n); let N = select(4u, 1u, fine); var I = vec3f(0.0); let m = tb(n);
  // sixteen neighbours look sixteen different ways each four times over; together they see the whole room evenly
  for (var k = 0u; k < N; k++) { let j0 = f32(select(k * 16u + (at & 15u) * 7u % 16u, ((at >> 2u) * 37u) & 63u, fine)); let a = j0 * 2.39996 + 0.7; let z = sqrt((j0 + 0.5) / 64.0); let d = m * vec3f(z * cos(a), z * sin(a), sqrt(max(0.0, 1.0 - z * z))); var t = 0.03 + even_; var hit = false; for (var j = 0; j < 24; j++) { let e = dist(s.p + d * t); if (e < 0.004 + t * 0.003) { hit = true; break; } t += min(e, 1.2); if (t > 18.0) { break; } }
    if (!hit) { I += min(scene_sky(d), vec3f(2.5)) * PI; } else { let q = s.p + d * t; let qn = gradc(q, 0.02); let b0 = lamp1(q, qn, 28); if (max(b0.x, max(b0.y, b0.z)) <= 0.0) { continue; } let h = local(map(q), q); let mt = scene_material(q, qn, qn, h, Ctx(0.0, 0.0, 1.0, 0.0)); let b = b0 * mt.albedo; I += b * min(1.0, select(0.045, 0.16, DAY_) / max(lum(b), 1e-5)); } }
  soft[at] = hdrE(I / f32(N) * 1.35);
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
@group(1) @binding(5) var<storage, read_write> probe: array<f32>;
// the air round the eye (airAt in cast.wgsl): blist holds which bricks (three numbers) and how wide their cells are; eight groups for each
@compute @workgroup_size(4, 4, 4) fn airmap(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_id) l: vec3u) { let a = w.x >> 3u; let o = vec3u(w.x & 1u, (w.x >> 1u) & 1u, (w.x >> 2u) & 1u) * 4u + l; let b = vec3i(bitcast<i32>(blist[a * 4u]), bitcast<i32>(blist[a * 4u + 1u]), bitcast<i32>(blist[a * 4u + 2u])); let c = (vec3f(b * 8 + vec3i(o)) + 0.5) * bitcast<f32>(blist[a * 4u + 3u]); probe[a * 512u + o.x + 8u * (o.y + 8u * o.z)] = map(c).d; }
@compute @workgroup_size(4, 4, 4) fn feel(@builtin(global_invocation_id) g: vec3u) { probe[g.x + 32u * (g.y + 32u * g.z)] = dist(ch.lo + vec3f(g) * ch.delta); }
