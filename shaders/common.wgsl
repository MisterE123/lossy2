// The shared toolbox for shape detail and materials. Everything is a function of world position: no textures, no tiles, nothing that can repeat.
const PI = 3.14159265;
fn pcg3(v0: vec3u) -> vec3u { var v = v0 * 1664525u + 1013904223u; v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u); v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; return v; }
fn h33(p: vec3f) -> vec3f { return vec3f(pcg3(vec3u(vec3i(floor(p)) + vec3i(1048576))) >> vec3u(8u)) / 16777216.0; }
fn h13(p: vec3f) -> f32 { return h33(p).x; }
fn h11(x: f32) -> f32 { return h33(vec3f(x, 7.0, 3.0)).x; }
fn h12(p: vec2f) -> f32 { return h33(vec3f(p, 11.0)).x; }
fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn sat3(x: vec3f) -> vec3f { return clamp(x, vec3f(0.0), vec3f(1.0)); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
// gradient noise, about -1..1
fn gn(p: vec3f) -> f32 {
  let i = floor(p); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let a = dot(h33(i) * 2.0 - 1.0, f); let b = dot(h33(i + vec3f(1.0, 0.0, 0.0)) * 2.0 - 1.0, f - vec3f(1.0, 0.0, 0.0)); let c = dot(h33(i + vec3f(0.0, 1.0, 0.0)) * 2.0 - 1.0, f - vec3f(0.0, 1.0, 0.0)); let d = dot(h33(i + vec3f(1.0, 1.0, 0.0)) * 2.0 - 1.0, f - vec3f(1.0, 1.0, 0.0));
  let e = dot(h33(i + vec3f(0.0, 0.0, 1.0)) * 2.0 - 1.0, f - vec3f(0.0, 0.0, 1.0)); let g = dot(h33(i + vec3f(1.0, 0.0, 1.0)) * 2.0 - 1.0, f - vec3f(1.0, 0.0, 1.0)); let h = dot(h33(i + vec3f(0.0, 1.0, 1.0)) * 2.0 - 1.0, f - vec3f(0.0, 1.0, 1.0)); let k = dot(h33(i + vec3f(1.0)) * 2.0 - 1.0, f - vec3f(1.0));
  return 1.35 * mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(h, k, u.x), u.y), u.z);
}
fn rot3(p: vec3f) -> vec3f { return vec3f(0.00 * p.x + 0.80 * p.y + 0.60 * p.z, -0.80 * p.x + 0.36 * p.y - 0.48 * p.z, -0.60 * p.x - 0.48 * p.y + 0.64 * p.z); } // turned between octaves so that no axis shows
fn fbm(p0: vec3f, oct: i32) -> f32 { var p = p0; var a = 0.5; var s = 0.0; for (var i = 0; i < oct; i++) { s += a * gn(p); p = rot3(p) * 2.03 + vec3f(17.1, 3.7, 9.2); a *= 0.5; } return s; }
// sharp crests (eroded ridges, cracks between clods): 0..1
fn ridged(p0: vec3f, oct: i32) -> f32 { var p = p0; var a = 0.5; var s = 0.0; var w = 1.0; for (var i = 0; i < oct; i++) { var n = 1.0 - abs(gn(p)); n = n * n * w; w = sat(n * 1.6); s += a * n; p = rot3(p) * 2.07 + vec3f(5.3, 1.7, 8.8); a *= 0.5; } return s; }
// scattered cells: x = distance to the nearest seed, y = distance to the nearest border, z = hash of the cell
fn cells(p: vec3f) -> vec3f {
  let i = floor(p); let f = p - i; var d1 = 9.0; var g1 = vec3f(0.0); var c1 = vec3f(0.0);
  for (var z = -1; z <= 1; z++) { for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let g = vec3f(f32(x), f32(y), f32(z)); let r = g + h33(i + g) - f; let d = dot(r, r); if (d < d1) { d1 = d; g1 = r; c1 = i + g; } } } }
  var e = 9.0; for (var z = -1; z <= 1; z++) { for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let g = vec3f(f32(x), f32(y), f32(z)); let r = g + h33(i + g) - f; let q = r - g1; if (dot(q, q) > 1e-5) { e = min(e, dot(0.5 * (g1 + r), normalize(q))); } } } }
  return vec3f(sqrt(d1), e, h13(c1 + vec3f(31.0, 5.0, 2.0)));
}
fn warp(p: vec3f, f: f32, a: f32) -> vec3f { return p + a * vec3f(gn(p * f), gn(p * f + vec3f(31.7, 0.0, 0.0)), gn(p * f + vec3f(0.0, 47.3, 0.0))); }
// ---- a surface as the light finds it
struct Mat { albedo: vec3f, rough: f32, metal: f32, wet: f32, glow: vec3f, sss: f32 }
fn mat0(c: vec3f, r: f32) -> Mat { return Mat(c, r, 0.0, 0.0, vec3f(0.0), 0.0); }
// what the shape around the point is like: edge > 0 on corners that get knocked and rubbed, cav > 0 in corners that keep dirt, sky = how open it is above (0..1)
struct Ctx { edge: f32, cav: f32, sky: f32, height: f32 }
fn srgb(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); } // colours read off photographs are sRGB: pass them through this
// a film of water: darker, more saturated, glossy
fn wetten(m0: Mat, w: f32) -> Mat { var m = m0; let k = sat(w); m.albedo = mix(m.albedo, pow(max(m.albedo, vec3f(0.0)), vec3f(1.35)) * 0.72, k); m.rough = mix(m.rough, 0.07, k); m.wet = max(m.wet, k); return m; }
