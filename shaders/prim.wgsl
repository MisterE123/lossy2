// Solids. Mirrors src/plan.rs and src/sdf.rs.
struct Prim { pos: vec3f, kind: u32, rot: vec4f, size: vec3f, round: f32, par: vec4f, mat: u32, op: u32, blend: f32, seed: u32, lo: vec3f, layer: u32, hi: vec3f, id: u32 }
struct Light { pos: vec3f, radius: f32, color: vec3f, kind: u32, dir: vec3f, cone: f32, reach: f32, flicker: f32, seed: u32, pad: u32 }
// How much of a spot lamp goes this way (c: cosine off its axis). A lamp over
// water (Light::CANOPY) has no rim: its light spreads in the water and fades.
fn spotShare(q: Light, c: f32) -> f32 {
  if (q.seed == 0x41435155u) { return smoothstep(q.cone - 0.14, mix(q.cone, 1.0, 0.5), c); }
  return smoothstep(q.cone, mix(q.cone, 1.0, 0.35), c);
}
struct Water { lo: vec3f, level: f32, hi: vec3f, murk: f32, tint: vec3f, flow: f32, mask: vec4u } // mask: 1 + where its outline begins in idx (0: the whole box is water), cells along x and z
// what is here: signed distance, material, the prim's seed and two free tags, the prim's own local position (for grain, boards, courses)
struct Hit { d: f32, mat: u32, seed: u32, tag: vec2f, lp: vec3f, dim: vec3f }
fn unrot(v: vec3f, q: vec4f) -> vec3f { let u = -q.xyz; let t = 2.0 * cross(u, v); return v + q.w * t + cross(u, t); }
fn hashv(a: u32, b: u32) -> f32 { var h = 0x9e3779b9u; h ^= a; h *= 0x85ebca6bu; h ^= h >> 13u; h *= 0xc2b2ae35u; h ^= h >> 16u; h ^= b; h *= 0x85ebca6bu; h ^= h >> 13u; h *= 0xc2b2ae35u; h ^= h >> 16u; return f32(h >> 8u) / 16777216.0; }
fn sdBox(p: vec3f, h: vec3f, r: f32) -> f32 { let q = abs(p) - (h - r); return length(max(q, vec3f(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
fn capEnd(a: f32, b: f32, r: f32) -> f32 { return min(max(a, b), 0.0) + length(max(vec2f(a, b), vec2f(0.0))) - r; }
// where the axis of the bent solid asked last is nearest: the way there (measured as the solid measures) and how far along
var<private> digE_: vec4f;
fn sdBezier(p: Prim, w: vec3f) -> f32 {
  let a = p.pos; let b = p.rot.xyz; let c = p.size; var sq = p.par.x; if (sq <= 0.0) { sq = 1.0; } var bd = 1e9; var bt = 0.0; let iv = vec3f(1.0, 1.0 / sq, 1.0);
  let A = (a - w) * iv; let B = 2.0 * (b - a) * iv; let C = (a - 2.0 * b + c) * iv;
  for (var i = 0; i <= 6; i++) { let t = f32(i) / 6.0; let v = A + (B + C * t) * t; let d = dot(v, v); if (d < bd) { bd = d; bt = t; } }
  let k3 = 2.0 * dot(C, C); let k2 = 3.0 * dot(B, C); let k1 = dot(B, B) + 2.0 * dot(A, C); let k0 = dot(A, B); // the nearest point exactly: anything less leaves a crease at every step
  for (var i = 0; i < 4; i++) { let f = ((k3 * bt + k2) * bt + k1) * bt + k0; let g = max((3.0 * k3 * bt + 2.0 * k2) * bt + k1, 0.12 * k1 + 1e-6); bt = clamp(bt - clamp(f / max(g, 1e-6), -0.12, 0.12), 0.0, 1.0); }
  var ev = A + (B + C * bt) * bt; bd = dot(ev, ev); digE_ = vec4f(ev, bt);
  // the ground of a passage where it stands out into another way: its sides are the rim of a ledge, its top stays as it is
  if (p.par.z > 0.0) { let R = mix(p.rot.w, p.round, bt); let k = 2.4 * p.par.z; let q = length(ev.xz); let out = (sqrt(bd) - R - k) * min(sq, 1.0); /* a lower bound does only where it cannot matter any more: anywhere else the ground would jump, and tear */ if (bd > (R + k + 0.4) * (R + k + 0.4) && out > soFar_) { return out; } let T = B + 2.0 * C * bt; let g = clamp(abs(dot(ev, T)) / (max(length(T), 1e-5) * R) / 0.45 - 0.33, 0.0, 1.0); if (g > 0.0 && q > 0.55 * R && bd > (R - 0.7) * (R - 0.7) * step(0.7, R)) { let r = rim(w); let f = R / max(vec3f(R) + p.par.z * r.xyz * g * smoothstep(0.55, 0.95, q / R), vec3f(R * 0.6)); let e = sqrt(q * q * f * f + ev.y * ev.y) - R; ev = vec3f(ev.x * f.x, ev.y, ev.z * f.x); let dd = max(bedNext(bedNext(e.x, 0.21 * r.w, e.y), 0.21 * (1.0 - r.w), e.z) + R, 0.0); bd = dd * dd; } }
  let d = (sqrt(bd) - mix(p.rot.w, p.round, bt)) * min(sq, 1.0); if (p.par.z < 0.0) { let k = -p.par.z; if (d > 1.4 * k + 0.7) { return d - 1.4 * k; } return d + k * lump(w); } return d;
}
// what lies loose never makes a smooth back: hummocks and hollows, from a few metres down to half a metre
var<private> lumP_: vec3f = vec3f(1e9); var<private> lumV_: f32;
fn lump(w: vec3f) -> f32 { if (all(w == lumP_)) { return lumV_; } lumP_ = w; lumV_ = clamp(1.1 * gn(w * 0.40 + 17.0) + 0.75 * gn(w * vec3f(0.95, 0.6, 0.95) + 3.0) + 0.40 * gn(w * 2.3 + 31.0), -1.4, 1.4); return lumV_; }
// (Under its floor it ends a little below par.x: there may be another passage down there.)
// A pile under a roof that fell. s.y - par.x is its height over the floor, half its width s.x and s.z. pileH: how high it stands at a place (xz of its own): a crest that wanders, flanks at the angle at which stone comes to rest, tongues that ran out farther
fn pileH(p: Prim, l: vec2f) -> f32 {
  let s = p.size; let m = min(s.x, s.z); let u = l / m; let f = fract(p.pos.xz * 0.173) * 6.2831853; let a = sin(u.x * 2.6 + 1.1 * sin(u.y * 2.1 + f.y) + f.x); let b = sin(u.y * 3.7 + 1.3 * sin(u.x * 1.7 + f.x) + 1.3 * f.y);
  let x = 1.75 * (1.0 - length(l / s.xz) * (1.0 + 0.19 * a + 0.13 * b)); let c = 0.86 - 0.24 * sin(u.x * 4.3 - u.y * 2.9 + 2.0 * f.x); let g = max(0.5 - abs(x - c), 0.0); var h = min(x, c) - 0.5 * g * g; if (h < 0.0) { h *= 2.0; } return 1.15 * (1.0 - 0.28 * fract(p.round)) * (s.y - p.par.x) * h; }
// What was washed in since it fell, p.round: 0 a fresh pile, 1 a mound of mud with a few stones in it. It lies thickest at the foot and on the side away from where it came, and the crest is bare the longest. x: how much of the full depth lies here, 0 to 1; y: that depth in metres (0.24 of the measure of the great blocks, which the rubble carries as its seed)
fn pileSilt(p: Prim, l: vec2f, H: f32, V: f32) -> vec2f { let hi = p.size.y - p.par.x; let rel = clamp(H / hi, 0.0, 1.0); let t = p.pos.x * 0.37 + p.pos.z * 0.23; let lee = dot(l / p.size.xz, vec2f(cos(t), sin(t))); let u = clamp((1.35 * p.round - 0.15 - 0.75 * rel * rel + 0.30 * lee - 0.52 * V) / 0.55, 0.0, 1.0); return vec2f(u * u * (3.0 - 2.0 * u), min(0.24 * bitcast<f32>(p.seed), 0.40 * hi)); }
fn pileFlat(p: Prim) -> f32 { let e = 2.6 * (p.size.y - p.par.x) / min(p.size.x, p.size.z); return 1.0 / sqrt(1.0 + e * e); }
// Four irregularly spaced fragments share each patch of the slope.
// The lower envelope is fines, the upper one a set of broken caps.
fn scree(p: Prim, l: vec3f, v: f32) -> f32 {
  let pitch = clamp(0.235 * bitcast<f32>(p.seed), 0.105, 0.30);
  let pos = vec2f(l.x + 0.37*l.z, l.z - 0.21*l.x) / pitch + vec2f(1.08,-0.75)*v;
  let grit = gn(vec3f(pos*1.65, 1.7));
  var best = -0.054 + 0.052*grit;
  for (var k = 0u; k < 4u; k++) {
    let cell = floor(pos) + vec2f(f32(k & 1u), f32(k >> 1u));
    let key = bitcast<vec2u>(vec2i(cell));
    let h = hash3(key.x,key.y);
    let off = fract(h*vec3f(17.0,23.0,37.0)) - 0.5;
    let q = pos - cell + 0.62*off.xy + vec2f(0.14,-0.09)*grit;
    let axis = normalize(h.xz-0.49999);
    let u = dot(q,axis);
    let t = dot(q,vec2f(-axis.y,axis.x));
    let r = 0.21 + 0.345*h.y;
    let rim = max(length(q),max(1.37*abs(t+off.z*u),0.85*abs(u-0.4*t)));
    let cap = r*(0.18 + 0.44*h.z) + 0.61*(off.x*u + off.y*t) + 0.026*grit;
    let flank = min(0.95*(r-rim), 0.37*r - 0.55*(u+0.72*t));
    best = max(best,min(cap,flank));
  }
  return clamp(0.78*v - (best - 0.019)*pitch*0.81*pileFlat(p)/max(-p.par.z,0.05),-1.4,1.4);
}
// what lies between the blocks: rubble, -par.z how lumpy
// The old far > 0.8 cutoff is part of the shape. Below the crest the
// height field can still be solid there. Intersect with the signed
// distance bound of that same envelope (Prim::heap_limits, sdf::heap_edge).
fn heapD(raw: Prim, w: vec3f, l: vec3f) -> f32 {
  var p = raw;
  if (p.round >= 2.0) { p.round -= 2.0; }
  let s = p.size; let k = -p.par.z; let y = l.y - p.par.x;
  let high = s.y - p.par.x;
  let pad = (0.8 + 0.32 * p.round * high) / 0.7;
  let radial = (length(l.xz / s.xz) - 1.6) * min(s.x, s.z);
  let edge = max(y - 1.2 * high - 1.4 * k, radial) - pad;
  if (edge > 0.8) { return edge; }
  let base = max(edge, -l.y - min(high, 0.6));
  let V = lump(w); var H = pileH(p, l.xz);
  var relief = V;
  // Fines and chips have a bounded thickness. Above the deepest
  // possible sediment, no cap can win the union.
  if (raw.round >= 2.0 && (y-H)*pileFlat(p) <= soFar_ + 1.4*k + 0.48*high) { relief = scree(p,l,V); }
  if (p.round <= 0.0) { return max((y - H) * pileFlat(p) + k * relief, base); }
  /* the sediment: it fills, slumps along a scar near the top, and water that ran off it cut small gullies */ let hi = s.y - p.par.x; let m = pileSilt(p, l.xz, H, V); let rel = clamp(H / hi, 0.0, 1.0); let q = l.xz / min(s.x, s.z); let g = 1.0 - abs(sin(4.0 * q.x + 1.7 * V + p.pos.z) + sin(4.6 * q.y - 1.3 * V + p.pos.x)) * 0.9; let scar = 1.0 - smoothstep(0.0, 0.10, rel - 0.60 - 0.16 * V);
  H += m.x * (m.y - 0.07 * hi * scar * smoothstep(0.10, 0.60, rel) - 0.30 * m.y * max(g, 0.0) * max(g, 0.0));
  /* and at the foot it runs out into the floor */ let lvl = -0.05 - 0.6 * max(length(l.xz / s.xz) - 1.0, 0.0) * min(s.x, s.z); let b = 0.32 * p.round * hi; let e = max(b - abs(H - lvl), 0.0); H = max(H, lvl) + e * e * 0.25 / max(b, 0.01);
  return max((y - H) * pileFlat(p) + k * relief * (1.0 - 0.80 * m.x), base); }
fn hash3(a: u32, b: u32) -> vec3f { return vec3f(pcg3(vec3u(a, b, 77u)) >> vec3u(8u)) / 16777216.0; }
// A block that broke out of a bed, by hand of nobody: par.z = size of its larger chips in metres. Mirrored in src/sdf.rs, number for number.
// top and bottom are bedding planes, a little wavy; the sides are joints that broke back bed by bed, each by its own measure; along the edges flakes are gone, here none, there many; corners are lost; some blocks are cracked through
// what is already nearer than this hides the chips (set by map)
var<private> soFar_: f32 = 1e9;
// who asks only wants to know whether the surface is nearer than this: farther off the plain shape will do
var<private> care_: f32 = 1e9;
// how far the edge of one bed stands back, in chips
fn bedFace(q: vec3f, n1: f32, n2: f32) -> f32 { let w = q.y * 6.2831853; return 0.55 * q.z + 0.9 * abs(n1 * cos(w) + n2 * sin(w)); }
// where bed i of a block begins
fn bedEdge(p: Prim, i: f32, m: f32, th: f32) -> f32 { if (i < 0.5) { return -1e3; } if (i > m - 0.5) { return 1e3; } if (p.par.y < 0.0) { return i * th - p.size.y; } return (i + 0.6 * (hash3(p.seed, 100u + u32(i)).x - 0.5)) * th - p.size.y; }
// Inside, the border between two beds is no surface: what counts is how far it is to where the next bed ends. (Once it was taken for one: a skin of distance 0 through the middle of every hollow, which the relief of the rock blew up into slabs floating in the air, and slits that ran into the blocks)
fn bedNext(d: f32, h: f32, f: f32) -> f32 { if (d < 0.0) { let g = max(-f, 0.0); return max(d, -sqrt(h * h + g * g)); } return min(d, max(h, f)); }
// What came off a roof of ice: a sheet bent as the roof was (par.w: how far its middle stands over its ends), broken off square; since then its edges melted round (-par.z: how wide) and water hollowed it
fn melted(p: Prim, l0: vec3f) -> f32 {
  let s = p.size; let k = -p.par.z; let t = hashv(p.seed, 91u) * 6.2831853; let u = clamp(dot(l0.xz, vec2f(cos(t), sin(t))) / max(s.x, s.z), -1.3, 1.3); let l = vec3f(l0.x, l0.y + p.par.w * (u * u - 0.35), l0.z); let e = abs(l) - s; var d = max(e.x, e.y);
  { let h = max(k - abs(e.x - e.y), 0.0); d += h * h * 0.25 / k; let g = max(k - abs(d - e.z), 0.0); d = max(d, e.z) + g * g * 0.25 / k; }
  let n = u32(p.par.x); for (var i = 0u; i < n; i++) { let a = hashv(p.seed, i * 3u) * 6.2831853; let z = hashv(p.seed, i * 3u + 1u) * 2.0 - 1.0; let r = sqrt(1.0 - z * z); let nn = vec3f(r * cos(a), z, r * sin(a)); let f = dot(nn, l) - dot(abs(nn), s) * (0.42 + 0.3 * hashv(p.seed, i * 3u + 2u)); let g = max(k - abs(d - f), 0.0); d = max(d, f) + g * g * 0.25 / k; }
  if (d > 1.5 * k + 0.1) { return (d - 0.5 * k) * 0.85; } let o = vec3f(f32(p.seed & 255u)) * 0.37; let w = 0.42 / max(k, 0.20 * max(s.x, s.z)); return (d + k * (0.36 * gn(l * w + o) + 0.16 * gn(l * w * 2.3 + o.yzx + 7.0))) * 0.85; }
fn broken(p: Prim, l: vec3f) -> f32 {
  let s = p.size; let k = p.par.z; let code = u32(max(-p.par.y, 0.0)); let mode = code & 7u;
  var e0 = abs(l) - s;
  if (code != 0u) { e0.z = abs(0.25785004 * l.x + 0.96618495 * l.z) - s.z; }
  if (mode == 4u) { e0.x = -1e3; e0.z = -1e3; }
  var a = max(e0.x, e0.z); var b = min(e0.x, e0.z); let c = e0.y; let n = u32(p.par.x);
  // A chip can only take rock away. Reject by the uncut joint cell
  // before generating any of its normals.
  if (code != 0u && p.op == 0u && max(a,c) > soFar_ + p.round + 0.01) { return max(a,c) - p.round; }
  for (var i = 0u; i < n; i++) { let q = hash3(p.seed, i);
    var e: f32;
    if (mode == 4u) {
      let faces = array<vec2f, 11>(
        vec2f(1,0), vec2f(0.309017,0.951057), vec2f(-0.809017,0.587785),
        vec2f(-0.809017,-0.587785), vec2f(0.309017,-0.951057),
        vec2f(1,0), vec2f(0.5,0.8660254), vec2f(-0.5,0.8660254), vec2f(-1,0),
        vec2f(-0.5,-0.8660254), vec2f(0.5,-0.8660254));
      let shift = f32((p.seed >> (5u * i)) & 31u);
      e = dot(faces[i + select(0u, 5u, n == 6u)], l.xz) - s.x * (0.74 + 0.0032 * shift);
    } else if (code != 0u) {
      if (n >= 3u) {
        let x = select(-1.0, 1.0, (p.seed & 2u) == 0u);
        let z = select(-1.0, 1.0, (p.seed & 4u) == 0u);
        var cut: vec4f;
        switch i {
          case 0u: { cut = vec4f(x*(0.34+q.x), 0.14+0.59*q.y, z, 0.37+0.58*q.z); }
          case 1u: { cut = vec4f(-x*(0.18+0.73*q.x), 1.0, z*(q.y-0.50), 0.14+0.77*q.z); }
          case 2u: { cut = vec4f(x, 0.25+0.75*q.x, -z*(0.28+q.y), 0.62+0.64*q.z); }
          case 3u: { cut = vec4f(-x*(0.34+q.x), 0.53*q.y, -z, 1.02+0.46*q.z); }
          default: { cut = vec4f(x*(q.x-0.5), 1.0, -z*(0.55+q.y), 0.78+0.72*q.z); }
        }
        // Keep the middle of a large bed for what rests on it.
        if (s.z > 0.46 && s.x > 0.24) {
          cut.w = max(cut.w, cut.y + 0.48*(abs(cut.x)+abs(cut.z)));
        }
        let v = cut.xyz / s;
        let normal = vec3f(v.x + 0.25785004*v.z, v.y, 0.96618495*v.z);
        e = (dot(normal,l) - cut.w) * inverseSqrt(dot(normal,normal));
      } else {
      let hand = select(-1.0, 1.0, (p.seed & 2u) == 0u);
      let nn = normalize(vec3f(hand * (0.20 + q.x), 0.84 * q.y - 0.42, select(-0.78, 0.78, ((p.seed ^ i) & 1u) == 0u)));
      e = dot(nn, l) - dot(abs(nn), s) * (0.46 + 0.24 * q.z);
      }
    } else {
      let t = q.x * 6.2831853; let z = q.y * 2.0 - 1.0; let r = sqrt(1.0 - z * z);
      let nn = vec3f(r * cos(t), z, r * sin(t));
      e = dot(nn, l) - dot(abs(nn), s) * (0.42 + 0.3 * q.z);
    }
    if (e > a) { b = a; a = e; } else if (e > b) { b = e; } }
  let whole = max(a, c); /* chips only ever take away: outside and deep inside the plain shape is enough. But not close by: there the true face may lie half a metre deeper, and where a hollow says that it begins just here, the relief of the rock (up to some 20 cm) breaks through and opens a slit along the plain shape. And whoever asks with little care must hear the same: else a square is passed over that holds surface */ if (whole > min(select(0.07, 0.30, p.op == 1u), min(soFar_, care_ + select(0.0, 0.25, p.op == 1u))) || whole < -3.0 * k) { return whole - p.round; }
  // In a fallen body only the torn faces carry the shell of the break.
  if (code != 0u && n >= 3u && p.op == 0u) {
    let old = max(abs(l.x) - s.x, abs(0.25785004*l.x + 0.96618495*l.z) - s.z);
    let fresh = clamp((a - old) / k, 0.0, 1.0);
    let u = l / s;
    let dice = hash3(p.seed, 92u);
    let g = gn(l * (0.42/k) + dice * 53.0);
    let offset = u.yz - dice.xz + vec2f(0.0,0.5);
    let shell = max(1.0 - dot(offset, offset), 0.0);
    let side = a + k * (0.06 + 0.09*g + fresh*(0.84*shell + 0.52*abs(g)));
    let rim = select(0.0,max(1.0-abs(u.z+0.55-dice.y+0.33*u.x)*1.65+0.42*g,0.0),fract(p.par.x)>0.0);
    let curve = select(0.0,0.38*s.y*(u.z*u.z-0.32),mode == 3u);
    let bed = c + k * (0.04 + 0.09*g) + curve*u.y;
    let wear = p.round * (1.55 - 0.97*fresh) + k*(0.26 + 0.42*abs(g));
    var dist = max(max(side,bed),max(0.5*(side+bed)+wear+k*rim*0.92,0.5*(side+b)+wear+k*(0.15+0.45*g)));
    if (mode == 1u) { dist = max(dist,(dot(u,u)-1.37)*0.37*min(s.x,min(s.y,s.z))+k*0.36*g); }
    if (mode == 0u && k > 0.008 && dice.y < f32((code >> 9u) & 15u) / 15.0) {
      let leaf = 0.001 * f32(code >> 13u);
      let count = floor(2.0*s.y / leaf + 0.5);
      if (count > 1.0) {
        let seam = (1.0 + floor(dice.z*(count-1.0))) * (2.0*s.y/count) - s.y;
        dist = max(dist, p.round + 0.14*k - abs(l.y - seam + 0.085*k*g));
      }
    }
    // Across a joint cell the two halves keep the same bed and a
    // matching irregular edge, parted by the impact.
    if (mode == 0u && s.z > 0.21 && (p.seed & 24u) == 8u) {
      let fault = l.z + (dice.z - 0.5)*s.z + (dice.x - 0.5)*l.x + 0.18*l.y + 0.31*k*g;
      dist = max(dist,p.round + min(0.028,0.055*s.z) - abs(fault));
    }
    return dist - p.round;
  }
  let o = hash3(p.seed, 91u) * 60.0 + p.pos.xzy * 0.37; let dice = hash3(p.seed, 92u); let f = 0.16 / k;
  let n1 = gn(vec3f(l.x, 0.0, l.z) * f * 1.5 + o); let n2 = gn(l * f * 3.1 + o.zxy);
  // Number of leaves that stayed together through the fall.
  var m = 1.0;
  if (code == 0u) { m = 2.0 + floor(dice.x * 4.99); }
  else if (mode == 0u) { m = clamp(floor(2.0 * s.y / (0.001 * f32(code >> 13u)) + 0.5), 1.0, 16.0); } let th = 2.0 * s.y / m; var side = 1e9;
  // a face is worked out only where it could be the outer one: gn stays within 0.9
  let least = whole - 0.33 * k; if (a + 1.70 * k < least) { side = least; } else { var j = clamp(floor((l.y + s.y) / th), 0.0, m - 1.0); var lo = bedEdge(p, j, m, th); var hi = bedEdge(p, j + 1.0, m, th); if (l.y < lo) { j -= 1.0; hi = lo; lo = bedEdge(p, j, m, th); } else if (l.y > hi) { j += 1.0; lo = hi; hi = bedEdge(p, j + 1.0, m, th); }
    let g = u32(j); side = a + k * bedFace(hash3(p.seed, 100u + g), n1, n2); if (hi - l.y < abs(side)) { side = bedNext(side, hi - l.y, a + k * bedFace(hash3(p.seed, 101u + g), n1, n2)); } if (l.y - lo < abs(side)) { side = bedNext(side, l.y - lo, a + k * bedFace(hash3(p.seed, 99u + g), n1, n2)); } }
  var d = max(c + k * (0.10 + 0.22 * n1 + 0.14 * n2), side);
  // edges and corners: far from them there is nothing to chip
  let ac = 0.5 * (a + c); let ab = 0.5 * (a + b); let abc = (a + b + c) / 3.0; if (ac + 1.80 * k > least || ab + 1.95 * k > least || abc + 4.9 * k > least) { let n3 = gn(l * f + o.yzx); let n4 = abs(n2) * 1.1;
  d = max(d, ac + k * (0.06 + 1.30 * max(n3 + 0.02, 0.0) + 0.55 * n4));
  d = max(d, ab + k * (0.10 + 1.50 * max(0.02 - n3, 0.0) + 0.45 * n4));
  d = max(d, abc + k * (0.15 + 2.4 * max(n1 + n3, 0.0) + 0.4 * n4)); }
  // Secondary break along a parting, never inside the roof scar.
  if (p.op != 1u && m > 1.0 && dice.y < f32((code >> 9u) & 15u) / 15.0 && k > 0.008) {
    let seam = (1.0 + floor(dice.z * (m - 1.0))) * th - s.y;
    d = max(d, p.round + 0.08 * k - abs(l.y - seam + 0.12 * k * n1));
  }
  if (code != 0u) {
    let wear = min(p.round, 0.32 * min(s.x, min(s.y, s.z)));
    let rim = min(abs(a - c), max(abs(a - b), c - a));
    d += max(wear * 2.0 - rim, 0.0) * 0.43;
    if (mode == 1u) {
      let uv = l / s;
      let curve = (dot(uv, uv) - 1.42) * 0.39 * min(s.x, min(s.y, s.z));
      d = max(d, curve + k * (0.5 * n2 + 0.85 * n1));
    }
    if (mode == 2u) {
      let shell = (abs(l.xz) - s.xz) / k + vec2f(0.6, 0.8);
      d = max(d, c + k * max(1.2 - dot(shell, shell), 0.0));
      d = max(d, abc + k * (1.65 + 0.9 * n1));
    }
  }
  return d - p.round;
}
// The blocks of such a pile, -par.z - 10 their measure in metres: on every square of a net lies one, or none, each with its own size, turn, tilt and breaks. stk: the one that is nearest (its own place in it, its half sizes, its number), for the look of it
var<private> stkL_: vec3f; var<private> stkZ_: vec3f; var<private> stkS_: u32;
fn stackD(raw: Prim, w: vec3f, l: vec3f) -> f32 {
  var p = raw;
  stkS_ = 0u;
  let settled = p.round >= 2.0;
  if (settled) { p.round -= 2.0; }
  let g = -p.par.z - 10.0; let y = l.y - p.par.x; let base = (y - pileH(p, l.xz)) * pileFlat(p); if (base > min(0.85 * g + 0.4, 0.85 * g + soFar_)) { return base - 0.85 * g; } if (base < -0.8 * g) { return 0.3 * g; }
  /* a block farther off than soFar_ changes nothing: most of the four need not be asked, where some other solid is near already */ let c0 = floor(l.xz / g - 0.5); var best = max(min(0.20 * g, soFar_), base - 0.85 * g);
  let code = u32(-p.par.y);
  let mode = code & 7u;
  let ratio = f32((code >> 3u) & 63u) / 32.0;
  let leaf = f32(code >> 13u) * 0.0005;
  let splitRate = f32((code >> 9u) & 15u) / 15.0;
  let wear = 0.012 + 0.105 * fract(p.round) + select(0.0, 0.14, mode == 1u);
  for (var i = 0u; i < 4u; i++) { let c = c0 + vec2f(f32(i & 1u), f32(i >> 1u)); let id = pcg3(vec3u(bitcast<u32>(i32(c.x)), bitcast<u32>(i32(c.y)), p.seed)); let r = vec3f(id >> vec3u(8u)) / 16777216.0;
    if (r.z > select(select(select(0.86, 0.63, mode == 4u), 0.42, mode == 2u), 0.96, settled && p.round >= 1.0)) { continue; }
    let at = (c + 0.5 + 0.28 * (r.xy - 0.5)) * g;
    if (length(l.xz - at) - 0.84 * g > best) { continue; }
    let r2 = hash3(id.x, id.y); let r3 = hash3(id.z, id.x);
    var hz = g * select(0.185,select(0.18,0.26,p.round >= 1.0),settled) / sqrt(1.0 - select(0.83,0.85,settled) * r2.x);
    let splinter = mode == 1u && r2.z < 0.68;
    if (mode == 1u) { hz *= select(1.24, 0.52, splinter); }
    hz = min(hz, 0.43 * g);
    let hx = select(hz * ratio * (0.82 + 0.24 * r2.y) * select(1.0, 0.48, splinter), hz, mode == 4u);
    var h = vec3f(hx, 0.0, hz);
    let cap = hz * (0.48 + 0.43 * r2.z);
    var hy = min(cap, leaf);
    if (mode == 1u && !splinter) { hy = cap; }
    if (mode == 0u) {
      let goal = cap * (1.0 - 0.74 * splitRate);
      hy = select(goal, floor(goal / leaf) * leaf, goal > leaf);
    }
    /* the rubble dips under the small ones, by more than they are thick: they reach down to it, their tops stay where they are */ let foot = select(0.0, 0.13 * g, p.round >= 1.0); h.y = hy + foot;
    if (length(l.xz - at) > 1.16 * length(h) + best) { continue; }
    let H = pileH(p, at);
    if (H < -0.12 * g) { continue; }
    let o = l - vec3f(at.x, p.par.x + H + hy * select(0.75*r3.x-0.35,0.92*r3.x-0.17,settled) - foot, at.y); if (length(o) - length(h) * 1.16 > best) { continue; }
    let yaw = -0.75 + (r3.y - 0.5) * select(0.12, 1.7, p.round >= 1.0);
    let ta = 0.04 + select(0.32,0.58,settled) * r3.z * r3.z; /* what the mud has buried is not there */ if (p.round > 0.15) { var a = p; a.round = fract(p.round); a.seed = bitcast<u32>(select(g, g / 0.42, p.round >= 1.0)); let m = pileSilt(a, at, H, 0.6); if (0.70 * m.x * m.y - 0.05 > hy * (0.75 * r3.x + 0.65) + 0.5 * h.x * ta + 0.10 * (p.size.y - p.par.x) * m.x) { continue; } } let td = r.x * 40.0; let q1 = vec4f(sin(0.5 * ta) * cos(td), 0.0, sin(0.5 * ta) * sin(td), cos(0.5 * ta)); let q = unrot(unrot(unrot(o, q1), vec4f(-p.rot.xyz, p.rot.w)), vec4f(0.0, sin(0.5 * yaw), 0.0, cos(0.5 * yaw)));
    var b = p; b.size = h; b.pos = vec3f(r.x, r.y, r3.x) * 50.0; b.seed = id.x; b.par = vec4f(select(select(1.0,3.0,settled), 5.0, mode == 4u) + f32(id.y % 2u), p.par.y, clamp(min(0.15 * h.x, 0.42 * h.y), 0.004, 0.24), 0.0); b.round = min(h.x, min(h.y, h.z)) * wear; let d = broken(b, q); if (d < best) { best = d; stkL_ = q; stkZ_ = h; stkS_ = id.x | 1u; } }
  return best; }
// the ground of a hollow where it stands out into another way: a ledge of rock, never a drum. Its rim runs in and out (outwards only, so that it still reaches the walls of its own hollow), bed by bed, and it draws in below. par.z: how much
// x: this bed, y: the one below, z: the one above, w: where between them, 0 to 1
var<private> rimP_: vec3f = vec3f(1e9); var<private> rimV_: vec4f;
fn rim(w: vec3f) -> vec4f { if (all(w == rimP_)) { return rimV_; } rimP_ = w; let a = gn(w * 0.95); let b = gn(w * vec3f(2.9, 1.1, 2.9) + 7.0); let t = w.y / 0.23 + 1.6 * gn(vec3f(w.x, 0.0, w.z) * 0.45 + 3.0); let j = i32(floor(t)); let o = 2.0 * a + 0.8 * b - 0.8; rimV_ = vec4f(clamp(o + 0.75 * (vec3f(hashv(bitcast<u32>(j), 77u), hashv(bitcast<u32>(j - 1), 77u), hashv(bitcast<u32>(j + 1), 77u)) - 0.5), vec3f(-1.6), vec3f(0.5)), t - floor(t)); return rimV_; }
fn ledge(p: Prim, w: vec3f, under: f32, dr0: f32) -> f32 {
  let k = p.par.z; let dr = dr0 + 0.35 * max(under - 0.35, 0.0); if (dr < -0.7 || under < -0.6) { return dr; } if (dr > 2.4 * k + 0.4) { return dr - 2.4 * k; }
  /* the step from one bed to the next is a face too: without it the distance jumped there by up to 20 cm, no square saw surface, and the splats of the step were missing */ let r = rim(w); return bedNext(bedNext(dr - k * r.x, 0.21 * r.w, dr - k * r.y), 0.21 * (1.0 - r.w), dr - k * r.z);
}
// A boardwalk: -par.z the measure of a board, par.w how rotten (0 to 1). Each board is a piece of its own: its width, its length, how it lies, warps and sags, and what the rot took of its ends. brd: the one that is nearest (its place in it, its half sizes, its number)
var<private> brdL_: vec3f; var<private> brdZ_: vec3f; var<private> brdI_: f32;
// where board k begins: nobody sorted them by width
fn boardCut(p: Prim, k: f32, n: f32) -> f32 { if (k < 0.5 || k > n - 0.5) { return 0.0; } return (f32(pcg3(vec3u(u32(k) + 9000u, bitcast<u32>(p.pos.x), bitcast<u32>(p.pos.z))).x >> 8u) / 16777216.0 - 0.5) * 0.46; }
fn boardD(p: Prim, l: vec3f) -> f32 { let s = p.size; let hull = sdBox(l, s + vec3f(0.018, 0.012, 0.02), 0.004); if (hull > 0.14) { return hull; } let rot = p.par.w; let n = max(round(2.0 * s.z / -p.par.z), 1.0); let g = 2.0 * s.z / n; let i0 = clamp(floor((l.z + s.z) / g), 0.0, n - 1.0); var best = 0.30;
  for (var j = -1; j <= 1; j++) { let k = i0 + f32(j); if (k < 0.0 || k >= n) { continue; } let id = pcg3(vec3u(u32(k), bitcast<u32>(p.pos.x), bitcast<u32>(p.pos.z))); let r = vec3f(id >> vec3u(8u)) / 16777216.0; let r2 = hash3(id.x, id.y); let r3 = hash3(id.z, id.x);
    if (r.z < 0.015 + 0.10 * rot && (u32(k) & 1u) == 1u && k < n - 1.0) { continue; }
    let e0 = boardCut(p, k, n) * g; let e1 = boardCut(p, k + 1.0, n) * g; let hz = 0.5 * (g + e1 - e0) * (0.975 - 0.12 * r.x * r.x); let hy = s.y * (0.78 + 0.16 * r.y); var ea = (0.012 + 0.075 * rot) * r2.x * r2.x - 0.014 * r3.y; var eb = (0.012 + 0.075 * rot) * r2.y * r2.y - 0.014 * r3.z; if (r2.z < 0.16 * rot) { ea += 0.08 + 0.24 * r3.x; } else if (r2.z > 1.0 - 0.16 * rot) { eb += 0.08 + 0.24 * r3.x; }
    let h = vec3f(s.x - 0.5 * (ea + eb), hy, hz); var o = l - vec3f(0.5 * (ea - eb), s.y - hy - 0.008 * r3.z, -s.z + (k + 0.5) * g + 0.5 * (e0 + e1) + (r.y - 0.5) * 0.03 * g); o.z -= 0.024 * (r3.x - 0.5) * o.x; o.y -= 0.022 * (r3.y - 0.5) * o.x; let e = clamp(o.z / hz, -1.2, 1.2); let u = clamp(o.x / h.x, -1.0, 1.0); o.y += (0.004 + 0.034 * rot * r2.y) * r3.x * (1.0 - u * u) - 0.0065 * (2.0 * r2.x - 0.6) * e * e;
    var d = sdBox(o, h, 0.004); if (d < 0.03 && rot > 0.02) { let end = smoothstep(0.17, 0.0, h.x - abs(o.x)) * rot; let side = smoothstep(0.55, 1.0, abs(e)) * rot; let c = f32(id.x & 1023u); if (end > 0.0) { d += end * (0.009 + 0.017 * gn(vec3f(o.x * 21.0 + c, o.y * 30.0, o.z * 42.0))); } if (side > 0.0) { d += side * 0.016 * smoothstep(0.10, 0.45, gn(vec3f(o.x * 6.0 + c, 3.7, f32(o.z > 0.0) * 9.0))); } }
    if (d < best) { best = d; brdL_ = o; brdZ_ = h; brdI_ = 100.0 + r2.x * 0.5 + r3.z * 0.49; } }
  return best; }
// Fines between the individually supported slabs. The same skew cells
// continue through neighbouring patches and give the smaller flakes in
// the material their scale. The relief vanishes at each cell boundary.
fn talusChip(v: vec2f) -> f32 {
  let q = v + vec2f(fract(floor(v.y)*0.618),0.0);
  let k = bitcast<vec2u>(vec2i(floor(q)));
  let h = hash3(k.x,k.y);
  let a = fract(q)-0.5;
  let u = a.x+0.25*(h.y-0.5)+(h.z-0.5)*a.y;
  let t = a.y+0.22*(h.z-0.5)-(h.z-0.5)*a.x;
  let edge = min(min(0.50-max(abs(a.x),abs(a.y)),0.18+0.26*h.x-abs(u)),
    min(0.32+0.12*h.y-abs(t),0.44+0.17*h.x-abs(u)-abs(t)*0.69));
  return max(0.0,min(edge*1.1,0.045+0.20*h.x+(h.z-0.5)*u+0.09*t));
}
fn talusSkin(rows: vec4f, u: vec2f) -> f32 {
  let i = u32(u.y);
  let b = bitcast<vec2u>(vec2f(rows[i],rows[i+1u])) >> vec2u(7u*u32(u.x));
  let pair = mix(vec2f(b&vec2u(127u)),vec2f((b>>vec2u(7u))&vec2u(127u)),fract(u.x));
  return (mix(pair.x,pair.y,fract(u.y))-64.0)*0.03;
}
fn talusD(p: Prim, w: vec3f) -> f32 {
  let v = w-p.pos;
  let rim = max(abs(v.x),abs(v.z))-p.size.x;
  let u = clamp(v.xz*(1.5/p.size.x)+1.5,vec2f(0.0),vec2f(2.99999));
  let top = v.y-talusSkin(p.rot,u);
  let bottom = talusSkin(p.par,u)-v.y;
  if (top > 0.20 || rim > 0.04 || bottom > 0.0) { return max(rim,0.68*max(top,bottom)); }
  let rise = 0.39*talusChip(vec2f(2.33*w.x+0.61*w.z,2.89*w.z-0.38*w.x))
    + 0.165*talusChip(vec2f(4.51*w.x-3.57*w.z,4.31*w.z+3.25*w.x));
  return max(rim,0.68*max(top-rise,bottom));
}
fn sdPrim(p: Prim, w: vec3f) -> f32 {
  if (p.kind == 12u) { return talusD(p,w); }
  if (p.kind == 9u) { return sdBezier(p, w); }
  let l = unrot(w - p.pos, p.rot); let s = p.size;
  switch (p.kind) {
    case 0u: { if (p.par.z < 0.0) { return boardD(p, l); } return sdBox(l, s, p.round); }
    case 1u: { if (p.par.z < -9.0) { return stackD(p, w, l); } if (p.par.z < 0.0) { return heapD(p, w, l); } let u = l / s; let k0 = length(u); let k1 = length(l / (s * s));
      if (k1 < 1e-6) { return -min(s.x, min(s.y, s.z)); }
      let d = k0 * (k0 - 1.0) / k1;
      if (p.mat != 8u || p.par.y > -10.0) { return d; }
      // The runnel profile in sdf.rs. +Y is downhill, +Z faces out.
      let inlet = select(0.0, clamp(0.70 - u.y, 0.0, 1.0), p.par.y == -10.0);
      let x = u.x * (1.0 + 1.65 * inlet);
      let f = max(1.0 - x * x - u.y * u.y, 0.0);
      let front = f * f * (1.0 - inlet * 0.74);
      return max(d, (l.z - s.z * front) * 0.78); }
    case 2u: { let t = clamp((l.y + s.y) / max(2.0 * s.y, 1e-5), 0.0, 1.0); return length(vec3f(l.x, l.y + s.y - t * 2.0 * s.y, l.z)) - mix(s.x, p.par.x, t); }
    case 3u: { let r = length(l.xz); var dr = r - s.x; if (p.par.x > 0.0) { dr = abs(r - (s.x + p.par.x) * 0.5) - (s.x - p.par.x) * 0.5; } if (p.par.z > 0.0) { dr = ledge(p, w, s.y - l.y, dr); } return capEnd(dr + p.round, abs(l.y) - s.y + p.round, p.round); }
    case 4u: { let t = clamp((l.y + s.y) / (2.0 * s.y), 0.0, 1.0); let sl = (p.par.x - p.par.y) / (2.0 * s.y); return capEnd((length(l.xz) - mix(p.par.x, p.par.y, t)) / sqrt(1.0 + sl * sl) + p.round, abs(l.y) - s.y + p.round, p.round); }
    case 5u: { let a = abs(atan2(l.z, l.x)); if (a > p.par.z) { return length(vec3f(l.x, l.y, abs(l.z)) - vec3f(p.par.x * cos(p.par.z), 0.0, p.par.x * sin(p.par.z))) - p.par.y; } return length(vec2f(length(l.xz) - p.par.x, l.y)) - p.par.y; }
    case 6u: { let sp = p.par.x; let ri = p.par.y; var e = 0.0; if (l.y > sp) { let v = vec2f(l.x, l.y - sp); let r = vec2f(s.x, ri); let k0 = length(v / r); let k1 = length(v / (r * r)); if (k1 < 1e-6) { e = -min(r.x, r.y); } else { e = k0 * (k0 - 1.0) / k1; } } else { e = max(abs(l.x) - s.x, -l.y); } let z = abs(l.z) - s.z; if (e > 0.0 && z > 0.0) { return length(vec2f(e, z)); } return max(e, z); }
    case 7u: { if (p.par.z > 0.0) { return broken(p, l); } if (p.par.z < 0.0) { return melted(p, l); } var d = sdBox(l, s, 0.0); let n = u32(p.par.x); for (var i = 0u; i < n; i++) { let a = hashv(p.seed, i * 3u) * 6.2831853; let z = hashv(p.seed, i * 3u + 1u) * 2.0 - 1.0; let r = sqrt(1.0 - z * z); let nn = vec3f(r * cos(a), z, r * sin(a)); d = max(d, dot(nn, l) - dot(abs(nn), s) * (0.42 + 0.3 * hashv(p.seed, i * 3u + 2u))); } return d - p.round; }
    case 8u: { return max(sdBox(l, s, 0.0), dot(normalize(vec3f(s.y, s.x, 0.0)), l)) - p.round; }
    case 10u: { let n = p.par.x; let g = p.par.y; let r = p.par.z; let i = clamp(floor(l.z / g), 0.0, n - 1.0); var d = 1e9; for (var k = -1.0; k < 1.5; k += 1.0) { let c = clamp(i + k, 0.0, n - 1.0); let top = (c + 1.0) * r; let h = top * 0.5 + 0.3; d = min(d, sdBox(l - vec3f(0.0, top - h, (c + 0.5) * g), vec3f(s.x, h, g * 0.5 + 0.004), 0.0)); } return d - p.round; }
    case 11u: { return sdBox(l + vec3f(0.0, s.y, 0.0), s, p.round); }
    //CAST case 19u: { return sdCast(p, l); }
    default: { return 1e3; }
  }
}
// ---- stones on the bed of a stream or a floor that floods run over: whole bodies, each on its own square of one of four nets, few large and many small; a smaller one that would lie in a larger one is swallowed by it. They do not belong to one solid but to the finished ground: y is how high the place lies over it (map in field.wgsl)
// stw: the one that is nearest (its place in it, its half sizes, its number; 0: none) and where that was asked
var<private> stwL_: vec3f; var<private> stwZ_: vec3f; var<private> stwS_: u32 = 0u; var<private> stwP_: vec3f;
// how surely a flood left cobbles here (over 0: how far from the edge), as bed() in the caverns says, less finely; and which way the water went
fn strewnBed(w: vec3f) -> vec2f { let z = w.y - 9.0 * gn(vec3f(w.x / 210.0, 0.5, w.z / 210.0)); let a = gn(vec3f(w.x / 52.0, z / 45.0, w.z / 52.0) + 3.7); return vec2f(min(0.10 - a, a - mix(0.10, -0.17, smoothstep(8.0, 6.0, z))), a * 14.0); }
// how level the ground of this floor or of this bed is here (1 level, 0 upright), from its round shape alone; what is not round is taken for level
// `g`: what sdBezier found last for this very solid at this very place (digE_), or nothing. y: that share of the way straight to the surface which the solid's own measure gives (a flat one gives sideways too little)
fn levelOf(p: Prim, w: vec3f, g_: vec4f) -> vec2f { if (p.kind == 9u) { let sq = select(p.par.x, 1.0, p.par.x <= 0.0); let iv = vec3f(1.0, 1.0 / sq, 1.0); var g = vec3f(0.0); if (g_.w >= 0.0) { /* the way out of it, and what it widens along its length: some beds open like a funnel */ g = g_.xyz / max(length(g_.xyz), 1e-6); if (g_.w > 0.0 && g_.w < 1.0) { let T = (2.0 * (p.rot.xyz - p.pos) + 2.0 * (p.pos - 2.0 * p.rot.xyz + p.size) * g_.w) * iv; g += T * (p.round - p.rot.w) / max(dot(T, T), 1e-4); } } else { let c = p.size - p.pos; g = (p.pos + c * clamp(dot(w - p.pos, c) / max(dot(c, c), 1e-6), 0.0, 1.0) - w) * iv; g /= max(length(g), 1e-6); } g *= iv; let l = max(length(g), 1e-6); return vec2f(select(-g.y, g.y, p.op == 1u) / l, clamp(l * min(sq, 1.0), 0.30, 1.0)); }
  if (p.kind > 2u) { return vec2f(1.0); } let l = unrot(w - p.pos, p.rot); var g = vec3f(l.x, l.y - clamp(l.y, -p.size.y, p.size.y), l.z); if (p.kind == 1u) { g = l / (p.size * p.size); } if (p.kind == 0u) { let q = abs(l) - (p.size - p.round); let m = max(q.x, max(q.y, q.z)); g = sign(l) * max(q - min(m - 1e-4, 0.0), vec3f(0.0)); } let up = dot(g, unrot(vec3f(0.0, 1.0, 0.0), p.rot)) / max(length(g), 1e-6); return vec2f(select(up, -up, p.op == 1u), 1.0); }
// flow: 0 it hardly crept, 1 a strong stream (larger, rounder, better sorted). bed: 1 where water runs in a bed of its own
fn strewn(w: vec3f, y: f32, flow: f32, bed: f32) -> f32 {
  stwS_ = 0u; if (y > 0.55) { return y - 0.24; } /* no stone is deeper inside than this: farther down the ground itself is what counts, for each net by its own measure */ if (y < -0.18) { return 1.0; } let b = strewnBed(w); let much = clamp(max(smoothstep(-0.05, 0.06, b.x), bed) * (0.86 + 0.34 * flow), 0.0, 1.1); if (much <= 0.01) { return 1.0; } let till = bed > 0.9 && flow < 0.13;
  let q = select(0.66 + 0.34 * flow, 1.02, till); let dir = vec2f(cos(b.y), sin(b.y)); var best = 1.0;
  for (var k = 0u; k < 4u; k++) { let g = array<f32, 4>(0.50, 0.24, 0.125, 0.066)[k]; if (y - 0.50 * g * q > best || y < -0.36 * g) { continue; }
    /* no rows: every net lies turned another way, each of its rows is shifted by a chance of its own, and the rows themselves wander */ let tw = array<vec2f, 4>(vec2f(0.921, 0.389), vec2f(0.485, 0.875), vec2f(-0.259, 0.966), vec2f(0.743, -0.669))[k]; let W = vec2f(w.x * tw.x + w.z * tw.y, w.z * tw.x - w.x * tw.y); let D = vec2f(dir.x * tw.x + dir.y * tw.y, dir.y * tw.x - dir.x * tw.y);
    let n = W / g; let N = n + vec2f(0.20 * sin(n.y * 0.83 + 1.7), 0.27 * sin(n.x * 0.71 + 0.4) + 0.15 * sin(n.x * 1.57 + n.y * 0.37)); let row = floor(N.y - 0.5); best = min(best, max(0.32 * g, y - 0.50 * g));
    for (var i = 0u; i < 4u; i++) { let cz = row + f32(i >> 1u); let sh = f32(pcg3(vec3u(bitcast<u32>(i32(cz)), 77u, k)).x >> 8u) / 16777216.0; let c = vec2f(floor(N.x - sh - 0.5) + f32(i & 1u), cz); let id = pcg3(vec3u(bitcast<u32>(i32(c.x)), bitcast<u32>(i32(c.y)), 4711u + k)); let r = vec3f(id >> vec3u(8u)) / 16777216.0; let on = clamp((much * select(array<f32, 4>(0.44, 0.74, 0.88, 0.98)[k], array<f32, 4>(0.60, 1.0, 1.20, 1.28)[k], till) - r.z) / 0.14, 0.0, 1.0); if (on <= 0.0) { continue; }
      let r2 = hash3(id.x, id.y); let r3 = hash3(id.z, id.x); var h = vec3f(select(0.27, 0.21, k == 0u) + select(0.19, 0.25, k == 0u) * r2.x * r2.x, 0.0, 0.0) * g * q; h.z = h.x * (0.62 + 0.32 * r2.y); h.y = h.z * (0.40 + 0.30 * r2.z);
      /* some lie deep in the sand, some lean on the others, a few lie on top */ var up = -0.30 + 0.85 * r3.x; if (r3.x > 0.93 && k > 0u) { up = 0.85; } if (till) { up += 0.25 + 0.24 * r2.y; }
      let at = (N - c - vec2f(sh, 0.0) - 0.5 - vec2f(0.24, 0.36) * (r.xy - 0.5)) * g; var o = vec3f(at.x, y - h.y * (up - 2.1 * (1.0 - on)), at.y); if (length(o) - 1.15 * h.x > best) { continue; }
      /* they came to rest leaning on one another up the stream */ o.y -= dot(o.xz, D * (0.16 + 0.22 * r3.y) * flow + 0.30 * (r2.zy - 0.5)); let t = r3.z * 6.2831853; o = vec3f(o.x * cos(t) + o.z * sin(t), o.y, o.z * cos(t) - o.x * sin(t)); let l = o; let u = clamp(o / h, vec3f(-1.6), vec3f(1.6)); /* no two of one shape: blunt at one end, hollow or humped, a face worn flat */ o.z *= 1.0 + (r2.y - 0.4) * 0.45 * u.x; o.y += h.y * (0.13 * sin(2.6 * u.x + 40.0 * r.x) + 0.11 * sin(2.9 * u.z + 40.0 * r.y)); let v = o / h; let k0 = length(v); let k1 = length(o / (h * h)); var d = -h.y; if (k1 > 1e-4) { d = k0 * (k0 - 1.0) / k1; }
      /* broken once, and the faces not yet worn away */ for (var j = 0u; j < 2u; j++) { let a = r[j] * 40.0; let f = (dot(v, vec3f(0.80 * cos(a), 0.58 - 0.25 * f32(j), 0.80 * sin(a))) - 0.50 - 0.22 * flow - 0.25 * r3[j]) * h.y; let e = max(0.30 * h.y - abs(d - f), 0.0); d = max(d, f) + e * e * 0.8 / h.y; }
      /* under a glacier (flow just under 0.13, in a bed: till() in caverns_new.rs) nothing wore them: flat faces all round, no two stones cut alike */ if (bed > 0.9 && flow < 0.13) { let q = abs(vec4f(dot(v, vec3f(0.78, 0.35, 0.52)), dot(v, vec3f(-0.62, 0.40, 0.67)), dot(v, vec3f(0.21, 0.90, -0.38)), dot(v, vec3f(0.55, -0.42, -0.72)))) / (0.52 + 0.36 * vec4f(r2, r3.y)); d = max(d, (max(max(q.x, q.y), max(q.z, q.w)) - 1.0) * 0.62 * h.y); }
      d *= 0.74;
      if (d < best) { best = d; stwL_ = l; stwZ_ = h; stwS_ = id.x | 1u; } } }
  stwP_ = w; return best; }
fn smin(a: f32, b: f32, k: f32) -> f32 { if (k <= 0.0) { return min(a, b); } let h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
