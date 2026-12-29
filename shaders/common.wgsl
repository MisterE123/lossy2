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
// gradient noise, about -1..1. Kept as light as it can be: it is copied into every surface hundreds of times
fn gcorner(h0: u32, f: vec3f) -> f32 { var h = h0; h = (h ^ (h >> 15u)) * 0x2c1b3c6du; h = h ^ (h >> 13u); return dot(vec3f(vec3u(h, h >> 10u, h >> 20u) & vec3u(1023u)) * (2.0 / 1023.0) - 1.0, f); }
fn gn(p: vec3f) -> f32 {
  let i = floor(p); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let a = bitcast<vec3u>(vec3i(i)) * vec3u(0x27d4eb2du, 0x165667b1u, 0x9e3779b1u); let b = a + vec3u(0x27d4eb2du, 0x165667b1u, 0x9e3779b1u);
  let yz00 = a.y ^ a.z; let yz10 = b.y ^ a.z; let yz01 = a.y ^ b.z; let yz11 = b.y ^ b.z; let g = f - 1.0;
  let x0 = vec4f(gcorner(a.x ^ yz00, f), gcorner(a.x ^ yz10, vec3f(f.x, g.y, f.z)), gcorner(a.x ^ yz01, vec3f(f.x, f.y, g.z)), gcorner(a.x ^ yz11, vec3f(f.x, g.y, g.z)));
  let x1 = vec4f(gcorner(b.x ^ yz00, vec3f(g.x, f.y, f.z)), gcorner(b.x ^ yz10, vec3f(g.x, g.y, f.z)), gcorner(b.x ^ yz01, vec3f(g.x, f.y, g.z)), gcorner(b.x ^ yz11, g));
  let y = mix(x0, x1, u.x); return 1.35 * mix(mix(y.x, y.y, u.y), mix(y.z, y.w, u.y), u.z);
}
fn rot3(p: vec3f) -> vec3f { return vec3f(0.00 * p.x + 0.80 * p.y + 0.60 * p.z, -0.80 * p.x + 0.36 * p.y - 0.48 * p.z, -0.60 * p.x - 0.48 * p.y + 0.64 * p.z); } // turned between octaves so that no axis shows
fn fbm(p0: vec3f, oct: i32) -> f32 { var p = p0; var a = 0.5; var s = 0.0; for (var i = 0; i < oct; i++) { s += a * gn(p); p = rot3(p) * 2.03 + vec3f(17.1, 3.7, 9.2); a *= 0.5; } return s; }
// sharp crests (eroded ridges, cracks between clods): 0..1
fn ridged(p0: vec3f, oct: i32) -> f32 { var p = p0; var a = 0.5; var s = 0.0; var w = 1.0; for (var i = 0; i < oct; i++) { var n = 1.0 - abs(gn(p)); n = n * n * w; w = sat(n * 1.6); s += a * n; p = rot3(p) * 2.07 + vec3f(5.3, 1.7, 8.8); a *= 0.5; } return s; }
// scattered cells: x = distance to the nearest seed, y = distance to the nearest border, z = hash of the cell
fn cp(i: vec3f) -> vec3f { let a = bitcast<vec3u>(vec3i(i)) * vec3u(0x27d4eb2du, 0x165667b1u, 0x9e3779b1u); var h = a.x ^ a.y ^ a.z ^ 0x5bd1e995u; h = (h ^ (h >> 15u)) * 0x2c1b3c6du; h = (h ^ (h >> 12u)) * 0x297a2d39u; h = h ^ (h >> 15u); return vec3f(vec3u(h, h >> 10u, h >> 20u) & vec3u(1023u)) / 1023.0; }
fn cells(p: vec3f) -> vec3f {
  let i = floor(p); let f = p - i; var d1 = 9.0; var g1 = vec3f(0.0); var c1 = vec3f(0.0); var e = 9.0;
  for (var k = 0; k < 54; k++) { let q = k % 27; let g = vec3f(f32(q % 3), f32((q / 3) % 3), f32(q / 9)) - 1.0; let r = g + cp(i + g) - f; if (k < 27) { let d = dot(r, r); if (d < d1) { d1 = d; g1 = r; c1 = i + g; } } else { let w = r - g1; let l = dot(w, w); if (l > 1e-5) { e = min(e, dot(0.5 * (g1 + r), w / sqrt(l))); } } }
  return vec3f(sqrt(d1), e, cp(c1 + vec3f(31.0, 5.0, 2.0)).x);
}
fn warp(p: vec3f, f: f32, a: f32) -> vec3f { return p + a * vec3f(gn(p * f), gn(p * f + vec3f(31.7, 0.0, 0.0)), gn(p * f + vec3f(0.0, 47.3, 0.0))); }
// ---- things that are not solid. count = how many splats one of them has; size, color, par, seed: the scene's own
struct Alive { pos: vec3f, kind: u32, size: vec3f, count: u32, color: vec3f, seed: u32, par: vec4f }
// one soft splat: centre, two half axes (b = 0: a round one facing the eye, radius |a|), its own light, what it throws back of the torch and of `sky` (light falling on it), density, cover (0 only adds light, 1 hides what is behind), lift: how far (m) it may lie behind the surface in front of it and still be seen: for what clings to rock, whose fine relief is not known here
struct Soft { p: vec3f, a: vec3f, b: vec3f, glow: vec3f, body: vec3f, sky: vec3f, alpha: f32, cover: f32, lift: f32 }
// one leaf or blade: centre, half width, half length, normal, colour, gloss, how much light comes through it, how open to the sky it is (0..1)
struct Leaf { p: vec3f, a: vec3f, b: vec3f, n: vec3f, alb: vec3f, rough: f32, thru: f32, open: f32, shape: u32 }
struct Pane { c: vec4f, x: vec4f, y: vec4f, tint: vec4f }
// ---- a surface as the light finds it
struct Mat { albedo: vec3f, rough: f32, metal: f32, wet: f32, glow: vec3f, sss: f32 }
fn mat0(c: vec3f, r: f32) -> Mat { return Mat(c, r, 0.0, 0.0, vec3f(0.0), 0.0); }
// what the shape around the point is like: edge > 0 on corners that get knocked and rubbed, cav > 0 in corners that keep dirt, sky = how open it is above (0..1)
struct Ctx { edge: f32, cav: f32, sky: f32, height: f32 }
fn srgb(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); } // colours read off photographs are sRGB: pass them through this
// a film of water: darker, more saturated, glossy
fn wetten(m0: Mat, w: f32) -> Mat { var m = m0; let k = sat(w); m.albedo = mix(m.albedo, pow(max(m.albedo, vec3f(0.0)), vec3f(1.35)) * 0.72, k); m.rough = mix(m.rough, 0.07, k); m.wet = max(m.wet, k); return m; }
var<private> EYE: vec3f; // where the eye stands: known in the light pass only, elsewhere 0
// ---- how mud breaks as it dries: first into plates an arm wide, each of these then for itself into smaller ones. Every crack has its own width, swells and closes along its way, and shuts towards the damp
struct Plate { e: f32, h: f32, g: vec2f, id: f32 } // to the rim of the plate (m), half the width of the crack there, the way to the middle, the number of the plate
// a crack is a + b r wide, r being its own number; below nothing it is shut
fn mudSeed(i: vec2f, l: f32) -> vec3f { let h = cp(vec3f(i, 401.0 + l)); return vec3f(0.5 + 0.86 * (h.xy - 0.5), h.z); }
// one round over the nine seeds near the place; three plates at most meet in a corner, so the three nearest say all there is to know about the cracks
fn mudPlate(q: vec2f, s: f32, l: f32, a: f32, b: f32) -> Plate { let u = q / s; let i = floor(u); let f = u - i; var m = vec4f(9.0); var n = m; var o = m;
  for (var k = 0; k < 9; k++) { let g = vec2f(f32(k % 3), f32(k / 3)) - 1.0; let h = mudSeed(i + g, l); let c = g + h.xy - f; let v = vec4f(c, h.z, dot(c, c)); if (v.w < m.w) { o = n; n = m; m = v; } else if (v.w < n.w) { o = n; n = v; } else if (v.w < o.w) { o = v; } }
  let y = n.xy - m.xy; let z = o.xy - m.xy; let w = (a + b * fract((vec2f(n.z, o.z) + m.z) * 7.31)) / s; let x = vec2f(0.5 * (n.w - m.w) * inverseSqrt(dot(y, y)), 0.5 * (o.w - m.w) * inverseSqrt(dot(z, z))) - w;
  /* corners are worn round */ let t = sat(0.5 + 10.0 * (x.y - x.x)); let e = mix(x.y, x.x, t) - 0.025 * t * (1.0 - t); return Plate(e * s, select(w.y, w.x, x.x < x.y) * s, m.xy * s, m.z); }
// how much of a spot f wide lies in a crack: never more than there is, however wide the spot
fn mudGap(c: Plate, f: f32) -> f32 { let h = max(c.h, 0.0); let x = c.e + c.h; return sat(0.5 - (x - h) / f) - sat(0.5 - (x + h) / f); }
struct Broken { t: f32, dark: f32, a: Plate, b: Plate } // how much higher or lower than the damp mud (m), how much of the spot is crack
// dry: 0 damp, 1 dried through; along: how the cracks swell and close, about 1; j: a fine noise that crumbles their rims; foot: how wide a spot is asked for (m)
fn mudBreak(q: vec2f, dry: f32, along: f32, j: f32, foot: f32) -> Broken {
  let open = smoothstep(0.05, 0.90, dry) * along; var A = Plate(9.0, -1.0, vec2f(0.0), 0.5); var B = A; var ow = 0.0;
  for (var l = 0; l < 2; l++) { let big = l == 0; let P = mudPlate(q + vec2f(ow, -0.7 * ow), select(0.150, 0.42, big), f32(l), select(mix(-0.012, -0.0010, smoothstep(0.1, 0.9, dry)), -0.004 + 0.0062 * open, big), select(0.0058 * along, 0.0105 * open, big)); if (big) { A = P; ow = floor(P.id * 61.0) * 1.37; } else { B = P; } }
  A.e += 0.0110 * j; B.e += 0.0075 * j;
  let F = max(foot, 0.0065); let gap = max(0.024 * smoothstep(0.02, 0.45, dry) * mudGap(A, F), (0.007 + 0.012 * B.id) * smoothstep(0.1, 0.8, dry) * mudGap(B, F));
  // plates lie each a little otherwise, their rims are crumbled and worn round
  let wa = sat(1.0 - A.e / 0.022); let wb = sat(1.0 - B.e / 0.015); let worn = 0.0035 * dry * (wa * wa * step(0.0, A.h) + 0.6 * wb * wb * step(0.0, B.h)); let ta = fract(A.id * vec2f(7.0, 13.0)) - 0.5; let tb = fract(B.id * vec2f(7.0, 13.0)) - 0.5;
  let f = max(foot, 0.002); return Broken(dry * (0.004 * (A.id - 0.5) + 0.005 * (B.id - 0.5) + 0.05 * dot(A.g, ta) + 0.09 * dot(B.g, tb)) - worn - gap, max(mudGap(A, f) * smoothstep(0.02, 0.3, dry), 0.85 * mudGap(B, f) * smoothstep(0.1, 0.5, dry)), A, B); }
// The net is long, and the driver copies it to every place that asks: one copy more cost a third of the light pass, even where no mud lies. So there is one asker only, in the scene's own scene_micro. Who wants the net writes his question down before that; the answer is netK_. netOnly_: nothing but the net is wanted (mud that lies on the ground, cover.wgsl)
var<private> netOn_: bool = false; var<private> netOnly_: bool = false; var<private> netQ_: vec2f; var<private> netD_: vec3f; var<private> netK_: Broken;
fn netAsk(q: vec2f, dry: f32, along: f32, j: f32) { netOn_ = true; netQ_ = q; netD_ = vec3f(dry, along, j); }

// Optional mineral colour shared with the simple solids of the same seep.
fn mineralWater(tag: f32) -> vec4f {
  let k = u32(tag);
  let rgb = vec3f(vec3u(k, k >> 6u, k >> 12u) & vec3u(63u)) / 63.0;
  return vec4f(rgb * rgb, f32((k >> 18u) & 7u) / 7.0);
}
