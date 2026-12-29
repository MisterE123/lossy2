// Shallow water on linked 8 cm pages. Courses name supplies, the solid field sets the bed.
@group(1) @binding(0) var<uniform> wu: Wu;
@group(1) @binding(1) var<storage, read_write> wsa: array<vec4f>;
@group(1) @binding(2) var<storage, read_write> wsb: array<vec4f>;
@group(1) @binding(3) var<storage, read_write> wbd: array<vec4f>;
@group(1) @binding(4) var<storage, read_write> wcs: array<atomic<u32>>;
@group(1) @binding(5) var<storage, read_write> wtell: array<vec4f, 15>;
fn flowCellOf(g: vec3u) -> vec2i {
  if (wu.org.w!=2) {return wu.org.xy+((vec2i(g.xy)-wu.org.xy)&vec2i(WN-1));}
  useWaterPage(pageWord(i32(g.z),3u).z);
  return waterCorner+vec2i(g.xy);
}
fn flowPosition(k:u32) -> vec2i {
  if (wu.org.w!=2) {return flowCellOf(vec3u(k&255u,k>>8u,0u));}
  return pageWord(i32(k>>8u),0u).xy+vec2i(i32(k&15u),i32((k>>4u)&15u));
}
// The page names its course. The survey gives a starting height for
// the vertical rock search, never a substitute for the solid.
// At a covered passage start inside the specified storey.
var<private> onFilm: RunFilm;
var<private> which: i32; var<private> lid: bool; var<private> floor_: vec2f; var<private> by: vec2f;
// The ground that the plan has under a cell of water, from the least to the most that its rounded depth allows (plan.rs, wet_cell; `over`). The depth of a flood's sheet is counted from its highest stand, not from where the flood is now
fn wetFloor(w: Water, c: u32) -> vec2f { var y = w.level + f32(c & 0xffffu) * 0.001 - 32.768; if ((w.mask.w >> 31u) == 1u) { y += w.hi.y - 0.02 - w.level - f32((w.mask.w >> 16u) & 0x1fffu) * 0.001 - f32((c >> 16u) & 15u) * 0.5; return max(vec2f(y, y + 0.5), vec2f(w.lo.y)); } y -= f32((c >> 16u) & 255u) * 0.1; return max(vec2f(y, y + 0.1), vec2f(w.lo.y)); }
fn courseRest(i:i32,q:vec2f) -> vec2f {
  which=-1; onFilm=RunFilm(); lid=false; by=q;
  let w=waters[i];
  let c=wetCell(w,q);
  if ((c&65535u)==0u) {return vec2f(0);}
  var l=w.level;
  if ((w.mask.w&65535u)>0u) {l+=wetUp(w,q);}
    var e = c; var p = q; if (!wetIn(c)) { for (var j = 0; j < 4 && !(wetIn(e) && wetTop(e)); j++) { let a = q + 0.25 * vec2f(f32(((j + 1) & 1) * (1 - j)), f32((j & 1) * (2 - j))); let d = wetCell(w, a); if (wetIn(d)) { e = d; p = a; } } } var low = vec2f(l); if (wetIn(e)) { low = min(wetFloor(w, e), low); }

    var run: RunFilm;
    if (wetFilm(w,c) && (w.mask.w&65535u)!=0u) {
      let bits=wetLoad(w,vec2i((q-w.lo.xz)*4.0));
      if (((bits>>18u)&127u)!=0u) {
        run=runFilm(w,q,filmColumn(w,c,bits).x);
        if (run.thickness<=0.0) {return vec2f(0);}
        l=run.bed+run.thickness;
        low=vec2f(run.bed,run.bed+0.01);
      }
    }
  which=i;
  onFilm=run;
  lid=wetIn(e) && !wetTop(e) && !wetFilm(w,e);
  floor_=low;
  by=select(q,p,lid);
  return vec2f(l,select(0.75,1.0,wetIn(e)));
}
// Surveyed current and roof flag. The page owns the storey.
// The map has one current for 25 cm, the water cells are 8 cm wide. Taken
// as steps it heaps water up at every seam, and the surface never rests:
// so it goes over smoothly from one place of the map to the next. A dry
// neighbour does not count.
fn driftOf(w: Water, c: vec2u) -> vec2f {
  let v = idx[w.mask.x - 1u + c.x + w.mask.y * c.y + w.mask.y * w.mask.z];
  return vec2f(f32(bitcast<i32>(v << 20u) >> 20u), f32(bitcast<i32>(v << 8u) >> 20u)) * 0.004;
}
fn driftAt() -> vec4f {
  let o = vec4f(0.0, 0.0, select(0.0, 1.0, lid), 0.0);
  if (which < 0) { return o; }
  let w = waters[which];
  if (!celled(w) || any(by < w.lo.xz)) { return o; }
  let p = (by - w.lo.xz) / 0.25;
  let c = vec2u(p);
  if (any(c >= w.mask.yz)) { return o; }
  let own = driftOf(w, c);
  if (lid) { return vec4f(own, o.zw); }
  let base = floor(p - 0.5);
  let f = p - 0.5 - base;
  var go = vec2f(0.0);
  for (var i = 0; i < 4; i++) {
    let side = vec2f(f32(i & 1), f32(i >> 1));
    let at = vec2u(clamp(base + side, vec2f(0.0), vec2f(w.mask.yz) - 1.0));
    let part = mix(1.0 - f, f, side);
    let wet = idx[w.mask.x - 1u + at.x + w.mask.y * at.y] != 0u;
    go += part.x * part.y * select(own, driftOf(w, at), wet);
  }
  return vec4f(go, o.zw);
}
// Land beside the water: it has a height there only so that the surface runs on. Were it taken for water, all lower ground beside a brook would fill up to it: a hall under half a metre of water that nobody had planned, and of which only the edge was to be seen. How far under that height it is dry
fn flowLand(rest: f32, bed: f32, w: f32) -> f32 { return select(0.0, min(bed - rest - 0.003, 0.0), w < 0.9); }
// Initialise new pages before their first flux. Refresh a fraction of retained beds as the world changes.
// Where the ground of a cell is: the first ground under a place that is known to lie in its water. Under the open sky of the cave that place is the surface; under rock it is the planned ground itself, for between that and the surface there may be a roof. If the place lies in rock (a bank, a hump, a depth that was rounded) the air over it is looked for first, 40 cm up at most; if there is none this is a wall, and its ground lies high over the water. Down it goes 8 cm at a time at least, or beside a steep wall it would never arrive, and once it is in rock it halves the way between.
// Under rock it goes on up from there to the roof: so much water stands in the passage, however high its level would be in the open.
// How the water stands is kept as long as it is the same water. It is another one if it lies on other ground, or stands at quite another height: a flood takes a minute for 30 cm, and each cell looks again after a second or some. Then nothing stays of what was here, neither speed nor mud nor the state of the ground
// How fast water h deep goes under the map's current once it is steady: as much as `flowPull` gives it (half the difference a second) the ground takes away (flowDrag). Water that is new in the square begins so. From rest a deep stream would need half a minute, and who comes to it would find it standing
fn flowSteady(go: vec2f, h: f32) -> vec2f { let c = 9.8 * 0.0016 / pow(max(h, FILM), 1.333); let s = length(go); return go * 2.0 / (1.0 + sqrt(1.0 + 8.0 * c * s)); }
@compute @workgroup_size(8, 8) fn ground(@builtin(global_invocation_id) g: vec3u) { let c = flowCellOf(g); let k = wvAt(c); let old = wbd[k]; let known = old.z == wvKey(c); let turn = g.y + g.x * 7u + u32(wu.org.z); if (known && wu.at.w < 0.5 && (turn & 15u) != 0u) { return; }
  let q = (vec2f(c) + 0.5) * WD;
  var course=0;
  if (wu.org.w==2) {course=pageWord(waterSlot,0u).z;}
  var r=courseRest(course,q);
  var on=driftAt();
  // Fraction of the course that is an open sheet. A rivulet shares
  // the same solver, but its bed remains visible through the wet skin.
  on.w=1.0-onFilm.wet;
  if (onFilm.thickness>0.0) {
    on=vec4f(onFilm.drift,on.z,on.w);
    if (known && old.w==r.y && abs(old.x-onFilm.bed)<0.38 && on.z==wsa[k+DRIFT].z && on.w==wsa[k+DRIFT].w && ((turn >> 4u)+g.x*5u)%4u!=0u) {return;}
  }
  let look = !known || r.y != old.w || on.z != wsa[k + DRIFT].z || abs(r.x - old.y) > 0.05; let same = on.z == wsa[k + DRIFT].z; wsa[k + DRIFT] = on;
  /* it rises or falls a little: the water itself has to follow */ if (onFilm.thickness<=0.0 && !look && ((turn >> 4u) + g.x * 5u) % 4u != 0u) { wsa[k].x -= r.x - old.y; wbd[k].y = r.x; return; }
  var bed = 0.0; var kind = 0.0; var room = 0.0; if (r.y > 0.5) { nn = -1; let start = select(r.x, floor_.x, lid); let most = 0.4 + select(0.0, floor_.y - floor_.x, lid); var y = start; var up = true; var h: Hit; var air = y; var rock = -1e9; var found = false; var hb = h; for (var i = 0; i < 100; i++) { h = map(vec3f(q.x, y, q.y)); if (found) { /* towards the roof */ if (h.d < 0.004) { y += min(h.d, 0.0); break; } y += max(h.d, 0.08); if (y >= r.x) { y = r.x; break; } continue; }
    if (up && h.d < 0.0) { if (y - start > most) { break; } y += 0.05; continue; } up = false; if (h.d < 0.0) { rock = y; } else { air = y; } if (air - rock < 0.004 || (h.d >= 0.0 && (h.d < 0.004 || start - y > 3.0))) { found = true; bed = y; hb = h; if (!lid) { break; } y += 0.08; continue; } /* far from everything the scene only says "nothing near": no longer steps, or the bed is passed by */ if (rock < -1e8) { y -= clamp(h.d, 0.08, 0.5); continue; } y = 0.5 * (air + rock); } if (!found) { bed = y; hb = h; } kind = f32(scene_bed(vec3f(q.x, bed, q.y), hb)); if (up) { bed = r.x + 9.0; } room = max(y - bed, 0.05); }
  if (onFilm.thickness>0.0) {
    let up=map(vec3f(q.x,bed+0.05,q.y)).d/0.05;
    // Outside the mapped contact band this is rock on another floor.
    if (abs(bed-onFilm.bed)<0.42) {r.x=runSurface(bed,onFilm.thickness,up);}
    else {r.y=0.0;}
  }
  // A bank hint may continue over an air gap above a lower pool.
  // Only extend the connected shallows onto nearby solid.
  if (r.y>0.9 && !wetIn(wetCell(waters[course],q)) && bed<floor_.x-0.12) {r.y=0.0;}
  var a = wsa[k]; var m = wsa[k + SILT]; let other = !known || r.y < 0.5 || old.w < 0.5 || abs(bed - old.x) > 0.3 || abs(r.x - old.y) > 0.3;
  let o = flowLand(r.x, bed, r.y); var full = select(0.0, max(r.x + o - bed, 0.0), r.y > 0.5); if (on.z > 0.5) { full = min(full, room); }
  if (other) { a = vec4f(o, select(vec2f(0.0), flowSteady(on.xy, full), full > FILM && on.z < 0.5), 0.0); m = vec4f(0.0, 0.0, full, kind + 0.99); } else if (on.z > 0.5 || !same) { /* under rock it is always full, up to the roof */ a.x = o; m = vec4f(m.xy, full, kind + fract(m.w)); } else { /* the surface stays where it is, though the ground was found some millimetres higher or lower */ a.x -= r.x - old.y; if (m.z > FILM) { m.z = max(m.z + old.x - bed, 0.0); } m.w = kind + fract(m.w); }
  wsa[k] = a; wsa[k + SILT] = m; if (other || !same) {
    wsa[k + PRESS] = vec4f(0.0);
    wsa[k+MIX]=vec4f(0);
    // The active halo reads its sleeping neighbours at the half step.
    wsb[k]=a;
    wsb[k+SILT]=m;
    wsb[k + HALF_PRESS] = vec4f(0.0);
    if (wu.org.w==2) {wsb[k+HALF_MIX]=vec4f(0);}
  } if (other) { wsa[k + PASSED] = vec4f(0.0); } wbd[k] = vec4f(bed, r.x, wvKey(c), r.y); }
// one cell: height of its surface, its ground, its rest, is there water of any kind, how far under its rest it is dry, how the water goes at its two far faces
struct Pot { s: f32, b: f32, r: f32, ok: bool, dry: f32, v: vec2f }
fn potOf(b: vec4f, a: vec4f) -> Pot { if (b.w < 0.5) { return Pot(0.0, 0.0, 0.0, false, 0.0, vec2f(0.0)); } return Pot(b.y + a.x, b.x, b.y, true, flowLand(b.y, b.x, b.w), a.yz); }
// Crossing a page boundary follows the same course on both sides.


fn flowA(c: vec2i) -> Pot { return potOf(wvBed(c), wsa[wvAt(c)]); }
fn flowB(c: vec2i) -> Pot { return potOf(wvBed(c), wsb[wvAt(c)]); }
// how the water of a cell goes at its far faces, for the cells whose ground is not asked for
fn goB(c:vec2i) -> vec2f {let k=wvAt(c); if (k==SILT || (wu.org.w!=2 && !wvIn(c))) {return vec2f(0);} return wsb[k].yz;}
// the ground holds it back (Manning, n = 0.04: stones and rough rock): dv/dt = -g n n v v / h^(4/3), solved for the end of the step, so that the thinnest film is braked and never thrown back
fn flowDrag(v: f32, h: f32) -> f32 { return 2.0 / (1.0 + sqrt(1.0 + 4.0 * wu.at.y * 9.8 * 0.0016 * v / pow(h, 1.333))); }
// ---- what is stirred up
// Kept as mass over each square metre of ground, in two kinds, mud and sand, each counted by how much light it takes away (3 / (density * width of the grain) square metres per kg: a gram of clay clouds as much as fifty of sand). Divided by the depth it is the murk per metre. `heave` carries it; here is what goes on within a cell: it sinks, and it is lifted.
// How fast the two sink in still water (m/s). Mud: single plates of clay would hang for days, but in water full of lime they cling together to flakes, which sink half a millimetre a second. Sand of 0.2 mm: 2 cm a second (Ferguson and Church 2004)
const FALL = vec2f(0.0005, 0.02);
// Water faster than this lifts loose mud and fine sand off the ground, and lets nothing sink that it carries (m/s; Hjulstrom)
const HOLD = 0.25;
// what lifting gives in a second for each time that the pull on the ground, which goes with the square of the speed, is above what the ground bears (Partheniades). Mud: 0.8 g per square metre, 200 square metres of shade per kg
const LIFT = 0.17;
// how much of the ground is loose, as mud and as sand (scene_bed): rock, mud, silt, sand among gravel, clay among blocks
const LOOSE = array<vec2f, 5>(vec2f(0.0), vec2f(1.0, 0.0), vec2f(0.30, 0.50), vec2f(0.08, 0.17), vec2f(0.20, 0.0));
// Ground above the everyday water has a skin of loose dirt, so much of it: once that is washed off, water that keeps running over it stays clear
const SKIN = 3.0;
// v: how the water goes here. What the everyday water can lift off its bed it has long carried off: only what is not everyday lifts anything, that is feet, a body that falls in, and water that runs over ground some centimetres above its rest, as long as the skin there lasts (fract of m.w: how much of it is left)
fn stirred(c: vec2i, me: Pot, v: vec2f) -> vec4f { var m = wsa[wvAt(c) + SILT]; let dt = wu.at.y; let run = dot(v, v) / (HOLD * HOLD); m = vec4f(m.xy * exp(-dt * FALL / max(m.z, 0.005) * max(1.0 - run, 0.0)), m.zw); if (m.w < 1.0 || me.s <= me.b) { return m; }
  let q = (vec2f(c) + 0.5) * WD; let skin = fract(m.w); let kind = u32(m.w); let wash = min(smoothstep(0.02, 0.06, me.b - me.r) * max(run - 1.0, 0.0), max(skin - 0.001, 0.0) * SKIN / (dt * LIFT)); var lift = wash;
  lift += padStir(q, me.b);
  let t = wsa[wvAt(c)+PRESS].zw;
  if (t.x>0.0 && wu.rain.x>0.0) {
    let reach = wsa[wvAt(c)+MIX].y/max(t.y,1e-9);
    let bedSpeed = min(1.6,0.32*reach/max(m.z,0.02));
    lift += max(0.0,bedSpeed*bedSpeed/(HOLD*HOLD)-1.0)*sat(t.x*35.0);
  }
  var loose = LOOSE; return vec4f(m.xy + dt * LIFT * lift * loose[min(kind, 4u)], m.z, m.w - wash * dt * LIFT / SKIN); }
// ---- how push is handed on
// Behind the current of each cell: how much water went over its two far faces in the last step (m of depth), and how much through its middle along x and z. `heave` knows it
const PASSED = 196608u;
// Speed is not carried, push is: water that comes to a face brings its own speed, and counts by how much of it there is (Stelling and Duinmeijer 2003). These are the very amounts that `heave` took out of one cell and put into the next, so on flat ground no push is made or lost. A film of a few centimetres that falls over a lip into two metres of water brings its small push and no more. (Before, the speed itself was looked up where the water had come from: the whole deep column took on that of the film, and at the foot of a lip the pool stood open a metre deep.)
// What goes through the middle of a cell leaves the one face and comes to the other: both have to count the same. Where the ground steps up or down only the water over the higher side can go through, and only that part of what moves along the step in the deeper cell counts. x: how deep it is, the mean of both sides, y, z: which part of each of the two columns
fn sill(a: Pot, ha: f32, b: Pot, hb: f32) -> vec3f { let l = max(a.b, b.b); let x = max(a.b + ha - l, 0.0); let y = max(b.b + hb - l, 0.0); return vec3f(0.5 * (x + y), x / max(ha, FILM), y / max(hb, FILM)); }
// the speed v of a face with m of water, after so much came in from its four sides (what went out is less than nothing), at these speeds
// Inelastic mixing at a face loses exactly half the incoming
// velocity variance. Accumulate both components once per dual cell.
var<private> shearWork: f32;
fn handed(v: f32, m: f32, q: vec4f, w: vec4f) -> f32 {
  let incoming=max(q,vec4f(0));
  let mass=max(max(m,dot(incoming,vec4f(1))),1e-6);
  let dv=w-v;
  let change=dot(incoming,dv)/mass;
  shearWork+=0.5*max(0.0,dot(incoming,dv*dv)-mass*change*change);
  return v+change;
}
// where the numbers of a cell lie, or -1 if there is no water of ours
fn whose(c: vec2i) -> i32 { return select(-1, i32(wvAt(c)), wvBed(c).w > 0.5); }
fn numbers(k: i32, plane: u32) -> vec4f { if (k < 0) { return vec4f(0.0); } return wsa[u32(k) + plane]; }
// How hard the current of the map pulls (1/s) at water in the open, h deep, that goes at `off` beside it. It stands for the slope that a map of level steps does not show, and such a slope pulls no harder than the ground can hold water of that speed. A shallow brook comes to its speed as fast as it always did, and to the same one; but deep water is not driven round: with half its difference a second, whatever the depth, a stream that leaves a pool along one side of it turned the whole pool at 0.4 m/s, for a push that is not the same on all paths makes a whirl, and a slope never does
fn flowPull(go: vec2f, off: vec2f, h: f32) -> f32 { return min(0.5, 9.8 * 0.0016 * dot(go, go) / (pow(max(h, FILM), 1.333) * max(length(go - off), 0.001))); }
// The most by which the heights of two cells beside each other count (m). Over a lip water falls free, and no more than the edge of it pulls on what is above: 5 cm. But where both stand over the sill they are one water, and the whole difference presses, as far as the lower one reaches. (With 5 cm there too a notch at the foot of a lip, into which films fall from three sides, stayed a metre lower than the pool before it.)
fn flowHeld(a: Pot, b: Pot) -> f32 { return max(0.05, min(a.s, b.s) - max(a.b, b.b)); }
// A wave only moves the top of a deep column. Its pressure gradient, averaged
// over the column, is the hydrostatic one times tanh(kh)/(kh). Approximate
// that factor by a constant plus two terms w/(1 + (kh/f)^2). The first pole
// of tanh gives f = pi/2 and w = 8/pi^2. The second represents the tail,
// leaving about half a cell of water moving at the shortest grid scales.
// The weights sum to one at k = 0. Use the same 2.5 m as the flux in heave.
//
// Instead of solving two Helmholtz equations each step, let their pressures
// travel across the grid. In half-step and cell units each satisfies
// p'' = spring * (share * eta - p + reach * laplacian(p)) + damp * (share * eta' - p').
// The derivative of eta matters: lagging pressure alone pumps waves up.
// Advance once in shove and once in heave. Each reads its own previous value
// and only the other time slice at neighbours. The largest squared frequency
// is spring * (1 + 8 * reach) <= 3, below the leapfrog limit 4 - 2*damp.
// eddy viscosity of gently moving water (m2/s)
const EDDY = 0.001;
const PRESS = 262144u;
const HALF_PRESS = 131072u;
fn column(a: Pot) -> f32 { return clamp(a.r - a.b, 0.0, 2.5); }
// Linear waves about the planned level. Leave the slope of the stream and
// the excess head of bores hydrostatic. Limit the linear part by both
// relative amplitude and grid-scale steepness, |eta| / min(h, dx) <= 0.15.
fn signal(a: Pot, x: f32) -> f32 { let limit = 0.15 * min(column(a), WD); return clamp(x, -limit, limit); }
fn sharedDepth(a: Pot, b: Pot) -> f32 { return min(min(a.r, b.r) - max(a.b, b.b), 2.5); }
fn pressure(k: u32, midStep: bool) -> vec2f {
  if (midStep) { return wsb[k + HALF_PRESS].xy; }
  return wsa[k + PRESS].xy;
}
// Where the bed steps, both sides have to count alike. With one share of the
// excess taken by the face and the reach of the pressure by each cell, a
// shallow place beside a deep one (a post, a ladder, a stone just under the
// surface) made waves out of nothing: up to 700 times as high in a second,
// until the limit above held them, and a tank shook for ever. So the share
// belongs to a cell and is used twice, going in and coming out, and the
// reach belongs to a face. Then the whole is symmetric and cannot gain.
fn wavePole(h: f32) -> vec2f { let r = WD / max(h, WD); return vec2f(1.54 * r, 4.5 * r + 0.108); }
fn waveShare(a: Pot) -> vec2f {
  let w = max(1.0 - 0.55 * WD / max(column(a), FILM), 0.0);
  return sqrt(vec2f(min(w, 0.82), max(w - 0.82, 0.0)));
}
fn waveAcross(c: vec2i, a: Pot, b: Pot, p: vec2f, midStep: bool) -> vec2f {
  let h = sharedDepth(a, b);
  if (!b.ok || h <= FILM) { return vec2f(0.0); }
  let f = wavePole(h);
  return (pressure(wvAt(c), midStep) - p) / (f * f);
}
fn advancePressure(a: Pot, p: vec2f, old: vec2f, lap: vec2f, change: f32) -> vec2f {
  let h = column(a);
  if (h <= FILM) { return vec2f(0.0); }
  let freq = wavePole(h);
  let z = freq * freq;
  let spring = min(vec2f(0.35), 3.0 / (8.0 + z)) * z;
  let damp = min(0.3 * sqrt(spring), vec2f(0.1));
  let part = waveShare(a);
  return p + (1.0 - damp) * (p - old) + spring * (part * (signal(a, a.s - a.r) + 0.5 * change) - p + lap)
           + damp * part * change;
}
// what the pressure of the short waves takes off the height of a cell
fn waveRelief(a: Pot, p: vec2f) -> f32 { let part = waveShare(a); return dot(part, p - part * signal(a, a.s - a.r)); }
fn waveHead(a: Pot, b: Pot, pa: vec2f, pb: vec2f) -> f32 {
  var head = max(b.s, b.b) - max(a.s, a.b);
  if (sharedDepth(a, b) > FILM) { head += waveRelief(b, pb) - waveRelief(a, pa); }
  return clamp(head, -flowHeld(a, b), flowHeld(a, b));
}
// PRESS.zw are stored normal impulse and turbulent energy divided by
// density and area (m²/s, m³/s²). MIX.y is energy times stopping depth.
// The remaining kinetic energy includes the work available to the faces.
const HALF_MIX = 196608u;
fn waterReceipt(k: u32, j: f32, energy: f32, reach: f32, h: f32) {
  let e = select(0.0,energy,h>FILM);
  wsa[k+PRESS].z += j;
  wsa[k+PRESS].w += e;
  wsa[k+MIX].y += e*reach;
}
// Vertical pressure transmission tanh(kh)/(kh), with a stopping
// footprint that widens as the jet entrains water. Integrate exactly
// the same fraction of the outstanding impulse in both passes.
fn waterLoad(t: vec2f, depth: f32, reach: f32) -> vec2f {
  let width=clamp(WD+0.35*reach,WD,0.45);
  let moving=width*tanh(depth/width);
  let rate=clamp(sqrt(2.0*t.y/max(moving,0.001))/width,10.0,35.0);
  let cap=min(2.4,sqrt(2.0*9.8*t.y));
  let pressure_=clamp(t.x*rate,-cap,cap);
  return vec2f(pressure_*moving/depth,rate);
}
fn loadHead(c: vec2i, a: Pot) -> f32 {
  if (!a.ok) {return 0.0;}
  let k=wvAt(c);
  let t=wsa[k+PRESS].zw;
  let h=max(a.s-a.b,0.02);
  let m=wsa[k+MIX];
  let radiation=0.5*dot(bands(m.zw),vec4f(1.0));
  return (waterLoad(t,h,m.y/max(t.y,1e-9)).x+ radiation/h)/9.8;
}
// A quiescent page keeps its columns, pressure and sediment in place.
// Sample after ground and before the first kick. Wake a whole page
// ahead of a front, including diagonals. Four steps cannot cross it.
const PAGE_ACTIVE = 4u*SILT;
var<workgroup> movingWater: atomic<u32>;
@compute @workgroup_size(16,16)
fn pageActivity(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let slot=u32(pageWord(i32(group.x),3u).z);
  let k=slot*256u+lane;
  let b=wbd[k];
  let a=wsa[k];
  let m=wsa[k+SILT];
  let drift=wsa[k+DRIFT];
  let sheet=pageWord(i32(slot),0u).z;
  let sealed=pageWord(i32(slot),3u).w!=0;
  // A height change of 15 microns across a cell deflects the
  // reflected ray by less than a third of a pixel at 900p. Keep
  // full precision across the boundary of a closed circuit.
  let tol=select(vec3f(0.000015,0.00015,0.00015),vec3f(0),sealed);
  let moving=any(abs(a.yz)>tol.yz);
  let mobile=b.w>0.5 && (m.z>FILM || moving);
  if (mobile && (moving || abs(a.x)>tol.x || any(drift.xy!=vec2f(0)) ||
      waterStillChanging(a,m,wsa[k+PRESS],k) ||
      (wetFall(waters[sheet])>0. && pageGrade(i32(slot),lane,b)))) {
    // Two pressure stencils per tick, four ticks until resampling.
    // A moving cell can reach only its own half-page's three neighbours.
    // Bits 0..8 are the 3 by 3 set of destinations, centre at bit 4.
    let quadrant=((lane>>3u)&1u)+3u*(lane>>7u);
    atomicOr(&movingWater,27u<<quadrant);
  }
  workgroupBarrier();
  if (lane==0u) {
    wsb[PAGE_ACTIVE+slot]=vec4f(f32(atomicLoad(&movingWater)));
  }
}
// A watercourse may include both a steep stream and a flat lake.
// Only a head difference here, across a wet face, can start a flow.
fn pageGrade(slot:i32,lane:u32,b:vec4f) -> bool {
  useWaterPage(slot);
  let c=waterCorner+vec2i(i32(lane&15u),i32(lane>>4u));
  for (var i=0;i<4;i++) {
    let d=select(vec2i(1,0),vec2i(0,1),i>1)*select(-1,1,(i&1)!=0);
    let n=wvBed(c+d);
    if (n.w>0.5 && abs(n.y-b.y)>0.000015 && max(n.y,b.y)>max(n.x,b.x)+FILM) {return true;}
  }
  return false;
}
fn waterStillChanging(a: vec4f,m:vec4f,state:vec4f,k:u32) -> bool {
  return a.w!=0.0 || any(m.xy>vec2f(0.000001)) ||
    any(abs(state)>vec4f(0.000015,0.000015,1e-8,1e-8)) ||
    any(bands(wsa[k+MIX].zw)>vec4f(1e-10));
}
fn pageMoving(slot:i32,bit:u32) -> bool {
  return slot>=0 && (u32(wsb[PAGE_ACTIVE+u32(slot)].x)&(1u<<bit))!=0u;
}
fn waterAsleep() -> bool {
  if (wu.org.w!=2) {return false;}
  for (var j=1u;j<u32(wu.rain.x);j++) {
    let p=(vec2f(waterCorner)+8.)*WD;
    if (distance(p,wu.drops[j-1u].xz)<2.0) {return false;}
  }
  if (wu.bvel.w>0.5 || wu.splash.w>0.0 || wu.pads[0].w>0.) {
    let p=(vec2f(waterCorner)+8.)*WD;
    if (distance(p,wu.body.xz)<3.2 || (wu.splash.w>0. && distance(p,wu.splash.xy)<2.0)) {return false;}
  }
  if (pageMoving(waterSlot,4u)) {return false;}
  for (var i=0;i<4;i++) {
    if (pageMoving(waterPrev[i],8u-u32(i)) || pageMoving(waterNext[i],3u-u32(i))) {return false;}
  }
  return true;
}
// how fast it goes: handed on, pulled down the slope, held back by the ground, pushed by legs
@compute @workgroup_size(8, 8) fn shove(@builtin(global_invocation_id) g: vec3u) { let c = flowCellOf(g); if (waterAsleep()) {return;} let k = wvAt(c); let me = flowA(c); if (!me.ok) { wsb[k] = vec4f(0.0); wsb[k + SILT] = vec4f(0.0); return; } let o = wsa[k]; let dt = wu.at.y; let G = 9.8 * dt / WD; let ex = vec2i(1, 0); let ez = vec2i(0, 1); let e = flowA(c + ex); let s = flowA(c + ez); let p = vec2f(c); var u = 0.0; var v = 0.0; let bn = wvBed(c - ez); let bw = wvBed(c - ex); let kn = select(-1, i32(wvAt(c - ez)), bn.w > 0.5); let kw = select(-1, i32(wvAt(c - ex)), bw.w > 0.5); let vW = numbers(kn, 0u); let uN = numbers(kw, 0u); let P = wsa[k + PASSED]; let deep_ = wsa[k + SILT].z; let Pn = numbers(kn, PASSED); let Pw = numbers(kw, PASSED);
  let pa = pressure(k, false);
  let de = waveAcross(c + ex, me, e, pa, false);
  let ds = waveAcross(c + ez, me, s, pa, false);
  let lap = de + waveAcross(c - ex, me, potOf(bw, uN), pa, false) + ds + waveAcross(c - ez, me, potOf(bn, vW), pa, false);
  wsb[k + HALF_PRESS] = vec4f(advancePressure(me, pa, pressure(k, true), lap, 0.0), wsa[k + PRESS].zw);
  let vm = vec2f(o.y + uN.y, o.z + vW.z) * 0.5;
  var bedWork = 0.0;
  var pe = 0.0;
  var ps = 0.0;
  if (wu.rain.x>0.0) {
    wsb[k+HALF_MIX] = wsa[k+MIX];
    let head = loadHead(c,me);
    pe = loadHead(c+ex,e)-head;
    ps = loadHead(c+ez,s)-head;
  }
  if (e.ok) { let h = max(me.s, e.s) - max(me.b, e.b); if (h > FILM) { let kc = whose(c + ex - ez); let Pe = wsa[wvAt(c + ex) + PASSED]; let Pc = numbers(kc, PASSED); let f = sill(me, deep_, e, wsa[wvAt(c + ex) + SILT].z); let vv = 0.25 * (o.z + e.v.y + vW.z + numbers(kc, 0u).z); u = handed(o.y, f.x, vec4f(P.z, -Pe.z, 0.5 * (f.y * Pn.y + f.z * Pc.y), -0.5 * (f.y * P.y + f.z * Pe.y)), vec4f(uN.y, e.v.x, vW.y, s.v.x)) - G * (waveHead(me, e, pa, pressure(wvAt(c + ex), false)) + pe); let q = (p + vec2f(1.0, 0.5)) * WD; let slowed=u*flowDrag(length(vec2f(u, vv)),h);
      bedWork+=0.5*min(deep_,h)*(u*u-slowed*slowed);
      let pad = padAt(q, max(me.s, e.s)); u = mix(slowed, pad.x, pad.w); } }
  if (s.ok) { let h = max(me.s, s.s) - max(me.b, s.b); if (h > FILM) { let kc = whose(c + ez - ex); let Ps = wsa[wvAt(c + ez) + PASSED]; let Pc = numbers(kc, PASSED); let f = sill(me, deep_, s, wsa[wvAt(c + ez) + SILT].z); let vv = 0.25 * (o.y + s.v.x + uN.y + numbers(kc, 0u).y); v = handed(o.z, f.x, vec4f(P.w, -Ps.w, 0.5 * (f.y * Pw.x + f.z * Pc.x), -0.5 * (f.y * P.x + f.z * Ps.x)), vec4f(vW.z, s.v.y, uN.z, e.v.y)) - G * (waveHead(me, s, pa, pressure(wvAt(c + ez), false)) + ps); let q = (p + vec2f(0.5, 1.0)) * WD; let slowed=v*flowDrag(length(vec2f(vv, v)),h);
      bedWork+=0.5*min(deep_,h)*(v*v-slowed*slowed);
      let pad = padAt(q, max(me.s, s.s)); v = mix(slowed, pad.z, pad.w); } }
  // Eddies and the skin of the surface take the small ripples first.
  // Half of EDDY k^2 a second. The broad current hardly feels it.
  // A closed face has no speed and does not count (no second wall drag).
  { let near_u = vec4f(e.v.x, uN.y, s.v.x, vW.y); let near_v = vec4f(e.v.y, uN.z, s.v.y, vW.z);
    let r = EDDY * dt / (WD * WD);
    if (u != 0.0) { u += r * dot(select(near_u - o.y, vec4f(0.0), near_u == vec4f(0.0)), vec4f(1.0)); }
    if (v != 0.0) { v += r * dot(select(near_v - o.z, vec4f(0.0), near_v == vec4f(0.0)), vec4f(1.0)); } }
  // Manning drag has already taken this kinetic energy from the
  // faces. Only bed work in an open stream reaches the surface.
  if (wu.rain.x>0.0 && wsa[k+DRIFT].z<0.5 && deep_>FILM) {
    let heat=max(0.0,bedWork)+shearWork;
    wsb[k+HALF_PRESS].w+=heat;
    wsb[k+HALF_MIX].y+=heat*min(0.5*deep_,0.3);
  }
  let f = o.w;
  /* the current of the map carries it on. In the open the slope of the water drives it too, and that is seen to where the water stands; under rock there is only the current, and the rock holds the rest back */ let go = wsa[k + DRIFT]; var pull = dt*select(0.012+0.048*smoothstep(vec2f(0.015),vec2f(0.08),vec2f(length(vec2f(u,vm.y)),length(vec2f(vm.x,v)))),vec2f(4.0),go.z>0.5); if (go.z <= 0.5 && dot(go.xy, go.xy) > 0.0004) { let he = max(me.s, e.s) - max(me.b, e.b); let hs = max(me.s, s.s) - max(me.b, s.b); pull = dt * vec2f(flowPull(go.xy, vec2f(u, vm.y), he), flowPull(go.xy, vec2f(vm.x, v), hs)); } u = mix(u, go.x, pull.x); v = mix(v, go.y, pull.y);
  /* where no water is none goes, whatever pushes it */ if (!e.ok || max(me.s, e.s) - max(me.b, e.b) <= FILM) { u = 0.0; } if (!s.ok || max(me.s, s.s) - max(me.b, s.b) <= FILM) { v = 0.0; }
  wsb[k + SILT] = stirred(c, me, vm); wsb[k] = vec4f(o.x, clamp(u, -3.2, 3.2), clamp(v, -3.2, 3.2), f); }
// How much there is then: what came in less what went out. The depth of a cell (wsa[k + SILT].z) is what is kept, the height of the surface follows from it. Every face passes on one amount, taken from the cell it comes out of and given to the other, and a cell never gives more than it holds: so no water comes from nowhere or is lost, and dry ground is wetted only by what really runs on to it.
// (Before, a dry cell took on the height of the water beside it, one cell a step: 9.6 m/s, however slowly the water went.)
// What a cell gives away in one step if its water goes out at these speeds, all faces together, must not be more than all, less the little that its silt may lose by spreading in the same step (SPREAD, four faces): how much of it can go
fn gate(out: f32) -> f32 {
  // Reserve the fraction dispersed to adjacent columns and the
  // relative travel of the shortest band before limiting advection.
  let keep = select(4.0*SPREAD*wu.at.y/(WD*WD),0.10,wu.rain.x>0.0);
  return min(1.0,(1.0-keep)*WD/(wu.at.y*max(out,0.001)));
}
fn away(v: vec4f) -> f32 { return dot(max(v, vec4f(0.0)), vec4f(1.0)); }
// how slowly a cloud spreads in water that stands (m^2/s), for clouds a metre wide (Okubo 1971). Where it runs the step itself mixes by speed * cell / 2, as much as the eddies of a stream half a metre deep do (0.6 depth * shear speed, Fischer 1979)
const SPREAD = 0.0002;
// How much water stands in a cell is not always what its level says: under rock it ends at the roof (`ground`), and no more than that carries silt or takes any up. This is the height at which the roof lies, for a cell whose water stands `deep`: without a roof, far up
fn roofOf(p: Pot, deep: f32) -> f32 { return select(1e9, p.b + deep, p.s > p.b + deep + 0.01); }
@compute @workgroup_size(8, 8) fn heave(@builtin(global_invocation_id) g: vec3u) { let c = flowCellOf(g); if (waterAsleep()) {return;} let k = wvAt(c); let me = flowB(c);  if (!me.ok) { if (wbd[k].z == wvKey(c)) { wsa[k] = vec4f(0.0); wsa[k + SILT] = vec4f(0.0); wsa[k + PASSED] = vec4f(0.0); } return; } var o = wsb[k]; var m = wsb[k + SILT]; let dt = wu.at.y; let ex = vec2i(1, 0); let ez = vec2i(0, 1);
  let at = array<vec2i, 4>(c + ex, c - ex, c + ez, c - ez); let n = array<Pot, 4>(flowB(at[0]), flowB(at[1]), flowB(at[2]), flowB(at[3]));
  // the speeds out of this cell, and out of the four beside it by their other faces (a cell without water has none: shove)
  let go = vec4f(o.y, -n[1].v.x, o.z, -n[3].v.y); let nw = goB(c - ex - ez); let mine = gate(away(go));
  let theirs = vec4f(gate(away(vec4f(n[0].v, -go.x, -goB(c + ex - ez).y))), gate(away(vec4f(n[1].v, -goB(c - ex - ex).x, -nw.y))), gate(away(vec4f(n[2].v, -go.z, -goB(c + ez - ex).x))), gate(away(vec4f(n[3].v, -nw.x, -goB(c - ez - ez).y))));
  let deep = min(me.s - me.b, m.z); let roof = roofOf(me, m.z); var sum = 0.0; var many = 0.0; var fall = 0.0; var dh = 0.0; var dm = vec2f(0.0); var went = vec4f(0.0);
  let carried = airOf(o.w);
  var gas = carried;
  let mixing = wu.rain.x>0.0;
  let t = wsb[k+HALF_PRESS].zw;
  var balance = t;
  var cloud = vec2f(0);
  var waves = vec4f(0);
  if (mixing) {
    let mix_ = wsb[k+HALF_MIX];
    cloud = mix_.xy;
    waves = bands(mix_.zw);
  }
  let stored = cloud;
  let spectrum = waves;
  var loss = 0.0;
  var sills = vec4f(me.b);
  for (var i = 0; i < 4; i++) { let b = n[i]; if (!b.ok) { continue; } fall += abs(b.r - me.r); let there = wsb[wvAt(at[i]) + SILT].xyz; let hb = min(b.s - b.b, there.z); if (hb > 0.003) { sum += b.s - b.r; many += 1.0; } let l = max(me.b, b.b); let way = dt / WD * go[i]; let was = dh;
    if (way > 0.0) { let q = way * mine * clamp(min(me.b + deep, roofOf(b, there.z)) - l, 0.0, 2.5); dh -= q; dm -= m.xy * q / max(deep, FILM); } else { let q = -way * theirs[i] * clamp(min(b.b + hb, roof) - l, 0.0, 2.5); dh += q; dm += there.xy * q / max(hb, FILM); } went[i] = was - dh; sills[i] = l;
    let other = wvAt(at[i]);
    let wet = min(deep,hb)>FILM && min(me.s,b.s)-l>FILM;
    let out = max(went[i],0.0)/max(deep,FILM);
    let into = max(-went[i],0.0)/max(hb,FILM);
    let adjacent = airOf(wsb[other].w);
    let spread = select(0.0,0.006,mixing && wet && min(deep,hb)>0.01);
    gas += adjacent*into-carried*out + (adjacent-carried)*spread;
    if (mixing && (wet || went[i]!=0.0)) {
      let near = wsb[other+HALF_MIX];
      let b1 = wsb[other+HALF_PRESS].zw;
      // Conservative turbulent transport, including gas and energy moments.
      balance += b1*into-t*out+(b1-t)*spread;
      cloud += near.xy*into-stored*out+(near.xy-stored)*spread;
      let incoming = bands(near.zw);
      waves += incoming*into-spectrum*out+(incoming-spectrum)*spread;
      // d omega/dk at k=62.83/m, capillary-gravity, deep-water limit.
      let courant = select(0.0,0.212*dt/WD,wet);
      waves[i] -= courant*spectrum[i];
      waves[i^1] += courant*incoming[i^1];
    }
    if (went[i]<0.0) {
      // Part of a step's downhill head can be too large for the
      // shared face. Only the unconverted part goes to breaking.
      let downhill=max(0.0,b.s-me.s-flowHeld(b,me));
      loss-=9.8*went[i]*downhill;
      // Also count arrest at a supercritical to subcritical jump.
      let next = max(go[i^1],0.0);
      let stopped = max(-go[i]-next,0.0);
      if (next*next<9.8*deep && -go[i]>sqrt(9.8*max(hb,0.0)) && deep>1.4*hb) {
        loss -= 0.5*went[i]*stopped*stopped;
      }
    }
    let both = min(deep, hb); if (both > FILM) { dm += SPREAD * dt / (WD * WD) * both * (there.xy / hb - m.xy / deep); } }
  // This pull does not flatten the water that a bend piles up on its outer side: that hangs on the speed (v v / R across the stream), which carries far more than the pull takes. Measured with `tale` (flow.rs): 0.9 to 1.0 of what the bent streamlines ask for, and no more with the pull at 0.1
  // springs and seeps keep a stream at its height; a pool only comes slowly to rest. What has run up on land goes back or seeps away: there the rest is nothing
  // In a closed circuit only flux and the volume in flight can
  // change the tank inventory. There is no reservoir at the eye rim.
  let sealed=wu.org.w==2 && pageWord(waterSlot,3u).w!=0;
  let carriedDepth = max(m.z+dh,0.0); let back = select(max(mix(0.012,1.4,smoothstep(0.0004,0.004,fall)),1.4*smoothstep(0.010,0.040,me.s-me.r)),0.0,sealed); let edge = vec2f(min(c - wu.org.xy, wu.org.xy + WN - 1 - c)); let rim = select(1.0 - smoothstep(2.0, 14.0, min(edge.x, edge.y)),0.0,sealed); let rest = max(me.r + me.dry - me.b, 0.0); let on = wsa[k + DRIFT]; let lid = on.z > 0.5; /* under rock it is full and has no surface that could rise or fall: what the current takes away is made good at once, or where such a passage begins the current would empty it */ m.z = select(rest + (max(m.z + dh, 0.0) - rest) * exp(-dt * (back + rim * 10.0)), m.z, lid); o.y = mix(o.y, on.x, rim * 0.05 * step(fall, 0.0004)); o.z = mix(o.z, on.y, rim * 0.05 * step(fall, 0.0004));
  /* and at the rim of the square it hands on what it carries to the water beyond. Water that seeps away into land leaves its silt lying on it: else it would pile up in the film along every shore */ m = vec4f(max(m.xy + dm, vec2f(0.0)) * min(exp(-dt*rim*10.0),select(m.z/max(carriedDepth,1e-9),1.0,lid)), m.zw);
  // the legs of a body that goes down in it take up room, a third of the ring it stands in; when it comes up again they leave it
  if (!lid && deep > FILM && wu.body.y + 1.8 > me.s) { let pad = padAt((vec2f(c) + 0.5) * WD, me.s); m.z = max(m.z - pad.w * pad.y * dt * 0.35, 0.0); }
  // no more than 40 cm over its rest (a guard, not a law: no wave of a walker comes near it); what is cut off takes its silt along
  let top = max(me.r + 0.4 - me.b, 0.0); if (m.z > top) { m = vec4f(m.xy * top / m.z, top, m.w); }
  // Do not round a micrometre wave through the full water depth.
  // On an open, wet cell integrate the anomaly in its own precision.
  if (!lid && rest>FILM && m.z>FILM && m.z<top && deep>FILM && wu.bvel.w<0.5 && me.dry==0.0) {
    o.x = (o.x+dh)*exp(-dt*(back+rim*10.0));
    m.z = rest+o.x;
  } else if (m.z > FILM) { o.x = select(me.b + m.z - me.r, 0.0, lid); } else { /* what clings to dry rock does not flow. For the eye the surface goes on into the rock at the height of the water beside it, without a step */ if (many > 0.0) { o.x = mix(o.x, sum / many, 0.5); } else { o.x *= 0.98; } o.x = min(o.x, me.b - me.r - 0.003); }
  let pb = pressure(k, true);
  var lap = vec2f(0.0);
  for (var i = 0; i < 4; i++) { lap += waveAcross(at[i], me, n[i], pb, true); }
  let change = signal(me, o.x) - signal(me, me.s - me.r);
  // A jump and a parcel fund the same reservoir. Away from a source
  // only the column balance is active, with a half-depth mixing length.
  var turbulent = max(balance.y,0.0)+loss;
  cloud.y += 0.5*m.z*loss;
  var impulse = balance.x;
  cloud = max(cloud,vec2f(0));
  gas = max(gas,vec2f(0));
  if ((mixing || turbulent>0.0) && !lid && m.z>FILM) {
    // Pressure work is the load times the water displaced. Never
    // return work on the inward stroke to the forcing reservoir.
    let depth = max(me.s-me.b,0.02);
    let force=waterLoad(t,depth,stored.y/max(t.y,1e-9));
    let work=max(-force.x*dh,0.0);
    let range_ = select(0.5*m.z,min(8.0,cloud.y/max(turbulent,1e-10)),mixing);
    let reach = min(m.z,range_);
    let spend = min(turbulent,work);
    turbulent -= spend;
    let decay = turbulent*dt/(0.10+dt);
    turbulent -= decay;
    cloud.y = turbulent*range_;
    impulse *= 1.0-force.y*dt;
    // Buoyancy work rho g V z, including the surface energy of bubbles.
    // A rough subcritical current spends its loss on small waves and
    // heat. Ventilation needs an overturning front or a normal load.
    let froude2=dot(o.yz,o.yz)/(9.8*depth);
    let breaking=max(smoothstep(0.75,2.0,froude2),sat(1000.0*max(0.,impulse)+loss/max(decay,1e-8)));
    let air=0.085*breaking*decay/(9.81*reach+0.30);
    gas.x += air;
    cloud.x += air*reach;
    // Four streams at 10 cm. Viscous energy decay 4 nu k² plus
    // breaking in aerated water. Radiation stress goes into shove.
    // The radiation head E/(2gh) does work E*(-dh)/(2h).
    // Unresolved scattering by eddies redistributes energy across
    // directions. Keep the sum and leave the signed flux to transport.
    waves=mix(waves,vec4f(dot(waves,vec4f(0.25))),min(1.0,dt*1.8));
    let left = 1.0-sat(0.5*max(-dh,0.0)/depth);
    // Small eddies in clear water radiate short waves. When the
    // surface overturns most of this share goes into the plume.
    let fraction=mix(0.016,0.00096,breaking);
    waves = max(waves,vec4f(0))*left*exp(-dt*(0.0205+0.65+30.0*gas.y)) + vec4f(0.25*fraction*decay);
  }
  if (m.z<=FILM || lid) {
    gas = vec2f(0); impulse = 0.0; turbulent = 0.0;
    waves = vec4f(0); cloud = vec2f(0);
  } else if (gas.x+gas.y>0.0) {
    let z = select(0.5*m.z,clamp(cloud.x/max(gas.x,1e-9),0.015,m.z+0.015),mixing);
    let surfaced = gas.x*min(1.0,dt*0.20/z);
    gas = vec2f(gas.x-surfaced,(gas.y+surfaced)/(1.0+dt*3.6));
    gas *= min(1.0,min(0.085,0.38*m.z)/max(gas.x+gas.y,1e-6));
    cloud.x = gas.x*max(0.0,z-0.10*dt);
  }
  o.w = airWord(gas);
  wsa[k+PRESS] = vec4f(advancePressure(me,pb,pressure(k,false),lap,change),impulse,turbulent);
  if (mixing) {
    wsa[k+MIX] = vec4f(cloud,shortWord(waves));
    if (!lid && m.z>FILM) {
      let q = (vec2f(c)+0.5)*WD;
      // Body entry is an external impulse over the displaced area.
      if (wu.splash.w>0.0 && wu.splash.z<0.10 && abs(me.r-wu.body.y)<1.8) {
        let r = q-wu.splash.xy;
        let speed = 5.0*wu.splash.w;
        let j = 0.075*speed*dt*wu.rain.z*exp(-dot(r,r)/0.09)/(0.10*3.14159*0.09);
        waterReceipt(k,j,0.5*j*speed,0.12*speed,m.z);
      }
      for (var i=0u; i<u32(wu.rain.x)-1u; i++) {
        let drop = wu.drops[i];
        if (all(vec2i(floor(drop.xz/WD))==c) && abs(drop.y-me.r)<0.35) {
          let speed = wu.entry[i/4u][i%4u];
          let volume = drop.w/(WD*WD);
          waterReceipt(k,volume*speed,0.5*volume*speed*speed,pow(1.90986*drop.w,1.0/3.0)*speed/0.32,m.z);
          m.z += volume;
          o.x += volume;
        }
      }
    }
  }
  wsa[k + SILT] = m; wsa[k] = o; /* through its middle goes what can go over both sills: each side counts by the part of the column that stands over the other one */ let part = max(vec4f(me.b + m.z) - sills, vec4f(0.0)) / max(m.z, FILM); wsa[k + PASSED] = vec4f(went.xz, (part.xz * -went.yw + part.yw * went.xz) / max(part.xz + part.yw, vec2f(1e-3))); }
// what the walker feels of it: height, speed, depth
// And at the walker's eye, exactly what the picture finds there (waveAt): is there any, how high it stands at rest, how much higher now; and last how much higher than at rest it stands close by, on the mean. How high it is at rest everybody knows for themselves and at once (`over` in plan.rs); this comes some pictures late.
// The water beside the walker. How high: close by. How it moves: from a ring further out and never from behind them, for what follows a wader is their own wake, and that carries nobody.
// Only of their own water: the nearest whose column reaches the feet says which that is (`mid`). Another that lies beside it behind a wall, or under it, has its own height or is not to be reached over water
fn own(c: vec2i, mid: Pot) -> Pot { let a = flowA(c); if (!a.ok || a.s < a.b + 0.01 || abs(a.r - mid.r) > 0.42 || a.b > mid.s || a.s < mid.b) { return Pot(0.0, 0.0, 0.0, false, 0.0, vec2f(0.0)); } return a; }
// Read local dissipation and submerged air at the existing acoustic
// sources in the same asynchronous reply as the surface at the eye.
@compute @workgroup_size(16) fn report(@builtin(local_invocation_index) lane: u32) {
  if (lane>0u) {
    if (lane>12u) {return;}
    let p = wu.impacts[lane-1u];
    var watts = 0.0;
    var air = 0.0;
    var found = false;
    if (wu.eye.w>0.5 && p.w>0.0) {
      let origin = vec2i(floor(p.xz/WD));
      for (var j = -9; j<=9; j++) {for (var i = -9; i<=9; i++) {
        let q = origin+vec2i(i,j);
        let b = bedNear(q,p.y);
        if (b.w>0.9 && abs(b.y-p.y)<0.42) {
          found = true;
          let k = wvAt(q);
          watts += wsa[k+PRESS].w*(10000.0*WD*WD);
          air += airOf(wsa[k].w).x*WD*WD;
        }
      }}
    }
    wtell[lane+2u] = vec4f(p.xyz,select(-1.0,round(min(watts,65535.0))+min(0.99,air*40.0),found));
    return;
  }
 var up = 0.0; var o = vec4f(0.0); var w = 0.0; var m = vec2f(0.0); var n = 0.0; let c0 = vec2i(floor(wu.body.xz / WD)); let go = wu.bvel.xz; let run = length(go);
  var mid = Pot(0.0, 0.0, 0.0, false, 0.0, vec2f(0.0)); var near = 20.0; for (var j = -4; j <= 4; j++) { for (var i = -4; i <= 4; i++) { let l = f32(i * i + j * j); if (l >= near) { continue; } waterQuery(c0+vec2i(i,j),wu.body.y,-1); let a = flowA(c0 + vec2i(i, j)); if (a.ok && a.s > a.b + 0.01 && wu.body.y < a.s + 0.3 && wu.body.y > a.b - 0.6) { mid = a; near = l; } } }
  for (var j = -14; j <= 14; j++) { for (var i = -14; i <= 14; i++) { let r = vec2f(f32(i), f32(j)); let l = length(r); if (l < 2.0 || l > 14.3 || (l > 4.3 && l < 8.5)) { continue; } if (!mid.ok) { continue; } let c = c0 + vec2i(i, j); waterQuery(c,wu.body.y,-1); let a = own(c, mid); if (!a.ok) { continue; } let s = wsa[wvAt(c)]; if (l < 4.4) { o += vec4f(a.s, 0.0, 0.0, a.s - a.b); up += a.s - a.r; w += 1.0; } else if (run < 0.15 || dot(r / l, go / run) > -0.3) { /* a wall between */ if (!own(c0 + vec2i(i, j) / 2, mid).ok) { continue; } m += s.yz; n += 1.0; } } }
  o = o / max(w, 1.0); m = m / max(n, 1.0) * smoothstep(8.0, 40.0, n); wtell[0] = vec4f(o.x, m, o.w); wtell[1] = vec4f(w, wu.body.xyz); let e = waveAt(wu.eye.xz); wtell[2] = vec4f(select(0.0, 1.0, e.ok), e.rest, e.e, up / max(w, 1.0)); }
// ---- light gathered by the waves
// For each place of the surface: where does the lamp's light go that is mirrored there, and where the light that goes down into the water? Each kind is caught at some heights over the surface, or depths under it, and put down at that place of the surface through which it would have come there had the water been smooth. So one looks it up by a simple mirror, and what lies there says how much brighter or darker it is than under smooth water.
const HIGH = array<f32, 7>(0.25, 0.8, 2.0, 5.0, 0.12, 0.45, 1.5);
@compute @workgroup_size(8, 8) fn netwipe(@builtin(global_invocation_id) g: vec3u) { let sea = basinHere();
  if (sea) {
    //CAST if (all(g.xy<vec2u(96u))) { seaVisibility(4u*g.xy); }
  }
  for (var l = 0u; l < select(u32(CL),11u,sea); l++) { atomicStore(&wcs[g.x + u32(CN) * (g.y + u32(CN) * l)], 0u); } }
fn netput(l: i32, q: vec2f, w: f32) { let p = (q - wu.net.xy) / wu.net.z - 0.5; let c = vec2i(floor(p)); if (any(c < vec2i(0)) || any(c >= vec2i(CN - 1))) { return; } let f = p - floor(p); let k = u32(c.x) + u32(CN) * (u32(c.y) + u32(CN) * u32(l)); atomicAdd(&wcs[k], u32(w * (1.0 - f.x) * (1.0 - f.y))); atomicAdd(&wcs[k + 1u], u32(w * f.x * (1.0 - f.y))); atomicAdd(&wcs[k + u32(CN)], u32(w * (1.0 - f.x) * f.y)); atomicAdd(&wcs[k + u32(CN) + 1u], u32(w * f.x * f.y)); }
@compute @workgroup_size(8, 8) fn netcast(@builtin(global_invocation_id) g: vec3u) { let q = wu.net.xy + (vec2f(g.xy) + 0.5) * wu.net.z; let w = waveOn(q,wu.torch.y,BELOW_LIGHT);
  //CAST if (basinHere() && wetTop(wetCell(waters[0],q)) && (!w.ok || abs(w.rest-waters[0].level)<0.1)) { seaCast(g.xy,q,w); return; }
  if (!w.ok || w.deep < 0.003 || wu.torch.w==0.) { return; } let t = wu.torch.xyz; var high = HIGH; let y = w.rest + w.e + bubbleLift(w.gas,w.deep); let a = t.y - y; if (a < 0.05) { return; }
  let s = waterSlope(w,q); let n = normalize(vec3f(-s.x, 1.0, -s.y)); let d = normalize(vec3f(q.x, y, q.y) - t); let R = reflect(d, n); if (R.y > 0.03) { for (var l = 0; l < 4; l++) { let H = high[l]; let X = q + R.xz / R.y * H; netput(l, t.xz + (X - t.xz) * a / (a + H), 256.0); } }
  let D = refract(d, n, 0.75); let E = refract(d, vec3f(0.0, 1.0, 0.0), 0.75); if (D.y < -0.05) { for (var l = 4; l < CL; l++) { let H = high[l]; netput(l, q + (D.xz / -D.y - E.xz / -E.y) * H * a / (a + H * 0.75), 256.0); } } }
