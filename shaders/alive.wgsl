// What moves: soft splats that a scene's own rule sets in place anew for every frame (jellyfish, falling water, smoke, flames), and leaves: thin blades, each one opaque.
struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f, haze: vec4f }
@group(1) @binding(0) var<uniform> vw: View;
@group(1) @binding(1) var shad: texture_depth_2d;
fn beam(q: f32) -> f32 { return exp(-q * q * 90.0) + 0.34 * exp(-pow((q - 0.21) * 13.0, 2.0)) + 0.26 * smoothstep(0.42, 0.25, q) + 0.030 * smoothstep(1.15, 0.4, q); }
fn torchOn(p: vec3f) -> f32 { let v = vw.tpos.xyz - p; let r = length(v); let q = acos(clamp(dot(-v / r, normalize(vw.fwd.xyz * 8.0 - (vw.tpos.xyz - vw.eye.xyz))), -1.0, 1.0)); let c = vw.tvp * vec4f(p, 1.0); var s = 1.0; if (c.w > 0.02) { let k = c.xy / c.w; if (all(abs(k) < vec2f(0.99))) { let sz = vec2f(textureDimensions(shad)); let z = 0.05 / max(textureLoad(shad, vec2i((k * vec2f(0.5, -0.5) + 0.5) * sz), 0), 1e-5); s = smoothstep(0.12, 0.02, c.w - z); } } return s * vw.torch.w * beam(q) / (r * r + 0.05); }
const QQ = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
struct AO { @builtin(position) pos: vec4f, @location(0) q: vec2f, @location(1) c: vec4f }
@vertex fn vs_alive(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> AO {
  EYE = vw.eye.xyz; let q = alive[ii]; let s = scene_alive(q, vi / 6u, q.count, vw.misc.w); let c = QQ[vi % 6u]; var a = s.a; var b = s.b; if (dot(b, b) < 1e-12) { let l = length(a); let f = normalize(s.p - vw.eye.xyz); let x = normalize(cross(f, vw.up.xyz)); a = x * l; b = cross(x, f) * l; }
  var o: AO; o.pos = vw.vp * vec4f(s.p + a * c.x + b * c.y, 1.0); if (s.lift > 0.0) { o.pos.z *= o.pos.w / max(o.pos.w - s.lift, 0.03); } o.q = c; let r = distance(s.p, vw.eye.xyz); let k = s.alpha * smoothstep(0.12, 0.6, r) * exp(-vw.fog.w * r); var L = s.glow; if (max(s.body.x, max(s.body.y, s.body.z)) > 0.0) { L += s.body * (vw.torch.rgb * torchOn(s.p) * 0.08 + s.sky); }
  o.c = vec4f(L * k, k * s.cover); return o;
}
@fragment fn fs_alive(v: AO) -> @location(0) vec4f { let r2 = dot(v.q, v.q); if (r2 > 1.0) { discard; } return v.c * ((exp(-r2 * 4.2) - 0.015) / 0.985); }
struct LO { @invariant @builtin(position) pos: vec4f, @location(0) q: vec2f, @location(1) alb: vec4f, @location(2) n: vec4f, @location(3) irr: vec4f, @location(4) p: vec4f, @location(5) @interpolate(flat) x: vec4f, @location(6) @interpolate(flat) y: vec4f }
fn many(q: Alive) -> f32 { let d = max(distance(q.pos, vw.eye.xyz) - max(q.size.x, q.size.z), 0.5); return min(1.0, pow(max(q.par.w, 4.0) / d, 1.3)); }
@vertex fn vs_leaf(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> LO {
  let q = tufts[ii]; let s = scene_leaf(q, vi / 6u, q.count, vw.misc.w); let c = QQ[vi % 6u]; var o: LO; let r = distance(s.p, vw.eye.xyz); let wide = max(1.0 / sqrt(many(q)), vw.px.z * r * 0.6 / max(length(s.a), 1e-5)); let p = s.p + s.a * c.x * min(wide, 6.0) + s.b * c.y; o.pos = vw.vp * vec4f(p, 1.0); o.q = c; var n = normalize(s.n); var fl = 1.0; if (dot(n, vw.eye.xyz - p) < 0.0) { n = -n; fl = -1.0; }
  var irr = scene_sky(vec3f(0.0, 1.0, 0.0)) * 3.14159 * (0.5 + 0.5 * abs(n.y)) * s.open; irr += scene_lit(s.p, n, vw.misc.w);
  o.alb = vec4f(s.alb, s.rough); o.n = vec4f(n, s.thru); o.irr = vec4f(irr, r); o.p = vec4f(p, s.open); let id = h33(vec3f(f32(q.seed % 9973u), f32(vi / 6u), 7.0)).x; o.x = vec4f(s.a, fl * id + select(0.0, -0.001, fl < 0.0)); o.y = vec4f(s.b, 0.0); return o;
}
// the outline of a blade: a little uneven, on some leaves nibbled or torn
fn inleaf(v: LO) -> bool { let q = v.q; let w = (1.0 - q.y * q.y) * 0.9 + 0.08; let id = abs(v.x.w); let la = length(v.x.xyz); if (la < 0.012 || v.irr.w * vw.px.z > la * 0.2) { return abs(q.x) < w; }
  let lb = length(v.y.xyz); let e = gn(vec3f(q.y * lb / la * 2.3, select(0.0, 5.0, q.x > 0.0), id * 90.0)); if (abs(q.x) > w * (0.95 + 0.16 * e)) { return false; }
  if (id > 0.80) { let g = gn(vec3f(q.x * 2.6, q.y * lb / la * 2.6, id * 300.0)); if (g > 0.40 - 0.10 * abs(q.x)) { return false; } } return true; }
@fragment fn fs_leaf_solid(v: LO) { if (!inleaf(v)) { discard; } }
struct FO { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }
// a leaf from near: midrib and side veins, the skin arched between them, a fold along the middle, blotches, brown edges; and the flecks of sun that fall through the leaves above
@fragment fn fs_leaf(v: LO) -> FO { if (!inleaf(v)) { discard; } var o: FO; let id = abs(v.x.w); let fl = select(1.0, -1.0, v.x.w < 0.0); let la = length(v.x.xyz); let lb = length(v.y.xyz); let A = v.x.xyz / max(la, 1e-6); let B = v.y.xyz / max(lb, 1e-6); let X = v.q.x * la; let Y = v.q.y * lb; let px = v.irr.w * vw.px.z;
  var n = normalize(v.n.xyz) + fl * (A * v.q.x * 0.34 + B * v.q.y * (0.34 * fract(id * 7.3) - 0.06)); var alb = v.alb.rgb; var rough = v.alb.w; var thru = v.n.w; let near = sat(1.6 - px / max(la, 1e-5) * 5.0) * smoothstep(0.004, 0.012, la);
  if (near > 0.01) { let rib = smoothstep(1.0, 0.35, abs(X) / max(0.0009 + 0.028 * la, px * 0.7)) * near; let per = clamp(la * 0.30, 0.004, 0.022); let ph = (Y - abs(X) * 0.85) / per + id * 13.0 + 0.35 * sin(Y / per * 0.37 + id * 40.0); let k = sat(1.8 - px / per * 6.0) * near; let tri = abs(fract(ph) - 0.5) * 2.0; let vein = smoothstep(0.80, 0.98, tri) * k; let fine = gn(vec3f(X / per * 2.7, Y / per * 2.7, id * 77.0)) * sat(1.5 - px / per * 12.0);
    n += fl * (B - A * sign(X) * 0.6) * sin(ph * 6.2832) * -0.13 * k - fl * A * sign(X) * rib * 0.5 + (A * fine + B * gn(vec3f(Y / per * 2.1, X / per * 2.1, id * 31.0))) * 0.10 * near;
    let blot = gn(vec3f(X * 22.0, Y * 13.0, id * 55.0)); alb *= 1.0 + 0.30 * blot * near + 0.14 * fine; alb = mix(alb, alb * 1.45 + vec3f(0.018, 0.024, 0.006), sat(rib * 0.75 + vein * 0.32)); thru *= 1.0 - 0.6 * sat(rib + vein * 0.55); rough = clamp(rough * (1.0 + 0.45 * blot + 0.25 * fine) + 0.05 * near, 0.18, 1.0);
    let edge = max(smoothstep(0.62, 1.05, abs(v.q.x) / ((1.0 - v.q.y * v.q.y) * 0.9 + 0.08) + 0.35 * blot), smoothstep(0.55, 1.0, v.q.y + 0.5 * blot)) * smoothstep(0.55, 0.95, fract(id * 17.0)); let brown = vec3f(0.115, 0.062, 0.024); alb = mix(alb, brown, edge * 0.8 * near); let spot = smoothstep(0.30, 0.42, gn(vec3f(X * 60.0, Y * 60.0, id * 21.0))) * step(0.7, fract(id * 29.0)) * near; alb = mix(alb, brown * 0.7, spot * 0.75); thru *= 1.0 - 0.5 * max(edge, spot); }
  n = normalize(n); var irr = v.irr.rgb; for (var i = 0u; i < min(fld.cnt.y, 4u); i++) { let l = lights[i]; if (l.kind == 3u) { let c = dot(n, -l.dir); let u = v.p.xyz - l.dir * dot(v.p.xyz, l.dir); let f = gn(u * 2.3 + 3.0) * 0.75 + gn(u * 7.1) * 0.35; let t = (1.0 - 2.0 * v.p.w) * 0.42; irr += l.color * (max(c, 0.0) + max(-c, 0.0) * thru) * mix(smoothstep(t - 0.09, t + 0.09, f), 1.0, smoothstep(0.85, 1.0, v.p.w)); } }
  o.a = vec4f(alb, 1.0); o.b = vec4f(n, rough); o.c = vec4f(irr, v.irr.w); o.d = vec4f(-1.0, thru, 1.0, 1.0); return o; }
