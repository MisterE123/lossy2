// Shared by the eye and netcast. waves.rs sends metre samples after
// the receiver and shadow planes. Only the flow module writes wcs.
const SEA_PATCH = 12u*384u*384u;
fn seaWord(i:u32) -> f32 { return bitcast<f32>(wcs[SEA_PATCH+i]); }
fn basinHere() -> bool {
  var yes=false;
  //CAST yes = fld.cnt.z>0u && seaHere();
  return yes;
}
fn seaWind() -> f32 { return sqrt(seaWord(2u)/0.64); }
fn seaSample(x:vec2f, channel:u32) -> f32 {
  let p=clamp(x-vec2f(seaWord(0u),seaWord(1u)),vec2f(0.),vec2f(190.999));
  let c=vec2u(p);
  let i=4u+channel+2u*(c.x+192u*c.y);
  let f=fract(p);
  return mix(mix(seaWord(i),seaWord(i+2u),f.x),mix(seaWord(i+384u),seaWord(i+386u),f.x),f.y);
}
fn seaHeight(x:vec2f) -> f32 {return seaSample(x,0u);}
fn basinSwell(x:vec2f) -> vec4f {
  let y=seaHeight(x);
  let e=vec2f(0.5,0.);
  let g=vec2f(seaHeight(x+e)-seaHeight(x-e),seaHeight(x+e.yx)-seaHeight(x-e.yx));
  return vec4f(y,g,y/max(seaWord(2u),0.035));
}
var<private> seaV_: f32;
// Interference of freely travelling short waves. Integrate the unresolved
// slope power, including the long footprint along a grazing sight line.
fn windSea(x: vec2f, t: f32, d: vec3f, px: f32, slope: vec2f, amp: f32) -> vec2f {
  let wind = vec2f(0.933, 0.36);
  let bend = 0.067 * vec2f(gn(vec3f(x * 1.35, 2.1)), gn(vec3f(x * 1.35, 8.3)));
  let gust = gn(vec3f((x - wind * t * 0.86) * 0.154, t * 0.047));
  let front = smoothstep(-0.055, 0.10, -dot(slope, wind));
  let strength = min(1.32,amp/0.64) * clamp(0.81 + 0.86 * gust + 0.62 * front, 0.32, 1.85);
  var g = vec2f(0.0);
  var k = 2.3;
  var a = 0.078;
  seaV_ = 0.0;
  for (var i = 0; i < 24; i++) {
    if (k*px>=3.14) {
      // No direction resolves this wavelength. Sum the remaining slope
      // variance as a geometric series, including the bound harmonics.
      seaV_+=0.265625*a*a*(1.-pow(0.9216,f32(24-i)))/0.0784;
      break;
    }
    let j = f32(i);
    let angle = 0.37 + (1.85 + j * 0.047) * sin(j * 2.4 + 0.3);
    let dir = vec2f(cos(angle), sin(angle));
    let view = dot(dir, d.xz) / max(abs(d.y), 0.04);
    let keep = 1.0 - smoothstep(1.15, 3.14, k * px * sqrt(1.0 + view * view));
    let omega = sqrt(k * (9.81 + 0.000074 * k * k));
    let phase = dot(x + bend, dir) * k - omega * t + j * 4.79;
    let harmonic = 1.0 - smoothstep(0.6, 1.56, k * px * sqrt(1.0 + view * view));
    g += dir * (a * (keep * cos(phase) + 0.25 * harmonic * sin(2.0 * phase)));
    seaV_ += 0.25 * a * a * (1.0 - keep * keep + 0.0625 * (1.0 - harmonic * harmonic));
    k *= 1.249;
    a *= 0.960;
  }
  // Short, crossing wave packets. Keep the cross-view grain even where
  // a whole train runs through the length of a grazing pixel.
  let along = d.xz / max(length(d.xz), 0.0001);
  let chop = x + 0.32 * bend - wind * (0.43 * t);
  let packet = vec2f(gn(vec3f(chop * 11.0, t * 1.9)), gn(vec3f(chop.yx * 19.0, t * 2.3 + 8.0)));
  let pixelBand = vec2f(11.0, 19.0) * px;
  let transverse = vec2f(1.0) - smoothstep(vec2f(0.28), vec2f(0.95), pixelBand);
  let longitudinal = vec2f(1.0) - smoothstep(vec2f(0.27), vec2f(1.05), pixelBand / max(abs(d.y), 0.05));
  let scales = vec2f(0.19, 0.14);
  let ripple = packet * scales;
  g += ripple * transverse + along * dot(along, ripple * (longitudinal - transverse));
  seaV_ += 0.035 * dot(scales * scales, vec2f(2.0) - transverse * transverse - longitudinal * longitudinal);
  seaV_ *= strength * strength;
  return g * strength;
}

// The bright patch in the fog lies in the bright quarter of seaAir.
// Its angular radius determines the penumbra, projected footprint
// after refraction, and the minimum width of a reflected highlight.
const SKY_RADIUS = 0.043;
const SKY_DIR = vec3f(0.162,0.979832,0.117);
const SKY_UNDER = vec3f(0.1215,0.988706,0.08775);
const DAY_H = vec4f(0.95,2.35,4.25,6.8);
const DAY_FIRST = 7;
const SHADE_BASE = 11u*384u*384u;
fn dayScale(i:i32) -> f32 {
  return max(1.,round(DAY_H[i]*(0.75*SKY_RADIUS)/wu.net.z));
}
// Coarser receivers have the same world-locked origin when the eye moves.
fn dayPoint(q:vec2f, scale:f32) -> vec2f {
  let centre = wu.net.xy+vec2f(192.*wu.net.z);
  let anchor = floor(centre/(wu.net.z*scale))*wu.net.z*scale;
  return centre+(q-anchor)/scale;
}
fn seaSlope(x:vec2f,t:f32,d:vec3f,foot:f32,sea:vec4f,w:Wave) -> vec2f {
  var g = sea.yz + windSea(x,t,d,foot,sea.yz,seaSample(x,1u)*0.64*seaWind());
  if (w.ok && abs(w.rest+ w.e-waters[0].level)<0.6) {
    g += w.g+ringed(x,w.rest,w.deep,2.*foot);
  }
  return g;
}
