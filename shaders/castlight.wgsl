// The light in grown bodies, for the light pass only and near the eye: fine shape, light through the stone, clear stone. A first, cheap version of forms/src/look.rs
var<private> bodyK_: u32 = 0u; var<private> bodyA_: vec3f; var<private> bodyC_: f32 = 0.0;
// its fine shape, as fine as its cells or as a pixel, whichever is coarser; where it melts into the rock the common shape n0 counts
fn castN(k: u32, p: vec3f, n0: vec3f, px: f32) -> vec3f { let e = max(castCell(k) * 0.8, px); var g = vec3f(1e-9); for (var i = 0; i < 4; i++) { let t = tet(i); g += t * castAt(k, p + t * e * 0.6); } let near = smoothstep(0.0, 0.005, castR_ - castD_); return normalize(mix(n0, normalize(g), near) + vec3f(1e-9)); }
// clefts between knobs, finer than the splats know them
fn castOpen(k: u32, p: vec3f, n: vec3f) -> f32 { var o = 0.0; var w = 1.0; var r = 0.0022; for (var i = 0; i < 4; i++) { o += w * max(r - castAt(k, p + n * r), 0.0) / r; w *= 0.62; r *= 2.2; } return clamp(1.0 - o * 0.5, 0.15, 1.0); }
fn bent(d: vec3f, n: vec3f, e: f32) -> vec3f { let r = refract(d, n, e); if (dot(r, r) < 0.1) { return reflect(d, n); } return r; }
// how much stone lies on the way to a light, and where that way comes out
fn castThick(k: u32, p: vec3f, l: vec3f) -> vec2f { var t = 0.0; var s = 0.0; var st = max(castCell(k), 0.0015); for (var i = 0; i < 22; i++) { st *= 1.13; t += st; if (castAt(k, p + l * t) < 0.0) { s += st; } if (t > 0.16) { break; } } return vec2f(s, t); }
fn castThru(s: f32, g: f32) -> vec3f { return exp(-s / (g * vec3f(1.0, 0.72, 0.45))); }
fn castLight(s: Px, d: vec3f, j: vec3f) -> vec3f {
  let k = bodyK_ - 1u; let P = prims[k]; let c = castCell(k); let g = bitcast<f32>(casts[P.seed + 7u]) * P.round; let n = s.n; var L = vec3f(0.0); let q = s.p - n * c;
  let t = torchAt(s.p); let E = vw.torch.rgb * t.w;
  if (g > 0.0) {
    if (vw.torch.w > 0.0 && t.w > 1e-5) { let a = castThick(k, q, t.xyz); let free = max(shE, smoothstep(a.y + 0.10, a.y, gap)); L += bodyA_ / PI * E * 0.30 * (1.0 - 0.6 * max(dot(n, t.xyz), 0.0)) * castThru(a.x, g) * free; }
    // standing lamps: only the few nearest, and only if the way beyond the body is free
    for (var i = 0u; i < min(u32(vw.misc.y), 4u); i++) { let q0 = lights[i]; if (q0.kind == 3u) { continue; } let w = q0.pos - s.p; let r = length(w); if (r > q0.reach) { continue; } let l = w / r; var e = 1.0 / (4.0 * PI * (r * r + q0.radius * q0.radius)); if (q0.kind == 1u) { e *= 6.0 * smoothstep(q0.cone, mix(q0.cone, 1.0, 0.35), dot(-l, q0.dir)); }
      let a = castThick(k, q, l); let v = bodyA_ / PI * q0.color * e * 0.30 * (1.0 - 0.6 * max(dot(n, l), 0.0)) * castThru(a.x, g); if (lum(v) < 1e-5) { continue; } L += v * vis(q + l * (a.y + 0.02), q0.pos - l * q0.radius * 1.05, 24); } }
  if (bodyC_ < 0.03) { return L * (1.0 - bodyC_); }
  // into the clear stone, until something milky or out at the far side
  let b = bent(d, n, 1.0 / 1.5); let st = c * 0.8; var x = s.p - n * c * 1.2; var len = 0.0; var milk = 0.0; var tint = vec3f(0.0); var m = 0.0; var inside = vec3f(0.0); var ended = false; let lone = s.irr / PI + E * 0.02;
  for (var i = 0; i < 90; i++) { x += b * st * (0.8 + 0.4 * j.z); len += st; let v = castAt(k, x);
    if (v > 0.0) { let nn = castN(k, x, -b, c); let o = bent(b, -nn, 1.5); inside = mix(vec3f(0.25, 0.22, 0.18), vec3f(0.30, 0.35, 0.36), mixI_) * (lone + E * 0.15 * mixI_); ended = true;
      // what stands behind, as far as the picture itself knows it
      for (var a = 0; a < 5; a++) { let y = x + o * (0.10 * exp2(f32(a))); let h = vw.vp * vec4f(y, 1.0); if (h.w < 0.05) { break; } let uv = (h.xy / h.w * vec2f(0.5, -0.5) + 0.5) / vw.px.xy; if (any(uv < vec2f(0.0)) || any(uv >= 1.0 / vw.px.xy)) { break; } let r1 = ray(uv); let z = fetch(vec2i(uv), r1); if (z.ok && z.r > s.r + 0.06 && z.r < distance(y, vw.eye.xyz) + 0.15) { inside = radiance(z, r1, j, false); break; } } break; }
    let sk = castSkin(P, castL(k, x), 0.0); tint += sk.c; m += 1.0; milk += st / P.round * (1.0 - sk.clear) * 260.0; if (milk > 3.0) { break; } }
  if (m > 0.0) { tint /= m; } else { tint = vec3f(1.0); } let a = exp(-milk); let deep = pow(max(tint, vec3f(1e-3)), vec3f(len / P.round * 25.0)); let F = 0.04 + 0.96 * pow(1.0 - max(dot(-d, n), 0.0), 5.0);
  let body = inside * a * deep + tint * (1.0 - a) * (E * (0.35 / PI + 0.25 * castThru(len, max(g, 0.004)) / PI) + lone); return L * (1.0 - bodyC_) + body * (1.0 - F) * bodyC_;
}
