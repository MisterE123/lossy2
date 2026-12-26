struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f, haze: vec4f, /* the last picture: its eye (w: it can be used), right, up, forward (w: the solids have new numbers since) */ le: vec4f, lr: vec4f, lu: vec4f, lf: vec4f, /* forward without the small shift of this picture; w: for looking at, what was remembered */ f0: vec4f, /* whose turn it is to be traced anew (-1: all), the shift in pixels, of how many turns */ turn: vec4f }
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
@group(1) @binding(20) var shaw: texture_depth_2d;
@group(2) @binding(0) var<storage, read_write> argsW: array<atomic<u32>, 4>;
@group(2) @binding(1) var<storage, read> argsR: array<u32, 4>;
var<private> tn: u32; // where this pixel's square keeps its list; 0: no list
fn noted(i: u32) -> u32 { if (tn > 0u) { return tl[tn + i]; } return nl[i]; }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
fn torchAt(p: vec3f) -> vec4f { let v = vw.tpos.xyz - p; let r = length(v); let l = v / r; let ax = normalize(vw.fwd.xyz * 8.0 - (vw.tpos.xyz - vw.eye.xyz)); let q = acos(clamp(dot(-l, ax), -1.0, 1.0)); return vec4f(l, vw.torch.w * beam(q) / (r * r + 0.02)); }
// Is the torch blocked at p? (softer the farther the blocker.) What counts is how high something stands above the plane of the surface at p, so that a floor seen by a low light does not shade itself. g = 0: a point in the air.
var<private> part: f32; // how much of the first look round was blocked (0..1): in between, the edge of a shadow runs here
var<private> shE: f32 = -1.0;
var<private> gap: f32; // how far before the surface the thing stands that takes its light
fn lit(p: vec3f, g: vec3f, h0: f32, j: vec2f, taps: i32) -> f32 {
  let c = vw.tvp * vec4f(p, 1.0); if (c.w <= 0.02) { return 1.0; } let q = c.xy / c.w; if (any(abs(q) > vec2f(0.995))) { return 1.0; } let sz = vec2f(textureDimensions(shad)); let uv = (q * vec2f(0.5, -0.5) + 0.5) * sz; let me = c.w;
  let r0 = vec3f(vw.tvp[0].x, vw.tvp[1].x, vw.tvp[2].x); let r1 = vec3f(vw.tvp[0].y, vw.tvp[1].y, vw.tvp[2].y); let r3 = vec3f(vw.tvp[0].w, vw.tvp[1].w, vw.tvp[2].w); let kk = 1.0 / dot(r0, r0); let C = dot(g, p - vw.tpos.xyz); let air = dot(g, g) < 0.5; var A = vec3f(0.0, 0.0, 1.0 / me); var H = me; if (!air) { A = vec3f(dot(g, r0) * kk, dot(g, r1) * kk, dot(g, r3)) / select(C, -1e-4, abs(C) < 1e-4); H = abs(C); }
  let ca = cos(j.x * 6.283); let sa = sin(j.x * 6.283); var rad = 1.6; var bd = 0.0; var bn = 0.0; var s = 0.0; let ns = select(0, 6, taps > 1); gap = 0.0; part = 0.0;
  for (var i = 0; i < ns + taps; i++) { let first = i < ns; var o = vec2f(0.0);
    if (first) { let a = f32(i) * 2.4 + j.y * 6.283; o = vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / 6.0) * 7.0; } else { if (i == ns && ns > 0) { if (bn < 0.5) { return 1.0; } part = bn / 6.0; bd /= bn; gap = me - bd; rad = clamp((me - bd) / bd * 0.024 / me * sz.x * 0.42 * 1.2, 2.2, 16.0); } let m = i - ns; let a = f32(m) * 2.399963; let rr = sqrt((f32(m) + 0.5) / f32(taps)) * rad; let o0 = vec2f(cos(a), sin(a)) * rr; o = vec2f(o0.x * ca - o0.y * sa, o0.x * sa + o0.y * ca); }
    let t = vec2i(clamp(uv + o, vec2f(0.0), sz - 1.0)); let w = 0.05 / max(textureLoad(shad, t, 0), 1e-5); let nd = ((vec2f(t) + 0.5) / sz - 0.5) * vec2f(2.0, -2.0); let iw = A.x * nd.x + A.y * nd.y + A.z; let hi = select(0.0, (1.0 - w * iw) * H, iw > 1e-5); let b = hi > h0;
    if (first) { if (b) { bd += min(w, me * 0.999); bn += 1.0; } } else { s += 1.0 - smoothstep(h0, h0 * 2.6, hi); } } return s / f32(taps);
}
fn ggx(n: vec3f, v: vec3f, l: vec3f, alb: vec3f, rough: f32, metal: f32, soft: f32) -> vec3f { let h = normalize(v + l); let nv = max(dot(n, v), 0.02); let nl = max(dot(n, l), 0.0); let nh = max(dot(n, h), 0.0); let vh = max(dot(v, h), 0.0); let a = max(rough * rough + soft, 0.003); let a2 = a * a; let D = a2 / (PI * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0)); let k = a * 0.5; let G = 1.0 / ((nv * (1.0 - k) + k) * (nl * (1.0 - k) + k) * 4.0); let f0 = mix(vec3f(0.04), alb, metal); let F = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0); return (alb * (1.0 - metal) * (1.0 - F) / PI + F * D * G) * nl; }
// The edge of a torch shadow, exactly: the shadow map only knows splats, and a thin thing made of splats throws a row of dots. Here the way to the torch is felt along the solids themselves, past the place where the map says something stands.
fn edge(p: vec3f, g: vec3f) -> f32 {
  //CAST rough_ = true;
  let a = p + g * 0.012; let v = vw.tpos.xyz - a; let r = length(v); let l = v / r; var t = max(0.012, gap - 0.30);
  //CAST t = max(0.05, gap - 0.20);
  let te = min(r - 0.05, gap + 0.25); var m = 1.0; let tm = 0.5 * (t + te); if (te - t < 1.2) { tn = 0u; gather(a + l * tm, 0.5 * max(te - t, 0.0) + 0.06 + REACH_); } for (var i = 0; i < 9; i++) { if (t > te) { break; } let h = dist(a + l * t); let soft = 0.030 * t / r + 0.0004; m = min(m, h / soft); if (m < -1.0) { break; } t += clamp(abs(h) * 0.92, 0.010 + 0.004 * t, 1.3); } nn = -1;
  //CAST rough_ = false;
  if (t < te && m > -1.0) { /* out of steps: the map has the say */ return min(smoothstep(-1.0, 1.0, m), shE); } return smoothstep(-1.0, 1.0, m); }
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
struct Mem { r: f32, w: vec3f, h: f32, alb: vec3f, n: vec3f, g: vec3f, rough: f32, metal: f32, open: f32, clear: f32, k: u32, ice: f32, lone: f32, wide: bool }
var<private> M: Mem;
fn oct(n: vec3f) -> u32 { let q = n / (abs(n.x) + abs(n.y) + abs(n.z)); return pack2x16snorm(select((1.0 - abs(q.yx)) * select(vec2f(-1.0), vec2f(1.0), q.xy >= vec2f(0.0)), q.xy, q.z >= 0.0)); }
fn tco(u: u32) -> vec3f { let e = unpack2x16snorm(u); var v = vec3f(e, 1.0 - abs(e.x) - abs(e.y)); let t = max(-v.z, 0.0); v.x += select(t, -t, v.x >= 0.0); v.y += select(t, -t, v.y >= 0.0); return normalize(v); }
fn qu(v: f32, m: f32) -> u32 { return u32(sat(v) * m + 0.5); }
fn memA() -> vec4u { let a = sqrt(M.alb); return vec4u(bitcast<u32>(M.r), qu(a.x, 2047.0) | (qu(a.y, 2047.0) << 11u) | (qu(a.z, 1023.0) << 22u), oct(M.n), oct(M.g)); }
fn memB() -> vec2u { return vec2u(qu(M.rough, 255.0) | (qu(M.metal, 31.0) << 8u) | (qu(M.open, 63.0) << 13u) | (qu(M.clear, 255.0) << 19u) | (qu(M.lone, 15.0) << 27u) | (select(0u, 1u, M.wide) << 31u), (M.k & 0xfffffu) | (qu(M.ice, 15.0) << 20u) | (qu(M.h * 10.0 + 0.5, 255.0) << 24u)); }
fn memOf(a: vec4u, b: vec2u) { let q = vec3f(f32(a.y & 2047u) / 2047.0, f32((a.y >> 11u) & 2047u) / 2047.0, f32(a.y >> 22u) / 1023.0); M.alb = q * q; M.n = tco(a.z); M.g = tco(a.w); M.rough = f32(b.x & 255u) / 255.0; M.metal = f32((b.x >> 8u) & 31u) / 31.0; M.open = f32((b.x >> 13u) & 63u) / 63.0; M.clear = f32((b.x >> 19u) & 255u) / 255.0; M.lone = f32((b.x >> 27u) & 15u) / 15.0; M.wide = (b.x >> 31u) == 1u; M.k = b.y & 0xfffffu; M.ice = f32((b.y >> 20u) & 15u) / 15.0; M.h = (f32(b.y >> 24u) / 255.0 - 0.5) * 0.1; }
fn reach1() -> f32 { return select(vw.px.w, max(vw.px.w, vw.fwd.w), M.wide); }
// what the splats said, s, put right by what was found
fn wear(s0: Px) -> Px { var s = s0; let f1 = reach1(); let k = 1.0 - smoothstep(f1 * 0.7, f1, M.r); s.r = M.r; s.g = M.g; s.p = M.w + M.g * M.h; s.alb = mix(s.alb, M.alb, k); s.rough = mix(s.rough, M.rough, k); s.metal = mix(s.metal, M.metal, k); s.n = normalize(mix(s.n, M.n, k) + vec3f(1e-6));
  //CAST if (M.k > 0u) { bodyK_ = M.k; bodyA_ = s.alb; bodyC_ = M.clear * k; s.alb *= 1.0 - bodyC_; s.ao *= mix(1.0, M.open, k); }
  return s; }
fn lastPx(p: vec3f, sz: vec2f) -> vec2f { let v = p - vw.le.xyz; let z = dot(v, vw.lf.xyz); if (z < 0.01) { return vec2f(-9.0); } return (vec2f(dot(v, vw.lr.xyz) / (z * vw.lr.w), -dot(v, vw.lu.xyz) / (z * vw.lu.w)) * 0.5 + 0.5) * sz; }
fn nowPx(p: vec3f) -> vec2f { let v = p - vw.eye.xyz; let z = dot(v, vw.f0.xyz); if (z < 0.01) { return vec2f(-99.0); } return (vec2f(dot(v, vw.right.xyz) / (z * vw.right.w), -dot(v, vw.up.xyz) / (z * vw.up.w)) * 0.5 + 0.5) / vw.px.xy; }
var<private> mA: vec4u; var<private> mB: vec2u; var<private> mO: vec2f;
// Is the surface of this pixel (s: what the splats say) known from the last picture? 0: no. 1: M holds it, and mO says where in the pixel it lies. 2: so it was, but something nearer may have come before it since: that is to be felt for
fn recall(c: vec2i, s: Px) -> u32 {
  if (vw.le.w < 0.5 || vw.turn.x < 0.0) { return 0u; } let b = vec2u(c) / 8u; let mine = (((b.x & 1u) * 2u) ^ ((b.y & 1u) * 3u)) + 4u * ((b.x / 2u + b.y / 2u) & 1u) + 8u * (b.y / 4u & 1u); if (mine % u32(vw.turn.w) == u32(vw.turn.x)) { return 0u; }
  let me = vec2f(c) + 0.5; let q0 = me * vw.px.xy * 2.0 - 1.0; let d = normalize(vw.f0.xyz + vw.right.xyz * q0.x * vw.right.w - vw.up.xyz * q0.y * vw.up.w); let sz = vec2f(textureDimensions(om0)); var r = s.r; var o = vec2f(0.0); var best = 0.75; var at = vec2i(-1); var was = vec2i(-1); var R = 0.0; var W = vec3f(0.0);
  for (var i = 0; i < 4; i++) { let q = floor(lastPx(vw.eye.xyz + d * r, sz) - o); if (any(q < vec2f(0.0)) || any(q >= sz)) { break; } let k = vec2i(q); if (all(k == was)) { break; } was = k; let z = bitcast<f32>(textureLoad(om0, k, 0).x); if (z <= 0.0) { break; } o = unpack2x16snorm(textureLoad(om2, k, 0).x) * 2.0;
    let u = (q + 0.5 + o) / sz * 2.0 - 1.0; let w = vw.le.xyz + normalize(vw.lf.xyz + vw.lr.xyz * u.x * vw.lr.w - vw.lu.xyz * u.y * vw.lu.w) * z; let e = nowPx(w) - me; let m = max(abs(e.x), abs(e.y)); r = distance(w, vw.eye.xyz); if (m < best) { best = m; at = k; mO = e; W = w; R = r; } if (m < 0.5) { break; } }
  if (at.x < 0) { return 0u; }
  // something nearer may have moved before it since: how far (in pixels) things at two distances have shifted against each other
  let lat = length(cross(d, vw.eye.xyz - vw.le.xyz)) / vw.px.z; mA = textureLoad(om0, at, 0); mB = textureLoad(om1, at, 0).xy; let g = tco(mA.w); var doubt = (R - s.r) * abs(dot(g, d)) > 0.04 && lat * (1.0 / s.r - 1.0 / R) > 0.5;
  if (!doubt && lat > 0.05) { var rr = 1e9; for (var i = 0; i < 8; i++) { let a = f32(i) * 2.399963; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * (2.0 + f32(i) * 0.9)), vec2i(0), vec2i(textureDimensions(ga)) - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { rr = min(rr, textureLoad(gc, q, 0).w / w); } } doubt = rr < R - 0.10 && lat * (1.0 / rr - 1.0 / R) > 0.5; }
  if (vw.lf.w > 0.5 && (mB.y & 0xfffffu) > 0u) { return 0u; }
  mA.x = bitcast<u32>(R); memOf(mA, mB); M.r = R; M.w = W; if (R > reach1()) { return 0u; } return select(1u, 2u, doubt); }
// Close to the eye, the short way: the splat's depth is a good first guess, so the surface is found by stepping back and forth along the line of sight, and its fine shape is asked for along the surface only.
fn closerB(s0: Px, d: vec3f, c: vec2i, had: f32) -> Px {
  M.r = 0.0; still_ = false; Q_ = c; var wide = false; var s = s0; if (!s.ok) { let r = around(c, 0.0); if (r > 1e8) { return s; } Q_ = nearestPx(c, r); s = fetch(Q_, d); if (s.metal < -0.2 && fld.dim.w == 0u) { return s0; } s.r = r; s.p = vw.eye.xyz + d * r; if (fld.dim.w == 0u && r > vw.px.w) { return s0; } } if (s.r > max(vw.px.w, vw.fwd.w)) { return s; }
  // a hard pressed card asks the rock only near the eye; what has grown there (vw.fwd.w: how far) keeps its true shape, or it looks like plastic with a soft rim
  let only = s.r > vw.px.w; var far1 = vw.px.w; if (only) { far1 = vw.fwd.w; }
  let r0 = s.r; var t = max(s.r - 0.012, 0.03); tn = 0u; if (s0.ok && TRY != 4u) { let at = (u32(c.x) / 8u + u32(c.y) / 8u * ((textureDimensions(ga).x + 7u) / 8u)) * 64u; if (tl[at] < 64u) { tn = at + 1u; nn = i32(tl[at]); } } if (tn == 0u) { gather(vw.eye.xyz + d * s.r, 0.11 + REACH_); } var far = false;
  // a thin thing right beside this pixel may have too few splats to cover it here: then the walk begins in front of it
  var rS = -1.0; let tn0 = tn; let nn0 = nn;
  // had: what was seen here before lies so far off. Then it is only felt whether something has come before it
  if (s0.ok) { var rr = 1e9; if (had > 0.0) { rr = s.r; } var rq = c; for (var i = 0; i < 8; i++) { let a = f32(i) * 2.399963; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * (2.0 + f32(i) * 0.9)), vec2i(0), vec2i(textureDimensions(ga)) - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { let z = textureLoad(gc, q, 0).w / w; if (z < rr) { rr = z; rq = q; } } }
    if (rr < s.r - 0.10 || had > 0.0) { rS = rr; t = max(rr - 0.05, 0.03); let at = (u32(rq.x) / 8u + u32(rq.y) / 8u * ((textureDimensions(ga).x + 7u) / 8u)) * 64u; if (tl[at] < 64u) { tn = at + 1u; nn = i32(tl[at]); } else { tn = 0u; nn = -1; } } }
  let e = max(r0 * vw.px.z * 1.5, 0.003);
  var ph = 0; var g = vec3f(0.0); var pt = 0.0; var pv = 0.0; var v0 = 0.0; var hh = Hit(0.0, 0u, 0u, vec2f(0.0), vec3f(0.0), vec3f(0.0));
  var graze = false; var past = false;
  //CAST var cd1 = 1e3; var cr1 = 1e3; var ck1 = 0u;
  for (var i = 0; i < 64; i++) { if (ph == 0 && had > 0.0 && t > min(rS + 0.09, had - 0.02)) { still_ = true; return s; } if (ph == 0 && rS > 0.0 && t > rS + 0.09) { rS = -1.0; t = max(r0 - 0.012, t); tn = tn0; nn = nn0; pt = t; pv = 1e9; } var q = vw.eye.xyz + d * t; if (ph > 0) { q = s.p; q[ph - 1] += e; } let H = map(q); let v = H.d;
    //CAST if (i == 0) { if (castD_ < 0.05 + t * 0.01) { far1 = max(far1, vw.fwd.w); wide = true; } else if (only && had <= 0.0) { return s; } }
    //CAST if (ph == 0) { cd1 = castD_ - v; ck1 = castK_; cr1 = castR_; }
    // how near counts as met: half a pixel. With more, whatever a line of sight only passes gets a flat rim as wide as that. Just under the surface, or when the steps run out on the way in, more will do
    if (ph == 0 && v < 0.06) { graze = true; } let most = select(12, 28, graze); var tol = max(0.0004, t * vw.px.z * 0.5); if (i >= 3 && v < 0.0) { tol = max(tol, select(0.0025, 0.02, i >= most)); } else if (i >= 1 && pv < 1e8 && v < pv && (pv - v) > 0.7 * (t - pt)) { tol = max(tol, 0.005); } else if (i >= 2 && v < pv) { tol = max(tol, select(0.0025, 0.02, i >= most)); }

    if (ph == 0) { if (abs(v) < tol) { ph = 1; hh = H; v0 = v; if (abs(t - r0) > 0.06) { let qz = nearestPx(c, t); let z = fetch(qz, d); if (z.ok) { s = z; Q_ = qz; } } s.r = t; s.p = q; continue; }
      var st = v; let dv = v - pv; if (i > 0 && pv < 1e8 && abs(dv) > 1e-6) { let w = -v * (t - pt) / dv; if (w * v > 0.0) { let m = select(3.0 * abs(v), min(12.0 * abs(v), 0.03 + abs(v)), TRY != 0u); st = clamp(w, -m, m); } else if (v > 0.0) { st = v * 1.6 + 0.002; } } st = clamp(st, -0.05, 1.3); let gone = !past && v > 0.02 && v > pv && t > r0; pt = t; pv = v; t += st; /* past the thing it only grazed: on to just before what the splats show behind it */ if (gone) { past = true; let rb = around(c, r0 + 0.08); if (rb < far1 * 1.2 && rb - 0.06 > t) { t = rb - 0.06; pv = 1e9; } } if (!far && rS < 0.0 && abs(t - r0) > 0.06) { far = true; nn = -1; } if (t > far1 * 1.3 || t < 0.02 || i > most) { break; } }
    else { g[ph - 1] = v - v0; ph++; if (ph == 4) { break; } } }
  nn = -1; if (ph == 0 && had > 0.0) { still_ = true; return s; } if (ph == 0) { var r = around(c, r0 + 0.08); for (var i = 0; i < 2; i++) { if (r > 1e8) { break; } Q_ = nearestPx(c, r); let z = fetch(Q_, d); if (z.ok && (z.r > far1 || z.metal < -0.2 || fld.dim.w != 0u || t < far1 * 1.3)) { return z; } r = around(c, far1); } // leaves are no solids: the walk along the line of sight cannot have met them
    if (fld.dim.w == 0u && t > far1 * 1.3) { s.ok = false; } return s; } if (ph != 4) { return s; }
  let ng = normalize(g + vec3f(1e-9)); s.g = ng; let on = s.p; let m3 = tb(ng); let e2 = max(s.r * vw.px.z, 0.0006); var mm = vec3f(0.0); var h = hh;
  //CAST castD_ = cd1 + hh.d; castK_ = ck1; castR_ = cr1;
  for (var i = 0; i < 3; i++) { var q = s.p; if (i > 0) { q += m3[i - 1] * e2; } let L = local(hh, q); if (i == 0) { h = L; } mm[i] = scene_micro(q, ng, L); if (i == 0 && abs(v0 - mm.x) > 0.04) { return s; } }
  let p = s.p + ng * (mm.x - v0); s.p = p; FOOT_ = s.r * vw.px.z; var n = normalize(ng - (m3[0] * (mm.y - mm.x) + m3[1] * (mm.z - mm.x)) / e2); if (TRY == 3u) { s.n = n; return s; }
  //CAST if (h.mat >= CASTS) { n = castN(h.mat & 0x7fffffffu, p, n, FOOT_); }
  let m = scene_material(p, n, ng, h, Ctx(sat(s.bend), sat(-s.bend), s.sky, 0.0)); if (max(m.glow.x, max(m.glow.y, m.glow.z)) > 0.02) { return s; }
  /* clear ice has melted smooth: the slope over some cells, else every one of them would bend the light its own way */
  //CAST if (h.mat >= CASTS && mixI_ * castC_ > 0.3) { let k = h.mat & 0x7fffffffu; n = castN(k, p, n, castCell(k) * 4.0); }
  M = Mem(s.r, on, mm.x - v0, clamp(m.albedo, vec3f(0.0), vec3f(1.0)), n, ng, clamp(m.rough, 0.04, 1.0), sat(m.metal), 1.0, 0.0, 0u, mixI_, 1.0, wide);
  //CAST M.lone = sat((castR_ - castD_) / 0.005); if (h.mat >= CASTS) { M.clear = castC_; M.k = (h.mat & 0x7fffffffu) + 1u; M.open = castOpen(h.mat & 0x7fffffffu, p, n); }
  return wear(s); }
fn closer(s0: Px, d: vec3f, c: vec2i, had: f32) -> Px { if (s0.ok && s0.metal < -0.2) { return s0; } if (TRY == 2u) { return s0; } return closerB(s0, d, c, had); }
// something far off that is seen through a hole among splats close by: then most of what lies round it is much nearer
fn holed(c: vec2i, r: f32) -> bool { var n = 0; let sz = vec2i(textureDimensions(ga)) - 1; let most = min(r * 0.6, max(vw.px.w, vw.fwd.w)); for (var i = 0; i < 12; i++) { let a = f32(i) * 2.399963; let q = clamp(c + vec2i(vec2f(cos(a), sin(a)) * (3.0 + f32(i) * 1.5)), vec2i(0), sz); let w = textureLoad(ga, q, 0).w; if (w > 0.004 && textureLoad(gc, q, 0).w < most * w) { n++; } if (i == 3 && n < 2) { return false; } } return n > 7; }
var<private> still_: bool; // closer() found that what was seen here before is still what is seen
var<private> Q_: vec2i; // the pixel whose splats closer() took in the end
var<workgroup> wn: atomic<u32>; var<workgroup> wat: u32;
// first every pixel looks whether its surface is known; the others are put on a list, square by square, so that the card's lanes are all busy with the long way
@compute @workgroup_size(8, 8) fn known(@builtin(global_invocation_id) g: vec3u, @builtin(local_invocation_index) li: u32) {
  EYE = vw.eye.xyz; let c = vec2i(g.xy); var k = 0xffffffffu; var had = 0.0;
  if (all(g.xy < textureDimensions(ga))) { let s = fetch(c, ray(vec2f(c) + 0.5)); var A = vec4u(0u); var B = vec2u(0u); var o = vw.turn.yz;
    let deep = s.ok && s.metal > -0.2 && s.r > max(vw.px.w, vw.fwd.w); if (!(s.ok && (s.metal < -0.2 || deep)) || (deep && fld.dim.w == 1u && holed(c, s.r))) { var w = 0u; if (s.ok && !deep) { w = recall(c, s); } if (w > 0u) { A = mA; B = mB; o = mO; } if (w != 1u) { if (w == 2u) { had = M.r; } k = atomicAdd(&wn, 1u); } }
    textureStore(nm0, c, A); textureStore(nm1, c, vec4u(B, 0u, 0u)); textureStore(nm2, c, vec4u(pack2x16snorm(o * 0.5), 0u, 0u, 0u)); }
  workgroupBarrier(); if (li == 0u) { let n = atomicLoad(&wn); if (n > 0u) { let at = atomicAdd(&argsW[3], n); wat = at; atomicMax(&argsW[0], (at + n + 63u) / 64u); } } workgroupBarrier(); if (k != 0xffffffffu) { todo[(wat + k) * 2u] = g.x | (g.y << 16u); todo[(wat + k) * 2u + 1u] = bitcast<u32>(had); } }
// what is not known is traced. x = 0: no surface was met; then y says what to show: 0 the splats of this pixel, 1 nothing, else those of another pixel (bits 1 to 15 and 16 to 30), z: how far off, w: which way it faces
@compute @workgroup_size(64) fn sought(@builtin(global_invocation_id) g: vec3u) {
  if (g.x >= argsR[3]) { return; } EYE = vw.eye.xyz; let u = todo[g.x * 2u]; let c = vec2i(vec2u(u & 0xffffu, u >> 16u)); let d = ray(vec2f(c) + 0.5); var s = fetch(c, d); let deep = s.ok && s.metal > -0.2 && s.r > max(vw.px.w, vw.fwd.w); if (deep) { s.ok = false; } s = closer(s, d, c, bitcast<f32>(todo[g.x * 2u + 1u])); if (still_ || (deep && M.r <= 0.0)) { return; } textureStore(nm2, c, vec4u(pack2x16snorm(vw.turn.yz * 0.5), 0u, 0u, 0u));
  if (M.r > 0.0) { textureStore(nm0, c, memA()); textureStore(nm1, c, vec4u(memB(), 0u, 0u)); } else if (!s.ok) { textureStore(nm0, c, vec4u(0u, 1u, 0u, 0u)); } else { textureStore(nm0, c, vec4u(0u, 0x80000000u | (u32(Q_.x) << 1u) | (u32(Q_.y) << 16u), bitcast<u32>(s.r), oct(s.g))); } }
// what was found on this pixel's line of sight, d
fn found(s0: Px, d: vec3f, c: vec2i) -> Px {
  let a = textureLoad(om0, c, 0); var s = s0; if (a.x == 0u) { if (a.y == 0u) { return s; } if (a.y == 1u) { s.ok = false; return s; } s = fetch(vec2i(vec2u((a.y >> 1u) & 0x7fffu, (a.y >> 16u) & 0x7fffu)), d); s.r = bitcast<f32>(a.z); s.p = vw.eye.xyz + d * s.r; s.g = tco(a.w); return s; }
  memOf(a, textureLoad(om1, c, 0).xy); M.r = bitcast<f32>(a.x); let q = (vec2f(c) + 0.5 + unpack2x16snorm(textureLoad(om2, c, 0).x) * 2.0) * vw.px.xy * 2.0 - 1.0; M.w = vw.eye.xyz + normalize(vw.f0.xyz + vw.right.xyz * q.x * vw.right.w - vw.up.xyz * q.y * vw.up.w) * M.r;
  if (!s.ok || abs(M.r - s.r) > 0.06) { let z = fetch(nearestPx(c, M.r), d); if (z.ok) { s = z; } } s.ok = true; mixI_ = M.ice;
  //CAST castD_ = 0.0; castR_ = M.lone * 0.005;
  return wear(s); }
fn radiance(s: Px, d: vec3f, j: vec3f, full: bool) -> vec3f {
  let v = -d; var n = s.n; let leaf = s.metal < -0.2; let thru = select(0.0, sat(s.bend * 0.5 + 0.5), leaf); let metal = max(s.metal, 0.0); if (leaf && dot(n, v) < 0.0) { n = -n; } if (dot(n, v) < 0.02) { n = normalize(n + v * (0.04 - dot(n, v))); } var L = s.alb * s.irr / PI; let h0 = 0.009 + s.r * 0.003;
  if (vw.torch.w > 0.0) { let t = torchAt(s.p); if (t.w > 1e-5) { var sh = shE; if (!full) { sh = lit(s.p, s.g, h0, j.xy, 5); } let near = (1.0 - sh) * exp(-gap * 2.6) * 0.48 * mix(s.ao, 1.0, 0.35); // a nook in a lit wall gets light from the wall round it
    L += ggx(n, v, t.xyz, s.alb, s.rough, metal, 0.002) * vw.torch.rgb * t.w * sh + s.alb * s.alb / PI * near * vw.torch.rgb * t.w + s.alb / PI * thru * max(-dot(n, t.xyz), 0.0) * vw.torch.rgb * t.w; }
    var B = vec3f(0.0); var S = vec3f(0.0); let R = reflect(d, n); for (var i = 0u; i < 96u; i++) { let q = bnc[i]; if (q.p.w <= 0.0) { continue; } let w = q.p.xyz - s.p; let r2 = dot(w, w); let l = w / sqrt(r2 + 1e-5); let g = max(dot(-l, q.n.xyz), 0.0) / (r2 + 0.16); B += q.c.rgb * (max(dot(n, l), 0.0) * 0.92 + 0.08) * g; if (full) { let a = s.rough * s.rough + 0.10; let k = max(dot(R, l), 0.0); S += q.c.rgb * g * exp((k - 1.0) / (a * a)) / (a * a) * 0.10; } }
    L += B * s.alb * (1.0 - metal) * s.ao / PI * 1.45; let F = mix(vec3f(0.04), s.alb, metal); L += S * (F + (1.0 - F) * pow(1.0 - max(dot(n, v), 0.0), 5.0)) * s.ao; }
  if (full) { L += s.alb * scene_lit(s.p, n, vw.misc.w) * s.ao / PI; for (var i = 0u; i < u32(vw.misc.y); i++) { let q = lights[i]; let sun = q.kind == 3u; let w = select(q.pos - s.p, -q.dir * 60.0, sun); let r = length(w); if (sun) { let c = max(dot(n, w / r), 0.0); if (c > 0.0) { L += ggx(n, v, w / r, vec3f(0.0), max(s.rough, 0.06), 0.0, q.radius) * q.color * sat(lum(s.irr) / max(lum(q.color) * c, 1e-3) * 1.6 - 0.5); } continue; } if (r > q.reach) { continue; } let e = lum(s.irr); if (e < 1e-4) { break; } let l = w / r; let sp = ggx(n, v, l, vec3f(0.0), s.rough, 0.0, q.radius / r * 0.5); L += sp * q.color / (4.0 * PI * (r * r + 0.01)) * sat(e * 4.0 * PI * r * r / max(lum(q.color), 1e-3) * 1.5); } }
  return L;
}
// sand and stone close over the water are damp: it creeps up in them, farther here than there
fn moist(s0: Px) -> Px { var s = s0; if (wu.org.w == 0 || s.r > 16.0 || s.metal < -0.2) { return s; } var c = vec2i(floor(s.p.xz / WD)); var b = wvBed(c); if (b.w < 0.5) { c = vec2i(floor((s.p.xz + s.g.xz * 0.35) / WD)); b = wvBed(c); if (b.w < 0.5) { return s; } } let H = s.p.y - b.y - wsa[wvAt(c)].x; if (H < -0.05 || H > 0.30) { return s; } let up = 0.035 * exp2(1.6 * gn(s.p * 2.3) + 0.8 * gn(s.p * 9.0)); let k = 1.0 - smoothstep(up * 0.35, up * 1.4, H); if (k <= 0.0) { return s; } let ice = smoothstep(0.0, 0.06, s.alb.b - s.alb.r); s.alb *= mix(1.0, mix(0.45, 0.92, ice), k); /* wet stone shines, wet sand hardly */ s.rough = mix(s.rough, clamp(s.rough * 0.8, 0.30, 0.78), k * k); return s; }
// how much brighter than under smooth water: layer l of the net of light over place q of the surface
fn netAt(l: i32, q: vec2f) -> f32 { let p = (q - wu.net.xy) / wu.net.z - 0.5; let c = vec2i(floor(p)); if (any(c < vec2i(1)) || any(c >= vec2i(CN - 2))) { return 1.0; } let f = p - floor(p); let k = u32(c.x) + u32(CN) * (u32(c.y) + u32(CN) * u32(l)); let e = vec2f(c) / f32(CN); let rim = smoothstep(0.0, 0.08, min(min(e.x, e.y), 1.0 - max(e.x, e.y)));
  return mix(1.0, min(mix(mix(f32(wcs[k]), f32(wcs[k + 1u]), f.x), mix(f32(wcs[k + u32(CN)]), f32(wcs[k + u32(CN) + 1u]), f.x), f.y) / 256.0, 7.0), rim); }
fn netOf(q: vec2f, h: f32, first: i32, n: i32, steps: vec4f) -> f32 { if (h < steps[0]) { return mix(1.0, netAt(first, q), h / steps[0]); } for (var i = 1; i < n; i++) { if (h < steps[i]) { return mix(netAt(first + i - 1, q), netAt(first + i, q), log(h / steps[i - 1]) / log(steps[i] / steps[i - 1])); } } return netAt(first + n - 1, q); }
// the lamp's light that the water throws up against walls and roof: it comes from the lamp's mirror image, as much of it as water mirrors at that angle, and the waves gather it into moving nets
fn thrown(s: Px, v: vec3f, j: vec3f) -> vec3f { if (wu.org.w == 0 || wu.net.w < 0.5 || vw.torch.w <= 0.0) { return vec3f(0.0); } let T = vw.tpos.xyz; var b = wvBed(vec2i(floor(s.p.xz / WD))); if (b.w < 0.5) { b = wvBed(vec2i(floor(mix(s.p.xz, T.xz, 0.5) / WD))); } if (b.w < 0.5) { b = wvBed(vec2i(floor(mix(s.p.xz, T.xz, 0.25) / WD))); } if (b.w < 0.5) { b = wvBed(vec2i(floor(mix(s.p.xz, T.xz, 0.8) / WD))); } if (b.w < 0.5) { return vec3f(0.0); } var w: vec2f; var y = b.y;
  for (var i = 0; i < 2; i++) { let H = s.p.y - y; let a = T.y - y; if (H < 0.01 || H > 9.0 || a < 0.05) { return vec3f(0.0); } w = T.xz + (s.p.xz - T.xz) * a / (a + H); let q = wvBed(vec2i(floor(w / WD))); if (q.w < 0.5) { return vec3f(0.0); } y = q.y; }
  let W = vec3f(w.x, y, w.y); let l = normalize(W - s.p); if (dot(s.n, l) <= 0.0) { return vec3f(0.0); } let q = waveAt(w); let wet = smoothstep(0.002, 0.02, q.deep); if (wet <= 0.0) { return vec3f(0.0); } let t = torchAt(W); let d = distance(W, T) + distance(W, s.p); let F = 0.02 + 0.98 * pow(1.0 - max(t.y, 0.0), 5.0); let r = distance(W, T); let E = t.w * (r * r + 0.02) / (d * d + 0.02) * F * wet; let on = smoothstep(0.0003, 0.0010, E * vw.torch.r); if (on <= 0.0) { return vec3f(0.0); }
  // does the water see this place? Its own shadow picture, taken from the lamp's mirror image, knows
  let k = wu.mir * vec4f(s.p + s.g * 0.02, 1.0); if (k.w < 0.05) { return vec3f(0.0); } let sz = vec2f(textureDimensions(shaw)); let uv = (k.xy / k.w * vec2f(0.5, -0.5) + 0.5) * sz; if (any(uv < vec2f(3.0)) || any(uv > sz - 4.0)) { return vec3f(0.0); } var sees = 0.0; for (var i = 0; i < 5; i++) { let a = f32(i) * 2.4 + j.x * 6.283; let e = vec2i(uv + vec2f(cos(a), sin(a)) * sqrt(f32(i) * 0.25 + 0.1) * 1.8); sees += 0.2 * smoothstep(-0.10 - 0.02 * k.w, -0.04 - 0.012 * k.w, 0.05 / max(textureLoad(shaw, e, 0), 1e-5) - k.w); } if (sees <= 0.0) { return vec3f(0.0); }
  let near = max(s.metal, 0.0); return ggx(s.n, v, l, s.alb, s.rough, near, 0.004) * vw.torch.rgb * E * on * netOf(w, s.p.y - y, 0, 4, vec4f(0.25, 0.8, 2.0, 5.0)) * lit(W, vec3f(0.0, 1.0, 0.0), 0.03, j.xy, 4) * sees; }
// how far behind what the picture shows a place in space lies (x; -2: not in the picture, -1: nothing known there), and where in the picture it is
fn mirrored(q: vec3f) -> vec3f { let k = vw.vp * vec4f(q, 1.0); if (k.w < 0.05) { return vec3f(-2.0, 0.0, 0.0); } let uv = (k.xy / k.w * vec2f(0.5, -0.5) + 0.5) / vw.px.xy; if (any(uv < vec2f(0.0)) || any(uv >= 1.0 / vw.px.xy)) { return vec3f(-2.0, 0.0, 0.0); } let zw = textureLoad(ga, vec2i(uv), 0).w; if (zw <= 0.004) { return vec3f(-1.0, uv); } return vec3f(distance(q, vw.eye.xyz) - textureLoad(gc, vec2i(uv), 0).w / zw, uv); }
@fragment fn fs(@builtin(position) fp: vec4f) -> @location(0) vec4f {
  EYE = vw.eye.xyz; let c = vec2i(fp.xy); let d = ray(fp.xy); let j = h33(vec3f(fp.xy, vw.misc.x)); var s = fetch(c, d); var L = vec3f(0.0); var far = 60.0; if (s.ok) { far = s.r; }
  var none = !s.ok; let T0 = vw.misc.w; 
  // water or glass lies between us and what we see
  var wt = far; var wW = 900.0; var iW = -1; var wi = -1; var pi = -1;  if (none) { wt = 900.0; }
  if (abs(d.y) > 1e-4) { for (var i = 0u; i < u32(vw.misc.z); i++) { let w = waters[i]; let amp = max(w.flow - 1.0, 0.0) * 0.45; let up = select(0.0, amp * 2.0 + 0.04, amp > 0.0); let tm = (w.level - vw.eye.y) / d.y; var t = (w.level + up - vw.eye.y) / d.y; if (up > 0.0 && t < 0.03) { t = 0.03; } if ((w.mask.w & 0xffffu) > 0u) { t = wetSlope(w, vw.eye.xyz, d, max(wt, wW)); }
    if (amp > 0.0 && tm > 0.0 && t < wt) { let x0 = vw.eye.xyz + d * min(tm, wt); seaD_ = vec3f(50.0, 0.0, 0.0); seaO_ = x0.xz; if (min(tm, wt) < 90.0) { var q3 = vec3f(0.0); for (var k = 0; k < 3; k++) { var q = vec3f(x0.x, w.level, x0.z); if (k == 1) { q.x += 0.25; } else if (k == 2) { q.z += 0.25; } q3[k] = min(dist(q), 50.0); } seaD_ = vec3f(q3.x, (q3.yz - q3.x) / 0.25); }
      let t1 = (w.level - up - vw.eye.y) / d.y; let n = 24; var pt = t; var ph = 1.0; for (var k = 0; k <= n; k++) { let q = t + (t1 - t) * f32(k) / f32(n); let x = vw.eye.xyz + d * q; let h = x.y - w.level - swell(x.xz, T0, amp, q * vw.px.z).x; if (h < 0.0) { t = mix(pt, q, ph / max(ph - h, 1e-5)); break; } pt = q; ph = h; } }
    if (t > 0.03 && (t < wt || t < wW)) { var q = vw.eye.xyz + d * t; /* moving water stands higher or lower here than at rest */ if (w.flow <= 1.0 && t < 14.0) { let e = waveAt(q.xz); if (e.ok && abs(e.rest - q.y) < 0.08) { t = max(t + clamp(e.e / d.y, -0.5, 0.5), 0.031); q = vw.eye.xyz + d * t; } } if (wetTop(wetCell(w, q.xz))) { if (t < wW) { wW = t; iW = i32(i); } if (t < wt) { wt = t; wi = i32(i); } } } } }
  // What lies on the water, and from it where the bent sight line ends below. The fine detail is asked for once only (each call of closer() is a whole copy of the scene's surfaces to the driver).
  var n = vec3f(0.0, 1.0, 0.0); var F0 = 0.02; var rough = 0.05; var wash = vec3f(0.0); var cover = 0.0; var sig = 0.0; var crest = 0.0; var froth = 1.0; var wv: Wave; wv.ok = false; var c1 = c; var d1 = d;
  if (wi >= 0) { let p = vw.eye.xyz + d * wt; let w = waters[wi]; if (w.flow <= 1.0) { wv = waveAt(p.xz); wv.ok = wv.ok && abs(wv.rest + wv.e - p.y) < 0.15; } let T = T0 * 0.35 * w.flow; let f1 = keepw(wt, 0.32); let f2 = keepw(wt, 0.07); var dn = vec2f(gn(vec3f(p.xz * 3.1, T)), gn(vec3f(p.xz * 3.1, T + 9.0))) * 0.012 * w.flow * f1 + vec2f(gn(vec3f(p.xz * 14.0, T * 2.0)), gn(vec3f(p.xz * 14.0, T * 2.0 + 9.0))) * 0.010 * w.flow * f2;
      // running water: its surface slopes, and small waves travel down it; two drifts take turns, so that none is drawn out for ever
      if (wv.ok) { dn = wv.g + rippled(p.xz, wv.v, wv.deep, T0, keepw(wt, 0.18), keepw(wt, 0.06)) + shimmer(p.xz, T0, f1, f2);
        // froth lies on it in flecks and strings that go with it
        if (wv.froth > 0.02) { let h0 = fract(T0 * 0.5); let h1 = fract(T0 * 0.5 + 0.5); let a = p.xz - wv.v * (h0 - 0.5) * 2.0; let b = p.xz - wv.v * (h1 - 0.5) * 2.0 + 5.3; let fa = 0.6 * gn(vec3f(a * 9.0, 3.0)) + 0.5 * gn(vec3f(a * 31.0, 5.0)) * keepw(wt, 0.03) + 0.3 * gn(vec3f(a * 90.0, 7.0)) * keepw(wt, 0.011); let fb = 0.6 * gn(vec3f(b * 9.0, 3.0)) + 0.5 * gn(vec3f(b * 31.0, 5.0)) * keepw(wt, 0.03) + 0.3 * gn(vec3f(b * 90.0, 7.0)) * keepw(wt, 0.011); let m = mix(fa, fb, abs(h0 * 2.0 - 1.0)); cover = smoothstep(0.50, 0.85, wv.froth * 1.05 - 0.12 + m * 1.5) * 0.8 * smoothstep(0.02, 0.15, wv.froth); froth = 0.75 + 0.5 * m; } }
      else if ((w.mask.w & 0xffffu) > 0u) { let e = 0.2; let o = wetUp(w, p.xz); let g = vec2f(wetUp(w, p.xz + vec2f(e, 0.0)) - o, wetUp(w, p.xz + vec2f(0.0, e)) - o) / e; let sl = length(g); let run = 0.30 + smoothstep(0.004, 0.05, sl) * (0.4 + min(sl * 2.0, 0.8)); { let to = g / max(sl, 0.004); let h0 = fract(T0 * 0.6); let h1 = fract(T0 * 0.6 + 0.5); let k = abs(h0 * 2.0 - 1.0); let k1 = keepw(wt, 0.18); let k2 = keepw(wt, 0.06); let a = p.xz + to * h0 * 0.5; let b = p.xz + to * h1 * 0.5 + 3.7;
        dn += g * 0.6 + run * mix(vec2f(gn(vec3f(a * 5.5, 1.0)), gn(vec3f(a * 5.5, 5.0))) * 0.075 * k1 + vec2f(gn(vec3f(a * 17.0, 2.0)), gn(vec3f(a * 17.0, 7.0))) * 0.05 * k2, vec2f(gn(vec3f(b * 5.5, 1.0)), gn(vec3f(b * 5.5, 5.0))) * 0.075 * k1 + vec2f(gn(vec3f(b * 17.0, 2.0)), gn(vec3f(b * 17.0, 7.0))) * 0.05 * k2, k); } }
      if (w.flow > 1.0) { let amp = (w.flow - 1.0) * 0.45; let foot = wt * vw.px.z * sqrt(max(wt / max(vw.eye.y - w.level, 0.4), 1.0)); let sea = swell(p.xz, T0, amp, foot); let wind = vec2f(0.94, 0.34) * T0; var fine = vec2f(0.0); var a = 0.055; var f = 2.6; for (var k = 0; k < 4; k++) { let kp = keepw(foot / vw.px.z, 0.8 / f); let q = p.xz * f - wind * (0.5 + 0.28 * f32(k)) * sqrt(f) + f32(k) * 7.7; fine += vec2f(gn(vec3f(q, T0 * 0.5 + f32(k))), gn(vec3f(q.yx + 31.0, T0 * 0.5))) * a * kp; seaV_ += a * a * 0.35 * (1.0 - kp * kp); a *= 0.80; f *= 2.3; }
        dn = sea.yz + fine * smoothstep(0.0, 0.4, shoreD(p.xz)) * min(0.45 + amp * 2.2, 1.3); sig = sqrt(seaV_) * min(0.45 + amp * 2.2, 1.3); rough = pow(0.00003 + 2.0 * sig * sig * 0.5, 0.25); crest = max(sea.x / max(amp, 0.02), 0.0);
        // foam: a net of threads that closes to white where it is thick and tears open as it ages
        var fo = sat(sea.w); if (fo > 0.01) { let q = p.xz + 0.16 * vec2f(gn(vec3f(p.xz * 1.7, T0 * 0.13)), gn(vec3f(p.zx * 1.7, 5.0 + T0 * 0.13))); let c1 = cells(vec3f(q * 3.1, T0 * 0.10)); let near = keepw(wt, 0.10); var net = 1.0 - smoothstep(fo * 0.16, fo * 0.16 + 0.10, c1.y); if (near > 0.01) { let c2 = cells(vec3f(q * 15.0, T0 * 0.16 + 9.0)); net = max(net * (0.55 + 0.45 * smoothstep(0.02 + 0.3 * fo, 0.0, c2.y - 0.02)), 1.0 - smoothstep(fo * 0.22, fo * 0.22 + 0.07, c2.y + (1.0 - fo) * 0.25)); } let lump = 0.5 * gn(vec3f(q * 2.3, 2.0 + T0 * 0.2)) + 0.35 * gn(vec3f(q * 7.0, 4.0 + T0 * 0.3)) + 0.25 * gn(vec3f(q * 23.0, 6.0)) * near; let solid = smoothstep(0.80, 1.0, fo + 0.35 * lump); froth = clamp(0.80 + 0.45 * lump, 0.45, 1.1); fo = mix(mix(fo * fo * 0.6, net * smoothstep(0.0, 0.25, fo), keepw(wt, 0.5)), 1.0, solid); } cover = fo * 0.93; }
      n = normalize(vec3f(-dn.x, 1.0, -dn.y)); if (d.y > 0.0) { n = -n; }
      var off = vec2i(vec2f(dot(dn, vw.right.xz), -dot(dn, vw.fwd.xz)) * min((far - wt) * 2.0, 1.0) / (vw.px.z * wt)); /* light is bent by a quarter of the slope: over a hand of water that is little */ if (wv.ok) { off = vec2i(round(vec2f(dot(dn, vw.right.xz), dot(dn, vw.fwd.xz) * d.y) * 0.27 * min(far - wt, 1.5) / (vw.px.z * wt))); } let cu = clamp(c + off, vec2i(0), vec2i(textureDimensions(ga)) - 1); if (s.ok && s.r > wt + select(0.2, 0.02, wv.ok)) { let ru = ray(vec2f(cu) + 0.5); let u = fetch(cu, ru); if (u.ok && u.r > wt) { s = u; c1 = cu; d1 = ru; } } }
  s = found(s, d1, c1); footL = 1.0; if (s.ok && feet[1].x > 0.5 && s.metal > -0.2 && s.r < 18.0) { let w = s.p - feet[0].xyz; if (dot(w, w) < feet[0].w * feet[0].w) { s = trod(s); } } none = !s.ok; far = 60.0; if (s.ok) { far = s.r; if (wi < 0 || s.r < wt - 0.02) { wt = s.r; wi = -1; } if (wi >= 0) { s.rough = 1.0; } } else if (wi < 0) { wt = 900.0; } if (wi < 0 && iW >= 0 && wW < wt - 0.05) { wi = iW; wt = wW; } if (none) { L = scene_sky(d); }
  for (var i = 0u; i < fld.more.z; i++) { let g = panes[i]; let n = cross(g.x.xyz, g.y.xyz); let k = dot(d, n); if (abs(k) < 1e-6) { continue; } let t = dot(g.c.xyz - vw.eye.xyz, n) / k; if (t > 0.03 && t < wt) { let q = vw.eye.xyz + d * t - g.c.xyz; if (abs(dot(q, g.x.xyz)) < dot(g.x.xyz, g.x.xyz) && abs(dot(q, g.y.xyz)) < dot(g.y.xyz, g.y.xyz)) { wt = t; wi = -1; pi = i32(i); } } }
  if (s.ok && wi < 0) { s = moist(s); shE = 1.0; if (vw.torch.w > 0.0) { let tq = torchAt(s.p); if (tq.w > 1e-5) { shE = lit(s.p, s.g, 0.009 + s.r * 0.003, j.xy, 10); if (part > 0.01 && gap > 0.05 && s.r < vw.px.w * 1.75 && s.metal > -0.2 && (fld.dim.w == 1u || fld.more.y == 0u)) { shE = edge(s.p, s.g); } } } shE *= footL; L = radiance(s, d, j, true); if (s.r < 16.0) { L += thrown(s, -d, j); } }
  //CAST if (s.ok && wi < 0 && bodyK_ > 0u) { L += castLight(s, d, j); }
  if (wi >= 0 || pi >= 0) { let p = vw.eye.xyz + d * wt;
    if (wi >= 0) { let w = waters[wi]; let murk = wetMurk(w, p.xz);
      // below: bent a little, dimmed by the depth it was seen through
      let u = s; let up = scene_sky(vec3f(0.0, 1.0, 0.0)); if (u.ok) { let seg = max(u.r - wt, 0.0); /* rock under water is darker than dry: water fills its pores. Ice is not */ let soaked = select(1.0, mix(1.0, mix(0.42, 0.90, smoothstep(0.0, 0.06, u.alb.b - u.alb.r)), smoothstep(0.0, 0.025, seg)), w.mask.x > 0u); var ca = scene_caus(u.p, u.n, T0) * soaked;
        // the waves of running water gather the lamp's light into a net on its bed
        if (wv.ok && vw.torch.w > 0.0) { let y = vw.eye.y + d.y * wt; let dd = max(y - u.p.y, 0.0); let a = max(vw.tpos.y - y, 0.05); let q = mix(u.p.xz, vw.tpos.xz, dd * 0.75 / (a + dd * 0.75)); ca *= mix(1.0, netOf(q, dd, 4, 3, vec4f(0.12, 0.45, 1.5, 9.0)), smoothstep(14.0, 7.0, u.r) * smoothstep(4.0, 1.5, dd)); }
        else if ((w.mask.w & 0xffffu) > 0u && u.r < 12.0) { let q = vec3f(u.p.xz * 4.2, T0 * 0.8); let v = 1.0 - abs(gn(q + 0.4 * gn(q * 1.8))); let v2 = 1.0 - abs(gn(q * 1.9 + 11.0)); ca *= mix(1.0, 0.72 + 1.5 * pow(v, 9.0) + 0.7 * pow(v2, 11.0), smoothstep(0.02, 0.12, seg) * smoothstep(2.0, 0.6, seg) * smoothstep(12.0, 6.0, u.r)); }
        if (w.flow > 1.0 && u.r < 40.0) { let q = u.p * 2.2 + vec3f(0.0, 0.0, T0 * 0.35); let v = 1.0 - abs(gn(q + 0.35 * gn(q * 1.9))); let v2 = 1.0 - abs(gn(q * 1.7 + 11.0 - T0 * 0.2)); ca = mix(1.0, 0.55 + 1.5 * pow(v, 7.0) + 0.9 * pow(v2, 9.0), smoothstep(0.03, 0.4, seg) * smoothstep(6.0, 1.0, seg)); } let body = w.tint * w.tint * up * 0.16 * step(vw.haze.w, 0.0); L = radiance(u, d, j, false) * ca * select(exp(-(1.0 - w.tint) * murk * seg * 1.6 - vec3f(murk * 0.25 * seg)), vec3f(1.0), vw.haze.w > 0.0) + body * (1.0 - exp(-murk * seg)); } else { L = w.tint * w.tint * up * 0.16; } for (var k = 0u; k < min(u32(vw.misc.y), 2u); k++) { if (lights[k].kind == 3u && w.flow > 1.0) { L += w.tint * lights[k].color * (0.012 + 0.05 * pow(max(dot(d, -lights[k].dir), 0.0), 3.0)) * crest * crest * (1.0 - abs(d.y)); } }
      wash = up * PI * 0.8;
    } else { let g = panes[pi]; n = normalize(cross(g.x.xyz, g.y.xyz)); if (dot(n, d) > 0.0) { n = -n; } F0 = 0.04; rough = 0.07; let seg = max(select(far, 60.0, none) - wt, 0.0); L = L * g.tint.rgb * exp(-(1.0 - g.tint.rgb) * g.c.w * seg - g.c.w * 0.15 * seg) + g.tint.rgb * g.y.w * select(1.0, mix(0.35, 1.6, smoothstep(-1.0, 1.0, dot(vw.eye.xyz + d * min(far, wt + 6.0) - g.c.xyz, g.y.xyz) / dot(g.y.xyz, g.y.xyz))), g.tint.w > 0.5) * (1.0 - exp(-g.c.w * seg)); let q = p * 3.0; cover = g.x.w * sat(0.35 + 0.9 * gn(q) + 0.5 * gn(q * 5.3 + 3.0) + 0.35 * gn(q * vec3f(60.0, 9.0, 60.0))) * 0.35; wash = s.irr * 0.3; }
    // above: what the surface mirrors, found in the picture itself, else the sky
    var F = F0 + (1.0 - F0) * pow(1.0 - max(dot(-d, n), 0.0), 5.0 * exp(-2.69 * sig)) / (1.0 + 22.7 * pow(sig, 1.5)); if (wi >= 0 && vw.haze.w > 0.0) { F = mix(0.03, 1.0, smoothstep(0.52, 0.72, 1.0 - dot(d, n) * dot(d, n))); } var R = reflect(d, n); if (wi >= 0 && d.y < 0.0) { R = normalize(vec3f(R.x, abs(R.y) + sig * 0.5, R.z)); } var hit = scene_sky(R); var t = 0.05 + j.x * 0.05; var seen = false; let faint = pi >= 0 && F < 0.06; if (pi >= 0) { hit *= smoothstep(0.06, 0.12, F); seen = faint; }
    // first with growing steps until the way goes behind something, then to and fro between the last two steps: a pool mirrors sharply
    var t0 = 0.0; for (var i = 0; i < 40; i++) { if (faint) { break; } let m = mirrored(p + R * t); if (m.x < -1.0) { break; } if (m.x > 0.0 && m.x < 0.12 + (t - t0) * 1.2) { var a = t0; var b = t; for (var k = 0; k < 6; k++) { let h = 0.5 * (a + b); if (mirrored(p + R * h).x > 0.0) { b = h; } else { a = h; } } let e = mirrored(p + R * b); if (e.x > 0.0 && e.x < 0.05 + b * 0.03) { let uv = vec2i(e.yz); let o = fetch(uv, ray(e.yz)); /* the bed under the water is not what its surface mirrors */ if (wi < 0 || o.p.y > p.y - 0.005) { hit = radiance(o, ray(e.yz), j, false); seen = true; break; } } } t0 = t; t *= 1.17; }
    if (!seen && wt < 70.0 && F > 0.03 && any(hit + scene_haze(R) > vec3f(0.0))) { var q = 0.15; for (var i = 0; i < 22; i++) { let v = dist(p + R * q); if (v < 0.01 + q * 0.01) { hit = scene_haze(R) * vec3f(0.16, 0.18, 0.14) * (0.6 + 0.4 * R.y); break; } q += min(v, 1.3); if (q > 40.0) { break; } } } // out of the picture: at least know whether something stands there (in a cave it is dark either way)
    L = L * (1.0 - F) + hit * F; let tl = torchAt(p); if (tl.w > 0.0) { let on = vw.torch.rgb * tl.w * lit(p, n, 0.02, j.xy, 4); let gl = ggx(n, -d, tl.xyz, vec3f(0.0), select(rough, 0.05, pi >= 0), 0.0, 0.001); L += select(gl, min(gl, vec3f(2.5)) * 0.5, pi >= 0) * on; wash += on * max(dot(n, tl.xyz), 0.0); }
    for (var i = 0u; i < min(u32(vw.misc.y), 4u); i++) { let q = lights[i]; if (q.kind == 3u) { L += ggx(n, -d, -q.dir, vec3f(0.0), rough, 0.0, q.radius) * q.color; wash += q.color * max(-q.dir.y, 0.0); } }
    // silt that a flood carries throws the light back: such water is not dark but brown
    if (wi >= 0 && vw.haze.w <= 0.0) { let m = wetMurk(waters[wi], p.xz); let k = smoothstep(0.5, 3.0, m); if (k > 0.0) { let seg = select(9.0, max(s.r - wt, 0.0), s.ok); /* it goes in clouds that turn over and drift */ let h0 = fract(T0 * 0.11); let h1 = fract(T0 * 0.11 + 0.5); let a = p.xz - wv.v * (h0 - 0.5) * 6.0; let b = p.xz - wv.v * (h1 - 0.5) * 6.0 + 7.1; let e = T0 * 0.12; let c = mix(gn(vec3f(a * 1.1 + 0.5 * gn(vec3f(a * 1.9, e + 4.0)), e)) + 0.55 * gn(vec3f(a * 3.7 + 0.6 * gn(vec3f(a * 2.9, e + 8.0)), e * 1.7)), gn(vec3f(b * 1.1 + 0.5 * gn(vec3f(b * 1.9, e + 4.0)), e)) + 0.55 * gn(vec3f(b * 3.7 + 0.6 * gn(vec3f(b * 2.9, e + 8.0)), e * 1.7)), abs(h0 * 2.0 - 1.0)); L += (1.0 - F) * k * mix(vec3f(0.120, 0.074, 0.038), vec3f(0.175, 0.118, 0.066), sat(0.5 + 1.1 * c)) * wash / PI * (1.0 - exp(-1.4 * m * seg)); } }
    if (cover > 0.0) { L = mix(L, vec3f(0.78) * wash / PI * (0.7 + 0.3 * n.y) * froth, cover); } far = min(wt, 60.0);
  }
  if ((!none || wi >= 0) && max(vw.haze.x, max(vw.haze.y, vw.haze.z)) > 0.0) { let k = exp(-vw.fog.w * select(wt, far, wi < 0)); L = L * k + scene_haze(d) * (1.0 - k); }
  // the eye is under water: colour goes with the way the light has come, there and back; silt shines in the beam
  if (vw.haze.w > 0.0) { let way = min(far, 40.0); L *= exp(-((1.0 - vw.fog.rgb) * 1.6 + 0.25) * vw.haze.w * way * 1.6); }
  // dust hanging in the beam
  let fd = vw.fog.w; if (fd > 0.0) { let T = min(far, 22.0); var A = vec3f(0.0); let N = 14; for (var i = 0; i < N; i++) { let u0 = (f32(i) + j.z) / f32(N); let t = T * u0 * u0; let dt = T * (2.0 * u0 / f32(N) + 0.004); let p = vw.eye.xyz + d * t; let k = torchAt(p); A += vw.torch.rgb * min(k.w, 5.0) * lit(p, vec3f(0.0), 0.05, j.xy, 1) * dt * 0.016; } L = L * select(exp(-fd * far), 1.0, none || vw.haze.x + vw.haze.y + vw.haze.z > 0.0) + A * vw.fog.rgb * fd; }
  // for looking at (MEMO=2): green what was remembered, red what was traced, bluish where no surface was met
  if (vw.f0.w > 0.5) { let kept = textureLoad(om2, c, 0).x != pack2x16snorm(vw.turn.yz * 0.5); L = select(vec3f(0.5, 0.02, 0.02), vec3f(0.02, 0.5, 0.02), kept); if (M.r <= 0.0) { L += vec3f(0.0, 0.0, 0.5); } }
  // less than nothing: this is a mirror or a pane, and the look at it was taken where all looks of this picture were (taa.wgsl)
  return vec4f(max(L, vec3f(0.0)), select(far, -far, wi >= 0 || pi >= 0));
}
// ---- prints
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
  if (k == 2u) { return vec2f(egg(q, vec2f(0.055, 0.080)), smoothstep(1.1, 0.2, length(q / vec2f(0.055, 0.08)))); }
  return vec2f(egg(q, vec2f(0.075, 0.085)), 0.6 + 0.4 * sin(q.x * 190.0 + 3.0 * sin(q.y * 31.0)));
}
fn trod(s0: Px) -> Px {
  var s = s0; let N = s0.g; let n0 = s0.n; var G = vec3f(0.0); var dark = 1.0; var hollow = 0.0; var press = 0.0; var wetc = 0.0; var stain = 0.0; var pale = 0.0; var dryr = 0.0; let px = max(s.r * vw.px.z, 0.0004); var hit = false; var shT = 1.0; var shS = 1.0;
  // what light of the standing lamps comes from where: the strongest of them
  var ls = vec3f(0.0); var best = 1e-5; var sumE = 0.0; for (var i = 0u; i < min(u32(vw.misc.y), 24u); i++) { let q = lights[i]; var l = -q.dir; var e = lum(q.color); if (q.kind != 3u) { let w = q.pos - s.p; let r2 = dot(w, w); if (r2 > q.reach * q.reach) { continue; } l = w / sqrt(r2 + 1e-6); e /= 4.0 * PI * (r2 + 0.01); if (q.kind == 1u) { e *= smoothstep(q.cone - 0.05, q.cone + 0.1, dot(-l, q.dir)) * 4.0; } } let f = e * max(dot(N, l), 0.0); if (f > best) { best = f; ls = l; } }
  let lt = normalize(vw.tpos.xyz - s.p);
  let m = u32(feet[1].x); for (var i = 0u; i < m; i++) {
    let a = feet[2u + i * 4u]; let w = s.p - a.xyz; if (dot(w, w) > 0.12) { continue; } let b = feet[3u + i * 4u]; let c = feet[4u + i * 4u]; if (abs(dot(w, c.xyz)) > 0.085 || dot(N, c.xyz) < 0.35) { continue; } let e = feet[5u + i * 4u];
    let code = u32(a.w); let kind = code & 7u; let take = (code >> 3u) & 7u; let U = cross(b.xyz, c.xyz) * select(1.0, -1.0, code >= 64u); let q = vec2f(dot(w, U), dot(w, b.xyz)) / max(e.w, 0.5); if (abs(q.x) > 0.15 || abs(q.y) > 0.26 + c.w) { continue; }
    let soft = select(select(0.0065, 0.017, take == 1u), 0.0042, take == 0u); let rough = select(0.0012, 0.0055, take == 1u); let eps = max(0.0016, px * 0.9); let keep = smoothstep(0.0065, 0.0025, px) * select(1.0, 0.16, take == 1u); let D = b.w * e.y;
    let tt = vec2f(dot(lt, U), dot(lt, b.xyz)); let ts = vec2f(dot(ls, U), dot(ls, b.xyz)); var h = array<f32, 7>(); var d0 = 0.0; var t0 = 0.0;
    let cnt = select(7, 1, take >= 3u); for (var k = 0; k < cnt; k++) { var o = q; if (k == 1) { o.x += eps; } if (k == 2) { o.y += eps; } if (k == 3) { o += tt * 0.012; } if (k == 4) { o += tt * 0.032; } if (k == 5) { o += ts * 0.012; } if (k == 6) { o += ts * 0.032; }
      let r0 = outline(o, kind, c.w); let g1 = floor(o * 210.0 + e.x); let g2 = fract(o * 210.0 + e.x); let gw = g2 * g2 * (3.0 - 2.0 * g2); let nz = mix(mix(h21(g1), h21(g1 + vec2f(1.0, 0.0)), gw.x), mix(h21(g1 + vec2f(0.0, 1.0)), h21(g1 + 1.0), gw.x), gw.y) - 0.5; let sd = r0.x + nz * rough * 2.0; let ins = smoothstep(soft, -soft, sd);
      let rim = exp(-pow((sd - soft * select(1.5, 1.1, take == 1u)) / (soft * select(1.7, 0.8, take == 1u)), 2.0)) * select(0.30, 0.42, take == 1u); let uneven = 0.86 + 0.28 * smoothstep(-0.12, 0.15, o.y + 0.02 * sin(e.x)); h[k] = D * (rim * (1.0 - ins) - ins * (uneven * (0.70 + 0.30 * mix(0.6, r0.y, keep * (0.72 + 0.28 * sin(o.x * 47.0 + e.x) * sin(o.y * 31.0 + e.x * 1.7) + 0.2 * smoothstep(0.03, 0.09, abs(o.y - 0.02)))))) + nz * ins * select(0.03, 0.16, take == 1u)); if (k == 0) { d0 = sd; t0 = r0.y; } }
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
var<private> seaD_: vec3f; var<private> seaO_: vec2f; var<private> seaV_: f32;
fn shoreD(x: vec2f) -> f32 { return clamp(seaD_.x + dot(seaD_.yz, x - seaO_), -2.0, 50.0); }
// a breaker on its way in: steep before, long behind. D = depth, s = how long ago it passed, in periods
fn breaker(D: f32, k: f32, amp: f32) -> vec2f { let s = fract(sqrt(max(D + 0.6, 0.0)) * 2.1 + k); let B = min(amp * 1.7, 0.5 * max(D, 0.0) + 0.02) * smoothstep(3.6, 1.7, D) * smoothstep(-0.05, 0.15, D); return vec2f(B * max(exp(-s * 5.5), smoothstep(0.90, 1.0, s)), s); }
fn swell(x: vec2f, t: f32, amp: f32, foot: f32) -> vec4f {
  let D = shoreD(x); var h = 0.0; var g = vec2f(0.0); var a = 1.0; var w = 0.21; var sum = 0.0; var q = x + 2.5 * vec2f(gn(vec3f(x * 0.021, 1.0)), gn(vec3f(x * 0.021, 7.0))); seaV_ = 0.0;
  for (var i = 0; i < 12; i++) { let ang = 0.35 + 0.95 * sin(f32(i) * 2.4 + 0.6) * min(f32(i) * 0.35, 1.0); let dir = vec2f(cos(ang), sin(ang)); let ph = dot(q, dir) * w - t * sqrt(9.81 * w) + f32(i) * 1.7; let kp = smoothstep(1.1, 0.25, foot * w); let k = a * kp; let e = exp(sin(ph) - 1.0); h += k * e; let sl = e * cos(ph) * w; g += dir * (k * sl); seaV_ += a * a * w * w * 0.07 * (1.0 - kp * kp); q += dir * (e * cos(ph) * a * 0.45); sum += a; a *= 0.70; w *= 1.47; }
  let deep = smoothstep(0.05, 2.6, D); let m = 3.0 * amp * deep / sum; seaV_ *= m * m; var o = vec4f((h / sum * 3.0 - 0.95) * amp * deep, g * m, 0.0); o.w = smoothstep(0.75, 1.35, o.x / max(amp, 1e-3)) * smoothstep(0.12, 0.5, amp) * (0.5 + 0.6 * gn(vec3f(x * 0.35, t * 0.1)));
  if (D < 3.6 && amp > 0.0) { let k = t / 7.3 + 0.55 * gn(vec3f(x * 0.05, 3.0)) + 0.14 * gn(vec3f(x * 0.19, 5.0)); let b = breaker(D, k, amp); let b2 = breaker(D + 0.03, k, amp); let gl = length(seaD_.yz); o.x += b.x; o.y += (b2.x - b.x) / 0.03 * seaD_.y; o.z += (b2.x - b.x) / 0.03 * seaD_.z;
    let broke = smoothstep(1.7, 0.8, D) * smoothstep(0.02, 0.10, amp); o.w = max(o.w, broke * max(smoothstep(0.90, 0.97, b.y), exp(-b.y * 22.0) * 0.9 + 0.62 * exp(-b.y * 4.5)));
    // and the last of it runs up the sand and slides back
    let s0 = fract(1.627 + k); let run = amp * (1.15 * smoothstep(0.0, 0.16, s0) * (1.0 - smoothstep(0.16, 0.92, s0)) - 0.22); let thin = 1.0 - smoothstep(0.0, 0.9, D); o.x += run * thin; let film = o.x + D; o.w = max(o.w, thin * smoothstep(0.02, 0.10, amp) * (0.85 * smoothstep(0.05, 0.0, film) * (1.0 - s0 * 0.8) + 0.26 * (1.0 - s0) * smoothstep(-0.1, 0.1, film))); }
  return o; }
