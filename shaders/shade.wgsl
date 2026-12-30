struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f, haze: vec4f, /* the last picture: its eye (w: it can be used), right, up, forward (w: the solids have new numbers since) */ le: vec4f, lr: vec4f, lu: vec4f, lf: vec4f, /* forward without the small shift of this picture; w: for looking at, what was remembered */ f0: vec4f, /* whose turn it is to be traced anew (-1: all), the shift in pixels, of how many turns */ turn: vec4f, /* the map of the mist: where it begins in idx + 1 (0: there is none), cells along x and z, how far the flood has risen; its corner, how many layers it has */ mist: vec4f, mist2: vec4f, /* between which heights mist lies round here; 1: there is any */ band: vec4f, /* the water the eye is over or in: 1: there is some, how high it stands, how murky it is, how far the lamp is in it (0..1); its colour, which of the waters it is + 1 (0: a flooded way that has no open sheet) */ dip: vec4f, dipt: vec4f }
struct Bounce { p: vec4f, n: vec4f, c: vec4f }
@group(1) @binding(0) var<uniform> vw: View;
@group(1) @binding(1) var ga: texture_2d<f32>;
@group(1) @binding(2) var gb: texture_2d<f32>;
@group(1) @binding(3) var gc: texture_2d<f32>;
@group(1) @binding(4) var gd: texture_2d<f32>;
@group(1) @binding(5) var shad: texture_depth_2d;
@group(1) @binding(6) var<storage, read> bnc: array<Bounce>;
@group(1) @binding(7) var<storage, read> tl: array<u32>;
// where feet and hands have been (src/prints.rs): a ball round them all, their number, then four each
@group(1) @binding(8) var<storage, read> feet: array<vec4f>;
// the surfaces that were found (struct Mem), and where in their pixels: known() and sought() read those of the last picture here and write those of this one, fs() reads those of this one
@group(1) @binding(9) var om0: texture_2d<u32>;
@group(1) @binding(10) var om1: texture_2d<u32>;
@group(1) @binding(11) var om2: texture_2d<u32>;
@group(1) @binding(12) var nm0: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(13) var nm1: texture_storage_2d<rg32uint, write>;
@group(1) @binding(14) var nm2: texture_storage_2d<r32uint, write>;
// the pixels that are to be traced, each with the distance of what it showed before (0: not known), and how many (args: groups of 64, 1, 1, pixels)
@group(1) @binding(15) var<storage, read_write> todo: array<u32>;
// the water round the walker (wave.wgsl)
@group(1) @binding(16) var<uniform> wu: Wu;
@group(1) @binding(17) var<storage, read> wsa: array<vec4f>;
@group(1) @binding(18) var<storage, read> wbd: array<vec4f>;
@group(1) @binding(19) var<storage, read> wcs: array<u32>;
@group(1) @binding(21) var strandNormal: texture_2d<f32>;
@group(1) @binding(22) var strandLens: texture_2d<f32>;
@group(1) @binding(20) var shaw: texture_depth_2d;
@group(2) @binding(0) var<storage, read_write> argsW: array<atomic<u32>, 10>;
@group(2) @binding(1) var<storage, read> argsR: array<u32, 10>;
var<private> tn: u32; // where this pixel's square keeps its list; 0: no list
fn noted(i: u32) -> u32 { if (tn > 0u) { return tl[tn + i]; } return 0u; }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
var<private> beamLeft: f32 = 1.0;
fn torchAt(p: vec3f) -> vec4f { let v = vw.tpos.xyz - p; let r = length(v); let l = v / r; let ax = normalize(vw.fwd.xyz * 8.0 - (vw.tpos.xyz - vw.eye.xyz)); let q = acos(clamp(dot(-l, ax), -1.0, 1.0)); return vec4f(l, beamLeft * vw.torch.w * beam(q) / (r * r + 0.02)); }
// Is the torch blocked at p? (softer the farther the blocker.) What counts is how high something stands above the plane of the surface at p, so that a floor seen by a low light does not shade itself. g = 0: a point in the air.
var<private> part: f32; // how much of the first look round was blocked (0..1): in between, the edge of a shadow runs here
var<private> shE: f32 = -1.0; var<private> shK_: bool = false; /* the shadow is known already (shE), though the rest is asked for in short */
var<private> gap: f32; // how far before the surface the thing stands that takes its light
var<private> bladeShadow: bool;
fn lit(p: vec3f, g: vec3f, h0: f32, j: vec2f, taps: i32) -> f32 {
  bladeShadow = false;
  gap = 0.0;
  part = 0.0;
  let c = vw.tvp * vec4f(p, 1.0); if (c.w <= 0.02) { return 1.0; } let q = c.xy / c.w; if (any(abs(q) > vec2f(0.995))) { return 1.0; } let sz = vec2f(textureDimensions(shad)); let uv = (q * vec2f(0.5, -0.5) + 0.5) * sz; let me = c.w;
  let r0 = vec3f(vw.tvp[0].x, vw.tvp[1].x, vw.tvp[2].x); let r1 = vec3f(vw.tvp[0].y, vw.tvp[1].y, vw.tvp[2].y); let r3 = vec3f(vw.tvp[0].w, vw.tvp[1].w, vw.tvp[2].w); let kk = 1.0 / dot(r0, r0); let C = dot(g, p - vw.tpos.xyz); let air = dot(g, g) < 0.5; var A = vec3f(0.0, 0.0, 1.0 / me); var H = me; if (!air) { A = vec3f(dot(g, r0) * kk, dot(g, r1) * kk, dot(g, r3)) / select(C, -1e-4, abs(C) < 1e-4); H = abs(C); }
  let ca = cos(j.x * 6.283); let sa = sin(j.x * 6.283); var rad = 1.6; var bd = 0.0; var bn = 0.0; var s = 0.0; let ns = select(0, 6, taps > 1);
  for (var i = 0; i < ns + taps; i++) { let first = i < ns; var o = vec2f(0.0);
    if (first) { let a = f32(i) * 2.4 + j.y * 6.283; o = vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / 6.0) * 7.0; } else { if (i == ns && ns > 0) { if (bn < 0.5) { return 1.0; } part = bn / 6.0; bd /= bn; gap = me - bd; rad = clamp((me - bd) / bd * 0.024 / me * sz.x * 0.42 * 1.2, 2.2, 16.0); } let m = i - ns; let a = f32(m) * 2.399963; let rr = sqrt((f32(m) + 0.5) / f32(taps)) * rad; let o0 = vec2f(cos(a), sin(a)) * rr; o = vec2f(o0.x * ca - o0.y * sa, o0.x * sa + o0.y * ca); }
    let t = vec2i(clamp(uv + o, vec2f(0.0), sz - 1.0)); let z = textureLoad(shad, t, 0); let w = 0.05 / max(z, 1e-5); let nd = ((vec2f(t) + 0.5) / sz - 0.5) * vec2f(2.0, -2.0); let iw = A.x * nd.x + A.y * nd.y + A.z; let hi = select(0.0, (1.0 - w * iw) * H, iw > 1e-5); let leaf = fld.more.w != 0u && (bitcast<u32>(z) & 2047u) == 0x435u;
    let bias = select(h0, 0.00065 + 0.0011 * me, leaf);
    let b = hi > bias;
    // Retain the filtered silhouette for a leaf. The distance march
    // would sample the same empty space behind every tooth and stem.
    if (b && leaf) { bladeShadow = true; }
    if (first) { if (b) { bd += min(w, me * 0.999); bn += 1.0; } } else { s += 1.0 - smoothstep(bias, bias * 2.6, hi); } } return s / f32(taps);
}
fn ggx(n: vec3f, v: vec3f, l: vec3f, alb: vec3f, rough: f32, metal: f32, soft: f32) -> vec3f { let h = normalize(v + l); let nv = max(dot(n, v), 0.02); let nl = max(dot(n, l), 0.0); let nh = max(dot(n, h), 0.0); let vh = clamp(dot(v, h), 0.0, 1.0); let a = max(rough * rough + soft, 0.003); let a2 = a * a; let D = a2 / (PI * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0)); let k = a * 0.5; let G = 1.0 / ((nv * (1.0 - k) + k) * (nl * (1.0 - k) + k) * 4.0); let f0 = mix(vec3f(0.04), alb, metal); let F = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0); return (alb * (1.0 - metal) * (1.0 - F) / PI + F * D * G) * nl; }
// The edge of a torch shadow, exactly: the shadow map only knows splats, and a thin thing made of splats throws a row of dots. Here the way to the torch is felt along the solids themselves, past the place where the map says something stands.
// Preserve the field result before the shadow-map clamp so every
// picture still has its own ten filter taps, even on a cache hit.
var<private> clipped_: bool;
fn edge(p: vec3f, g: vec3f) -> f32 {
  //CAST rough_ = true;
  let a = p + g * 0.012; let v = vw.tpos.xyz - a; let r = length(v); let l = v / r; var t = max(0.012, gap - 0.30);
  //CAST t = max(0.05, gap - 0.20);
  let te = min(r - 0.05, gap + 0.25); var m = 1.0; tn = 0u; nn = -1;
  // At grazing angles nine small steps could end inside a stone,
  // leaving a dotted rim from the map.
  for (var i = 0; i < 12; i++) { if (t > te) { break; } let h = dist(a + l * t); let soft = 0.030 * t / r + 0.0004; m = min(m, h / soft); if (m < -1.0) { break; } t += clamp(abs(h) * 1.15, 0.016 + 0.006 * t, 1.3); } nn = -1;
  //CAST rough_ = false;
  clipped_ = t < te && m > -1.0;
  return smoothstep(-1.0, 1.0, m);
}
struct Px { ok: bool, p: vec3f, n: vec3f, alb: vec3f, rough: f32, metal: f32, bend: f32, ao: f32, irr: vec3f, sky: f32, r: f32, g: vec3f }
fn ray(c: vec2f) -> vec3f { let q = c * vw.px.xy * 2.0 - 1.0; return normalize(vw.fwd.xyz + vw.right.xyz * q.x * vw.right.w - vw.up.xyz * q.y * vw.up.w); }
fn fetch(c: vec2i, d: vec3f) -> Px { let a = textureLoad(ga, c, 0); var o: Px; o.ok = a.w > 0.004; if (!o.ok) { return o; } let w = 1.0 / a.w; let b = textureLoad(gb, c, 0); let e = textureLoad(gc, c, 0); let f = textureLoad(gd, c, 0); o.alb = a.rgb * w; o.n = normalize(b.xyz + vec3f(1e-6)); let vr = sat(1.0 - length(b.xyz) * w); o.rough = clamp(b.w * w + vr * 0.35, 0.04, 1.0); o.irr = e.rgb * w; o.r = e.w * w; o.p = vw.eye.xyz + d * o.r; o.metal = f.x * w; o.bend = f.y * w * 2.0 - 1.0; o.ao = f.z * w; o.sky = f.w * w; o.g = o.n; return o; }
// Close to the eye a pixel is finer than a splat. There the splats only say roughly where the surface is; the line of sight is followed to the surface itself, which says what it looks like.
fn around(c: vec2i, behind: f32) -> f32 { // the nearest splat depth near this pixel that lies beyond a given distance
  var best = 1e9; let sz = vec2i(textureDimensions(ga)); for (var i = 0; i < 24; i++) { let a = f32(i) * 2.399963; let o = vec2i(vec2f(cos(a), sin(a)) * (1.0 + f32(i) * 0.75)); let q = clamp(c + o, vec2i(0), sz - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { let r = textureLoad(gc, q, 0).w / w; if (r > behind && r < best) { best = r; } } } return best; }
fn nearestPx(c: vec2i, r: f32) -> vec2i { var best = 1e9; var o1 = c; let sz = vec2i(textureDimensions(ga)); for (var i = 0; i < 24; i++) { let a = f32(i) * 2.399963; let o = vec2i(vec2f(cos(a), sin(a)) * (1.0 + f32(i) * 0.75)); let q = clamp(c + o, vec2i(0), sz - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { let e = abs(textureLoad(gc, q, 0).w / w - r); if (e < best) { best = e; o1 = q; } } } return o1; }
fn tb(n: vec3f) -> mat3x3f { let t = normalize(cross(n, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9))); return mat3x3f(t, cross(n, t), n); }
const TRY = 1u;
// ---- what the line of sight met is remembered from picture to picture: only its place, shape and stuff. The light on it is worked out anew each time.
// w: the place on the line of sight, h: how far the fine relief stands out over it, k: a grown body's number + 1, wide: fine shape as far as grown bodies have it
const HARD = 0x80000u; struct Mem { r: f32, w: vec3f, h: f32, alb: vec3f, n: vec3f, g: vec3f, rough: f32, metal: f32, open: f32, clear: f32, k: u32, ice: f32, lone: f32, wide: bool }
var<private> M: Mem;
const FARWALK = 96.0; /* no search for a surface goes farther than this (it may be broken off anywhere and goes on in the next picture) */ const FARGAP = 96.0; /* nor stands what throws a shadow farther before the place it falls on */ const PUT = 0.07; /* and by no more than this does fine relief move a surface */
fn oct(n: vec3f) -> u32 { let q = n / (abs(n.x) + abs(n.y) + abs(n.z)); return pack2x16snorm(select((1.0 - abs(q.yx)) * select(vec2f(-1.0), vec2f(1.0), q.xy >= vec2f(0.0)), q.xy, q.z >= 0.0)); }
fn tco(u: u32) -> vec3f { let e = unpack2x16snorm(u); var v = vec3f(e, 1.0 - abs(e.x) - abs(e.y)); let t = max(-v.z, 0.0); v.x += select(t, -t, v.x >= 0.0); v.y += select(t, -t, v.y >= 0.0); return normalize(v); }
fn qu(v: f32, m: f32) -> u32 { return u32(sat(v) * m + 0.5); }
fn memA() -> vec4u { let a = sqrt(M.alb); return vec4u(bitcast<u32>(M.r), qu(a.x, 2047.0) | (qu(a.y, 2047.0) << 11u) | (qu(a.z, 1023.0) << 22u), oct(M.n), oct(M.g)); }
fn memB() -> vec2u { return vec2u(qu(M.rough, 255.0) | (qu(M.metal, 31.0) << 8u) | (qu(M.open, 63.0) << 13u) | (qu(M.clear, 255.0) << 19u) | (qu(M.lone, 15.0) << 27u) | (select(0u, 1u, M.wide) << 31u), (M.k & 0xfffffu) | (qu(M.ice, 15.0) << 20u) | (u32(127.5 + 127.0 * sign(M.h) * sqrt(sat(abs(M.h) / PUT))) << 24u)); }
fn memOf(a: vec4u, b: vec2u) { let q = vec3f(f32(a.y & 2047u) / 2047.0, f32((a.y >> 11u) & 2047u) / 2047.0, f32(a.y >> 22u) / 1023.0); M.alb = q * q; M.n = tco(a.z); M.g = tco(a.w); M.rough = f32(b.x & 255u) / 255.0; M.metal = f32((b.x >> 8u) & 31u) / 31.0; M.open = f32((b.x >> 13u) & 63u) / 63.0; M.clear = f32((b.x >> 19u) & 255u) / 255.0; M.lone = f32((b.x >> 27u) & 15u) / 15.0; M.wide = (b.x >> 31u) == 1u; M.k = b.y & 0xfffffu; M.ice = f32((b.y >> 20u) & 15u) / 15.0; let h = (f32(b.y >> 24u) - 127.0) / 127.0; M.h = sign(h) * h * h * PUT; }
fn reach1() -> f32 { return select(vw.px.w, max(vw.px.w, vw.fwd.w), M.wide); }
// what the splats said, s, put right by what was found
fn wear(s0: Px) -> Px { var s = s0; let f1 = reach1(); let k = 1.0 - smoothstep(f1 * 0.7, f1, M.r); s.r = M.r; s.g = M.g; s.p = M.w + M.g * M.h; s.alb = mix(s.alb, M.alb, k); s.rough = mix(s.rough, M.rough, k); s.metal = mix(s.metal, M.metal, k); s.n = normalize(mix(s.n, M.n, k) + vec3f(1e-6));
  //CAST if ((M.k & (HARD - 1u)) > 0u) { bodyK_ = M.k; bodyA_ = s.alb; bodyC_ = M.clear * k; s.alb *= 1.0 - bodyC_; s.ao *= mix(1.0, M.open, k); }
  return s; }
fn lastPx(p: vec3f, sz: vec2f) -> vec2f { let v = p - vw.le.xyz; let z = dot(v, vw.lf.xyz); if (z < 0.01) { return vec2f(-9.0); } return (vec2f(dot(v, vw.lr.xyz) / (z * vw.lr.w), -dot(v, vw.lu.xyz) / (z * vw.lu.w)) * 0.5 + 0.5) * sz; }
fn nowPx(p: vec3f) -> vec2f { let v = p - vw.eye.xyz; let z = dot(v, vw.f0.xyz); if (z < 0.01) { return vec2f(-99.0); } return (vec2f(dot(v, vw.right.xyz) / (z * vw.right.w), -dot(v, vw.up.xyz) / (z * vw.up.w)) * 0.5 + 0.5) / vw.px.xy; }
// the last bit of what is stored in nm2 says that this pixel's surface has not been found yet, and that it only shows the splats for now (taa.wgsl)
// (bit 0: its surface is not found yet; bit 16: it was looked at in this very picture, and is not only remembered)
// Each low bit is a state flag. A change from fresh to recalled must
// leave the ray, its blocker samples and its cached intersection fixed.
fn spotOffset(word: u32) -> vec2f { return unpack2x16snorm(word & 0xfffefffeu) * 2.0; }
fn spotOf(o: vec2f, open_: bool, fresh: bool) -> u32 { return (pack2x16snorm(o * 0.5) & 0xfffefffeu) | select(0u, 1u, open_) | select(0u, 0x10000u, fresh); }
var<private> mA: vec4u; var<private> mB: vec2u; var<private> mO: vec2f;
// Is the surface of this pixel (s: what the splats say) known from the last picture? 0: no. 1: M holds it, and mO says where in the pixel it lies. 2: so it was, but something nearer may have come before it since: that is to be felt for
// what one comes nearer to grows in the picture, and is asked for twice as often
fn afresh(c: vec2i, r: f32) -> bool { if (vw.le.w < 0.5 || vw.turn.x < 0.0) { return true; } let b = vec2u(c) / 8u; let mine = (((b.x & 1u) * 2u) ^ ((b.y & 1u) * 3u)) + 4u * ((b.x / 2u + b.y / 2u) & 1u) + 8u * (b.y / 4u & 1u) + 16u * (b.x / 4u & 1u); let w = select(u32(vw.turn.w), u32(vw.turn.w) / 2u, distance(vw.eye.xyz, vw.le.xyz) > 0.02 * r); return mine % w == u32(vw.turn.x) % w; }
// rim_: it lies at an outline, where something nearer ends. While the eye moves such a place is looked at in every picture, each time at another spot of the pixel: from what is only carried along the outline would always be made of the same few points, and stay ragged however many pictures are gathered
var<private> rim_: bool = false;
fn atRim(k: vec2i, w: vec3f, g: vec3f, r: f32) -> bool { let sz = vec2i(textureDimensions(om0)); let far = 0.012 + 0.007 * r; for (var i = 0; i < 4; i++) { let q = k + select(vec2i(0, i * 2 - 5), vec2i(i * 2 - 1, 0), i < 2); if (any(q < vec2i(0)) || any(q >= sz)) { continue; } let z = bitcast<f32>(textureLoad(om0, q, 0).x); if (z <= 0.0) { return true; } let u = (vec2f(q) + 0.5 + spotOffset(textureLoad(om2, q, 0).x)) / vec2f(sz) * 2.0 - 1.0; let p = vw.le.xyz + normalize(vw.lf.xyz + vw.lr.xyz * u.x * vw.lr.w - vw.lu.xyz * u.y * vw.lu.w) * z; if (abs(dot(p - w, g)) > far) { return true; } } return false; }
// the grown body (its number among the solids, and one more) on whose skin p lies. When new ones have come all have other numbers: what was seen of them stays true, only the number is looked up again. To forget it all instead had left every formation in view half drawn, again and again while a place was being made
fn bodyAt(p: vec3f) -> u32 { let c = vec3i(floor(p / CS)) - fld.org.xyz; if (any(c < vec3i(0)) || any(c >= vec3i(fld.dim.xyz))) { return 0u; } let cv = cellv[u32(c.x) + fld.dim.x * (u32(c.y) + fld.dim.y * u32(c.z))]; var best = 0.025; var r = 0u; for (var i = 0u; i < cv.y; i++) { let k = idx[cv.x + i]; if (prims[k].kind != 19u || any(p < prims[k].lo - 0.02) || any(p > prims[k].hi + 0.02)) { continue; } soFar_ = 0.06; let d = abs(sdPrim(prims[k], p)); if (d < best) { best = d; r = k + 1u; } } return r; }
// A cached blocker belongs to one exact surface sample. The final
// words of todo, beyond all six queues, survive the next trace.
var<private> identical_: bool;
fn shadowMemoAt(c: vec2i) -> u32 {
  let z = textureDimensions(ga);
  return 6u * (z.x + 8u) * (z.y + 8u) + u32(c.y) * z.x + u32(c.x);
}
fn recall(c: vec2i, s: Px) -> u32 {
  rim_ = false;
  // Identity reprojection preserves the packed sample exactly, including
  // its subpixel offset. Outstanding walks and borrowed samples use the
  // ordinary reprojection and keep their normal refresh priority.
  if (vw.lf.w < 0.5 && all(vw.eye.xyz == vw.le.xyz) && all(vw.f0.xyz == vw.lf.xyz) &&
      all(vw.right == vw.lr) && all(vw.up == vw.lu) && all(textureDimensions(om0) == textureDimensions(ga))) {
    let a = textureLoad(om0, c, 0);
    let spot = textureLoad(om2, c, 0).x;
    let off = spotOffset(spot);
    let r = bitcast<f32>(a.x);
    let b = textureLoad(om1, c, 0).xy;
    M.wide = (b.x >> 31u) != 0u;
    if (r > 0.0 && r <= reach1() && (spot & 1u) == 0u && all(abs(off) < vec2f(0.5))) {
      mA = a; mB = b; mO = off; M.r = r; identical_ = true;
      return 1u;
    }
  }
  let me = vec2f(c) + 0.5; let q0 = me * vw.px.xy * 2.0 - 1.0; let d = normalize(vw.f0.xyz + vw.right.xyz * q0.x * vw.right.w - vw.up.xyz * q0.y * vw.up.w); let sz = vec2f(textureDimensions(om0)); var r = s.r; var o = vec2f(0.0); var best = 1.6; var at = vec2i(-1); var was = vec2i(-1); var R = 0.0; var W = vec3f(0.0);
  for (var i = 0; i < 4; i++) { let q = floor(lastPx(vw.eye.xyz + d * r, sz) - o); if (any(q < vec2f(0.0)) || any(q >= sz)) { break; } let k = vec2i(q); if (all(k == was)) { break; } was = k; let z = bitcast<f32>(textureLoad(om0, k, 0).x); if (z <= 0.0) { break; } o = spotOffset(textureLoad(om2, k, 0).x);
    let u = (q + 0.5 + o) / sz * 2.0 - 1.0; let w = vw.le.xyz + normalize(vw.lf.xyz + vw.lr.xyz * u.x * vw.lr.w - vw.lu.xyz * u.y * vw.lu.w) * z; let e = nowPx(w) - me; let m = max(abs(e.x), abs(e.y)); r = distance(w, vw.eye.xyz); if (m < best) { best = m; at = k; mO = e; W = w; R = r; } if (m < 0.5) { break; } }
  // nothing just there: while there is no time to look for all surfaces only some pixels know theirs, and if each asked for its very own place alone, moving would lose them all again. What a neighbour saw will do until this one is looked at
  var lent = false; if (at.x < 0 && was.x >= 0 && textureLoad(om0, was, 0).y == 0u) { lent = true; let k0 = was; for (var i = 0; i < 8; i++) { let j = select(i, 8, i == 4); let k = k0 + vec2i(j % 3 - 1, j / 3 - 1); if (any(k < vec2i(0)) || any(k >= vec2i(sz))) { continue; } let z = bitcast<f32>(textureLoad(om0, k, 0).x); if (z <= 0.0 || /* only borrowed itself */ (textureLoad(om2, k, 0).x & 1u) == 1u) { continue; } let q = vec2f(k); let o1 = spotOffset(textureLoad(om2, k, 0).x); let u = (q + 0.5 + o1) / sz * 2.0 - 1.0; let w = vw.le.xyz + normalize(vw.lf.xyz + vw.lr.xyz * u.x * vw.lr.w - vw.lu.xyz * u.y * vw.lu.w) * z; let e = nowPx(w) - me; let m = max(abs(e.x), abs(e.y)); let far = distance(w, vw.eye.xyz); /* of the same surface only, or everything thin gets a hem of itself */ if (m < best && abs(far - s.r) < 0.05 + 0.02 * s.r) { best = m; at = k; mO = e; W = w; R = far; } } }
  if (at.x < 0) { return 0u; }
  let spot = textureLoad(om2, at, 0).x;
  lent = lent || (spot & 1u) == 1u;
  // something nearer may have moved before it since: how far (in pixels) things at two distances have shifted against each other
  let lat = length(cross(d, vw.eye.xyz - vw.le.xyz)) / vw.px.z; mA = textureLoad(om0, at, 0); mB = textureLoad(om1, at, 0).xy; let g = tco(mA.w); var doubt = (R - s.r) * abs(dot(g, d)) > 0.04 && lat * (1.0 / s.r - 1.0 / R) > 0.5;
  if (!doubt && lat > 0.05) { for (var i = 0; i < 8; i++) { let a = f32(i) * 2.399963; let far = 2.0 + f32(i) * 0.9; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * far), vec2i(0), vec2i(textureDimensions(ga)) - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { let z = textureLoad(gc, q, 0).w / w; /* it can only have come as far as it has shifted in this one picture */ if (z < R - 0.10 && lat * (1.0 / z - 1.0 / R) + 1.5 > far) { doubt = true; break; } } } }
  if (vw.lf.w > 0.5 && (mB.y & (HARD - 1u)) > 0u) { /* bare rock has only the mark HARD there and no number: taken for one, all rock in sight was forgotten with every new plan */ let k = bodyAt(W); if (k == 0u) { return 0u; } mB.y = (mB.y & 0xfff00000u) | k; }
  mA.x = bitcast<u32>(R); memOf(mA, mB); M.r = R; M.w = W; if (R > reach1()) { return 0u; }
  if (!doubt && !lent && (lat > 0.05 || dot(vw.f0.xyz, vw.lf.xyz) < 0.9999995)) {
    // An outline normally needs a new subpixel sample every frame. If
    // the last trace lands near the new jittered ray, asking the
    // neighbours and tracing again buys no new coverage. Only skip once:
    // copying the hit clears the fresh bit. Keep the usual periodic refresh.
    let offset = mO - vw.turn.yz;
    let same = (spot & 0x10000u) != 0u && vw.lf.w < 0.5 &&
        dot(vw.f0.xyz, vw.lf.xyz) > 0.999 && dot(offset, offset) < 0.0625 &&
        abs(R - s.r) < 0.012 + 0.002 * R && dot(s.g, g) > 0.90;
    if (!same) { rim_ = atRim(at, W, g, R); }
  }
  return select(select(1u, 3u, lent), 2u, doubt);
}
// Close to the eye, the short way: the splat's depth is a good first guess, so the surface is found by stepping back and forth along the line of sight, and its fine shape is asked for along the surface only.
// on: how far a walk that was broken off in the last picture had come (steps, bit 6: it grazed something, bit 7: and is past it), had = -t then. A picture waits for its longest walk, so none takes more than LEASH steps at once
const LEASH = 9; const STRIDE = 9;
var<private> held_: vec2f;
// The rock is not where the splat of this pixel is: it lies off it (a wide one at an edge) and is not to be seen. What splats are there further back, somewhat further round? Q_ says where
var<private> gone_: bool;
var<private> open_: bool; // offRock() saw open dark near this pixel: only then may a pixel go dark. In a passage whose walls close all round, a line of sight that has gone past its splat has only not met the rock yet, and every ledge got black dashes
var<private> free_: bool; // the line of sight ended in free air, a hand and more from any rock: nor is there a ledge that it runs along
fn offRock(c: vec2i, d: vec3f, r0: f32, t: f32) -> Px { let sz = vec2i(textureDimensions(ga)) - 1; let far = clamp(0.35 / (r0 * vw.px.z), 12.0, 90.0); var z: Px; z.ok = false; var none = 0; var best = max(t - 0.1, r0 + 0.08); var at = vec2i(-1); /* the farthest of them: the next one behind is often only another splat that sticks out over the same edge */ for (var i = 0; i < 16; i++) { let a = f32(i) * 2.399963; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * far * sqrt((f32(i) + 1.0) / 16.0)), vec2i(0), sz); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { let r = textureLoad(gc, q, 0).w / w; if (r > best) { best = r; at = q; } } else { none++; } } open_ = none > 1; if (at.x >= 0) { Q_ = at; return fetch(at, d); } return z; }
fn closerB(s0: Px, d: vec3f, c: vec2i, had0: f32, step: u32) -> Px {
  let had = max(had0, 0.0); held_ = vec2f(0.0); gone_ = false; free_ = false; M.r = 0.0; still_ = false; Q_ = c; var wide = false; var s = s0; if (!s.ok) { let r = around(c, 0.0); if (r > 1e8) { return s; } Q_ = nearestPx(c, r); s = fetch(Q_, d); if (s.metal < -0.2 && fld.dim.w == 0u) { return s0; } s.r = r; s.p = vw.eye.xyz + d * r; if (fld.dim.w == 0u && r > vw.px.w) { return s0; } } if (s.r > max(vw.px.w, vw.fwd.w)) { return s; }
  // a hard pressed card asks the rock only near the eye; what has grown there (vw.fwd.w: how far) keeps its true shape, or it looks like plastic with a soft rim
  let only = s.r > vw.px.w; var far1 = vw.px.w; if (only) { far1 = vw.fwd.w; }
  let r0 = s.r; var t = max(s.r - 0.012, 0.03); tn = 0u; if (s0.ok && TRY != 4u) { let at = (u32(c.x) / 8u + u32(c.y) / 8u * ((textureDimensions(ga).x + 7u) / 8u)) * 64u; if (tl[at] < 64u) { tn = at + 1u; nn = i32(tl[at]); } } if (tn == 0u) { nn = -1; } var far = false;
  // a thin thing right beside this pixel may have too few splats to cover it here: then the walk begins in front of it
  var rS = -1.0; let tn0 = tn; let nn0 = nn;
  // had: what was seen here before lies so far off. Then it is only felt whether something has come before it
  if (s0.ok) { var rr = 1e9; if (had > 0.0) { rr = s.r; } var rq = c; /* so far as a splat and a half reach, seen from here: of a plate of rock on its edge, thinner than they lie apart, there are only a few, and what is between them was left out: discs in the air */ let ring = clamp(0.018 / (s.r * vw.px.z) / 8.3, 1.0, 5.0); for (var i = 0; i < 10; i++) { let a = f32(i) * 2.399963; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * (2.0 + f32(i) * 0.7 * ring)), vec2i(0), vec2i(textureDimensions(ga)) - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { let z = textureLoad(gc, q, 0).w / w; if (z < rr) { rr = z; rq = q; } } }
    if ((rr < s.r - 0.10 || had > 0.0) && -had0 < rr + 0.09) { rS = rr; t = max(rr - 0.05, 0.03); let at = (u32(rq.x) / 8u + u32(rq.y) / 8u * ((textureDimensions(ga).x + 7u) / 8u)) * 64u; /* the list of that square holds for a box 13 cm wider than its own points (tiles.wgsl); the way goes 9 cm along and as far aside as that pixel lies from this one */ if (tl[at] < 64u && (2.0 + 6.3 * ring) * vw.px.z * rr < 0.09) { tn = at + 1u; nn = i32(tl[at]); } else { tn = 0u; nn = -1; } } }
  let e = max(r0 * vw.px.z * 1.5, 0.003);
  /* what stone it is that was met: the three questions for its slope may meet the mud beside it, and then its look was that of neither */ var wS = 0u; var wL = vec3f(0.0); var wZ = vec3f(0.0); var wP = vec3f(0.0); var wI = 0.0; var wA = 1.0; var ph = 0; var g = vec3f(0.0); var pt = 0.0; var pv = 0.0; var v0 = 0.0; var hh = Hit(0.0, 0u, 0u, vec2f(0.0), vec3f(0.0), vec3f(0.0));
  let leash = select(LEASH, STRIDE, distance(vw.eye.xyz, vw.le.xyz) > 0.002);
  var graze = false; var past = false; let i0 = i32(step & 63u); if (had0 < 0.0) { t = max(-had0, 0.03); pt = t; pv = 1e9; graze = (step & 64u) > 0u; past = (step & 128u) > 0u; if (rS < 0.0 && abs(t - r0) > 0.06) { far = true; nn = -1; } }
  //CAST var cd1 = 1e3; var cr1 = 1e3; var ck1 = 0u;
  for (var i = i0; i < 64; i++) { if (ph == 0 && pv < 1e8) { free_ = pv > 0.15; }
    // through open air in one go
    //CAST if (ph == 0 && (i > i0 || had0 < 0.0)) { let from_ = t; for (var k = 0; k < 48; k++) { let a = airAt(vw.eye.xyz + d * t); if (a < 0.08) { break; } t += a; if (t > far1 * 1.3) { break; } } if (t > from_) { pt = t; pv = 1e9; free_ = true; if (!far && rS < 0.0 && abs(t - r0) > 0.06) { far = true; nn = -1; } if (t > far1 * 1.3) { break; } } }
    if (ph == 0 && i >= i0 + leash) { if (had > 0.0) { still_ = true; } else { held_ = vec2f(f32(u32(i) | select(0u, 64u, graze) | select(0u, 128u, past)), t); /* underground too: there the walk goes on to the far wall, over many pictures, and until it was there the bare disc of a coarse splat stood on every crest */ if (s0.ok && !only && t > r0 + 0.05 && s0.metal > -0.2 && /* it runs along the rock, a hand before it: then the splat is right */ (pv > 0.05 || fld.dim.w == 0u)) { gone_ = offRock(c, d, r0, t).ok || (t > r0 + 0.2 && (open_ || free_ || fld.dim.w == 0u)); } else if (!s0.ok && fld.dim.w != 0u && t > r0 + 0.2) { /* only borrowed, and there was nothing to it */ if (offRock(c, d, r0, t).ok || open_ || free_) { gone_ = true; Q_ = c; } } } nn = -1; return s0; } if (ph == 0 && had > 0.0 && t > min(rS + 0.09, had - 0.02)) { still_ = true; return s; } if (ph == 0 && rS > 0.0 && t > rS + 0.09) { rS = -1.0; t = max(r0 - 0.012, t); tn = tn0; nn = nn0; pt = t; pv = 1e9; } var q = vw.eye.xyz + d * t; if (ph > 0) { q = s.p; q[ph - 1] += e; } let H = map(q); let v = H.d;
    //CAST if (i == i0) { if (castD_ < 0.05 + t * 0.01) { far1 = max(far1, vw.fwd.w); wide = true; } else if (only && had <= 0.0) { return s; } }
    //CAST if (ph == 0) { cd1 = castD_ - v; ck1 = castK_; cr1 = castR_; }
    // how near counts as met: half a pixel. With more, whatever a line of sight only passes gets a flat rim as wide as that. Just under the surface, or when the steps run out on the way in, more will do
    if (ph == 0 && v < 0.06) { graze = true; } /* It went by the splat and there was no rock: a blade of rock thinner than a splat, a lone one at a seam. Were it given up now that splat would be shown as it is, a disc hanging in the air. So it goes on to what stands behind (at most 56, for 63 means something else on the list) */ let most = select(select(12, 28, graze), 56, t > r0 + 0.05 && ph == 0); var tol = max(0.0004, t * vw.px.z * 0.5); if (i >= 3 && v < 0.0) { tol = max(tol, select(0.0025, 0.02, i >= most)); } else if (i >= 1 && pv < 1e8 && v < pv && (pv - v) > 0.7 * (t - pt)) { tol = max(tol, 0.005); } else if (i >= 2 && v < pv) { tol = max(tol, select(0.0025, 0.02, i >= most)); }

    if (ph == 0) { if (abs(v) < tol) { ph = 1; hh = H; v0 = v; wS = stwS_; wL = stwL_; wZ = stwZ_; wP = stwP_; wI = mixI_; wA = mixA_; if (abs(t - r0) > 0.06) { let qz = nearestPx(c, t); let z = fetch(qz, d); if (z.ok) { s = z; Q_ = qz; } } s.r = t; s.p = q; continue; }
      var st = v; let dv = v - pv; if (i > 0 && pv < 1e8 && abs(dv) > 1e-6) { let w = -v * (t - pt) / dv; if (w * v > 0.0) { let m = select(3.0 * abs(v), min(12.0 * abs(v), 0.03 + abs(v)), TRY != 0u); st = clamp(w, -m, m); } else if (v > 0.0) { st = v * 1.6 + 0.002; } } st = clamp(st, -0.05, 1.3); let gone = !past && v > 0.02 && v > pv && t > r0; pt = t; pv = v; t += st; /* past the thing it only grazed: on to just before what the splats show behind it */ if (gone) { past = true; let rb = around(c, r0 + 0.08); if (rb < far1 * 1.2 && rb - 0.06 > t) { t = rb - 0.06; pv = 1e9; } } if (!far && rS < 0.0 && abs(t - r0) > 0.06) { far = true; nn = -1; } if (t > far1 * 1.3 || t < 0.02 || i > most) { break; } }
    else { g[ph - 1] = v - v0; ph++; if (ph == 4) { break; } } }
  nn = -1; if (ph == 0 && had > 0.0) { still_ = true; return s; }
  // It ran along the rock, closer than a hand, until the steps were used up: so the splat here does lie on it. What stands behind was shown instead, and close under a low ceiling the dark of the hall beyond stood in it as black flecks
  if (ph == 0 && fld.dim.w != 0u && s0.ok && !only && s0.metal > -0.2 && pv < 0.05 && t <= far1 * 1.3) { Q_ = c; return s0; }
  if (ph == 0) { /* up to t there is nothing, the walk has shown that: only what is further counts. A splat just behind this one is often only the next that sticks out over the same edge */ var r = around(c, select(r0 + 0.08, max(r0 + 0.08, t - 0.1), fld.dim.w != 0u)); for (var i = 0; i < 2; i++) { if (r > 1e8) { break; } Q_ = nearestPx(c, r); let z = fetch(Q_, d); if (z.ok && (z.r > far1 || z.metal < -0.2 || fld.dim.w != 0u || t < far1 * 1.3)) { return z; } r = around(c, far1); } // leaves are no solids: the walk along the line of sight cannot have met them
    if (s0.ok && !only && t > r0 + 0.05 && s.metal > -0.2) { let z = offRock(c, d, r0, t); /* half a metre past the splat and still no rock: whatever is there, the splat is not, even if nothing behind it is known yet */ if (z.ok || fld.dim.w == 0u || (t > r0 + 0.5 && (open_ || free_))) { return z; } }
    /* and where this pixel has no splat of its own the borrowed one is given back when there was nothing to it, or everything before the dark has a hem */ if (fld.dim.w == 0u && t > far1 * 1.3) { s.ok = false; } if (fld.dim.w != 0u && !s0.ok && t > r0 + 0.5) { let z = offRock(c, d, r0, t); if (z.ok || open_ || free_) { return z; } } return s; } if (ph != 4) { return s; }
  let ng = normalize(g + vec3f(1e-9)); s.g = ng; let on = s.p; let m3 = tb(ng); let e2 = max(s.r * vw.px.z, 0.0006); var mm = vec3f(0.0); var h = hh; stwS_ = wS; stwL_ = wL; stwZ_ = wZ; stwP_ = wP; mixI_ = wI; mixA_ = wA;
  //CAST castD_ = cd1 + hh.d; castK_ = ck1; castR_ = cr1;
  // A pixel covers more rock at a grazing angle. Give the relief its
  // equal-area width before evaluating any of the three height samples.
  //CAST FOOT_ = e2 * inverseSqrt(max(abs(dot(ng, d)), 0.16));
  for (var i = 0; i < 3; i++) { var q = s.p; if (i > 0) { q += m3[i - 1] * e2; } let L = local(hh, q); if (i == 0) { h = L; } mm[i] = scene_micro(q, ng, L); /* mud that covers a mound of stones lies 3.7 cm over them: with 4 for the most every ripple on it was thrown out, and bare splats with half a shadow stood there in rows */ if (i == 0 && abs(v0 - mm.x) > PUT) { return s; } }
  let p = s.p + ng * (mm.x - v0); s.p = p; FOOT_ = s.r * vw.px.z; var n = normalize(ng - (m3[0] * (mm.y - mm.x) + m3[1] * (mm.z - mm.x)) / e2); if (TRY == 3u) { s.n = n; return s; }
  // Loose ground seen flat from afar: one sample falls behind a grain or a pebble, and its slope, turned from the eye and the lamp, stood for the whole pixel: dark specks all over the sand while one walked, gone when one stood. What is turned away takes up next to nothing of a pixel
  //CAST if (h.mat == 2u || h.mat == 3u || h.mat == 4u || h.mat == 20u) { let gv = max(-dot(ng, d), 0.0); let nv = -dot(n, d); let k = (1.0 - smoothstep(0.0, 0.75 * gv + 0.02, nv)) * smoothstep(1.0, 2.6, s.r); n = normalize(mix(n, ng, 0.85 * k)); }
  //CAST if (h.mat >= CASTS) { n = castN(h.mat & 0x7fffffffu, p, n, FOOT_); }
  //GLACIER iceWindow_ = 0.0; iceFoot_ = 0.0;
  let m = scene_material(p, n, ng, h, Ctx(sat(s.bend), sat(-s.bend), s.sky, 0.0)); if (max(m.glow.x, max(m.glow.y, m.glow.z)) > 0.02) { return s; }
  /* clear ice has melted smooth: the slope over some cells, else every one of them would bend the light its own way */
  //CAST if (h.mat >= CASTS && mixI_ * castC_ > 0.3) { let k = h.mat & 0x7fffffffu; n = castN(k, p, n, castCell(k) * 4.0); }
  //CAST if (corrosion_.w > 0.0) { n = normalize(n + corrosion_.xyz); }
  M = Mem(s.r, on, mm.x - v0, clamp(m.albedo, vec3f(0.0), vec3f(1.0)), n, ng, clamp(m.rough, 0.04, 1.0), sat(m.metal), 1.0, 0.0, 0u, mixI_, 1.0, wide);
  //CAST M.lone = sat((castR_ - castD_) / 0.005); if (h.mat >= CASTS) { M.clear = castC_; M.k = (h.mat & 0x7fffffffu) + 1u; M.open = castOpen(h.mat & 0x7fffffffu, p, n); } else if (h.mat != 2u && h.mat != 4u && h.mat != 19u) { /* neither mud nor sand: nothing leaves a dent in it (trod) */ M.k = HARD; }
  //GLACIER if (h.mat < CASTS && mixI_ > 0.5) { M.clear = iceWindow_; M.open = iceFoot_; }
  return wear(s); }
fn closer(s0: Px, d: vec3f, c: vec2i, had: f32, on: u32) -> Px { if (s0.ok && s0.metal < -0.2) { return s0; } if (TRY == 2u) { return s0; } return closerB(s0, d, c, had, on); }
// something far off that is seen through a hole among splats close by: then most of what lies round it is much nearer
fn holed(c: vec2i, r: f32) -> bool { var n = 0; let sz = vec2i(textureDimensions(ga)) - 1; let most = min(r * 0.6, max(vw.px.w, vw.fwd.w)); for (var i = 0; i < 12; i++) { let a = f32(i) * 2.399963; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * (3.0 + f32(i) * 1.5)), vec2i(0), sz); let w = textureLoad(ga, q, 0).w; if (w > 0.004 && textureLoad(gc, q, 0).w < most * w) { n++; } if (i == 3 && n < 2) { return false; } } return n > 7; }
var<private> still_: bool; // closer() found that what was seen here before is still what is seen
var<private> Q_: vec2i; // the pixel whose splats closer() took in the end
var<workgroup> wn: atomic<u32>; var<workgroup> wat: u32;
// Where a walk met nothing in the last picture none is begun again before this pixel's turn comes; one that was broken off goes on (mT = -t, mS: how it stood). 0: walk, 1: mA says it
var<private> mT: f32; var<private> mS: u32; var<private> mQ: u32; var<private> mG: u32;
fn missed(c: vec2i, s: Px, deep: bool) -> u32 { mT = 0.0; mS = 0u; let sz = vec2f(textureDimensions(om0)); let q0 = (vec2f(c) + 0.5) * vw.px.xy * 2.0 - 1.0; let d = normalize(vw.f0.xyz + vw.right.xyz * q0.x * vw.right.w - vw.up.xyz * q0.y * vw.up.w); let q = floor(lastPx(vw.eye.xyz + d * select(6.0, s.r, s.ok), sz)); if (any(q < vec2f(0.0)) || any(q >= sz)) { return 0u; } let k = vec2i(q); let a = textureLoad(om0, k, 0); if (a.x != 0u || a.y == 0u) { return 0u; }
  let on = dot(d, vw.eye.xyz - vw.le.xyz);
  // That one saw by the splat holds for this splat only. Rock that has just come out from behind an edge took it over from the edge, and low ceilings were full of black specks for seconds: the dark hall behind showed through them
  var same = true; if (s.ok) { let r1 = bitcast<f32>(textureLoad(om1, k, 0).y); same = r1 <= 0.0 || abs(r1 - s.r - on) < 0.04 + 0.02 * s.r + 2.0 * s.r * vw.px.z / max(abs(dot(s.g, d)), 0.05); if (!same && (a.y == 1u || a.y >= 0x80000000u)) { return 0u; } }
  if ((a.y & 0x8000000fu) == 2u) { /* after a leap, however short, the way already gone is another one */ if (distance(vw.eye.xyz, vw.le.xyz) > 0.4) { return 0u; } mT = -max(bitcast<f32>(a.z) - on - 0.5 * length(vw.eye.xyz - vw.le.xyz), 0.03); mS = (a.y >> 4u) & 255u; mG = select(0u, a.y & 0x1000u, same); mQ = 0u; if (a.w > 0u && same && /* in a picture of another size the neighbour lies elsewhere */ all(textureDimensions(om0) == textureDimensions(ga))) { let p = vec2i(vec2u(a.w & 0x7fffu, (a.w >> 16u) & 0x7fffu)) + c - k; if (all(p >= vec2i(0)) && all(p < vec2i(textureDimensions(ga)))) { mQ = 0x80000000u | u32(p.x) | (u32(p.y) << 16u); } } mO = spotOffset(textureLoad(om2, k, 0).x); return 0u; }
  // One saw by the splat here, on to other splats behind it or to nothing: that goes along while one moves, or the bare disc is back with every step
  /* its own splat was right (closerB) */ if (s.ok && !deep && a.y >= 0x80000000u && fld.dim.w != 0u && (a.y & 0x7fffffffu) == ((u32(k.x) << 1u) | (u32(k.y) << 16u))) { mA = vec4u(0u, 4u, 0u, 0u); mB = vec2u(0u); mO = vec2f(0.0); return 4u; }
  if (s.ok && !deep && (a.y == 1u || a.y >= 0x80000000u)) { /* what stands behind moves less than the splat in front: it is looked up anew */ mB = vec2u(0u); mO = vec2f(0.0); var z = offRock(c, d, s.r, select(bitcast<f32>(a.z) - on - 0.15, /* nothing was met at all: then only what lies beyond the search can be there */ max(vw.px.w, vw.fwd.w), a.y == 1u)); /* what stood behind has gone out of sight: then whatever else is behind. The disc itself has been passed, it never comes back */ if (!z.ok && a.y != 1u) { z = offRock(c, d, s.r, s.r + 0.3); } if (z.ok) { mA = vec4u(0u, 0x80000000u | (u32(Q_.x) << 1u) | (u32(Q_.y) << 16u), bitcast<u32>(z.r), oct(z.g)); } else { /* z: it was free air */ let f = select(bitcast<f32>(a.z) - on > s.r + 1.0, a.z == 1u, a.y == 1u); mA = vec4u(0u, select(4u, 1u, open_ || f || fld.dim.w == 0u), select(0u, 1u, f), 0u); } return 4u; }
  // the search met no surface just here (as far off, where only what has grown is asked for): that holds while one moves on, and is looked at once more when there is time
  if (s.ok && !deep && (a.y >= 0x80000000u || (a.y == 4u && s.r > vw.px.w)) && (distance(vw.eye.xyz, vw.le.xyz) > 0.002 || dot(vw.f0.xyz, vw.lf.xyz) < 0.9999995)) { mA = vec4u(0u, 4u, 0u, 0u); mB = vec2u(0u); mO = vec2f(0.0); return 4u; }
  if (any(textureDimensions(om0) != textureDimensions(ga)) || (a.y == 4u) != deep || distance(vw.eye.xyz, vw.le.xyz) > 0.002 || dot(vw.f0.xyz, vw.lf.xyz) < 0.9999995) { return 0u; } mA = a; mB = vec2u(0u); mO = vec2f(0.0); if (a.y >= 0x80000000u) { let p = vec2i(vec2u((a.y >> 1u) & 0x7fffu, (a.y >> 16u) & 0x7fffu)) + c - k; if (any(p < vec2i(0)) || any(p >= vec2i(sz))) { return 0u; } mA.y = 0x80000000u | (u32(p.x) << 1u) | (u32(p.y) << 16u); mA.z = bitcast<u32>(max(bitcast<f32>(a.z) - on, 0.02)); } return 1u; }
// first every pixel looks whether its surface is known; the others are put on a list, square by square, so that the card's lanes are all busy with the long way
// The list has six parts, each with a count of its own (argsW 4 to 9). When there is no time for all, one pixel out of every two by two comes first, spread evenly over the picture, then the next; then those that borrowed what they show from a neighbour, or may have something new before them; those that are known and are only looked at once more come last. Taken as they come, whole rows of eight would stay soft beside sharp ones: the picture falls into combs
var<workgroup> w5: array<atomic<u32>, 6>; var<workgroup> at5: array<u32, 6>;
fn partAt(i: u32) -> u32 { let z = textureDimensions(ga); return min(i, 4u) * partOf() + select(0u, z.x * z.y, i == 5u); }
fn partOf() -> u32 { let z = (textureDimensions(ga) + 1u) / 2u; return z.x * z.y; }
// Beyond vw.px.w only what has grown there is looked for; is any near this pixel? Without asking, every pixel of a plain wall far off went on the list in every picture as long as the eye moved, a third of the picture in a hall, and the near ones waited behind them
fn grownNear(c: vec2i) -> bool { let sz = vec2i(textureDimensions(ga)); let nx = (u32(sz.x) + 7u) / 8u; for (var i = 0; i < 5; i++) { let q = clamp(c + select(vec2i(0), select(vec2i(0, i * 14 - 49), vec2i(i * 14 - 21, 0), i < 3), i > 0), vec2i(0), sz - 1); if (tl[(u32(q.x) / 8u + u32(q.y) / 8u * nx) * 64u + 63u] > 0u) { return true; } } return false; }
@compute @workgroup_size(8, 8) fn known(@builtin(global_invocation_id) g: vec3u, @builtin(local_invocation_index) li: u32) {
  EYE = vw.eye.xyz; let c = vec2i(g.xy); var k = 0xffffffffu; var wait_ = false; var part5 = 5u; var had = 0.0; var how = 0u;
  if (all(g.xy < textureDimensions(ga))) { let s = fetch(c, ray(vec2f(c) + 0.5)); var A = vec4u(0u); var B = vec2u(0u); var o = vw.turn.yz;
    let deep = s.ok && s.metal > -0.2 && s.r > max(vw.px.w, vw.fwd.w); if (s.ok && !deep && s.metal > -0.2 && s.r > vw.px.w && !grownNear(c)) { A = vec4u(0u, 4u, 0u, 0u); } else if (!(s.ok && (s.metal < -0.2 || deep)) || (deep && fld.dim.w == 1u && holed(c, s.r))) { var w = 0u; let again = afresh(c, select(1.0, s.r, s.ok)); if (vw.le.w > 0.5 && vw.turn.x >= 0.0) { if (s.ok && !deep) { w = recall(c, s); } if (w == 0u && (!again || (s.ok && !deep))) { w = missed(c, s, deep); /* a walk that is under way is not begun anew, or the long ones never came to their end */ if (again && w != 4u) { w = 0u; } had = mT; how = mS; if (how > 0u) { /* along the same line as before: how far (the root of it), and where in the pixel */ o = mO; let e = vec2u(clamp(mO + 0.5, vec2f(0.0), vec2f(1.0)) * 255.0 + 0.5); had = bitcast<f32>(u32(sqrt(sat(-mT / FARWALK)) * 65535.0) | (e.x << 16u) | (e.y << 24u)); } } } if (w > 0u) { A = mA; B = mB; o = mO; } if (w == 4u) { /* 61: carried along from the picture before, and looked at again. If that takes more steps than one picture has, it goes on in the next (sought) */ how = select(63u, 61u, mA.y == 1u || mA.y >= 0x80000000u); w = 0u; } else if (w == 3u) { how = 63u; w = 0u; part5 = 4u; wait_ = true; }
    // Positive hits only. A turn, disocclusion, borrowed sample, changed
    // plan or unfinished search still goes through the usual queues.
    // Refresh the interior of a surface in adjacent tiles together. The
    // four banks of 16 frames cover the same 64 frames as two of 32,
    // even while another piece elsewhere keeps the short schedule alive.
    let tile = g.xy / 8u;
    let moving = distance(vw.eye.xyz, vw.le.xyz);
    let close = moving > 0.02 * s.r;
    let tracked = moving > 0.002 && moving < 0.4 && !close && vw.lf.w < 0.5 &&
        dot(vw.f0.xyz, vw.lf.xyz) > 0.999 && all(abs(mO) < vec2f(0.75));
    let stable = identical_ && vw.haze.w > 1.5;
    let regular = vw.turn.w == 16.0 || vw.turn.w == 32.0;
    let banks = select(4u, 2u, vw.turn.w == 32.0);
    let bank = (tile.x / 8u) ^ (tile.y / 4u) ^ (u32(vw.misc.x) / max(1u, u32(vw.turn.w)));
    // Keep open levels on their existing schedule. A stationary cave hit
    // also alternates on a lower bit of the Halton offset. The eye's ray
    // still samples both halves of its pixel, even after many cycles.
    let cave = fld.dim.w == 1u;
    let spread = regular && A.x != 0u && ((stable && (cave || vw.turn.w == 32.0)) || (cave && tracked));
    let extra = (u32((vw.turn.y + 0.5) * 8.0) ^ (tile.x / 16u)) & 1u;
    let due = (bank & (banks - 1u)) == 0u && (!cave || !stable || vw.turn.w != 32.0 || extra == 0u);
    let refresh = again && (!spread || due);
    if (w == 1u && (refresh || rim_)) { /* it is looked at once more; if that takes too long, what was known stands (63). Where no surface was met before, the walk goes on in the next picture (62), or a splat that lies off the rock would stand there for good */ how = select(63u, 62u, A.x == 0u); w = 0u; } if (w != 1u) { if (w == 2u) { had = M.r; } if (w == 2u) { part5 = 4u; } if (A.x == 0u && A.y == 0u) { wait_ = true; part5 = ((g.x & 1u) + 2u * (g.y & 1u) + u32(vw.misc.x) * 3u) & 3u; /* and if there is no time for it in this picture, how far it had come is kept. It was forgotten: beside a crest, where a line of sight has to go by a splat and on for seven pictures, the bare splats stood in the air for seconds */ /* (the count is in the lower six bits: with the flags above it a walk that had grazed something was taken for something else, and lost its way whenever a picture had no time for it) */ if (how > 0u && (how & 63u) < 62u) { A = vec4u(0u, 2u | (how << 4u) | mG, bitcast<u32>(-mT), mQ); } } k = atomicAdd(&w5[part5], 1u); } }
    if (vw.haze.w > 0.0 && (vw.haze.w < 1.5 || !identical_ || k != 0xffffffffu)) {
      todo[shadowMemoAt(c)] = 0u;
    }
    if (A.x == 0u) { /* how far off the splat is that this is about */ B = vec2u(0u, select(0u, bitcast<u32>(s.r), s.ok)); } textureStore(nm0, c, A); textureStore(nm1, c, vec4u(B, 0u, 0u)); /* where there is no surface to be remembered the splats of this picture are shown, as they lie in it */ let bare = A.x == 0u && !wait_; if (bare) { o = vw.turn.yz; } textureStore(nm2, c, vec4u(spotOf(o, wait_, bare), 0u, 0u, 0u)); }
  workgroupBarrier(); if (li == 0u) { var n = 0u; for (var i = 0u; i < 6u; i++) { let m = atomicLoad(&w5[i]); n += m; if (m > 0u) { at5[i] = atomicAdd(&argsW[4u + i], m) + partAt(i); } } if (n > 0u) { let at = atomicAdd(&argsW[3], n); /* no more than the picture has time for (sought) */ atomicMax(&argsW[0], min((at + n + 63u) / 64u, u32(vw.tpos.w))); } } workgroupBarrier(); if (k != 0xffffffffu) { let to = at5[part5] + k; todo[to * 2u] = (g.x + g.y * textureDimensions(ga).x) | (how << 24u); /* which pixel, counted through the whole picture: engine.rs (`fits`) sees to it that it has no more than 24 bits can count */ todo[to * 2u + 1u] = bitcast<u32>(had); } }
// what is not known is traced. x = 0: no surface was met; then y says what to show: 0 the splats of this pixel, 1 nothing, else those of another pixel (bits 1 to 15 and 16 to 30), z: how far off, w: which way it faces
// After a jump, or when a wall comes into view, there is more to do than one picture has time for: then squares from all over the picture are taken, and the others keep their splats until the next one
@compute @workgroup_size(64) fn sought(@builtin(global_invocation_id) g0: vec3u) {
  var g = g0; var left = u32(vw.tpos.w) * 64u; var part5 = 0u;
  // Queue five already has an answer. While walking, spend at most
  // one eighth of the budget (and one percent of the picture) checking
  // it. Unfinished rays, new exposures and doubtful hits go first.
  let walking = distance(vw.eye.xyz, vw.le.xyz) > 0.002;
  let pixels = textureDimensions(ga);
  let review = min(left / 512u, max(1u, pixels.x * pixels.y / 6400u)) * 64u;
  let reserve = select((left / 256u) * 64u, review, walking && fld.dim.w == 1u);
  let kept_ = min(argsR[9], reserve);
 for (; part5 < 6u; part5++) { let n = argsR[4u + part5]; let does = min(n, select(left - kept_, select(left, min(left, kept_), walking), part5 == 5u)); if (g.x < does) { if (n > does) { let skip = f32(n) / f32(does); g.x = u32((f32(g.x / 64u) + fract(vw.misc.x * 0.618034)) * skip) * 64u + (g.x & 63u); if (g.x >= n) { return; } } break; } g.x -= does; left -= does; } if (part5 == 6u) { return; } g.x += partAt(part5); EYE = vw.eye.xyz; let u = todo[g.x * 2u]; let wide_ = textureDimensions(ga).x; let c = vec2i(vec2u((u & 0xffffffu) % wide_, (u & 0xffffffu) / wide_)); var had = bitcast<f32>(todo[g.x * 2u + 1u]); var step = u >> 24u; let moved = step == 61u; let kept = step == 63u; let anew = step == 62u; if (kept || anew || moved) { step = 0u; } var o = vw.turn.yz; if (step > 0u) { let e = todo[g.x * 2u + 1u]; let w16 = f32(e & 0xffffu) / 65535.0; had = -w16 * w16 * FARWALK; o = vec2f(f32((e >> 16u) & 255u), f32(e >> 24u)) / 255.0 - 0.5; } let q0 = (vec2f(c) + 0.5 + o) * vw.px.xy * 2.0 - 1.0; let d = normalize(vw.f0.xyz + vw.right.xyz * q0.x * vw.right.w - vw.up.xyz * q0.y * vw.up.w); var s = fetch(c, d); let deep = s.ok && s.metal > -0.2 && s.r > max(vw.px.w, vw.fwd.w); if (deep) { s.ok = false; } s = closer(s, d, c, had, step); if (still_ || (kept && held_.y > 0.0)) { return; } if (held_.y > 0.0) { textureStore(nm0, c, vec4u(0u, 2u | (u32(held_.x) << 4u) | select(0u, 0x1000u, gone_ || anew), bitcast<u32>(held_.y), select(0u, 0x80000000u | u32(Q_.x) | (u32(Q_.y) << 16u), any(Q_ != c)))); return; } textureStore(nm2, c, vec4u(spotOf(o, false, true), 0u, 0u, 0u)); if (deep && M.r <= 0.0) { textureStore(nm0, c, vec4u(0u, 4u, 0u, 0u)); return; }
  if (M.r > 0.0) { textureStore(nm0, c, memA()); textureStore(nm1, c, vec4u(memB(), 0u, 0u)); } else if (!s.ok) { textureStore(nm0, c, vec4u(0u, 1u, select(0u, 1u, free_), 0u)); } else { textureStore(nm0, c, vec4u(0u, 0x80000000u | (u32(Q_.x) << 1u) | (u32(Q_.y) << 16u), bitcast<u32>(s.r), oct(s.g))); } }
// A pixel whose line of sight has not come to its end, and whose splat is known to lie off the rock, has nothing to show; on a mound of stones, where the ways are long, whole floors were full of dark dashes as long as one walked. If surfaces are known round it, on all sides and not on one only (that is an edge, and beside it the dark is right), it shows the farthest of them. x < 0: none
fn lent(c: vec2i) -> vec2i { let sz = vec2i(textureDimensions(om0)) - 1; var o = vec2i(-1); var far = 0.0; var n = 0.0; var m = vec2f(0.0); for (var i = 0; i < 14; i++) { let a = f32(i) * 2.399963; let e = vec2f(cos(a), sin(a)); let q = clamp(c + vec2i(e * (1.8 + 1.0 * f32(i))), vec2i(0), sz); let b = textureLoad(om0, q, 0).x; if (b != 0u) { n += 1.0; m += e; if (bitcast<f32>(b) > far) { far = bitcast<f32>(b); o = q; } } } return select(vec2i(-1), o, n >= 5.0 && length(m) < 0.42 * n); }
// what was found on this pixel's line of sight, d
struct Memo { c: vec2i, a: vec4u }
fn memoAt(ok: bool, c0: vec2i) -> Memo { var m = Memo(c0, textureLoad(om0, c0, 0)); if (m.a.x == 0u && ((m.a.y == 0u && !ok) || ((m.a.y & 0x8000100fu) == 0x1002u && m.a.w == 0u))) { let q = lent(c0); if (q.x >= 0) { m = Memo(q, textureLoad(om0, q, 0)); } } return m; }
// only how far that is, 900 if it goes nowhere. What is water and what is rock is parted by this and not by the splats: a pixel at the edge of a rock that turned into water afterwards had no surface, and stood there as a white or black thread
fn farOf(s: Px, d: vec3f, c0: vec2i) -> f32 {
  let a = memoAt(s.ok, c0).a; let r = select(900.0, s.r, s.ok);
  if (a.x != 0u) { return bitcast<f32>(a.x); }
  if (a.y == 0u || a.y == 4u) { return r; }
  if ((a.y & 0x8000000fu) == 2u) {
    let off_ = (a.y & 0x1000u) != 0u;
    if ((!s.ok || off_) && a.w > 0u) { let z = fetch(vec2i(vec2u(a.w & 0x7fffu, (a.w >> 16u) & 0x7fffu)), d); return select(900.0, z.r, z.ok); }
    return select(r, 900.0, off_);
  }
  if (a.y == 1u) { return 900.0; }
  return bitcast<f32>(a.z);
}
fn found(s0: Px, d: vec3f, c0: vec2i, shadowOnly: bool) -> Px {
  let m = memoAt(s0.ok, c0); let c = m.c; let a = m.a; var s = s0; if (a.x == 0u) { if (a.y == 0u || a.y == 4u) { return s; } if ((a.y & 0x8000000fu) == 2u) { /* not at its end yet: until then the nearest splats have the say */ let off_ = (a.y & 0x1000u) != 0u; if ((!s.ok || off_) && a.w > 0u) { s = fetch(vec2i(vec2u(a.w & 0x7fffu, (a.w >> 16u) & 0x7fffu)), d); } else if (off_) { s.ok = false; } return s; } if (a.y == 1u) { s.ok = false; return s; } s = fetch(vec2i(vec2u((a.y >> 1u) & 0x7fffu, (a.y >> 16u) & 0x7fffu)), d); s.r = bitcast<f32>(a.z); s.p = vw.eye.xyz + d * s.r; s.g = tco(a.w); return s; }
  memOf(a, textureLoad(om1, c, 0).xy); M.r = bitcast<f32>(a.x); let q = (vec2f(c) + 0.5 + spotOffset(textureLoad(om2, c, 0).x)) * vw.px.xy * 2.0 - 1.0; M.w = vw.eye.xyz + select(normalize(vw.f0.xyz + vw.right.xyz * q.x * vw.right.w - vw.up.xyz * q.y * vw.up.w), d, any(c != c0)) * M.r;
  // In the exact range the receiver position, slope and metal flag
  // all come from the hit. Only lighting needs the neighbour's irradiance.
  if (shadowOnly && M.r <= reach1() * 0.7) {
    s.ok = true; s.r = M.r; s.p = M.w + M.g * M.h; s.g = M.g; s.metal = M.metal;
    return s;
  }
  if (!s.ok || abs(M.r - s.r) > 0.06) { let z = fetch(nearestPx(c, M.r), d); if (z.ok) { s = z; } } s.ok = true; mixI_ = M.ice;
  //CAST castD_ = 0.0; castR_ = M.lone * 0.005;
  return wear(s); }
// ---- the lamp's shadow. Every pixel asks the shadow map; those near an edge must feel for it along the solids themselves. These lie in thin lines, so they are gathered on a list first (the list of sought(), done with by now): the answers stand behind it, shadow and gap
fn shadeAt(c: vec2i) -> u32 { let z = textureDimensions(ga); return z.x * z.y + u32(c.y) * z.x + u32(c.x); }
@compute @workgroup_size(8, 8) fn shades(@builtin(global_invocation_id) g: vec3u, @builtin(local_invocation_index) li: u32) {
  EYE = vw.eye.xyz; let c = vec2i(g.xy); var k = 0xffffffffu;
  if (all(g.xy < textureDimensions(ga))) { let d = ray(vec2f(c) + 0.5); var e = vec2f(1.0, 0.0); let s = found(fetch(c, d), d, c, true);
    if (s.ok && vw.torch.w > 0.0 && torchAt(s.p).w > 1e-5) { var j = h33(vec3f(vec2f(c) + 0.5, vw.misc.x));
      // Fix the blocker search to the subpixel sample. Refreshing the
      // sample also changes the six blocker taps. The filter keeps turning.
      if (vw.haze.w > 0.0 && textureLoad(om0, c, 0).x != 0u) {
        let uv = spotOffset(textureLoad(om2, c, 0).x) * 0.5;
        j.y = h33(vec3f(vec2f(c), dot(uv, vec2f(37.0, 101.0)))).y;
      }
      e.x = lit(s.p, s.g, 0.009 + s.r * 0.003, j.xy, 10); e.y = gap; /* what stands less than a hand's breadth before the surface is nothing but the surface itself: the rows in which its splats lie, one step of the net higher than the next. They drew dotted lines over whole floors, and the exact look (rims) leaves so near a thing alone */ if (fld.dim.w == 1u && !bladeShadow) { e.x = mix(1.0, e.x, smoothstep(0.02 + 0.006 * s.r, 0.045 + 0.013 * s.r, gap)); }
      // Six blockers and no transmitted light: well inside the umbra.
      // A blocker close to the torch already covers a broad penumbra.
      let penumbra = gap / max(s.r, 0.05);
      let refine = fld.more.w == 0u || ((part < 1.0 || e.x > 0.05) && penumbra < 0.26);
      if (refine && !bladeShadow && part > 0.01 && e.x < 0.98 && gap > 0.05 && s.r < vw.px.w * 1.75 && s.metal > -0.2 && (fld.dim.w == 1u || fld.more.y == 0u)) {
        var prior = 0u; if (vw.haze.w > 1.5) { prior = todo[shadowMemoAt(c)]; }
        let key = pack2x16unorm(vec2f(0.0, gap / FARGAP)) >> 16u;
        if (prior != 0u && key == ((prior >> 16u) & 32767u)) {
          let solved = unpack2x16unorm(prior).x;
          e.x = select(solved, min(solved, e.x), (prior & 0x80000000u) != 0u);
        } else { k = atomicAdd(&wn, 1u); }
      }
    }
    todo[shadeAt(c)] = pack2x16unorm(vec2f(e.x, e.y / FARGAP)); }
  workgroupBarrier(); if (li == 0u) { let n = atomicLoad(&wn); if (n > 0u) { let at = atomicAdd(&argsW[3], n); wat = at; atomicMax(&argsW[0], (at + n + 63u) / 64u); } } workgroupBarrier(); if (k != 0xffffffffu) { todo[wat + k] = g.x | (g.y << 16u); } }
@compute @workgroup_size(64) fn rims(@builtin(global_invocation_id) g: vec3u) {
  if (g.x >= argsR[3]) { return; } EYE = vw.eye.xyz; let u = todo[g.x]; let c = vec2i(vec2u(u & 0xffffu, u >> 16u)); let d = ray(vec2f(c) + 0.5); let s = found(fetch(c, d), d, c, true); let at = shadeAt(c); let e = unpack2x16unorm(todo[at]); shE = e.x; gap = e.y * FARGAP; let shadow = edge(s.p, s.g);
  // The top gap bit is reserved for the map clamp. Longer rays
  // simply take the uncached path.
  if (vw.haze.w > 0.0 && e.y < 0.5) {
    todo[shadowMemoAt(c)] = pack2x16unorm(vec2f(shadow, e.y)) | select(0u, 0x80000000u, clipped_);
  }
  todo[at] = pack2x16unorm(vec2f(select(shadow, min(shadow, shE), clipped_), e.y));
}
// Direct light is separate from stored diffuse sky, bounced torch
// and emission. A wall and moving skin receive it just like the bed.
var<private> seaReceiver: bool;
fn submergedMirror(s:Px) -> vec3f {
  let t=vw.tpos.xyz;
  let level=waters[0].level;
  var y=level+seaHeight(t.xz);
  if (y<t.y+0.04 || y<s.p.y) {return vec3f(0.);}
  var q=mix(t.xz,s.p.xz,(y-t.y)/max(2.*y-t.y-s.p.y,0.01));
  y=level+seaHeight(q);
  let a=y-t.y;
  let h=y-s.p.y;
  if (a<0.04 || h<0.02) {return vec3f(0.);}
  q=mix(t.xz,s.p.xz,a/(a+h));
  let p=vec3f(q.x,y,q.y);
  let l=torchAt(p);
  if (l.w<0.0001) {return vec3f(0.);}
  let incidence=-l.y;
  let mirror=select(1.,0.02+0.98*pow(1.-sqrt(max(1.-1.77778*(1.-incidence*incidence),0.)),5.),incidence>0.66144);
  let way=distance(t,p)+distance(s.p,p);
  let beamPower=l.w*(dot(p-t,p-t)+0.02)/(way*way+0.02);
  let flux=netOf(q,h,4,3,vec4f(0.12,0.45,1.5,9.));
  let towards=normalize(p-s.p);
  let gain=mirror*beamPower*flux*max(dot(s.n,towards),0.);
  if (gain<0.0001) {return vec3f(0.);}
  return s.alb*vw.torch.rgb*exp(-vec3f(0.42,0.075,0.095)*way)*(gain/PI);
}
fn seaTorch(p:vec3f) -> vec3f {
  let lamp=vw.tpos.xyz;
  let level=waters[0].level;
  let y=level+seaHeight(lamp.xz);
  let a=lamp.y-y;
  let below=a<0.;
  let h=abs(y-p.y);
  if (h<0.01 || abs(a)<0.04 || (y>p.y)==below) {return vec3f(1.);}
  let eta=select(0.75,1.333333,below);
  let q=mix(p.xz,lamp.xz,h*eta/(abs(a)+h*eta));
  var flux=1.;
  if (below) {flux=netOf(q,h,0,4,vec4f(0.25,0.8,2.,5.));}
  else {flux=netOf(q,h,4,3,vec4f(0.12,0.45,1.5,9.));}
  let water=select(h,-a,below);
  return exp(-vec3f(0.42,0.075,0.095)*water)*(0.97*mix(1.,flux,1.-smoothstep(2.,6.,h)));
}
fn radiance(s: Px, d: vec3f, j: vec3f, full: bool) -> vec3f {
  let v = -d; var n = s.n; let leaf = s.metal < -0.2; let thru = select(0.0, sat(s.bend * 0.5 + 0.5), leaf); let metal = max(s.metal, 0.0); if (leaf && dot(n, v) < 0.0) { n = -n; } if (dot(n, v) < 0.02) { n = normalize(n + v * (0.04 - dot(n, v))); } var L = s.alb * s.irr / PI; let h0 = 0.009 + s.r * 0.003;
  if (seaReceiver && wu.org.w!=0 && s.r<18.) {
    L += s.alb*vec3f(0.46,0.50,0.52)*max(0.,dot(n,SKY_UNDER))*daylight(s.p,false);
  }
  if (vw.torch.w > 0.0) { let t = torchAt(s.p); if (t.w > 1e-5) { var sh = shE;
    var focus=vec3f(1.);
    if (wu.org.w!=0 && basinHere() && s.r<14. && (seaReceiver || sunk_)) {
      focus=seaTorch(s.p);
      if (seaReceiver && sunk_) {L+=submergedMirror(s)*sh;}
    } if (!full && !shK_) { sh = lit(s.p, s.g, h0, j.xy, 5); } let near = (1.0 - sh) * exp(-gap * 2.6) * 0.48 * mix(s.ao, 1.0, 0.35); // a nook in a lit wall gets light from the wall round it
    L += ggx(n, v, t.xyz, s.alb, s.rough, metal, 0.002) * focus * vw.torch.rgb * t.w * sh + s.alb * s.alb / PI * near * vw.torch.rgb * t.w + s.alb / PI * thru * max(-dot(n, t.xyz), 0.0) * vw.torch.rgb * t.w * select(vec3f(1.0), vec3f(1.21, 1.06, 0.57) * sh, leaf && fld.more.w != 0u); }
    var B = vec3f(0.0); var S = vec3f(0.0); let R = reflect(d, n); for (var i = 0u; i < 96u; i++) { let q = bnc[i]; if (q.p.w <= 0.0) { continue; } let w = q.p.xyz - s.p; let r2 = dot(w, w); let l = w / sqrt(r2 + 1e-5); let g = max(dot(-l, q.n.xyz), 0.0) / (r2 + 0.16); B += q.c.rgb * (max(dot(n, l), 0.0) * 0.92 + 0.08) * g; if (full) { let a = s.rough * s.rough + 0.10; let k = max(dot(R, l), 0.0); S += q.c.rgb * g * exp((k - 1.0) / (a * a)) / (a * a) * 0.10; } }
    L += B * s.alb * (1.0 - metal) * s.ao / PI * 1.45; let F = mix(vec3f(0.04), s.alb, metal); L += S * (F + (1.0 - F) * pow(1.0 - max(dot(n, v), 0.0), 5.0)) * s.ao; }
  if (full) { L += select(1.0, 0.0, leaf && fld.more.w != 0u) * s.alb * scene_lit(s.p, n, vw.misc.w) * s.ao / PI; for (var i = 0u; i < u32(vw.misc.y); i++) { let q = lights[i]; let sun = q.kind == 3u; let w = select(q.pos - s.p, -q.dir * 60.0, sun); let r = length(w); if (sun) { let c = max(dot(n, w / r), 0.0); if (c > 0.0) { L += ggx(n, v, w / r, vec3f(0.0), max(s.rough, 0.06), 0.0, q.radius) * q.color * sat(lum(s.irr) / max(lum(q.color) * c, 1e-3) * 1.6 - 0.5); } continue; } if (r > q.reach) { continue; } let e = lum(s.irr); if (e < 1e-4) { break; } let l = w / r; let sp = ggx(n, v, l, vec3f(0.0), s.rough, 0.0, q.radius / r * 0.5); L += sp * q.color / (4.0 * PI * (r * r + 0.01)) * sat(e * 4.0 * PI * r * r / max(lum(q.color), 1e-3) * 1.5); } }
  return L;
}
// sand and stone close over the water are damp: it creeps up in them, farther here than there
fn moist(s0: Px) -> Px { var s = s0; if (wu.org.w == 0 || s.r > 16.0 || s.metal < -0.2) { return s; } /* how much water lies round it, and how high: from a ring of places, for one cell alone would show its corners */ let at = (s.p.xz + s.g.xz * 0.12) / WD; waterQuery(vec2i(floor(at)),s.p.y,-1); var cov = 0.0; var hi = 0.0; var a = 0.4; for (var i = 0; i < 13; i++) { let r = 4.6 * sqrt(f32(i) / 13.0); let p = at + r * vec2f(cos(a), sin(a)) - 0.5; a += 2.39996; let c = vec2i(floor(p)); let f = p - floor(p); for (var q = 0; q < 4; q++) { let o = vec2i(q & 1, q >> 1u); let b = wvBed(c+o); if (b.w < 0.5) { continue; } let w = abs(1.0 - f32(o.x) - f.x) * abs(1.0 - f32(o.y) - f.y); cov += w; hi += w * (b.y + wsa[wvAt(c + o)].x); } } if (cov < 0.5) { return s; } let H = s.p.y - hi / cov; if (H < -0.26 || H > 0.30) { return s; } let reach = smoothstep(0.22, 0.72, cov / 13.0 + 0.16 * gn(s.p * 4.1 + 3.0) + 0.08 * gn(s.p * 13.0)); let up = 0.035 * exp2(1.6 * gn(s.p * 2.3) + 0.8 * gn(s.p * 9.0)); let k = (1.0 - smoothstep(up * 0.35, up * 1.4, H)) * reach * smoothstep(-0.26, -0.04, H); if (k <= 0.0) { return s; } let ice = smoothstep(0.0, 0.06, s.alb.b - s.alb.r); s.alb *= mix(1.0, mix(0.45, 0.92, ice), k); /* wet stone shines, wet sand hardly */ s.rough = mix(s.rough, clamp(s.rough * 0.8, 0.30, 0.78), k * k); return s; }
// Where a stream runs down steep rock no more than a hand deep, the rock carries it: its sheet lies in the rock there, and its cells have no depth (`pond` in caverns_water.rs). The rock itself is seen, streaming wet: darker, smooth, and over it threads of water that go down with the slope
fn filmed(s0: Px, c: vec2i) -> Px { var s = s0; if (s.r > 40.0 || s.metal < -0.2 || s.g.y < -0.25) { return s; }
  // A rivulet wets the rock on its own storey. Its moving head and
  // volume live in the flight ring, the dark trail slowly dries.
  if (wu.eye.w>0.5 && s.r<14.0) {
    let site = (s.p.xz+0.034*s.g.xz)/WD-0.5;
    let centre = vec2i(floor(site));
    var filmDepth = 0.0;
    for (var j=0; j<4; j++) {
      let cell = centre+vec2i(j&1,j>>1);
      let m = wsa[SKIN_AT+rockIndex(cell)];
      if (m.w!=rockKey(cell) || !wvIn(cell)) {continue;}
      let f = abs(site-vec2f(cell));
      let fade = exp(-0.13*max(wu.at.z-m.y,0.0));
      let weight = (1.0-f.x)*(1.0-f.y)*smoothstep(0.57,0.06,abs(m.x-s.p.y));
      filmDepth += weight*fade*m.z;
    }
    let wetRock = 1.0-exp(-filmDepth*510.0);
    s.alb *= 1.0-0.73*wetRock;
    s.rough = mix(s.rough,0.115,wetRock);
  }
  // Integrate contact with the four physical columns. Adjacent sheets
  // contribute together, including where the pool runs out over its lip.
  var wet = 0.0;
  var open = 0.0;
  var current = vec2f(0);
  var air = vec2f(0.0);
  var depth = 0.0;
  let bank = s.p.xz + 0.045 * s.g.xz;
  let of_ = sheetsOf(c);
  for (var i = nextSheet(of_, 0u); i < u32(vw.misc.z); i = nextSheet(of_, i + 1u)) {
    let w = waters[i];
    if ((w.mask.w & 65535u) == 0u || s.p.y > w.hi.y + 1.95 || s.p.y < w.lo.y - 0.45) { continue; }
    let film=runFilm(w,bank,s.p.y);
    open+=film.support;
    if (film.wet<=0.0) {continue;}
    let mass=film.wet;
    wet+=mass;
    depth+=film.thickness;
    current+=film.drift*mass;
    air+=film.air;
  }
  if (wet+open < 0.001) { return s; }
  // A sheet thinner than the rock detail can miss the sight line.
  // Interpolate its contact at the stone, choosing the wet column
  // separately at each corner where two courses share the bed.
  let pos=bank/WD-0.5;
  let cell=vec2i(floor(pos));
  var film: Wave;
  var weight=0.0;
  for (var j=0;j<4;j++) {
    let tap=cell+vec2i(j&1,j>>1);
    waterQuery(tap,s.p.y,ON_BED);
    let b=wvBed(tap);
    if (b.w<0.9) {continue;}
    let at=wvAt(tap);
    let h=wsa[at+SILT].z;
    if (h<=FILM || wsa[at+DRIFT].z>0.5) {continue;}
    let f=1.0-abs(pos-vec2f(tap));
    let fit=1.0-smoothstep(0.07,0.23,abs(b.x-s.p.y));
    let portion=f.x*f.y*fit;
    let a=wsa[at];
    film.deep+=portion*h;
    film.gas+=portion*airOf(a.w);
    film.v+=portion*a.yz;
    film.short+=portion*bands(wsa[at+MIX].zw);
    weight+=portion;
  }
  let local=waveWeight(bank)*min(1.0,weight);
  let contact=wet+open*local;
  if (contact<0.001) {return s;}
  let time=vw.misc.w;
  let norm=1.0/max(weight,0.001);
  film.v*=norm;
  let flow=mix(current/max(wet,0.001),film.v,max(0.40*local,open*local/contact));
  let slope = sqrt(max(0.0,1.0-sat(s.g.y)*sat(s.g.y)));
  let stream = vec3f(flow.x,-slope*length(flow),flow.y);
  let gravity = vec3f(0,-1,0)+s.g*s.g.y;
  let tangent = stream-s.g*dot(stream,s.g);
  let down = normalize(tangent+gravity*0.7+vec3f(0.0001,0,0));
  let side = cross(s.g,down);
  let speed = max(length(flow),length(tangent));
  let fine = keepw(s.r,0.021);
  let k = smoothstep(0.01,0.62,contact);
  let go = max(speed,0.32);
  let normalDepth = max(0.22,sat(s.g.y));
  let thick=min(0.14,mix(depth,film.deep*norm*normalDepth,local));
  let gas=mix(air/max(wet,0.001),film.gas*norm,local);
  let shortSlope=waterSlope(film,bank)-film.g;
  let full = k*smoothstep(0.001,0.032,thick);
  s.alb *= 1.0-full*(0.43+0.23*slope);
  s.rough = mix(s.rough,0.11+0.065*(1.0-fine),full);
  s.n=normalize(mix(s.n,s.g,0.67*full)-full*local*vec3f(shortSlope.x,0,shortSlope.y));
  if (gas.x + gas.y > 0.0) {
    // A fixed oblique plane keeps the pattern continuous across
    // changes of the rock normal, even far from the world origin.
    let planeUV = vec2f(dot(s.p.xz, vec2f(0.8, 0.6)),
                        dot(s.p.xz, vec2f(-0.48, 0.64)) + 0.72 * s.p.y);
    let vel = vec2f(dot(flow,vec2f(0.8,0.6)),dot(flow,vec2f(-0.48,0.64))-0.72*go*slope);
    // On a rock film the line of sight crosses the entire air column.
    let layer=airLayer(vec3f(planeUV.x,s.p.y,planeUV.y),vel,vec2f(0,gas.x+gas.y),time,s.r,thick,1.0);
    s.alb = mix(s.alb,vec3f(0.64,0.74,0.77)*layer.w,k*layer.z);
    s.n = normalize(s.n + k * (side * layer.x + down * layer.y));
  }
  return s;
}
// how much brighter than under smooth water: layer l of the net of light over place q of the surface
fn netAt(l: i32, q: vec2f) -> f32 { let neutral = select(1.,0.,l>=DAY_FIRST); let p = (q - wu.net.xy) / wu.net.z - 0.5; let c = vec2i(floor(p)); if (any(c < vec2i(1)) || any(c >= vec2i(CN - 2))) { return neutral; } let f = p - floor(p); let k = u32(c.x) + u32(CN) * (u32(c.y) + u32(CN) * u32(l)); let e = vec2f(c) / f32(CN); let rim = smoothstep(0.0, 0.08, min(min(e.x, e.y), 1.0 - max(e.x, e.y)));
  return mix(neutral, min(mix(mix(f32(wcs[k]), f32(wcs[k + 1u]), f.x), mix(f32(wcs[k + u32(CN)]), f32(wcs[k + u32(CN) + 1u]), f.x), f.y) / 256.0, 7.0), rim); }
// Same receiver coordinates as netcast. A receiver at an intermediate
// depth shares the two adjacent cones of light. All distances are from
// the surface, independent of where the eye happens to be.
fn seaShade(q:vec2f) -> vec2f {
  let p=(q-wu.net.xy)/(4.*wu.net.z)-0.5;
  if (any(p<vec2f(0.)) || any(p>=vec2f(95.))) {return vec2f(0.);}
  let c=vec2u(p);
  let i=SHADE_BASE+c.x+384u*c.y;
  let f=fract(p);
  let a=mix(unpack2x16float(wcs[i]),unpack2x16float(wcs[i+1u]),f.x);
  let b=mix(unpack2x16float(wcs[i+384u]),unpack2x16float(wcs[i+385u]),f.x);
  let edge=47.5-max(abs(p.x-47.5),abs(p.y-47.5));
  return mix(a,b,f.y)*vec2f(smoothstep(0.,10.,edge),1.);
}
fn dayNet(i:i32,q:vec2f) -> f32 {
  return netAt(DAY_FIRST+i,dayPoint(q,dayScale(i)));
}
fn daylight(p:vec3f, scatter:bool) -> vec3f {
  let level=waters[0].level;
  let tilt=SKY_UNDER.xz/SKY_UNDER.y;
  let h=level+seaHeight(p.xz+tilt*(level-p.y))-p.y;
  let q=p.xz+tilt*h;
  let opening=seaShade(q);
  if (h<=0. || h>8. || h>opening.y+0.46 || opening.x<=0.) {return vec3f(0.);}
  let i=select(select(0,1,h>DAY_H.y),2,h>DAY_H.z);
  let t=sat((h-DAY_H[i])/(DAY_H[i+1]-DAY_H[i]));
  // Scattering is already integrated over a jittered path. One lookup
  // in the closest cone suffices there. Keep both for a solid receiver.
  var flux=0.;
  if (scatter) {flux=dayNet(select(i,i+1,t>0.5),q);}
  else {flux=mix(dayNet(i,q),dayNet(i+1,q),t);}
  let penumbra=1.-smoothstep(opening.y+0.15,opening.y+0.46,h);
  let k=mix(opening.x,flux*min(1.,2.*opening.x),sat(h/DAY_H.x))*penumbra;
  let path=h/SKY_UNDER.y;
  return exp(-vec3f(0.44,0.145,0.18)*path)*(k*(1.-smoothstep(6.,8.,h)));
}
fn netOf(q: vec2f, h: f32, first: i32, n: i32, steps: vec4f) -> f32 { if (h < steps[0]) { return mix(1.0, netAt(first, q), h / steps[0]); } for (var i = 1; i < n; i++) { if (h < steps[i]) { return mix(netAt(first + i - 1, q), netAt(first + i, q), log(h / steps[i - 1]) / log(steps[i] / steps[i - 1])); } } return netAt(first + n - 1, q); }
// the lamp's light that the water throws up against walls and roof: it comes from the lamp's mirror image, as much of it as water mirrors at that angle, and the waves gather it into moving nets
fn thrown(s: Px, v: vec3f, j: vec3f) -> vec3f { if (wu.org.w == 0 || wu.net.w < 0.5 || vw.torch.w <= 0.0) { return vec3f(0.0); } let T = vw.tpos.xyz; var b = litBed(vec2i(floor(s.p.xz / WD))); if (b.w < 0.5) { b = litBed(vec2i(floor(mix(s.p.xz, T.xz, 0.5) / WD))); } if (b.w < 0.5) { b = litBed(vec2i(floor(mix(s.p.xz, T.xz, 0.25) / WD))); } if (b.w < 0.5) { b = litBed(vec2i(floor(mix(s.p.xz, T.xz, 0.8) / WD))); } if (b.w < 0.5) { return vec3f(0.0); } var w: vec2f; var y = b.y;
  for (var i = 0; i < 2; i++) { let H = s.p.y - y; let a = T.y - y; if (H < 0.01 || H > 9.0 || a < 0.05) { return vec3f(0.0); } w = T.xz + (s.p.xz - T.xz) * a / (a + H); let q = litBed(vec2i(floor(w / WD))); if (q.w < 0.5) { return vec3f(0.0); } y = q.y; if (basinHere() && abs(y-waters[0].level)<0.05) { y += seaHeight(w); } }
  let W = vec3f(w.x, y, w.y); let l = normalize(W - s.p); if (dot(s.n, l) <= 0.0) { return vec3f(0.0); } let q = waveOn(w,T.y,BELOW_LIGHT); let wet = smoothstep(0.002, 0.02, q.deep); if (wet <= 0.0) { return vec3f(0.0); } let t = torchAt(W); let d = distance(W, T) + distance(W, s.p); let F = 0.02 + 0.98 * pow(1.0 - clamp(t.y, 0.0, 1.0), 5.0); let r = distance(W, T); let E = t.w * (r * r + 0.02) / (d * d + 0.02) * F * wet; let on = smoothstep(0.0003, 0.0010, E * vw.torch.r); if (on <= 0.0) { return vec3f(0.0); }
  // does the water see this place? Its own shadow picture, taken from the lamp's mirror image, knows
  let k = wu.mir * vec4f(s.p + s.g * 0.02, 1.0); if (k.w < 0.05) { return vec3f(0.0); } let sz = vec2f(textureDimensions(shaw)); let uv = (k.xy / k.w * vec2f(0.5, -0.5) + 0.5) * sz; if (any(uv < vec2f(3.0)) || any(uv > sz - 4.0)) { return vec3f(0.0); } var sees = 0.0; for (var i = 0; i < 5; i++) { let a = f32(i) * 2.4 + j.x * 6.283; let e = vec2i(uv + vec2f(cos(a), sin(a)) * sqrt(f32(i) * 0.25 + 0.1) * 1.8); sees += 0.2 * smoothstep(-0.10 - 0.02 * k.w, -0.04 - 0.012 * k.w, 0.05 / max(textureLoad(shaw, e, 0), 1e-5) - k.w); } if (sees <= 0.0) { return vec3f(0.0); }
  let near = max(s.metal, 0.0); return ggx(s.n, v, l, s.alb, s.rough, near, 0.004) * vw.torch.rgb * E * on * netOf(w, s.p.y - y, 0, 4, vec4f(0.25, 0.8, 2.0, 5.0)) * lit(W, vec3f(0.0, 1.0, 0.0), 0.03, j.xy, 4) * sees; }
// how far behind what the picture shows a place in space lies (x; -2: not in the picture, -1: nothing known there), and where in the picture it is
// A boundary belongs to a path, not to the screen pixel used to find it.
// The normal faces the incident medium. Indices are in traversal order.
struct Crossing {
  t: f32, p: vec3f, n: vec3f, material: u32, fromIndex: f32, toIndex: f32
}
struct SplitRay { through: vec3f, mirror: vec3f, fresnel: f32 }
fn crossing(o: vec3f, d: vec3f, t: f32, n: vec3f, kind: u32, a: f32, b: f32) -> Crossing {
  return Crossing(t, o + d * t, select(n, -n, dot(d, n) > 0.0), kind, a, b);
}
fn splitRay(h: Crossing, d: vec3f) -> SplitRay {
  let r = reflect(d, h.n);
  let b = refract(d, h.n, h.fromIndex / h.toIndex);
  let f = (h.fromIndex - h.toIndex) / (h.fromIndex + h.toIndex);
  let cosine = select(-dot(d, h.n), -dot(b, h.n), h.fromIndex > h.toIndex);
  let F = f * f + (1.0 - f * f) * pow(sat(1.0 - cosine), 5.0);
  return SplitRay(b, r, select(F, 1.0, dot(b, b) < 0.5));
}
fn transmission(extinction: vec3f, metres: f32) -> vec3f {
  return exp(-extinction * max(metres, 0.0));
}
// Continue from the crossing along the new ray. A pixel can only supply
// a hit if its world point lies on the ray within the search footprint.
// Return pixel coordinates and distance, or a negative distance on a miss.
fn screenAlong(o: vec3f, d: vec3f, start: f32, ratio: f32, count: i32, refine: i32) -> vec3f {
  var t = start;
  var prev = 0.0;
  for (var i = 0; i < count; i++) {
    let m = mirrored(o + d * t);
    // Negative depth is a distance to the scene, including values below -1.
    if (m.x == -2.0 && all(m.yz == vec2f(0.0))) { break; }
    if (m.x > 0.0 && m.x < 0.12 + (t - prev) * 1.2) {
      var a = prev;
      var b = t;
      for (var k = 0; k < refine; k++) {
        let mid = (a + b) * 0.5;
        if (mirrored(o + d * mid).x > 0.0) { b = mid; } else { a = mid; }
      }
      let e = mirrored(o + d * b);
      if (e.x >= 0.0 && e.x < 0.025 + b * 0.035) {
        let dir = ray(e.yz);
        let along = o + d * b - vw.eye.xyz;
        let v = vw.eye.xyz + dir * (length(along) - e.x) - o;
        let r = dot(v, d);
        if (r > 0.01 && length(v - d * r) < 0.016 + 0.035 * b) { return vec3f(e.yz, r); }
      }
    }
    prev = t;
    t *= ratio;
  }
  return vec3f(-1.0);
}
// A water facet reflects a cone. A depth from the existing picture gives
// a sphere about the eye. Intersect that sphere with the reflected ray,
// then project once more at that distance. Only a miss needs the field.
fn seaProject(p: vec3f) -> vec2f {
  let k = vw.vp * vec4f(p, 1.0);
  return (k.xy / max(k.w, 0.02) * vec2f(0.5, -0.5) + 0.5) / vw.px.xy;
}
fn seaMirror(p: vec3f, r: vec3f, wt: f32, sigma: f32, under: bool) -> vec4f {
  let size = vec2f(textureDimensions(ga));
  let v = p - vw.eye.xyz;
  let b = dot(v, r);
  let uv = seaProject(p + r * (6.0 + 0.83 * wt));
  let c = vec2i(clamp(uv, vec2f(0.5), size - 0.5));
  let depth = textureLoad(gc, c, 0).w / max(textureLoad(ga, c, 0).w, 0.004);
  let t = sqrt(max(0.0, b * b + depth * depth - wt * wt)) - b;
  let range = select(22.0, t, t > 0.03 && t < 64.0);
  let q = seaProject(p + r * range);
  let width = clamp(0.7 * sigma * range / (vw.px.z * max(depth, range)), 0.65, 8.0);
  let border = min(q, size - q);
  let fade = smoothstep(-12.0, 5.0, min(border.x, border.y));
  var sum = vec4f(0.0);
  var count = 0.0;
  // Three samples of the projected footprint, all at the same depth.
  for (var i = -1; i <= 1; i++) {
    let tap = clamp(q + vec2f(f32(i), abs(f32(i)) - 0.5) * width, vec2f(0.5), size - 0.5);
    let a = textureLoad(ga, vec2i(tap), 0);
    let e = textureLoad(gc, vec2i(tap), 0);
    let inv = 1.0 / max(a.w, 0.004);
    let z = e.w * inv;
    let h = vw.eye.y + ray(tap).y * z - p.y;
    let valid = smoothstep(-0.05, 0.09, select(h, -h, under)) * smoothstep(0.004, 0.11, a.w);
    let dist_ = sqrt(max(0.0, b * b + z * z - wt * wt)) - b;
    let weight = valid * smoothstep(-0.08, 0.12, dist_);
    sum += vec4f(a.rgb * e.rgb * (inv * inv / PI), max(dist_, 0.03)) * weight;
    count += weight;
  }
  let mean = sum / max(count, 1e-4);
  let coverage = fade * count / 3.0;
  // A partial footprint has a real depth. Never push it farther away
  // by averaging it with a background sample.
  var path = mean.w;
  //CAST if (!under && coverage < 0.035) { path = seaStop(p,r); }
  return vec4f(mean.rgb * coverage,path);
}
fn strandAt(c: vec2i) -> vec4f {
  if (wu.eye.w < 0.5) { return vec4f(0); }
  let raySum = textureLoad(strandNormal,c,0);
  if (raySum.w<=0.0) {return vec4f(0);}
  return raySum/max(textureLoad(strandLens,c,0).x,0.0001);
}
fn mirrored(q: vec3f) -> vec3f { let k = vw.vp * vec4f(q, 1.0); if (k.w < 0.05) { return vec3f(-2.0, 0.0, 0.0); } let uv = (k.xy / k.w * vec2f(0.5, -0.5) + 0.5) / vw.px.xy; if (any(uv < vec2f(0.0)) || any(uv >= 1.0 / vw.px.xy)) { return vec3f(-2.0, 0.0, 0.0); } let zw = textureLoad(ga, vec2i(uv), 0).w;
  let sheet = strandAt(vec2i(uv));
  if (sheet.w>0.0 && (zw<=0.004 || sheet.w*zw < textureLoad(gc,vec2i(uv),0).w)) {
    return vec3f(distance(q,vw.eye.xyz)-sheet.w,uv);
  }
  if (zw <= 0.004) { return vec3f(-1.0, uv); } return vec3f(distance(q, vw.eye.xyz) - textureLoad(gc, vec2i(uv), 0).w / zw, uv); }
// ---- mist (src/mist.rs says where, and why there)
// one cell of its map, layer l
fn mistCell(c: vec2i, l: i32) -> u32 { let n = vec2i(vw.mist.yz); if (any(c < vec2i(0)) || any(c >= n)) { return 0u; } return idx[u32(vw.mist.x) - 1u + u32(c.x + n.x * (c.y + n.y * l))]; }
var<private> airs_: vec2f; // how the air goes there (m/s)
// How much hangs at p, before it is torn into wisps: the mean over a step of the sight line that rises by `span`. The layers over water are thinner than the steps are long; asked at one height alone each step would either meet the layer or miss it, and that is seen as grain or as contour lines. So the layer is summed up in closed form: layerTo() is how much of it lies below a height
fn layerTo(h: f32, H: f32) -> f32 { let x = sat((h + 0.9) / 0.6); let low = 0.6 * x * x * x * (1.0 - 0.5 * x) + max(min(h, 0.0) + 0.3, 0.0); let u = max(h, 0.0) / H; return low + H * 0.886227 * sqrt(1.0 - exp(-1.2732 * u * u)); }
fn mistAt(p: vec3f, span: f32) -> f32 { let q = p.xz - vw.mist2.xz - 0.5; let c = vec2i(floor(q)); let f = q - floor(q); var a = 0.0; var g = vec2f(0.0); let e2 = 0.5 * max(span, 0.04);
  let m8 = i32(vw.mist2.w) * 4; for (var i = 0; i < m8; i++) { let o = vec2i(i & 1, (i >> 1u) & 1); let e = mistCell(c + o, i >> 2u); if (e == 0u) { continue; } let h = p.y - vw.mist2.y - vw.mist.w - f32(e & 0x3fffu) * 0.005; let H = (f32((e >> 20u) & 15u) * 0.2 + 0.2) * (1.0 + 0.35 * vw.mist.w); if (h + e2 < -0.9 || h - e2 > 2.3 * H) { continue; } let w = mix(1.0 - f, f, vec2f(o)); let m = w.x * w.y * f32((e >> 14u) & 63u) / 63.0 * (layerTo(h + e2, H) - layerTo(h - e2, H)) / (2.0 * e2); a += m; g += m * (vec2f(f32((e >> 24u) & 15u), f32(e >> 28u)) * 0.04 - 0.28); }
  airs_ = g / max(a, 1e-4); return a * (1.0 + 0.2 * vw.mist.w); }
// does the lamp see this place in the air? One look at its shadow picture
fn airlit(p: vec3f) -> f32 { let k = vw.tvp * vec4f(p, 1.0); if (k.w <= 0.02) { return 1.0; } let q = k.xy / k.w; if (any(abs(q) > vec2f(0.995))) { return 1.0; } let t = vec2i((q * vec2f(0.5, -0.5) + 0.5) * vec2f(textureDimensions(shad))); return smoothstep(-0.10, 0.02, 0.05 / max(textureLoad(shad, t, 0), 1e-5) - k.w); }
// It goes in clouds that turn over and drift: thicker (over 0) and thinner ones, finer than the cells of the water. v: how the water goes; two drifts take turns
fn billows(p: vec3f, v: vec2f) -> f32 { let T0 = vw.misc.w; let h = fract(T0 * 0.11 + vec2f(0.0, 0.5)); let e = T0 * 0.12 + p.y * 1.1; let f = T0 * 0.204 + p.y * 3.7; var o = vec2f(0.0); for (var i = 0; i < 2; i++) { let a = p.xz - v * (h[i] - 0.5) * 6.0 + 7.1 * f32(i); o[i] = gn(vec3f(a * 1.1 + 0.5 * gn(vec3f(a * 1.9, e + 4.0)), e)) + 0.55 * gn(vec3f(a * 3.7 + 0.6 * gn(vec3f(a * 2.9, e + 8.0)), f)); } return mix(o.x, o.y, abs(h.x * 2.0 - 1.0)); }
// the colour that a cloud of mud throws back, or of pale silt and sand (share), and the one it lets through: those of the floors they come from (soil in caverns.src.wgsl); under a glacier both are rock flour
fn cloudTone(share: f32, c: f32) -> vec3f { return mix(mix(vec3f(0.120, 0.074, 0.038), vec3f(0.175, 0.118, 0.066), sat(0.5 + 1.1 * c)), mix(vec3f(0.150, 0.100, 0.052), vec3f(0.215, 0.150, 0.082), sat(0.5 + 1.1 * c)), share); }
fn siltTint(mk: f32, share: f32) -> vec3f { return mix(mix(vec3f(0.80, 0.69, 0.53), vec3f(0.84, 0.75, 0.61), share), MILK, mk); }
// melt water from under a glacier carries ground rock as fine as flour: grey milk, one sees a hand deep into it. How murky a cell of water is tells it (milks() in caverns_water.rs): over 0.62 it is milk, and fades with the way
const MILK: vec3f = vec3f(0.80, 0.83, 0.81);
// Where two sheets cross a sight line in the same place, one of them gives its colour and murk: the one whose own open water lies there, for that one knows them; of two such the higher, of two as high the murkier, then the paler. Engine::dive goes by the same rule (`above` in engine.rs). It asks neither which comes first in the plan nor how high a sheet stands elsewhere
struct Meets { t: f32, y: f32, own: bool, i: i32 }
fn above(a: Meets, b: Meets) -> bool { if (a.own != b.own) { return a.own; } if (a.y != b.y) { return a.y > b.y; } if (waters[a.i].murk != waters[b.i].murk) { return waters[a.i].murk > waters[b.i].murk; } let u = waters[a.i].tint; let v = waters[b.i].tint; if (u.x != v.x) { return u.x > v.x; } if (u.y != v.y) { return u.y > v.y; } return u.z > v.z; }
// so close together on a sight line two crossings are one place: the waves carry those of all the sheets there to the same surface, to within a few centimetres
const SAME: f32 = 0.05;
// the next sheet from i on that the square of this pixel has on its list (tiles.wgsl), in the order of the plan
fn sheetsOf(c: vec2i) -> u32 { let n = (textureDimensions(ga) + 7u) / 8u; return n.x * n.y * 66u + (u32(c.x) / 8u + u32(c.y) / 8u * n.x) * 4u; }
fn nextSheet(at: u32, i: u32) -> u32 { var k = i; while (k < 128u) { let b = tl[at + k / 32u] >> (k % 32u); if (b != 0u) { return k + firstTrailingBit(b); } k = (k / 32u + 1u) * 32u; } return k; }
// The surface has already been clipped against the visible solid.
// The page supplies the wet side of the bank, including run-up. A
// covered passage has pressure but no visible air/water interface.
fn waterFace(w: Water, q: vec3f, sheet:i32) -> bool {
  // The contact part of a steep course follows the visible solid in
  // filmed(). Interpolate its boundary with the open sheet as well.
  if (celled(w) && wetFall(w)>0.0) {return runFilm(w,q.xz,q.y).support>0.46;}
  if (wu.org.w==2 && w.flow<=1.0 && waveWeight(q.xz)>0.0) {
    let e=waveOn(q.xz,q.y,sheet);
    if (waterSlot>=0) {
      if (!e.ok || e.deep<=0.001) {return false;}
      let c=vec2i(floor(q.xz/WD));
      return wsa[wvAt(c)+DRIFT].z<0.5 && abs(e.rest+e.e+bubbleLift(e.gas,e.deep)-q.y)<0.06;
    }
  }
  let cell=wetCell(w,q.xz);
  return wetTop(cell) && !wetFilm(w,cell);
}
// How far a place lies over the surface of a sheet (under 0: in the water). There is only this one height, for the eye (sunkAt) and for every step of a sight line: that of the waves where they know this sheet, elsewhere that of the plan, smooth from cell to cell
// At the rim both the shape and the gas column approach their map values.
fn waveWeight(q: vec2f) -> f32 {
  let r = abs(q / WD - vec2f(wu.org.xy) - 0.5 * f32(WN));
  return smoothstep(2.0, 22.0, 0.5 * f32(WN) - max(r.x, r.y));
}
// Optical path through fine bubbles below and a mobile layer of larger
// bubbles above. Distort the path continuously, retaining the clear gaps
// between boils. The unresolved layer uses its mean optical thickness.
// The bubbles in a resolved patch have a bright meniscus, a clear
// centre and a short reflection on the side towards the incident ray.
// Integrate the rim across a pixel. At a distance only the mean remains.
fn bubbleRim(q: vec2f, pixel: f32, time: f32) -> vec2f {
  // Each centre renews on its own clock. A rising bubble opens a
  // meniscus, grows briefly and bursts, leaving a little slope.
  let grid = floor(q-0.5);
  let band = max(0.025,pixel);
  var light = vec2f(0);
  for (var i=0; i<4; i++) {
    let base = grid+vec2f(f32(i&1),f32(i>>1));
    let seed = h33(vec3f(base,71));
    let clock = time*(1.45+3.5*seed.z)+seed.x*5.0;
    let h = h33(vec3f(base,floor(clock)));
    let u = fract(clock);
    let age = u/(0.23+0.58*seed.y);
    let centre = base+0.13+0.74*h.xy;
    let x = q-centre;
    let d = length(x);
    let radius = (0.033+0.34*pow(h.z,3.2))*smoothstep(0.0,0.24,age);
    let life = 1.0-smoothstep(0.82,1.0,age);
    let line = max(0.0,1.0-abs(d-radius)/band)*min(1.0,radius/band);
    let arc = sat(dot(x,vec2f(0.6,-0.8))/max(d,0.001));
    light += line*life*(0.024/band)*vec2f(0.26+0.74*arc,arc*arc*arc);
  }
  return light;
}
fn airLayer(p: vec3f, v: vec2f, gas: vec2f, time: f32, r: f32, path: f32, vertical: f32) -> vec4f {
  let coarse = keepw(r, 0.085);
  let fine = keepw(r, 0.022);
  var tilt = vec2f(0.0);
  var density = 1.0;
  var rims = vec2f(0.0);
  if (coarse > 0.0) {
    for (var i = 0; i < 2; i++) {
      let u = fract(time * 1.8 + 0.5 * f32(i));
      let w = coarse * (1.0 - abs(u * 2.0 - 1.0));
      let q = p.xz - v * ((u - 0.5) * 0.47) + 5.1 * f32(i);
      let a=gn(vec3f(q*12.0,time*1.7));
      let b=gn(vec3f(q*29.0+a,7.0+time*2.3));
      let small=fine*gn(vec3f(q*76.0+vec2f(a,b),time*3.1));
      let fold=vec2f(a,b)+small*0.65;
      // Clusters span several bubble sizes. Keep holes in a dense
      // plume without thresholding the whole surface into white islands.
      let spread=exp2(clamp(2.7*a+3.1*b+2.8*small-0.60,-3.8,1.9));
      density += w * (spread - 1.0);
      tilt += w * fold;
      if (fine > 0.0) {
        let freq = 32.0 + 49.0 * f32(i);
        let cell = vec2f(q.x * 0.8 + q.y * 0.6, q.y * 0.8 - q.x * 0.6);
        rims += w * fine * bubbleRim(cell * freq + fold * 0.32, r * vw.px.z * freq,time);
      }
    }
  }
  let column = gas.x + gas.y;
  let through = min(path / max(0.008, column * 2.7), 1.0);
  let tau = through*gas.y*(24.0*density+156.0*rims.x)/max(abs(vertical),0.48);
  let cover = 0.81*(1.0-exp(-tau))*smoothstep(0.0,0.035,path);
  let churn = (1.0-exp(-column*105.0));
  return vec4f(tilt*(0.59+0.47*cover)*churn,cover,0.45+0.32*min(density,1.65)+1.3*rims.y);
}
fn overSheet(w: Water, x: vec3f, waves: bool, sheet:i32) -> f32 { var h = w.level; if ((w.mask.w & 0xffffu) > 0u) { h += wetUp(w, x.xz); } let r = x.y - h; /* no wave is asked for farther from its rest than waves go */ if (!waves || abs(r) > CREST || wu.org.w == 0) { return r; }
  let c=vec2i(floor(x.xz/WD));
  waterQuery(c,h,sheet);
  let b=wvBed(c);
  if(b.w<0.5) {return r;}
  // The buried continuation between sheets only brackets the ray.
  // At a film, intersect the same free surface that launches parcels.
  let film=wetFall(w)>0.0 && wsa[wvAt(c)+DRIFT].w<0.5;
  let limit=select(0.12,0.52,film);
  if (abs(b.y-h)>limit || wsa[wvAt(c)+DRIFT].z>0.5) {return r;}
  let n=x.y-b.y-wsa[wvAt(c)].x;
  let fade=waveWeight(x.xz);
  if (abs(n)>0.10) {return mix(r,n,fade);}
  let e=waveOn(x.xz,h,sheet);
  if(!e.ok || e.deep<=0.003 || abs(e.rest-h)>limit) {return r;}
  return mix(r,x.y-e.rest-e.e-bubbleLift(e.gas,e.deep),fade);
}
// The same for a sloping sheet at rest, exactly: between the middles of four cells the surface is a bent square, and how high a straight line goes over it is a quadratic; where it is nought they meet. From one such square to the next, or as far as the water needs, as steep as it is at the most, to come up to the line: so none is leapt over
fn restSheet(w: Water, o: vec3f, d: vec3f, far: f32) -> f32 { let g = 1.0 / select(d, vec3f(1e-6), abs(d) < vec3f(1e-6)); let a = (vec3f(w.lo.x, w.level - wetFall(w) - 0.002, w.lo.z) - o) * g; let b = (vec3f(w.hi.x, w.level + 0.002, w.hi.z) - o) * g; let lo = min(a, b); let hi = max(a, b); let t0 = max(max(lo.x, max(lo.y, lo.z)), LENS); let t1 = min(min(hi.x, min(hi.y, hi.z)), far); if (t0 >= t1) { return -1.0; }
  let quick = 1.0 / (abs(d.y) + length(d.xz) * wetSteep(w) + 1e-4); let r = d.xz / 0.25; let ahead = select(vec2f(0.0), vec2f(1.0), g.xz > vec2f(0.0)); /* a leap may end a hair behind the surface: the numbers of a place far out are no finer */ const HAIR = 0.002; var t = t0; for (var k = 0; k < 160; k++) { let x = o + d * t; let p = (x.xz - w.lo.xz) / 0.25 - 0.5; let c = vec2i(floor(p)); let f = p - floor(p);
    let y = wetRaw(w, c); let u = wetRaw(w, c + vec2i(1, 0)); let v = wetRaw(w, c + vec2i(0, 1)); let q = wetRaw(w, c + vec2i(1, 1)); let m = y - u - v + q; let h = x.y - w.level; let C = h - y - (u - y) * f.x - (v - y) * f.y - m * f.x * f.y; let out = (ahead - f) * 0.25 * g.xz; let go = max(min(out.x, out.y), 0.0) + 1e-4; let h1 = h + d.y * go;
    if (max(h, h1) + HAIR >= min(min(y, u), min(v, q)) && min(h, h1) - HAIR <= max(max(y, u), max(v, q))) { let A = -m * r.x * r.y; let B = d.y - (u - y) * r.x - (v - y) * r.y - m * (f.x * r.y + f.y * r.x); let D = B * B - 4.0 * A * C; if (D >= 0.0) { let n = -0.5 * (B + select(-1.0, 1.0, B >= 0.0) * sqrt(D)); let s = vec2f(select(1e9, C / n, abs(n) > 1e-12), select(1e9, n / A, abs(A) > 1e-7)); let s0 = min(s.x, s.y); let s1 = max(s.x, s.y); if (s0 >= -HAIR && s0 <= go && wetTop(wetCell(w, x.xz + d.xz * s0))) { return t + s0; } if (s1 >= -HAIR && s1 <= go && wetTop(wetCell(w, x.xz + d.xz * s1))) { return t + s1; } } }
    t += max(go, abs(C) * quick - 0.5 * HAIR); if (t >= t1) { break; } } return -1.0; }
// Where a sight line comes through the surface of a sheet, from above or from below: the way to it, or -1. Beyond `far` it need not be found, and no nearer than LENS: which side the eye is on there, `sunkAt` says by the same height.
// First where it comes into the layer in which the surface lies: the fall of the sheet, and CREST above and below it for the waves. From there it walks to where the height over the surface changes its sign, and between the last two steps to the place itself. Within the layer no step is longer than waves that rise one in two allow, for beside a wading body they stand as high as a knee. A level sheet without waves is that plane
const CREST: f32 = 0.5;
const WAVES: f32 = 14.0; // farther off than this the waves are not asked (m)
fn meetSheet(w: Water, o: vec3f, d: vec3f, far: f32, sheet:i32) -> f32 {
  let fall = wetFall(w); let level = fall == 0.0; let moves = w.flow <= 1.0; let len = length(d.xz); let e = select(d, select(vec3f(-1e-6), vec3f(1e-6), d >= vec3f(0.0)), abs(d) < vec3f(1e-6)); let plane = (w.level - o.y) / e.y;
  let room = select(0.002, CREST, moves); /* no crossing beside a level sheet's own box is ever taken, so it is not walked there */ let side = select(1.0, 0.25, level); let lo = (vec3f(w.lo.x - side, w.level - fall - room, w.lo.z - side) - o) / e; let hi = (vec3f(w.hi.x + side, w.level + room, w.hi.z + side) - o) / e; let near = min(lo, hi); let back = max(lo, hi); let t0 = max(max(near.x, max(near.y, near.z)), LENS); var t1 = min(min(back.x, min(back.y, back.z)), far); if (t0 >= t1) { return -1.0; }
  if (level) { if (!moves || t0 >= WAVES) { return select(-1.0, plane, plane >= LENS); } t1 = min(t1, WAVES); }
  // A level, resolved surface usually needs just one local tangent.
  // Only accept a well-conditioned crossing, and check the residual against
  // the displaced surface. Grazing and breaking rays keep the bracket below.
  if(level && moves && plane>=t0 && plane<t1 && abs(d.y)>0.19 && wu.org.w!=0){
    let q=o+d*plane;
    let wv=waveOn(q.xz,q.y,sheet);
    if(wv.ok && abs(wv.rest-w.level)<0.0005 && wv.deep>0.04 && dot(wv.g,wv.g)<0.004){
      let f=waveWeight(q.xz);
      let offset=(wv.e+wv.rest-w.level+bubbleLift(wv.gas,wv.deep))*f;
      let shift=offset/(d.y-f*dot(wv.g,d.xz));
      let hit=plane+shift;
      if(hit>=t0 && hit<t1 && abs(shift)<WD){
        if(abs(shift)<0.00045){return hit;}
        if(abs(overSheet(w,o+d*hit,true,sheet))<0.0004){return hit;}
      }
    }
  }
  /* a steep stream is thin: the steps of this walk go through it and out again. It stops at the place where the line meets the surface at rest, at the latest; where no wave has moved that, it is the place */ var rest = 1.0e9; if (!level) { let q=restSheet(w,o,d,t1); if (!moves || t0 >= WAVES) { return q; } if (q >= 0.0) { rest = q; } }
  /* a, b: the last places on this side and on the other; way: 0 it begins, 1 it walks, 2 and more: it closes in */ var t = t0; var a = t; var b = t; var ha = 0.0; var hb = 0.0; var way = 0;
  for (var k = 0; k < 24; k++) { if (t >= WAVES && way == 1 && t <= rest) { break; } let h = overSheet(w, o + d * t, moves && t < WAVES,sheet); if (t == rest && abs(h) < 0.01) { return t; }
    if (way > 1) { if (abs(h) < 0.002) { way = 5; } else { if ((h < 0.0) == (ha < 0.0)) { a = t; ha = h; } else { b = t; hb = h; } /* so near that the line between the two is as good as another look */ if (abs(h) < 0.01) { way = 4; } } }
    else if (way == 1 && (h < 0.0) != (ha < 0.0)) { b = t; hb = h; }
    else { if (t >= t1) { break; } way = 1; a = t; ha = h; /* no less than what there is to see at this distance; the last steps share what is left */ let go = select((abs(h) - CREST) / (abs(d.y) + 0.1 * len) + 0.02, abs(h) / (abs(d.y) + 0.5 * len), abs(h) <= CREST); t = min(t + max(max(go,0.2+0.08*t), select(0.0, (t1 - t) / f32(max(18 - k, 1)), k > 12)), t1); if (a < rest) { t = min(t, rest); } continue; }
    if (way < 5) { way++; t = mix(a, b, clamp(ha / (ha - hb), 0.02, 0.98)); }
    /* a slope is known only where its water is and a little beside it. Did the look go through it elsewhere, that was no water: on from there */ if (way == 5) { let q = o + d * t; if (level || waterFace(w,q,sheet)) { return t; } /* the same place as the exact one, taken for the cell beside it */ if (abs(t - rest) < 0.02) { return rest; } let on = max(b, t) + 0.01; t = select(on, min(on, rest), t < rest); way = 0; } }
  if (rest < 1.0e9 && (t <= rest || way > 1)) { return rest; } /* beyond the waves a level sheet is a plane again */ return select(-1.0, max(plane, t1), level && t1 == WAVES && plane > 0.0); }
fn milkOf(w: Water, c: vec2i) -> f32 { let k = clamp(c, vec2i(0), vec2i(w.mask.yz) - 1); let v = idx[w.mask.x - 1u + u32(k.x) + w.mask.y * u32(k.y)]; return select(f32(v >> 26u) * 0.0125, f32((v >> 20u) & 15u) / 15.0, (w.mask.w >> 31u) == 1u); }
// how murky the water is over a place, smooth from cell to cell (cells that know nothing of it have no say): taken cell by cell it drew the squares of 25 cm into milk
fn murkAt(w: Water, q: vec2f) -> f32 { if (!celled(w) || (w.mask.w >> 31u) == 1u) { return w.murk; } let p = (q - w.lo.xz) / 0.25 - 0.5; let c = vec2i(floor(p)); let f = p - floor(p); var a = 0.0; var b = 1e-5; for (var i = 0; i < 4; i++) { let o = vec2i(i & 1, i >> 1u); let m = milkOf(w, c + o); let k = mix(1.0 - f, f, vec2f(o)); if (m > 0.0) { a += k.x * k.y * m; b += k.x * k.y; } } return a / b + f32((w.mask.w >> 16u) & 0x1fffu) * 0.001; }
fn milky(w: Water, q: vec2f) -> f32 { if (!celled(w)) { return 0.0; } let p = (q - w.lo.xz) / 0.25 - 0.5; let c = vec2i(floor(p)); let f = p - floor(p); let m = mix(mix(milkOf(w, c), milkOf(w, c + vec2i(1, 0)), f.x), mix(milkOf(w, c + vec2i(0, 1)), milkOf(w, c + vec2i(1, 1)), f.x), f.y); if ((w.mask.w >> 31u) == 0u) { return smoothstep(0.64, 0.77, m); }
  /* two waters that meet do not mix at once: they lie beside each other in tongues and curls, and the more the brown one brings, the less is left of the milk */ if (m < 0.01) { return 0.0; } let t = vw.misc.w * 0.05; let a = q + 0.55 * vec2f(gn(vec3f(q * 0.8, t)), gn(vec3f(q * 0.8 + 9.0, t))); let s = gn(vec3f(a * 0.7, t)) + 0.5 * gn(vec3f(a * 1.9 + 4.0, 2.0 * t)); let up = f32((w.mask.w >> 16u) & 0x1fffu) * 0.001; let left = m * exp(-1.1 * up); return smoothstep(0.12, 0.88, left + 1.3 * s * left * (1.0 - left)) * mix(1.0, smoothstep(0.0, 0.5, left), 0.5); }
// drops throw light mostly onward, and a little of it right back
fn onward(c: f32) -> f32 { return 0.045 + 0.55 * exp(9.0 * (c - 1.0)); }
// what the standing lamps would give a place if nothing stood between; d: way of looking (0: from all sides alike)
fn lampAir(p: vec3f, d: vec3f) -> vec3f { var L = vec3f(0.0); let near = lampsAt(p); let any_ = dot(d, d) > 0.5; for (var i = 0u; i < min(near.y, 10u); i++) { let q = lights[idx[near.x + i]]; if (q.kind == 3u) { continue; } let w = q.pos - p; let r = length(w); if (r > q.reach) { continue; } let l = w / max(r, 1e-4); var s = smoothstep(q.reach, q.reach * 0.7, r) / (4.0 * PI * (r * r + q.radius * q.radius + 0.02)); if (q.kind == 1u) { s *= 6.0 * spotShare(q, dot(-l, q.dir)); } L += q.color * s * select(1.0, onward(dot(l, d)), any_); } return L; }
// ---- the light in the air and in water
// Both are summed up along the sight line in steps that lie close where the lamp is close (each covers the same angle as the lamp sees it). No chance in where they lie: each pixel used to begin its steps somewhere else, and that was seen as a weave of coarse pixels wherever no older pictures were left to smooth it - on moving water, behind an edge, in each quick turn. What changes too fast for a step is taken as its mean instead.
// where a sight line begins (m): as far before the eye as the glass of a mask
const LENS: f32 = 0.05;
var<private> sunk_: bool; // it begins in water
// (the sea has its great waves in dip.y already, Plan::swell; what legs do to it is painted on it and does not move its surface)
fn sunkAt(p: vec3f) -> bool {
  if (basinHere() && vw.dipt.w>0.5 && waters[u32(vw.dipt.w)-1u].flow>1.0 && abs(p.y-vw.dip.y)<0.06) {
    return p.y < waters[0].level+seaHeight(p.xz);
  } if (vw.dip.x < 0.5) { return false; } let i = i32(vw.dipt.w) - 1; if (i < 0 || waters[max(i, 0)].flow > 1.0) { return p.y < vw.dip.y; } return overSheet(waters[i], p, true,i) < 0.0; }
// the places of the steps: along d from ta to tb, seen from the lamp; D: closer than this to the lamp they get no denser
struct Steps { tc: f32, D: f32, a0: f32, da: f32 }
fn stepsOf(d: vec3f, w: vec3f, ta: f32, tb: f32, D0: f32, n: f32) -> Steps { var o: Steps; o.tc = dot(w, d); o.D = max(length(w - d * o.tc), D0); o.a0 = atan((ta - o.tc) / o.D); o.da = (atan((tb - o.tc) / o.D) - o.a0) / n; return o; }
fn stepAt(o: Steps, i: f32) -> f32 { return o.tc + o.D * tan(o.a0 + o.da * i); }
// The lamp's light at p, the middle of a step that begins and ends so far beside the lamp's axis (qa, qb): its beam has a bright core and a ring, narrower than a step near the eye is wide, and each step would throw its own picture of them into the air. So here is their mean over the step (beam() above, every part of it widened)
fn offAxis(p: vec3f) -> f32 { let ax = normalize(vw.fwd.xyz * 8.0 - (vw.tpos.xyz - vw.eye.xyz)); let v = p - vw.tpos.xyz; return acos(clamp(dot(v, ax) / max(length(v), 1e-5), -1.0, 1.0)); }
fn torchIn(p: vec3f, qa: f32, qb: f32, near: f32) -> vec4f { let v = vw.tpos.xyz - p; let r = length(v); let qm = offAxis(p); let lo = min(qm, min(qa, qb)); let hi = max(qm, max(qa, qb)); let q = 0.5 * (lo + hi); let e = 0.5 * (hi - lo); let w2 = e * e / 3.0; let s1 = 1.0 / 180.0 + w2; let s2 = 1.0 / 338.0 + w2; let b = sqrt(1.0 / (180.0 * s1)) * exp(-0.5 * q * q / s1) + 0.34 * sqrt(1.0 / (338.0 * s2)) * exp(-0.5 * (q - 0.21) * (q - 0.21) / s2) + 0.26 * smoothstep(0.42 + e, 0.25 - e, q) + 0.030 * smoothstep(1.15 + e, 0.4 - e, q); return vec4f(v / max(r, 1e-5), vw.torch.w * b * near); }
// How the lamp's light falls off with distance, its mean between ta and tb on the way d, in closed form (w: from the eye to the lamp): taken at the middle of a step, the glow beside the lamp came out a tenth too bright
fn fall(d: vec3f, w: vec3f, ta: f32, tb: f32) -> f32 { let c = dot(w, d); let r = sqrt(max(dot(w, w) - c * c, 0.0) + 0.02); return (atan((tb - c) / r) - atan((ta - c) / r)) / (r * max(tb - ta, 1e-4)); }
// How much of step i the lamp sees. Only here is a little chance left, a quarter of a step to either side: the edge of a shadow in the air would show each step as a hem of its own. Where no such edge is, it changes nothing
fn seenIn(o: Steps, i: f32, d: vec3f, j: f32) -> f32 { return 0.5 * (airlit(vw.eye.xyz + d * stepAt(o, i + 0.5 * j)) + airlit(vw.eye.xyz + d * stepAt(o, i + 0.5 + 0.5 * j))); }
fn woven(c: vec2i) -> f32 { return fract(52.9829189 * fract(dot(vec2f(c), vec2f(0.06711056, 0.00583715))) + vw.misc.x * 0.618034); }
// what the rock round this pixel gives back to the air: gathered once for each square of 8 pixels (tiles.wgsl), smooth between them
fn roundAt(c: vec2i) -> vec3f { let z = vec2i(textureDimensions(ga)); let n = (z + 7) / 8; let q = (vec2f(c) + 0.5) / 8.0 - 0.5; let k = vec2i(floor(q)); let f = q - floor(q); var o = vec3f(0.0); for (var i = 0; i < 4; i++) { let e = vec2i(i & 1, i >> 1u); let g = clamp(k + e, vec2i(0), n - 1); let at = u32(n.x * n.y * 64 + (g.x + g.y * n.x) * 2); let w = mix(1.0 - f, f, vec2f(e)); o += w.x * w.y * vec3f(unpack2x16float(tl[at]), unpack2x16float(tl[at + 1u]).x); } return o; }
// The air between ta and tb: the light that mist and dust throw this way, and (w) how much of what lies behind still comes through
fn airy(d: vec3f, ta: f32, tb: f32, s: Px, c: vec2i, solid: bool) -> vec4f {
  var A = vec3f(0.0); var B = vec3f(0.0); var tau = 0.0; let j = woven(c); let lamp = vw.torch.w > 0.0; let lamps = vw.misc.y > 0.5; let T0 = vw.misc.w;
  // mist, between the heights where there is any
  if (vw.band.z > 0.5) { var t0 = ta; var t1 = min(tb, 26.0); if (abs(d.y) > 1e-4) { let a = (vw.band.x - vw.eye.y) / d.y; let b = (vw.band.y - vw.eye.y) / d.y; t0 = max(t0, min(a, b)); t1 = min(t1, max(a, b)); } else if (vw.eye.y < vw.band.x || vw.eye.y > vw.band.y) { t1 = t0; }
    if (t1 > t0) { let N = 10; let o = stepsOf(d, vw.tpos.xyz - vw.eye.xyz, t0, t1, 2.2, f32(N)); var ti = t0; var qe = offAxis(vw.eye.xyz + d * t0); for (var i = 0; i < N; i++) { let te = stepAt(o, f32(i) + 1.0); let dt = te - ti; ti = te; let qa = qe; qe = offAxis(vw.eye.xyz + d * te); let p = vw.eye.xyz + d * stepAt(o, f32(i) + 0.5);
      let a = mistAt(p, abs(d.y) * dt); if (a < 0.002) { continue; }
      /* wisps go with the air; two drifts take turns, so that none is drawn out for ever. Those shorter than the step give their mean */ let k1 = 1.0 - smoothstep(0.7, 3.0, dt); let k2 = 1.0 - smoothstep(0.25, 1.0, dt); var m = 0.26; if (k1 > 0.0) { let h0 = fract(T0 / 14.0); let h1 = fract(T0 / 14.0 + 0.5); let v = vec3f(airs_.x, 0.012, airs_.y) * 14.0; let q = vec3f(1.0, 1.9, 1.0); let e = T0 * 0.05; var n = 1.15 * mix(gn((p - v * (h0 - 0.5)) * q + vec3f(0.0, e, 0.0)), gn((p - v * (h1 - 0.5)) * q + 5.7 + vec3f(0.0, e, 0.0)), abs(h0 * 2.0 - 1.0)); if (k2 > 0.0) { n += 0.45 * k2 * gn(p * vec3f(2.6, 4.7, 2.6) - vec3f(0.07, 0.10, 0.05) * T0); } m = mix(0.26, smoothstep(-0.25, 0.75, n), k1); }
      let k = 0.13 * a * m * dt; let g = exp(-tau) * (1.0 - exp(-k)); tau += k;
      if (lamp) { let l = torchIn(p, qa, qe, fall(d, vw.tpos.xyz - vw.eye.xyz, te - dt, te)); if (l.w > 1e-4) { A += vw.torch.rgb * (g * l.w * onward(dot(l.xyz, d)) * seenIn(o, f32(i), d, j)); } } if (lamps) { B += g * lampAir(p, d); } }
      if (tau > 0.0) { /* Lamps shine through no rock: how much of their light comes to what lies round this pixel says how much comes to the air before it. What the rock throws back lights the air as well */ let E = roundAt(c); if (B.x + B.y + B.z > 0.0) { let full = lum(lampAir(s.p, vec3f(0.0))); A += B * select(1.0, sat(lum(E) * 2.5 / max(full, 1e-5)), s.ok && full > 1e-4); } A += E / (4.0 * PI) * (1.0 - exp(-tau)); } } }
  var through = exp(-tau);
  // dust hanging in the beam
  let fd = vw.fog.w;
  let sea = basinHere() && !sunk_;
  if (fd > 0.0 || sea) {
    let open = vw.haze.x + vw.haze.y + vw.haze.z > 0.0;
    if (solid && !open) { let k = exp(-fd * (tb - ta)); through *= k; A *= k; }
    let t1 = min(tb, 22.0);
    if (lamp && t1 > ta) {
      let N = 8;
      let o = stepsOf(d, vw.tpos.xyz - vw.eye.xyz, ta, t1, 0.5, f32(N));
      var ti = ta;
      var qe = offAxis(vw.eye.xyz + d * ta);
      var fog = 0.0;
      var density = 0.0;
      var next = 0.0;
      var span = 7.0;
      for (var i = 0; i < N; i++) {
        let te = stepAt(o, f32(i) + 1.0);
        let qa = qe;
        qe = offAxis(vw.eye.xyz + d * te);
        let p = vw.eye.xyz + d * stepAt(o, f32(i) + 0.5);
        let l = torchIn(p, qa, qe, fall(d, vw.tpos.xyz - vw.eye.xyz, ti, te));
        var dust = vw.fog.rgb * fd;
        // The hand and eye are close. Count the loss out to each
        // scattering point and back, never the air behind that point.
        //CAST if (sea) {
        //CAST   if (te > next) {
        //CAST     let at = vw.eye.xyz + d*next;
        //CAST     density = seaMist(at,seaOff(waters[0],at.xz)).x;
        //CAST     next += span;
        //CAST     span += 2.0;
        //CAST   }
        //CAST   let k = density * (te-ti);
        //CAST   // Backscatter is weak looking into the beam by the hand.
        //CAST   dust = (dust + vec3f(density)) * exp(-2.0*fog-k) * smoothstep(0.25,2.0,te);
        //CAST   fog += k;
        //CAST }
        if (l.w > 0.00001) {
          A += vw.torch.rgb * dust * (min(l.w, 5.0) * seenIn(o, f32(i), d, j) * (te - ti) * 0.016);
        }
        ti = te;
      }
      beamLeft = exp(-fog);
    }
  }
  return vec4f(A, through); }
// What the water itself is like where a sight line begins or enters it: colour, how murky (a flood, milk of a glacier), how fast it takes the light away, how it goes; waves: what is stirred up in it is known
struct Soup { sea: bool, tint: vec3f, murk: f32, dim: vec3f, milk: f32, waves: bool, v: vec2f }
fn soupAt(i: i32, p: vec3f, waves: bool, v: vec2f) -> Soup { var o: Soup; o.tint = vw.dipt.rgb; o.murk = vw.dip.z; o.waves = waves; o.v = v; if (i >= 0) { let w = waters[i]; o.sea = basinHere() && w.flow>1.; o.milk = milky(w, p.xz); o.murk = murkAt(w, p.xz) * mix(1.0, 14.0, o.milk); o.tint = mix(w.tint, MILK, o.milk); }
  o.dim = dims(o.tint, o.murk); return o; }
// The light that the water between ta and tb throws this way: silt and rock flour, which make it brown or white, and the few motes in clear water. o: the water itself; sun: what falls on it from above; lean: how the ripple there leans to the lamp. Seen from below the surface (at `top`, `y` high) is a mirror for flat looks: beyond it the sight line goes on downward again, with `turned` of its strength
struct Veil { keep: vec3f, glow: vec3f }
fn cloudy(share: f32, b: f32, mk: f32) -> vec3f { return mix(cloudTone(share, b), MILK * MILK * (0.33 + 0.10 * b), mk) / PI; }
// how fast water of this colour and murk takes the light away. A lamp that is in the water itself: its light has a way through it, too
fn dims(tint: vec3f, murk: f32) -> vec3f { return ((1.0 - tint) * 1.6 + 0.25) * murk * (1.0 + 0.6 * vw.dip.w); }
// Each step has its own mud and sand besides what the water is like as a whole; each takes and throws back its own share, so a cloud is the same one from above and from within. keep: what comes through of all that lies behind
fn watery(d: vec3f, ta: f32, tb: f32, o: Soup, sky: vec3f, sun: vec3f, lean: f32, top: f32, y: f32, turned: f32, c: vec2i) -> Veil {
  var r = Veil(vec3f(1.0), vec3f(0.0)); let end = min(tb, top); if (end <= ta) { return r; } var body = o.tint * o.tint * sky * 0.16;
  if (o.sea && wu.org.w!=0 && ta<12.) {
    // One stratified sample of in-scattering. The history accumulates
    // different points along the shaft without a second ray march.
    let path=min(end-ta,6.);
    let sampleAt=ta+path*woven(c);
    let litWater=daylight(vw.eye.xyz+d*sampleAt,true);
    body+=o.tint*litWater*(0.016+0.036*min(o.murk,1.))*path/(end-ta);
  } let white = smoothstep(0.5, 3.0, o.murk); let far = ta + min(tb - ta, min(22.0, 5.7 / max(o.murk, 1e-3))); let lamp = vw.torch.w > 0.0;
  if (!lamp && !o.waves && white == 0.0 && turned == 1.0) {
    let l = end - ta;
    return Veil(exp(-o.dim * l), body * (1.0 - exp(-o.murk * l)));
  }
  let j = woven(c); /* A hand of water needs no more than half the steps. And as their number is not known beforehand, the driver does not write the clouds down eight times over: with that it took minutes to make this shader ready */ let N = select(8, 4, far - ta < 0.10);
  /* where the way is turned back at the surface, one step ends exactly there; those behind it lie about the lamp's image, for what goes on below the mirror sees the lamp as if it hung above it */ let lw = vw.tpos.xyz - vw.eye.xyz; let lm = vec3f(lw.x, 2.0 * (y - vw.eye.y) - lw.y, lw.z); let mirror = turned < 1.0; let n1 = select(N, 5, mirror); let mid = min(far, top); let q1 = stepsOf(d, lw, ta, mid, 0.8, f32(n1)); let q2 = stepsOf(d, lm, mid, far, 0.8, 3.0);
  var ti = ta; var qe = offAxis(vw.eye.xyz + d * ta); var om = 0.0; var od = vec3f(0.0); var ok = vec3f(0.0); var G = vec3f(0.0);
  for (var i = 0; i < N; i++) { let past = i >= n1; var q = q1; var s = f32(i); if (past) { q = q2; s -= f32(n1); } let te = stepAt(q, s + 1.0); let tm = stepAt(q, s + 0.5); let dt = te - ti; if (dt < 1e-5) { continue; } var p = vw.eye.xyz + d * tm; var pe = vw.eye.xyz + d * te; if (past) { p.y = 2.0 * y - p.y; pe.y = 2.0 * y - pe.y; }
    var m = vec2f(0.0); if (o.waves) { m = siltAt(p); } var b = 0.0; if (m.x + m.y > 0.02 || white > 0.0) { /* clouds smaller than the step give their mean */ let k = 1.0 - smoothstep(0.35, 1.2, dt); if (k > 0.0) { b = k * billows(p, o.v); } m *= max(1.0 + 0.8 * b, 0.2); }
    let all_ = m.x + m.y; let murk = o.murk + all_; let dim = o.dim + dims(siltTint(o.milk, m.y / max(all_, 1e-4)), all_); /* mud of a flood counts as mud */ let some = o.murk * white + all_; let col = some / max(murk, 1e-4) * cloudy(m.y / max(some, 1e-4), b, o.milk);
    let was = exp(-1.4 * om); let now_ = exp(-1.4 * (om + murk * dt)); if (!past) { G += col * sun * (was - now_) + body * (o.murk / max(murk, 1e-4)) * (exp(-om) - exp(-(om + murk * dt))); ok += dim * dt; }
    if (lamp) { let qa = qe; qe = offAxis(pe); let l = torchIn(p, qa, qe, fall(d, select(lw, lm, past), ti, te));
      /* a lamp over the water sends its light in through the surface, the flatter the less; one in the water lights all round it */ let comes = mix(max(l.y, 0.0) * lean, 0.5, vw.dip.w);
      // The same projected area admits the beam to clear water as to silt.
      let entry = select(1.0, beamLeft * sat(comes), o.sea && !sunk_); if (l.w > 1e-4) { var sees: f32; if (past) { sees = airlit(p); } else { sees = seenIn(q, s, d, j); } G += vw.torch.rgb * sees * select(1.0, turned, past) * (col * (l.w * comes * (was - now_)) + entry * o.tint * exp(-od - 0.5 * dim * dt) * (min(l.w, 5.0) * 0.016 * (0.02 + 0.25 * o.murk) * dt)); } }
    om += murk * dt; od += dim * dt; ti = te; }
  let rest = max(end - far, 0.0); G += white * cloudy(0.0, 0.0, o.milk) * sun * (exp(-1.4 * om) - exp(-1.4 * (om + o.murk * rest))) + body * (exp(-om) - exp(-(om + o.murk * rest))); r.keep = exp(-ok) * transmission(o.dim, rest); r.glow = G; return r; }
// what water does to the look of the rock that lies in it: seg: how much water is before it, y: how high the water stands there
fn onBed(u: Px, i: i32, seg: f32, y: f32, waves: bool) -> f32 { var ca = scene_caus(u.p, u.n, vw.misc.w); if (i < 0) { return ca; } let w = waters[i]; if (w.flow>1.) {return 1.;} let T0 = vw.misc.w; /* rock under water is darker than dry: water fills its pores. Ice is not */ ca *= select(1.0, mix(1.0, mix(0.42, 0.90, smoothstep(0.0, 0.06, u.alb.b - u.alb.r)), smoothstep(0.0, 0.025, seg)), w.mask.x > 0u);
  // the waves of running water gather the lamp's light into a net on its bed, if the lamp is over them
  //ACRYLIC if (waves && wu.org.w!=0 && wu.torch.w<0.0) {
  //ACRYLIC   let dd=max(y-u.p.y,0.0);
  //ACRYLIC   let a=max(wu.torch.y-y,0.05);
  //ACRYLIC   let q=mix(u.p.xz,wu.torch.xz,dd*0.75/(a+dd*0.75));
  //ACRYLIC   let bed=waveAt(q);
  //ACRYLIC   if (bed.ok && abs(y-bed.rest)<0.2 && wetIn(wetCell(w,q))) {
  //ACRYLIC     ca*=mix(1.0,netOf(q,dd,4,3,vec4f(0.12,0.45,1.5,9.0)),0.72*smoothstep(9.0,3.0,distance(q,wu.torch.xz)));
  //ACRYLIC   }
  //ACRYLIC   return ca;
  //ACRYLIC }
  if (waves && vw.torch.w > 0.0) { let dd = max(y - u.p.y, 0.0); let a = max(vw.tpos.y - y, 0.05); let q = mix(u.p.xz, vw.tpos.xz, dd * 0.75 / (a + dd * 0.75)); ca *= mix(1.0, netOf(q, dd, 4, 3, vec4f(0.12, 0.45, 1.5, 9.0)), smoothstep(14.0, 7.0, u.r) * smoothstep(4.0, 1.5, dd) * (1.0 - vw.dip.w)); }
  return ca; }
// The layer records optics and range, never a baked colour. The same
// torch, Fresnel reflection and shadow apply through the pool and in it.
fn strandLight(c: vec2i, sn: vec4f, d: vec3f, behind: vec3f) -> vec3f {
  let p = vw.eye.xyz + sn.w*d;
  let sum = textureLoad(strandLens,c,0);
  let l = sum/max(sum.x,0.0001);
  let n = normalize(sn.xyz+vec3f(1e-6));
  let rim = 1.0-sat(-dot(d,n));
  let f = 0.0204+0.9796*pow(rim,5.0);
  let ld = normalize(vw.tpos.xyz-p);
  let lamp = vw.torch.rgb*l.w;
  // Clear water sends most of the light on through. Air in the
  // broken part also returns light to an eye beside the lamp.
  let phase = dot(ld,d);
  let forward = pow(sat(0.5+0.5*phase),4.0);
  let backscatter = pow(sat(-phase),4.0);
  let broken = smoothstep(0.018,0.28,l.y);
  let blur = sat(1.0-length(sn.xyz));
  let rough = 0.17+0.27*blur;
  let spec = ggx(n,-d,ld,vec3f(0),rough,0.0,0.003);
  let edge = rim*rim;
  var shine = lamp*(spec*0.34+vec3f(edge*(0.014+0.04*forward)));
  var scatter = lamp*(0.046+0.28*forward+0.070*edge+0.117*backscatter*broken);
  for (var i=0u;i<min(4u,u32(vw.misc.y));i++) {
    let light = lights[i];
    if (light.kind==3u) {
      let back = pow(sat(0.5-0.5*dot(light.dir,d)),4.0);
      scatter += light.color*(0.025+0.35*back);
      shine += ggx(n,-d,-light.dir,vec3f(0),rough,0.0,light.radius)*light.color;
    }
  }
  let bounce = scene_sky(reflect(d,n))+0.10*behind;
  // A curved thread sends part of the torch cone past the eye. Where
  // the slope turns away it catches the dim surroundings instead.
  let focus = exp(-3.8*rim-0.65*blur);
  let clear = mix(behind*select(0.17+0.78*focus*focus,0.31,l.y<0.0),bounce,f);
  let glint = shine+abs(l.y)*scatter;
  // Reserve highlight headroom over pale stone, but keep the
  // near field bounded even when the lamp is in the spray.
  let shoulder = 0.30+0.066*broken+(0.52+0.48*broken)*max(behind.x,max(behind.y,behind.z));
  let litDrop = clear + glint/(1.0+max(glint.x,max(glint.y,glint.z))/shoulder);
  return mix(behind,litDrop,1.0-exp(-sum.x*(1.0+0.23*broken)));
}
@fragment fn fs(@builtin(position) fp: vec4f) -> @location(0) vec4f {
  //CAST seaClock = vw.misc.w;
  EYE = vw.eye.xyz; let c = vec2i(fp.xy); let d = ray(fp.xy); let j = h33(vec3f(fp.xy, vw.misc.x)); var s = fetch(c, d); var L = vec3f(0.0); var far = 60.0; if (s.ok) { far = s.r; }
  var none = !s.ok; let T0 = vw.misc.w; 
  // Does it begin in the air or in water? That is told for every pixel by itself, so the line of the water runs over the picture while the eye goes through, and nothing changes for the whole picture at once
  sunk_ = sunkAt(vw.eye.xyz + d * LENS);
  // water or glass lies between us and what we see
  var wt = farOf(s, d, c); var wW = 900.0; var iW = -1; var wi = -1; var pi = -1; // The unrefracted ray ends at the front face. Searching the surface
  // behind it both displaced the source twice and paid for hidden waves.
  var paneT=900.0; var firstPane= -1;
  for (var i = 0u; i < fld.more.z; i++) { let g = panes[i]; let n = cross(g.x.xyz, g.y.xyz); let k = dot(d, n); if (abs(k) < 1e-6) { continue; } var t = dot(g.c.xyz - vw.eye.xyz, n) / k;
    //ACRYLIC t = faceDistance(g,d,k,n);
    if (t > select(0.03,0.003,g.tint.w==2.0) && t < paneT) { let q = vw.eye.xyz + d * t - g.c.xyz; if (abs(dot(q, g.x.xyz)) < dot(g.x.xyz, g.x.xyz) && abs(dot(q, g.y.xyz)) < dot(g.y.xyz, g.y.xyz)) { paneT = t; firstPane = i32(i); } } }
  let rock = min(wt,paneT); /* the crossings close behind the nearest one so far, four at the most */ var met: array<Meets, 4>; var nm = 0;
  { let of_ = sheetsOf(c); for (var i = nextSheet(of_, 0u); i < u32(vw.misc.z); i = nextSheet(of_, i + 1u)) { let w = waters[i]; var amp = max(w.flow - 1.0, 0.0) * 0.45; var t = -1.0;
    if (amp > 0.0 && basinHere()) {
      t = meetSea(w, vw.eye.xyz, d, min(paneT,min(rock + 0.3, wW + SAME)));
    } else {
      if (amp > 0.0 && abs(d.y) < 1e-4) { continue; }
    // The unmasked waters of the other levels retain their own spectrum.
    let up = select(0.0, amp * 2.05 + 0.02, amp > 0.0); let tm = (w.level - vw.eye.y) / d.y; t = (w.level + up - vw.eye.y) / d.y; let tl = (w.level - up - vw.eye.y) / d.y; if (amp == 0.0) { /* a little behind the rock too: `found` may move that */ t = meetSheet(w, vw.eye.xyz, d, min(paneT, min(rock + 0.3, wW + SAME)),i32(i)); }
    /* behind the nearest there is nothing to look for; with waves that goes for the whole layer they lie in */ if (select(t, min(t, tl), amp > 0.0) > wW + SAME) { continue; }
    if (amp > 0.0 && max(t, tl) > 0.03 && max(min(t, tl), 0.03) < rock) { let x0 = vw.eye.xyz + d * clamp(tm, 0.03, max(rock, 0.03)); seaD_ = vec3f(50.0, 0.0, 0.0); seaO_ = x0.xz;
      if (clamp(tm, 0.03, max(rock, 0.03)) < 90.0) { var q3 = vec3f(0.0); for (var k = 0; k < 3; k++) { var q = vec3f(x0.x, w.level, x0.z); if (k == 1) { q.x += 0.25; } else if (k == 2) { q.z += 0.25; } q3[k] = min(shoreAt(q), 50.0); } /* no distance grows faster than the way: where it leaps, another cell of the grid has answered, and that says nothing about the shore */ let g3 = (q3.yz - q3.x) / 0.25; seaD_ = vec3f(q3.x, select(g3, vec2f(0.0), length(g3) > 1.3)); }
      /* from the eye outwards to the first place that lies on the other side of the surface than the eye. Which side that is, `sunk_` knows; told by the first step itself, there would be no surface where a breaker already stands over it */ let t1 = max(t, tl); let ta = max(min(t, tl), 0.03); t = -1.0; var n = 24;
      var pt = ta; var ph = select(1.0, -1.0, sunk_); for (var k = 0; k <= n; k++) { let q = ta + (t1 - ta) * f32(k) / f32(n); let x = vw.eye.xyz + d * q; let h = x.y - w.level - swell(x.xz, T0, amp, q * vw.px.z).x; if ((h > 0.0) == sunk_) { t = mix(pt, q, abs(ph) / max(abs(ph - h), 1e-5)); break; } pt = q; ph = h; } }
    }
    if (t >= 0.03 && t < 900.0) { let q = vw.eye.xyz + d * t; let cell = wetCell(w, q.xz);
      let own=waterFace(w,q,i32(i)); if (own && t <= wW + SAME) { wW = min(wW, t); let m = Meets(t, w.level + select(0.0, (f32(cell & 0xffffu) - 32768.0) * 0.001, (cell & 0xffffu) > 0u), own, i32(i)); /* it takes the place of one that is too far behind the nearest by now; if there is none and all are taken, that of the least */ var at = -1; for (var k = 0; k < nm; k++) { if (met[k].t > wW + SAME) { at = k; } } if (at < 0 && nm < 4) { at = nm; nm++; } if (at < 0) { at = 0; for (var k = 1; k < 4; k++) { if (above(met[at], met[k])) { at = k; } } if (above(met[at], m)) { at = -1; } } if (at >= 0) { met[at] = m; } } } }
    /* the nearest crossing says where the surface is, the rule (`above`) whose it is. Found one after the other, each compared with the last, it hung on the order of the plan */ var best = -1; for (var k = 0; k < nm; k++) { if (met[k].t <= wW + SAME && (best < 0 || above(met[k], met[max(best, 0)]))) { best = k; } } if (best >= 0) { iW = met[best].i; if (wW < min(wt, paneT)) { wt = wW; wi = iW; } } }
  // A shallow run can touch the stone even where the survey changes
  // from film to open water. Resolve this short path at the visible bed,
  // just as on the rest of the slope. A separate refracting face there
  // would hide the flowing contact behind the survey's cut edge.
  if (wi>=0 && !sunk_ && s.ok && wetFall(waters[wi])>0.0 && s.r-wt<0.36 && s.g.y>=-0.25) {
    let bed=waveOn(s.p.xz+0.045*s.g.xz,s.p.y,ON_BED);
    if (bed.ok && bed.deep>FILM && abs(bed.rest+bed.e-bed.deep-s.p.y)<0.20 &&
        length(bed.v)>0.10) {wi=-1;wt=s.r;}
  }
  // What lies on the water, and from it where the bent sight line ends below. The fine detail is asked for once only (each call of closer() is a whole copy of the scene's surfaces to the driver).
  var n = vec3f(0.0, 1.0, 0.0); var optical: SplitRay; var rough = 0.05; var wash = vec3f(0.0); var cover = 0.0; var sig = 0.0; var crest = 0.0; var gas = vec2f(0.0); var froth = 1.0; var scum = vec3f(0.78); var wv: Wave; wv.ok = false; var c1 = c; var d1 = d;
  if (wi >= 0) { let p = vw.eye.xyz + d * wt; let w = waters[wi]; if (w.flow <= 1.0 || w.mask.x > 0u) { wv = waveOn(p.xz,p.y,select(wi,ON_FACE,wetFall(w)>0.0)); wv.ok = wv.ok && abs(wv.rest + wv.e - select(p.y, w.level, w.flow > 1.0)) < select(0.15, 0.6, w.flow > 1.0); } /* what legs and drops do to the sea is laid over its own waves */ let sway = wv; if (w.flow > 1.0) { wv.ok = false; }
      // Both rays use the same resolved and short-wave slopes.
      var dn=vec2f(0.0);
      if (wv.ok) {
        dn = waterSlope(wv,p.xz);
        sig = 0.32*roughWater(wv);
        rough = max(rough,pow(0.00003+sig*sig,0.25));
      } else if ((w.mask.w & 0xffffu)>0u) {
        let h=wetUp(w,p.xz);
        dn=(vec2f(wetUp(w,p.xz+vec2f(0.2,0)),wetUp(w,p.xz+vec2f(0,0.2)))-h)*5.0;
      }
      if (w.flow > 1.0) { var amp = (w.flow - 1.0) * 0.45;
        //CAST amp *= calmed(p.xz);
        var basin = false;
        //CAST basin = seaHere();
        if (basin) {
          let sea = basinSwell(p.xz);
          seaO_ = p.xz;
          seaD_ = vec3f(50.,0.,0.);
          //CAST seaD_ = seaBank(p.xz,w.level);
          amp *= seaWind();
          dn = seaSlope(p.xz,T0,d,wt*vw.px.z,sea,sway);
          sig = sqrt(seaV_);
          rough = pow(0.00003 + seaV_, 0.25);
          let bank = select(50.0, s.r - wt, s.ok && s.r >= wt && abs(s.p.y - w.level) < 0.65);
          // The wash along the rock is air in the water like all other white.
          gas += vec2f(0.009, 0.018) * washSea(p.xz, T0, amp, sea.w, bank) * select(1.0, 0.22, sunk_);
        } else {
        let foot = wt * vw.px.z * sqrt(max(wt / max(vw.eye.y - w.level, 0.4), 1.0)); let sea = swell(p.xz, T0, amp, foot); let wind = vec2f(0.94, 0.34) * T0; var fine = vec2f(0.0); var a = 0.055; var f = 2.6; for (var k = 0; k < 4; k++) { let kp = keepw(foot / vw.px.z, 0.8 / f); let q = p.xz * f - wind * (0.5 + 0.28 * f32(k)) * sqrt(f) + f32(k) * 7.7; fine += vec2f(gn(vec3f(q, T0 * 0.5 + f32(k))), gn(vec3f(q.yx + 31.0, T0 * 0.5))) * a * kp; seaV_ += a * a * 0.35 * (1.0 - kp * kp); a *= 0.80; f *= 2.3; }
        dn = sea.yz + fine * smoothstep(0.0, 0.4, shoreD(p.xz)) * min(0.45 + amp * 2.2, 1.3); sig = sqrt(seaV_) * min(0.45 + amp * 2.2, 1.3); rough = pow(0.00003 + 2.0 * sig * sig * 0.5, 0.25); crest = max(sea.x / max(amp, 0.02), 0.0); if (sway.ok) { dn += sway.g; }
        // The breaker supplies the air. Its shape and timing still belong to swell.
        gas += vec2f(0.009, 0.018) * sat(sea.w);
        }
      }
      let moving = select(0.0, waveWeight(p.xz), sway.ok);
      if (moving < 1.0 && w.flow <= 1.0 && (w.mask.w&65535u)!=0u) {
        gas += (1.0 - moving) * runFilm(w,p.xz,p.y).mapped;
      }
      gas += moving * sway.gas;
      if (gas.x + gas.y > 0.0) {
        let velocity = select(-dn * 1.6, sway.v, sway.ok);
        // When the sheet runs out on a bank the ray can travel a
        // long way along it through very little water.
        let path = max(far - wt, 0.0);
        let across = select(path, min(path, max(0.0, wv.deep) / max(0.42, abs(d.y))), wv.ok);
        let m = airLayer(p, velocity, gas, T0, wt, across, d.y);
        dn += m.xy;
        cover = m.z;
        froth = m.w;
        // Fresh air scatters the incident spectrum, independently of the bed.
        scum = vec3f(0.91);
        rough = mix(rough, 0.24, cover);
      }
      n = normalize(vec3f(-dn.x, 1.0, -dn.y)); /* does the sight line come from under the surface? On a level one it does if it goes up. A stream that runs down a slope is met from the front by lines that go up: taken for one seen from below, it was a dark mirror over the height of the eye */ if (d.y > 0.0) { var lean = vec2f(0.0); if ((w.mask.w & 0xffffu) > 0u) { let e = 0.12; lean = vec2f(wetUp(w, p.xz + vec2f(e, 0.0)) - wetUp(w, p.xz - vec2f(e, 0.0)), wetUp(w, p.xz + vec2f(0.0, e)) - wetUp(w, p.xz - vec2f(0.0, e))) / (2.0 * e); } if (d.y > dot(lean, d.xz)) { n = -n; } else { n = normalize(n - d * max(dot(n, d) + 0.05, 0.0)); } }
      optical = splitRay(crossing(vw.eye.xyz, d, wt, n, u32(wi), select(1.0, 1.333, sunk_), select(1.333, 1.0, sunk_)), d);
      var off = vec2i(vec2f(dot(dn, vw.right.xz), -dot(dn, vw.fwd.xz)) * min((far - wt) * 2.0, 1.0) / (vw.px.z * wt)); /* light is bent by a quarter of the slope: over a hand of water that is little */ if (wv.ok && optical.fresnel < 1.0) {
        let delta = optical.through - refract(d, vec3f(0.0, sign(n.y), 0.0), select(1.0 / 1.333, 1.333, sunk_));
        off = vec2i(round(vec2f(dot(delta, vw.right.xyz), -dot(delta, vw.up.xyz)) * min(far - wt, 1.5) / (vw.px.z * wt)));
      } let cu = clamp(c + off, vec2i(0), vec2i(textureDimensions(ga)) - 1); if (s.ok && s.r > wt + select(0.2, 0.02, wv.ok)) { let ru = ray(vec2f(cu) + 0.5); let u = fetch(cu, ru); if (u.ok && u.r > wt) { s = u; c1 = cu; d1 = ru; } } }
  let strand = strandAt(c);
  let inFront = strand.w>0.0 && strand.w<wt && (!s.ok || strand.w<s.r);
  if (inFront && wi<0) {
    let lens = textureLoad(strandLens,c,0);
    let bend = lens.z/max(1.0,lens.x);
    let shift = vec2f(dot(strand.xyz,vw.right.xyz),-dot(strand.xyz,vw.up.xyz));
    let cu = clamp(c+vec2i(shift*min(42.0,bend/(vw.px.z*strand.w))),vec2i(0),vec2i(textureDimensions(ga))-1);
    let ru = ray(vec2f(cu)+0.5);
    let back = fetch(cu,ru);
    if (back.ok && back.r>strand.w) { s=back; c1=cu; d1=ru; }
  }
  s = found(s, d1, c1, false); footL = 1.0; if (s.ok && feet[1].x > 0.5 && s.metal > -0.2 && s.r < 18.0) { let w = s.p - feet[0].xyz; if (dot(w, w) < feet[0].w * feet[0].w) { s = trod(s); } } none = !s.ok; far = 60.0; if (s.ok) { far = s.r; if (wi < 0 || s.r < wt + select(-0.02,0.002,wetFall(waters[max(wi,0)])>0.0)) { wt = s.r; wi = -1; } if (wi >= 0) { s.rough = 1.0; } } else if (wi < 0) { wt = 900.0; } if (none) { L = scene_sky(d); }
  //ACRYLIC if (none && wi<0) { L=horizon(d); }
  if (firstPane>=0 && paneT<wt) { wt=paneT; wi= -1; pi=firstPane; }
  // Each sight line has a part in the air and a part in water, in the one order or the other: the surface parts them. The light of both is gathered here, by the same two ways for an eye over and under water
  let end = select(60.0, s.r, s.ok); var sky_ = scene_sky(vec3f(0.0, 1.0, 0.0));
  //CAST if (seaHere()) { day_ = seaUp(vw.eye.xyz + d * select(wt, 0.0, sunk_ || wi < 0)); sky_ += day_; }
  var air = vec4f(0.0, 0.0, 0.0, 1.0); if (!sunk_ || wi >= 0) { air = airy(d, select(0.0, wt, sunk_), max(select(min(wt, 60.0), end, sunk_), select(0.0, wt, sunk_)), s, c, s.ok || (wi >= 0 && !sunk_)); }
  var broth: Soup; var glow = vec3f(0.0); var left = vec3f(1.0);
  if (sunk_ || wi >= 0) { var v = wv.v * select(0.0, 1.0, wv.ok); if (sunk_) { let e = waveAt(vw.eye.xz); v = select(vec2f(0.0), e.v, e.ok); } broth = soupAt(select(wi, i32(vw.dipt.w) - 1, sunk_), vw.eye.xyz + d * select(wt, 0.0, sunk_), wv.ok || sunk_, v); let t0 = select(wt, LENS, sunk_); let t1 = max(select(end, min(wt, 60.0), sunk_), t0); var sun = sky_ * PI * 0.8; for (var i = 0u; i < min(u32(vw.misc.y), 4u); i++) { if (lights[i].kind == 3u) { sun += lights[i].color * max(-lights[i].dir.y, 0.0); } }
    /* a ripple that leans away from the lamp lets less of its light in */ var lean = 1.0; if (!sunk_) { let l = torchAt(vw.eye.xyz + d * wt); lean = clamp(mix(1.0, dot(n, l.xyz) / max(l.y, 0.05), 0.5), 0.35, 2.0); } var turned = 1.0; if (sunk_ && wi >= 0) { let k = dot(d, n); turned = min(mix(0.03, 1.0, smoothstep(0.52, 0.72, 1.0 - k * k)), 0.999); } let e = watery(d, t0, select(t1, wt + 8.0, turned < 1.0), broth, sky_, sun, lean, select(1.0e4, wt, sunk_ && wi >= 0), vw.eye.y + d.y * wt, turned, c); glow = e.glow; left = e.keep;
    // At short paths in clear water the bed supplies the colour.
    // Mud and rock flour still scatter even in a shallow crossing.
    if (!sunk_ && wi >= 0) {
      let depth = max((end - wt) * abs(d.y), 0.0);
      let clear = (1.0 - smoothstep(0.065, 0.27, depth)) *
                  (1.0 - smoothstep(0.28, 0.87, broth.murk));
      let grey = max(left.g, 0.96);
      left = mix(left, vec3f(grey), clear);
      glow *= 1.0 - clear;
    }
  }
  var intoIce = false;
  var iceHistory = 0.0;
  //GLACIER intoIce = s.ok && wi < 0 && pi < 0 && fld.cnt.w != 0u && s.r < 6.0 && M.r > 0.0 && M.ice > 0.5 && M.clear > 0.03;
  if (s.ok && !sunk_ && !intoIce && wi<0) {
    s=filmed(moist(s),c);
  }
  if (s.ok && wi < 0) {
    shE = 1.0;
    if (vw.torch.w > 0.0 && torchAt(s.p).w > 1e-5) {
      let e = unpack2x16unorm(todo[shadeAt(c)]);
      shE = e.x;
      gap = e.y * FARGAP;
    }
    shE *= footL;
    // A wet window already has its own specular, transmission and
    // scattered light. Only shade the opaque share where it contributes.
    if (!intoIce || M.clear < 0.96 || s.r > 5.0 || sunk_) {
      seaReceiver = sunk_ && basinHere() && vw.dipt.w>0.5 && waters[u32(vw.dipt.w)-1u].flow>1.;
      L = radiance(s, d, j, true);
      seaReceiver=false;
      if (s.r < 16.0) { L += thrown(s, -d, j); }
    }
    //GLACIER if (intoIce) { let view = lookInside(s, d, L); L = view.rgb; iceHistory = view.w; }
    if (sunk_) { L *= onBed(s, i32(vw.dipt.w) - 1, s.r, vw.dip.y, true); }
  }
  //CAST if (s.ok && wi < 0 && bodyK_ > 0u && !intoIce) { L += castLight(s, d, j); }
  //CAST if (s.ok && wi < 0 && !sunk_ && seaHere() && abs(s.p.y - waters[0].level) < 1.55 && seaOver(s.p.xz, false)) { L = spraySea(L, s.p, s.p.y - waters[0].level, T0, (waters[0].flow - 1.0) * 0.45 * calmed(s.p.xz), day_); }
  if (wi >= 0 || pi >= 0) { let p = vw.eye.xyz + d * wt;
    if (wi >= 0) { let w = waters[wi];
      // below: bent a little, dimmed by the depth it was seen through. From under water: what stands over it, through the air there
      if (s.ok) { /* the bed is a surface like any other: its shadows were worked out exactly, at the pixel it is seen through. Asked of the shadow map alone, every pebble had a ragged dark rim */ shE = 1.0; if (vw.torch.w > 0.0) { let e = unpack2x16unorm(todo[shadeAt(c1)]); shE = e.x; gap = e.y * FARGAP; } shK_ = true; seaReceiver = !sunk_ && basinHere() && w.flow>1.; L = radiance(s, d, j, false); seaReceiver=false; shK_ = false; if (!sunk_) { L *= onBed(s, wi, max(s.r - wt, 0.0), p.y, wv.ok); } }
      let through = strandAt(c1);
      if (through.w>wt && through.w<end) { L = strandLight(c1,through,d1,L); }
      if (sunk_) { L = L * air.w + air.rgb; } else { L = L * left + glow; }
      // Suspended air lies below the mirror. Sample down the refracted
      // ray as well as at entry so the plume has depth when seen obliquely.
      if (!sunk_ && wv.ok && gas.x>0.00008) {
        // Integrate along the transmitted ray. A uniform column of
        // bubbles from zero to twice the mean depth has the measured
        // volume and first moment. Rising folds open gaps in that column.
        let dir=optical.through;
        let extent=min(wv.deep,2.0*wv.moment/gas.x);
        let path=min(max(0.0,end-wt),extent/max(0.4,-dir.y));
        var airPath=0.0;
        for(var j=0;j<3;j++) {
          let q=p+dir*(path*(f32(j)+0.5)/3.0);
          let b=waveOn(q.xz,q.y,wi);
          if (!b.ok || abs(b.rest-wv.rest)>0.28) {continue;}
          let h=max(0.012,min(b.deep,2.0*b.moment/max(b.gas.x,1e-7)));
          let streak=gn(vec3f(q.xz*31.0,(q.y-0.23*T0)*11.0));
          airPath+=b.gas.x/h*smoothstep(0.0,0.2,1.0+(q.y-p.y)/h)*(0.02+1.96*smoothstep(-0.04,0.04,streak));
        }
        let plume=1.0-exp(-9.0*path*airPath);
        let waterLight=torchAt(p+dir*path*0.36);
        let beam = vw.torch.rgb*waterLight.w*0.025;
        let milky = vec3f(0.67,0.82,0.85)*(sky_*0.52+beam/(1.0+beam.g*2.7));
        L = mix(L,milky,0.67*plume);
      }
      /* and over the sea the day comes in from above */
      //CAST if (sunk_ && seaHere()) { let a = seaAir(p, d, select(max(s.r - wt, 0.0), 110.0, !s.ok)); L = L * a.w + a.rgb; }
      for (var k = 0u; k < min(u32(vw.misc.y), 2u); k++) { if (lights[k].kind == 3u && w.flow > 1.0) { L += w.tint * lights[k].color * (0.012 + 0.05 * pow(max(dot(d, -lights[k].dir), 0.0), 3.0)) * crest * crest * (1.0 - abs(d.y)); } }
      wash = sky_ * PI * 0.8;
    } else { let g = panes[pi]; n = normalize(cross(g.x.xyz, g.y.xyz)); if (dot(n, d) > 0.0) { n = -n; }
      //ACRYLIC if (g.tint.w==2.0) {
      //ACRYLIC   let paneRay=throughWindow(g,p,d,n,j,s,L,c);
      //ACRYLIC   optical=SplitRay(d,reflect(d,n),paneRay.f);
      //ACRYLIC   rough=0.055; L=paneRay.l; cover=paneRay.film; wash=s.irr*0.28;
      //ACRYLIC } else {
      optical = splitRay(crossing(vw.eye.xyz, d, wt, n, u32(pi), 1.0, 1.50), d); rough = 0.07; let seg = max(select(far, 60.0, none) - wt, 0.0); L = L * g.tint.rgb * transmission((1.15 - g.tint.rgb) * g.c.w, seg) + g.tint.rgb * g.y.w * select(1.0, mix(0.35, 1.6, smoothstep(-1.0, 1.0, dot(vw.eye.xyz + d * min(far, wt + 6.0) - g.c.xyz, g.y.xyz) / dot(g.y.xyz, g.y.xyz))), g.tint.w > 0.5) * (1.0 - exp(-g.c.w * seg)); let q = p * 3.0; cover = g.x.w * sat(0.35 + 0.9 * gn(q) + 0.5 * gn(q * 5.3 + 3.0) + 0.35 * gn(q * vec3f(60.0, 9.0, 60.0))) * 0.35; wash = s.irr * 0.3;
      //ACRYLIC }
    }
    // above: what the surface mirrors, found in the picture itself, else the sky
    var F = optical.fresnel;
    if (sig > 0.0 && !sunk_) {
      F = 0.02 + 0.98 * pow(sat(1.0 + dot(d,n)), 5.0 * exp(-2.69 * sig)) / (1.0 + 22.7 * pow(sig, 1.5));
    }
    var R = optical.mirror; if (wi >= 0 && d.y < 0.0) { R = normalize(vec3f(R.x, abs(R.y) + sig * 0.5, R.z)); } var hit = scene_sky(R); var mt = 90.0; var t = 0.075; var seen = false; var faint = pi >= 0 && F < 0.06;
    //ACRYLIC faint = pi>=0 && F<0.006;
    if (pi >= 0) { hit *= smoothstep(0.06, 0.12, F); seen = faint; }
    var coast = false;
    //CAST coast = wi >= 0 && seaHere() && waters[max(wi, 0)].flow > 1.0;
    if (coast) {
      let bounce = seaMirror(p, R, wt, sig, sunk_);
      hit = bounce.rgb;
      mt = bounce.w;
      if (sunk_) { hit *= exp(-broth.dim * mt); }
    } else {
    // first with growing steps until the way goes behind something, then to and fro between the last two steps: a pool mirrors sharply
    if (!faint) {
      let e = screenAlong(p, R, t, 1.17, 40, 6);
      if (e.z > 0.0) {
        let o = fetch(vec2i(e.xy), ray(e.xy));
        let spray = strandAt(vec2i(e.xy));
        if (spray.w>0.0 && (!o.ok || spray.w<o.r)) {
          hit = strandLight(vec2i(e.xy),spray,ray(e.xy),select(hit,radiance(o,ray(e.xy),j,false),o.ok));
          mt = e.z;
          seen = true;
        } else if (wi < 0 || (o.p.y > p.y - 0.005) != sunk_) {
          hit = radiance(o, ray(e.xy), j, false); mt = e.z;
          if (sunk_) { hit *= transmission(broth.dim, e.z); }
          seen = true;
        }
      }
    }
    // An off-screen mirror ray can use the solid index too. In particular
    // a broad horizontal mirror should not take 22 full field evaluations.
    // A pane that is looked through mirrors a few hundredths: what the picture
    // does not hold of that is not sought in the room.
    //ACRYLIC if (!seen && pi>=0 && F<=0.08) {seen=true;}
    //ACRYLIC if (!seen && (pi>=0 || (wi>=0 && F>0.03 && wt<70.0))) {
    //ACRYLIC   let reflected=beyondImage(p,R);
    //ACRYLIC   mt=reflected.w;
    //ACRYLIC   hit=reflected.rgb;
    //ACRYLIC   if (sunk_) {hit*=transmission(broth.dim,mt);}
    //ACRYLIC   seen=true;
    //ACRYLIC }
    //ACRYLIC if(pi>=0){hit=hit/(1.0+0.42*max(hit.g,max(hit.r,hit.b)));}
    if (!seen && wt < 70.0 && F > 0.03 && any(hit + scene_haze(R) + day_ > vec3f(0.0))) { var q = 0.15; var known = false;
      /* a mouth of a sea cave is seen in its water from forty metres off: farther than these steps go. From below the surface mirrors the bed, over half of the picture: with these steps, each of which asks for all that lies about, that took 26 ms. There the way ends where the water has taken all the light, and it dims what lies nearer */
      //CAST if (seaHere()) { var far = max(46.0 - wt, 6.0); if (sunk_) { far = clamp(4.0 / max(min(broth.dim.x, min(broth.dim.y, broth.dim.z)), 0.01), 2.0, 46.0); } let a = airWalk(p + R * 0.3, p + R * far); if (a >= 0.0 || sunk_) { known = true; q = far; if (a == 0.0) { q = metT_ + 0.3; mt = q; hit = (scene_haze(R) + day_) * vec3f(0.16, 0.18, 0.14) * (0.6 + 0.4 * R.y); if (sunk_) { hit *= exp(-broth.dim * mt); } } } }
      for (var i = 0; i < 22; i++) { if (known) { break; } let v = dist(p + R * q); if (v < 0.01 + q * 0.01) { hit = (scene_haze(R) + day_) * vec3f(0.16, 0.18, 0.14) * (0.6 + 0.4 * R.y); mt = q; break; } q += min(v, 1.3); if (q > 40.0) { break; } }
      //CAST if (mt > 80.0 && seaHere() && seaOff(waters[0], p.xz + R.xz * q) > 0.0) { mt = q; }
    }
    }
    //CAST if (seaHere() && !sunk_) { let a = seaAir(p, R, mt); hit = hit * a.w + a.rgb; }
    L = L * (1.0 - F) + hit * F;
    if (coast && !sunk_ && wu.org.w!=0) {
      let visible=seaShade(p.xz).x;
      L+=ggx(n,-d,SKY_DIR,vec3f(0.),rough,0.,0.5*SKY_RADIUS)*vec3f(0.72,0.79,0.82)*visible;
    }
    let tl = torchAt(p); if (tl.w > 0.0) { let on = vw.torch.rgb * tl.w * lit(p, n, 0.02, j.xy, 4); let gl = ggx(n, -d, tl.xyz, vec3f(0.0), select(rough, 0.05, pi >= 0), 0.0, 0.001); var spec=select(gl, min(gl, vec3f(2.5)) * 0.5, pi >= 0) * on;
      //ACRYLIC if(pi>=0){spec=spec*0.21/(1.0+spec*2.8);}
      L += spec; /* light that has gone into the water spreads there: a ripple that leans away from the lamp does not leave a black hole in it */ wash += on * max(select(dot(n, tl.xyz), mix(tl.y, dot(n, tl.xyz), 0.50), wi >= 0), select(0.0, 0.35 * tl.y, wi >= 0)); }
    for (var i = 0u; i < min(u32(vw.misc.y), 4u); i++) { let q = lights[i]; if (q.kind == 3u) { L += ggx(n, -d, -q.dir, vec3f(0.0), rough, 0.0, q.radius) * q.color; wash += q.color * max(-q.dir.y, 0.0); } }
    if (cover > 0.0) {
      let diffuse = scum * wash / PI * (0.7 + 0.3 * abs(n.y)) * froth;
      let soft = select(diffuse,diffuse/(1.0+1.5*diffuse.g),wi>=0 && gas.x>0.0 && wu.eye.w>0.5);
      L = mix(L, soft, cover * select(1.0, 0.94, wi >= 0));
    } far = min(wt, 60.0);
  }
  if (inFront && strand.w<far) {
    L = strandLight(c,strand,d,L);
    far = strand.w;
    iceHistory = -far;
  }
  if (!sunk_ && (!none || wi >= 0) && max(vw.haze.x, max(vw.haze.y, vw.haze.z)) > 0.0) { let k = exp(-vw.fog.w * select(wt, far, wi < 0)); L = L * k + scene_haze(d) * (1.0 - k); }
  // The primary depth already stops at the wall. The distance field
  // can run out inside a long cave while its mouth is still in view.
  //CAST if (seaHere() && !sunk_) {
  //CAST   let path = select(far,110.0,none && wi < 0 && pi < 0 && !inFront);
  //CAST   let a = seaAir(vw.eye.xyz,d,path);
  //CAST   L = L * a.w + a.rgb;
  //CAST }
  if (sunk_) { L = L * left + glow; } else { L = L * air.w + air.rgb; }
  // for looking at (MEMO=2): green what was remembered, red what was traced, bluish where no surface was met
  if (vw.f0.w > 0.5) { let kept = textureLoad(om2, c, 0).x != pack2x16snorm(vw.turn.yz * 0.5); L = select(vec3f(0.5, 0.02, 0.02), vec3f(0.02, 0.5, 0.02), kept); if (M.r <= 0.0) { L += vec3f(0.0, 0.0, 0.5); } }
  // less than nothing: this is a mirror or a pane, and the look at it was taken where all looks of this picture were (taa.wgsl)
  return vec4f(max(L, vec3f(0.0)), select(select(far, -far, wi >= 0 || pi >= 0), iceHistory, iceHistory < 0.0));
}
// ---- prints
var<private> day_: vec3f; // the day over the sea, where one looks at water
var<private> footL: f32; // what a print's own edge leaves of the torch
fn h21(p: vec2f) -> f32 { var q = fract(p * vec2f(123.34, 456.21)); q += dot(q, q + 45.32); return fract(q.x * q.y); }
fn egg(p: vec2f, r: vec2f) -> f32 { let k = length(p / r); let l = length(p / (r * r)); return select(k * (k - 1.0) / max(l, 1e-4), -min(r.x, r.y), k < 1e-3); }
fn rodd(p: vec2f, a: vec2f, b: vec2f, r: f32) -> f32 { let v = b - a; return length(p - a - v * sat(dot(p - a, v) / dot(v, v))) - r; }
fn sminf(a: f32, b: f32, k: f32) -> f32 { let h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
// (metres to its outline, negative inside; how hard this bit of it presses, 0..1). q: across (+ to the outer side of the foot, the little finger), along (+ to the toes)
fn outline(q0: vec2f, k: u32, slide: f32) -> vec2f {
  var q = q0; if (slide > 0.0 && q.y < 0.0) { q.y = min(q.y + slide, 0.0); }
  if (k == 0u) { q.x -= 0.10 * max(q.y, 0.0) * max(q.y, 0.0) * 4.0; let ball = egg(q - vec2f(0.004, 0.058), vec2f(0.050, 0.092)); let heel = egg(q - vec2f(0.0, -0.106), vec2f(0.036, 0.047)); let waist = rodd(q, vec2f(0.006, -0.10), vec2f(0.006, 0.04), 0.027); let d = sminf(sminf(ball, waist, 0.03), heel, 0.02);
    // lugs: bars that bend forward, a row of blocks along the rim, a breast to the heel
    let y = q.y + 0.35 * abs(q.x); let t = fract(y / 0.0165); let bar = smoothstep(0.10, 0.22, t) * smoothstep(0.80, 0.66, t); let u = fract(q.y / 0.021 + 0.3 * sign(q.x)); let block = smoothstep(0.08, 0.2, u) * smoothstep(0.86, 0.72, u); let rim = smoothstep(-0.0175, -0.0145, d); let inner = smoothstep(-0.0195, -0.0225, d); let arch = smoothstep(-0.066, -0.054, q.y) * smoothstep(-0.018, -0.032, q.y); return vec2f(d, mix(max(bar * inner, block * rim), 0.0, arch) * (0.80 + 0.20 * smoothstep(-0.02, 0.12, abs(q.y - 0.0)))); }
  if (k == 1u) { var d = sminf(egg(q - vec2f(0.004, -0.030), vec2f(0.041, 0.050)), egg(q - vec2f(0.0, 0.012), vec2f(0.040, 0.022)), 0.02); var press = 0.55 + 0.45 * smoothstep(-0.03, -0.06, q.y);
    for (var i = 0; i < 5; i++) { var a = vec2f(-0.030 + 0.021 * f32(i), 0.020 - 0.004 * abs(f32(i) - 1.3)); var l = 0.070 - 0.008 * abs(f32(i) - 1.2) * abs(f32(i) - 1.2) * 0.8; var ang = (f32(i) - 1.3) * 0.13; if (i == 4) { a = vec2f(-0.030, -0.030); l = 0.062; ang = -0.95; } let e = a + vec2f(sin(ang), cos(ang)) * l; let f = rodd(q, a, e, select(0.0078, 0.0098, i == 4)); d = sminf(d, f, 0.008); press = mix(press, 1.0, smoothstep(0.016, 0.006, length(q - e))); } return vec2f(d, press); }
  // a knee is no stamp: a soft round hollow, and behind it the shin lay on the ground and was dragged along
  if (k == 2u) { let o = q + 0.006 * vec2f(sin(q.y * 61.0 + 1.3), sin(q.x * 73.0 + 0.4)); let a = egg(o, vec2f(0.050, 0.060)); let b = rodd(o, vec2f(0.004, -0.06), vec2f(0.012, -0.20), 0.030); return vec2f(sminf(a, b, 0.04), mix(0.30, 1.0, smoothstep(0.075, 0.0, length(o / vec2f(0.9, 1.1)))) * smoothstep(-0.25, -0.12, q.y)); }
  return vec2f(egg(q, vec2f(0.075, 0.085)), 0.6 + 0.4 * sin(q.x * 190.0 + 3.0 * sin(q.y * 31.0)));
}
fn trod(s0: Px) -> Px {
  var s = s0; let N = s0.g; let n0 = s0.n; var G = vec3f(0.0); var dark = 1.0; var hollow = 0.0; var press = 0.0; var wetc = 0.0; var stain = 0.0; var pale = 0.0; var dryr = 0.0; let px = max(s.r * vw.px.z, 0.0004); var hit = false; var shT = 1.0; var shS = 1.0;
  // what light of the standing lamps comes from where: the strongest of them
  var ls = vec3f(0.0); var best = 1e-5; var sumE = 0.0; for (var i = 0u; i < min(u32(vw.misc.y), 24u); i++) { let q = lights[i]; var l = -q.dir; var e = lum(q.color); if (q.kind != 3u) { let w = q.pos - s.p; let r2 = dot(w, w); if (r2 > q.reach * q.reach) { continue; } l = w / sqrt(r2 + 1e-6); e /= 4.0 * PI * (r2 + 0.01); if (q.kind == 1u) { e *= smoothstep(q.cone - 0.05, q.cone + 0.1, dot(-l, q.dir)) * 4.0; } } let f = e * max(dot(N, l), 0.0); if (f > best) { best = f; ls = l; } }
  let lt = normalize(vw.tpos.xyz - s.p);
  let m = u32(feet[1].x); for (var i = 0u; i < m; i++) {
    let a = feet[2u + i * 4u]; let w = s.p - a.xyz; if (dot(w, w) > 0.12) { continue; } let b = feet[3u + i * 4u]; let c = feet[4u + i * 4u]; if (abs(dot(w, c.xyz)) > 0.085 || dot(N, c.xyz) < 0.35) { continue; } let e = feet[5u + i * 4u];
    let code = u32(a.w); let kind = code & 7u; let take = (code >> 3u) & 7u; if (take < 3u && M.k >= HARD) { continue; } let U = cross(b.xyz, c.xyz) * select(1.0, -1.0, code >= 64u); let q = vec2f(dot(w, U), dot(w, b.xyz)) / max(e.w, 0.5); if (abs(q.x) > 0.15 || abs(q.y) > 0.26 + c.w) { continue; }
    let soft = select(select(0.0065, 0.017, take == 1u), 0.0042, take == 0u) * select(1.0, 2.6, kind == 2u); let rough = select(0.0012, 0.0055, take == 1u); let eps = max(0.0016, px * 0.9); let keep = smoothstep(0.0065, 0.0025, px) * select(1.0, 0.16, take == 1u); let D = b.w * e.y;
    let tt = vec2f(dot(lt, U), dot(lt, b.xyz)); let ts = vec2f(dot(ls, U), dot(ls, b.xyz)); var h = array<f32, 7>(); var d0 = 0.0; var t0 = 0.0;
    let cnt = select(7, 1, take >= 3u); for (var k = 0; k < cnt; k++) { var o = q; if (k == 1) { o.x += eps; } if (k == 2) { o.y += eps; } if (k == 3) { o += tt * 0.012; } if (k == 4) { o += tt * 0.032; } if (k == 5) { o += ts * 0.012; } if (k == 6) { o += ts * 0.032; }
      let r0 = outline(o, kind, c.w); let g1 = floor(o * 210.0 + e.x); let g2 = fract(o * 210.0 + e.x); let gw = g2 * g2 * (3.0 - 2.0 * g2); let nz = mix(mix(h21(g1), h21(g1 + vec2f(1.0, 0.0)), gw.x), mix(h21(g1 + vec2f(0.0, 1.0)), h21(g1 + 1.0), gw.x), gw.y) - 0.5; let sd = r0.x + nz * rough * 2.0; let ins = smoothstep(soft, -soft, sd);
      let rim = exp(-pow((sd - soft * select(1.5, 1.1, take == 1u)) / (soft * select(1.7, 0.8, take == 1u)), 2.0)) * select(0.30, 0.42, take == 1u); let uneven = 0.86 + 0.28 * smoothstep(-0.12, 0.15, o.y + 0.02 * sin(e.x)); h[k] = D * select(1.0, r0.y, kind == 2u) * (rim * (1.0 - ins) - ins * (uneven * (0.70 + 0.30 * mix(0.6, r0.y, keep * (0.72 + 0.28 * sin(o.x * 47.0 + e.x) * sin(o.y * 31.0 + e.x * 1.7) + 0.2 * smoothstep(0.03, 0.09, abs(o.y - 0.02)))))) + nz * ins * select(0.03, 0.16, take == 1u)); if (k == 0) { d0 = sd; t0 = r0.y; } }
    if (d0 > 0.05) { continue; } hit = true; let ins = smoothstep(soft, -soft, d0);
    if (take == 3u) { let bl = smoothstep(0.25, 0.75, h21(floor(q * 130.0) + e.x) * 0.5 + 0.5 * h21(floor(q * 47.0) + e.x) + 0.45 * e.y); stain = max(stain, mix(0.35, t0, smoothstep(0.0065, 0.0025, px)) * smoothstep(0.002, -0.002, d0) * bl * e.y); continue; }
    if (take == 4u) { let bl = 0.35 + 0.65 * smoothstep(0.15, 0.6, h21(floor(q * 60.0) + e.x) * 0.4 + e.y * 0.8); wetc = max(wetc, mix(0.6, 0.35 + 0.65 * t0, smoothstep(0.0065, 0.0025, px)) * smoothstep(0.004, -0.003, d0) * bl * e.y); continue; }
    let g = vec2f(h[1] - h[0], h[2] - h[0]) / eps; let wipe = smoothstep(soft * 2.5, 0.0, d0); G = G * (1.0 - wipe) + U * g.x + b.xyz * g.y; hollow = mix(hollow, 0.0, wipe) + ins * exp(min(d0, 0.0) / (D * 1.1 + 0.004)) * sat(D / 0.012); press = mix(press, ins * t0 * e.y, wipe);
    let nt = max(dot(lt, c.xyz), 0.05); let ns = max(dot(ls, c.xyz), 0.05); shT = min(shT, 1.0 - 0.9 * smoothstep(0.0, 0.0035, max(h[3] - h[0] - nt * 0.012, h[4] - h[0] - nt * 0.032))); shS = min(shS, 1.0 - 0.9 * smoothstep(0.0, 0.0035, max(h[5] - h[0] - ns * 0.012, h[6] - h[0] - ns * 0.032)));
    if (take == 0u) { dark = mix(dark, 0.74, ins * e.y); wetc = max(wetc * (1.0 - wipe), ins * e.y * (0.55 + 0.45 * smoothstep(-0.55, -0.95, h[0] / max(D, 1e-4)))); }
    if (take == 1u) { dark = mix(dark, 0.95, ins * e.y); dryr = max(dryr, ins); pale = max(pale, 0.05 * smoothstep(0.03, 0.0, abs(d0 - soft))); }
    if (take == 2u) { dark = mix(dark, 0.84, ins * e.y); wetc = max(wetc * (1.0 - wipe), 0.30 * ins * e.y); pale = max(pale, 0.22 * e.z * smoothstep(0.045, 0.006, d0) * (1.0 - ins)); } }
  if (!hit) { return s0; }
  let sl = length(G); if (sl > 1.6) { G *= 1.6 / sl; } let pool = smoothstep(0.80, 1.0, wetc) * step(dark, 0.80); s.n = normalize(n0 - G * (1.0 - 0.6 * pool)); footL = mix(shT, 1.0, 0.0);
  s.alb = s.alb * dark * (1.0 + pale) * mix(1.0, 0.66, wetc * step(0.90, dark)); s.alb = mix(s.alb, vec3f(0.085, 0.066, 0.046), stain * 0.85); s.rough = mix(mix(s.rough, 0.95, dryr * 0.8), mix(0.30, 0.09, pool), wetc); s.rough = mix(s.rough, 0.85, stain); s.ao *= 1.0 - 0.55 * sat(hollow);
  // the standing light was laid on before anyone walked here: turn it with the ground
  if (best > 1e-4 && sl > 0.01) { let e0 = max(dot(n0, ls), 0.05); let e1 = max(dot(s.n, ls), 0.0) * shS; let part = sat(best / max(lum(s.irr), 1e-5)) * smoothstep(0.25, 0.7, lum(s.irr) / best); s.irr *= mix(1.0, clamp(e1 / e0, 0.12, 1.9), part * 0.92); } s.irr *= 1.0 - 0.40 * sat(hollow); return s;
}
fn keepw(r: f32, l: f32) -> f32 { return 1.0 - smoothstep(l * 0.15, l * 0.6, r * vw.px.z); }

// the sea. seaD_: how deep it is here (from the solids below) and which way that grows; seaO_: where that was asked. seaV_: slope left out because it is finer than the picture
var<private> seaD_: vec3f; var<private> seaO_: vec2f;
var<private> wall_: f32 = 0.0;
// how far the shore is from a place at the level of the sea. Beyond the grid of solids a cave is rock without end, and the whole sea out there was covered with the froth of a beach, up to a ruled line: there the outline of the sea itself answers
fn shoreAt(q: vec3f) -> f32 { let c = vec3i(floor(q / CS)) - fld.org.xyz; if (all(c >= vec3i(0)) && all(c < vec3i(fld.dim.xyz))) { return dist(q); }
  //CAST if (seaHere()) { let off = -seaOff(waters[0], q.xz); return select(50.0, off, off > 0.0); }
  return 50.0; }
fn seaBank(x:vec2f, level:f32) -> vec3f {
  let q=vec3f(x.x,level,x.y);
  var d=50.;
  //CAST d=airAt(q);
  if (d>2.5) {return vec3f(d,0.,0.);}
  var v=vec3f(50.);
  //CAST v=vec3f(airSoft(q),airSoft(q+vec3f(0.25,0.,0.)),airSoft(q+vec3f(0.,0.,0.25)));
  if (v.x < -900.) {return vec3f(50.,0.,0.);}
  let g=(v.yz-v.x)*4.;
  return vec3f(v.x,select(g,vec2f(0.),length(g)>1.3));
}
fn shoreD(x: vec2f) -> f32 { return clamp(seaD_.x + dot(seaD_.yz, x - seaO_), -2.0, 50.0); }
// a breaker on its way in: steep before, long behind. D = depth, s = how long ago it passed, in periods
fn breaker(D: f32, k: f32, amp: f32) -> vec2f { let s = fract(sqrt(max(D + 0.6, 0.0)) * 2.1 + k); let B = (1.0 - wall_) * min(amp * 1.7, 0.5 * max(D, 0.0) + 0.02) * smoothstep(3.6, 1.7, D) * smoothstep(-0.05, 0.15, D); return vec2f(B * max(exp(-s * 5.5), smoothstep(0.90, 1.0, s)), s); }
// Intersect the first occupied crossing, including rays parallel to
// mean water. Travel quickly in clear water, slowly near a grazing hit.
fn meetSea(w: Water, o: vec3f, d: vec3f, far: f32) -> f32 {
  let room = seaWord(3u)+0.005;
  let inv = 1.0/select(d,vec3f(1e-7),abs(d)<vec3f(1e-7));
  let a = (vec3f(w.lo.x,w.level-room,w.lo.z)-o)*inv;
  let b = (vec3f(w.hi.x,w.level+room,w.hi.z)-o)*inv;
  let lo = min(a,b); let hi = max(a,b);
  var t = max(LENS,max(lo.x,max(lo.y,lo.z)));
  let end = min(min(far,90.),min(hi.x,min(hi.y,hi.z)));
  if (t>end) { return -1.; }
  let speed = abs(d.y)+0.31*length(d.xz);
  var prev = t;
  var last = select(1.,-1.,sunk_);
  for (var k=0; k<64; k++) {
    let x = o+d*t;
    let h = x.y-w.level-seaHeight(x.xz);
    if ((h>0.) != (last>0.)) {
      let r = mix(prev,t,abs(last)/max(1e-6,abs(h-last)));
      if (wetTop(wetCell(w,o.xz+d.xz*r))) { return r; }
    }
    if (t>=end) { break; }
    prev=t; last=h;
    t=min(end,t+clamp(abs(h)/speed,0.18,3.0));
  }
  return -1.;
}

// The last crest and the water draining back through it. Distance comes
// from the solid at the contact, so even a stack far from the shore breaks it.
// How much air the swell beats into the water along the rock, 0 to 1. What it looks like, airLayer says for all water
fn washSea(x: vec2f, t: f32, amp: f32, wave: f32, bank: f32) -> f32 {
  let D = max(min(shoreD(x), bank), 0.0);
  if (D > 2.5) { return 0.0; }
  let wind = vec2f(0.933, 0.36);
  let impact = sat(0.53 - 0.47 * dot(seaD_.yz, wind));
  let hit = smoothstep(-0.16, 0.66, wave) * (0.46 + 0.54 * impact);
  // Constant drift in world space. Varying the velocity times the full
  // clock would stretch the foam without bound as the game runs.
  let q = x - wind * (0.21 * t) + seaD_.yz * (0.18 * wave);
  let stream = vec2f(dot(q, wind), dot(q, vec2f(-wind.y, wind.x)));
  let torn = gn(vec3f(q * 1.6, t * 0.26));
  let thread = gn(vec3f(stream * vec2f(0.93, 6.9), t * 0.32 + 8.0));
  let reach = clamp(0.33 + 1.41 * hit + 0.79 * torn + 0.41 * thread, 0.06, 2.5);
  let rim = 1.0 - smoothstep(0.02, reach, D);
  let tail = smoothstep(0.12, 0.54, thread + 0.4 * torn) * (1.0 - smoothstep(0.0, 2.5, D));
  let foam = sat((rim * (0.46 + hit * 0.58 + 0.70 * torn) + 0.71 * tail) * smoothstep(0.025, 0.18, amp));
  if (foam < 0.09) { return 0.0; }
  return foam * smoothstep(0.09, 0.62, foam);
}
fn swell(x: vec2f, t: f32, amp: f32, foot: f32) -> vec4f {

  let D = shoreD(x); var h = 0.0; var g = vec2f(0.0); var a = 1.0; var w = 0.21; var sum = 0.0; var q = x + 2.5 * vec2f(gn(vec3f(x * 0.021, 1.0)), gn(vec3f(x * 0.021, 7.0))); seaV_ = 0.0;
  for (var i = 0; i < 12; i++) { let ang = 0.35 + 0.95 * sin(f32(i) * 2.4 + 0.6) * min(f32(i) * 0.35, 1.0); let dir = vec2f(cos(ang), sin(ang)); let ph = dot(q, dir) * w - t * sqrt(9.81 * w) + f32(i) * 1.7; let kp = smoothstep(1.1, 0.25, foot * w); let k = a * kp; let e = exp(sin(ph) - 1.0); h += k * e; let sl = e * cos(ph) * w; g += dir * (k * sl); seaV_ += a * a * w * w * 0.07 * (1.0 - kp * kp); q += dir * (e * cos(ph) * a * 0.45); sum += a; a *= 0.70; w *= 1.47; }
  /* a wall that goes straight down does not make the waves break: it throws them back */ var wall = 0.0;
  var deep = smoothstep(0.05, 2.6, D);
  /* the edge of a shoal is as steep as the foot of a cliff, and waves four times as high on it stood round it as a rim: so here they fall off gently and everywhere alike */
  let m = 3.0 * amp * deep / sum; seaV_ *= m * m; var o = vec4f((h / sum * 3.0 - 0.95) * amp * deep, g * m, 0.0); o.w = smoothstep(0.75, 1.35, o.x / max(amp, 1e-3)) * smoothstep(0.12, 0.5, amp) * (0.5 + 0.6 * gn(vec3f(x * 0.35, t * 0.1)));
  wall_ = wall; if (wall > 0.0 && D < 0.5) { o.w = max(o.w, wall * smoothstep(0.02, 0.12, amp) * smoothstep(0.5, 0.05, D) * sat(0.50 + 0.55 * gn(vec3f(x * 0.8, t * 0.22)) + 0.35 * gn(vec3f(x * 2.7, t * 0.4)) - 0.5 * o.x / max(amp, 1e-3) * 0.3)); }
  /* a sea shut in by cliffs has no breakers that stand up and fall over: its low waves crumble where it is knee deep, and only their froth runs up the sand */ var Db = D; var few = 1.0; var tall = 1.0;
  if (Db < 3.6 && amp > 0.0 && wall < 0.99) { let D = Db; let k = t / 7.3 + 0.55 * gn(vec3f(x * 0.05, 3.0)) + 0.14 * gn(vec3f(x * 0.19, 5.0)); let b = breaker(D, k, amp) * vec2f(tall, 1.0); let b2 = breaker(D + 0.03, k, amp) * vec2f(tall, 1.0); let gl = length(seaD_.yz); o.x += b.x; o.y += (b2.x - b.x) / 0.03 * seaD_.y; o.z += (b2.x - b.x) / 0.03 * seaD_.z;
    let patch_ = mix(sat(0.35 + 1.3 * gn(vec3f(x * 0.45, t * 0.09))), 1.0, tall); let broke = few * patch_ * smoothstep(1.7, 0.8, D) * smoothstep(0.02, 0.10, amp); o.w = max(o.w, broke * max(tall * smoothstep(0.90, 0.97, b.y), exp(-b.y * 22.0) * 0.9 + 0.62 * exp(-b.y * 4.5)));
    // and the last of it runs up the sand and slides back
    let s0 = fract(1.627 + k); let run = amp * (1.15 * smoothstep(0.0, 0.16, s0) * (1.0 - smoothstep(0.16, 0.92, s0)) - 0.22); let thin = 1.0 - smoothstep(0.0, 0.9, D); o.x += run * thin; let film = o.x + D; o.w = max(o.w, thin * smoothstep(0.02, 0.10, amp) * (0.85 * smoothstep(0.05, 0.0, film) * (1.0 - s0 * 0.8) + 0.26 * (1.0 - s0) * smoothstep(-0.1, 0.1, film))); }
  return o; }

// The wet line follows the incoming swell. The higher, thinner film
// returns in streaks as the crest passes. Spray here is against the rock.
fn spraySea(light: vec3f, p: vec3f, y: f32, t: f32, amp: f32, day: vec3f) -> vec3f {
  let wave = basinSwell(p.xz).w;
  let hit = smoothstep(0.04, 0.75, wave);
  let stripe = gn(p * vec3f(6.5, 1.2, 6.5) + vec3f(0.0, t * 1.6, 0.0));
  let z = y - amp * (wave + 0.17 * stripe);
  let spray = gn(p * 18.0 - vec3f(0.0, t * 3.2, 0.0));
  let wet = 1.0 - smoothstep(0.02, 0.08 + amp * (0.78 + hit * 1.65), z);
  let wash = smoothstep(0.18, 0.68, stripe + 0.56 * spray) * wet * (0.38 + 0.62 * hit);
  let burst = hit * smoothstep(0.03, 0.47, spray) * (1.0 - smoothstep(0.06, 0.15 + 3.7 * amp, z));
  let live = smoothstep(0.04, 0.24, amp);
  return mix(light * (1.0 - 0.46 * wet * live), 0.69 * day, live * sat(0.66 * wash + 0.85 * burst));
}
