struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f }
struct Bounce { p: vec4f, n: vec4f, c: vec4f }
@group(1) @binding(0) var<uniform> vw: View;
@group(1) @binding(1) var ga: texture_2d<f32>;
@group(1) @binding(2) var gb: texture_2d<f32>;
@group(1) @binding(3) var gc: texture_2d<f32>;
@group(1) @binding(4) var gd: texture_2d<f32>;
@group(1) @binding(5) var shad: texture_depth_2d;
@group(1) @binding(6) var<storage, read> bnc: array<Bounce>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
fn torchAt(p: vec3f) -> vec4f { let v = vw.tpos.xyz - p; let r = length(v); let l = v / r; let ax = normalize(vw.fwd.xyz * 8.0 - (vw.tpos.xyz - vw.eye.xyz)); let q = acos(clamp(dot(-l, ax), -1.0, 1.0)); return vec4f(l, vw.torch.w * beam(q) / (r * r + 0.02)); }
fn lit(p: vec3f, bias: f32, j: vec2f, taps: i32) -> f32 { // is the torch blocked? (soft with distance from the blocker)
  let c = vw.tvp * vec4f(p, 1.0); if (c.w <= 0.02) { return 1.0; } let q = c.xy / c.w; if (any(abs(q) > vec2f(0.995))) { return 1.0; } let sz = vec2f(textureDimensions(shad)); let uv = (q * vec2f(0.5, -0.5) + 0.5) * sz; let me = c.w; var s = 0.0; let ca = cos(j.x * 6.283); let sa = sin(j.x * 6.283); var rad = 1.6;
  if (taps > 1) { var bd = 0.0; var bn = 0.0; for (var i = 0; i < 6; i++) { let a = f32(i) * 2.4; let o = vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / 6.0) * 7.0; let z = 0.05 / max(textureLoad(shad, vec2i(clamp(uv + o, vec2f(0.0), sz - 1.0)), 0), 1e-5); if (z < me - bias) { bd += z; bn += 1.0; } } if (bn < 0.5) { return 1.0; } bd /= bn; rad = clamp((me - bd) / bd * 0.012 / me * sz.x * 0.42 * 1.2, 0.9, 14.0); }
  for (var i = 0; i < taps; i++) { let a = f32(i) * 2.399963; let rr = sqrt((f32(i) + 0.5) / f32(taps)) * rad; let o0 = vec2f(cos(a), sin(a)) * rr; let o = vec2f(o0.x * ca - o0.y * sa, o0.x * sa + o0.y * ca); let z = 0.05 / max(textureLoad(shad, vec2i(clamp(uv + o, vec2f(0.0), sz - 1.0)), 0), 1e-5); s += select(1.0, 0.0, z < me - bias); } return s / f32(taps);
}
fn ggx(n: vec3f, v: vec3f, l: vec3f, alb: vec3f, rough: f32, metal: f32, soft: f32) -> vec3f { let h = normalize(v + l); let nv = max(dot(n, v), 0.02); let nl = max(dot(n, l), 0.0); let nh = max(dot(n, h), 0.0); let vh = max(dot(v, h), 0.0); let a = max(rough * rough + soft, 0.003); let a2 = a * a; let D = a2 / (PI * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0)); let k = a * 0.5; let G = 1.0 / ((nv * (1.0 - k) + k) * (nl * (1.0 - k) + k) * 4.0); let f0 = mix(vec3f(0.04), alb, metal); let F = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0); return (alb * (1.0 - metal) * (1.0 - F) / PI + F * D * G) * nl; }
struct Px { ok: bool, p: vec3f, n: vec3f, alb: vec3f, rough: f32, metal: f32, wet: f32, ao: f32, irr: vec3f, glow: f32, r: f32 }
fn ray(c: vec2f) -> vec3f { let q = c * vw.px.xy * 2.0 - 1.0; return normalize(vw.fwd.xyz + vw.right.xyz * q.x * vw.right.w - vw.up.xyz * q.y * vw.up.w); }
fn fetch(c: vec2i, d: vec3f) -> Px { let a = textureLoad(ga, c, 0); var o: Px; o.ok = a.w > 0.004; if (!o.ok) { return o; } let w = 1.0 / a.w; let b = textureLoad(gb, c, 0); let e = textureLoad(gc, c, 0); let f = textureLoad(gd, c, 0); o.alb = a.rgb * w; o.n = normalize(b.xyz + vec3f(1e-6)); let vr = sat(1.0 - length(b.xyz) * w); o.rough = clamp(b.w * w + vr * 0.35, 0.04, 1.0); o.irr = e.rgb * w; o.r = e.w * w; o.p = vw.eye.xyz + d * o.r; o.metal = f.x * w; o.wet = f.y * w; o.ao = f.z * w; o.glow = f.w * w; return o; }
// close to the eye a pixel is finer than a splat: there the splats say where the surface is, and the surface itself says what it looks like
fn closer(s0: Px, d: vec3f) -> Px { var s = s0; let k = 1.0 - smoothstep(vw.px.w * 0.62, vw.px.w, s.r); if (k <= 0.0 || s.glow > 0.02) { return s; } let e = max(s.r * vw.px.z * 1.2, 0.0006); let ng = gradc(s.p, 0.02); var p = s.p; let f = fine(p, ng); if (abs(f) > 0.03) { return s; } p -= ng * f; let n = gradf(p, ng, e);
  let b = 0.045; let t = normalize(cross(ng, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(ng.y) > 0.9))); let u = cross(ng, t); let d0 = dist(p); let lap = (dist(p + t * b) + dist(p - t * b) + dist(p + u * b) + dist(p - u * b) - 4.0 * d0) / (b * 2.0); let h = local(map(p), p); let m = scene_material(p, n, ng, h, Ctx(sat(lap), sat(-lap), sat(dist(p + ng * 0.05 + vec3f(0.0, 0.35, 0.0)) / 0.35), 0.0));
  s.alb = mix(s.alb, clamp(m.albedo, vec3f(0.0), vec3f(1.0)), k); s.rough = mix(s.rough, clamp(m.rough, 0.04, 1.0), k); s.metal = mix(s.metal, sat(m.metal), k); s.wet = mix(s.wet, m.wet, k); s.n = normalize(mix(s.n, n, k) + vec3f(1e-6)); return s; }
fn radiance(s: Px, d: vec3f, j: vec3f, full: bool) -> vec3f {
  let v = -d; var n = s.n; if (dot(n, v) < 0.02) { n = normalize(n + v * (0.04 - dot(n, v))); } var L = s.alb * s.irr / PI + s.alb * s.glow; let bias = 0.012 + s.r * 0.004;
  if (vw.torch.w > 0.0) { let t = torchAt(s.p); if (t.w > 1e-5) { L += ggx(n, v, t.xyz, s.alb, s.rough, s.metal, 0.002) * vw.torch.rgb * t.w * lit(s.p + n * 0.01, bias, j.xy, select(5, 14, full)); }
    var B = vec3f(0.0); var S = vec3f(0.0); let R = reflect(d, n); for (var i = 0u; i < 96u; i++) { let q = bnc[i]; if (q.p.w <= 0.0) { continue; } let w = q.p.xyz - s.p; let r2 = dot(w, w); let l = w / sqrt(r2 + 1e-5); let g = max(dot(-l, q.n.xyz), 0.0) / (r2 + 0.16); B += q.c.rgb * (max(dot(n, l), 0.0) * 0.92 + 0.08) * g; if (full) { let a = s.rough * s.rough + 0.10; let k = max(dot(R, l), 0.0); S += q.c.rgb * g * exp((k - 1.0) / (a * a)) / (a * a) * 0.10; } }
    L += B * s.alb * (1.0 - s.metal) * s.ao / PI * 1.45; let F = mix(vec3f(0.04), s.alb, s.metal); L += S * (F + (1.0 - F) * pow(1.0 - max(dot(n, v), 0.0), 5.0)) * s.ao; }
  if (full) { for (var i = 0u; i < u32(vw.misc.y); i++) { let q = lights[i]; let w = q.pos - s.p; let r = length(w); if (r > q.reach) { continue; } let e = lum(s.irr); if (e < 1e-4) { break; } let l = w / r; let sp = ggx(n, v, l, vec3f(0.0), s.rough, 0.0, q.radius / r * 0.5); L += sp * q.color / (4.0 * PI * (r * r + 0.01)) * sat(e * 4.0 * PI * r * r / max(lum(q.color), 1e-3) * 1.5); } }
  return L;
}
@fragment fn fs(@builtin(position) fp: vec4f) -> @location(0) vec4f {
  let c = vec2i(fp.xy); let d = ray(fp.xy); let j = h33(vec3f(fp.xy, vw.misc.x)); var s = fetch(c, d); var L = vec3f(0.0); var far = 60.0; if (s.ok) { far = s.r; }
  // water lies between us and what we see
  var wt = far; var wi = -1; if (abs(d.y) > 1e-4) { for (var i = 0u; i < u32(vw.misc.z); i++) { let w = waters[i]; let t = (w.level - vw.eye.y) / d.y; if (t > 0.03 && t < wt) { let q = vw.eye.xyz + d * t; if (all(q.xz > w.lo.xz) && all(q.xz < w.hi.xz)) { wt = t; wi = i32(i); } } } }
  if (wi >= 0) { let w = waters[wi]; let p = vw.eye.xyz + d * wt; let T = vw.misc.w * 0.35 * w.flow; let f1 = keepw(wt, 0.32); let f2 = keepw(wt, 0.07); let dn = vec2f(gn(vec3f(p.xz * 3.1, T)), gn(vec3f(p.xz * 3.1, T + 9.0))) * 0.012 * w.flow * f1 + vec2f(gn(vec3f(p.xz * 14.0, T * 2.0)), gn(vec3f(p.xz * 14.0, T * 2.0 + 9.0))) * 0.010 * w.flow * f2; let n = normalize(vec3f(dn.x, 1.0, dn.y));
    // below: bent a little, dimmed by the depth it was seen through
    let off = vec2i(vec2f(dot(dn, vw.right.xz), -dot(dn, vw.fwd.xz)) * min((far - wt) * 2.0, 1.0) / (vw.px.z * wt)); var u = fetch(clamp(c + off, vec2i(0), vec2i(textureDimensions(ga)) - 1), d); if (!u.ok || u.r < wt) { u = s; } if (u.ok) { u.rough = 1.0; L = radiance(u, d, j, false) * exp(-(1.0 - w.tint) * w.murk * (u.r - wt) * 1.6 - vec3f(w.murk * 0.25 * (u.r - wt))); }
    // above: what the surface mirrors, found in the picture itself, else the torch's bounce
    let F = 0.02 + 0.98 * pow(1.0 - max(dot(-d, n), 0.0), 5.0); let R = reflect(d, n); var hit = vec3f(0.0); var got = false; var t = 0.05 + j.x * 0.05; for (var i = 0; i < 40; i++) { let q = p + R * t; let k = vw.vp * vec4f(q, 1.0); if (k.w < 0.05) { break; } let uv = (k.xy / k.w * vec2f(0.5, -0.5) + 0.5) / vw.px.xy; if (any(uv < vec2f(0.0)) || any(uv >= 1.0 / vw.px.xy)) { break; } let z = fetch(vec2i(uv), ray(uv)); let rd = distance(q, vw.eye.xyz); if (z.ok && z.r < rd && rd - z.r < 0.12 + t * 0.14) { hit = radiance(z, ray(uv), j, false); got = true; break; } t *= 1.17; }
    L = L * (1.0 - F) + hit * F; let tl = torchAt(p); if (tl.w > 0.0) { L += ggx(n, -d, tl.xyz, vec3f(0.0), 0.05, 0.0, 0.001) * vw.torch.rgb * tl.w * lit(p + vec3f(0.0, 0.01, 0.0), 0.02, j.xy, 4); } far = wt;
  } else if (s.ok) { L = radiance(closer(s, d), d, j, true); }
  // dust hanging in the beam
  let fd = vw.fog.w; if (fd > 0.0) { let T = min(far, 22.0); var A = vec3f(0.0); let N = 14; for (var i = 0; i < N; i++) { let u0 = (f32(i) + j.z) / f32(N); let t = T * u0 * u0; let dt = T * (2.0 * u0 / f32(N) + 0.004); let p = vw.eye.xyz + d * t; let k = torchAt(p); let mote = 0.75 + 0.5 * gn(p * 1.3 + vec3f(0.0, vw.misc.w * 0.02, 0.0)); A += vw.torch.rgb * min(k.w, 5.0) * lit(p, 0.05, j.xy, 1) * dt * mote * 0.035; } L = L * exp(-fd * far) + A * vw.fog.rgb * fd; }
  return vec4f(max(L, vec3f(0.0)), far);
}
fn keepw(r: f32, l: f32) -> f32 { return 1.0 - smoothstep(l * 0.15, l * 0.6, r * vw.px.z); }
