@group(0) @binding(0) var hdr: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> ex: array<f32, 4>;
struct Film { info: vec4f, brightness: vec4f }
@group(0) @binding(2) var<uniform> fu: Film; // time, dt, fixed exposure (>0), srgb target (1) + open air by day (2), and in the fraction (0 to 0.4) how much of the day over the sea there is where one stands in its caves
// how bright the brightest sixtieth of a picture taken in the dark may be
const SPOT = 1.5;
fn day() -> bool { return fu.info.w > 1.5; }
@group(0) @binding(3) var glare: texture_2d<f32>;
@group(0) @binding(4) var smp: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
fn curve(a: vec3f) -> vec3f { let t = clamp((log2(max(a, vec3f(1e-10))) + 12.47393) / 16.5, vec3f(0.0), vec3f(1.0)); let t2 = t * t; let t4 = t2 * t2; return 15.5 * t4 * t2 - 40.14 * t4 * t + 31.96 * t4 - 6.868 * t2 * t + 0.4298 * t2 + 0.1191 * t - 0.00232; }
fn filmc(x: vec3f) -> vec3f { let m = mat3x3f(vec3f(0.8424, 0.0423, 0.0424), vec3f(0.0784, 0.8784, 0.0784), vec3f(0.0792, 0.0793, 0.8791)); let mi = mat3x3f(vec3f(1.1969, -0.0529, -0.0530), vec3f(-0.0980, 1.1519, -0.0980), vec3f(-0.0990, -0.0990, 1.1511)); let o = pow(max(mi * curve(m * x), vec3f(0.0)), vec3f(select(1.15, 1.42, day()))); let l = lum(o); return max(l + (o - l) * select(1.12, 1.30, day()), vec3f(0.0)); }
@compute @workgroup_size(1) fn meter() { // the eye settles on the lit part of the picture
  let sz = vec2f(textureDimensions(hdr)); var hist: array<u32, 72>; for (var y = 0; y < 48; y++) { for (var x = 0; x < 80; x++) { let c = textureLoad(hdr, vec2i((vec2f(f32(x), f32(y)) + 0.5) / vec2f(80.0, 48.0) * sz), 0).rgb; hist[u32(clamp((log2(lum(c) + 1e-6) + 16.0) * 3.0, 0.0, 71.0))] += 1u; } }
  var n = 0u; var b = 71; for (; b > 0; b--) { n += hist[b]; if (n > 307u) { break; } } // the brightness that a twelfth of the picture exceeds, as in the reference pictures
  var e = select(mix(0.42, 0.85, fract(fu.info.w) * 2.5), 0.95, day()) / max(exp2((f32(b) + 0.5) / 3.0 - 16.0), 2e-3); /* a lamp's spot on ice close by is far brighter than all the rest: it may be white, but not burnt out over its whole breadth */ if (!day()) { n = 0u; b = 71; for (; b > 0; b--) { n += hist[b]; if (n > 58u) { break; } } e = min(e, SPOT / max(exp2((f32(b) + 0.5) / 3.0 - 16.0), 2e-3)); } e = clamp(e, 0.05, 40.0); if (fu.info.z > 0.0) { e = fu.info.z; } if ((bitcast<u32>(ex[0]) & 0x7f800000u) == 0x7f800000u || !(ex[0] > 0.0)) { ex[1] = 0.0; } if (ex[1] < 0.5) { ex[0] = e; ex[1] = 1.0; } else { let k = 1.0 - exp(-fu.info.y * select(0.9, 2.6, e < ex[0])); ex[0] = exp2(mix(log2(ex[0]), log2(e), k)); }
}
@fragment fn blurx(@builtin(position) p: vec4f) -> @location(0) vec4f { let sz = vec2f(textureDimensions(hdr)); var s = vec3f(0.0); var w = 0.0; for (var i = -9; i <= 9; i++) { let k = exp(-f32(i * i) / 32.0); let c = textureLoad(hdr, clamp(vec2i((p.xy + vec2f(f32(i), 0.0)) * 4.0), vec2i(0), vec2i(sz) - 1), 0).rgb; s += min(c, vec3f(40.0 / ex[0])) * k; w += k; } return vec4f(s / w, 1.0); }
@fragment fn blury(@builtin(position) p: vec4f) -> @location(0) vec4f { let sz = vec2i(textureDimensions(hdr)); var s = vec3f(0.0); var w = 0.0; for (var i = -9; i <= 9; i++) { let k = exp(-f32(i * i) / 32.0); s += textureLoad(hdr, clamp(vec2i(p.xy) + vec2i(0, i), vec2i(0), sz - 1), 0).rgb * k; w += k; } return vec4f(s / w, 1.0); }
@fragment fn develop(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let sz = vec2f(textureDimensions(hdr)); let uv = p.xy / sz; var c = textureLoad(hdr, vec2i(p.xy), 0).rgb; c = c * 0.93 + textureSampleLevel(glare, smp, uv, 0.0).rgb * 0.07; let q = (uv - 0.5) * vec2f(sz.x / sz.y, 1.0); c *= 1.0 - 0.32 * dot(q, q);
  var o = filmc(c * ex[0] * fu.brightness.x);
  // In the dark, dither the last bit without making still rock crawl.
  let seed = select(0.0, fract(fu.info.x * 7.13) * 997.0, day());
  let g = h33(vec3f(p.xy, seed));
  let l = lum(o);
  let grain = select(1.0 / 255.0, 0.022 * (0.35 + sqrt(l)) * (1.0 - l * 0.6), day());
  o += (g.x + g.y - 1.0) * grain;
  o = max(o, vec3f(0.0)); let to = floor(fu.info.w); if (to == 1.0 || to == 3.0) { o = pow(o, vec3f(2.2)); } return vec4f(o, 1.0);
}
