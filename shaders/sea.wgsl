// The open sea among the caves (src/scenes/caverns_basin.rs), only there for scenes with grown bodies. waters[0] is that sea when it lies near; its shore is a table of half widths round its middle (field.wgsl, seaOff).
// Day comes only by way of the air over it: a fog that glows evenly, without sun or edge. How much of it lies along a line of sight is worked out from the shore alone, so no ray has to be marched for it, and a line that never comes out over the water stays as black as it is in all caves.
// how much has been taken from the light after so many metres of that air. It lies thin round the eye and closes in farther off: after 30 m a third is left, after 40 m a seventh, after 50 m a thirtieth, and at 62 m nothing: rock is made no farther than that (Engine), and nobody may see where it ends. No steeper than that: with the fifth power of the way, what stood seven metres behind the edge of a rock was all but gone, and the rock looked cut off there
fn seaTau(r: f32) -> f32 { let q = r / 36.5; return 0.016 * r + q * q * q; }
// and some 25 m up the cliffs go into cloud: so much more of it lies there on each metre. It is added for itself. Counted as a longer way it went into the power above, and a stack was gone within three metres of its height
fn seaLid(y: f32) -> f32 { return 0.24 * smoothstep(11.0, 34.0, y); }
// what shines out of the fog where it is thick
const SEA_DAY = vec3f(0.60, 0.68, 0.71);
// what comes up again out of the water, as part of what falls into it (clear green water over sand)
const SEA_BODY = vec3f(0.012, 0.060, 0.052);
fn seaHere() -> bool { let w = waters[0]; return w.flow > 1.0 && w.mask.x > 0u && w.mask.z == 0u; }
// the fog in one place, off metres from the cliffs (under 0: out on the water), y over the water: at the foot of a cliff half of the sky is missing
fn seaDay(off: f32, y: f32) -> vec3f { return SEA_DAY * mix(0.50, 1.0, smoothstep(3.0, -30.0, off)) * mix(0.80, 1.12, smoothstep(-2.0, 45.0, y)); }
// the light of the fog between o and T metres on, and (w) how much of what lies behind comes through
fn seaAir(o: vec3f, d: vec3f, T: f32) -> vec4f { let w = waters[0]; let far = min(T, 110.0); var a0 = seaOff(w, o.xz); if (a0 > 1.7 * far * length(d.xz) + 2.0) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  var tau = 0.0; var way = 0.0; var L = vec3f(0.0); var t0 = 0.0; for (var i = 1; i <= 10; i++) { let u = f32(i) * 0.1; let t = far * u * (0.35 + 0.65 * u); let a1 = seaOff(w, o.xz + d.xz * t); let lo = min(a0, a1); let hi = max(a0, a1);
    /* the piece of this step that lies over the water */ let f = select(sat(-lo / max(hi - lo, 1e-3)), 1.0, hi < 0.0); if (f > 0.0) { let was = seaTau(way); way += f * (t - t0); let k = seaTau(way) - was + f * (t - t0) * seaLid(o.y + d.y * 0.5 * (t + t0) - w.level); L += exp(-tau) * (1.0 - exp(-k)) * seaDay(min(0.5 * (a0 + a1), 0.0), o.y + d.y * 0.5 * (t + t0) - w.level); tau += k; } a0 = a1; t0 = t; }
  return vec4f(L, exp(-tau)); }
// the day over a place, looking straight up: all of it out on the water, less and less into the caves
fn seaUp(p: vec3f) -> vec3f { let w = waters[0]; let off = seaOff(w, p.xz); return seaDay(off, p.y - w.level) * exp(-max(off, 0.0) / 6.0); }
// where the sea lies from a place in its caves, and (w) the cosine of the cone round that way through which most of the day comes; 1: it lies all round
fn seaTo(p: vec3f) -> vec4f { let w = waters[0]; let off = seaOff(w, p.xz); if (off < 3.0) { return vec4f(0.0, 1.0, 0.0, 1.0); } let c = vec2f(bitcast<f32>(idx[w.mask.x - 1u]), bitcast<f32>(idx[w.mask.x])); let d = normalize(c - p.xz); let t = 14.0 / max(off, 6.0); return vec4f(d.x, 0.0, d.y, 1.0 / sqrt(1.0 + t * t)); }
// waves run into the caves and die there
fn calmed(x: vec2f) -> f32 { return exp(-max(seaOff(waters[0], x), 0.0) / 25.0); }
// For the stored light: all a ray brings that leaves o towards d and goes T metres. A ray that comes to the water from above goes on mirrored (fold, cast.wgsl), so T counts the way there and on from it
fn seaLook(o: vec3f, d: vec3f, T: f32, met: bool) -> vec3f { let l = waters[0].level; var L = vec3f(0.0); var k = vec3f(1.0); var p = o; var e = d; var far = T;
  if (o.y > l && d.y < -1e-3) { let t = (l - o.y) / d.y; if (t < T) { let a = seaAir(o, d, t); L = a.rgb; p = o + d * t; /* the sea is never flat: at a slant it mirrors less than a pane */ let F = 0.02 + 0.98 * pow(1.0 + max(d.y, -1.0), 5.0) * 0.72; L += a.w * (1.0 - F) * SEA_BODY * seaUp(p); k = vec3f(a.w * F); e.y = -d.y; far = T - t; } }
  else if (o.y < l) { /* the bed: what the water lets through, there and up */ let deep = l - o.y; if (d.y < 0.02) { return SEA_BODY * 2.0 * seaUp(o) * exp(-0.2 * deep); } let t = deep / d.y; k = 0.95 * exp(-vec3f(0.42, 0.075, 0.095) * min(t, 30.0)); if (t > T) { return vec3f(0.0); } }
  let a = seaAir(p, e, far); L += k * a.rgb; if (met) { let q = p + e * far; /* rock that others light in turn */ L += k * a.w * 0.22 * seaDay(0.0, q.y - l) * exp(-max(seaOff(waters[0], q.xz), 0.0) / 9.0); } return L; }
// What the sea does to the rock that it reaches. From below: a crust of brown and purple weed as far as it is hardly ever dry, a pale belt of shells, a black one of lichen that lives on the spray, and over that bare rock, bleached and streaked by rain where it stands under the open sky. Their edges are ragged and follow every hollow. In the caves, where the waves die, the belts lie closer together and fade out
fn tide(m0: Mat, p: vec3f, n: vec3f, rock: bool, sand: bool) -> Mat { let w = waters[0]; let y = p.y - w.level; var m = m0; if (!rock && !sand) { return m; } let off = seaOff(w, p.xz); if (off > 75.0) { return m; }
  if (sand) { /* what the waves have run over is dark and firm */ if (y > 1.2) { return m; } return wetten(m, 0.85 * smoothstep(0.55, 0.10, y + 0.12 * gn(p * vec3f(0.7, 0.0, 0.7)))); }
  let live = exp(-max(off - 4.0, 0.0) / 22.0); let s = mix(0.35, 1.0, live); let a = gn(p * vec3f(0.55, 0.3, 0.55) + 3.0); let b = gn(p * 2.1 + 7.0); let c = gn(p * 7.3); let d = gn(p * 27.0 + 1.0); let h = y / s + 0.26 * a + 0.16 * b + 0.07 * c;
  if (off < 6.0 && y > 0.6) { /* under the open sky: bleached, and black where the rain runs down */ let sky = smoothstep(6.0, 0.0, off) * smoothstep(0.6, 2.5, h); let run = gn(vec3f(p.x * 1.25, p.y * 0.05, p.z * 1.25)) + 0.55 * gn(vec3f(p.x * 3.7, p.y * 0.11, p.z * 3.7) + 5.0) + 0.25 * b + 0.15 * d; let g = dot(m.albedo, vec3f(0.3, 0.55, 0.15)); let pale = mix(vec3f(g), vec3f(0.40, 0.385, 0.35), 0.45) * (1.0 + 0.25 * c + 0.18 * d); m.albedo = mix(m.albedo, pale, sky * sat(0.55 + 0.5 * a)); let black = sky * smoothstep(0.10, 0.62, run + 0.25 * n.y) * 0.80; m.albedo = mix(m.albedo, vec3f(0.050, 0.050, 0.046) * (1.0 + 0.4 * d), black); m.rough = mix(m.rough, 0.85, sky * 0.6); }
  let on = smoothstep(75.0, 40.0, off); if (h > 1.9 || on <= 0.0) { return m; }
  let lichen = smoothstep(1.55, 0.95, h + 0.25 * c) * smoothstep(0.30, 0.55, h) * sat(0.75 + 0.6 * b) * live; m.albedo = mix(m.albedo, vec3f(0.036, 0.036, 0.033) * (1.0 + 0.5 * d), 0.88 * lichen * on);
  let shell = smoothstep(0.62, 0.42, h) * smoothstep(-0.10, 0.12, h) * smoothstep(-0.15, 0.35, c + 0.8 * d + 0.3 * b) * live; m.albedo = mix(m.albedo, vec3f(0.36, 0.33, 0.26) * (1.0 + 0.45 * gn(p * 90.0)), 0.80 * shell * on);
  let weed = smoothstep(0.22, -0.08, h + 0.10 * d); let kind = smoothstep(-0.25, 0.30, a + 0.5 * b + 0.35 * c - 0.35 * y); m.albedo = mix(m.albedo, mix(vec3f(0.085, 0.045, 0.043), vec3f(0.050, 0.058, 0.024), kind) * (1.0 + 0.6 * d + 0.3 * c), 0.90 * weed * on * mix(0.55, 1.0, live)); m.rough = mix(m.rough, 0.8, max(weed, shell) * on);
  /* the swell wets it again and again */ return wetten(m, 0.85 * smoothstep(0.75, 0.10, h) * on); }
