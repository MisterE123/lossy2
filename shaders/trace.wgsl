// Reference path tracer over the solids: what the splats must match. Also used to bake them.
struct U { eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, res: vec4u, torch: vec4f, sky: vec4f, fog: vec4f, org: vec4i, dim: vec4u, cnt: vec4u, haze: vec4f, more: vec4u }
fn art(layer: u32, uv: vec2f, high: f32) -> vec3f { return vec3f(0.10, 0.07, 0.04) * (0.6 + 0.8 * uv.y); }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var<storage, read> prims: array<Prim>;
@group(0) @binding(2) var<storage, read> cellv: array<vec2u>;
@group(0) @binding(3) var<storage, read> idx: array<u32>;
@group(0) @binding(4) var<storage, read> lights: array<Light>;
@group(0) @binding(5) var<storage, read> waters: array<Water>;
@group(0) @binding(6) var<storage, read_write> acc: array<vec4f>;
// Is a water kept as cells? Only then does idx hold rows of them for it. One without an outline has nothing there, a round one its table (seaOff): whoever reads cells asks this first
fn celled(w: Water) -> bool { return w.mask.z > 0u; }
// how far a place lies behind the shore of a round water (mask.z 0): under 0 out on it. Its table (plan.rs, Plan::sea): the middle, then half widths by angle
fn seaOff(w: Water, q: vec2f) -> f32 { let o = w.mask.x - 1u; let v = q - vec2f(bitcast<f32>(idx[o]), bitcast<f32>(idx[o + 1u])); let a = (atan2(v.y, v.x) / 6.2831853 + 1.0) * f32(w.mask.y); let i = u32(a); return length(v) - mix(bitcast<f32>(idx[o + 2u + i % w.mask.y]), bitcast<f32>(idx[o + 2u + (i + 1u) % w.mask.y]), fract(a)); }
// the water cell over a place (plan.rs, wet_cell): 0 where this water does not reach
fn wetCell(w: Water, q: vec2f) -> u32 { if (any(q < w.lo.xz) || any(q >= w.hi.xz)) { return 0u; } if (!celled(w)) { return select(0u, 0x3ff8000u, w.mask.x == 0u || seaOff(w, q) < 12.0); } let c = vec2u((q - w.lo.xz) / 0.25); if (any(c >= w.mask.yz)) { return 0u; } let v = idx[w.mask.x - 1u + c.x + w.mask.y * c.y]; /* a flood has not come here yet */ if ((w.mask.w >> 31u) == 1u && f32(v >> 26u) * 0.025 > f32((w.mask.w >> 16u) & 0x1fffu) * 0.001) { return v & 0xffffu; } return v; }
fn wetTop(c: u32) -> bool { return (c >> 24u & 1u) == 1u; }
fn wetIn(c: u32) -> bool { return (c >> 25u & 1u) == 1u; }
fn wetMurk(w: Water, q: vec2f) -> f32 { if (!celled(w) || (w.mask.w >> 31u) == 1u) { return w.murk; } return f32(wetCell(w, clamp(q, w.lo.xz + 0.01, w.hi.xz - 0.01)) >> 26u) * 0.0125 + f32((w.mask.w >> 16u) & 0x1fffu) * 0.001; }
fn wetRaw(w: Water, c: vec2i) -> f32 { let k = clamp(c, vec2i(0), vec2i(w.mask.yz) - 1); let i = w.mask.x - 1u + u32(k.x) + w.mask.y * u32(k.y); let v = idx[i]; if (v == 0u) { return 0.0; } let y = f32(v & 0xffffu) * 0.001 - 32.768; if ((w.mask.w >> 31u) == 0u) { return y; } /* a flood does not rise by the same everywhere (Water::up in plan.rs) */ return y + (w.hi.y - 0.02 - w.level - f32((w.mask.w >> 16u) & 0x1fffu) * 0.001) * f32(bitcast<i32>(idx[i + w.mask.y * w.mask.z]) >> 24u) / 127.0; }
// how high the surface of a running water stands over its level here
fn wetUp(w: Water, q: vec2f) -> f32 { let p = (q - w.lo.xz) / 0.25 - 0.5; let c = vec2i(floor(p)); let f = p - floor(p); return mix(mix(wetRaw(w, c), wetRaw(w, c + vec2i(1, 0)), f.x), mix(wetRaw(w, c + vec2i(0, 1)), wetRaw(w, c + vec2i(1, 1)), f.x), f.y); }
// by how much the surface of a running water falls in all (m), and how steep it is at the most (`slopes` in plan.rs)
fn wetFall(w: Water) -> f32 { return f32(w.mask.w & 0xfffu) * 0.01; }
fn wetSteep(w: Water) -> f32 { let k = f32((w.mask.w >> 12u) & 15u) / 15.0; return 8.0 * k * k; }
// where a sight line meets a surface that slopes: the way to it, or -1. Between the middles of four cells the surface is a bent square, and how high a straight line goes over it is a quadratic: where it is nought they meet, exactly. From one such square on to the next, or as far as the water needs, as steep as it is at the most, to come to the line: so none is leapt over. In even steps of up to two metres a steep stream was seen in slivers
fn wetSlope(w: Water, o: vec3f, d: vec3f, far: f32) -> f32 { let g = 1.0 / select(d, vec3f(1e-6), abs(d) < vec3f(1e-6)); let a = (vec3f(w.lo.x, w.level - wetFall(w) - 0.002, w.lo.z) - o) * g; let b = (vec3f(w.hi.x, w.level + 0.002, w.hi.z) - o) * g; let lo = min(a, b); let hi = max(a, b); let t0 = max(max(lo.x, max(lo.y, lo.z)), 0.0); let t1 = min(min(hi.x, min(hi.y, hi.z)), far); if (t0 >= t1) { return -1.0; }
  let quick = 1.0 / (abs(d.y) + length(d.xz) * wetSteep(w) + 1e-4); let r = d.xz / 0.25; let ahead = select(vec2f(0.0), vec2f(1.0), g.xz > vec2f(0.0)); /* a leap may end a hair behind the surface: the numbers of a place far out are no finer */ const HAIR = 0.002; var t = t0; for (var k = 0; k < 160; k++) { let x = o + d * t; let p = (x.xz - w.lo.xz) / 0.25 - 0.5; let c = vec2i(floor(p)); let f = p - floor(p);
    let y = wetRaw(w, c); let u = wetRaw(w, c + vec2i(1, 0)); let v = wetRaw(w, c + vec2i(0, 1)); let q = wetRaw(w, c + vec2i(1, 1)); let m = y - u - v + q; let h = x.y - w.level; let C = h - y - (u - y) * f.x - (v - y) * f.y - m * f.x * f.y; let out = (ahead - f) * 0.25 * g.xz; let go = max(min(out.x, out.y), 0.0) + 1e-4; let h1 = h + d.y * go;
    if (max(h, h1) + HAIR >= min(min(y, u), min(v, q)) && min(h, h1) - HAIR <= max(max(y, u), max(v, q))) { let A = -m * r.x * r.y; let B = d.y - (u - y) * r.x - (v - y) * r.y - m * (f.x * r.y + f.y * r.x); let D = B * B - 4.0 * A * C; if (D >= 0.0) { let n = -0.5 * (B + select(-1.0, 1.0, B >= 0.0) * sqrt(D)); let s = vec2f(select(1e9, C / n, abs(n) > 1e-12), select(1e9, n / A, abs(A) > 1e-7)); let s0 = min(s.x, s.y); let s1 = max(s.x, s.y); if (s0 >= -HAIR && s0 <= go && wetTop(wetCell(w, x.xz + d.xz * s0))) { return t + s0; } if (s1 >= -HAIR && s1 <= go && wetTop(wetCell(w, x.xz + d.xz * s1))) { return t + s1; } } }
    t += max(go, abs(C) * quick - 0.5 * HAIR); if (t >= t1) { break; } } return -1.0; }
const CS = 2.0;
var<private> based: bool; // the broad shape (scene_macro) is already in the distance that map() gave
fn hitOf(d: f32, win: i32) -> Hit { let q = u32(win); return Hit(d, prims[q].mat, prims[q].seed, prims[q].par.yw, vec3f(bitcast<f32>(q), 0.0, 0.0), vec3f(0.0)); }
// what the walls round here are made of, mixed where two hollows meet so that nothing jumps from one to the next: how much of them is ice, how strong their broad shape is. macR_: that shape here; laid: it is known. more: a covering of the floor still waits for its thickness. winL_: the layer of the solid one meets
// into how many slices of ice one looks (caverns.src.wgsl, iceDeep): three where pixels are looked at
const DEEP: i32 = 3;
var<private> mixI_: f32 = 0.0; var<private> mixA_: f32 = 1.0; var<private> macR_: f32 = 0.0; var<private> laid: bool = false; var<private> more: bool = false; var<private> winL_: u32 = 0u;
// the edge of ice against rock does not keep to where the two hollows meet: in warm years it drew back, in cold ones it lapped over
var<private> lap_: f32 = 0.0;
// the floors that floods run over (par.w under -9.5, floods() in caverns_new.rs). flr_.x: how high over them, flr_.y: the same, but more where stones have to stay under the ground. flw_: how strong the water, whether it runs in a bed, by how much each counted. flk_: whose solid
var<private> flr_: vec2f; var<private> flw_: vec3f; var<private> flk_: u32;
// how far the finished floor lay from here before anything was dug into it
var<private> flD_: f32;
// the solid that shapes the ground here: that floor, or what was dug into it
var<private> flS_: u32; var<private> flG_: vec4f;
fn floorOn(k: u32, win: i32, p: vec3f, d: f32, e: f32) { let on = prims[k].par.w <= -9.5; if (prims[k].op == 0u) { if (!on) { return; } if (e < flr_.y) { flk_ = k; } if (e < flr_.x) { flS_ = k; flG_ = digE_; } flr_ = min(flr_, vec2f(e)); }
  else { /* what is dug out later took the stones with it */ if (flD_ > 1e2) { flD_ = d; } if (-e > flr_.x) { flS_ = k; flG_ = digE_; } flr_ = max(flr_, vec2f(-e, select(0.25, 0.0, on) - e)); if (!on) { return; } /* on the bottom of a stream's bed there are stones, on its rim none: sand and silt creep over them from the sides in tongues, and lie on the bottom in patches. Along one depth the rim of the stones was a line as smooth as the bed */ let g = max(d, -e); var in_ = -e - flD_; if (abs(g) < 0.5 && in_ > -0.2 && in_ < 0.4) { in_ += 0.11 * gn(vec3f(p.x, 7.0, p.z) * 1.3) + 0.08 * gn(vec3f(p.x, 3.0, p.z) * 4.1) - 0.03; } let s = g + 0.25 * (1.0 - smoothstep(0.0, 0.18, in_)); if (s < flr_.y) { flk_ = k; } /* where a bed only runs on through a hollow that was there before, the hollow's own ground is the floor */ if (g < flr_.x) { flS_ = select(k, u32(max(win, 0)), d > -e); flG_ = select(digE_, vec4f(0.0, 0.0, 0.0, -1.0), d > -e); } flr_ = min(flr_, vec2f(g, s)); }
  let w = max(0.5 - abs(e), 0.0); let f = -10.0 - prims[k].par.w; flw_ += w * w * vec3f(fract(f), select(0.0, 1.0, f >= 1.99), 1.0); }
fn strewnOn(p: vec3f, d: f32) -> f32 { if (flr_.y > 0.55 || flw_.z <= 0.0) { return flr_.y - 0.24; } /* stones lie where they can lie: on a face steeper than some 35 degrees they would be drawn out into long pegs, there the bare rock is seen */ let lv = levelOf(prims[flS_], p, flG_); /* and that limit is no line either: sand has slid down over them here more, there less, and lies in patches on the bottom */ let sand = max(0.07 + 0.24 * gn(vec3f(p.x, 5.0, p.z) * 1.6) + 0.14 * gn(vec3f(p.x, 9.0, p.z) * 4.7), 0.0); let off = 0.25 * smoothstep(0.84, 0.72, lv.x - sand); return strewn(p, select(flr_.y, flr_.y / lv.y, flr_.y > 0.0) + off - clamp(flr_.x - d, 0.0, 0.0625), flw_.x / flw_.z, flw_.y / flw_.z); }
fn mixOn(k: u32, p: vec3f, d: f32, e: f32) { let o = select(d - e, -e - d, prims[k].op == 1u); lap_ = 0.0; if (o <= -1.10) { return; } let ice = prims[k].mat == 27u;
  if (ice != (mixI_ > 0.5) && o < 1.10 && d > -1.0) { lap_ = select(-1.0, 1.0, ice) * clamp(1.7 * gn(p * 0.75 + 5.0) + 0.8 * gn(p * 2.3 + 9.0), -0.80, 0.80); }
  mixI_ = mix(mixI_, select(0.0, 1.0, ice), smoothstep(-0.30, 0.30, o + lap_)); if (o <= -0.30) { return; } let t = smoothstep(-0.30, 0.30, o); let i = ice || prims[k].mat == 26u; mixA_ = mix(mixA_, select(1.0, 1.0 - 0.7 * clamp(prims[k].par.w, 0.0, 1.0), i), t); }
// where sand, mud or gravel lies up against rock no line is drawn: tongues of it lie on the rock, rock looks out of it, down to single grains. How much sooner (over 0) the loose ground owns a place where the two pass into one another; the shape stays as it is
fn ragged(k: u32, win: i32, p: vec3f, d: f32, e: f32) -> f32 { if (prims[k].layer != 4u || win < 0 || abs(d) > 0.10 || abs(e - d) > 0.17) { return 0.0; } let m = prims[k].mat; if (!(m == 2u || m == 3u || m == 4u || m == 20u) || !scene_rock(prims[win].mat, prims[win].par.y)) { return 0.0; } return clamp(0.13 * gn(p * 2.1 + 17.0) + 0.09 * gn(p * 6.7 + 3.0) + 0.05 * gn(p * 23.0) + 0.03 * gn(p * 90.0), -0.16, 0.16); }
fn map(p: vec3f) -> Hit {
  based = false; flr_ = vec2f(1e3); flw_ = vec3f(0.0); flD_ = 1e3; stwS_ = 0u; var grown = false; var lay_ = 0u; mixI_ = 0.0; mixA_ = 1.0; laid = false; more = false;
  //CAST castD_ = 1e3; castR_ = 1e3; covN_ = 0; covW_ = -1; covO_ = -1; covB_ = 0.0; covA_ = 0.0; covG_ = 0.0; covL_ = 0;
  var h = Hit(50.0, 0u, 0u, vec2f(0.0), vec3f(0.0), vec3f(0.0)); if (u.dim.w == 1u) { h.d = -50.0; } var win = -1;
  let c = vec3i(floor(p / CS)) - u.org.xyz; if (any(c < vec3i(0)) || any(c >= vec3i(u.dim.xyz))) { return h; }
  let cv = cellv[u32(c.x) + u.dim.x * (u32(c.y) + u.dim.y * u32(c.z))];
  for (var i = 0u; i < cv.y; i++) { let k = idx[cv.x + i]; let op = prims[k].op; let bd = length(max(max(prims[k].lo - p, p - prims[k].hi), vec3f(0.0))); // its box is this far away: can it still matter?
    if (bd > 1.5) { continue; } if (bd > 0.0 && ((op == 0u && bd > h.d + 0.35) || (op == 1u && 0.35 - bd < h.d) || op == 2u)) { continue; }
    // solids of layer 4 and up are set on the finished surface: what lies under them is shaped first, so that no hollow opens round their feet
    let first = !grown; let under = lay_; lay_ = max(lay_, prims[k].layer); let late = !laid && prims[k].layer >= 4u && prims[k].layer < 6u && op < 2u && all(p > prims[k].lo - 0.6) && all(p < prims[k].hi + 0.6) && scene_rock(prims[k].mat, prims[k].par.y); /* see field.wgsl */
    let old = ((first && prims[k].layer >= 4u) || (more && prims[k].layer > under && prims[k].layer > 4u)) && win >= 0 && abs(h.d) < 0.5; if (prims[k].layer >= 4u) { grown = true; } if (old || late) { let m = scene_macro(p, local(hitOf(h.d, select(i32(k), win, old)), p)); if (old) { h.d += m; more = false; } if (first || !old) { laid = true; macR_ = m; }
      //CAST if (first || !old) { macR_ = covR_; } if (old) { covL_ = covN_; }
      if (old) { based = true; } }
    soFar_ = max(select(-h.d, h.d, op == 0u), 0.0) + prims[k].blend + 0.01; var e = sdPrim(prims[k], p); if (op < 2u && prims[k].layer < 4u) { mixOn(k, p, h.d, e); } else { lap_ = 0.0; if (op < 2u && prims[k].layer < 6u && (flr_.y < 1e2 || prims[k].par.w <= -9.5)) { floorOn(k, win, p, h.d, e); } }
    // rock and ice that lie on the shaped wall, or are cut into it, bear the same broad shape: so the two meet without a step
    var keep = false; if (laid && op < 2u && prims[k].layer < 6u) { if (scene_rock(prims[k].mat, prims[k].par.y)) { keep = true; e += select(macR_, -macR_, op == 1u); /* what covers the old wall does not end along the rim of a cut but in tongues and bays */ if (op == 1u && prims[k].layer == 5u && abs(e + h.d) < 0.32 && abs(h.d) < 0.32) { lap_ = 0.30 * gn(p * 2.9 + 31.0) + 0.12 * gn(p * 8.3 + 5.0); } } }
    //CAST if (op == 2u && prims[k].mat == 9u && prims[k].par.y >= 10.0) { if (e < 0.0) { /* mud cracks only in mud; what grows on rock or was eaten out of it not on mud, gravel or fallen stones. Flowstone runs over anything */ let ck = u32(prims[k].par.y); if (win >= 0 && coatOn(ck, prims[max(win, 0)].mat)) { /* and it thins out towards where the other begins */ let far = covO_ >= 0 && !coatOn(ck, prims[max(covO_, 0)].mat); coverCoat(k, p, select(1.0, 1.0 - 2.0 * covB_, far)); } } more = covN_ > covL_; continue; } coverOn(k, h.d, e); more = covN_ > covL_;
    //CAST if (prims[k].kind == 19u && op == 0u) { castR_ = min(castR_, h.d); if (e < castD_) { castD_ = e; castK_ = k; } }
    if (op == 0u) { if (e < h.d + ragged(k, win, p, h.d, e)) { win = i32(k); based = keep; } /* beside a grown body no wide fillet: it would swallow whatever sits on its skin */ var bl = prims[k].blend; if (win >= 0) { if (prims[win].kind == 19u) { bl = min(bl, 0.012); } } h.d = smin(h.d, e, bl); } else if (op == 1u) { if (-e > h.d) { win = i32(k); based = keep; } h.d = -smin(-h.d, e, prims[k].blend); } else if (op == 3u) { h.d = max(h.d, e); } else if (e < 0.0) { win = i32(k); } }
  if (h.d > -0.6 && flr_.y < 2.0) { let e = strewnOn(p, h.d); if (e < h.d) { h.d = e; win = i32(flk_); based = false; } else { stwS_ = 0u; } }
  //CAST if (h.d >= 0.5 && win >= 0) { if (covN_ > 0 || (prims[win].par.y >= 10.0 && prims[win].layer < 6u)) { h.d -= COVMOST; } }
  if (win >= 0) { h.mat = prims[win].mat; h.seed = prims[win].seed; h.tag = prims[win].par.yw; h.lp = vec3f(bitcast<f32>(u32(win)), 0.0, 0.0); winL_ = prims[win].layer; }
  return h;
}
fn local(h0: Hit, p: vec3f) -> Hit { var h = h0; let k = bitcast<u32>(h0.lp.x); if (k < u.cnt.x) { h.dim = prims[k].size;
    if (prims[k].kind == 12u) {
      h.lp = p-prims[k].pos;
      h.tag = vec2f(-2.0-f32(h.seed)/255.0,prims[k].round);
      return h;
    }
    // Once cut, a fragment needs only the mode, age and mineral film.
    if (prims[k].kind == 7u && h.mat == 5u && h.tag.x < 0.0) {
      let code = u32(-h.tag.x);
      let mode = code & 7u;
      let soft = select(select(0.0,0.14,mode == 1u),0.19,mode == 5u);
      let wear = prims[k].round/max(min(h.dim.x,min(h.dim.y,h.dim.z)),0.0001);
      let age = clamp((wear-soft-0.012)/0.105,0.0,1.0);
      let tint = u32(max(0.0,fract(prims[k].par.x)-0.5)*262144.0);
      h.tag.x = -f32(mode | (u32(age*15.0+0.5)<<3u) | (max(1u,tint)<<7u));
    }
    if (prims[k].kind == 9u) { h.lp = p - prims[k].pos; } else { h.lp = unrot(p - prims[k].pos, prims[k].rot); if (prims[k].kind == 0u && prims[k].par.z < 0.0) { /* the board that is here */ if (boardD(prims[k], h.lp) < 0.1) { h.lp = brdL_; h.dim = brdZ_; h.tag.x = brdI_; } } if (prims[k].kind == 1u && prims[k].par.z < -9.0) { /* a pile of blocks: the look goes by the one that is here */ let d = stackD(prims[k], p, h.lp); if (stkS_ != 0u) { h.lp = stkL_; h.dim = stkZ_; h.seed = stkS_; h.tag.y = stkZ_.x; } } if (prims[k].kind == 1u && prims[k].par.z < 0.0 && prims[k].par.z > -9.0 && prims[k].round > 0.0) { /* how much of a pile lies under mud here */ h.dim.x = -1.0 - pileSilt(prims[k], h.lp.xz, pileH(prims[k], h.lp.xz), lump(p)).x; } } if (stwS_ != 0u && prims[k].par.w <= -9.5) { /* one of the stones on the floor */ h.lp = stwL_ + p - stwP_; h.dim = stwZ_; h.seed = stwS_; h.tag = vec2f(select(1.0, 2.0, h.tag.x > 1.5 && h.tag.x < 2.5), -20.0); } } return h; }
fn dist(p: vec3f) -> f32 { let h = map(p); if (abs(h.d) < 0.5 && (!based || more)) { return h.d + scene_macro(p, local(h, p)); } return h.d; }
fn fine(p: vec3f, n: vec3f) -> f32 { let h = map(p); let b = based && !more; let l = local(h, p); return h.d + select(scene_macro(p, l), 0.0, b) - scene_micro(p, n, l); }
fn gradc(p: vec3f, e: f32) -> vec3f { let k = vec2f(1.0, -1.0); return normalize(k.xyy * dist(p + k.xyy * e) + k.yyx * dist(p + k.yyx * e) + k.yxy * dist(p + k.yxy * e) + k.xxx * dist(p + k.xxx * e) + vec3f(1e-9)); }
fn gradf(p: vec3f, n: vec3f, e: f32) -> vec3f { let k = vec2f(1.0, -1.0); return normalize(k.xyy * fine(p + k.xyy * e, n) + k.yyx * fine(p + k.yyx * e, n) + k.yxy * fine(p + k.yxy * e, n) + k.xxx * fine(p + k.xxx * e, n) + vec3f(1e-9)); }
var<private> rs: vec3u;
fn rnd() -> vec3f { rs = pcg3(rs); return vec3f(rs >> vec3u(8u)) / 16777216.0; }
fn march(o: vec3f, d: vec3f, tmax: f32, n: i32) -> f32 { var t = 0.004; for (var i = 0; i < n; i++) { let s = dist(o + d * t); if (s < 0.0008 + t * 0.0006) { return t; } t += min(s * 0.8, 1.2); if (t > tmax) { return -1.0; } } return select(t, -1.0, t > tmax * 0.98); }
fn vis(o: vec3f, l: vec3f) -> f32 { let v = l - o; let L = length(v); let d = v / L; var t = 0.012; for (var i = 0; i < 72; i++) { let s = dist(o + d * t); if (s < 0.001) { return 0.0; } t += clamp(s * 0.85, 0.006, 1.2); if (t > L - 0.02) { return 1.0; } } return 0.0; }
fn ggx(n: vec3f, v: vec3f, l: vec3f, m: Mat, soft: f32) -> vec3f { // light leaving toward v per unit irradiance x cos
  let h = normalize(v + l); let nv = max(dot(n, v), 0.02); let nl = max(dot(n, l), 0.0); let nh = max(dot(n, h), 0.0); let vh = max(dot(v, h), 0.0); let a = max(m.rough * m.rough + soft, 0.002); let a2 = a * a;
  let D = a2 / (PI * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0)); let k = a * 0.5; let G = 1.0 / ((nv * (1.0 - k) + k) * (nl * (1.0 - k) + k) * 4.0); let f0 = mix(vec3f(0.04), m.albedo, m.metal); let F = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0);
  return (m.albedo * (1.0 - m.metal) * (1.0 - F) / PI + F * D * G) * nl;
}
fn torchAt(p: vec3f) -> vec4f { // direction to it, and its strength here
  let tp = u.eye.xyz + u.right.xyz * 0.19 - u.up.xyz * 0.27 + u.fwd.xyz * 0.12; let v = tp - p; let r = length(v); let l = v / r; let ax = normalize(u.fwd.xyz * 8.0 - (u.right.xyz * 0.19 - u.up.xyz * 0.27)); let c = dot(-l, ax); let q = acos(clamp(c, -1.0, 1.0));
  // a real lamp: hot centre, a soft ring from the reflector, a wide dim spill
  let beam = exp(-q * q * 90.0) * 1.0 + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); return vec4f(l, u.torch.w * beam / (r * r + 0.02));
}
fn direct(p: vec3f, n: vec3f, v: vec3f, m: Mat) -> vec3f {
  var L = vec3f(0.0); if (u.torch.w > 0.0) { let t = torchAt(p); if (t.w > 1e-5 && dot(n, t.xyz) > 0.0) { let tp = u.eye.xyz + u.right.xyz * 0.19 - u.up.xyz * 0.27 + u.fwd.xyz * 0.12; L += ggx(n, v, t.xyz, m, 0.002) * u.torch.rgb * t.w * vis(p + n * 0.004, tp); } }
  for (var i = 0u; i < u.cnt.y; i++) { let q = lights[i]; let x = q.pos + (rnd() * 2.0 - 1.0) * q.radius * 0.6; let w = x - p; let r = length(w); if (r > q.reach) { continue; } let l = w / r; if (dot(n, l) <= 0.0) { continue; }
    var s = 1.0 / (4.0 * PI * (r * r + q.radius * q.radius)); if (q.kind == 1u) { s *= 6.0 * smoothstep(q.cone, mix(q.cone, 1.0, 0.35), dot(-l, q.dir)); } if (s * lum(q.color) < 2e-5) { continue; }
    L += ggx(n, v, l, m, q.radius / r * 0.5) * q.color * s * vis(p + n * 0.004, x - l * q.radius * 1.05); }
  return L;
}
struct Surf { p: vec3f, n: vec3f, ng: vec3f, m: Mat }
fn surface(p0: vec3f, d: vec3f, t: f32) -> Surf {
  var p = p0; let ng0 = gradc(p, 0.03); let ng = ng0; for (var i = 0; i < 3; i++) { p -= ng * fine(p, ng) * 0.9; } // settle on the finely detailed skin
  /* the card reads the heights of a covering in small steps: on ice, which is as smooth as glass, a shorter look than this showed them as glitter */ let e = max(clamp(t * 0.0007, 0.0007, 0.02), select(0.0, 0.0035, covN_ > 0 && covK_[0] == 7u)); let n = gradf(p, ng, e); let h = local(map(p), p);
  let b = 0.045; let tx = normalize(cross(ng, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(ng.y) > 0.9))); let ty = cross(ng, tx); let d0 = dist(p); let lap = (dist(p + tx * b) + dist(p - tx * b) + dist(p + ty * b) + dist(p - ty * b) - 4.0 * d0) / (b * 2.0);
  var c = Ctx(sat(lap), sat(-lap), 0.0, 0.0); let op = dist(p + ng * 0.05 + vec3f(0.0, 0.35, 0.0)); c.sky = sat(op / 0.35);
  //CAST let again = map(p); castD_ += h.d - again.d;
  var s = Surf(p, n, ng, scene_material(p, n, ng, h, c)); if (dot(s.n, d) > 0.0) { s.n = normalize(s.n - d * dot(s.n, d) * 1.02); } return s;
}
fn waterHit(o: vec3f, d: vec3f, tmax: f32) -> vec2f { var best = vec2f(tmax, -1.0); for (var i = 0u; i < u.cnt.z; i++) { let w = waters[i]; var t = -1.0; if ((w.mask.w & 0xffffu) > 0u) { t = wetSlope(w, o, d, tmax); } else if (abs(d.y) > 1e-4) { t = (w.level - o.y) / d.y; } if (t > 0.01 && t < best.x) { let q = o + d * t; if (wetTop(wetCell(w, q.xz))) { best = vec2f(t, f32(i)); } } } return best; }
fn hemi(n: vec3f, r: vec3f) -> vec3f { let a = r.x * 2.0 * PI; let z = r.y * 2.0 - 1.0; let q = sqrt(1.0 - z * z); return normalize(n + vec3f(q * cos(a), z, q * sin(a)) * 0.999); }
fn scatter(o: vec3f, d: vec3f, t: f32) -> vec3f { // dust in the air, one sample along the ray
  if (u.fog.w <= 0.0) { return vec3f(0.0); } let r = rnd(); let T = min(t, 30.0); let s = T * r.x; let p = o + d * s; var L = vec3f(0.0);
  if (u.torch.w > 0.0) { let k = torchAt(p); let tp = u.eye.xyz + u.right.xyz * 0.19 - u.up.xyz * 0.27 + u.fwd.xyz * 0.12; if (k.w > 1e-4) { L += u.torch.rgb * min(k.w, 6.0) * vis(p, tp) * 0.016; } }
  if (u.cnt.y > 0u) { let i = min(u32(r.y * f32(u.cnt.y)), u.cnt.y - 1u); let q = lights[i]; let w = q.pos - p; let rr = length(w); if (rr < q.reach) { var a = 1.0 / (4.0 * PI * (rr * rr + 0.05)); if (q.kind == 1u) { a *= 6.0 * smoothstep(q.cone, mix(q.cone, 1.0, 0.35), dot(-w / rr, q.dir)); } L += q.color * a * vis(p, q.pos - w / rr * q.radius * 1.05) * f32(u.cnt.y) * 0.08; } }
  return L * u.fog.rgb * u.fog.w * T * exp(-u.fog.w * s);
}
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) g: vec3u) {
  let px = vec2u(g.x, g.y + u.res.z); if (px.x >= u.res.x || px.y >= u.res.y) { return; } rs = vec3u(px, u.res.w * 7919u + 13u); let j = rnd();
  let uv = (vec2f(px) + j.xy) / vec2f(u.res.xy) * 2.0 - 1.0; let asp = f32(u.res.x) / f32(u.res.y);
  var o = u.eye.xyz; var d = normalize(u.fwd.xyz + u.right.xyz * uv.x * u.eye.w * asp - u.up.xyz * uv.y * u.eye.w); var T = vec3f(1.0); var L = vec3f(0.0); var depth = 0.0; let bounces = i32(u.fwd.w);
  for (var b = 0; b <= bounces; b++) {
    var t = march(o, d, 90.0, select(90, 220, b == 0)); let far = select(t, 90.0, t < 0.0); let w = waterHit(o, d, far); let hitw = w.y >= 0.0; let seg = select(far, w.x, hitw); if (b == 0) { depth = seg; }
    if (b <= 1) { L += T * min(scatter(o, d, seg), vec3f(select(0.6, 2.5, b == 0))); } T *= exp(-u.fog.w * seg);
    // are we under water?
    for (var i = 0u; i < u.cnt.z; i++) { let q = waters[i]; let m = o + d * min(seg, 0.02); if (m.y < q.level && all(m > q.lo) && all(m < q.hi) && wetIn(wetCell(q, m.xz)) && ((q.mask.w & 0xffffu) == 0u || m.y < q.level + wetUp(q, m.xz))) { T *= exp(-(1.0 - q.tint) * wetMurk(q, m.xz) * seg); L += T * q.tint * u.sky.rgb * 0.0; break; } }
    if (hitw) { let q = waters[u32(w.y)]; let p = o + d * w.x; let rp = p.xz; let dn = vec2f(gn(vec3f(rp * 3.1, 2.0)), gn(vec3f(rp * 3.1, 9.0))) * 0.012 * q.flow + vec2f(gn(vec3f(rp * 14.0, 2.0)), gn(vec3f(rp * 14.0, 9.0))) * 0.010 * q.flow; var g = vec2f(0.0); if ((q.mask.w & 0xffffu) > 0u) { let e = 0.12; g = vec2f(wetUp(q, rp + vec2f(e, 0.0)) - wetUp(q, rp - vec2f(e, 0.0)), wetUp(q, rp + vec2f(0.0, e)) - wetUp(q, rp - vec2f(0.0, e))) / (2.0 * e); } var n = normalize(vec3f(dn.x - g.x, 1.0, dn.y - g.y)); let up = d.y < dot(g, d.xz); if (!up) { n = -n; }
      let ci = max(dot(-d, n), 0.0); let f = 0.02 + 0.98 * pow(1.0 - ci, 5.0); let r = rnd(); if (r.x < f) { d = reflect(d, n); } else { let rf = refract(d, n, select(1.33, 0.752, up)); if (dot(rf, rf) < 0.1) { d = reflect(d, n); } else { d = rf; } } o = p + d * 0.004; continue; }
    if (t < 0.0) { L += T * u.sky.rgb; break; }
    let s = surface(o + d * t, d, t); let hot = select(3.0, 60.0, b == 0); L += min(T * s.m.glow, vec3f(hot)); L += min(T * direct(s.p, s.n, -d, s.m), vec3f(hot));
    if (b == bounces) { L += T * s.m.albedo * u.sky.w; break; }
    let r = rnd(); let f0 = lum(mix(vec3f(0.04), s.m.albedo, s.m.metal)); let F = f0 + (1.0 - f0) * pow(1.0 - max(dot(-d, s.n), 0.0), 5.0); let ps = clamp(F * (1.0 - s.m.rough * 0.7) + s.m.metal * 0.5, 0.02, 0.95);
    if (r.z < ps) { let a = s.m.rough * s.m.rough; d = normalize(reflect(d, s.n) + (hemi(s.n, rnd()) - s.n) * a); T *= mix(vec3f(F), max(s.m.albedo, vec3f(F)), s.m.metal) / ps; if (dot(d, s.ng) < 0.0) { break; } } else { d = hemi(s.n, r); T *= s.m.albedo * (1.0 - s.m.metal) / (1.0 - ps); }
    o = s.p + s.ng * 0.006; if (max(T.x, max(T.y, T.z)) < 0.01) { break; }
  }
  L = min(L, vec3f(60.0)); let k = px.x + px.y * u.res.x; var a = acc[k]; if (u.res.w == 0u) { a = vec4f(0.0); } acc[k] = a + vec4f(L, depth);
}
