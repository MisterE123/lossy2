// The Caverns. The numbers of the materials are those in src/scenes/caverns.rs; table() and scene_macro() are mirrored there: change both or neither.
// Written by tools/caverns_gen.py from caverns.src.wgsl: all noise goes through one call in a loop over the tables below, so the program stays small.
//TABLES//
fn table(p: vec3f) -> f32 { return 9.0 * gn(vec3f(p.x / 210.0, 0.5, p.z / 210.0)); }
fn isRock(m: u32) -> bool { return m == 1u || m == 9u || m == 10u || m == 15u || m == 16u || m == 22u; }
fn scene_macro(p: vec3f, h: Hit) -> f32 {
  // a fallen block: never a true plane on it
  let bk = h.mat == 5u && h.tag.x < 0.5; if (!isRock(h.mat) && !bk) { return 0.0; } let bs = min(min(h.dim.x, min(h.dim.y, h.dim.z)) * 0.22, 0.075);
  var q = p.y + 0.07 * p.x - 0.045 * p.z; var d = 0.0; var o = p * 0.62; var a = 0.10;
  for (var i = select(0, 6, bk); i < 8; i++) { var w = o; if (bk) { w = (p + f32(h.seed % 61u)) * select(6.1, 2.7, i == 6); } else if (i == 0) { w = p * 0.17; } else if (i == 1) { w = vec3f(p.x * 0.16, q * 1.9, p.z * 0.16 + 7.0); } else if (i == 2) { w = vec3f(p.x * 0.5, q * 5.1, p.z * 0.5); } else if (i == 6) { w = rot3(p) * 2.9; } else if (i == 7) { w = p * 6.3; } else { o = rot3(o) * 2.03 + vec3f(17.1, 3.7, 9.2); }
    let v = gn(w); if (bk) { d += v * bs * select(0.2, 0.5, i == 6); } else if (i == 0) { q += 0.35 * v; } else if (i < 3) { let b = clamp(v * select(2.5, 2.2, i == 1), -1.0, 1.0); d += select(0.018, 0.10, i == 1) * b * (1.5 - 0.5 * b * b); } else if (i > 5) { d += v * select(0.022, 0.045, i == 6); } else { d += a * v; a *= 0.5; } }
  return d;
}
var<private> B: array<f32, 24>; // the layers of the last bank
var<private> Q: f32;
fn bank(t: vec4f, i: u32, p: vec3f, l: vec3f, o: f32) { let k = u32(floor(t.w * 0.01)); let f = t.w - f32(k) * 100.0; var w = p; if (k == 1u) { w = rot3(p); } else if (k == 2u) { w.y = Q; } else if (k == 3u) { w = l + o; } else if (k == 4u || k == 5u) { w = p + o; } let v = gn(w * t.xyz + f); B[i] = v; if (i == 0u) { Q = p.y + 0.07 * p.x - 0.045 * p.z + 0.35 * v; } }
// joints are planes, because that is what they are. x = distance to the nearest one, y = its strength here. warp comes from the bank
fn joint(p: vec3f, w1: f32, w2: f32, w3: f32, on: f32) -> vec2f {
  var best = vec2f(9.0, 0.0); let w = p + 0.06 * vec3f(w1, 0.0, w2) + 0.007 * w3;
  for (var k = 0; k < 2; k++) { let t = 0.75 + f32(k) * 1.31 ; let n = normalize(vec3f(cos(t), 0.10 - 0.22 * f32(k), sin(t))); let g = 1.9 + 0.9 * f32(k); let s = dot(w, n) / g; let i = floor(s); for (var j = -1.0; j < 1.5; j += 1.0) { let c = i + j; let r = h33(vec3f(c, f32(k), 5.0)); let d = abs(s - c - r.x) * g; let u = smoothstep(0.0, 0.3, on * select(1.0, -1.0, r.z > 0.5) + 0.05) * r.y; if (d < best.x && u > 0.04) { best = vec2f(d, u); } } }
  return best;
}
fn tone(x: f32) -> f32 { return h33(vec3f(floor(x * 971.0), 7.0, 3.0)).x; }
fn skinR(p: vec3f, h: Hit) -> f32 { let r = length(h.lp / h.dim); return r; }
fn skinK(p: vec3f, h: Hit, a: f32, b: f32) -> f32 { return smoothstep(1.0, 0.72, length(h.lp / h.dim)) * sat(h.tag.x * smoothstep(1.0, 0.45, length(h.lp / h.dim) + 0.34 * a + 0.16 * b) * 1.3); }
// a boot sole in its own frame: x = how surely inside the print, y = the rim it pushed up
fn boot(h: Hit) -> vec2f { let z = h.lp.z; let w = 0.043 + 0.010 * smoothstep(-0.02, 0.07, z) - 0.006 * smoothstep(-0.04, -0.02, z) * smoothstep(0.02, 0.0, z); let k = vec2f(h.lp.x - 0.012 * h.tag.y * smoothstep(-0.05, 0.12, z), max(abs(z + 0.0) - 0.095, 0.0)); let d = length(vec2f(k.x, k.y)) - w; return vec2f(smoothstep(0.004, -0.004, d), smoothstep(0.0, 0.006, d) * smoothstep(0.03, 0.008, d)); }
fn microOf(m: u32, p: vec3f, n: vec3f, h: Hit) -> f32 {
  let id = f32(h.seed % 977u); let r = MIC_I[m]; let o = select(0.0, id * 0.37, m == 6u || m == 5u || m == 14u); for (var i = 0u; i < r.y; i++) { bank(MIC_T[r.x + i], i, p, h.lp, o); }
  // two looks at scattered cells, each wherever this material needs it
  var c0 = p; var c1 = p; var nc = 0; let w = vec3f(B[2], B[3], B[2] - B[3]);
  let ph = smoothstep(-0.05, 0.20, B[1]);
  switch (m) {
    case 1u: { nc = 2; let q = vec3f(B[14], B[13], B[4]); if (ph > 0.5) { c0 = (p + 0.035 * q) / select(0.11, 0.17, B[2] > 0.0); c1 = (p + 0.012 * q) / 0.052; } else { c0 = (p + 0.03 * q) * vec3f(4.0, 7.5, 4.0); c1 = (p + 0.02 * q) * vec3f(13.0, 19.0, 13.0); } }
    case 8u: { nc = 1; c0 = (p + 0.02 * vec3f(B[1], 0.0, B[4])) * vec3f(24.0, 4.0, 24.0); }
    case 2u: { nc = 2; c0 = (p + 0.05 * vec3f(B[7], 0.0, B[1])) * vec3f(8.0, 0.8, 8.0); c1 = (p + 0.03 * vec3f(B[7], B[2], B[1]) + 0.012 * vec3f(B[4], 0.0, B[3])) * vec3f(17.0, 9.0, 14.0); }
    case 3u: { nc = 2; let q = 0.04 * w; c0 = (p + q) / select(0.12, 0.19, B[0] > 0.05); c1 = (p + q * 0.3 + 4.0) / 0.034; }
    case 20u: { nc = 2; let q = 0.04 * vec3f(B[1], B[2], B[1] - B[2]); c0 = (p + q) / 0.16; c1 = (p + 0.3 * q + 7.0) / 0.05; }
    case 5u: { nc = 1; c0 = (h.lp + id * 0.37 + 0.07 * vec3f(B[0], B[5], B[1])) * vec3f(5.0, 8.0, 6.5); }
    default: {}
  }
  var c = array<vec3f, 2>(vec3f(0.5, 0.5, 0.5), vec3f(0.5, 0.5, 0.5)); for (var k = 0; k < nc; k++) { c[k] = cells(select(c1, c0, k == 0)); }
  switch (m) {
    case 1u: { var d = 0.0056 * B[3] + 0.0034 * B[4] + 0.0022 * B[5] + 0.0014 * B[6] + 0.0009 * B[7] + 0.0006 * B[8]; let e = abs(ph - 0.5) * 2.0;
      if (ph > 0.5) { d += e * (0.021 * (min(c[0].x * c[0].x, 0.75) - 0.3) + 0.0045 * (min(c[1].x * c[1].x, 0.75) - 0.3)); } else { d += e * (0.022 * (c[0].z - 0.5) * smoothstep(0.0, 0.16, c[0].y) * smoothstep(-0.3, 0.25, B[2] + B[14]) + 0.0060 * (c[1].z - 0.5) * smoothstep(0.0, 0.18, c[1].y)) - 0.009 * (1.0 - ph) * smoothstep(0.32, 0.62, B[9]); }
      d += 0.0038 * clamp(B[10] * 2.5, -1.0, 1.0) * (1.0 - 0.6 * ph); let j = joint(p, B[11], B[12], B[13], B[15]); return d - 0.020 * j.y * smoothstep(0.004 + 0.012 * j.y, 0.0, j.x) - 0.003 * j.y * smoothstep(0.03, 0.0, j.x); }
    case 8u: { let slope = smoothstep(0.985, 0.90, n.y); let v = p.y * 52.0 + 0.9 * B[0] + 0.6 * B[1]; let s = fract(v); let ter = smoothstep(0.0, 0.75, s) * smoothstep(1.0, 0.86, s); let on = slope * smoothstep(-0.05, 0.35, B[2] + 0.4 * B[1]); return 0.0020 * ter * on + (1.0 - slope) * 0.0036 * smoothstep(0.14, 0.02, c[0].y) + 0.0075 * B[3] + 0.0035 * B[4] + 0.0006 * B[5] + 0.0007 * B[6]; }
    case 2u: { let dry = smoothstep(0.0, 0.18, B[0]) * step(0.6, n.y); let y = step(4.5, p.y - table(p)) * dry; let z1 = tone(c[1].z); let grit = step(0.90 - 0.6 * B[1] - 0.5 * B[7], c[1].z) * smoothstep(0.0, 0.34, c[1].y - 0.20 * (1.0 - z1)); return (0.003 + 0.008 * z1) * grit + 0.0055 * B[1] + 0.003 * B[2] + 0.0018 * B[3] - 0.006 * smoothstep(0.44, 0.66, B[4]) * smoothstep(0.0, 0.3, B[7]) + 0.0016 * B[5] + 0.0006 * B[6] + y * (0.006 * smoothstep(0.0, 0.25, c[0].y) - 0.017 * smoothstep(0.045, 0.005, c[0].y)); }
    case 3u: { let big = smoothstep(0.0, 0.44, c[0].y) * (0.45 + 0.75 * c[0].z); let sm = smoothstep(0.0, 0.34, c[1].y) * (0.45 + 0.75 * c[1].z); let silt = smoothstep(0.05, 0.40, B[1]); return mix(0.027 * big - 0.014, 0.003 * B[4], silt) + mix(0.007, 0.004, silt) * sm + 0.0015 * B[4] + 0.001 * B[5] + 0.0007 * B[6]; }
    case 4u: { let u = dot(p.xz, vec2f(0.62, 0.785)) * 11.0 + 2.2 * B[0] + 1.3 * B[1] + 0.45 * B[2]; let on = smoothstep(-0.22, 0.12, B[3]); let s = fract(u); let q = select(1.0 - (s - 0.68) / 0.32, s / 0.68, s < 0.68); return on * 0.009 * q * q * (3.0 - 2.0 * q) + 0.005 * B[4] - 0.004 * smoothstep(0.45, 0.65, B[5]) + 0.0009 * B[6]; }
    case 5u: { if (h.tag.x > 0.5) { return 0.0022 * B[1] + 0.0012 * B[2] + 0.0007 * B[6]; } let side = 1.0 - smoothstep(0.45, 0.8, abs(n.y)); let ly = h.lp.y + 0.02 * B[5]; let bd = ly / 0.085; let step_ = mix(h33(vec3f(floor(bd), id, 3.0)).x, h33(vec3f(floor(bd) + 1.0, id, 3.0)).x, smoothstep(0.86, 1.0, fract(bd))); return 0.022 * (step_ - 0.5) * side + 0.020 * (min(c[0].x * c[0].x, 0.8) - 0.35) + 0.006 * (0.5 - abs(B[1]) * 2.0) + 0.0035 * B[0] + 0.002 * B[2] + 0.0045 * clamp(B[3] * 2.0, -1.0, 1.0) + 0.0008 * B[4] + 0.0006 * B[6] - 0.010 * smoothstep(0.0, 0.5, B[5]) * sat(0.5 - n.y); }
    case 20u: { let clay = max(smoothstep(-0.25, 0.15, B[0]), step(tone(c[0].z * 0.61), 0.55)); let big = smoothstep(0.0, 0.34, c[0].y - 0.12 * tone(c[0].z)) * (0.3 + 0.8 * c[0].z); let sm = smoothstep(0.0, 0.38, c[1].y - 0.15 * tone(c[1].z)) * (0.35 + 0.8 * c[1].z); return mix(0.026 * big - 0.010, 0.006 * B[3], clay * 0.85) + mix(0.008, 0.004, clay) * sm + 0.002 * B[4] + 0.0014 * B[5]; }
    case 6u: { if (h.tag.x > 0.5) { return 0.0; } let k = sat(max(h.dim.x, 0.004) * 14.0); return k * (0.0120 * B[0] + 0.0055 * B[1] + 0.0016 * B[3] + 0.0050 * (0.5 - abs(B[4]) * 2.2) + 0.0040 * (0.5 - abs(B[2]) * 2.0)) + 0.0007 * B[5]; }
    case 7u: { return 0.0022 * B[0] + 0.0004 * B[1]; }
    case 11u: { return 0.0011 * abs(sin((p.x + p.z) * 260.0 + p.y * 330.0)); }
    case 12u: { return 0.0006 * B[0] + 0.0003 * B[1]; }
    case 13u: { return 0.0012 * B[0]; }
    case 14u: { return 0.0016 * B[0] - 0.0022 * smoothstep(0.3, 0.6, B[1]) + 0.0007 * B[2]; }
    case 21u: { return 0.004 * B[0] + 0.002 * B[1] + 0.0009 * B[2] + 0.0005 * B[3] + 0.0003 * B[4]; }
    default: { return 0.0; }
  }
}
fn loose(m: u32, y: f32) -> bool { return y < 0.40 && (m == 2u || m == 3u || m == 4u || m == 20u); } // nothing loose stays on a wall: there it is rock
fn scene_micro(p: vec3f, n: vec3f, h: Hit) -> f32 {
  let rk = isRock(h.mat) || loose(h.mat, n.y) || h.mat == 21u; var d = 0.0; var k = 1.0; var m = h.mat; if (rk) { m = 1u; } if (m == 19u) { m = u32(h.tag.x + 0.5); }
  for (var pass_ = 0; pass_ < 2; pass_++) { d = mix(d, microOf(m, p, n, h), k); if (h.mat == 9u && pass_ == 0) { k = skinK(p, h, B[11], B[3]); if (k < 0.01) { break; } m = 8u; } else { break; } }
  if (h.mat == 19u) { let b = boot(h); d = mix(d, -0.016 + 0.3 * d + 0.0045 * step(0.45, fract(h.lp.z * 46.0 + abs(h.lp.x) * 16.0)) * step(0.012, abs(h.lp.z + 0.028)), b.x) + 0.005 * b.y; }
  if (h.mat == 21u) { d *= select(1.0, 0.45, h.dim.y > 1.02 && h.dim.y < 1.04); }
  if (h.mat == 10u) { d = d * 0.6 + 0.02 * (1.0 - 2.5 * abs(gn(p * vec3f(3.6, 0.22, 3.6)))); } if (h.mat <= 10u || h.mat >= 19u) { d += 0.012; } return d; // raised a little, so that hollows do not lie behind the broad shape the shadows know
}
fn lineSeg(p: vec2f, a: vec2f, b: vec2f) -> f32 { let v = b - a; let t = clamp(dot(p - a, v) / dot(v, v), 0.0, 1.0); return length(p - a - v * t); }
fn matOf(m: u32, p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  let s = f32(h.seed % 1013u); let id = s / 1013.0; let r = MAT_I[m]; let o = select(0.0, s * 0.37, m == 5u || m == 14u || (m == 8u && h.mat == 6u)); for (var i = 0u; i < r.y; i++) { bank(MAT_T[r.x + i], i, p, h.lp, o); }
  var cc = p; if (m == 3u) { cc = (p + 0.04 * vec3f(B[2], B[3], B[2] - B[3])) / select(0.12, 0.19, B[0] > 0.05); } if (m == 20u) { cc = (p + 0.04 * vec3f(B[1], B[2], B[1] - B[2])) / 0.16; } var e = vec3f(0.5); if (m == 3u || m == 20u) { e = cells(cc); }
  let mud = srgb(vec3f(0.435, 0.345, 0.235));
  switch (m) {
    case 1u: { let g = 0.5 * B[1] + 0.27 * B[2] + 0.15 * B[3]; let f = 0.5 * B[4] + 0.28 * B[5] + 0.16 * B[6]; let ph = smoothstep(-0.05, 0.20, B[22]);
      var a = mix(srgb(vec3f(0.53, 0.50, 0.45)), srgb(vec3f(0.65, 0.595, 0.50)), smoothstep(-0.22, 0.25, g + 0.25 * B[7])); a = mix(a, srgb(vec3f(0.47, 0.46, 0.445)), smoothstep(0.05, 0.40, B[8] + 0.35 * f) * 0.75); a *= 1.0 + 0.55 * f + 0.22 * B[9] + 0.12 * B[10];
      a = mix(a, srgb(vec3f(0.78, 0.74, 0.66)), smoothstep(0.38, 0.52, B[11]) * 0.45); let j = joint(p, B[18], B[19], B[20], B[21]); a = mix(a, srgb(vec3f(0.53, 0.37, 0.22)), j.y * smoothstep(0.13, 0.0, j.x + 0.12 * B[23]) * 0.28); a = mix(a, a * 0.35, j.y * smoothstep(0.008, 0.0, j.x));
      let mn = smoothstep(0.08, 0.36, 0.5 * B[12] + 0.3 * B[13] + 0.2 * B[14] + 0.1 * B[5]); a = mix(a, srgb(vec3f(0.22, 0.20, 0.18)), mn * 0.55); let steep = 1.0 - abs(ng.y); let run = smoothstep(0.05, 0.40, B[15] + 0.3 * f) * steep; a = mix(a, a * srgb(vec3f(0.80, 0.72, 0.62)), run * 0.8);
      let z = p.y - table(p); let wob = 0.10 * B[16] + 0.03 * B[4]; let up = smoothstep(0.35, 0.85, n.y + 0.4 * f); let coat = smoothstep(1.35, 1.05, z + wob) * smoothstep(-0.3, 0.3, 0.6 * B[3] + 0.4 * B[14] + 0.12); a = mix(a, mud * (1.0 + 0.5 * f), sat(max(up * 0.72, coat * 0.8) + c.cav * 0.6)); a = mix(a, a * 0.62, smoothstep(0.05, 0.0, abs(z + wob - 1.33)) * 0.6 * steep);
      let w = sat(smoothstep(-0.10, 0.30, B[17] + 0.3 * f) * 0.85 + run * 0.6 + 0.3 * coat); return wetten(mat0(max(a, vec3f(0.02)), sat(mix(0.86, 0.68, ph) + 0.12 * f)), w * 0.75); }
    case 8u: { let q = 0.5 * B[0] + 0.28 * B[1] + 0.15 * B[2]; let f = B[7]; var a = mix(srgb(vec3f(0.70, 0.63, 0.51)), srgb(vec3f(0.62, 0.49, 0.335)), smoothstep(-0.16, 0.30, q + 0.3 * (id - 0.5))); a = mix(a, srgb(vec3f(0.60, 0.40, 0.235)), smoothstep(-0.05, 0.60, B[3] + 0.4 * q) * 0.45); a = mix(a, srgb(vec3f(0.775, 0.75, 0.695)), smoothstep(0.12, 0.42, B[4]) * 0.55); a *= (1.0 + 0.18 * B[5] + 0.12 * B[6]) * (1.0 - 0.38 * smoothstep(-0.05, 0.45, B[9] + 0.5 * B[7]));
      if (h.mat == 6u) { let old = smoothstep(0.42, 0.90, id); a = mix(a, srgb(vec3f(0.545, 0.485, 0.40)) * (1.0 + 0.4 * f + 0.3 * B[1]), old * 0.9); a = mix(a, mud, smoothstep(0.55, 0.95, n.y + 0.2 * f) * 0.35); a *= 1.0 - 0.4 * c.cav; a *= 1.0 - 0.30 * smoothstep(-0.1, 0.35, B[1] + 0.6 * B[7]); return wetten(mat0(a, mix(0.58, 0.82, old)), (1.0 - old) * 0.42 * smoothstep(0.0, 0.35, B[8])); }
      a = mix(a, mud, smoothstep(0.80, 0.99, ng.y + 0.2 * f) * smoothstep(-0.25, 0.3, B[9] + 0.15) * 0.7 * select(1.0, 0.0, h.mat == 9u)); a *= 1.0 - 0.4 * c.cav; return wetten(mat0(a, 0.44), sat(0.2 + B[9] * 1.6) * 0.8); }
    case 2u: { let f = 0.6 * B[2] + 0.35 * B[3]; var a = mix(mud, srgb(vec3f(0.54, 0.445, 0.325)), smoothstep(-0.22, 0.26, 0.6 * B[0] + 0.35 * B[1])); a *= 1.0 + 0.5 * f + 0.16 * B[4]; a *= 1.0 - 0.5 * c.cav; let w = sat(0.15 + 1.7 * B[5] + 0.4 * f); return wetten(mat0(a, 0.82), w * 0.85); }
    case 4u: { var a = mix(srgb(vec3f(0.57, 0.485, 0.36)), srgb(vec3f(0.48, 0.40, 0.305)), smoothstep(-0.2, 0.25, 0.6 * B[0] + 0.35 * B[1])); a *= 1.0 + 0.35 * B[2] + 0.2 * B[3]; return wetten(mat0(a, 0.93), sat(1.6 * B[4]) * 0.7); }
    case 3u: { let f = 0.6 * B[4] + 0.35 * B[5]; let silt = sat(smoothstep(0.05, 0.40, B[1]) + smoothstep(0.10, 0.02, e.y)); var a = mix(srgb(vec3f(0.40, 0.38, 0.35)), srgb(vec3f(0.62, 0.57, 0.48)), tone(e.z)); a = mix(a, srgb(vec3f(0.42, 0.30, 0.20)), step(0.82, tone(e.z * 0.7)) * 0.7); a = mix(a, srgb(vec3f(0.17, 0.16, 0.155)), step(0.90, tone(e.z * 0.37)) * 0.8); a *= 1.0 + 0.5 * f; a = mix(a, srgb(vec3f(0.46, 0.375, 0.265)) * (1.0 + 0.4 * B[6]), silt * 0.85); return wetten(mat0(a, 0.72), sat(0.45 + 1.3 * B[7]) * 0.9); }
    case 20u: { let f = 0.6 * B[3] + 0.35 * B[4]; let clay = max(smoothstep(-0.25, 0.15, B[0]), step(tone(e.z * 0.61), 0.55)); var a = mix(srgb(vec3f(0.43, 0.40, 0.355)), srgb(vec3f(0.54, 0.495, 0.42)), tone(e.z)) * (1.0 + 0.5 * f); a = mix(a, mud * (1.0 + 0.5 * f), sat(clay * 0.8 + smoothstep(0.12, 0.0, e.y) * 0.8)); return wetten(mat0(a * (1.0 - 0.4 * c.cav), 0.9), sat(B[5] * 1.4) * 0.6); }
    case 5u: { let f = 0.6 * B[6] + 0.35 * B[7]; let l = h.lp + o; var a = mix(srgb(vec3f(0.42, 0.395, 0.355)), srgb(vec3f(0.55, 0.505, 0.425)), id); a *= 1.0 + 0.30 * B[0] + 0.18 * B[1] + 0.12 * B[2] + 0.18 * B[3] + 0.16 * B[4]; let vd = dot(l, normalize(vec3f(0.8, 0.35, -0.5))); let vein = abs(vd - floor(vd * 1.3) / 1.3 - 0.3 + 0.012 * B[5]); a = mix(a, srgb(vec3f(0.80, 0.77, 0.70)), smoothstep(0.006, 0.002, vein) * step(0.55, id) * 0.8); a = mix(a, srgb(vec3f(0.60, 0.56, 0.48)), c.edge * 0.3);
      let round_ = h.tag.x > 0.5; if (round_) { a *= mix(0.45, 0.95, tone(id * 0.77)); } let silt = smoothstep(0.72, 0.97, n.y + 0.35 * f) * select(0.92, 0.25, round_); a = mix(a, mud * (1.05 + 0.4 * f), sat(silt + c.cav * 0.7)); return wetten(mat0(a, 0.84), sat(B[8] * 1.7 + select(0.05, 0.4, round_)) * 0.8); }
    case 7u: { let y = p.y - h.tag.x + 0.05 * B[0]; let b = smoothstep(0.05, 0.35, gn(vec3f(y * 21.0, id * 30.0, 1.0)) + 0.3 * B[1]); return wetten(mat0(mix(srgb(vec3f(0.74, 0.65, 0.50)), srgb(vec3f(0.62, 0.45, 0.29)), b * 0.6) * (1.0 + 0.12 * B[1]), 0.35), 0.5); }
    case 11u: { return mat0(srgb(vec3f(0.42, 0.40, 0.355)) * (0.85 + 0.4 * B[0] + 0.4 * B[1]), 0.95); }
    case 12u: { let k = smoothstep(-0.30, 0.10, 0.6 * B[0] + 0.35 * B[1]); var q = mat0(mix(srgb(vec3f(0.42, 0.41, 0.39)), srgb(vec3f(0.40, 0.215, 0.115)) * (1.0 + 0.6 * B[2]), k), mix(0.45, 0.95, k)); q.metal = 1.0 - k; return q; }
    case 13u: { return mat0(srgb(vec3f(0.80, 0.76, 0.655)) * (1.0 - 0.2 * sat(n.y)), 0.45); }
    case 14u: { var a = mix(srgb(vec3f(0.36, 0.30, 0.235)), srgb(vec3f(0.50, 0.445, 0.365)), sat(0.5 + B[0])); a = mix(a, mud, smoothstep(0.0, 0.5, n.y + B[1]) * 0.6); return wetten(mat0(a, 0.85), 0.35); }
    case 17u: { return mat0(vec3f(0.55, 0.58, 0.60), 0.08); }
    case 18u: { return mat0(srgb(vec3f(0.78, 0.76, 0.71)) * (0.85 + 0.25 * id), 0.12); }
    default: { return mat0(vec3f(0.02), 0.9); }
  }
}
fn scene_material(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  var m = h.mat; let soot = m == 16u && h.tag.x < 0.5; if ((isRock(m) && !soot) || m == 21u || loose(m, ng.y)) { m = 1u; } else if (m == 6u) { m = 8u; } else if (m == 19u) { m = u32(h.tag.x + 0.5); }
  if (h.mat == 6u && h.tag.x > 0.5) { return wetten(mat0(srgb(vec3f(0.72, 0.655, 0.54)) * (1.0 + 0.5 * gn(p * 40.0)), 0.25), 0.3); }
  var q = mat0(vec3f(0.0), 1.0); var k = 1.0; // a second pass lays calcite over the limestone, or a mark upon it
  for (var i = 0; i < 2; i++) { let w = matOf(m, p, n, ng, h, c); q = Mat(mix(q.albedo, w.albedo, k), mix(q.rough, w.rough, k), mix(q.metal, w.metal, k), mix(q.wet, w.wet, k), vec3f(0.0), 0.0); if (h.mat == 9u && i == 0) { k = skinK(p, h, B[18], B[14]); if (k < 0.01) { break; } m = 8u; } else { break; } }
  if (h.mat == 19u) { let b = boot(h); q.albedo *= 1.0 - 0.18 * b.x; q.rough *= 1.0 - 0.15 * b.x; return q; }
  if (h.mat == 10u) { return wetten(q, 0.7); } if (h.mat == 21u) { return q; }
  if (h.mat == 15u || h.mat == 22u) { let g1 = gn(p * 90.0); let g2 = gn(p * 210.0); if (h.mat == 15u) { let u = h.lp.xy / h.dim.xy; let tri = max(-u.y * 0.9 - 0.45, abs(u.x) * 0.87 + u.y * 0.5 - 0.42); let d = min(abs(tri) - 0.055, length(u) - 0.10) + 0.03 * g2; let v = smoothstep(0.03, -0.02, d) * (0.65 + 0.35 * smoothstep(-0.2, 0.2, g1)); q.albedo = mix(q.albedo, srgb(vec3f(0.60, 0.16, 0.10)), v * 0.8); return q; }
    let w = h.lp.xy + 0.0012 * vec2f(g1, g2); let a1 = min(lineSeg(w, vec2f(-0.11, 0.024), vec2f(0.10, 0.030)), min(lineSeg(w, vec2f(0.10, 0.030), vec2f(0.062, 0.058)), lineSeg(w, vec2f(0.10, 0.030), vec2f(0.066, 0.002)))); let a2 = min(lineSeg(w, vec2f(0.115, -0.030), vec2f(-0.105, -0.022)), min(lineSeg(w, vec2f(-0.105, -0.022), vec2f(-0.060, 0.008)), lineSeg(w, vec2f(-0.105, -0.022), vec2f(-0.066, -0.054)))); let grain = smoothstep(-0.25, 0.25, g2 + 0.5 * g1); let v = max(smoothstep(0.0062, 0.004, a1) * 0.20 * grain + smoothstep(0.045, 0.0, a1) * 0.16, smoothstep(0.0068, 0.0042, a2) * (0.35 + 0.6 * grain)); q.albedo = mix(q.albedo, vec3f(0.74, 0.73, 0.70), v); q.rough = mix(q.rough, 0.95, v); return q; }
  if (h.mat == 16u && !soot) { let u = h.lp / h.dim; let v = smoothstep(1.0, 0.1, length(u) + 0.12 * gn(p * 9.0)) * smoothstep(-1.0, -0.55, u.y); q.albedo *= 1.0 - 0.9 * v; q.rough = mix(q.rough, 0.9, v); return q; }
  return q;
}
