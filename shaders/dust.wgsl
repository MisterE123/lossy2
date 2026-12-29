// What one sees while falling from place to place: specks of dust in the lamp, and nothing else. They hang still in
// the air and one falls past them, so each goes up the picture as fast as it is near.
fn mote(c: vec2i, k: i32) -> vec4f {
  var h = (vec4u(vec3u(vec3i(c, k)), 7u) + 0x9e3779b9u) * vec4u(1597334677u, 3812015801u, 2798796415u, 1979697957u);
  h = (h.x ^ h.y ^ h.z ^ h.w) * vec4u(1664525u, 22695477u, 1103515245u, 134775813u);
  h = (h ^ (h >> vec4u(15u))) * 2246822519u;
  h = h ^ (h >> vec4u(13u));
  return vec4f(h) / 4294967296.0;
}
// p, size: pixels. t: seconds since the fall began
fn specks(p: vec2f, size: vec2f, t: f32) -> f32 {
  let q = (p - 0.5 * size) / size.y;
  // metres fallen: it begins gently and is soon a steady 2.6 m a second
  let deep = 2.6 * t * t / (t + 1.2);
  let v = 2.6 * t * (t + 2.4) / ((t + 1.2) * (t + 1.2));
  let px = 1.0 / size.y;
  var sum = 0.0;
  for (var k = 0; k < 8; k++) {
    // a sheet of air at this distance, in metres across
    let z = 0.7 * pow(1.55, f32(k));
    let g = 0.55 * pow(1.25, f32(k));
    let at = vec2f(q.x, q.y) * z + vec2f(f32(k) * 3.7, deep);
    let col = floor(at.x / g);
    let lift = mote(vec2i(i32(col), 0), k + 40).x * g;
    let row = floor((at.y + lift) / g);
    let m = mote(vec2i(i32(col), i32(row)), k);
    if (m.w > 0.62) { continue; }
    // kept clear of the cell's edge by as much as the speck is long
    let long = v * 0.0022;
    let mid = vec2f((col + 0.12 + 0.76 * m.x) * g, (row + 0.28 + 0.44 * m.y) * g - lift);
    let d = at - mid;
    // no smaller than a pixel can show: then it is fainter instead
    let real = 0.0008 + 0.0017 * m.z * m.z;
    let r = max(real, 0.9 * px * z);
    let a = vec2f(d.x, max(abs(d.y) - long, 0.0)) / r;
    let streak = r / (r + long * 0.6);
    sum += exp(-dot(a, a)) * (0.2 + 0.8 * real * real / (r * r)) * streak * (0.55 + 0.6 * m.y) * exp(-0.07 * z);
  }
  // the lamp is on one's own head: brightest where one looks
  return sum * exp(-1.1 * dot(q, q)) * min(t, 1.0);
}
