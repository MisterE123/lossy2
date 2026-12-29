// The light in grown bodies, for the light pass only and near the eye: fine shape, light through the stone, clear stone. A first, cheap version of forms/src/look.rs
var<private> bodyK_: u32 = 0u; var<private> bodyA_: vec3f; var<private> bodyC_: f32 = 0.0;
// its fine shape, as fine as its cells or as a pixel, whichever is coarser; where it melts into the rock the common shape n0 counts
fn castN(k: u32, p: vec3f, n0: vec3f, px: f32) -> vec3f { let e = max(castCell(k) * select(0.8, 1.75, prims[k].par.w > 1024.0), px); var g = vec3f(1e-9); for (var i = 0; i < 4; i++) { let t = tet(i); g += t * castAt(k, p + t * e * 0.6); } let near = smoothstep(0.0, 0.005, castR_ - castD_); return normalize(mix(n0, normalize(g), near) + vec3f(1e-9)); }
// clefts between knobs, finer than the splats know them
fn castOpen(k: u32, p: vec3f, n: vec3f) -> f32 { var o = 0.0; var w = 1.0; var r = select(0.0022, max(0.0022, castCell(k) * 1.35), prims[k].par.w > 1024.0); for (var i = 0; i < 4; i++) { o += w * max(r - castAt(k, p + n * r), 0.0) / r; w *= 0.62; r *= 2.2; } return clamp(1.0 - o * 0.5, 0.15, 1.0); }
fn bent(d: vec3f, n: vec3f, e: f32) -> vec3f { let r = refract(d, n, e); if (dot(r, r) < 0.1) { return reflect(d, n); } return r; }
// how much stone lies on the way to a light, and where that way comes out
fn castThick(k: u32, p: vec3f, l: vec3f) -> vec2f { var t = 0.0; var s = 0.0; var st = max(castCell(k), 0.0015); for (var i = 0; i < 22; i++) { st *= 1.13; t += st; if (castAt(k, p + l * t) < 0.0) { s += st; } if (t > 0.16) { break; } } return vec2f(s, t); }
fn castThru(s: f32, g: f32) -> vec3f { return exp(-s / (g * vec3f(1.0, 0.72, 0.45))); }
// what is seen of the world out there, from x along o, as far as the picture itself knows it
fn behind(s: Px, x: vec3f, o: vec3f, none: vec3f, j: vec3f) -> vec3f { var bz: Px; bz.ok = false; var br = vec3f(0.0); var miss = 1e9; for (var a = 0; a < 6; a++) { let y = x + o * (0.10 * exp2(f32(a) + 0.5 * j.x)); let h = vw.vp * vec4f(y, 1.0); if (h.w < 0.05) { break; } let uv = clamp((h.xy / h.w * vec2f(0.5, -0.5) + 0.5) / vw.px.xy, vec2f(1.0), 1.0 / vw.px.xy - 2.0); let r1 = ray(uv); let z = fetch(vec2i(uv), r1); if (!z.ok || z.r < s.r + 0.05) { continue; } let far = distance(y, vw.eye.xyz) - z.r; let e = select(-far * 1.5, far, far > 0.0); if (e < miss) { miss = e; bz = z; br = r1; } if (far > -0.05) { break; } }
  if (!bz.ok) { return none; } return mix(radiance(bz, br, j, false), none, 0.6 * smoothstep(0.5, 4.0, miss)); }
fn castLight(s: Px, d: vec3f, j: vec3f) -> vec3f {
  let k = bodyK_ - 1u; let P = prims[k]; let c = castCell(k); let g = bitcast<f32>(casts[P.seed + 7u]) * P.round; let n = s.n; var L = vec3f(0.0); let q = s.p - n * c;
  let t = torchAt(s.p); let E = vw.torch.rgb * t.w;
  if (g > 0.0) {
    if (vw.torch.w > 0.0 && t.w > 1e-5) {
      let mu = dot(n, t.xyz);
      let sheet = P.mat == 7u;
      // Use the existing path to the torch, through all overlapping
      // folds. The thin clear bands transmit farther than stained ones.
      if (!sheet || mu < 0.42) {
        let a = castThick(k, q, t.xyz);
        let free = max(shE, smoothstep(a.y + 0.10, a.y, gap));
        var weight = 0.30 * (1.0 - 0.6 * max(mu, 0.0));
        var stone = a.x;
        if (sheet) {
          weight = (0.37 + 1.48 * max(-mu, 0.0)) * (1.0 - smoothstep(0.0, 0.42, mu));
          stone = max(0.002, stone + c * max(-mu, 0.0)) / (0.55 + 1.55 * bodyC_);
        }
        L += bodyA_ / PI * E * weight * castThru(stone, g) * free;
      }
    }
    // standing lamps: only the few nearest, and only as far as their light comes here at all
    for (var i = 0u; i < min(u32(vw.misc.y), 4u); i++) { let q0 = lights[i]; if (q0.kind == 3u) { continue; } let w = q0.pos - s.p; let r = length(w); if (r > q0.reach) { continue; } let l = w / r; var e = 1.0 / (4.0 * PI * (r * r + q0.radius * q0.radius)); if (q0.kind == 1u) { e *= 6.0 * smoothstep(q0.cone, mix(q0.cone, 1.0, 0.35), dot(-l, q0.dir)); }
      /* what cannot be seen beside the light that lies on the stone already is not asked for: first by what the lamp could give at most, then by what the stone lets through. */
      let v0 = bodyA_ / PI * q0.color * e * 0.30 * (1.0 - 0.6 * max(dot(n, l), 0.0)); let least = max(2.5e-4, 0.03 * lum(bodyA_ * (s.irr + E)) / PI); if (lum(v0) < least) { continue; }
      let a = castThick(k, q, l); let v = v0 * castThru(a.x, g); if (lum(v) < least) { continue; } /* does the lamp shine as far as here? The way to it was walked once, for every pixel and four lamps: 157 of 170 ms in a lit hall. But the light laid on this place knows it: where a lamp reaches, what stands round throws some of it back, also into the shade */ L += v * smoothstep(0.015, 0.10, lum(s.irr) / max(lum(q0.color) * e, 1e-6)); } }
  // A film of clear lime over cloudy growth. Return the shallow scatter
  // here, without a second march through the body or a background lookup.
  if (P.mat == 7u) {
    let mu = max(dot(t.xyz, n), 0.0);
    let wash = bodyA_ * (s.irr * s.ao + E * shE * (0.12 + 0.55 * mu));
    let honey = select(vec3f(1.0, 0.69, 0.35), vec3f(1.0), P.par.w > 1024.0);
    return L * mix(honey, vec3f(1.0), bodyC_) + wash * honey * (bodyC_ / PI);
  }
  if (bodyC_ < 0.03) { return L * (1.0 - bodyC_); }
  // into the clear stone, until something milky or out at the far side
  let b = bent(d, n, 1.0 / 1.5); var st = c * 0.8; var x = s.p - n * c * 1.2; var len = 0.0; var milk = 0.0; var tint = vec3f(0.0); var m = 0.0; var inside = vec3f(0.0); var ended = false; let lone = s.irr / PI + E * 0.02;
  for (var i = 0; i < 90; i++) { /* longer and longer, else a thick one would never be crossed */ st *= 1.022; x += b * st * (0.9 + 0.2 * j.z); len += st; let v = castAt(k, x); /* the place it came in at is known to a cell or two only: out is out after that */ if (v > 0.0 && len < 5.0 * c && v < 1.5 * c) { continue; }
    if (v > 0.0) { let nn = castN(k, x, -b, c * mix(1.0, 4.0, mixI_)); let o = bent(b, -nn, 1.5); if (mixI_ > 0.5) { ended = true; break; } inside = mix(vec3f(0.25, 0.22, 0.18), vec3f(0.10, 0.115, 0.12), mixI_) * (lone + E * 0.10 * mixI_); ended = true;
      // what stands behind, as far as the picture itself knows it
      // (five steps along the way out; the first that lies on a surface is it. If none does, the one that came closest: clear ice always shows something, only bent)
      inside = behind(s, x, o, inside, j); break; }
    /* the clouds of air in ice have no faces */ let sk = castSkin(P, castL(k, x + (vec3f(fract(j.x + f32(i) * 0.618), fract(j.y + f32(i) * 0.755), fract(j.z + f32(i) * 0.570)) - 0.5) * c * 5.0 * mixI_), 0.0); tint += sk.c; m += 1.0; milk += st / P.round * (1.0 - sk.clear) * 260.0; if (milk > 3.0) { break; } }
  /* a candle of ice works as a lens. Bent by its smooth front alone the view stays whole; by both faces every cell would throw it elsewhere */
  if (mixI_ > 0.5) { let side = n - d * dot(n, d); inside = behind(s, s.p, normalize(d - side * 0.75), vec3f(0.10, 0.115, 0.12) * (lone + E * 0.10), j) * 0.92; }
  else if (!ended) { inside = vec3f(0.12, 0.125, 0.125) * (lone + E * 0.10); }
  if (m > 0.0) { tint /= m; } else { tint = vec3f(1.0); } let a = exp(-milk); let deep = pow(max(tint, vec3f(1e-3)), vec3f(len / P.round * 25.0)); let F = 0.04 + 0.96 * pow(1.0 - max(dot(-d, n), 0.0), 5.0);
  let body = inside * a * deep + tint * (1.0 - a) * (E * (0.35 / PI + 0.25 * castThru(len, max(g, 0.004)) / PI) + lone); return L * (1.0 - bodyC_) + (body * (1.0 - F) + lone * F * 0.7) * bodyC_;
}
