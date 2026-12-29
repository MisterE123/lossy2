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
fn drift(p: vec3f) -> vec2f { if (du.org.w == 0) { return vec2f(0.0); } let q = p.xz / 0.08 - 0.5; let c0 = vec2i(floor(q)); let f = q - floor(q); if (any(c0 <= du.org.xy) || any(c0 >= du.org.xy + 254)) { return vec2f(0.0); } var o = vec2f(0.0); for (var i = 0; i < 4; i++) { let e = vec2i(i & 1, i >> 1); let c = c0 + e; let k = u32(c.x & 255) + 256u * u32(c.y & 255); let b = db[k]; if (b.w < 0.5 || b.z != f32(((c.x >> 8u) & 4095) + 4096 * ((c.y >> 8u) & 4095) + 1) || abs(b.y + dv[k].x - p.y) > 0.25) { continue; } let w = mix(1.0 - f, f, vec2f(e)); o += dv[k].yz * w.x * w.y; } return o; }
// this pixel only shows its splats as yet: its surface is still being looked for (shade.wgsl, known)
fn unsure(q: vec2i, far: f32) -> bool { return far > 0.0 && (textureLoad(off, q, 0).x & 1u) == 1u; }
// looked at in this very picture? What is only remembered shows the same point again and again: taken for news each time, it would drive out all that had been gathered between the points, and every edge and crack falls into grains while one walks
fn fresh(q: vec2i, far: f32) -> bool { return far <= 0.0 || (textureLoad(off, q, 0).x & 0x10000u) != 0u; }
fn spot(q: vec2i, far: f32) -> vec2f { if (far < 0.0) { return wu.j.xy; } return unpack2x16snorm(textureLoad(off, q, 0).x) * 2.0; }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
// a number that is none (0/0 somewhere in the light) must never get into the memory of the picture: it would spread and stay
fn sane(c: vec3f) -> vec3f { let b = bitcast<vec3u>(c) & vec3u(0x7f800000u); return select(c, vec3f(0.0), b == vec3u(0x7f800000u)); }
fn tame(c0: vec3f) -> vec3f { let c = min(max(sane(c0), vec3f(0.0)), vec3f(6.0e4)); let q = c * max(ex[0], 0.01); let v = q / (1.0 + dot(q, vec3f(0.25, 0.5, 0.25))); return vec3f(dot(v, vec3f(0.25, 0.5, 0.25)), 0.5 * (v.x - v.z), dot(v, vec3f(-0.25, 0.5, -0.25))); }
fn wild(y: vec3f) -> vec3f { let v = max(vec3f(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z), vec3f(0.0)); return v / max(1.0 - y.x, 0.02) / max(ex[0], 0.01); }
var<private> pastRange: vec2f;
fn before(uv: vec2f, sz: vec2f) -> vec3f { let q = uv * sz; let c = floor(q - 0.5) + 0.5; let f = q - c; let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f); let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f); let w = w1 + w2; let a = (c - 1.0) / sz; let b = (c + w2 / w) / sz; let e = (c + 2.0) / sz;
  let k0 = w.x * w0.y; let k1 = w0.x * w.y; let k2 = w.x * w.y; let k3 = w3.x * w.y; let k4 = w.x * w3.y; let t0 = tame(textureSampleLevel(old, smp, vec2f(b.x, a.y), 0.0).rgb); let t1 = tame(textureSampleLevel(old, smp, vec2f(a.x, b.y), 0.0).rgb); let t2 = tame(textureSampleLevel(old, smp, b, 0.0).rgb); let t3 = tame(textureSampleLevel(old, smp, vec2f(e.x, b.y), 0.0).rgb); let t4 = tame(textureSampleLevel(old, smp, vec2f(b.x, e.y), 0.0).rgb);
  // never lighter or darker than what lies there, or dark cracks get a light hem that grows from picture to picture
  pastRange = vec2f(min(min(min(t0.x, t1.x), min(t3.x, t4.x)), t2.x),
                    max(max(max(t0.x, t1.x), max(t3.x, t4.x)), t2.x));
  return clamp((t0 * k0 + t1 * k1 + t2 * k2 + t3 * k3 + t4 * k4) / (k0 + k1 + k2 + k3 + k4), min(min(min(t0, t1), min(t3, t4)), t2), max(max(max(t0, t1), max(t3, t4)), t2)); }
// Negative distances below the 3 cm sheet clip are refracted views.
// Their half exponent tags the crossing, the fraction gives apparent depth.
fn throughIce(w: f32) -> bool { return w < 0.0 && w > -0.016; }
fn historyDepth(w: f32) -> f32 {
  if (!throughIce(w)) { return abs(w); }
  return f32(pack2x16float(vec2f(-w,0.0)) & 1023u) * (12.0 / 1024.0);
}
// the picture that comes in may be coarser than the one that goes out: every look is laid down where it was really taken, and what one look does not say the next ones do
@fragment fn taa(@builtin(position) fp: vec4f) -> @location(0) vec4f {
  let sz = vec2f(textureDimensions(now)); let full = vec2f(textureDimensions(old)); let up = full / sz; let L = fp.xy / up; let c0 = clamp(vec2i(L), vec2i(0), vec2i(sz) - 1); let c = clamp(vec2i(floor(L - spot(c0, textureLoad(now, c0, 0).w))), vec2i(0), vec2i(sz) - 1); var m1 = vec3f(0.0); var m2 = vec3f(0.0); let ow0 = textureLoad(now, c, 0).w; var near = historyDepth(ow0); let own = near; var fine = vec4f(0.0); var soft = vec4f(0.0); var best = 0.0; var sure = 0.0; var mw = 0.0; var news = 0.0;
  for (var i = 0; i < 9; i++) { let q = clamp(c + vec2i(i % 3 - 1, i / 3 - 1), vec2i(0), vec2i(sz) - 1); let t = textureLoad(now, q, 0); let y = tame(t.rgb); near = min(near, historyDepth(t.w)); let o = vec2f(q) + 0.5 + spot(q, t.w) - L; let d2 = dot(o, o); /* those that are found speak for the others: else sharp and soft pixels lie mixed like sand while a place is being looked at */ let new_ = fresh(q, t.w); let see = select(select(0.25, 1.0, new_), 0.004, unsure(q, t.w)); let a = exp(-dot(o * up, o * up) * 2.2) * see; fine += vec4f(y, 1.0) * a; best = max(best, a / see * min(see * 4.0, 1.0)); let b = exp(-d2 * 2.2); soft += vec4f(y, 1.0) * b * see; sure = max(sure, b * min(see * 4.0, 1.0)); if (new_) { news = max(news, b * see); } /* what lies round this very place, not round the coarse pixel it falls into: else the bounds step from one coarse pixel to the next, and in a quick turn the picture falls into blocks */ let g = exp(-d2 * 0.9); m1 += y * g; m2 += y * y * g; mw += g; }
  let saved = select(own, ow0, throughIce(ow0));
  let plain = vec4f(sane(wild(soft.rgb / soft.w)), saved); if (wu.fwd.w < 0.5) { return plain; } let sharp = mix(soft.rgb / soft.w, fine.rgb / max(fine.w, 1e-4), smoothstep(0.02, 0.2, best)); m1 /= mw; /* how far the past may differ from what is seen now. Where nothing new is seen, only points that are remembered, there may lie between them what they do not show: a crack finer than their spacing */ let sd = sqrt(max(m2 / mw - m1 * m1, vec3f(0.0))) * mix(2.8, 1.25, smoothstep(0.05, 0.4, news)) + vec3f(0.0005);
  let q = fp.xy / full * 2.0 - 1.0; let d = normalize(wu.fwd.xyz + wu.right.xyz * q.x * wu.right.w - wu.up.xyz * q.y * wu.up.w); var at = wu.eye.xyz + d * select(near, own, throughIce(ow0)); var goes = 0.0; if (ow0 < 0.0 && !throughIce(ow0)) { let v = drift(wu.eye.xyz + d * own); goes = length(v); at -= vec3f(v.x, 0.0, v.y) * wu.eye.w; } let k = wu.pvp * vec4f(at, 1.0); if (k.w < 0.02) { return plain; } let uv = k.xy / k.w * vec2f(0.5, -0.5) + 0.5; if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return plain; }
  // something nearer stood there a picture ago: what was seen then belongs to it, and has nothing to say about what has come out from behind it
  let e2 = (uv * 2.0 - 1.0) * vec2f(wu.right.w, wu.up.w); let should = k.w * sqrt(1.0 + dot(e2, e2)); let oldW = textureLoad(old, vec2i(uv * full), 0).w;
  let was = historyDepth(oldW);
  if (throughIce(ow0) != throughIce(oldW)) { return plain; }
  if (throughIce(ow0)) {
    let tags = pack2x16float(-vec2f(ow0, oldW));
    if (((tags ^ (tags >> 16u)) & 0x7c00u) != 0u || abs(was - should) > 0.035 + should * 0.025) { return plain; }
  }
  if (ow0 > 0.0 && was < should * 0.94 - 0.03) { return plain; }
  let previous = before(uv, full); var h = previous; let o = h - m1; let u = max(max(abs(o.x) / sd.x, abs(o.y) / sd.y), abs(o.z) / sd.z); if (u > 1.0) { h = m1 + o / u; } /* the less the past agrees, the less may single looks stand alone: then the soft mean of those around has the say, until there are enough of them again */ let lost = smoothstep(1.0, 2.5, u); let mine = mix(sharp, soft.rgb / soft.w, lost); let moved = length((uv - fp.xy / full) * full);
  // a remembered surface shows the same point several times running: while the eye stands still it must not count for as much each time, or the picture would swim
  let ow = textureLoad(now, c, 0).w; let known = mix(0.05, 1.0, smoothstep(0.10, 0.5, news)); let held = ow > 0.0 && any(abs(spot(c, ow) - wu.j.xy) > vec2f(0.001)); let much = mix(0.09, 0.16, clamp(moved * 0.25, 0.0, 1.0)) * select(1.0, mix(0.45, known, clamp(moved * 2.0, 0.0, 1.0)), held) * clamp(best * 1.5, 0.12, 1.0) * /* and if none is found yet, what was seen here before still holds */ mix(0.4, 1.0, smoothstep(0.004, 0.10, sure)) * mix(1.0, 2.2, lost);
  // ripples are somewhere else in every picture: gathered for long they would become a fog
  var result = mix(h, mine, min(much * select(1.0, mix(3.2, 2.2, smoothstep(0.1, 0.4, goes)), ow < 0.0), 1.0));
  // On the same rock, keep all the contrast already present around the
  // reprojected point. A broad change, e.g. the torch passing over a ledge,
  // has support in the present neighbourhood. Only isolated new extremes
  // need more than one look to establish.
  if (ow > 0.0 && abs(was - should) < 0.025 + 0.035 * should) {
    let margin = 0.001 + 0.08 * previous.x * (1.0 - previous.x);
    let lo = min(pastRange.x, m1.x) - margin;
    let hi = max(pastRange.y, m1.x) + margin;
    let excess = abs(result.x - clamp(result.x, lo, hi));
    let change = max(abs(result.x - previous.x), 1e-5);
    result = mix(result, previous, 0.84 * clamp(excess / change, 0.0, 1.0));
  }
  return vec4f(sane(wild(result)), saved);
}
