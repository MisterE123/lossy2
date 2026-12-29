// ---- feet, hands and trunk of a simulated body in the water, each by itself (flow.rs, `limbs`). pads: where it is (x, z), how high it reaches (y), how wide (w, 0: none); behind that how it moves, and how low it reaches (w)
// The water at q that stands as high as `top`: how a limb there moves, and how much of the water goes with it. What lies deeper than the limb's upper end lets the water over it slip past
// Take up water only in the column occupied by the limb. A pad can
// reach across a narrow sill or window while its centre is still dry.
fn padWet(a:vec4f, low:f32, top:f32)->bool {
  if (low>=top) {return false;}
  let c=vec2i(floor(a.xz/WD));
  let b=wvBed(c);
  if (b.w<0.5 || b.x>=a.y || b.x>=top) {return false;}
  // The heave pass writes the dynamic heights. Only read its immutable bed here.
  return abs(b.y-top)<0.48 && (b.w>=0.9 || top>b.x+0.01);
}
fn padAt(q: vec2f, top: f32) -> vec4f { var o = vec4f(0.0); for (var i = 0; i < 7; i++) { let a = wu.pads[2 * i]; if (a.w <= 0.0) { break; } let w = (1.0 - smoothstep(a.w * 0.55, a.w * 1.35, distance(q, a.xz))) * exp(-max(top - a.y, 0.0) / 0.3); if (w > o.w && padWet(a,wu.pads[2*i+1].w,top)) { o = vec4f(wu.pads[2 * i + 1].xyz, w); } } return o; }
// each foot drags the water at the ground along with it, in puffs, step by step: how much it lifts there
fn padStir(q: vec2f, ground: f32) -> f32 { var o = 0.0; for (var i = 0; i < 7; i++) { let a = wu.pads[2 * i]; if (a.w <= 0.0) { break; } let v = wu.pads[2 * i + 1]; if (abs(v.w - ground) > 0.20) { continue; } let r = distance(q, a.xz); o += (1.0 - smoothstep(a.w * 0.6, a.w * 1.9, r)) * max(dot(v.xyz, v.xyz) / (HOLD * HOLD) - 1.0, 0.0); } return o * clamp(0.75 + 1.1 * gn(vec3f(q * 5.0, wu.at.z * 1.6)), 0.0, 1.8); }
