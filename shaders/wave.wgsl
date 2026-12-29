// Moving water round the walker: a square of cells that goes with them (flow.wgsl moves it, shade.wgsl draws it). Both name the same buffers: wu, wsa (how much higher the surface stands than at rest, its speed along x and z at the far faces of the cell, two depths of entrained air), wbd (height of the ground, height at rest, which cell of the world, 0.75: shore, 1: water, 2: live film), wcs (gathered light).
// Each step of the water has its own time, age of the splash and place of the feet (flow.rs, `moment`); what is not a step, the light among them, has those of the picture.
struct Wu { org: vec4i, /* cell at the corner; pictures so far; 1: it runs */ at: vec4f, /* height the water is looked for at, length of a step, time, how strongly it goes back to rest */ body: vec4f, /* the walker's feet, how wide they are */ bvel: vec4f, /* how they move; 1: in the water */ torch: vec4f, /* where the lamp is; its power */ net: vec4f, /* the lamp's mirror image in the water looks up out of it: what it sees gets the light that the water throws */ splash: vec4f, /* where someone jumped in (x, z), seconds since, how hard */ mir: mat4x4f, rain: vec4f, /* 0 idle, else 1 + drops due, step number, fraction, wet contacts */ drops: array<vec4f,16>, entry: array<vec4f,4>, impacts: array<vec4f, 12>, eye: vec4f, pads: array<vec4f,14> }
const WN = 256;
const WD = 0.08;
// Behind these cells in wsa, for each: mud and sand that are stirred up in it (how much light they take away on the way straight down), how much water stands in it (m: from its ground to its surface, or under rock to the roof of the passage), what its ground is made of (scene_bed) and how much of its skin of loose dirt is left
const SILT = 65536u;
// and behind those the current that the plan has worked out for each (the map's water on its way from spring to outlet): along x and z (m/s), and 1 where the rock lies on the water, so that no slope of the surface can drive it; and for which height of the walker the water here was chosen (wu.at.x then)
const DRIFT = 131072u;
// After pressure, the last wet contact in
// each vertical line. Height, time, film depth and world key.
const SKIN_AT = 327680u;
// First depth moments of entrainment and turbulence, and the two
// pairs of directional short-wave energies, per unit density and area.
const MIX = 393216u;
// So much water clings to rough rock and does not flow (m)
const FILM = 0.0005;
const CN = 384;
const CL = 7;
struct Wave { ok: bool, rest: f32, e: f32, g: vec2f, v: vec2f, gas: vec2f, deep: f32, moment: f32, short: vec4f }
// Two depths in metres. Bias the high half into the normal range
// of the containing float. Empty cells always have the all-zero word.
fn airOf(x: f32) -> vec2f {
  return max(unpack2x16float(bitcast<u32>(x)) - vec2f(0.0, 1.0), vec2f(0.0)) * 0.0625;
}
fn airWord(gas: vec2f) -> f32 {
  if (gas.x + gas.y <= 0.00001) { return 0.0; }
  return bitcast<f32>(pack2x16float(gas * 16.0 + vec2f(0.0, 1.0)));
}
// Apparent elevation is gas volume. It never enters pressure or flux.
// Only air that has reached the top raises the visible interface.
// Most of a plume is submerged. Keep the same emergence law for
// the intersection and for its derivative in waveAt.
fn bubbleLift(gas: vec2f, depth: f32) -> f32 {
  return min(0.12 * gas.x + gas.y, 0.18 * max(depth, 0.0));
}
fn wvAt(c: vec2i) -> u32 { return u32(c.x & (WN - 1)) + u32(WN) * u32(c.y & (WN - 1)); }
// which cell of the world lies in a place of the store: the store repeats every 256 cells, so the key says which 256 (whole numbers, exact as f32; it repeats after 84 km)
fn wvKey(c: vec2i) -> f32 { let b = (c >> vec2u(8u)) & vec2i(4095); return f32(b.x + 4096 * b.y + 1); }
// The square itself says which cells there are. The strip that it has just left still lies in the store under its old key, for the walker may turn back, but a place there belongs to a cell on the other side now: water that ran into it would come to nobody
fn wvIn(c: vec2i) -> bool { return all(c >= wu.org.xy) && all(c < wu.org.xy + WN); }
fn wvInside(c: vec2i) -> vec4f {
  let b = wbd[wvAt(c)];
  return select(vec4f(0.0), b, b.z == wvKey(c));
}
fn wvBed(c: vec2i) -> vec4f {
  if (!wvIn(c)) { return vec4f(0.0); }
  return wvInside(c);
}
// how murky what is stirred up makes the water at a place, per metre: by mud, by sand. Both are weighed by how much water there is, so that at the shore, where it ends, nothing stands out. The square holds one water for each cell, and the place may lie in another one, a storey higher or lower: only what stands about as high as the place itself has a say, 15 cm more or less in full and from 40 cm on not at all
fn siltAt(at: vec3f) -> vec2f { let q = at.xz; let p = q / WD - 0.5; let c = vec2i(floor(p + 0.5)); if (wu.org.w == 0 || any(c <= wu.org.xy) || any(c >= wu.org.xy + WN - 1)) { return vec2f(0.0); } let f = p - vec2f(c); let wx = vec3f(0.5 * (0.5 - f.x) * (0.5 - f.x), 0.75 - f.x * f.x, 0.5 * (0.5 + f.x) * (0.5 + f.x)); let wz = vec3f(0.5 * (0.5 - f.y) * (0.5 - f.y), 0.75 - f.y * f.y, 0.5 * (0.5 + f.y) * (0.5 + f.y)); var o = vec3f(0.0);
  for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) { let k = c + vec2i(i, j); let b = wvBed(k); if (b.w > 0.5) { let m = wsa[wvAt(k) + SILT].xyz; let off = max(b.x - at.y, at.y - b.x - m.z); o += clamp((0.40 - off) * 4.0, 0.0, 1.0) * wx[i + 1] * wz[j + 1] * m; } } } return o.xy / max(o.z, 0.01); }
// Short gravity-capillary waves. Two positive half floats per axis.
// Scale for the energy of a drop. No energy is stored in a dry word.
fn bands(x: vec2f) -> vec4f {
  return vec4f(unpack2x16float(bitcast<u32>(x.x)),unpack2x16float(bitcast<u32>(x.y)))/65536.0;
}
fn shortWord(x: vec4f) -> vec2f {
  let q = min(max(x,vec4f(0.0))*65536.0,vec4f(1024.0));
  return bitcast<vec2f>(vec2u(pack2x16float(q.xy),pack2x16float(q.zw)));
}
// the water over a place, smooth from cell to cell; g: how its whole surface slopes
fn waveAt(q: vec2f) -> Wave { var o: Wave; o.ok = false; if (wu.org.w == 0) { return o; } let p = q / WD - 0.5; let c = vec2i(floor(p + 0.5)); if (any(c <= wu.org.xy) || any(c >= wu.org.xy + WN - 1)) { return o; } let f = p - vec2f(c);
  // The one-cell inset above covers all nine neighbours. Check the
  // stored key at each tap, but test the square only once per ray step.
  let mid = wvInside(c); if (mid.w < 0.5) { return o; } let m = wsa[wvAt(c)];
  let wx = vec3f(0.5 * (0.5 - f.x) * (0.5 - f.x), 0.75 - f.x * f.x, 0.5 * (0.5 + f.x) * (0.5 + f.x)); let wz = vec3f(0.5 * (0.5 - f.y) * (0.5 - f.y), 0.75 - f.y * f.y, 0.5 * (0.5 + f.y) * (0.5 + f.y)); let dx = vec3f(f.x - 0.5, -2.0 * f.x, f.x + 0.5); let dz = vec3f(f.y - 0.5, -2.0 * f.y, f.y + 0.5);
  // Differentiate the departure from a common datum. The spline derivative sums to zero.
  o.ok = true; for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) { let k = c + vec2i(i, j); let b = wvInside(k); var s = m; var r = mid.y; var d = mid.x; if (b.w > 0.5 && abs(b.y - mid.y) < 0.3) { s = wsa[wvAt(k)]; r = b.y; d = b.x; } let w = wx[i + 1] * wz[j + 1]; if (wu.rain.x>0.0 && b.w>0.5 && abs(b.y-mid.y)<0.3) {
      let mix_ = wsa[wvAt(k)+MIX];
      o.moment += w*mix_.x;
      o.short += w*bands(mix_.zw);
    }
    o.e += w * s.x; o.rest += w * r; o.v += w * s.yz; var lift = 0.0;
    if (s.w != 0.0) {
      let gas = airOf(s.w);
      o.gas += w * gas;
      lift = bubbleLift(gas, r + s.x - d);
    }
    o.deep += w * max(r + s.x - d, 0.0); o.g += vec2f(dx[i + 1] * wz[j + 1], wx[i + 1] * dz[j + 1]) * ((r-mid.y) + s.x + lift) / WD; } } return o; }
// The variance of unresolved slope is k² E / (g + sigma k²/rho).
// Reconstruct the four directional energies in local packets. Each
// vertex owns a bearing within its quadrant and a wavelength near 10 cm.
// Use a partition of energy (squared amplitude), including across the
// two overlapping current histories. The light net sees the same slopes.
fn roughWater(w: Wave) -> f32 {
  return min(0.18,sqrt(370.0*dot(w.short,vec4f(1.0))));
}
fn waterSlope(w: Wave, q: vec2f) -> vec2f {
  let power=dot(w.short,vec4f(1.0));
  if (power<1e-9) {return w.g;}
  let t=wu.at.z;
  var slope=vec2f(0);
  for(var j=0;j<2;j++) {
    let u=fract(t*1.6+0.5*f32(j))-0.5;
    let p=(q-w.v*(u*0.625))*3.2;
    let base=floor(p);
    for (var i=0;i<4;i++) {
      let site=base+vec2f(f32(i&1),f32(i>>1));
      let r=h33(vec3f(site,f32(j)+9.7));
      let d=p-site;
      let weight=(1.0-abs(d.x))*(1.0-abs(d.y))*(1.0-2.0*abs(u));
      let bin=(i32(site.x)&1)+2*(i32(site.y)&1);
      let a=1.50*(r.x-0.5);
      let axis=vec2f(cos(a),sin(a))*select(1.0,-1.0,(bin&1)!=0);
      let dir=select(axis,vec2f(-axis.y,axis.x),bin>1);
      let k=51.0+23.0*r.y;
      let phase=k*dot(dir,d)/3.2-sqrt(k*(9.81+0.000072*k*k))*t+6.283*r.z;
      slope+=dir*cos(phase)*sqrt(weight*w.short[bin]);
    }
  }
  return w.g+slope*sqrt(min(2680.0,0.235/power));
}
