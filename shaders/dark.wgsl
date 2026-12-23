// Rooms of Darkness: old interiors, as functions of place. Finishes 1..9 belong to rooms (with flags for marks on them), 100.. to things.
// All noise is asked for first and worked out in ONE loop: the program stays small however many materials there are.
struct Sk { h: f32, a: vec3f, r: f32, m: f32 } // a skin: height outward, colour, roughness, metal
struct Rm { fin: u32, flag: u32, face: i32, u: f32, v: f32, top: f32, corner: f32, q: vec2f, hall: f32, am: f32, e: f32, w: vec3f, xw: bool }
const NQ = 18;
var<private> Q: array<vec4f, 18>; var<private> V: array<f32, 18>; var<private> CQ: array<vec4f, 2>; var<private> CV: array<vec3f, 2>;
var<private> pB: Bd; var<private> pK: Bk; var<private> pI: f32; var<private> pC: vec2f; var<private> pL: vec2f; var<private> pW: vec3f; // worked out while asking, used when answering
fn clearQ() { pW = vec3f(0.0); for (var i = 0; i < NQ; i++) { Q[i] = vec4f(0.0); V[i] = 0.0; } CQ[0] = vec4f(0.0); CQ[1] = vec4f(0.0); CV[0] = vec3f(1.0); CV[1] = vec3f(1.0); }
fn bank() { for (var i = 0; i < NQ; i++) { let o = i32(Q[i].w); if (o < 1) { continue; } var p = Q[i].xyz; var a = 0.5; var s = 0.0; for (var k = 0; k < o; k++) { s += a * gn(p); p = rot3(p) * 2.03 + vec3f(17.1, 3.7, 9.2); a *= 0.5; } V[i] = select(s, s * 2.0, o == 1); } }
// cells may be bent by noise already known: x,y,z where, w > 0 wanted
fn cellbank() { CQ[0] = vec4f(CQ[0].xyz + pW.x * vec3f(V[2], V[0] * 1.7, V[15]) + pW.y * V[6], CQ[0].w); for (var i = 0; i < 2; i++) { if (CQ[i].w > 0.0) { CV[i] = cells(CQ[i].xyz); } } }
fn sk(h: f32, a: vec3f, r: f32) -> Sk { return Sk(h, a, r, 0.0); }
fn c3(r: f32, g: f32, b: f32) -> vec3f { return srgb(vec3f(r, g, b)); }
fn rs1(s: u32, n: u32) -> f32 { return hashv(s, n + 40u); }
fn style(s: u32) -> u32 { return (s >> 8u) & 7u; }
fn line(d: f32, w: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w, abs(d)); }
fn over(a: Sk, b: Sk, k: f32) -> Sk { return Sk(mix(a.h, b.h, k), mix(a.a, b.a, k), mix(a.r, b.r, k), mix(a.m, b.m, k)); }
fn pick3(a: vec3f, b: vec3f, c: vec3f, t: f32) -> vec3f { return select(select(a, b, t > 0.36), c, t > 0.72); }

// where on the room we are, before any noise
fn roomA(n: vec3f, h: Hit) -> Rm {
  let w = h.dim - abs(h.lp); var r = Rm(h.mat & 15u, h.mat & 240u, 1, 0.0, 0.0, 9.0, 9.0, h.lp.xz, 9.0, 0.0, 9.0, w, false);
  if (n.y > 0.7) { r.face = 0; } else if (n.y < -0.7) { r.face = 2; }
  if (r.flag == 0u) { let slope = clamp(h.tag.x * 0.5 + h.lp.z * h.tag.y, 0.0, h.tag.x); r.v = h.lp.y + h.dim.y - slope; r.top = h.dim.y - h.lp.y; if (abs(w.x) < abs(w.z)) { r.u = h.lp.z; r.corner = w.z; } else { r.u = h.lp.x; r.corner = w.x; } r.hall = min(h.dim.x, h.dim.z); r.e = min(w.x, w.z); return r; }
  if (r.flag == 48u) { let a = (h.dim.y - 0.05) * 100.0 - PI; r.q = vec2f(cos(a) * h.lp.x + sin(a) * h.lp.z, -sin(a) * h.lp.x + cos(a) * h.lp.z) + h.tag; return r; }
  if (r.flag == 16u && h.dim.y < 0.046) { return r; }
  r.v = h.lp.y + h.tag.y; r.xw = h.dim.x < 0.051 && h.dim.x > 0.049; r.u = select(h.lp.x, h.lp.z, r.xw) + h.tag.x; return r;
}
// marks with soft edges, once the noise is known: nz a small wander, V[16] and V[17] the wander of a crack
fn roomB(r0: Rm, h: Hit, nz: f32) -> Rm {
  var r = r0; let w = r.w; if (r.flag == 0u) { return r; } if (r.flag == 48u) { r.am = smoothstep(0.0, 0.30, w.x + nz * 5.0) * smoothstep(0.0, 0.25, w.z); return r; }
  if (r.flag == 16u && h.dim.y < 0.046) { r.e = min(w.x, w.z) + nz * 0.4; r.am = smoothstep(-0.004, 0.006, r.e); return r; }
  let l = r.u - h.tag.x; let dl = select(w.x, w.z, r.xw); let hs = select(h.dim.x, h.dim.z, r.xw);
  if (r.flag == 16u) { r.e = min(dl, w.y) + nz * 0.12; r.am = smoothstep(-0.001, 0.004, r.e); }
  if (r.flag == 64u) { r.am = 1.0 - smoothstep(0.15, 1.0, length(vec2f(l / hs, h.lp.y / h.dim.y)) + nz * 9.0); }
  if (r.flag == 32u) { let s = select(-1.0, 1.0, (h.seed & 1048576u) != 0u); let b = h.lp.y + h.dim.y; r.e = (l * s + hs - (b * 0.62 + 0.05 * V[16] + 0.012 * V[17] - 0.05)) * 0.85; r.am = smoothstep(0.0, 0.06, b) * smoothstep(0.0, 0.25, h.dim.y * 2.0 - b); }
  return r;
}
// ---- wood: slots 3 pores, 4 rings, 5 finer rings
fn askGrain(g: vec2f, id: f32) { let w = g.x + 0.05 * sin(g.y * 0.4 + id * 20.0) + 0.006 * sin(g.y * 2.3 + g.x * 30.0 + id * 40.0); Q[3] = vec4f(w * 420.0, g.y * 9.0, id * 91.0, 1.0); Q[4] = vec4f(w * 55.0, g.y * 0.7, id * 37.0, 1.0); Q[5] = vec4f(w * 140.0, g.y * 2.2, id * 13.0, 1.0); }
fn gr() -> vec2f { return vec2f(V[3], V[4] * 0.7 + 0.5 * V[5]); }
fn alongG(h: Hit) -> vec2f { let d = h.dim; let l = h.lp; if (d.x >= d.y && d.x >= d.z) { return vec2f(select(l.z, l.y, d.y > d.z) + 0.3 * select(l.y, l.z, d.y > d.z), l.x); } if (d.y >= d.z) { return vec2f(select(l.z, l.x, d.x > d.z) + 0.3 * select(l.x, l.z, d.x > d.z), l.y); } return vec2f(select(l.y, l.x, d.x > d.y) + 0.3 * select(l.x, l.y, d.x > d.y), l.z); }
struct Bd { f: f32, bw: f32, y: f32, gap: f32, id: f32, i: f32, nail: f32, nr: f32 }
fn boardAt(q0: vec2f, lz: bool, s: u32) -> Bd {
  let q = select(q0.yx, q0, lz); let bw = mix(0.105, 0.178, rs1(s, 1u)); let x = q.x / bw + 40.0; let i = floor(x); let f = x - i; let hi = h33(vec3f(i + 0.5, 7.0, rs1(s, 2u) * 90.0)); let len = 2.4 + 2.2 * hi.x; let y = (q.y + 60.0) / len + hi.y * 5.0; let j = floor(y); let id = h12(vec2f(i, j) + rs1(s, 3u) * 500.0);
  let ex = min(f, 1.0 - f) * bw; let ey = min(y - j, 1.0 - y + j) * len; let gw = 0.0010 + 0.0026 * hi.z + 0.0005 * sin(q.y * 5.0 + i); let gap = min(smoothstep(gw * 0.6, gw + 0.0018, ex), smoothstep(0.0004, 0.0022, ey));
  let jo = (q.y + 60.0 + rs1(s, 4u)) / 0.405; let hn = h33(vec3f(i, floor(jo), 5.0)); let ny = (fract(jo) - 0.5 + 0.03 * (hn.x - 0.5)) * 0.405; let nx = (abs(f - 0.5) - 0.30) * bw + 0.004 * (hn.y - 0.5); let nr = length(vec2f(nx, ny)); return Bd(f, bw, q.y, gap, id, i, 1.0 - smoothstep(0.0022, 0.0034, nr), nr);
}
fn boardS(b: Bd, kn: f32) -> Sk { let g = gr(); var o = sk(-0.012 * (1.0 - b.gap) + 0.0012 * (b.id - 0.5) + 0.0088 * (b.f - 0.5) * (b.f - 0.5) * (b.id - 0.3) + 0.0003 * g.y - 0.0010 * b.nail + 0.0006 * kn, vec3f(0.0), 0.72);
  var a = mix(c3(0.42, 0.31, 0.21), c3(0.58, 0.45, 0.32), sat(0.5 + 0.55 * g.y + 0.5 * (b.id - 0.5))); a *= 0.90 + 0.25 * g.x + 0.24 * (fract(b.id * 311.7) - 0.5); a = mix(a, c3(0.24, 0.14, 0.08), kn * 0.75); a = mix(a, c3(0.10, 0.075, 0.055), 1.0 - b.gap); a = mix(a, c3(0.13, 0.10, 0.085), max(b.nail, 0.30 * (1.0 - smoothstep(0.003, 0.011, b.nr)))); o.a = a; return o; }
// ---- floors
fn floorAsk(r0: Rm, p: vec3f, h: Hit, col: bool) {
  let s = h.seed; let t = (s >> 1u) & 7u; let lz = (s & 1u) != 0u; let q = r0.q; var bd: Bd; var hid = 0.0; var hc = vec2f(0.0); var hl = vec2f(0.0);
  Q[0] = vec4f(p * 5.0, 4.0); Q[2] = vec4f(p * 1.3, 1.0); Q[1] = vec4f(p * 46.0, 3.0); Q[15] = vec4f(p * 11.0, 2.0); Q[13] = vec4f(q.x * 6.0, q.y * 6.0, 3.0, 1.0); if (col) { Q[9] = vec4f(p * 0.8 + 21.0, 5.0); }
  if (t <= 2u) { bd = boardAt(q, lz, s); let along = vec2f((bd.f - 0.5) * bd.bw, bd.y); askGrain(along, bd.id); CQ[0] = vec4f(along.x * 5.0 + bd.id * 40.0, bd.y * 1.1, bd.id * 60.0, 1.0); if (t != 0u) { Q[8] = vec4f(p * vec3f(1.15, 1.0, 1.15) + rs1(s, 9u) * 40.0, 5.0); Q[7] = vec4f(p * 60.0, 1.0); Q[6] = vec4f(p * 34.0, 4.0); Q[10] = vec4f(p * 9.0, 3.0); Q[11] = vec4f(p * 7.0 + 3.0, 1.0); } }
  else if (t == 3u) { let bw = 0.0762; let bl = 4.0; let g0 = vec2f(q.x + q.y, q.y - q.x) * 0.70711 / bw + 400.0; let c = floor(g0); let m = (c.x - c.y) - floor((c.x - c.y) / (2.0 * bl)) * (2.0 * bl); let hor = m < bl; var ori: vec2f; if (hor) { ori = vec2f(c.x - m, c.y); } else { ori = vec2f(c.x, c.y - (2.0 * bl - 1.0 - m)); } let l = g0 - ori; hl = select(vec2f(l.x, l.y), vec2f(l.y, l.x), hor); hc = ori; hid = h12(ori + 0.5); askGrain((hl - 0.5) * bw, hid); }
  else if (t == 5u) { Q[7] = vec4f(p * 210.0, 1.0); Q[11] = vec4f(p * 17.0, 1.0); CQ[0] = vec4f(p * 0.42, 1.0); }
  else if (t == 6u) { CQ[0] = vec4f(q * 340.0, 1.0, 1.0); Q[7] = vec4f(p * 60.0, 1.0); Q[8] = vec4f(p * 1.7 + 8.0, 4.0); }
  else { Q[7] = vec4f(p * 130.0, 1.0); Q[11] = vec4f(p * 24.0, 1.0); }
  if (t == 5u) { pW = vec3f(0.10, 0.0, 0.0); } pB = bd; pI = hid; pC = hc; pL = hl;
}
fn floorS(r0: Rm, p: vec3f, h: Hit) -> Sk {
  let s = h.seed; let t = (s >> 1u) & 7u; let q = r0.q; let bd = pB; let hid = pI; let hc = pC; let hl = pL; let mid = V[0]; let broad = V[2]; let fluff = V[1]; let r = roomB(r0, h, 0.02 * V[15]); var o: Sk;
  var worn = r.am * select(0.0, 1.0, r.flag == 48u); if (r.flag == 0u && r.hall < 1.3) { worn = smoothstep(0.75, 0.15, abs(min(h.dim.x, h.dim.z) - r.e) / max(r.hall, 0.3) + 0.25 * mid); }
  if (t <= 2u) {
    o = boardS(bd, 1.0 - smoothstep(0.03, 0.075, CV[0].x)); if (t == 0u) { // the border was stained and varnished; the middle lay under a carpet
      let bare = select(0.0, r.am, r.flag == 16u); let vn = sat(1.0 - bare) * smoothstep(-0.30, 0.10, 0.22 - worn * 0.8 + mid * 0.7); o.a = mix(o.a, o.a * c3(0.62, 0.45, 0.33), vn * 0.9); o.r = mix(o.r, 0.40 + 0.25 * sat(0.5 + mid), vn); o.a *= 1.0 - 0.22 * bare * line(r.e - 0.006, 0.02); }
    else { // linoleum on top, gone at doors and edges
      let sh = q.x * 0.9998 + q.y * 0.017 + 0.35; let seam = 0.915 - abs(fract(sh / 1.83) - 0.5) * 1.83; let ed = select(1.0, smoothstep(0.0, 0.45, r.e), r.flag == 0u); let lack = V[8] + 0.10 * (1.0 - ed) + 0.05 * worn + 0.02 * V[7]; let k = smoothstep(0.335, 0.345, lack); let lift = 0.0026 * smoothstep(0.24, 0.335, lack); let crack = line(V[11], 0.012) * smoothstep(0.12, 0.33, lack);
      var a: vec3f; let mar = V[6] + 0.5 * V[10]; let hue = rs1(s, 5u); if (t == 2u) { a = select(select(c3(0.40, 0.23, 0.15), c3(0.34, 0.33, 0.25), hue > 0.45), c3(0.25, 0.24, 0.23), hue > 0.8) * (1.0 + 0.55 * mar); }
      else { let g = q / 0.2286 + 100.0; let c = floor(g); let f = g - c - 0.5; let ch = f32((i32(c.x) + i32(c.y)) & 1); let di = abs(f.x) + abs(f.y); let a0 = mix(c3(0.50, 0.42, 0.30), c3(0.42, 0.44, 0.38), hue); let a1 = mix(c3(0.32, 0.20, 0.14), c3(0.25, 0.30, 0.28), hue); a = mix(a0, a1, select(smoothstep(0.30, 0.31, di), ch, hue > 0.55)); a = mix(a, a1 * 0.6, 0.6 * line(di - 0.40, 0.03) * f32(hue <= 0.55)); a *= 1.0 + 0.38 * mar; a = mix(a, c3(0.40, 0.29, 0.20) * (1.0 + 0.4 * mar), smoothstep(0.02, 0.35, worn * 0.42 + mid * 0.8 - 0.06)); }
      a = mix(a, c3(0.12, 0.09, 0.07), max(crack, 0.8 * line(seam, 0.003))); let li = sk(0.0036 + lift + o.h * 0.10 + 0.0004 * V[10] - 0.002 * line(seam, 0.0024) - 0.0015 * crack, a, 0.40 + 0.25 * sat(mid + 0.4) + 0.12 * worn); o = over(li, Sk(o.h, o.a * 0.72, 0.85, 0.0), k); o.a = mix(o.a, c3(0.30, 0.21, 0.14), line(lack - 0.337, 0.010) * 0.8); }
  } else if (t == 3u) { let bw = 0.0762; let e = min(min(hl.x, 1.0 - hl.x), min(hl.y, 4.0 - hl.y)) * bw; let g = gr(); let gone = step(0.988, h12(hc + 77.0)); o = sk(-0.0035 * (1.0 - smoothstep(0.0003, 0.0014, e)) + 0.0009 * (hid - 0.5) + 0.0002 * g.y - 0.014 * gone, vec3f(0.0), mix(0.36 + 0.3 * sat(mid + 0.3), 0.9, gone)); var a = mix(c3(0.42, 0.28, 0.17), c3(0.60, 0.44, 0.28), sat(hid * 0.8 + 0.3 * g.y)) * (0.9 + 0.22 * g.x); a = mix(a, c3(0.10, 0.07, 0.05), 1.0 - smoothstep(0.0002, 0.0014, e)); o.a = mix(a, c3(0.13, 0.11, 0.10) * (1.0 + mid), gone);
  } else if (t == 4u || t == 7u) { let k = select(0.152, 0.106, t == 7u); let g = q / k + 200.0; let c = floor(g); let f = g - c; let hh = h33(vec3f(c, rs1(s, 7u) * 99.0)); let e = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) * k; let til = hh.yz - 0.5; let br = step(0.90, h12(c + 31.0)) * line((f.x - 0.5) * til.x + (f.y - 0.5) * til.y + 0.03 * V[11] + 0.02, 0.006); let w = 0.0014 + 0.0008 * V[11]; let m = smoothstep(w, w + 0.0022, e); o = sk(-0.0030 * (1.0 - m) + 0.0012 * (hh.x - 0.5) + dot(til, f - 0.5) * 0.0022 - 0.0015 * br, vec3f(0.0), mix(0.9, 0.48 + 0.3 * sat(mid + 0.3), m));
    var a = mix(c3(0.46, 0.24, 0.17), c3(0.38, 0.18, 0.14), hh.x); if (t == 7u) { let n = i32(c.x + c.y) & 1; let u = i32(c.x - c.y) & 3; a = select(c3(0.66, 0.57, 0.43), select(c3(0.17, 0.15, 0.15), c3(0.45, 0.22, 0.16), u >= 2), n == 0) * (0.88 + 0.24 * hh.x); } a *= 1.0 + 0.30 * V[7] + 0.3 * mid; o.a = mix(c3(0.27, 0.24, 0.21), a, m * (1.0 - 0.7 * br));
  } else if (t == 5u) { let cr = line(CV[0].y, 0.006) * step(0.4, CV[0].z); o = sk(0.0018 * mid + 0.0004 * V[7] - 0.004 * cr - 0.0025 * smoothstep(0.32, 0.5, V[11]), c3(0.42, 0.39, 0.35) * (0.85 + 0.45 * mid + 0.22 * V[7] + 0.2 * broad) * (1.0 - 0.7 * cr), 0.88);
  } else { let g = q / 0.30; let m = cos(g.x * 2.0 * PI) * cos(g.y * 2.0 * PI) + 0.45 * cos(4.0 * PI * g.x) * cos(2.0 * PI * g.y) + 0.10 * V[7]; var c = mix(c3(0.27, 0.17, 0.11), c3(0.50, 0.29, 0.13), smoothstep(0.02, 0.30, m)); c = mix(c, c3(0.56, 0.44, 0.28), line(m - 0.52, 0.14)); c = mix(c, c3(0.29, 0.22, 0.16), worn * 0.6); o = sk(0.0030 * (0.6 - CV[0].x) + 0.0014 * mid - 0.0025 * worn, c * (0.62 + 0.55 * CV[0].x + 0.4 * mid) * (1.0 - 0.45 * smoothstep(0.18, 0.32, V[8])), 0.97); }
  // dust: thick at the edges, walked away in the middle
  let near = select(0.45, 1.0 - smoothstep(0.02, 0.65, r.e), r.flag == 0u); var d = sat(0.44 + 0.30 * near + 0.40 * mid + 0.22 * broad - 0.62 * worn * (0.75 + 0.5 * V[13]) + 0.35 * fluff) * 0.62; o.a = mix(o.a, c3(0.50, 0.455, 0.40) * (0.86 + 0.32 * fluff), d); o.r = mix(o.r, 0.96, sat(d * 1.6));
  o.a *= 1.0 - 0.40 * smoothstep(0.24, 0.33, V[9]) - 0.30 * line(V[9] - 0.245, 0.018); return o;
}
// ---- walls
fn rail(x: f32, hw: f32, t: f32) -> f32 { let k = abs(x) / hw; if (k > 1.0) { return 0.0; } return t * (0.45 + 0.55 * sqrt(max(1.0 - pow(abs(k * 1.6 - 0.25), 2.0), 0.0)) * step(k, 0.78)); }
fn trimPaint(st: u32) -> vec3f { if (st == 0u) { return c3(0.71, 0.65, 0.53); } if (st == 1u) { return c3(0.29, 0.18, 0.12); } if (st == 2u) { return c3(0.50, 0.54, 0.44); } if (st == 3u) { return c3(0.74, 0.70, 0.61); } return c3(0.69, 0.66, 0.58); }
// old gloss paint: brush drag, chips down to an earlier coat and to wood. Slots 0, 6, 7 and the grain
fn askGloss(g: vec2f, p: vec3f) { askGrain(g, 0.3); Q[0] = vec4f(p * 4.0, 4.0); Q[6] = vec4f(p * 14.0, 4.0); Q[7] = vec4f(p * 90.0, 1.0); }
fn gloss(a0: vec3f, wear: f32) -> Sk { let ch = V[6] + 0.10 * V[7] + wear; let k1 = smoothstep(0.42, 0.435, ch); let k2 = smoothstep(0.50, 0.52, ch); let g = gr(); var a = a0 * (0.94 + 0.08 * V[3] + 0.20 * V[0]); a = mix(a, a0.yxz * 0.35 + c3(0.42, 0.36, 0.27) * 0.6, k1); a = mix(a, c3(0.44, 0.31, 0.20) * (0.85 + 0.3 * g.y + 0.2 * g.x), k2); a *= 1.0 - 0.35 * line(ch - 0.42, 0.012); return sk(-0.0005 * k1 - 0.0005 * k2 + 0.0003 * V[6], a, 0.36 + 0.22 * V[0] + 0.35 * k1); }
struct Bk { e: f32, id: f32 }
fn brickAt(u: f32, v: f32) -> Bk { let r = floor(v / 0.075); let x = u / 0.225 + 0.5 * f32(i32(r) & 1) + 0.02 * sin(r * 12.9) + 50.0; let c = vec2f(floor(x), r); let f = vec2f(x - c.x, v / 0.075 - r); return Bk(min(min(f.x, 1.0 - f.x) * 0.225, min(f.y, 1.0 - f.y) * 0.075), h12(c)); }
fn askBrick(p: vec3f) { Q[0] = vec4f(p * 4.0, 4.0); Q[1] = vec4f(p * 60.0, 3.0); Q[7] = vec4f(p * 55.0, 1.0); Q[11] = vec4f(p * 23.0, 1.0); Q[8] = vec4f(p * 3.4, 5.0); }
fn brickS(k: Bk, lime: f32) -> Sk { let m = smoothstep(0.0035, 0.0085, k.e + 0.0022 * V[7]); let b = V[1]; let lm = smoothstep(0.55, 0.40, V[8] + 1.0 - lime); var a = mix(c3(0.46, 0.42, 0.36), mix(c3(0.50, 0.28, 0.20), c3(0.33, 0.20, 0.17), k.id) * (0.9 + 0.6 * b), m); a = mix(a, c3(0.70, 0.67, 0.59) * (0.9 + 0.35 * b), lm); return sk(m * (0.0065 + 0.004 * (k.id - 0.5)) + 0.0013 * b - 0.006 * smoothstep(0.38, 0.6, V[11]) + 0.0008 * lm, a, 0.92); }
// timber and plaster that run round the room: skirting, dado rail, picture rail, panel mouldings (how proud, where across)
fn trims(r0: Rm, h: Hit, tint: f32) -> vec2f {
  let u = r0.u; let v = r0.v; let f = r0.fin;  var tr = 0.0; var ty = 0.0; let skh = select(select(select(select(0.0, 0.205, f == 1u), 0.18, f == 2u), 0.255, f == 8u), 0.125, f == 3u || f == 9u) + select(0.0, 0.075, f == 5u) + select(0.0, 0.10, f == 4u);
  if (skh > 0.0 && v < skh) { let y = skh - v; var t = 0.0165; if (skh > 0.17) { if (y < 0.052) { let z = y / 0.052; t = 0.0045 + 0.012 * select(smoothstep(0.38, 1.0, z), 0.42 + 0.45 * sqrt(max(1.0 - pow(abs(z / 0.17 - 1.0), 2.0), 0.0)), z < 0.34); } if (skh > 0.24 && y > 0.09 && y < 0.098) { t = 0.0125; } } else { t = 0.014 * smoothstep(0.0, 0.007, y) + 0.001; } tr = t; ty = v; }
  let dado = (f == 1u && (r0.hall < 1.4 || tint > 0.8 || h.tag.x > 0.0) && r0.flag != 16u) || f == 8u; if (dado && abs(v - 0.93) < 0.033) { ty = v - 0.93; tr = rail(ty, 0.033, 0.018); }
  if ((f == 1u || f == 2u || f == 8u) && r0.top > 0.42 && r0.top < 5.0 && abs(v - 2.22) < 0.024) { ty = v - 2.22; tr = rail(ty, 0.024, 0.016); }
  if (f == 8u && v > 1.0) { let m = 1.72; let x = abs(fract((u + 40.0) / m) - 0.5) * m; let yb = select(vec2f(2.45, 5.6), vec2f(1.12, 2.02), v < 2.2); let d = min(0.70 - x, min(v - yb.x, yb.y - v)); if (abs(d) < 0.026) { tr = rail(d, 0.026, 0.015); ty = d; } }
  return vec2f(tr, ty);
}
fn wallAsk(r0: Rm, p: vec3f, h: Hit, col: bool) {
  let s = h.seed; let u = r0.u; let v = r0.v; let f = r0.fin; let tint = rs1(s, 11u); let tt = trims(r0, h, tint); let tr = tt.x; let ty = tt.y;
  // what is asked of the noise
  Q[9] = vec4f(vec3f(p.x * 0.62, p.y * 0.40, p.z * 0.62) + 11.0, 5.0); Q[2] = vec4f(p * 0.9 + 2.0, 1.0); Q[15] = vec4f(p * 11.0, 2.0); if (r0.flag == 32u) { let b = h.lp.y + h.dim.y; Q[16] = vec4f(b * 6.0, f32(s & 255u), 1.0, 1.0); Q[17] = vec4f(b * 31.0, 3.0, 1.0, 1.0); }
  if (col) { Q[10] = vec4f(p.x * 9.0 + 3.0, p.y * 0.35 + 3.0, p.z * 9.0 + 3.0, 1.0); Q[13] = vec4f(p.x * 3.0, p.y * 26.0, p.z * 3.0, 1.0); }
  let strip = floor((u + 30.0 + tint) / 0.53); let bw = 0.098; let bx = u / bw + 60.0; let bq = (bx - floor(bx)) * bw; let tiled = f == 6u && v < 1.525;
  if (tr > 0.0) { askGloss(vec2f(ty, u), p); } else if (f == 9u) { askGloss(vec2f(bq, v), p); } else if (f == 7u) { pK = brickAt(u, v); askBrick(p); }
  else { Q[0] = vec4f(p * 4.0, 4.0); Q[1] = vec4f(p * 60.0, 3.0); Q[6] = vec4f(p * 7.0, 1.0); Q[7] = vec4f(p * 48.0, 1.0); CQ[0] = vec4f(vec3f(p.x, p.y * 0.8, p.z) * 0.75, 1.0);
    switch (f) { case 1u, 5u: { Q[8] = vec4f(vec3f(p.x, p.y * 0.55, p.z) * 1.25 + 40.0 + tint * 30.0, 5.0); Q[11] = vec4f(strip * 3.0, v * 1.3, tint * 9.0, 1.0); Q[12] = vec4f(p.x * 5.0, p.y * 2.0, p.z * 5.0, 1.0); Q[14] = vec4f(p * 3.1 + 9.0, 1.0); }
      case 2u, 8u: { Q[8] = vec4f(p * 1.9 + 3.0, 5.0); Q[11] = vec4f(u * 260.0, v * 9.0, 2.0, 1.0); Q[14] = vec4f(p * 1.3 + 60.0, 5.0); askGrain(vec2f(v, u), floor(v / 0.038) * 0.173); }
      case 3u, 4u: { Q[8] = vec4f(p * 2.3 + 70.0, 5.0); Q[11] = vec4f(u * 320.0, v * 11.0, 2.0, 1.0); Q[12] = vec4f(u * 3.0, 4.0, 1.0, 1.0); Q[14] = vec4f(p * 170.0, 1.0); CQ[1] = vec4f(p * 24.0, 1.0); }
      default: { Q[8] = vec4f(p * 2.4 + 3.0, 5.0); Q[11] = vec4f(p * 19.0, 1.0); Q[12] = vec4f(p * 2.4, 1.0); if (tiled) { CQ[1] = vec4f(p * 95.0, 1.0); } } } }
  pW = vec3f(0.13, 0.02, 0.0);
}
fn wallS(r0: Rm, p: vec3f, h: Hit) -> Sk {
  let s = h.seed; let st = style(s); let u = r0.u; let v = r0.v; let f = r0.fin; let tint = rs1(s, 11u); let tt = trims(r0, h, tint); let tr = tt.x; let ty = tt.y;
  let sx = (u + 30.0 + tint) / 0.53; let strip = floor(sx); let sd = 0.265 - abs(fract(sx) - 0.5) * 0.53; let bw = 0.098; let bx = u / bw + 60.0; let bi = floor(bx); let bq = (bx - bi) * bw; let bk = pK; let tiled = f == 6u && v < 1.525; let r = roomB(r0, h, 0.018 * V[15] + 0.004 * V[7]);
  let mid = V[0]; let fine = V[1]; let broad = V[2]; let clean = select(0.0, r.am, r.flag == 16u); let trowel = 0.0010 * V[6] + 0.0004 * fine; let hi = select(0.0, 0.16 * (1.0 - smoothstep(0.0, 1.1, r.top)), r.top < 8.0); let wv = V[9] + hi + 0.02 * V[15]; let hair = line(CV[0].y, 0.0035) * smoothstep(-0.10, 0.25, V[2]) * f32(CQ[0].w > 0.0); let stain = smoothstep(0.255, 0.40, wv); let tide = max(max(line(wv - 0.262, 0.010), 0.6 * line(wv - 0.296, 0.007)), 0.45 * line(wv - 0.325, 0.006)); let wet = max(wv - 0.2, 0.0);
  var o: Sk;
  if (tr > 0.0) { o = gloss(trimPaint(st), -0.03 + 0.06 * smoothstep(0.10, 0.03, v)); o.h += tr; o.r = mix(o.r, 0.6, 0.4); let mit = line(r.corner - 0.001, 0.0022); let lap = line(fract((u + 20.0 + tint * 3.0) / 3.7) * 3.7 - 0.5 - v * 0.7, 0.0016); o.a *= (1.0 - 0.8 * mit) * (1.0 - 0.6 * line(v, 0.006)) * (1.0 - 0.6 * lap); o.h -= 0.0012 * max(mit, lap); }
  else if (f == 1u || f == 5u) {
    var a = vec3f(0.3); var rel = 0.0; let slip = (h11(strip) - 0.5) * 0.012; let x = (u + 30.0 + tint) / 0.265; let g0 = floor(x);
    if (f == 1u) { let y = (v + slip) / 0.41 + 0.5 * g0; let q = vec2f(x - g0 - 0.5, fract(y) - 0.5); let ax = abs(q.x); let ang = atan2(q.y, ax + 1e-4); let rr = length(vec2f(ax * 0.72, q.y)); let lobe = 0.20 + 0.075 * cos(ang * 5.0 + 0.6) + 0.035 * cos(ang * 13.0); let leafy = smoothstep(0.012, -0.012, abs(rr - lobe) - 0.016) + smoothstep(0.01, -0.01, rr - 0.075 - 0.028 * cos(ang * 7.0)) + smoothstep(0.012, -0.012, abs(rr - lobe * 1.62 - 0.02 * sin(ang * 9.0)) - 0.011) * step(ax, 0.42); rel = sat(leafy) * (0.75 + 0.5 * V[7]);
      let c0 = pick3(c3(0.44, 0.39, 0.27), c3(0.33, 0.37, 0.31), c3(0.46, 0.29, 0.24), tint); let c1 = pick3(c3(0.61, 0.53, 0.37), c3(0.48, 0.50, 0.39), c3(0.61, 0.45, 0.35), tint); let fade = sat(0.62 + 0.55 * mid + 0.3 * broad) * (1.0 - clean); a = mix(c0, c1, rel * 0.8); a = mix(a, vec3f(lum(a)) * c3(1.0, 0.93, 0.78) * 1.10, fade * 0.55);
    } else { let y = (v + slip) / 0.265 + 0.5 * g0; let q = abs(vec2f(x - g0 - 0.5, fract(y) - 0.5)); let d = pow(pow(q.x, 3.0) + pow(q.y, 3.0) + 1e-9, 0.3333); let e = 0.004; let k0 = c3(0.62, 0.52, 0.36); let k1 = select(c3(0.52, 0.30, 0.13), c3(0.36, 0.38, 0.20), tint > 0.5); let k2 = c3(0.27, 0.16, 0.10); a = mix(k0, k1, 1.0 - smoothstep(0.42, 0.42 + e, d)); a = mix(a, k2, 1.0 - smoothstep(0.33, 0.33 + e, d)); a = mix(a, k0, 1.0 - smoothstep(0.25, 0.25 + e, d)); a = mix(a, k1, 1.0 - smoothstep(0.13, 0.13 + e, d)); a = mix(a, vec3f(lum(a)) * c3(1.0, 0.92, 0.76), sat(0.5 + 0.6 * mid) * (1.0 - clean) * 0.42); }
    // paper torn or let go: from seams and from where the wet came in
    let lift = smoothstep(0.014, 0.0, sd) * smoothstep(0.05, 0.35, V[11]); let tear = V[8] + 0.13 * smoothstep(0.03, 0.0, sd) + 0.30 * wet + 0.016 * V[7] - 0.05 * clean; let gone = smoothstep(0.345, 0.350, tear); let curl = smoothstep(0.31, 0.345, tear) * (1.0 - gone);
    o = sk(0.0012 + 0.00022 * rel + 0.0024 * smoothstep(0.15, 0.5, V[12]) + 0.0045 * lift + 0.0045 * curl, a * (0.93 + 0.12 * fine), 0.86); o.a = mix(o.a, c3(0.66, 0.60, 0.49), 0.85 * line(tear - 0.349, 0.012)); o.a *= 1.0 - 0.45 * line(sd, 0.0022) - 0.18 * smoothstep(0.02, 0.0, sd); let old = smoothstep(-0.05, 0.10, V[14] + 0.3 * mid); o = over(o, sk(trowel - 0.0012 * hair, mix(c3(0.60, 0.555, 0.47), c3(0.40, 0.44, 0.38), old) * (0.88 + 0.22 * fine + 0.2 * mid) * (1.0 - 0.6 * hair), 0.93), gone);
  } else if (f == 2u || f == 8u) { // soft distemper in coats, each a different idea
    let k1 = smoothstep(0.24, 0.247, V[8] + 0.012 * V[7]); let k2 = smoothstep(0.32, 0.327, V[8] + 0.05 * V[15]); let a0 = pick3(c3(0.64, 0.56, 0.42), c3(0.50, 0.53, 0.45), c3(0.60, 0.47, 0.39), tint); let a1 = select(c3(0.43, 0.49, 0.47), c3(0.55, 0.38, 0.29), tint > 0.5); var a = mix(mix(a0, a1, k1), c3(0.66, 0.62, 0.54), k2); a *= 1.0 - 0.25 * max(line(V[8] + 0.012 * V[7] - 0.241, 0.006), line(V[8] + 0.05 * V[15] - 0.321, 0.006)); o = sk(trowel + 0.00015 * V[11] - 0.0005 * k1 - 0.0008 * k2 - 0.0012 * hair, a * (0.94 + 0.05 * V[11] + 0.10 * fine + 0.18 * mid) * (1.0 - 0.7 * hair), 0.92);
    let pop = smoothstep(0.46, 0.47, V[14] + 0.35 * wet); let m = smoothstep(0.80, 0.70, abs(fract(v / 0.038) - 0.5) * 2.0); o = over(o, sk(-0.015 + 0.007 * m, mix(c3(0.09, 0.07, 0.055), c3(0.44, 0.34, 0.24) * (0.85 + 0.3 * gr().y), m), 0.95), pop); }
  else if (f == 3u || f == 4u) { let lv = select(1.27, 1.52, f == 4u) + 0.0016 * V[12]; let lo = smoothstep(0.0008, -0.0008, v - lv); let br = V[11]; let roll = V[14]; let a0 = select(c3(0.31, 0.19, 0.12), select(c3(0.33, 0.43, 0.34), c3(0.40, 0.48, 0.41), tint > 0.5), f == 4u); let a1 = select(c3(0.63, 0.55, 0.40), c3(0.66, 0.63, 0.51), f == 4u); let fl = V[8] + 0.05 * V[15] + 0.45 * wet; let gone = smoothstep(0.375, 0.380, fl); let curl = smoothstep(0.31, 0.375, fl) * (1.0 - gone); var a = mix(a1 * (0.94 + 0.10 * roll), a0 * (0.93 + 0.12 * br), lo); a = mix(a, c3(0.10, 0.09, 0.08), 0.9 * line(v - lv - 0.004, 0.016));
    o = sk(trowel + 0.0005 + 0.0035 * curl * curl + 0.0020 * curl * (CV[1].x - 0.5), a * (1.0 + 0.14 * mid) * (1.0 - 0.55 * line(CV[1].y, 0.03) * smoothstep(0.27, 0.36, fl)), mix(0.62, 0.24 + 0.16 * sat(mid + 0.4), lo)); o.a *= 1.0 + 0.5 * line(fl - 0.376, 0.007); o = over(o, sk(trowel - 0.0011 * hair, mix(c3(0.68, 0.64, 0.56), a1.zyx * 0.5 + a0 * 0.6, smoothstep(0.38, 0.42, fl + 0.03 * V[6]) * 0.5) * (0.9 + 0.2 * fine) * (1.0 - 0.7 * hair), 0.93), gone); }
  else if (tiled) { let row = floor(v / 0.1525); let x = (u + 40.0) / 0.1525 + select(0.0, 0.5, tint > 0.5) * f32(i32(row) & 1); let c = vec2f(floor(x), row); let q = vec2f(x - c.x, v / 0.1525 - row); let e = min(min(q.x, 1.0 - q.x), min(q.y, 1.0 - q.y)) * 0.1525; let hh = h33(vec3f(c, tint * 77.0)); let h2 = h33(vec3f(c, tint * 77.0 + 9.0)); let gone = step(0.982, h2.x + 0.05 * smoothstep(0.1, 0.5, broad)); let til = hh.yz - 0.5; let m = smoothstep(0.0008, 0.0026, e); let crz = line(CV[1].y, 0.03) * smoothstep(-0.1, 0.25, V[12]); let split = step(0.95, h2.y) * line((q.x - 0.5) * til.x + (q.y - 0.5) * til.y + 0.02 * V[11], 0.002);
    var a = mix(c3(0.74, 0.72, 0.64), select(c3(0.17, 0.27, 0.22), c3(0.12, 0.11, 0.11), tint > 0.4), step(8.5, row)) * (0.92 + 0.12 * hh.x); a = mix(a, c3(0.40, 0.31, 0.21), crz * 0.45 + 0.8 * split); a = mix(c3(0.42, 0.37, 0.30) * (1.0 + mid), a, m); o = sk(0.006 * m + dot(til, q - 0.5) * 0.0022 + 0.0008 * (hh.x - 0.5) + 0.0010 * smoothstep(0.0, 0.007, e) - 0.0004 * split, a, mix(0.9, 0.10 + 0.12 * sat(mid + 0.3), m)); o = over(o, sk(0.0010 * V[11] + 0.0014 * sin(v * 420.0) * smoothstep(-0.2, 0.2, V[11]), c3(0.44, 0.41, 0.36) * (0.85 + 0.3 * fine), 0.95), gone); }
  else if (f == 6u) { let k = smoothstep(0.24, 0.25, V[8]); o = sk(trowel - 0.0006 * k - 0.0010 * hair, mix(c3(0.67, 0.63, 0.53), c3(0.53, 0.55, 0.48), k) * (0.93 + 0.16 * fine + 0.15 * mid) * (1.0 - 0.7 * hair), 0.9); }
  else if (f == 7u) { o = brickS(bk, 0.35 + 0.5 * tint); }
  else { // matchboard, painted many times
    let hb = h11(bi); let jt = line(bq - 0.0012, 0.0024 + 0.0014 * hb); o = gloss(select(trimPaint(st), c3(0.33, 0.24, 0.16), tint > 0.6), -0.02 + 0.05 * hb); o.h += 0.0024 * line(bq - 0.010, 0.0065) - 0.005 * jt - 0.0018 * line(bq - 0.0165, 0.003) + 0.0008 * (hb - 0.5); o.a *= (1.0 - 0.75 * jt) * (1.0 - 0.35 * line(bq - 0.0165, 0.003)); }
  // holes, plugs and fillings
  if (tr == 0.0 && f != 6u && f != 7u && f != 9u) { let g = vec2f(u, v) / 0.62 + 90.0; let c = floor(g); let hh = h33(vec3f(c, tint * 31.0)); if (hh.x > 0.62) { let rr = length((g - c - 0.2 - 0.6 * hh.yz) * 0.62) + 0.002 * V[7]; let big = 0.004 + 0.018 * step(0.86, hh.x); let k = 1.0 - smoothstep(big, big + 0.001, rr); if (hh.x > 0.86) { o = over(o, sk(o.h * 0.2 + 0.0012, c3(0.74, 0.71, 0.64), 0.95), k); } else { o.h -= 0.006 * k; o.a *= 1.0 - 0.85 * k; } } }
  if (r.flag == 32u) { let k = line(r.e, 0.0016 + 0.0010 * V[15]) * r.am; let shard = smoothstep(0.016, 0.0, abs(r.e)) * smoothstep(0.30, 0.34, V[15] + 0.12 * V[7]) * r.am; o.h -= 0.004 * k + 0.0012 * shard; o.a = mix(o.a, c3(0.66, 0.62, 0.54), shard); o.a = mix(o.a, c3(0.10, 0.08, 0.065), k * 0.92); }
  // years: water from above, smoke, hands, splashes from the floor
  let dirt = 1.0 - clean; let glaze = select(1.0, 0.35, tiled); o.a = mix(o.a, o.a * c3(0.80, 0.68, 0.48), stain * 0.75 * glaze); o.a = mix(o.a, o.a * c3(0.60, 0.44, 0.27), tide * 0.75 * glaze); o.a *= 1.0 - 0.28 * smoothstep(0.12, 0.5, V[10]) * smoothstep(0.17, 0.33, wv) * glaze;
  o.a *= mix(vec3f(1.0), c3(0.86, 0.80, 0.70), sat(0.34 + 0.45 * broad + 0.3 * mid) * dirt); if (r.top < 8.0) { o.a *= 1.0 - 0.22 * smoothstep(0.5, 0.0, r.top) * dirt; } o.a *= 1.0 - 0.30 * smoothstep(0.35, 0.0, v + 0.12 * mid); o.a *= 1.0 - 0.20 * smoothstep(0.16, 0.0, r.corner); let hand = smoothstep(0.34, 0.0, abs(v - 1.12)) * smoothstep(1.2, 0.7, r.hall) * sat(0.4 + mid * 1.5); o.a *= mix(vec3f(1.0), c3(0.80, 0.72, 0.60), hand); o.r = mix(o.r, 0.5, hand * 0.4);
  o.a = mix(o.a, c3(0.15, 0.12, 0.10), 0.5 * line(V[13] - 0.42, 0.012) * smoothstep(0.9, 0.3, v) * step(0.10, V[15]));
  if (r.flag == 16u) { o.a *= 1.0 - 0.38 * smoothstep(-0.012, 0.0, r.e) * smoothstep(0.010, 0.0, r.e); o.a = mix(o.a, o.a * 1.16, r.am); }
  if (r.flag == 64u) { o.a *= mix(vec3f(1.0), c3(0.66, 0.55, 0.42), r.am * (0.65 + 0.5 * V[15])); o.r = mix(o.r, 0.42, r.am * 0.7); }
  return o;
}
fn ceilAsk(r: Rm, p: vec3f, h: Hit) {
  let lz = (h.seed & 1u) != 0u; Q[0] = vec4f(p * 4.0, 4.0); Q[1] = vec4f(p * 60.0, 3.0); if (r.fin == 7u) { pB = boardAt(r.q * 0.93 + 3.0, !lz, h.seed ^ 512u); askGrain(vec2f((pB.f - 0.5) * pB.bw, pB.y), pB.id); Q[8] = vec4f(p * 3.0, 5.0); return; }
  Q[8] = vec4f(p * 1.5 + 30.0, 5.0); Q[9] = vec4f(vec3f(p.x * 0.62, p.y * 0.4, p.z * 0.62) + 11.0, 5.0); Q[7] = vec4f(p * 48.0, 1.0); Q[6] = vec4f(p * 6.0, 1.0); Q[2] = vec4f(p * 0.9 + 5.0, 1.0); Q[15] = vec4f(p * 11.0, 2.0); CQ[0] = vec4f(p * 0.75, 1.0); CQ[1] = vec4f(p * 17.0, 1.0); pW = vec3f(0.13, 0.02, 0.0);
}
fn ceilS(r: Rm, p: vec3f, h: Hit) -> Sk {
  let tint = rs1(h.seed, 12u); let lz = (h.seed & 1u) != 0u; if (r.fin == 7u) { var o = boardS(pB, 0.0); o.a = mix(o.a * 0.6, c3(0.63, 0.60, 0.53), smoothstep(0.1, -0.15, V[8])); o.r = 0.9; return o; }
  let mid = V[0]; let fine = V[1]; let wv = V[9] + 0.05 + 0.02 * V[15]; let fl = V[8] + 0.018 * V[7] + 0.35 * max(wv - 0.2, 0.0); let gone = smoothstep(0.30, 0.306, fl); let curl = smoothstep(0.24, 0.30, fl) * (1.0 - gone); let hair = line(CV[0].y, 0.0035) * smoothstep(-0.05, 0.3, V[2]); var hh = 0.0009 * V[6] + 0.0003 * fine + 0.004 * curl * curl * (0.5 + CV[1].x) - 0.0013 * hair; if (r.fin == 5u) { hh += 0.0032 * smoothstep(-0.1, 0.45, V[7] + 0.5 * fine); }
  var a = mix(c3(0.70, 0.66, 0.565), c3(0.62, 0.55, 0.43), sat(tint * 0.6 + 0.3 * mid)) * (0.95 + 0.12 * fine); a *= 1.0 - 0.5 * line(CV[1].y, 0.028) * smoothstep(0.21, 0.29, fl); a *= 1.0 + 0.4 * line(fl - 0.301, 0.007); let along = select(r.q.x, r.q.y, lz); let lath = 0.5 + 0.5 * sin(along * 165.0); var o = sk(hh, a, 0.93); o = over(o, sk(-0.0008 + 0.0004 * lath, c3(0.55, 0.50, 0.42) * (0.9 + 0.2 * mid) * (0.93 + 0.07 * lath), 0.95), gone);
  if (r.fin != 5u && r.fin != 4u) { let pop = smoothstep(0.455, 0.462, fl + 0.015 * V[15]); let m = smoothstep(0.80, 0.70, abs(fract(along / 0.038) - 0.5) * 2.0); o = over(o, sk(-0.015 + 0.007 * m, mix(c3(0.06, 0.05, 0.04), c3(0.42, 0.32, 0.22), m), 0.95), pop); }
  let tide = max(max(line(wv - 0.262, 0.012), 0.6 * line(wv - 0.296, 0.008)), 0.45 * line(wv - 0.325, 0.007)); o.a = mix(o.a, o.a * c3(0.78, 0.64, 0.42), smoothstep(0.255, 0.40, wv) * 0.9); o.a = mix(o.a, o.a * c3(0.55, 0.38, 0.21), tide * 0.9); o.a *= 1.0 - 0.8 * hair; o.a *= 1.0 - 0.25 * smoothstep(0.35, 0.0, r.e); return o;
}
// ---- doors
fn rectIn(q: vec2f, a: vec2f, b: vec2f) -> f32 { let d = min(q - a, b - q); return min(d.x, d.y); }
fn panels(ty: u32, l: vec3f, d: vec3f) -> vec2f { // depth inside the nearest panel, is it glass
  let q = vec2f(l.x, l.y); let H = d.y; let W = d.x; let st = 0.105; if (ty == 0u) { let lr = -H + 0.86; let a = max(rectIn(vec2f(abs(q.x), q.y), vec2f(0.05, -H + 0.23), vec2f(W - st, lr - 0.10)), rectIn(vec2f(abs(q.x), q.y), vec2f(0.05, lr + 0.10), vec2f(W - st, H - 0.115))); return vec2f(a, 0.0); }
  if (ty == 1u) { let y = H - 0.62; let k = (2.0 * W - 2.0 * st) / 3.0; let i = clamp(floor((q.x + W - st) / k), 0.0, 2.0); let x = q.x + W - st - (i + 0.5) * k; return vec2f(max(rectIn(q, vec2f(-W + st, y + 0.06), vec2f(W - st, H - st)), rectIn(vec2f(x, q.y), vec2f(-k * 0.5 + 0.035, -H + 0.2), vec2f(k * 0.5 - 0.035, y - 0.06))), 0.0); }
  if (ty == 3u) { let g = rectIn(vec2f(abs(q.x), abs(q.y - (H - 0.55))), vec2f(0.014, 0.014), vec2f(W - st, 0.42)); return vec2f(max(rectIn(q, vec2f(-W + st, -H + 0.24), vec2f(W - st, H - 1.12)), g), step(0.0, g)); } return vec2f(-1.0, 0.0);
}
fn leafAsk(p: vec3f, h: Hit) { let ty = h.seed & 7u; let l = h.lp; let turned = h.dim.y - 0.12 < abs(l.y) && ty != 2u && ty != 4u; askGloss(select(vec2f(l.x, l.y), vec2f(l.y, l.x), turned), p); Q[15] = vec4f(p * 11.0, 2.0); Q[10] = vec4f(p.x * 15.0, p.y * 0.8, p.z * 15.0, 1.0); }
fn leafS(p: vec3f, h: Hit) -> Sk {
  let ty = h.seed & 7u; let l = h.lp; let d = h.dim; let face = abs(l.z) > d.z - 0.006; let pn = panels(ty, l, d); let hue = rs1(h.seed, 3u); var a0 = select(select(c3(0.69, 0.63, 0.50), c3(0.28, 0.17, 0.11), hue > 0.45), c3(0.37, 0.42, 0.34), hue > 0.78); if (ty == 3u) { a0 = c3(0.38, 0.46, 0.38); } if (ty == 2u) { a0 = c3(0.72, 0.68, 0.59); }
  let hv = select(1.03, 0.92, ty == 0u); let fy = l.y + d.y; let gv = vec2f((l.x - d.x + 0.05) * 1.3, (fy - hv - 0.05) * 0.75) * 6.0; let grip = exp(-dot(gv, gv)); let e = d.x - abs(l.x); var o = gloss(a0, 0.10 * grip + 0.05 * smoothstep(0.16, 0.0, fy) + 0.10 * smoothstep(0.006, 0.0, e));
  if (face) { let z = pn.x; if (z > -0.001) { o.h += select(-0.009, -0.0035 - 0.0055 * smoothstep(0.006, 0.020, z) + 0.0025 * line(z - 0.012, 0.006), z < 0.022); o.a *= (1.0 - 0.50 * line(z - 0.0215, 0.004) - 0.25 * line(z, 0.0022)) * (1.0 - 0.18 * smoothstep(0.012, 0.0, abs(z - 0.010))); if (pn.y > 0.5 && z > 0.02) { let wire = max(line(fract((l.x + l.y) / 0.018) - 0.5, 0.05), line(fract((l.x - l.y) / 0.018) - 0.5, 0.05)); o = sk(-0.009, mix(c3(0.13, 0.14, 0.125), c3(0.30, 0.30, 0.27), wire * 0.5) * (0.8 + 0.5 * V[0]), 0.16 + 0.30 * sat(V[0] + 0.3)); } }
    else if (ty < 2u) { o.a *= 1.0 - 0.35 * line(abs(abs(l.x) - (d.x - 0.105)), 0.0012) * step(d.y - 0.115, abs(l.y)); }
    if (ty != 4u) { let rr = length(vec2f(l.x - d.x + 0.062, fy - hv + 0.012)); let k = 1.0 - smoothstep(0.0265, 0.0275, rr); o = over(o, Sk(0.0045 - 0.002 * smoothstep(0.018, 0.027, rr), c3(0.36, 0.26, 0.14), 0.45, 0.6), k); let kh = max(abs(l.x - d.x + 0.062) - 0.003 - 0.002 * step(fy, hv - 0.075), abs(fy - hv + 0.073) - 0.010); o = over(o, sk(-0.006, vec3f(0.006), 0.95), smoothstep(0.0008, -0.0004, kh)); } }
  if (ty == 4u) { let j = line(0.0475 - abs(fract((l.x + 5.0) / 0.095) - 0.5) * 0.095, 0.004); o.h -= 0.004 * j; o.a *= 1.0 - 0.7 * j; }
  o.a = mix(o.a, o.a * c3(0.60, 0.48, 0.36), sat(grip * 1.1) * (0.8 + 0.5 * V[15])); o.r = mix(o.r, 0.30, grip * 0.5); o.a *= 1.0 - 0.30 * smoothstep(0.30, 0.0, fy + 0.10 * V[0]); o.a *= 1.0 - 0.13 * smoothstep(0.2, 0.5, V[10]); return o;
}
// ---- everything
fn skin(p: vec3f, n: vec3f, h: Hit, col: bool) -> Sk {
  let m = h.mat; let l = h.lp; let d = h.dim; let s = h.seed; clearQ();
  let rm = roomA(n, h); let inroom = m < 100u;
  // first what each thing asks: 0 broad mottling, 1 fine, 2 one large wave, 6 chips, 7 grit, 8 own
  let g0 = alongG(h); let back = m == 111u && l.z < -d.z + 0.02 && abs(l.x) < d.x - 0.012; let x = abs(l.x) - h.tag.x; let y = l.y - (d.y - h.tag.y); let up = y > x; let sty = s & 3u; var ge = min(d.x - 0.043 - abs(l.x), d.y - 0.043 - abs(l.y)); if (sty != 0u) { ge = min(ge, abs(l.x) - 0.010); } if (sty == 1u) { ge = min(ge, abs(l.y) - 0.010); } let sid = floor(l.y / 0.17 + 0.5);
  if (inroom) { if (rm.face == 0) { floorAsk(rm, p, h, col); } else if (rm.face == 2) { ceilAsk(rm, p, h); } else { wallAsk(rm, p, h, col); } } else { Q[0] = vec4f(p * 7.0, 4.0); Q[7] = vec4f(p * 90.0, 1.0); }
  switch (m) {
    case 101u: { leafAsk(p, h); }
    case 100u: { askGloss(g0, p); } case 129u: { askGloss(select(vec2f(x, l.y), vec2f(y, l.x), up), p); } case 110u: { askGloss(select(vec2f(l.x, l.y), vec2f(l.y, l.x), d.y - 0.043 < abs(l.y)), p); Q[10] = vec4f(p.x * 24.0, p.y * 1.3, p.z * 24.0, 1.0); }
    case 102u: { Q[0] = vec4f(p * 38.0, 4.0); } case 103u: { Q[0] = vec4f(p * 26.0, 4.0); } case 104u: { askGrain(g0, rs1(s, 2u)); Q[8] = vec4f(p * 13.0 + 4.0, 1.0); } case 105u: { Q[0] = vec4f(p * 16.0, 4.0); Q[3] = vec4f(p * vec3f(200.0, 14.0, 200.0), 1.0); }
    case 106u: { Q[8] = vec4f(p * vec3f(14.0, 5.0, 14.0), 4.0); Q[1] = vec4f(p * vec3f(20.0, 8.0, 20.0), 3.0); Q[0] = vec4f(p * 2.0 + 5.0, 4.0); Q[7] = vec4f(p * 1100.0, 1.0); } case 107u: { Q[2] = vec4f(l.x * 6.0, l.y * 0.7, 2.0, 1.0); Q[1] = vec4f(p * 26.0, 3.0); Q[7] = vec4f(l.x * 900.0, l.y * 900.0, 3.0, 1.0); }
    case 108u: { Q[0] = vec4f(p * 2.6 + 9.0, 5.0); Q[1] = vec4f(p * 9.0, 3.0); Q[7] = vec4f(p * 700.0, 1.0); } case 109u: { Q[0] = vec4f(p * 9.0, 4.0); Q[2] = vec4f(p * 5.0, 1.0); Q[8] = vec4f(p * 12.0 + 7.0, 4.0); CQ[0] = vec4f(p * 80.0, 1.0); }
    case 111u: { if (back) { pK = brickAt(l.x, l.y + 5.0); askBrick(p); } else { askGloss(vec2f(l.z, l.y), p); } }
    case 112u: { Q[0] = vec4f(p * 8.0, 4.0); Q[1] = vec4f(p * 13.0, 3.0); Q[7] = vec4f(l.x * 700.0, floor(l.z / 0.0034), 1.0, 1.0); Q[8] = vec4f(l.x * 95.0, 2.0, f32(s & 63u), 1.0); Q[6] = vec4f(p * 26.0, 4.0); } case 113u: { Q[0] = vec4f(p * 15.0, 5.0); Q[7] = vec4f(p * 120.0, 1.0); Q[1] = vec4f(p * 5.0, 3.0); } case 114u: { Q[0] = vec4f(p * 24.0, 4.0); }
    case 115u: { Q[0] = vec4f(p * 5.0, 4.0); Q[1] = vec4f(p * 40.0, 3.0); Q[2] = vec4f(p * 4.8 + 1.3 * sin(p.yzx * 5.0 + 1.7 * sin(p.zxy * 3.0)), 1.0); Q[8] = vec4f(p * 12.0 + 5.0 + 1.5 * sin(p.zxy * 9.0), 1.0); }
    case 116u: { askGloss(vec2f(l.z + l.y, l.x), p); Q[1] = vec4f(p * 14.0, 1.0); } case 117u: { Q[0] = vec4f(p * 9.0, 5.0); Q[1] = vec4f(p * 4.0, 3.0); } case 118u: { Q[0] = vec4f(p * 25.0, 3.0); } case 120u: { askGrain(g0, rs1(s, 2u)); Q[0] = vec4f(p * 5.0, 4.0); Q[2] = vec4f(p * 4.0, 1.0); CQ[0] = vec4f(p * 55.0, 1.0); }
    case 122u: { Q[2] = vec4f(p * 28.0, 1.0); } case 124u: { Q[0] = vec4f(p * 11.0, 4.0); CQ[0] = vec4f(p * 190.0, 1.0); } case 125u: { Q[8] = vec4f(p * 3.0 + 30.0, 5.0); Q[0] = vec4f(p * 5.0, 3.0); Q[7] = vec4f(p * 40.0, 1.0); } case 126u: { Q[1] = vec4f(p * 90.0, 3.0); } case 127u: { Q[0] = vec4f(p * vec3f(11.0, 4.0, 11.0), 4.0); } default: { }
  }
  bank(); cellbank(); if (inroom) { if (rm.face == 0) { return floorS(rm, p, h); } if (rm.face == 2) { return ceilS(rm, p, h); } return wallS(rm, p, h); } if (m == 101u) { return leafS(p, h); }
  let w = V[0]; let g = gr();
  switch (m) {
    case 100u: { var o = gloss(trimPaint(style(s)) * (0.95 + 0.1 * rs1(s, 1u)), 0.0); return o; }
    case 129u: { // architrave: moulded across its width, mitred at the corners
      let c = clamp(select(x, y, up), 0.0, h.tag.y); let t = c / max(h.tag.y, 0.01); let mit = line(x - y, 0.0018 + 0.0012 * rs1(s, 3u)) * step(0.0, y); var o = gloss(trimPaint(style(s)), 0.03 * smoothstep(0.02, 0.0, c)); if (abs(l.z) > d.z - 0.012) { var k = -0.005 * smoothstep(0.7, 1.0, t); if (h.tag.y > 0.08) { k = -0.007 * smoothstep(0.62, 0.18, t) + 0.004 * line(t - 0.74, 0.10) - 0.0035 * line(t - 0.60, 0.035) - 0.003 * line(t - 0.12, 0.04); } o.h += k - 0.0025 * mit; } o.a *= (1.0 - 0.75 * mit) * (1.0 - 0.30 * line(t - 0.60, 0.05) - 0.25 * line(t - 0.12, 0.05)); return o; }
    case 102u: { return Sk(0.0002 * V[7], mix(c3(0.50, 0.37, 0.19), c3(0.19, 0.13, 0.08), smoothstep(-0.25, 0.22, w)), 0.36 + 0.28 * sat(w + 0.4), 0.80 - 0.45 * smoothstep(0.0, 0.3, w)); }
    case 103u: { let k = smoothstep(0.16, 0.20, w); return sk(-0.0005 * k + 0.0005 * k * V[7], mix(c3(0.13, 0.12, 0.115), c3(0.33, 0.18, 0.10) * (1.0 + V[7]), k), mix(0.42, 0.95, k)); }
    case 104u: { let hue = rs1(s >> 4u, 5u); let base = mix(c3(0.30, 0.17, 0.10), c3(0.43, 0.29, 0.17), hue); let sc = line(V[8] - 0.45, 0.008); return sk(0.00012 * g.x - 0.0003 * sc, mix(base * (0.86 + 0.30 * g.y + 0.16 * g.x), c3(0.52, 0.40, 0.27), sc * 0.6) * (1.0 + 0.2 * w), 0.40 + 0.28 * sat(w + 0.25)); }
    case 105u: { let k = smoothstep(0.18, 0.25, w); var o = sk(-0.0002 * k, mix(c3(0.17, 0.095, 0.06), c3(0.44, 0.30, 0.18), k) * (0.9 + 0.25 * V[3]), mix(0.33, 0.68, k)); if (s == 9u) { let hole = 1.0 - smoothstep(0.13, 0.19, length(fract(l.xz / 0.013) - 0.5)); let star = step(length(l.xz), 0.10 + 0.025 * cos(atan2(l.z, l.x) * 6.0)); o.h -= 0.003 * hole * star; o.a = mix(c3(0.36, 0.24, 0.14) * (0.9 + 0.2 * V[3]), c3(0.05, 0.035, 0.03), hole * star); o.r = 0.5; } return o; }
    case 106u: { let ri = pow(1.0 - abs(V[1]) * 2.0, 3.0); return sk(0.0045 * V[8] + 0.0014 * ri, mix(c3(0.70, 0.67, 0.59), c3(0.54, 0.46, 0.35), sat(0.25 + 0.9 * w)) * (0.95 + 0.06 * V[7]) * (1.0 - 0.3 * line(w - 0.21, 0.03)), 0.95); }
    case 107u: { let ph = sin(l.x * 52.0 + 2.0 * V[2] + 1.2 * l.y); let hue = rs1(s, 4u); var a = select(select(c3(0.36, 0.17, 0.13), c3(0.30, 0.32, 0.24), hue > 0.4), c3(0.48, 0.40, 0.29), hue > 0.7); a = mix(a, vec3f(lum(a)) * c3(1.2, 1.08, 0.9) * 1.5, (0.5 + 0.5 * ph) * 0.35); let hem = line(l.y + d.y - 0.055, 0.003); return sk(0.009 * ph + 0.0016 * V[1] - 0.001 * hem, a * (0.9 + 0.12 * V[7] + 0.2 * w) * (1.0 - 0.3 * hem), 0.96); }
    case 108u: { let k = fract((l.x + 5.0) / 0.052); let str = max(max(line(k - 0.30, 0.10), line(k - 0.5, 0.05)), line(k - 0.70, 0.10)); let b = (fract(l.xz / vec2f(0.22, 0.26) + 0.5) - 0.5) * vec2f(0.22, 0.26); let tuft = exp(-dot(b, b) * 900.0); var a = mix(c3(0.62, 0.56, 0.45), c3(0.24, 0.27, 0.31), str * 0.8); a = mix(a, a * c3(0.72, 0.52, 0.32), smoothstep(0.10, 0.22, w) * 0.7 + 0.5 * line(w - 0.11, 0.03)); return sk(-0.011 * tuft + 0.006 * V[1], a * (0.95 + 0.08 * V[7]), 0.95); }
    case 109u: { let cz = line(CV[0].y, 0.02) * smoothstep(0.0, 0.3, V[2]); let o = sk(0.0002 * V[2], mix(c3(0.77, 0.75, 0.68), c3(0.52, 0.43, 0.30), sat(0.10 + 0.7 * w + 0.25 * cz)), 0.13 + 0.22 * sat(w + 0.25)); return over(o, sk(-0.0008, c3(0.09, 0.075, 0.07), 0.6), smoothstep(0.47, 0.48, V[8])); }
    case 110u: { if (ge > 0.0 && abs(l.z) > 0.004) { let dirt = sat(0.16 + 0.6 * w + 0.5 * smoothstep(0.05, 0.0, ge) + 0.3 * smoothstep(0.1, 0.5, V[10])); return sk(-0.009, mix(c3(0.055, 0.05, 0.048), c3(0.36, 0.33, 0.28), dirt * 0.35), 0.035 + 0.42 * dirt); } var o = gloss(c3(0.68, 0.63, 0.52), 0.05); o.h -= 0.006 * smoothstep(0.008, 0.0, ge + 0.008); return o; }
    case 111u: { if (back) { var o = brickS(pK, 0.05); o.a *= 0.62; return o; } return gloss(c3(0.62, 0.57, 0.46), 0.06); }
    case 112u: { let c = floor((l.x + 1.0) / 0.043); let cx = fract((l.x + 1.0) / 0.043); let ln = fract(l.z / 0.0034); let head = step(l.z, -0.095); let tx = step(0.06, cx) * step(cx, 0.94) * smoothstep(0.35, 0.45, ln) * smoothstep(0.95, 0.85, ln) * smoothstep(-0.12, 0.05, V[7]) * step(abs(l.z), 0.128); let hd = step(abs(l.z + 0.112), 0.010) * step(0.0, V[8]) * step(abs(l.x), 0.16); let ph = step(l.z, 0.02) * step(-0.07, l.z) * step(abs(c - 22.0), 1.0) * step(abs(l.x), 0.17); var a = mix(c3(0.62, 0.52, 0.34), c3(0.50, 0.38, 0.22), sat(0.5 + w)); a = mix(a, c3(0.16, 0.14, 0.12), max(tx * 0.5 * (1.0 - head), hd * 0.8) * (1.0 - ph)); a = mix(a, c3(0.28, 0.25, 0.21) * (1.0 + 1.2 * V[6]), ph * 0.8); return sk(0.006 * V[1], a, 0.94); }
    case 113u: { let k = smoothstep(0.17, 0.20, w + 0.05 * V[7]); let a = select(c3(0.58, 0.55, 0.44), c3(0.45, 0.46, 0.41), s == 7u); return sk(-0.0005 * k, mix(a * (1.0 + 0.4 * V[1]), c3(0.34, 0.18, 0.10) * (1.0 + 0.8 * V[7]), k), mix(0.46, 0.95, k)); }
    case 114u: { let f = fract(l.y / 0.075); return sk(0.003 * smoothstep(0.0, 0.12, min(f, 1.0 - f)) + 0.004 * w, mix(c3(0.095, 0.085, 0.08), c3(0.38, 0.35, 0.31), smoothstep(0.05, 0.45, w) * smoothstep(0.3, 0.9, n.y)) * (1.0 + 0.6 * w), 0.97); }
    case 115u: { let vv = pow(1.0 - abs(V[2]), 26.0) + 0.5 * pow(1.0 - abs(V[8]), 22.0); if ((s & 8u) != 0u) { return sk(0.0006 * w, c3(0.24, 0.235, 0.23) * (1.0 + 0.7 * w), 0.6); } if ((s & 1u) == 1u) { let q = l.xy / 0.1 + 20.0; let f = fract(q); let e = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) * 0.1; let id = h12(floor(q)); let mm = smoothstep(0.0008, 0.0025, e); return sk(-0.001 * (1.0 - mm) + 0.0008 * (id - 0.5), mix(c3(0.32, 0.28, 0.23), mix(c3(0.47, 0.36, 0.25), c3(0.57, 0.46, 0.33), id) * (1.0 + 0.6 * V[1]), mm), mix(0.9, 0.20, mm)); } return sk(0.0002 * w, mix(c3(0.68, 0.66, 0.61), c3(0.33, 0.33, 0.33), sat(vv * 0.75)) * (1.0 + 0.25 * w) * mix(vec3f(1.0), c3(0.86, 0.74, 0.55), sat(w + 0.3)), 0.30 + 0.25 * sat(w + 0.3)); }
    case 116u: { // stair: painted at the sides, bare and dished where the feet went under a lost runner
      let ax = abs(l.x); let bare = smoothstep(0.004, -0.004, ax - d.x + 0.13 + 0.004 * V[1]); let fx = (l.x - 0.06) / 0.20; let foot = exp(-fx * fx); let tread = step(0.7, n.y); var o = gloss(select(c3(0.67, 0.61, 0.49), c3(0.25, 0.16, 0.105), rs1(s, 8u) > 0.4), 0.03); o = over(o, sk(0.0003 * g.y - 0.0045 * foot * tread, mix(c3(0.45, 0.33, 0.22), c3(0.61, 0.48, 0.34), sat(0.5 + 0.6 * g.y + 0.3 * (h11(sid) - 0.5))) * (0.9 + 0.2 * g.x) * (1.0 - 0.15 * foot), 0.62 - 0.12 * foot), bare); let tack = 1.0 - smoothstep(0.0015, 0.0028, length(vec2f(ax - d.x + 0.145, fract(l.y / 0.05) * 0.05 - 0.025))); o.a *= 1.0 - 0.8 * tack * (1.0 - tread); let du = sat(0.35 + 0.5 * w - 0.35 * foot) * tread; o.a = mix(o.a, c3(0.48, 0.44, 0.385), du * 0.6); o.r = mix(o.r, 0.95, du); return o; }
    case 117u: { let e = min(d.x - abs(l.x), d.y - abs(l.y)); let k = smoothstep(0.16, 0.30, w + 0.35 * smoothstep(0.10, 0.0, e)); let dust = sat(0.10 + 0.4 * V[1]); return Sk(0.0, mix(c3(0.80, 0.81, 0.79) * (1.0 - 0.5 * dust), c3(0.12, 0.09, 0.07), k), 0.025 + 0.10 * dust + 0.6 * k, 1.0 - k); }
    case 118u: { let a = select(c3(0.10, 0.065, 0.05), select(c3(0.17, 0.10, 0.065), c3(0.74, 0.70, 0.60), s == 3u || s == 2u), s > 0u); return sk(0.0, a * (1.0 + 0.4 * w), 0.28 + 0.2 * sat(w)); }
    case 119u: { return sk(0.0, c3(0.10, 0.09, 0.08), 0.4); }
    case 120u: { let cz = line(CV[0].y, 0.02) * smoothstep(0.0, 0.3, V[2]); return sk(0.00008 * g.y - 0.0001 * cz, mix(c3(0.145, 0.085, 0.06), c3(0.24, 0.14, 0.09), sat(0.5 + 0.7 * g.y)) * (1.0 + 0.4 * w), 0.17 + 0.25 * sat(w + 0.3) + 0.2 * cz); }
    case 121u: { return sk(0.0, vec3f(1.0), 0.3); }
    case 122u: { return sk(0.0008 * V[7], mix(c3(0.70, 0.67, 0.60), c3(0.46, 0.42, 0.36), sat(0.5 + V[2])), 0.95); }
    case 123u: { return sk(0.0, c3(0.42, 0.39, 0.35), 0.95); }
    case 124u: { let seam = line(abs(l.y) - d.y + 0.022, 0.0025) * step(0.2, fract(l.x / 0.005)); return sk(0.0006 * CV[0].y + 0.0012 * w + 0.0006 * seam, mix(c3(0.29, 0.175, 0.105), c3(0.46, 0.32, 0.21), smoothstep(0.05, 0.4, w)) * (0.75 + 0.5 * CV[0].y), 0.50 + 0.2 * w); }
    case 125u: { let fl = V[8]; let k = smoothstep(0.30, 0.31, fl); if ((s & 1u) == 1u && abs(d.x - d.z) < 0.001) { let r = length(l.xz) / d.x; let pet = 0.5 + 0.5 * cos(atan2(l.z, l.x) * 12.0); return sk(0.009 * sin(r * 21.0) * step(r, 0.96) * mix(1.0, pet, step(0.25, r) * step(r, 0.72)), c3(0.67, 0.62, 0.52) * (1.0 + 0.3 * fl) * (0.86 + 0.14 * sin(r * 21.0)), 0.93); } let c = select(l.y / d.y, l.z / d.z, abs(l.y / d.y) < abs(l.z / d.z)); return sk(0.010 * cos(c * 9.4) + 0.004 * step(0.45, c) - 0.004 * step(c, -0.6) - 0.0008 * k, mix(c3(0.67, 0.625, 0.525), c3(0.54, 0.50, 0.42), k) * (1.0 + 0.25 * w) * (1.0 - 0.18 * sat(0.5 - 0.5 * cos(c * 9.4))), 0.92); }
    case 126u: { return sk(0.0002 * V[1], c3(0.42, 0.29, 0.18) * (1.0 + 0.35 * V[1] + 0.4 * w), 0.70); }
    case 127u: { let wv = sin((l.x + l.y) * 1600.0) * 0.5 + 0.5; return sk(0.006 * w, mix(c3(0.20, 0.175, 0.15), c3(0.31, 0.275, 0.23), wv) * (1.0 + 0.5 * w), 0.96); }
    case 128u: { let q = l.xz / 0.052; let dia = min(abs(fract(q.x + q.y) - 0.5), abs(fract(q.x - q.y) - 0.5)); let wire = smoothstep(0.10, 0.045, dia); return sk(-0.004 + 0.004 * wire, mix(c3(0.035, 0.03, 0.028), c3(0.30, 0.20, 0.13) * (1.0 + V[7]), wire), 0.85); }
    default: { return sk(0.0, vec3f(0.3), 0.8); }
  }
}
// the broad shape lies this much below the skin, so that every hollow of the skin is still outside it
fn sunk(m: u32) -> f32 { if (m < 100u) { return 0.016; } switch (m) { case 101u, 110u: { return 0.010; } case 108u: { return 0.012; } case 125u: { return 0.011; } case 129u: { return 0.009; } case 116u, 128u: { return 0.005; } case 100u, 105u, 111u: { return 0.006; } default: { return 0.0012; } } }
fn scene_macro(p: vec3f, h: Hit) -> f32 { return sunk(h.mat) + sway(p, h); }
fn sway(p: vec3f, h: Hit) -> f32 { // nothing in an old house is flat; cloth hangs in folds
  let m = h.mat; let l = h.lp; var q = vec3f(0.0); var a = 0.0; if (m < 100u) { q = p * 0.85; a = 0.0055; } else if (m == 106u) { q = vec3f(l.x * 9.0 + 0.9 * l.y, p.y * 1.5, l.z * 5.0); a = -0.013; } else if (m == 107u) { q = vec3f(l.x * 6.0, l.y * 0.7, 2.0); a = 1.0; } else if (m == 127u) { q = vec3f(l.x * 12.0, p.y * 1.8, l.z * 5.0); a = -0.010; } else if (m == 108u) { q = p * 4.0; a = -0.006; } else { return 0.0; }
  let v = gn(q); if (m == 107u) { return -0.007 * sin(l.x * 52.0 + 2.0 * v + 1.2 * l.y); } return a * v;
}
fn scene_micro(p: vec3f, n: vec3f, h: Hit) -> f32 { return skin(p, n, h, false).h + sunk(h.mat); }
fn scene_material(p: vec3f, n: vec3f, ng: vec3f, h: Hit, c: Ctx) -> Mat {
  let k = skin(p, ng, h, true); var m = mat0(max(k.a, vec3f(0.004)), clamp(k.r, 0.03, 1.0)); m.metal = k.m; if (h.mat == 121u) { m.glow = vec3f(40.0, 19.0, 6.5); return m; }
  if (h.mat >= 100u && h.mat != 119u && h.mat != 123u) { // dust on whatever faces up, dirt in the corners, corners rubbed
    let up = smoothstep(0.45, 0.95, n.y) * sat(c.sky + 0.35); let f = V[0]; let d = up * sat(0.68 + 0.9 * f + 0.15 * V[7]) * select(1.0, 0.25, h.mat == 116u || h.mat == 112u); m.albedo = mix(m.albedo, srgb(vec3f(0.52, 0.475, 0.42)) * (0.9 + 0.3 * f), d * 0.78); m.rough = mix(m.rough, 0.96, d); m.metal *= 1.0 - d; if (h.mat != 117u && h.mat != 110u) { m.albedo *= 1.0 - 0.38 * c.cav; } }
  else if (h.mat < 100u) { m.albedo *= 1.0 - 0.30 * c.cav; let led = smoothstep(0.4, 0.9, n.y) * (1.0 - smoothstep(0.5, 0.75, ng.y)); m.albedo = mix(m.albedo, srgb(vec3f(0.50, 0.455, 0.40)), led * 0.75); m.rough = mix(m.rough, 0.96, led); }
  if (h.mat == 109u && ng.y > 0.5 && (h.seed & 1u) == 1u) { m.albedo = mix(m.albedo, srgb(vec3f(0.40, 0.33, 0.25)), 0.5); }
  return m;
}
