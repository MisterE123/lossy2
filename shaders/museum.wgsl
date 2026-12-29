// Museum joinery and finishes. The cave shader supplies rock, sediment,
// ice, leaves, drops, mineral surfaces and the actual show-cave fittings.
fn scene_macro(p: vec3f, h: Hit) -> f32 {
  return 0.0;
}

fn paving(p: vec3f) -> vec2f {
  let r = floor(p.z / 0.64);
  let u = p.xz + vec2f(0.43 * r, 0.0);
  let dim = vec2f(0.92, 0.64);
  let seam = (0.5 - abs(fract(u / dim) - 0.5)) * dim;
  return vec2f(min(seam.x, seam.y), cp(vec3f(floor(u / dim), 0.3)).x);
}

fn scene_micro(p: vec3f, n: vec3f, h: Hit) -> f32 {
  if (h.mat < 40u || h.mat == 47u || netOnly_) {
    var k = h;
    if (k.mat == 47u) { k.mat = 1u; }
    return cave_micro(p, n, k);
  }
  if (h.mat == 43u) { return 0.0; }
  let pores = gn(p * 147.0);
  if (h.mat == 40u && n.y > 0.7) {
    let st = paving(p);
    return 0.00042 * pores + 0.00075 * gn(p * 5.7)
      - 0.0032 * (1.0 - smoothstep(0.001, 0.007, st.x + 0.001 * pores));
  }
  return 0.00034 * pores + 0.00057 * gn(p * 22.0);
}

// Offsets are relative to the beginning of the country map, even when
// the field's spatial index is rebuilt. See map() and ink() in museum.rs.
fn plateInk(h: Hit) -> f32 {
  let uv = (h.lp.xy * vec2f(1.0, -1.0) / h.dim.xy * 0.5 + 0.5) * vec2f(768.0, 288.0);
  let b = fld.cnt.w;
  let start = b + idx[b + 5u + idx[b+2u] * idx[b+3u] + h.seed];
  let xy = vec2u(clamp(uv, vec2f(0.0), vec2f(767.0,287.0)));
  let w = idx[start + xy.y * 96u + xy.x / 8u];
  return f32((w >> ((xy.x & 7u) * 4u)) & 15u) / 15.0;
}

fn scene_material(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  if (h.mat < 40u || h.mat == 47u) {
    var k = h;
    if (k.mat == 47u) { k.mat = 1u; }
    var stone = cave_material(p, n, ng, k, c);
    if (h.mat == 47u) { stone = wetten(stone, 0.88); }
    return stone;
  }
  let grit = gn(p * 115.0);
  let scuff = gn(p * 13.1);
  let cloud = gn(p * 1.38);
  let age = 1.0 + 0.072 * grit + 0.085 * scuff + 0.13 * cloud - 0.23 * c.cav;
  if (h.mat == 40u) {
    if (ng.y > 0.7) {
      let st = paving(p);
      let wear = smoothstep(0.001,0.006,st.x + 0.0014 * grit);
      let colour = mix(vec3f(0.148,0.139,0.119), vec3f(0.246,0.232,0.20), st.y);
      return mat0(colour * age * (0.46 + 0.54 * wear), 0.62 - 0.15 * wear + 0.09 * cloud);
    }
    let foot = 1.0 - smoothstep(0.11,0.57,p.y + 0.12 * scuff);
    let plaster = mix(vec3f(0.45,0.422,0.36),vec3f(0.275,0.243,0.195),foot);
    return mat0(plaster * age, 0.87);
  }
  if (h.mat == 41u) {
    let axis = select(vec3f(2.,63.,71.),vec3f(67.,2.,71.),h.dim.y>h.dim.x);
    let grain = gn(axis * h.lp + 0.54 * scuff);
    let oak = mix(vec3f(0.069,0.034,0.016),vec3f(0.215,0.12,0.047),sat(0.42 + 0.65 * grain + 0.24 * cloud + 0.44 * c.edge));
    return mat0(oak * age, 0.46 + 0.12 * grain);
  }
  if (h.mat == 43u) {
    let border = min(h.dim.x - abs(h.lp.x),h.dim.y - abs(h.lp.y));
    let ink = plateInk(h);
    let card = mix(vec3f(0.65,0.57,0.412),vec3f(0.012,0.011,0.008),ink);
    return mat0(select(vec3f(0.18,0.105,0.041),card,border>0.007),0.92);
  }
  if (h.mat == 44u || h.mat == 45u) {
    var m = mat0(vec3f(0.65),0.37);
    m.glow = select(vec3f(2.8,2.38,1.85),vec3f(3.2,4.1,5.25),h.mat==44u);
    return m;
  }
  if (h.mat == 48u) { return mat0(vec3f(0.49,0.38,0.22),0.38); }
  var steel = mat0(mix(vec3f(0.044,0.054,0.05),vec3f(0.21,0.18,0.125),sat(c.edge * 0.9 + 0.16 * scuff)) * age,0.44);
  steel.metal = 0.42;
  return steel;
}
