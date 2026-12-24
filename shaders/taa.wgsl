// Many looks at the same thing, each a fraction of a pixel apart, gathered into one steady picture
struct Was { pvp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f }
@group(0) @binding(0) var now: texture_2d<f32>;
@group(0) @binding(1) var old: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
@group(0) @binding(3) var<uniform> wu: Was;
@group(0) @binding(4) var<storage, read> ex: array<f32, 4>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
fn tame(c: vec3f) -> vec3f { let q = c * max(ex[0], 0.01); let v = q / (1.0 + dot(q, vec3f(0.25, 0.5, 0.25))); return vec3f(dot(v, vec3f(0.25, 0.5, 0.25)), 0.5 * (v.x - v.z), dot(v, vec3f(-0.25, 0.5, -0.25))); }
fn wild(y: vec3f) -> vec3f { let v = max(vec3f(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z), vec3f(0.0)); return v / max(1.0 - y.x, 0.02) / max(ex[0], 0.01); }
fn before(uv: vec2f, sz: vec2f) -> vec3f { let q = uv * sz; let c = floor(q - 0.5) + 0.5; let f = q - c; let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f); let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f); let w = w1 + w2; let a = (c - 1.0) / sz; let b = (c + w2 / w) / sz; let e = (c + 2.0) / sz;
  var s = vec4f(0.0); let k0 = w.x * w0.y; let k1 = w0.x * w.y; let k2 = w.x * w.y; let k3 = w3.x * w.y; let k4 = w.x * w3.y; s += vec4f(tame(textureSampleLevel(old, smp, vec2f(b.x, a.y), 0.0).rgb), 1.0) * k0 + vec4f(tame(textureSampleLevel(old, smp, vec2f(a.x, b.y), 0.0).rgb), 1.0) * k1 + vec4f(tame(textureSampleLevel(old, smp, b, 0.0).rgb), 1.0) * k2 + vec4f(tame(textureSampleLevel(old, smp, vec2f(e.x, b.y), 0.0).rgb), 1.0) * k3 + vec4f(tame(textureSampleLevel(old, smp, vec2f(b.x, e.y), 0.0).rgb), 1.0) * k4; return s.rgb / s.w; }
@fragment fn taa(@builtin(position) fp: vec4f) -> @location(0) vec4f {
  let sz = vec2i(textureDimensions(now)); let c = vec2i(fp.xy); let me = textureLoad(now, c, 0); var m1 = vec3f(0.0); var m2 = vec3f(0.0); var near = me.w; let mine = tame(me.rgb);
  for (var i = 0; i < 9; i++) { let t = textureLoad(now, clamp(c + vec2i(i % 3 - 1, i / 3 - 1), vec2i(0), sz - 1), 0); let y = tame(t.rgb); m1 += y; m2 += y * y; near = min(near, t.w); }
  if (wu.fwd.w < 0.5) { return me; } m1 /= 9.0; let sd = sqrt(max(m2 / 9.0 - m1 * m1, vec3f(0.0))) * 1.25 + vec3f(0.0005);
  let q = fp.xy / vec2f(sz) * 2.0 - 1.0; let d = normalize(wu.fwd.xyz + wu.right.xyz * q.x * wu.right.w - wu.up.xyz * q.y * wu.up.w); let k = wu.pvp * vec4f(wu.eye.xyz + d * near, 1.0); if (k.w < 0.02) { return me; } let uv = k.xy / k.w * vec2f(0.5, -0.5) + 0.5; if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return me; }
  var h = before(uv, vec2f(sz)); let o = h - m1; let u = max(max(abs(o.x) / sd.x, abs(o.y) / sd.y), abs(o.z) / sd.z); if (u > 1.0) { h = m1 + o / u; } let moved = length((uv - fp.xy / vec2f(sz)) * vec2f(sz)); return vec4f(wild(mix(h, mine, mix(0.07, 0.14, clamp(moved * 0.25, 0.0, 1.0)))), me.w);
}
