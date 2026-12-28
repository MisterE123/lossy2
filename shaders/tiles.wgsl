// Which solids can matter to each small square of the picture, asked once for all its pixels
struct View { vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f, misc: vec4f, fog: vec4f, haze: vec4f }
@group(1) @binding(0) var<uniform> vw: View;
@group(1) @binding(1) var ga: texture_2d<f32>;
@group(1) @binding(2) var gc: texture_2d<f32>;
@group(1) @binding(3) var<storage, read_write> tl: array<u32>;
@compute @workgroup_size(8, 8) fn tiles(@builtin(global_invocation_id) g: vec3u) {
  let sz = textureDimensions(ga); let nt = (sz + 7u) / 8u; if (any(g.xy >= nt)) { return; } let at = (g.x + g.y * nt.x) * 64u; var lo = vec3f(1e9); var hi = vec3f(-1e9);
  for (var i = 0u; i < 64u; i++) { let c = g.xy * 8u + vec2u(i & 7u, i >> 3u); if (any(c >= sz)) { continue; } let w = textureLoad(ga, c, 0).w; if (w <= 0.004) { continue; } let r = textureLoad(gc, c, 0).w / w; if (r > max(vw.px.w, vw.fwd.w) * 1.02) { continue; }
    let q = (vec2f(c) + 0.5) * vw.px.xy * 2.0 - 1.0; let p = vw.eye.xyz + normalize(vw.fwd.xyz + vw.right.xyz * q.x * vw.right.w - vw.up.xyz * q.y * vw.up.w) * r; lo = min(lo, p); hi = max(hi, p); }
  // the light that comes to the rock round this square, over a circle as wide as nine hundredths of the picture is high: the air before it is lit by that, too (roundAt in shade.wgsl)
  { var e = vec3f(0.0); var m = 0.0; for (var i = 0; i < 32; i++) { let a = f32(i) * 2.399963; let q = clamp(vec2i(g.xy * 8u + 4u) + vec2i(vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / 32.0) * 0.045 * f32(sz.y)), vec2i(0), vec2i(sz) - 1); let w = textureLoad(ga, q, 0).w; if (w > 0.004) { e += textureLoad(gc, q, 0).rgb / w; m += 1.0; } } e = min(e / max(m, 1.0), vec3f(6.0e4)); let k = nt.x * nt.y * 64u + (g.x + g.y * nt.x) * 2u; tl[k] = pack2x16float(e.xy); tl[k + 1u] = pack2x16float(vec2f(e.z, 0.0)); }
  tl[at] = 0xffffffffu; /* the last place of a square says whether something grown is near it (or may be): far off nothing else is asked for */ tl[at + 63u] = 1u; if (lo.x > 1e8) { tl[at] = 0u; tl[at + 63u] = 0u; return; } let mid = (lo + hi) * 0.5; let half = length(hi - lo) * 0.5; lo -= 0.11 + REACH_; hi += 0.11 + REACH_; let c = vec3i(floor((lo + hi) * 0.5 / CS)); let q0 = vec3f(c) * CS; if (any(lo < q0 - 1.4) || any(hi > q0 + CS + 1.4)) { return; }
  let l = c - fld.org.xyz; if (any(l < vec3i(0)) || any(l >= vec3i(fld.dim.xyz))) { return; } let cv = cellv[u32(l.x) + fld.dim.x * (u32(l.y) + fld.dim.y * u32(l.z))]; var n = 0u; var grown = 0u;
  for (var i = 0u; i < cv.y; i++) { let k = idx[cv.x + i]; if (all(hi > prims[k].lo) && all(lo < prims[k].hi)) { /* its box comes near: does it? A grown body is asked by its box alone, a cut (op 3) counts everywhere */ if (prims[k].op != 3u && prims[k].kind != 19u) { let e = sdPrim(prims[k], mid); if (e > (half + 0.11 + REACH_ + select(prims[k].blend, 0.0, prims[k].op == 2u)) * 1.35) { continue; } } if (n >= 62u) { return; } n++; tl[at + n] = k; if (prims[k].kind == 19u) { grown = 1u; } } } tl[at] = n; tl[at + 63u] = grown;
}
