struct U { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, /* time, step, number of the step, scene */ t: vec4f, /* strands, births kept, cells along a side of the pool, side of a cell */ n: vec4f, size: vec4f, lamp: vec4f, sky: vec4f }
// One place along a line where water leaves: where, how much (m2/s for each metre of the line), which way and how fast, metres along the line, its neighbours on the line (-1: none)
struct Lip { p: vec3f, q: f32, dir: vec3f, v: f32, u: f32, ds: f32, prev: i32, next: i32 }
// Water in the air. state 0 nothing, 1 part of the sheet it left with, 2 loose. hurt: how far it has come of the way after which a sheet is in pieces
struct Parcel { p: vec3f, vol: f32, v: vec3f, state: f32, hurt: f32, born: f32, loose: f32, seed: f32 }
struct Cell { d: f32, u: f32, v: f32, g1: f32, p1: f32, p2: f32, g2: f32, silt: f32 }
const G = 9.81;
fn pcg3(p: vec3u) -> vec3u { var v = p * 1664525u + 1013904223u; v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u); v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; return v; }
fn h33(p: vec3f) -> vec3f { return vec3f(pcg3(vec3u(vec3i(floor(p)) + 1048576)) >> vec3u(8u)) / 16777216.0; }
fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn gn(p: vec3f) -> f32 { let i = floor(p); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); var c: array<f32, 8>; for (var k = 0u; k < 8u; k++) { let o = vec3f(f32(k & 1u), f32((k >> 1u) & 1u), f32(k >> 2u)); c[k] = dot(h33(i + o) * 2.0 - 1.0, f - o); } return 1.35 * mix(mix(mix(c[0], c[1], u.x), mix(c[2], c[3], u.x), u.y), mix(mix(c[4], c[5], u.x), mix(c[6], c[7], u.x), u.y), u.z); }
fn box(p: vec3f, b: vec3f, r: f32) -> f32 { let q = abs(p) - b + r; return length(max(q, vec3f(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
// a wave on its way to a beach: how high it stands (the shape is given here; what is tried out is the water that leaves it)
const BEACH = false; const STEEP = false; const CLIFF = false;
// how fast the painted-on coordinate w runs for water that leaves here: any steady pace will do
fn pace(v: f32) -> f32 { return select(v, 6.0, CLIFF); }
fn crestAt(z: f32, t: f32) -> f32 { return -9.0 + 4.4 * t + 0.55 * sin(z * 0.55 + 0.7) + 0.16 * sin(z * 1.9); }
fn crestHigh(z: f32) -> f32 { return 1.45 + 0.16 * sin(z * 0.8 + 2.0) - 0.05 * abs(z); }
fn surge(q: vec2f, t: f32) -> f32 { if (!BEACH) { return 0.0; } let x = q.x - crestAt(q.y, t); let a = select(0.62, 3.1, x < 0.0); return (crestHigh(q.y) + 0.10) * exp(-x * x / (a * a)) - 0.16 * exp(-(x - 2.6) * (x - 2.6) / 3.0) - 0.10 * step(0.0, crestHigh(q.y)); }
// a chamber with a ledge 4 m up at x < 0, a basin under it, blocks at its foot and one in the way of the fall
fn rock(p: vec3f) -> f32 {
  // CLIFF: a sea wall of rock at x = 0
  if (CLIFF) { return min((p.x + 0.12 * p.y * 0.5 + 0.35 * gn(p * 0.7) + 0.10 * gn(p * 2.3) + 0.03 * gn(p * 7.0)) * 0.7, p.y + 2.5); }
  if (BEACH) { return (p.y + 1.7 - 0.13 * max(p.x - 1.0, 0.0) - 0.05 * gn(p * 0.6) - 0.004 * gn(p * vec3f(3.0, 3.0, 11.0))) * 0.95; }
  let lay = 0.10 * gn(vec3f(p.x * 0.35, p.y * 2.1, p.z * 0.35)) + 0.13 * gn(p * 0.8);
  let cave = 9.0 - length((p - vec3f(2.0, 2.5, 0.0)) * vec3f(1.0, 1.25, 1.0));
  let ledge = box(p - vec3f(-6.0, 0.0, 0.0), vec3f(6.0 - 0.10 * smoothstep(3.9, 2.0, p.y), 4.0, 12.0), 0.12);
  // STEEP: no free fall, a broken slope of some 55 degrees down to the pool
  let stair = 0.32 * abs(fract(p.y * 0.8 + 0.25 * gn(vec3f(p.z * 0.9, p.y * 0.3, 2.0))) - 0.5); let slope = (p.x * 0.80 + (p.y - 4.0) * 0.60 - 0.05 + stair - 0.22 * gn(p * vec3f(0.9, 0.9, 1.3))) * 0.8;
  let basin = p.y + 1.15 - 1.5 * smoothstep(2.6, 5.4, length((p.xz - vec2f(2.4, 0.0)) * vec2f(1.0, 0.8)));
  var d = min(min(cave * 0.8, ledge), basin * 0.75); if (STEEP) { d = min(d, max(slope, p.y - 4.0 - 0.05 * p.x)); }
  if (!STEEP) { d = min(d, box(p - vec3f(0.35, 1.1, 1.75), vec3f(0.55, 0.22, 0.5), 0.12)); }
  d = min(d, length((p - vec3f(3.9, -0.35, -1.6)) * vec3f(1.0, 1.3, 1.0)) - 0.62);
  d = min(d, length((p - vec3f(1.2, -0.5, -2.7)) * vec3f(0.8, 1.2, 1.0)) - 0.7);
  if (d < 0.6) { d -= lay * smoothstep(-0.02, 0.25, abs(p.y - 4.0) + 0.6 * step(0.3, -p.x)) + 0.028 * gn(p * 3.1) + 0.010 * gn(p * 9.0); }
  return d; }
