// The open sea among the caves (src/scenes/caverns_basin.rs), only there for scenes with grown bodies. waters[0] is that sea when it lies near; its shore is a table of half widths round its middle (field.wgsl, seaOff).
// Only distance in the glowing air counts. Keep some separation between
// the first few headlands, then close the view before the last loaded rock.
fn seaTau(r: f32) -> f32 {
  let q = r / 59.0;
  let veil = smoothstep(59.0, 70.0, r);
  return 0.0037 * r + q * q * q + 6.0 * veil * veil;
}
// Clearer at the foot of the cliff than in the cloud over its head.
fn seaLid(y: f32) -> f32 {
  return 0.004 * smoothstep(1.0, 9.0, y) + 0.16 * smoothstep(14.0, 34.0, y);
}
// what shines out of the fog where it is thick
const SEA_DAY = vec3f(0.60, 0.68, 0.71);
// what comes up again out of the water, as part of what falls into it (clear green water over sand)
const SEA_BODY = vec3f(0.012, 0.060, 0.052);
fn seaHere() -> bool { let w = waters[0]; return w.flow > 1.0 && w.mask.x > 0u && w.mask.z == 0u; }
// the fog in one place, off metres from the cliffs (under 0: out on the water), y over the water: at the foot of a cliff half of the sky is missing
fn seaDay(off: f32, y: f32) -> vec3f { return SEA_DAY * mix(0.50, 1.0, smoothstep(3.0, -30.0, off)) * mix(0.80, 1.12, smoothstep(-2.0, 45.0, y)); }
// Clip two chords against the existing shoreline. The first ends near
// the mouth, where it matters which part of the line was in the dark.
// Optical thickness is an integral in metres of open air, not ray steps.
fn openPart(a: f32, b: f32) -> f32 {
  let low = min(a, b);
  return select(sat(-low / max(abs(a - b), 0.001)), 1.0, max(a, b) <= 0.0);
}
fn seaAir(o: vec3f, d: vec3f, T: f32) -> vec4f {
  let w = waters[0];
  let far = min(T, 100.0);
  let a = seaOff(w, o.xz);
  if (a > 1.7 * far * length(d.xz) + 2.0) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  let mid = min(far * 0.5, max(17.0, a + 9.0));
  let m = o + mid * d;
  let b = seaOff(w, m.xz);
  let c = seaOff(w, o.xz + far * d.xz);
  let near = mid * openPart(a, b);
  let way = near + (far - mid) * openPart(b, c);
  let y = o.y + 0.5 * d.y * far - w.level;
  // Low banks slope across the water. The high lid and far closure
  // never thin, even in a gap between banks.
  let drift = 2.2 + 3.8 * sin(dot(m.xz, vec2f(0.081, -0.053))) + 1.9 * sin(dot(m.xz, vec2f(0.039, 0.128)));
  let band = 1.0 - smoothstep(0.0, 4.8, abs(y - drift));
  let tau = seaTau(way) + way * (seaLid(y) + 0.010 * band);
  let left = exp(-tau);
  let light = 1.0 + 0.21 * dot(d.xz, vec2f(-0.81, 0.586)) + 0.10 * max(d.y, 0.0);
  let off = min(0.0, 0.5 * b + 0.25 * (min(a, 0.0) + min(c, 0.0)));
  return vec4f(seaDay(off, y) * light * (1.0 - left), left);
}
// the day over a place, looking straight up: all of it out on the water, less and less into the caves
fn seaUp(p: vec3f) -> vec3f { let w = waters[0]; let off = seaOff(w, p.xz); return seaDay(off, p.y - w.level) * exp(-max(off, 0.0) / 6.0); }
// where the sea lies from a place in its caves, and (w) the cosine of the cone round that way through which most of the day comes; 1: it lies all round
fn seaTo(p: vec3f) -> vec4f { let w = waters[0]; let off = seaOff(w, p.xz); if (off < 3.0) { return vec4f(0.0, 1.0, 0.0, 1.0); } let c = vec2f(bitcast<f32>(idx[w.mask.x - 1u]), bitcast<f32>(idx[w.mask.x])); let d = normalize(c - p.xz); let t = 14.0 / max(off, 6.0); return vec4f(d.x, 0.0, d.y, 1.0 / sqrt(1.0 + t * t)); }
// waves run into the caves and die there: 80 m in there is nothing left of them (plan.rs, Water::calmed)
fn calmed(x: vec2f) -> f32 { const END = 0.0407622; return max((exp(-max(seaOff(waters[0], x), 0.0) / 25.0) - END) / (1.0 - END), 0.0); }
// does the sea stand over or under this place, out in the open or in a cave of its own? Its sheets are the first of all (plan.rs, Plan::sea). wetTop asked for: and is its surface to be seen there?
fn seaOver(q: vec2f, top_: bool) -> bool { for (var i = 0u; i < fld.cnt.z; i++) { let w = waters[i]; if (w.flow <= 1.0) { break; } let c = wetCell(w, q); if (select(wetIn(c), wetTop(c), top_)) { return true; } } return false; }
// Does this ray have to do with the water of the sea: does it start in it, or come down to where it stands? A dry cave may lie lower than the sea beside it
fn seaMeets(o: vec3f, d: vec3f) -> bool { let l = waters[0].level; var q = o.xz; if (o.y > l) { if (d.y > -1e-3) { return false; } q += d.xz * (l - o.y) / d.y; } return seaOver(q, false); }
// For the stored light: all a ray brings that leaves o towards d and goes T metres. A ray that comes to the water from above goes on mirrored (fold_, cast.wgsl), so T counts the way there and on from it. wet: seaMeets of this ray
fn seaLook(o: vec3f, d: vec3f, T: f32, met: bool, wet: bool) -> vec3f { let l = waters[0].level; var L = vec3f(0.0); var k = vec3f(1.0); var p = o; var e = d; var far = T;
  if (wet && o.y > l) { let t = (l - o.y) / d.y; if (t < T) { let a = seaAir(o, d, t); L = a.rgb; p = o + d * t; /* the sea is never flat: at a slant it mirrors less than a pane */ let F = 0.02 + 0.98 * pow(1.0 + max(d.y, -1.0), 5.0) * 0.72; L += a.w * (1.0 - F) * SEA_BODY * seaUp(p); k = vec3f(a.w * F); e.y = -d.y; far = T - t; } }
  else if (wet) { /* the bed: what the water lets through, there and up */ let deep = l - o.y; if (d.y < 0.02) { return SEA_BODY * 2.0 * seaUp(o) * exp(-0.2 * deep); } let t = deep / d.y; k = 0.95 * exp(-vec3f(0.42, 0.075, 0.095) * min(t, 30.0)); if (t > T) { return vec3f(0.0); } }
  let a = seaAir(p, e, far); L += k * a.rgb; if (met) { let q = p + e * far; /* rock that others light in turn */ L += k * a.w * 0.22 * seaDay(0.0, q.y - l) * exp(-max(seaOff(waters[0], q.xz), 0.0) / 9.0); } return L; }
// What the sea does to the rock that it reaches. From below: a crust of brown and purple weed as far as it is hardly ever dry, a pale belt of shells, a black one of lichen that lives on the spray, and over that bare rock, bleached and streaked by rain where it stands under the open sky. Their edges are ragged and follow every hollow. In the caves, where the waves die, the belts lie closer together and fade out
fn tide(m0: Mat, p: vec3f, n: vec3f, rock: bool, sand: bool, fresh: bool, seam: f32) -> Mat { let w = waters[0]; let y = p.y - w.level; var m = m0; if (!rock && !sand) { return m; } let off = seaOff(w, p.xz); if (off > 75.0) { return m; }
  if (sand) { /* what the waves have run over is dark and firm */ if (y > 1.2) { return m; } return wetten(m, 0.85 * smoothstep(0.55, 0.10, y + 0.12 * gn(p * vec3f(0.7, 0.0, 0.7)))); }
  let live = exp(-max(off - 4.0, 0.0) / 22.0); let s = max(0.12, (w.flow - 1.0) * 1.5 * calmed(p.xz)); let a = gn(p * vec3f(0.55, 0.3, 0.55) + 3.0); let b = gn(p * 2.1 + 7.0); let c = gn(p * 7.3); let d = gn(p * 27.0 + 1.0); let h = y / s + 0.26 * a + 0.16 * b + 0.07 * c;
  if (off < 9.0 && y > 0.35) {
    let exposure = (1.0 - smoothstep(1.0, 9.0, off)) * smoothstep(0.35, 2.0, h);
    let grain = 0.27 * c + 0.21 * d;
    let top = smoothstep(0.16, 0.82, n.y + 0.26 * b) * smoothstep(1.4, 6.0, y);
    let crust = smoothstep(0.22, 0.65, a + 0.52 * b + grain + 0.31 * top);
    let ash = dot(m.albedo, vec3f(0.28, 0.57, 0.15));
    var stone = mix(m.albedo, vec3f(0.95, 0.98, 1.0) * ash, 0.62);
    stone *= clamp(0.74 + 0.35 * b + grain, 0.32, 1.37);
    let clean = select(top * smoothstep(-0.22, 0.38, b + grain), sat(0.61 + 0.27 * b + 0.22 * a + grain), fresh);
    stone = mix(stone, vec3f(0.47, 0.43, 0.36) * (1.0 + grain), clean);
    let growth = select(crust * (0.18 + 0.74 * top), 0.0, fresh);
    stone = mix(stone, mix(vec3f(0.18, 0.111, 0.047), vec3f(0.42, 0.34, 0.088), sat(0.48 + c + 0.6 * d)), growth);
    m.albedo = mix(m.albedo, stone * (1.0 - 0.78 * seam), exposure);
    m.rough = mix(m.rough, 0.86 + 0.08 * crust, exposure);
  }
  let on = smoothstep(75.0, 40.0, off); if (h > 1.9 || on <= 0.0) { return m; }
  let lichen = smoothstep(1.55, 0.95, h + 0.25 * c) * smoothstep(0.30, 0.55, h) * sat(0.75 + 0.6 * b) * live; m.albedo = mix(m.albedo, vec3f(0.016, 0.020, 0.017) * (1.0 + 0.5 * d), 0.96 * lichen * on);
  let shell = smoothstep(0.62, 0.42, h) * smoothstep(-0.10, 0.12, h) * smoothstep(-0.15, 0.35, c + 0.8 * d + 0.3 * b) * live; m.albedo = mix(m.albedo, vec3f(0.36, 0.33, 0.26) * (1.0 + 0.45 * gn(p * 90.0)), 0.59 * shell * on);
  let weed = smoothstep(0.22, -0.08, h + 0.10 * d); let kind = smoothstep(-0.25, 0.30, a + 0.5 * b + 0.35 * c - 0.35 * y); m.albedo = mix(m.albedo, mix(vec3f(0.085, 0.045, 0.043), vec3f(0.050, 0.058, 0.024), kind) * (1.0 + 0.6 * d + 0.3 * c), 0.90 * weed * on * mix(0.55, 1.0, live)); m.rough = mix(m.rough, 0.8, max(weed, shell) * on);
  let soaked = (1.0 - smoothstep(0.12, 1.05, h)) * on * live;
  m.albedo *= 1.0 - 0.56 * soaked * (1.0 - 0.72 * shell);
  return wetten(m, 0.90 * soaked);
}
