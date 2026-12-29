// SI units except for integer microlitres and drop diameter in mm.
// Neighbours left/right, wet destination, edge supply are bits 0..3.
struct Lip {
  p: vec3f, flux: f32, v: vec3f, ds: f32, end: vec3f, fromSheet: i32,
  intake: vec3f, reach: f32,
  u: f32, seed: u32, links: u32, stride: u32
}
struct Parcel {
  p: vec3f, ul: i32, v: vec3f, state: i32,
  hurt: f32, born: u32, age: f32, diameter: f32
}
const ROWS = 256u;
const FREE = 1;
const SLIDE = -1;
const TORN_DROP = 2;
const SPLASH = 3;
fn laneWidth(l: Lip) -> f32 { return l.ds * select(0.5, 1.0, (l.links & 3u) == 3u); }
// The history wraps at 32768 ticks. Carry the air fraction above
// the birth tick, leaving sheet connectivity and the drop seed intact.
fn birthOf(p: Parcel) -> u32 { return p.born & 65535u; }
fn gasRatio(p: Parcel) -> f32 { return f32(p.born>>16u)/65535.0; }
