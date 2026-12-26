// Many looks at the same thing, each a fraction of a pixel apart, gathered into one steady picture
struct Was { pvp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f, j: vec4f } // j: where inside its pixel this look was taken (-0.5..0.5)
@group(0) @binding(0) var now: texture_2d<f32>;
@group(0) @binding(1) var old: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
@group(0) @binding(3) var<uniform> wu: Was;
@group(0) @binding(4) var<storage, read> ex: array<f32, 4>;
// where in its pixel each look was taken : wu.j, or for a surface that is remembered wherever it lies now
@group(0) @binding(5) var off: texture_2d<u32>;
// the moving water (wave.wgsl): what is drawn on it was somewhere else a picture ago, and is looked for there
struct Drift { org: vec4i, at: vec4f }
@group(0) @binding(6) var<uniform> du: Drift;
@group(0) @binding(7) var<storage, read> dv: array<vec4f>;
@group(0) @binding(8) var<storage, read> db: array<vec4f>;
fn drift(p: vec3f) -> vec2f { if (du.org.w == 0) { return vec2f(0.0); } let q = p.xz / 0.08 - 0.5; let c0 = vec2i(floor(q)); let f = q - floor(q); if (any(c0 <= du.org.xy) || any(c0 >= du.org.xy + 254)) { return vec2f(0.0); } var o = vec2f(0.0); for (var i = 0; i < 4; i++) { let e = vec2i(i & 1, i >> 1); let c = c0 + e; let k = u32(c.x & 255) + 256u * u32(c.y & 255); let b = db[k]; if (b.w < 0.5 || bitcast<u32>(b.z) != ((u32(c.x) & 0xffffu) | (u32(c.y) << 16u)) || abs(b.y + dv[k].x - p.y) > 0.25) { continue; } let w = mix(1.0 - f, f, vec2f(e)); o += dv[k].yz * w.x * w.y; } return o; }
// this pixel only shows its splats as yet: its surface is still being looked for (shade.wgsl, known)
fn unsure(q: vec2i, far: f32) -> bool { return far > 0.0 && (textureLoad(off, q, 0).x & 1u) == 1u; }
fn spot(q: vec2i, far: f32) -> vec2f { if (far < 0.0) { return wu.j.xy; } return unpack2x16snorm(textureLoad(off, q, 0).x) * 2.0; }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
// a number that is none (0/0 somewhere in the light) must never get into the memory of the picture: it would spread and stay
fn sane(c: vec3f) -> vec3f { let b = bitcast<vec3u>(c) & vec3u(0x7f800000u); return select(c, vec3f(0.0), b == vec3u(0x7f800000u)); }
fn tame(c0: vec3f) -> vec3f { let c = min(max(sane(c0), vec3f(0.0)), vec3f(6.0e4)); let q = c * max(ex[0], 0.01); let v = q / (1.0 + dot(q, vec3f(0.25, 0.5, 0.25))); return vec3f(dot(v, vec3f(0.25, 0.5, 0.25)), 0.5 * (v.x - v.z), dot(v, vec3f(-0.25, 0.5, -0.25))); }
fn wild(y: vec3f) -> vec3f { let v = max(vec3f(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z), vec3f(0.0)); return v / max(1.0 - y.x, 0.02) / max(ex[0], 0.01); }
fn before(uv: vec2f, sz: vec2f) -> vec3f { let q = uv * sz; let c = floor(q - 0.5) + 0.5; let f = q - c; let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f); let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f); let w = w1 + w2; let a = (c - 1.0) / sz; let b = (c + w2 / w) / sz; let e = (c + 2.0) / sz;
  var s = vec4f(0.0); let k0 = w.x * w0.y; let k1 = w0.x * w.y; let k2 = w.x * w.y; let k3 = w3.x * w.y; let k4 = w.x * w3.y; s += vec4f(tame(textureSampleLevel(old, smp, vec2f(b.x, a.y), 0.0).rgb), 1.0) * k0 + vec4f(tame(textureSampleLevel(old, smp, vec2f(a.x, b.y), 0.0).rgb), 1.0) * k1 + vec4f(tame(textureSampleLevel(old, smp, b, 0.0).rgb), 1.0) * k2 + vec4f(tame(textureSampleLevel(old, smp, vec2f(e.x, b.y), 0.0).rgb), 1.0) * k3 + vec4f(tame(textureSampleLevel(old, smp, vec2f(b.x, e.y), 0.0).rgb), 1.0) * k4; return s.rgb / s.w; }
// the picture that comes in may be coarser than the one that goes out: every look is laid down where it was really taken, and what one look does not say the next ones do
@fragment fn taa(@builtin(position) fp: vec4f) -> @location(0) vec4f {
  let sz = vec2f(textureDimensions(now)); let full = vec2f(textureDimensions(old)); let up = full / sz; let L = fp.xy / up; let c0 = clamp(vec2i(L), vec2i(0), vec2i(sz) - 1); let c = clamp(vec2i(floor(L - spot(c0, textureLoad(now, c0, 0).w))), vec2i(0), vec2i(sz) - 1); var m1 = vec3f(0.0); var m2 = vec3f(0.0); var near = abs(textureLoad(now, c, 0).w); let own = near; var fine = vec4f(0.0); var soft = vec4f(0.0); var best = 0.0; var sure = 0.0;
  for (var i = 0; i < 9; i++) { let q = clamp(c + vec2i(i % 3 - 1, i / 3 - 1), vec2i(0), vec2i(sz) - 1); let t = textureLoad(now, q, 0); let y = tame(t.rgb); m1 += y; m2 += y * y; near = min(near, abs(t.w)); let o = vec2f(q) + 0.5 + spot(q, t.w) - L; let d2 = dot(o, o); /* those that are found speak for the others: else sharp and soft pixels lie mixed like sand while a place is being looked at */ let see = select(1.0, 0.03, unsure(q, t.w)); let a = exp(-dot(o * up, o * up) * 2.2) * see; fine += vec4f(y, 1.0) * a; best = max(best, a); let b = exp(-d2 * 2.2); soft += vec4f(y, 1.0) * b * see; sure = max(sure, b * see); }
  let plain = vec4f(sane(wild(soft.rgb / soft.w)), own); if (wu.fwd.w < 0.5) { return plain; } let mine = mix(soft.rgb / soft.w, fine.rgb / max(fine.w, 1e-4), smoothstep(0.02, 0.2, best)); m1 /= 9.0; let sd = sqrt(max(m2 / 9.0 - m1 * m1, vec3f(0.0))) * 1.25 + vec3f(0.0005);
  let q = fp.xy / full * 2.0 - 1.0; let d = normalize(wu.fwd.xyz + wu.right.xyz * q.x * wu.right.w - wu.up.xyz * q.y * wu.up.w); var at = wu.eye.xyz + d * near; var goes = 0.0; if (textureLoad(now, c, 0).w < 0.0) { let v = drift(wu.eye.xyz + d * own); goes = length(v); at -= vec3f(v.x, 0.0, v.y) * wu.eye.w; } let k = wu.pvp * vec4f(at, 1.0); if (k.w < 0.02) { return plain; } let uv = k.xy / k.w * vec2f(0.5, -0.5) + 0.5; if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return plain; }
  var h = before(uv, full); let o = h - m1; let u = max(max(abs(o.x) / sd.x, abs(o.y) / sd.y), abs(o.z) / sd.z); if (u > 1.0) { h = m1 + o / u; } let moved = length((uv - fp.xy / full) * full); 
  // a remembered surface shows the same point several times running: while the eye stands still it must not count for as much each time, or the picture would swim
  let ow = textureLoad(now, c, 0).w; let held = ow > 0.0 && any(abs(spot(c, ow) - wu.j.xy) > vec2f(0.001)); let much = mix(0.09, 0.16, clamp(moved * 0.25, 0.0, 1.0)) * select(1.0, mix(0.45, 1.0, clamp(moved * 2.0, 0.0, 1.0)), held) * clamp(best * 1.5, 0.12, 1.0) * /* and if none is found yet, what was seen here before still holds */ mix(0.4, 1.0, smoothstep(0.03, 0.15, sure));
  // ripples are somewhere else in every picture: gathered for long they would become a fog
  return vec4f(sane(wild(mix(h, mine, min(much * select(1.0, mix(3.2, 2.2, smoothstep(0.1, 0.4, goes)), ow < 0.0), 1.0)))), abs(own));
}
