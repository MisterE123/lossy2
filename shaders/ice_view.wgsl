// Only the caves' light module includes this file. The first boundary is
// already known. Never store the view through it in the surface cache.
struct Inclusion { t: f32, n: vec3f, colour: vec3f, coverage: f32 }
fn emptyIce(t: f32) -> Inclusion { return Inclusion(t, vec3f(0.0), vec3f(0.0), 0.0); }

// Flat trapped objects, torn across their short axis. Their plane and
// silhouette live in the same cell as the clasts, far apart even in till.
fn relic(id: vec3u, cell: vec3i, p: vec3f, d: vec3f, px: f32, hit: Inclusion) -> Inclusion {
  let a = iceRand(pcg3(id));
  let basis = tb(normalize(a - 0.5 + vec3f(1e-6)));
  let r = d * basis;
  if (abs(r.z) < 0.02) { return hit; }
  let origin = (vec3f(cell) + 0.5 + 0.2 * (iceRand(id) - 0.5)) * 0.76;
  let o = (p - origin) * basis;
  let t = -o.z / r.z;
  if (t < 0.0 || t >= hit.t) { return hit; }
  let q = o.xy + t * r.xy;
  let kind = id.y & 3u;
  let x = q.x / (0.075 + a.x * 0.13);
  let y = q.y - 0.008 * sin(x * 4.0);
  let width = max(1.0 - x * x, 0.0);
  var tone = vec3f(0.09, 0.049, 0.018);
  var dist_ = max(abs(y) - 0.007 * (1.0 - 0.4 * x), 0.1 * (abs(x) - 1.0));
  if (kind == 0u) {
    dist_ = min(dist_, max(abs(y - (x + 0.32) * 0.078) - 0.003, 0.12 * (abs(x) - 0.31)));
  } else if (kind == 1u) {
    dist_ = abs(y) - 0.029 * width;
    tone = vec3f(0.125, 0.103, 0.025) * (0.7 + 0.45 * smoothstep(0.001, 0.002, abs(y)));
  } else if (kind == 2u) {
    let barbs = fract(62.0 * x - abs(y) * 135.0);
    dist_ = abs(y) - max(0.001, 0.017 * width * smoothstep(0.0, 0.23, barbs));
    tone = vec3f(0.29, 0.26, 0.24);
  } else {
    dist_ = min(dist_, length(vec2f((abs(x) - 0.9) * 0.13, abs(y) - 0.005)) - 0.009);
    tone = vec3f(0.37, 0.32, 0.22);
  }
  if (abs(x) > 1.1 || dist_ >= px) { return hit; }
  return Inclusion(t, -sign(r.z) * basis[2], tone, 1.0 - smoothstep(-px, px, dist_));
}

// Step exactly to cell faces. Intersect each candidate over its entire
// chord, including stones much smaller than a step through the medium.
fn inCells(p: vec3f, d: vec3f, px: f32, span: f32, count: i32, hit: Inclusion) -> Inclusion {
  let stepDir = select(vec3i(-1), vec3i(1), d >= vec3f(0.0));
  let inv = 1.0 / max(abs(d), vec3f(1e-6));
  var cell = vec3i(floor(p / span));
  var next = (0.5 - (fract(p / span) - 0.5) * vec3f(stepDir)) * span * inv;
  var best = hit;
  for (var i = 0; i < count; i++) {
    let end = min(next.x, min(next.y, next.z));
    if (span < 0.05) {
      let id = iceDice(cell, 21u);
      let seed = iceRand(id);
      let o = (vec3f(cell) + 0.15 + 0.70 * seed) * span;
      let t = dot(o - p, d);
      let v = p + t * d - o;
      let size = fract(seed.y * 37.13);
      let r = span * (0.024 + 0.121 * size * size * size);
      if (t >= 0.0 && t < best.t && dot(v,v) < (r + px) * (r + px)) {
        let swarm = iceRand(iceDice(cell >> vec3u(3u, 1u, 3u), 77u));
        let axis = normalize(fract(seed * 11.71) - 0.5 + vec3f(1e-5));
        let across = max(abs(dot(v,axis)) * (1.2 + 1.5 * seed.z), dot(v,axis.zxy) * 1.6);
        let cover = min(1.0, r * r / (px * px)) * (1.0 - smoothstep(r - px, r + px, max(across,length(v))));
        if (swarm.z + seed.x * 0.27 > 0.62 && cover > 0.02) {
          best = Inclusion(t, normalize(v - d * max(r * 0.15, sqrt(max(0.0, r*r - dot(v,v))))),
            mix(vec3f(0.018), vec3f(0.21,0.157,0.09), seed.y * seed.y * seed.y), cover);
        }
      }
    } else {
      let s = stoneIn(cell, span, p, d);
      if (s.radii.x > 0.0) {
        let cut = stoneCut(s, p, d);
        if (cut.enter < cut.leave && cut.leave > 0.0 && cut.enter < best.t) {
          let t = max(cut.enter, 0.0);
          let grain = 0.91 + 0.93 * gn((p + d*t) * 126.0) * (1.0 - smoothstep(0.003, 0.008, px));
          best = Inclusion(t, cut.n, s.tone * grain, 1.0);
        }
      } else if (span > 0.4 && M.open > 0.15 && s.key % 8191u == 0u) {
        best = relic(iceDice(cell, 760u), cell, p, d, px, best);
      }
    }
    if (end >= best.t) { break; }
    let axis = next <= vec3f(end);
    next += select(vec3f(0.0), span * inv, axis);
    cell += select(vec3i(0), stepDir, axis);
  }
  return best;
}

// Only look for an exit within the depth to which we can see. The bricks
// hold signed field samples, not colour. Unknown samples are never air.
fn opposite(p: vec3f, d: vec3f, body: u32, limit: f32) -> Crossing {
  var miss: Crossing;
  var prev = 0.0;
  var t = 0.0;
  var outside = false;
  var normal = -d;
  if (body > 0u) {
    let k = body - 1u;
    let h = max(castCell(k), 0.0008);
    t = 1.25 * h;
    for (var i = 0; i < 12; i++) {
      let x = p + d * t;
      let v = castAt(k, x);
      if (v >= 0.0 && t >= h * 2.0) {
        t = max(prev, t - v);
        normal = -castN(k, p + d * t, d, h * 2.0);
        outside = true;
        break;
      }
      prev = t;
      t += max(h, -v * 0.88);
      if (t > limit) { break; }
    }
  } else {
    for (var i = 0; i < 5; i++) {
      t = min(limit, array<f32,5>(0.065,0.15,0.32,0.61,1.12)[i]);
      if (airAt(p + d * t) > -0.105) {
        let gap_ = airSoft(p + d * t);
        if (gap_ > 0.012) {
          outside = true;
          for (var j = 0; j < 4; j++) {
            let mid = (prev + t) * 0.5;
            if (airSoft(p + d * mid) > 0.0) { t = mid; } else { prev = mid; }
          }
          let x = p + d * t;
          var g = vec3f(1e-8);
          for (var j = 0; j < 4; j++) {
            let a = tet(j);
            let v = airSoft(x + 0.045 * a);
            if (v < -900.0) { return miss; }
            g += a * v;
          }
          if (dot(g, d) < 0.006) { return miss; }
          normal = -normalize(g);
          break;
        }
      }
      if (t >= limit) { break; }
      prev = t;
    }
  }
  if (!outside || t > limit) { return miss; }
  return crossing(p, d, t, normal, 27u, 1.31, 1.0);
}

// If the exit lies behind the visible shell, that shell cannot be the
// background. Follow the outgoing ray through the air bricks to the next
// wall. Its coarse colour is used only where no checked screen hit exists.
fn afterIce(h: Crossing, d: vec3f, ambient: vec3f) -> vec4f {
  let screen = screenAlong(h.p, d, 0.060, 1.72, 10, 4);
  if (screen.z > 0.0) {
    let b = fetch(vec2i(screen.xy), ray(screen.xy));
    let t = torchAt(b.p);
    let e = t.w * airlit(b.p) * max(0.0, dot(b.n, t.xyz));
    return vec4f(b.alb * (b.irr + e * vw.torch.rgb) / PI, screen.z);
  }
  var t = 0.10;
  var air = false;
  for (var i = 0; i < 10; i++) {
    let x = h.p + d * t;
    let gap_ = airSoft(x);
    if (gap_ < -900.0) { break; }
    if (gap_ > 0.03) { air = true; }
    if (air && gap_ < 0.012) {
      let base = countryRock(x);
      let alb = select(vec3f(0.078,0.076,0.072), vec3f(0.19,0.31,0.40), base.family == 27u && base.high > 0.0);
      let lamp = torchAt(x);
      return vec4f(alb * (ambient + vw.torch.rgb * lamp.w * 0.44) / PI, t);
    }
    t += clamp(gap_, 0.080, 1.45);
  }
  return vec4f(scene_sky(d) + 0.025 * ambient, 0.0);
}

// One crossing of a torn bubble sheet. Fine bubbles collect along
// vertical strings. Average their coverage when the footprint grows.
fn bubbles(x: vec3f, px: f32, d: vec3f) -> f32 {
  let w = gn(x * vec3f(3.1,11.0,3.1)) + 0.62 * gn(x * vec3f(12.0,68.0,12.0));
  let ribbon = smoothstep(-0.12, 0.31, w);
  let q = x * vec3f(149.0, 55.0, 149.0);
  let cell = vec3i(floor(q));
  let dice = iceRand(iceDice(vec3i(cell.x, cell.y >> 3u, cell.z), 59u));
  let v = fract(q) - 0.18 - 0.64 * dice;
  let beads = smoothstep(0.30, 0.075, length(v)) * step(0.47, dice.z);
  let froth = mix(beads, 0.021, smoothstep(0.00065, 0.0036, px));
  let tilt = abs(dot(d, normalize(vec3f(0.46,0.74,0.27))));
  return ribbon * (0.072 + 0.11 * (1.0 - tilt) + 1.1 * froth);
}

// Only colour is filtered in the next picture. The opaque search retains
// the real entry point. Use apparent depth for parallax, rejecting changes
// of shell, exit or outgoing direction (see historyDepth in taa.wgsl).
fn rememberedRay(depth: f32, body: u32, exited: bool, d: vec3f) -> f32 {
  let side = dot(d, vec3f(0.77, 0.43, -0.47)) > 0.0;
  let tag = select(0u, 4u, body != 0u) | select(0u, 2u, exited) | select(0u, 1u, side);
  let fraction = u32(clamp(round(depth * (1024.0 / 12.0)), 1.0, 1023.0));
  return -unpack2x16float(((tag + 1u) << 10u) | fraction).x;
}

fn lookInside(s: Px, d: vec3f, surface: vec3f) -> vec4f {
  let body = bodyK_;
  let n = normalize(mix(s.g, s.n, select(0.14, 0.92, body != 0u)));
  let range_ = s.r + clamp(dot(s.p - vw.eye.xyz - d*s.r,n) / min(-0.15,dot(n,d)), -0.045, 0.045);
  let front = crossing(vw.eye.xyz, d, range_, n, 27u, select(1.0,1.333,sunk_), 1.31);
  let optics = splitRay(front, d);
  let amount = M.clear * (1.0 - smoothstep(5.0, 6.0, s.r));
  if (optics.fresnel >= 1.0 || amount < 0.02) { return vec4f(surface,0.0); }
  let p = front.p;
  let v = optics.through;
  let px = max(0.00026, s.r * vw.px.z * 0.65);
  let foot = select(M.open, 0.0, body != 0u);
  let lie = iceLie(p);
  let slope = (iceLie(p + 0.70 * v) - lie) / 0.70;
  let ai = floor(lie / 11.0);
  let ah = h33(vec3f(ai, 5.0, 1.0));
  let ash = step(0.45, ah.z) * smoothstep(0.046 + px, 0.006, abs(lie - (ai + 0.2 + 0.6 * ah.x) * 11.0));
  let dust = max(foot, ash);
  var rock = emptyIce(1.12);
  var grit = emptyIce(1.12);
  if (body == 0u) {
    if (foot > 0.0) { rock = inCells(p, v, px, 0.76, 4, rock); }
    rock = inCells(p, v, px, 0.16, 9, rock);
    if (dust > 0.025 && px < 0.0023) {
      // A rotated grid avoids rows parallel to the bed.
      let tilt = mat3x3f(vec3f(0.8,0.0,-0.6),vec3f(0.36,0.8,0.48),vec3f(0.48,-0.6,0.64));
      grit = inCells(tilt * p, tilt * v, px, 0.016, 8, emptyIce(min(0.082,rock.t)));
      grit.n = grit.n * tilt;
      grit.coverage *= smoothstep(0.0,0.38,dust) * (1.0 - smoothstep(0.0012,0.0023,px));
    }
  }
  let exit = opposite(p, v, body, rock.t);
  let thin = exit.t > 0.0;
  let t = select(rock.t, exit.t, thin);
  let lamp = torchAt(p);
  let ci = max(-dot(front.n,d), 0.01);
  let ct = max(-dot(front.n,v), 0.01);
  let incidence = max(dot(front.n,lamp.xyz), 0.0);
  let inCos = sqrt(1.0 - (1.0 - incidence * incidence) / (1.31 * 1.31));
  let torch = vw.torch.rgb * lamp.w * shE * incidence * 0.98;
  let E = (s.irr * s.ao + torch) / PI;
  let scatter = mix(0.79, 0.17, M.clear) + 0.20 * dust;
  let unresolved = smoothstep(0.0004, 0.0023, px);
  let extinction = iceTakes(dust * (0.13 + 0.026 * unresolved)) + scatter;
  let both = extinction * (1.0 + ct / inCos);
  let keep = transmission(both,t);
  let haze = (1.0 - keep) * (scatter / extinction) * vec3f(0.135,0.215,0.27);
  var L = E * haze;
  var depth = min(0.32, t);
  var beyond = 0.0;
  var outgoing = v;
  if (thin) {
    let back = splitRay(exit,v);
    var rear = s.irr * 0.19;
    if (back.fresnel < 1.0) {
      outgoing = back.through;
      let behind = afterIce(exit, outgoing, s.irr);
      beyond = behind.w;
      rear = mix(behind.rgb, rear, back.fresnel);
    }
    // Gather the rear illuminance once. No search inside the lamp loop.
    let litBack = lampAir(exit.p, vec3f(0.0)) + vw.torch.rgb * lamp.w * max(-dot(front.n,lamp.xyz),0.0);
    L += transmission(extinction,t) * (rear + litBack * (0.18 / PI));
    depth = t;
  } else if (rock.coverage > 0.0) {
    let light = 0.13 + 0.97 * max(dot(rock.n, lamp.xyz), 0.0);
    L += keep * E * mix(vec3f(0.05,0.12,0.16), rock.colour * light, rock.coverage);
    depth = rock.t;
  } else {
    L += E * keep * mix(vec3f(0.047,0.153,0.24),vec3f(0.083,0.122,0.122),foot);
  }
  // Meet successive folded leaves, from far to near. Tiny gaps and ash
  // tear the sheets. A grazing ray catches the silver face of a crack.
  let spacing = 0.183;
  let rate = max(0.0001, abs(slope));
  let first = fract(-sign(slope) * (lie / spacing + 0.37)) * spacing;
  for (var i = 3; i >= 0; i--) {
    let z = (first + spacing * f32(i)) / rate;
    if (z >= t) { continue; }
    let x = p + v * z;
    let white = bubbles(x, px + z * vw.px.z, v);
    let glitter = pow(sat(1.0 - rate), 3.0) * smoothstep(0.24,0.44,gn(x*13.0));
    let a = min(0.92, white + glitter) * smoothstep(0.0, 0.012, min(z,t-z));
    let beam = transmission(both,z) * E;
    L = mix(L, beam * (vec3f(0.78,0.92,1.0) + glitter * 2.0), a);
    if (a > 0.28) { depth = z; beyond = 0.0; }
  }
  if (grit.coverage > 0.0 && grit.t < t) {
    let light = 0.1 + max(dot(grit.n, lamp.xyz), 0.0);
    L = mix(L, transmission(both, grit.t) * E * grit.colour * light, grit.coverage);
    if (grit.coverage > 0.4) { depth = grit.t; beyond = 0.0; }
  }
  var mirror = scene_sky(optics.mirror) + s.irr * (0.24 / PI);
  if (optics.fresnel > 0.14) {
    let m = screenAlong(p, optics.mirror, 0.07, 1.8, 8, 3);
    if (m.z > 0.0) {
      let u = fetch(vec2i(m.xy),ray(m.xy));
      mirror = u.alb * (u.irr + vw.torch.rgb * torchAt(u.p).w * 0.48) / PI;
    }
  }
  let glint = ggx(s.n,-d,lamp.xyz,vec3f(0.0),max(0.085,s.rough),0.0,0.002);
  L = mix(L, mirror, optics.fresnel) + glint * (0.48 * shE * lamp.w) * vw.torch.rgb;
  let apparent = s.r + select(0.0, depth * ci / (1.31 * ct) + beyond, amount > 0.45 && optics.fresnel < 0.5);
  return vec4f(mix(surface, L, amount), rememberedRay(apparent,body,thin,outgoing));
}
