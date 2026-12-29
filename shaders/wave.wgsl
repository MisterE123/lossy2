// Moving water round the walker: a square of cells that goes with them (flow.wgsl moves it, shade.wgsl draws it). Both name the same buffers: wu, wsa (how much higher the surface stands than at rest, its speed along x and z at the far faces of the cell, two depths of entrained air), wbd (height of the ground, height at rest, which cell of the world, 1: water can be here), wcs (gathered light).
// Each step of the water has its own time, age of the splash and place of the feet (flow.rs, `moment`); what is not a step, the light among them, has those of the picture.
struct Wu { org: vec4i, /* cell at the corner; pictures so far; 1: it runs */ at: vec4f, /* height the water is looked for at, length of a step, time, how strongly it goes back to rest */ body: vec4f, /* the walker's feet, how wide they are */ bvel: vec4f, /* how they move; 1: in the water */ torch: vec4f, /* where the lamp is; its power */ net: vec4f, /* the lamp's mirror image in the water looks up out of it: what it sees gets the light that the water throws */ splash: vec4f, /* where someone jumped in (x, z), seconds since, how hard */ mir: mat4x4f, rain: vec4f, /* x: how many rings there are; y: the how manieth step of the water this is; z: for what part of it the splash was there already */ rings: array<vec4f, 16>, /* where a drop fell (x, z), when, the radius of its crater in m; the youngest first */ ringy: array<vec4f, 4>, /* and how high the water stood there: four in each */ impacts: array<vec4f, 12>, eye: vec4f /* the walker's eye */ }
const WN = 256;
const WD = 0.08;
// Behind these cells in wsa, for each: mud and sand that are stirred up in it (how much light they take away on the way straight down), how much water stands in it (m: from its ground to its surface, or under rock to the roof of the passage), what its ground is made of (scene_bed) and how much of its skin of loose dirt is left
const SILT = 65536u;
// and behind those the current that the plan has worked out for each (the map's water on its way from spring to outlet): along x and z (m/s), and 1 where the rock lies on the water, so that no slope of the surface can drive it; and for which height of the walker the water here was chosen (wu.at.x then)
const DRIFT = 131072u;
// After pressure and the eight impact rings, the last wet contact in
// each vertical line. Height, time, film depth and world key.
const SKIN_AT = 327696u;
// So much water clings to rough rock and does not flow (m)
const FILM = 0.0005;
const CN = 384;
const CL = 7;
struct Wave { ok: bool, rest: f32, e: f32, g: vec2f, v: vec2f, gas: vec2f, deep: f32 }
// Two depths in metres. Bias the high half into the normal range
// of the containing float. Empty cells always have the all-zero word.
fn airOf(x: f32) -> vec2f {
  return max(unpack2x16float(bitcast<u32>(x)) - vec2f(0.0, 1.0), vec2f(0.0)) * 0.0625;
}
fn airWord(gas: vec2f) -> f32 {
  if (gas.x + gas.y <= 0.00001) { return 0.0; }
  return bitcast<f32>(pack2x16float(gas * 16.0 + vec2f(0.0, 1.0)));
}
// Strength at the foot of a jet, in metres of entrained air. The reach
// of the spray grows with the same normal impact power.
fn impactAt(p: vec3f, sprayRock: bool) -> f32 {
  var gas = 0.0;
  for (var i = 0u; i < u32(wu.rain.w); i++) {
    let v = wu.impacts[i];
    if (!sprayRock && v.w < 0.0) { continue; }
    let radius = select(0.12 + 3.5 * abs(v.w), 0.18 + 10.0 * abs(v.w), sprayRock);
    var x = (p - v.xyz) / radius;
    // Above a strike, spray wets a taller part of the wall than
    // its spread across the pool. Leave the pool footprint alone.
    if (sprayRock) { x.y *= select(1.0,0.41,x.y>0.0); }
    let weight = max(1.0 - dot(x, x), 0.0);
    gas += abs(v.w) * weight * weight;
  }
  return min(gas, 0.085);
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
// The rings of single drops, as slopes. A drop opens a crater with a rim (radius R = depth, no water added); when it falls shut, waves run out from it (Cauchy and Poisson, with weight g and skin T: w^2 = g k + T k^3). At the way r after the time t those waves are met whose groups go at r / t: a long one, held by weight, and a short one, held by the skin. None goes slower than 17.8 cm/s, where both are the same (4.4 cm long): there the ring stands out (Airy), and within it the water is calm again at once. k of both is fitted to better than 0.6 %. fine: what is shorter than this cannot be seen from here. Held against the whole integral: the steepest slope after 1 to 4 s is right to a sixth. rest: how high the water that is asked for stands: the ring runs on that water only on which the drop fell
fn ringed(q: vec2f, rest: f32, deep: f32, fine: f32) -> vec2f { var o = vec2f(0.0); let G0 = 0.17826; let W3 = 5.516e-6; let T = 7.4e-5; for (var i = 0u; i < u32(wu.rain.x) + select(0u,8u,wu.eye.w>0.5); i++) {
    var z: vec4f;
    var y: f32;
    if (i < u32(wu.rain.x)) {
      z = wu.rings[i];
      y = wu.ringy[i / 4u][i % 4u];
    } else {
      let k = 327680u + 2u*(i-u32(wu.rain.x));
      z = wsa[k];
      y = wsa[k+1u].x;
      if (z.w==0.0 || wu.at.z-z.z>2.0 || wu.at.z<z.z) { continue; }
    }
    if (abs(y - rest) > 0.3) { continue; } let w = q - z.xy; let r = length(w); let t = max(wu.at.z - z.z, 0.001); let wide = pow(0.5 * t * W3, 0.33333); let in_ = min((r - G0 * t) / wide, 0.0); if (in_ < -5.0 || r > 1.2 * t || r < 0.02) { continue; }
    let g = max(r / t, G0); let s = sqrt(max(1.0 - G0 * G0 / (g * g), 0.0)); let least = sqrt(2.0 * wide * W3 / t);
    let k = vec2f(2.45 / (g * g) * (1.8557 + s * (-2.3025 + s * (2.8012 + s * (-2.3439 + s * (1.2258 - 0.2365 * s))))), g * g / (2.25 * T) * (0.746 + s * (1.0869 + s * (-1.462 + s * (3.4092 + s * (-5.1451 + 2.3505 * s))))));
    let f = sqrt(k * (9.8 + T * k * k)); let bend = max(abs(3.0 * T * k - g * g) / f, vec2f(least)); let R2 = z.w * z.w;
    /* the skin of water at 10 degrees wears short waves out; after six seconds nothing is left to see */ let high = R2 * R2 * z.w / 8.0 * k * k * k * exp(-k * k * (0.25 * R2 + 0.0000026 * t)) / sqrt(k * r * t * bend) * smoothstep(vec2f(fine), vec2f(2.0 * fine), 6.283 / k);
    o -= w / r * dot(k * high, sin(f * t - k * r + vec2f(0.0, 1.5708))) * exp(1.05 * in_) * smoothstep(6.0, 4.0, t); } return o * smoothstep(0.004, 0.03, deep); }
// the water over a place, smooth from cell to cell; g: how its whole surface slopes
fn waveAt(q: vec2f) -> Wave { var o: Wave; o.ok = false; if (wu.org.w == 0) { return o; } let p = q / WD - 0.5; let c = vec2i(floor(p + 0.5)); if (any(c <= wu.org.xy) || any(c >= wu.org.xy + WN - 1)) { return o; } let f = p - vec2f(c);
  // The one-cell inset above covers all nine neighbours. Check the
  // stored key at each tap, but test the square only once per ray step.
  let mid = wvInside(c); if (mid.w < 0.5) { return o; } let m = wsa[wvAt(c)];
  let wx = vec3f(0.5 * (0.5 - f.x) * (0.5 - f.x), 0.75 - f.x * f.x, 0.5 * (0.5 + f.x) * (0.5 + f.x)); let wz = vec3f(0.5 * (0.5 - f.y) * (0.5 - f.y), 0.75 - f.y * f.y, 0.5 * (0.5 + f.y) * (0.5 + f.y)); let dx = vec3f(f.x - 0.5, -2.0 * f.x, f.x + 0.5); let dz = vec3f(f.y - 0.5, -2.0 * f.y, f.y + 0.5);
  o.ok = true; for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) { let k = c + vec2i(i, j); let b = wvInside(k); var s = m; var r = mid.y; var d = mid.x; if (b.w > 0.5 && abs(b.y - mid.y) < 0.3) { s = wsa[wvAt(k)]; r = b.y; d = b.x; } let w = wx[i + 1] * wz[j + 1]; o.e += w * s.x; o.rest += w * r; o.v += w * s.yz; var lift = 0.0;
    if (s.w != 0.0) {
      let gas = airOf(s.w);
      o.gas += w * gas;
      lift = bubbleLift(gas, r + s.x - d);
    }
    o.deep += w * max(r + s.x - d, 0.0); o.g += vec2f(dx[i + 1] * wz[j + 1], wx[i + 1] * dz[j + 1]) * (r + s.x + lift) / WD; } } return o; }
// the small ripples that running water carries along: two drifts take turns, so that none is drawn out for ever. k1, k2: how much of the coarse and the fine ones can be seen. They stand across the way of the water, the finest are only two or three centimetres long: those gather the light on the bed
fn ripple1(a: vec2f, x: vec2f, e: f32, k1: f32, k2: f32) -> vec2f { let q = vec2f(dot(a, x), dot(a, vec2f(-x.y, x.x)) * 0.62); let g = vec2f(gn(vec3f(q * 7.0, 1.0 + e)), gn(vec3f(q * 7.0, 25.0 + e))) * 0.40 * k1 + (vec2f(gn(vec3f(q * 19.0, 2.0 + e)), gn(vec3f(q * 19.0, 37.0 + e))) * 0.55 + vec2f(gn(vec3f(q * 47.0, 3.0 + e)), gn(vec3f(q * 47.0, 51.0 + e))) * 0.38) * k2; let h = vec2f(g.x, g.y * 0.75); return h.x * x + h.y * vec2f(-x.y, x.x); }
fn rippled(q: vec2f, v: vec2f, deep: f32, t: f32, k1: f32, k2: f32) -> vec2f { let s = length(v); let run = smoothstep(0.03, 0.5, s) * (0.30 + min(s, 1.6) * 0.65) * smoothstep(0.004, 0.05, deep); if (run < 0.01) { return vec2f(0.0); } let h0 = fract(t * 1.15); let h1 = fract(t * 1.15 + 0.5); let e = t * 0.9; let m = abs(h0 * 2.0 - 1.0); let q0 = q - v * (h0 - 0.5) * 0.87; let q1 = q - v * (h1 - 0.5) * 0.87 + 3.7;
  // the pattern lies in one of sixteen directions and goes over from one to the next: turned with every bend of the water it would be torn into threads, for its middle is far away
  let th = atan2(v.y, v.x) * 2.54647909; let k = floor(th); let f = smoothstep(0.32, 0.68, th - k); var o = vec2f(0.0); for (var i = 0; i < 2; i++) { let w = select(1.0 - f, f, i == 1); if (w < 0.01) { continue; } let g = (k + f32(i)) * 0.39269908; let x = vec2f(cos(g), sin(g)); let c = 17.3 * (((k + f32(i)) % 16.0 + 16.0) % 16.0); o += w * mix(ripple1(q0 + c, x, e, k1, k2), ripple1(q1 + c, x, e, k1, k2), m); } return run * o; }
// ripples too small to be seen from here still scatter what is mirrored: how much slope is lost
fn rippleLost(v: vec2f, deep: f32, k1: f32, k2: f32) -> f32 { let s = length(v); let run = smoothstep(0.03, 0.5, s) * (0.30 + min(s, 1.6) * 0.65) * smoothstep(0.004, 0.05, deep); return run * 0.24 * sqrt(max(0.16 * (1.0 - k1 * k1) + 0.45 * (1.0 - k2 * k2), 0.0)); }
// no water in a cave stands quite still: drops and draughts keep it trembling
fn shimmer(q: vec2f, t: f32, k1: f32, k2: f32) -> vec2f { return vec2f(gn(vec3f(q * 3.1, t * 0.5)), gn(vec3f(q * 3.1, t * 0.5 + 9.0))) * 0.0045 * k1 + vec2f(gn(vec3f(q * 14.0, t)), gn(vec3f(q * 14.0, t + 9.0))) * 0.0030 * k2; }
