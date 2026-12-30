// The scene as one continuous solid field (group 0), for everything the engine does with it.
struct Fld { org: vec4i, dim: vec4u, cnt: vec4u, amb: vec4f, more: vec4u } // more: how many living things, tufts of leaves, panes
@group(0) @binding(0) var<uniform> fld: Fld;
@group(0) @binding(1) var<storage, read> prims: array<Prim>;
@group(0) @binding(2) var<storage, read> cellv: array<vec2u>;
@group(0) @binding(3) var<storage, read> idx: array<u32>;
@group(0) @binding(4) var<storage, read> lights: array<Light>;
@group(0) @binding(5) var<storage, read> waters: array<Water>;
@group(0) @binding(6) var<storage, read> alive: array<Alive>;
@group(0) @binding(7) var<storage, read> tufts: array<Alive>;
@group(0) @binding(8) var<storage, read> panes: array<Pane>;
// Is a water kept as cells? Only then does idx hold rows of them for it. One without an outline has nothing there, a round one its table (seaOff): whoever reads cells asks this first
fn celled(w: Water) -> bool { return w.mask.z > 0u; }
// how far a place lies behind the shore of a round water (mask.z 0): under 0 out on it. Its table (plan.rs, Plan::sea): the middle, then half widths by angle
fn seaOff(w: Water, q: vec2f) -> f32 { let o = w.mask.x - 1u; let v = q - vec2f(bitcast<f32>(idx[o]), bitcast<f32>(idx[o + 1u])); let a = (atan2(v.y, v.x) / 6.2831853 + 1.0) * f32(w.mask.y); let i = u32(a); return length(v) - mix(bitcast<f32>(idx[o + 2u + i % w.mask.y]), bitcast<f32>(idx[o + 2u + (i + 1u) % w.mask.y]), fract(a)); }
fn waitingForFlood(w: Water, cell: u32) -> bool {
  return (w.mask.w >> 31u) != 0u && f32(cell >> 26u) * 0.025 > f32((w.mask.w >> 16u) & 8191u) * 0.001;
}
// the water cell over a place (plan.rs, wet_cell): 0 where this water does not reach
fn wetCell(w: Water, q: vec2f) -> u32 { if (any(q < w.lo.xz) || any(q >= w.hi.xz)) { return 0u; } if (!celled(w)) { return select(0u, 0x3ff8000u, w.mask.x == 0u || seaOff(w, q) < 12.0); } let c = vec2u((q - w.lo.xz) / 0.25); if (any(c >= w.mask.yz)) { return 0u; } let v = idx[w.mask.x - 1u + c.x + w.mask.y * c.y]; /* a flood has not come here yet */ if (waitingForFlood(w, v)) { return v & 0xffffu; } return v; }
fn wetTop(c: u32) -> bool { return (c >> 24u & 1u) == 1u; }
fn wetIn(c: u32) -> bool { return (c >> 25u & 1u) == 1u; }
// Sloping sheets keep the air and the film behind the current (pond).
fn wetLoad(w: Water, c: vec2i) -> u32 {
  if (!celled(w) || (w.mask.w & 0xffffu) == 0u || any(c < vec2i(0)) || any(c >= vec2i(w.mask.yz))) { return 0u; }
  let i = w.mask.x - 1u + u32(c.x) + w.mask.y * u32(c.y);
  if (waitingForFlood(w, idx[i])) { return 0u; }
  return idx[i + 2u * w.mask.y * w.mask.z];
}
// Physical bottom and surface of a film, independently of the buried
// height used to join a pool to its bank. Shared by ground and light.
fn filmColumn(w: Water, c: u32, bits: u32) -> vec2f {
  let left = select(0.0, w.hi.y - 0.02 - w.level - f32((w.mask.w >> 16u) & 8191u) * 0.001, (w.mask.w >> 31u) == 1u);
  let full = w.level + left + f32(c & 65535u) * 0.001 - 32.768 + f32(bitcast<i32>(bits << 14u) >> 26u) * 0.05;
  return vec2f(full - f32((bits >> 18u) & 127u) * 0.01, full - left * f32(bits >> 25u) / 64.0);
}
fn gasDepth(bits: u32) -> vec2f {
  let d = vec2f(f32(bits & 63u), f32((bits >> 6u) & 63u)) / 63.0;
  return d * d * 0.085;
}
// The hidden surface used to meet the bank has zero encoded depth.
// A physical film can still run over it at a different height.
fn wetFilm(w: Water, c: u32) -> bool { return wetIn(c) && (c >> 16u & select(255u, 15u, (w.mask.w >> 31u) == 1u)) == 0u; }
fn wetMurk(w: Water, q: vec2f) -> f32 { if (!celled(w) || (w.mask.w >> 31u) == 1u) { return w.murk; } return f32(wetCell(w, clamp(q, w.lo.xz + 0.01, w.hi.xz - 0.01)) >> 26u) * 0.0125 + f32((w.mask.w >> 16u) & 0x1fffu) * 0.001; }
fn wetRaw(w: Water, c: vec2i) -> f32 { let k = clamp(c, vec2i(0), vec2i(w.mask.yz) - 1); let i = w.mask.x - 1u + u32(k.x) + w.mask.y * u32(k.y); let v = idx[i]; if (v == 0u) { return 0.0; } let y = f32(v & 0xffffu) * 0.001 - 32.768; if ((w.mask.w >> 31u) == 0u) { return y; } /* a flood does not rise by the same everywhere (Water::up in plan.rs) */ return y + (w.hi.y - 0.02 - w.level - f32((w.mask.w >> 16u) & 0x1fffu) * 0.001) * f32(bitcast<i32>(idx[i + w.mask.y * w.mask.z]) >> 24u) / 127.0; }
// how high the surface of a running water stands over its level here
fn wetUp(w: Water, q: vec2f) -> f32 { let p = (q - w.lo.xz) / 0.25 - 0.5; let c = vec2i(floor(p)); let f = p - floor(p); return mix(mix(wetRaw(w, c), wetRaw(w, c + vec2i(1, 0)), f.x), mix(wetRaw(w, c + vec2i(0, 1)), wetRaw(w, c + vec2i(1, 1)), f.x), f.y); }
// by how much the surface of a running water falls in all (m), and how steep it is at the most (`slopes` in plan.rs)
// A sloping film carries a normal thickness, never a terrace of
// constant altitude. Bed is only the search hint for the solid on this
// storey. The last projection is made at the rock actually found.
struct RunFilm { bed: f32, thickness: f32, wet: f32, drift: vec2f, air: vec2f, mapped: vec2f, support: f32 }
fn runFilm(w: Water, point: vec2f, y: f32) -> RunFilm {
  var film: RunFilm;
  if (!celled(w) || (w.mask.w&65535u)==0u) {return film;}
  let p=(point-w.lo.xz)*4.0-0.5;
  let c=vec2i(floor(p));
  for (var i=0;i<4;i++) {
    let at=c+vec2i(i&1,i>>1);
    if (any(at<vec2i(0)) || any(at>=vec2i(w.mask.yz))) {continue;}
    let k=w.mask.x-1u+u32(at.x)+u32(at.y)*w.mask.y;
    let cell=idx[k];
    if (waitingForFlood(w,cell)) {continue;}
    let f=1.0-abs(vec2f(at)-p);
    let bits=idx[k+2u*w.mask.y*w.mask.z];
    film.mapped+=f.x*f.y*gasDepth(bits);
    if (!wetFilm(w,cell)) {
      if (wetTop(cell)) {
        let gap=abs(y-w.level-wetRaw(w,at));
        film.support+=f.x*f.y*(1.0-smoothstep(0.12,0.50,gap));
      }
      continue;
    }
    if (((bits>>18u)&127u)==0u) {continue;}
    let col=filmColumn(w,cell,bits);
    let weight=f.x*f.y*(1.0-smoothstep(0.24,0.68,abs(col.x-y)));
    let go=idx[k+w.mask.y*w.mask.z];
    film.drift+=weight*0.004*vec2f(f32(bitcast<i32>(go<<20u)>>20u),f32(bitcast<i32>(go<<8u)>>20u));
    film.bed+=weight*col.x;
    film.thickness+=weight*max(0.0,col.y-col.x);
    film.air+=weight*gasDepth(bits);
    film.wet+=weight;
  }
  film.bed/=max(film.wet,0.00001);
  film.drift/=max(film.wet,0.00001);
  return film;
}
fn runSurface(bed: f32, thickness: f32, up: f32) -> f32 {
  return bed + thickness/clamp(up,0.35,1.0);
}
fn wetFall(w: Water) -> f32 { return f32(w.mask.w & 0xfffu) * 0.01; }
fn wetSteep(w: Water) -> f32 { let k = f32((w.mask.w >> 12u) & 15u) / 15.0; return 8.0 * k * k; }
const CS = 2.0;
var<private> based: bool; // the broad shape (scene_macro) is already in the distance that map() gave
fn hitOf(d: f32, win: i32) -> Hit { let q = u32(win); return Hit(d, prims[q].mat, prims[q].seed, prims[q].par.yw, vec3f(bitcast<f32>(q), 0.0, 0.0), vec3f(0.0)); }
// The few solids near a point, noted once, when the field is about to be asked for many times close to it. nn < 0: no note, ask them all.
const NEARMAX = 64;
var<private> nl: array<u32, 64>; var<private> nn: i32 = -1;
fn noted(i: u32) -> u32 { return nl[i]; }
// Is it certain that this solid lies further than r from here, though its box does not? A box surrounds a slanted or bent solid with much that it never touches: of 54 solids noted at a place in a hall 13 were near, and where more than 64 were noted all 133 of the cell were asked. (plan.rs, `apart`, is the same and is tested)
fn apart(k: u32, p: vec3f, r: f32) -> bool { let kind = prims[k].kind; let op = prims[k].op; if (op == 3u) { return false; } let m = prims[k].blend + 0.02 + r;
  if (kind == 9u) { let c = prims[k].size; let b = prims[k].rot; let P = prims[k].par; let sq = select(1.0, P.x, P.x > 0.0); let iv = vec3f(1.0, 1.0 / sq, 1.0); let a = prims[k].pos; let h = (c - a) * iv; let q = (p - a) * iv; let bow = length((a - 2.0 * b.xyz + c) * iv) * 0.25; let d = length(q - h * clamp(dot(q, h) / max(dot(h, h), 1e-6), 0.0, 1.0)); return (d - bow - max(b.w, prims[k].round) - max(P.z * 2.4, P.z * -1.4)) * min(sq, 1.0) > m; }
  if (kind == 1u && prims[k].par.z >= 0.0) { let z = prims[k].size; let e = m + min(prims[k].blend * 0.6, 1.3); let l = abs(unrot(p - prims[k].pos, prims[k].rot)); if (any(l > z + e)) { return true; } return (length(l / z) - 1.0) * min(z.x, min(z.y, z.z)) > e; }
  return false; }
fn gather(p: vec3f, r: f32) { nn = -1; let c = vec3i(floor(p / CS)) - fld.org.xyz; if (any(c < vec3i(0)) || any(c >= vec3i(fld.dim.xyz))) { return; } let cv = cellv[u32(c.x) + fld.dim.x * (u32(c.y) + fld.dim.y * u32(c.z))]; var n = 0;
  for (var i = 0u; i < cv.y; i++) { let k = idx[cv.x + i]; if (all(p > prims[k].lo - r) && all(p < prims[k].hi + r)) { if (apart(k, p, r)) { continue; } if (n >= NEARMAX) { return; } nl[n] = k; n++; } } nn = n; }
// of two coats of stone over the same rock (material 9) the one whose middle is nearer shows; a white crust (tag.y) only where no flowstone came
fn coat(k: u32, p: vec3f) -> f32 { return length(unrot(p - prims[k].pos, prims[k].rot) / prims[k].size) + select(0.0, 0.45, prims[k].par.w > 0.5); }
// what the walls round here are made of, mixed where two hollows meet so that nothing jumps from one to the next: how much of them is ice, how strong their broad shape is. macR_: that shape here; laid: it is known. more: a covering of the floor still waits for its thickness. winL_: the layer of the solid one meets
// into how many slices of ice one looks (caverns.src.wgsl, iceDeep): two where splats are made. With a third one the driver made of the lamps' light (gen.wgsl, bake) a program ten times as slow, seen only where lamps hang
const DEEP: i32 = 2;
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
fn strewnOn(p: vec3f, d: f32) -> f32 { if (flr_.y > 0.55 || flw_.z <= 0.0) { return flr_.y - 0.24; } /* stones lie where they can lie: on a face steeper than some 35 degrees they would be drawn out into long pegs, there the bare rock is seen */ let lv = levelOf(prims[flS_], p, flG_); /* and that limit is no line either: sand has slid down over them here more, there less, and lies in patches on the bottom */ let sand = max(0.07 + 0.24 * gn(vec3f(p.x, 5.0, p.z) * 1.6) + 0.14 * gn(vec3f(p.x, 9.0, p.z) * 4.7), 0.0); let till = flw_.y > 0.9 * flw_.z && flw_.x < 0.13 * flw_.z;
  let off = 0.25 * select(smoothstep(0.84, 0.72, lv.x - sand), smoothstep(0.80, 0.59, lv.x - 0.37 * sand), till); return strewn(p, select(flr_.y, flr_.y / lv.y, flr_.y > 0.0) + off - clamp(flr_.x - d, 0.0, 0.0625), flw_.x / flw_.z, flw_.y / flw_.z); }
fn mixOn(k: u32, p: vec3f, d: f32, e: f32) { let o = select(d - e, -e - d, prims[k].op == 1u); lap_ = 0.0; if (o <= -1.10) { return; } let ice = prims[k].mat == 27u;
  if (ice != (mixI_ > 0.5) && o < 1.10 && d > -1.0) { lap_ = select(-1.0, 1.0, ice) * clamp(1.7 * gn(p * 0.75 + 5.0) + 0.8 * gn(p * 2.3 + 9.0), -0.80, 0.80); }
  mixI_ = mix(mixI_, select(0.0, 1.0, ice), smoothstep(-0.30, 0.30, o + lap_)); if (o <= -0.30) { return; } let t = smoothstep(-0.30, 0.30, o); let i = ice || prims[k].mat == 26u; mixA_ = mix(mixA_, select(1.0, 1.0 - 0.7 * clamp(prims[k].par.w, 0.0, 1.0), i), t); }
// where sand, mud or gravel lies up against rock no line is drawn: tongues of it lie on the rock, rock looks out of it, down to single grains. How much sooner (over 0) the loose ground owns a place where the two pass into one another; the shape stays as it is
fn ragged(k: u32, win: i32, p: vec3f, d: f32, e: f32) -> f32 { if (prims[k].layer != 4u || win < 0 || abs(d) > 0.10 || abs(e - d) > 0.17) { return 0.0; } let m = prims[k].mat; if (!(m == 2u || m == 3u || m == 4u || m == 20u) || !scene_rock(prims[win].mat, prims[win].par.y)) { return 0.0; } return clamp(0.13 * gn(p * 2.1 + 17.0) + 0.09 * gn(p * 6.7 + 3.0) + 0.05 * gn(p * 23.0) + 0.03 * gn(p * 90.0), -0.16, 0.16); }
// rays of light fan out over a whole hall: there 32 of them would wade through 32 different lists together
var<private> alone_: bool = false;
// the open land over a place that begins as rock: virgin rock ends a little under it
fn openGround(q: vec2f) -> f32 {
    let at = u32(fld.amb.w);
    let n = idx[at + 3u];
    let g = clamp((q - vec2f(bitcast<f32>(idx[at]), bitcast<f32>(idx[at + 1u]))) / bitcast<f32>(idx[at + 2u]), vec2f(0.0), vec2f(f32(n) - 1.001));
    let i = vec2u(g);
    let f = g - floor(g);
    let k = at + 4u + i.x + n * i.y;
    return mix(mix(bitcast<f32>(idx[k]), bitcast<f32>(idx[k + 1u]), f.x), mix(bitcast<f32>(idx[k + n]), bitcast<f32>(idx[k + n + 1u]), f.x), f.y);
}
fn map(p: vec3f) -> Hit {
  based = false; flr_ = vec2f(1e3); flw_ = vec3f(0.0); flD_ = 1e3; stwS_ = 0u; var grown = false; var lay_ = 0u; mixI_ = 0.0; mixA_ = 1.0; laid = false; more = false;
  //CAST castD_ = 1e3; castR_ = 1e3; covN_ = 0; covW_ = -1; covO_ = -1; covB_ = 0.0; covA_ = 0.0; covG_ = 0.0; covL_ = 0;
  var h = Hit(50.0, 0u, 0u, vec2f(0.0), vec3f(0.0), vec3f(0.0)); if (fld.dim.w == 1u) { h.d = -50.0; } if (fld.amb.w > 0.0) { h.d = clamp((p.y - openGround(p.xz) + 0.2) * 0.8, -50.0, 50.0); } var win = -1; var strew = false;
  var cv = vec2u(0u, u32(max(nn, 0))); if (nn < 0) { let c = vec3i(floor(p / CS)) - fld.org.xyz; if (any(c < vec3i(0)) || any(c >= vec3i(fld.dim.xyz))) { return h; } cv = cellv[u32(c.x) + fld.dim.x * (u32(c.y) + fld.dim.y * u32(c.z))]; }
  // the broad shape is asked for in one place only (the driver copies it to every place that asks): before the first thing set on the finished surface, and at the end
  for (var i = 0u; i <= cv.y; ) { let end = i == cv.y; var k = 0xffffffffu; if (!end) { if (nn < 0) { k = idx[cv.x + i]; } else { k = noted(i); } }
    // The card asks for 32 points at once, each with a list of its own, and those are seldom quite alike: one solid more in one of them, and from there on every point was at another solid, and the ways of all kinds of solids were gone one after the other. So all take the lowest number any of them still has before it, and who has not got that one waits
    //SUB if (!alone_ && k != subgroupMin(k)) { continue; }
    i++; if (end) { k = 0u; }
    /* and what lies on the floors comes before all that fell on them or grew there: ice, mud or lava reaches round a foot, not in a ring about it. (Asked by the layer alone: that is the same in every cell of the grid) */ let first = !grown; let up = select(prims[k].layer, 0u, end); /* a way cut through a pile, or through a bank far from the old wall: the wall's broad shape is not known yet, and the cut wants it. Given to the cut alone at the end it made a step where cut and pile meet, and a step is a hole: rock on one side, air on the other, and no surface */ let late = !end && !laid && up >= 4u && up < 6u && prims[k].op < 2u && all(p > prims[k].lo - 0.6) && all(p < prims[k].hi + 0.6) && scene_rock(prims[k].mat, prims[k].par.y);
    let old = select((first && up >= 4u) || (more && up > lay_ && up > 4u), !based || more, end) && win >= 0 && abs(h.d) < 0.5; if (old || late) { let m = scene_macro(p, local(hitOf(h.d, select(i32(k), win, old)), p)); if (old) { h.d += m; }
      if (!end) { if (first || !old) { laid = true; macR_ = m; } if (old) { more = false; }
      //CAST if (first || !old) { macR_ = covR_; } if (old) { covL_ = covN_; }
      } if (old) { based = true; } } if (end || up >= 4u) { grown = true; }
    if (!strew && (end || up >= 6u)) { strew = true; if (h.d > -0.6 && flr_.y < 2.0) { let e = strewnOn(p, h.d); if (e < h.d) { h.d = e; win = i32(flk_); based = false; } else { stwS_ = 0u; } } }
    lay_ = max(lay_, up); if (end) { break; } let op = prims[k].op; let bd = length(max(max(prims[k].lo - p, p - prims[k].hi), vec3f(0.0))); // its box is this far away: can it still matter?
    if (bd > 1.5) { continue; } if (bd > 0.0 && ((op == 0u && bd > h.d + 0.35) || (op == 1u && 0.35 - bd < h.d) || op == 2u)) { continue; }
    soFar_ = max(select(-h.d, h.d, op == 0u), 0.0) + prims[k].blend + 0.01; var e = sdPrim(prims[k], p); if (op < 2u && prims[k].layer < 4u) { mixOn(k, p, h.d, e); } else { lap_ = 0.0; if (op < 2u && prims[k].layer < 6u && (flr_.y < 1e2 || prims[k].par.w <= -9.5)) { floorOn(k, win, p, h.d, e); } }
    // rock and ice that lie on the shaped wall, or are cut into it, bear the same broad shape: so the two meet without a step
    var keep = false; if (laid && op < 2u && prims[k].layer < 6u) { if (scene_rock(prims[k].mat, prims[k].par.y)) { keep = true; e += select(macR_, -macR_, op == 1u); /* what covers the old wall does not end along the rim of a cut but in tongues and bays */ if (op == 1u && prims[k].layer == 5u && abs(e + h.d) < 0.32 && abs(h.d) < 0.32) { lap_ = 0.30 * gn(p * 2.9 + 31.0) + 0.12 * gn(p * 8.3 + 5.0); } } }
    //CAST if (op == 2u && prims[k].mat == 9u && prims[k].par.y >= 10.0) { if (e < 0.0) { /* mud cracks only in mud; what grows on rock or was eaten out of it not on mud, gravel or fallen stones. Flowstone runs over anything */ let ck = u32(prims[k].par.y); if (win >= 0 && coatOn(ck, prims[max(win, 0)].mat)) { /* and it thins out towards where the other begins */ let far = covO_ >= 0 && !coatOn(ck, prims[max(covO_, 0)].mat); coverCoat(k, p, select(1.0, 1.0 - 2.0 * covB_, far)); } } more = covN_ > covL_; continue; } coverOn(k, h.d, e); more = covN_ > covL_;
    //CAST if (prims[k].kind == 19u && op == 0u) { castR_ = min(castR_, h.d); if (e < castD_) { castD_ = e; castK_ = k; } }
    if (op == 0u) { if (e < h.d + ragged(k, win, p, h.d, e)) { win = i32(k); based = keep; } /* beside a grown body no wide fillet: it would swallow whatever sits on its skin */ var bl = prims[k].blend; if (win >= 0) { if (prims[win].kind == 19u) { bl = min(bl, 0.012); } } h.d = smin(h.d, e, bl); } else if (op == 1u) { if (-e > h.d) { win = i32(k); based = keep; } h.d = -smin(-h.d, e, prims[k].blend); } else if (op == 3u) { h.d = max(h.d, e); } else if (e < 0.0) { if (prims[k].mat == 9u && win >= 0) { if (prims[win].mat == 9u && coat(k, p) > coat(u32(win), p)) { continue; } } win = i32(k); } }
  //CAST if (h.d >= 0.5 && win >= 0) { if (covN_ > 0 || (plain_ && plainN_ > 0) || (prims[win].par.y >= 10.0 && prims[win].layer < 6u)) { h.d -= COVMOST; } }
  if (win >= 0) { h.mat = prims[win].mat; h.seed = prims[win].seed; h.tag = prims[win].par.yw; h.lp = vec3f(bitcast<f32>(u32(win)), 0.0, 0.0); winL_ = prims[win].layer; }
  return h;
}
fn local(h0: Hit, p: vec3f) -> Hit { var h = h0; let k = bitcast<u32>(h0.lp.x); if (k < fld.cnt.x) { h.dim = prims[k].size;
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
    if (prims[k].kind == 9u) { h.lp = p - prims[k].pos; } else { h.lp = unrot(p - prims[k].pos, prims[k].rot); if (prims[k].kind == 0u && prims[k].par.z < 0.0) { /* the board that is here */ if (boardD(prims[k], h.lp) < 0.1) { h.lp = brdL_; h.dim = brdZ_; h.tag.x = brdI_; } } if (prims[k].kind == 1u && prims[k].par.z < -9.0) { /* a pile of blocks: the look goes by the one that is here */ let d = stackD(prims[k], p, h.lp); if (stkS_ != 0u) { h.lp = stkL_; h.dim = stkZ_; h.seed = stkS_; if (h.tag.x >= 0.0) { h.tag.y = stkZ_.x; } } } if (prims[k].kind == 1u && prims[k].par.z < 0.0 && prims[k].par.z > -9.0 && prims[k].round > 0.0) { /* how much of a pile lies under mud here */ var heap = prims[k]; heap.round = fract(heap.round); h.dim.x = -1.0 - pileSilt(heap, h.lp.xz, pileH(heap, h.lp.xz), lump(p)).x; } } if (stwS_ != 0u && prims[k].par.w <= -9.5) { /* one of the stones on the floor */ h.lp = stwL_ + p - stwP_; h.dim = stwZ_; h.seed = stwS_; h.tag = vec2f(select(1.0, 2.0, h.tag.x > 1.5 && h.tag.x < 2.5), -20.0); } } return h; }
fn dist(p: vec3f) -> f32 { return map(p).d; }
fn fine(p: vec3f, n: vec3f) -> f32 { let h = map(p); return h.d - scene_micro(p, n, local(h, p)); }
// one call in a loop, not four: the driver copies the whole scene to every place it is called from
fn tet(i: i32) -> vec3f { return vec3f(f32(((i + 3) >> 1u) & 1), f32((i >> 1u) & 1), f32(i & 1)) * 2.0 - 1.0; }
fn gradc(p: vec3f, e: f32) -> vec3f { var g = vec3f(1e-9); for (var i = 0; i < 4; i++) { let k = tet(i); g += k * dist(p + k * e); } return normalize(g); }
fn gradf(p: vec3f, n: vec3f, e: f32) -> vec3f { var g = vec3f(1e-9); for (var i = 0; i < 4; i++) { let k = tet(i); g += k * fine(p + k * e, n); } return normalize(g); }
// how the surface bends round p: > 0 on a corner that sticks out, < 0 in a hollow
fn bend(p: vec3f, t: vec3f, u: vec3f, b: f32) -> f32 { var s = 0.0; for (var i = 0; i < 5; i++) { var o = vec3f(0.0); var w = -4.0; if (i > 0) { w = 1.0; o = select(t, u, i > 2) * select(1.0, -1.0, (i & 1) == 0); } s += w * dist(p + o * b); } return s / (b * 2.0); }
fn vis(o: vec3f, l: vec3f, n: i32) -> f32 { let v = l - o; let L = length(v); let d = v / L; var t = 0.015; for (var i = 0; i < n; i++) { let s = dist(o + d * t); if (s < 0.001) { return 0.0; } t += clamp(s * 0.9, 0.008, 1.2); if (t > L - 0.02) { return 1.0; } } return 0.0; }
// the lamps that can reach this place: where their numbers stand in idx, and how many (a coarse index behind the one of the solids)
fn lampsAt(p: vec3f) -> vec2u { if (fld.org.w == 0) { return vec2u(0u); } let lo = fld.org.xyz >> vec3u(2u); let n = ((fld.org.xyz + vec3i(fld.dim.xyz) - 1) >> vec3u(2u)) - lo + 1; let c = vec3i(floor(p / 8.0)) - lo; if (any(c < vec3i(0)) || any(c >= n)) { return vec2u(0u); } return cellv[fld.org.w + c.x + n.x * (c.y + n.y * c.z)]; }
@group(0) @binding(9) var arts: texture_2d_array<f32>;
var<private> FOOT_: f32 = 0.004; // how much of the world one question stands for just now (metres)
// a real painting: which one, where on it (0,0 top left), how high it hangs in metres. Linear light.
fn art(layer: u32, uv: vec2f, high: f32) -> vec3f { let top = i32(textureNumLevels(arts)) - 1; let full = f32(textureDimensions(arts, 0).y); let m = clamp(i32(log2(max(FOOT_ * full / max(high, 0.05), 1.0)) + 0.3), 0, top); let n = vec2i(textureDimensions(arts, m)); let q = clamp(uv, vec2f(0.0), vec2f(1.0)) * vec2f(n) - 0.5; let a = vec2i(floor(q)); let f = q - floor(q); let l = i32(layer % textureNumLayers(arts)); var c = vec3f(0.0);
  for (var i = 0; i < 4; i++) { let o = vec2i(i & 1, i >> 1u); let w = mix(1.0 - f, f, vec2f(o)); let v = textureLoad(arts, clamp(a + o, vec2i(0), n - 1), l, m).rgb; c += v * v * w.x * w.y; } return pow(c, vec3f(1.1)); }
