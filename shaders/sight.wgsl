// How far one can see in every direction, from the eye and from places the walker
// can reach within about a second (seen.rs). Half a view for each dispatch, three faces of a cube of
// distances, marched through the same field that the splats are made from.
struct SightLook {
  // eye, w: the first of the three faces
  eye: vec4f,
  // xyz: from the eye towards this view, w: how many shut doors
  off: vec4f,
  // two for each door: centre and half width, then the way along it and half height
  doors: array<vec4f, 32>,
}
@group(1) @binding(0) var<uniform> sightLook: SightLook;
@group(1) @binding(1) var<storage, read_write> sightDeep: array<f32>;

const SIGHT_N = 64u;

// a shut door in the way of a ray
fn sight_door(o: vec3f, d: vec3f, far: f32) -> f32 {
  var t = far;
  for (var i = 0u; i < u32(sightLook.off.w); i++) {
    let c = sightLook.doors[2u * i]; let u = sightLook.doors[2u * i + 1u];
    let n = normalize(cross(u.xyz, vec3f(0.0, 1.0, 0.0)));
    let k = dot(d, n);
    if (abs(k) < 1e-4) { continue; }
    let s = dot(c.xyz - o, n) / k;
    let q = o + d * s - c.xyz;
    if (s > 0.0 && s < t && abs(dot(q, u.xyz)) < c.w && abs(q.y) < u.w) { t = s; }
  }
  return t;
}

@compute @workgroup_size(8, 8, 1) fn sight(@builtin(global_invocation_id) g: vec3u) {
  // rays go their own ways: each asks by itself, or all would walk the lists of all (field.wgsl, map)
  alone_ = true;
  let face = g.z + u32(sightLook.eye.w);
  let a = face / 2u;
  var d = vec3f(0.0);
  d[a] = select(1.0, -1.0, (face & 1u) == 1u);
  d[(a + 1u) % 3u] = (f32(g.x) + 0.5) / f32(SIGHT_N) * 2.0 - 1.0;
  d[(a + 2u) % 3u] = (f32(g.y) + 0.5) / f32(SIGHT_N) * 2.0 - 1.0;
  d = normalize(d);
  // beyond the plan nothing is known: there everything may be seen
  let lo = vec3f(fld.org.xyz) * CS; let hi = lo + vec3f(fld.dim.xyz) * CS;
  // first the way from the eye to the view, then the ray from there (one loop, so that the scene is asked in one place only)
  let reach = length(sightLook.off.xyz);
  var going = reach > 0.01;
  var dir = d;
  if (going) { dir = sightLook.off.xyz / reach; }
  var o = sightLook.eye.xyz;
  var t = 0.0;
  var far = 1e4;
  for (var i = 0u; i < 256u; i++) {
    let p = o + dir * t;
    let out = any(p < lo) || any(p > hi);
    var m = 50.0;
    if (!out) { m = dist(p); }
    if (going) {
      if (t < reach && m > 0.25) { t = min(t + clamp(m * 0.8, 0.05, 1.0), reach); continue; }
      o += dir * max(0.0, t - select(0.0, 0.3, m <= 0.25));
      going = false; dir = d; t = 0.0;
      continue;
    }
    if (out) { break; }
    // the eye itself may stand in the relief of a surface
    if (m < -0.01 && t > 0.3) { far = t; break; }
    // a ray that grazes a surface does not creep: at worst it slips through a thin sheet, and more is seen
    t += clamp(m * 0.9, 0.08, 1.4);
  }
  if (all(g == vec3u(0u))) { sightDeep[0] = o.x; sightDeep[1] = o.y; sightDeep[2] = o.z; }
  sightDeep[4u + g.x + SIGHT_N * (g.y + SIGHT_N * face)] = sight_door(o, d, far);
}
