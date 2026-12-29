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
  return leafVertex(vi, ii, false);
}
@vertex fn vs_frond_shadow(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> LO {
  return leafVertex(vi, ii, true);
}
fn leafVertex(vi: u32, ii: u32, lamp: bool) -> LO {
  let q = tufts[ii]; let s = scene_leaf(q, vi / 6u, q.count, vw.misc.w); let c = QQ[vi % 6u]; var o: LO; let r = distance(s.p, vw.eye.xyz); let wide = max(1.0 / sqrt(many(q)), vw.px.z * r * 0.6 / max(length(s.a), 1e-5)); var width = s.a * min(wide, 6.0); if (s.shape == 20u) { width = s.a; }
  // The rachis is round. A ribbon fixed in the plane of the pinnae
  // disappears almost completely when viewed edge on.
  if (s.shape == 4u || s.shape == 5u || s.shape == 8u) {
    let view = select(vw.eye.xyz, vw.tpos.xyz, lamp) - s.p;
    width = normalize(cross(view, s.b) + vec3f(1e-10)) * max(length(s.a), 0.68 * r * vw.px.z);
  }
  if (s.shape == 1u || s.shape == 2u || s.shape == 3u) {
    // A pinna folds either side of its rib. Preserve the small projected
    // thickness of that fold even when the blade is seen edge on.
    let view = select(vw.eye.xyz, vw.tpos.xyz, lamp) - s.p;
    let across = normalize(cross(view, s.b) + vec3f(1e-10));
    let projected = dot(width, across);
    let minWidth = min(length(width), 0.15 * length(width) + 0.50 * r * vw.px.z);
    width += across * select(-1.0, 1.0, projected >= 0.0) * max(0.0, minWidth - abs(projected));
  }
  var p = s.p + width * c.x + s.b * c.y;
  //KELP if (s.shape==9u) { p=ribbon(q,vi/6u,c,vw.misc.w); }
  var uv = c;
  var index = vi / 6u;
  if (s.shape == 7u) {
    // Two folded halves between turned-down rims. End and side curl
    // meet along a sunken rib. The shadow uses these same vertices.
    let panel = (index - 4u) % 12u;
    index -= panel;
    let x = f32(panel % 4u) - 1.5 + c.x * 0.5;
    let y = (2.0 * f32(panel / 4u) + 1.0 + c.y) / 3.0 - 1.0;
    let rim = max(abs(x) - 1.0, 0.0);
    uv = vec2f(clamp(x, -1.0, 1.0), y);
    let turn = h33(vec3f(f32(q.seed & 65535u), f32(index), 71.0));
    let taper = (1.0 - y * y * 0.957) * (1.0 - 0.21 * y);
    let side = uv.x * taper;
    let lift = length(s.a) * (abs(side) * (0.26 + turn.x * 0.41) +
        side * y * (turn.y - 0.5) + y * y * (0.19 + 0.55 * turn.z));
    let sweep = y * y * (turn.x - 0.5) * 0.76 + y * (turn.z - 0.5) * side;
    p = s.p + s.a * (side + sweep) + s.b * y + s.n * (lift - 0.00042 * rim);
    if (f32(index + 12u) > f32(q.count) * many(q)) { p = s.p; }
  }
  o.pos = vw.vp * vec4f(p, 1.0);
  if (lamp) { o.pos = vw.tvp * vec4f(p, 1.0); }
   o.q = uv; var n = normalize(s.n); var fl = 1.0; if (dot(n, vw.eye.xyz - p) < 0.0) { n = -n; fl = -1.0; }
  var irr = scene_sky(vec3f(0.0, 1.0, 0.0)) * 3.14159 * (0.5 + 0.5 * abs(n.y)) * s.open; if (!lamp) { irr += scene_lit(s.p, n, vw.misc.w); }
  o.alb = vec4f(s.alb, s.rough); o.n = vec4f(n, s.thru); o.irr = vec4f(irr, r); o.p = vec4f(p, s.open); let id = h33(vec3f(f32(q.seed % 9973u), f32(index), 7.0)).x; o.x = vec4f(s.a, fl * id + select(0.0, -0.001, fl < 0.0)); o.y = vec4f(s.b, f32(s.shape)); return o;
}
// the outline of a blade: a little uneven, on some leaves nibbled or torn
// A pinna is one strip in both passes. Its two combs meet on a rib.
// Resolve the blunt pinnules until their spacing falls below two pixels,
// then preserve covered width instead of sampling a subpixel comb.
fn fernCover(q: vec2f, footprint: vec2f, shape: f32, id: f32, len: f32) -> f32 {
  let t = 0.5 * (q.y + 1.0);
  let x = abs(q.x);
  let dx = max(footprint.x, 0.001);
  if (shape == 8.0) {
    let width = 0.93 - t * 0.38 + 0.09 * sin(t * 23.0 + 5.0 * id);
    return sat(0.5 + (width - x) / dx);
  }
  if (shape == 7.0) {
    let gap = smoothstep(0.76, 1.0, sin(q.y * 26.0 + q.x * 3.8 + id * 31.0));
    return sat(0.5 + (1.02 - x - 0.13 * gap * gap) / dx);
  }
  if (shape == 6.0) {
    let torn = 0.85 + 0.09 * sin(32.0 * t + 4.0 * id) - 0.29 * smoothstep(0.72, 0.99, sin(23.0 * t + q.x * 2.0 + id * 11.0));
    return sat(0.5 + (torn * sqrt(max(0.0, 1.0 - q.y * q.y)) - x) / dx);
  }
  if (shape == 5.0) { return sat(0.5 + (0.87 - 0.55 * t + 0.38 * sin(13.0 * t + id * 5.0) - x) / dx); }
  if (shape > 3.5) { return sat(0.5 + (0.84 - x) / dx); }
  if (shape > 2.5) {
    let w = sqrt(max(0.0, 1.0 - pow(abs(q.y), 2.45))) * (0.80 + 0.18 * t);
    return sat(0.5 + (w - abs(q.x + 0.18 * (t - 0.6))) / dx);
  }
  let thin = shape > 1.5;
  let count = floor(clamp(len * select(144.0, 93.0, thin) + 2.0 + id * 2.0, select(9.0, 5.0, thin), select(18.0, 10.0, thin)));
  let stepPx = max(0.001, count * footprint.y * 0.5);
  let near = 1.0 - smoothstep(0.26, 0.74, stepPx);
  if (id > 0.87 && abs(q.x - sin(id * 58.0) * 0.51) + 3.4 * abs(t - fract(36.0 * id) * 0.66) < 0.145) { return 0.0; }
  let base = smoothstep(0.0, 0.085, t);
  let w = (0.18 + 0.80 * base) * (1.0 - 0.38 * t - 0.60 * pow(t, 4.0));
  let reach = max(0.02, w * mix(select(0.61, 0.67, thin), 1.0, near));
  let outer = sat(0.5 + (reach - x) / dx);
  if (near <= 0.0) { return outer; }
  let lean = (0.24 + 0.47 * t) * x;
  let phase = count * (1.12 * t - 0.12 * t * t) - lean + id + 0.28 * sign(q.x);
  let y = abs(fract(phase) - 0.5);
  var lobe = 0.415 - 0.14 * x - 0.29 * pow(min(x / reach, 1.0), 4.0);
  if (!thin) {
    // Each secondary pinnule narrows to its attachment, broadens and
    // ends bluntly. Resolve the shallow tertiary cuts only at close range.
    let u = min(1.0, x / reach);
    let scallop = smoothstep(0.45, 0.99, sin(23.0 * u + phase * 2.6)) * (1.0 - smoothstep(0.08, 0.30, dx));
    lobe = (0.17 + 0.185 * smoothstep(0.0, 0.32, u) - 0.085 * scallop) * sqrt(1.0 - pow(u, 6.0));
  }
  let teeth = sat(0.5 + (lobe - y) / max(stepPx, dx * (0.28 + 0.42 * t)));
  let rib = sat(0.5 + (w * select(0.051, 0.10, thin) - x) / dx);
  return outer * mix(1.0, max(rib, teeth), near);
}
fn inleaf(v: LO) -> bool {
  let pixel = fwidth(v.q);
  // Kelp is made of joined strips, with the taper on the whole blade.
  if (v.y.w == 9.0 || v.y.w == 20.0) { return true; }
  if (v.y.w > 0.0 && v.y.w != 9.0) {
    let coverage = fernCover(v.q, pixel, v.y.w, abs(v.x.w), 2.0 * length(v.y.xyz));
    let threshold = fract(52.982 * fract(dot(floor(v.pos.xy), vec2f(0.06711056, 0.00583715))));
    return coverage > threshold;
  }
  let q = v.q; let w = (1.0 - q.y * q.y) * 0.9 + 0.08; let id = abs(v.x.w); let la = length(v.x.xyz); if (la < 0.012 || v.irr.w * vw.px.z > la * 0.2) { return abs(q.x) < w; }
  let lb = length(v.y.xyz); let e = gn(vec3f(q.y * lb / la * 2.3, select(0.0, 5.0, q.x > 0.0), id * 90.0)); if (abs(q.x) > w * (0.95 + 0.16 * e)) { return false; }
  if (id > 0.80) { let g = gn(vec3f(q.x * 2.6, q.y * lb / la * 2.6, id * 300.0)); if (g > 0.40 - 0.10 * abs(q.x)) { return false; } } return true; }
@fragment fn fs_leaf_solid(v: LO) { if (!inleaf(v)) { discard; } }
// Reserve a low-bit pattern in the Depth32Float shadow texel. It moves
// the blocker by less than 0.13 mm per metre. The ray through the rock
// cannot resolve these blades, which have no signed distance field.
@fragment fn fs_frond_shadow(v: LO) -> @builtin(frag_depth) f32 {
  if (!inleaf(v)) { discard; }
  return bitcast<f32>((bitcast<u32>(v.pos.z) & 0xfffff800u) | 0x435u);
}
struct FO { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }
// a leaf from near: midrib and side veins, the skin arched between them, a fold along the middle, blotches, brown edges; and the flecks of sun that fall through the leaves above
@fragment fn fs_leaf(v: LO) -> FO { if (!inleaf(v)) { discard; } var o: FO; let id = abs(v.x.w); let fl = select(1.0, -1.0, v.x.w < 0.0); let la = length(v.x.xyz); let lb = length(v.y.xyz); let A = v.x.xyz / max(la, 1e-6); let B = v.y.xyz / max(lb, 1e-6); let X = v.q.x * la; let Y = v.q.y * lb; let px = v.irr.w * vw.px.z;
  var n = normalize(v.n.xyz) + fl * (A * v.q.x * 0.34 + B * v.q.y * (0.34 * fract(id * 7.3) - 0.06)); var alb = v.alb.rgb; var rough = v.alb.w; var thru = v.n.w; let near = sat(1.6 - px / max(la, 1e-5) * 5.0) * smoothstep(0.004, 0.012, la);
  if (v.y.w == 20.0) {
    // A face of a door part. h: height above the foot of the leaf.
    let mat = u32(v.n.w) / 8u; let h = v.n.w - f32(mat * 8u) + X*A.y + Y*B.y; thru = 0.0;
    n = normalize(v.n.xyz);
    let at = v.p.xyz; let fine = gn(at*vec3f(55.0,48.0,55.0) + id*7.0); let blot = gn(at*7.0 + id*19.0) + 0.5*gn(at*21.0);
    let rim = 1.0 - smoothstep(0.0, max(px, 0.006), min(la-abs(X), lb-abs(Y)));
    let hand = 1.0 - smoothstep(0.04, 0.24, abs(h - 1.0)); let kick = 1.0 - smoothstep(0.10, 0.34, h + 0.07*blot); let foot = 1.0 - smoothstep(0.02, 0.19, h + 0.09*blot + 0.02*fine);
    if (mat <= 1u) {
      // the grain, along the longer side of the piece
      let g = gn(select(vec3f(X*140.0, Y*5.0, id*31.0), vec3f(X*5.0, Y*140.0, id*31.0), la > lb));
      alb *= 1.0 + 0.10*blot + 0.07*fine;
      if (mat == 0u) { alb *= 1.0 + 0.13*g; n = normalize(n + select(A, B, la > lb)*g*0.07); }
      // paint goes first from edges, then where boots and hands come
      let worn = smoothstep(0.50, 0.66, blot*0.55 + 0.30*fine + 0.62*rim + 0.42*kick + 0.16*hand*rim);
      var bare = select(vec3f(0.095,0.040,0.017)*(1.0 + 0.8*fine), vec3f(0.150,0.098,0.052)*(1.0 + 0.45*g), mat == 0u);
      alb = mix(alb, bare, worn*0.9); rough = mix(rough, select(0.72, 0.80, mat == 0u), worn);
      // runs of rust under the hardware, a swollen dark foot on timber
      if (mat == 1u) { let run = smoothstep(0.30, 0.62, gn(vec3f(at.x*42.0, at.y*2.2, at.z*42.0)) + 0.35*foot); alb = mix(alb, vec3f(0.075,0.030,0.012), run*(0.30 + 0.5*foot)); }
      alb = mix(alb, vec3f(0.040,0.030,0.020), foot*select(0.35, 0.72, mat == 0u));
      alb *= 1.0 - 0.14*hand*sat(blot + 0.4); rough -= 0.12*hand;
    } else if (mat == 2u) {
      alb = mix(alb, vec3f(0.085,0.034,0.012), smoothstep(0.1, 0.55, blot + fine*0.3)); alb = mix(alb, vec3f(0.20,0.19,0.17), rim*0.5*hand);
    } else if (mat == 3u) {
      alb = mix(alb*(0.55 + 0.2*blot), alb*1.35, sat(hand + rim)); rough += 0.14*sat(blot);
    } else if (mat == 6u) {
      alb *= 1.0 + 0.16*blot + 0.09*fine; alb = mix(alb, vec3f(0.07,0.055,0.04), foot*0.7 + 0.2*kick*sat(fine*2.0));
    } else if (mat == 4u) {
      // wire cast into the glass, and dust in the corners
      let w = abs(fract(vec2f(X + Y, X - Y)*38.0) - 0.5); alb = mix(alb, vec3f(0.07), (1.0 - smoothstep(0.02, 0.09, min(w.x, w.y)))*0.6); alb = mix(alb, vec3f(0.11,0.09,0.06), sat(blot - 0.2)*0.4);
    }
  } else if (v.y.w > 0.0 && v.y.w != 9.0) {
    let vein = 1.0 - smoothstep(0.0, max(0.00032, px), abs(X));
    let fold = sign(X) * fl;
    n += A * (0.17 * fold - 0.21 * fold * vein);
    alb *= 0.77 + 0.21 * abs(v.q.x) + 0.11 * v.q.y + 0.38 * vein;
    if (v.y.w == 8.0) {
      let bark = gn(vec3f(X * 680.0, Y * 98.0, id * 47.0));
      n = normalize(v.n.xyz) + fl * A * (1.48 * v.q.x + 0.35 * bark);
      alb *= max(0.10, 0.59 + 0.64 * bark + 0.15 * sin(17.0 * v.q.x + 2.3 * bark));
    }
    if (v.y.w == 7.0) {
      let u = abs(v.q.x);
      let ribs = 5.7 * v.q.y - u * (0.89 + 0.40 * v.q.y + 0.37 * u) +
        id + 0.18 * sign(X) + 0.09 * sin(14.0 * v.q.y + id * 36.0);
      let fade = 1.0 - smoothstep(0.00045, 0.0022, px);
      let rib = 1.0 - smoothstep(0.0, 0.082, abs(fract(ribs) - 0.5));
      let speck = gn(vec3f(X * 320.0, Y * 250.0, id * 89.0));
      let rot = gn(vec3f(X * 63.0, Y * 49.0, id * 53.0));
      n = normalize(v.n.xyz) - A * fold * (0.46 - 0.31 * vein) -
        fl * B * (0.51 * v.q.y + fade * (0.12 * sin(ribs * 6.283) + 0.23 * speck));
      alb *= max(0.10, 0.82 + 0.85 * rot + fade * (0.31 * rib + 0.62 * speck) + vein * 0.57);
      alb *= 1.0 - 0.56 * smoothstep(0.81, 1.02, u + 0.25 * rot);
    }
    if (v.y.w == 5.0) {
      let tip = smoothstep(-0.35, 0.98, v.q.y);
      alb *= mix(vec3f(0.13, 0.18, 0.10), vec3f(2.05, 1.54, 0.54), tip);
    }
    if (v.y.w == 1.0) {
      let u = 0.5 * (v.q.y + 1.0);
      let k = floor(clamp(288.0 * lb + 2.0 + id * 2.0, 9.0, 18.0));
      let wave = k * (1.12 * u - 0.12 * u * u) - (0.24 + 0.47 * u) * abs(v.q.x) + id + 0.28 * sign(X);
      let roll = sin(6.2832 * wave) * smoothstep(0.07, 0.19, abs(v.q.x));
      n += fl * B * roll * 0.28;
      alb *= 0.91 + 0.13 * roll;
    }
    if (fl < 0.0 && v.y.w < 3.5) { alb = mix(alb, vec3f(lum(alb)), 0.20) * 1.18; }
  } else if (near > 0.01) { let rib = smoothstep(1.0, 0.35, abs(X) / max(0.0009 + 0.028 * la, px * 0.7)) * near; let per = clamp(la * 0.30, 0.004, 0.022); let ph = (Y - abs(X) * 0.85) / per + id * 13.0 + 0.35 * sin(Y / per * 0.37 + id * 40.0); let k = sat(1.8 - px / per * 6.0) * near; let tri = abs(fract(ph) - 0.5) * 2.0; let vein = smoothstep(0.80, 0.98, tri) * k; let fine = gn(vec3f(X / per * 2.7, Y / per * 2.7, id * 77.0)) * sat(1.5 - px / per * 12.0);
    n += fl * (B - A * sign(X) * 0.6) * sin(ph * 6.2832) * -0.13 * k - fl * A * sign(X) * rib * 0.5 + (A * fine + B * gn(vec3f(Y / per * 2.1, X / per * 2.1, id * 31.0))) * 0.10 * near;
    let blot = gn(vec3f(X * 22.0, Y * 13.0, id * 55.0)); alb *= 1.0 + 0.30 * blot * near + 0.14 * fine; alb = mix(alb, alb * 1.45 + vec3f(0.018, 0.024, 0.006), sat(rib * 0.75 + vein * 0.32)); thru *= 1.0 - 0.6 * sat(rib + vein * 0.55); rough = clamp(rough * (1.0 + 0.45 * blot + 0.25 * fine) + 0.05 * near, 0.18, 1.0);
    let edge = max(smoothstep(0.62, 1.05, abs(v.q.x) / ((1.0 - v.q.y * v.q.y) * 0.9 + 0.08) + 0.35 * blot), smoothstep(0.55, 1.0, v.q.y + 0.5 * blot)) * smoothstep(0.55, 0.95, fract(id * 17.0)); let brown = vec3f(0.115, 0.062, 0.024); alb = mix(alb, brown, edge * 0.8 * near); let spot = smoothstep(0.30, 0.42, gn(vec3f(X * 60.0, Y * 60.0, id * 21.0))) * step(0.7, fract(id * 29.0)) * near; alb = mix(alb, brown * 0.7, spot * 0.75); thru *= 1.0 - 0.5 * max(edge, spot); }
  n = normalize(n); var irr = v.irr.rgb; for (var i = 0u; i < min(fld.cnt.y, 4u); i++) { let l = lights[i]; if (l.kind == 3u) { let c = dot(n, -l.dir); let u = v.p.xyz - l.dir * dot(v.p.xyz, l.dir); let f = gn(u * 2.3 + 3.0) * 0.75 + gn(u * 7.1) * 0.35; let t = (1.0 - 2.0 * v.p.w) * 0.42; irr += l.color * (max(c, 0.0) + max(-c, 0.0) * thru) * mix(smoothstep(t - 0.09, t + 0.09, f), 1.0, smoothstep(0.85, 1.0, v.p.w)); } }
  o.a = vec4f(alb, 1.0); o.b = vec4f(n, rough); o.c = vec4f(irr, v.irr.w); o.d = vec4f(-1.0, thru, 1.0, 1.0); return o; }
