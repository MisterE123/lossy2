//! "The Rig": oil platforms of different makers, ages and heights, grown together over a grey sea at the end of the light.
//! Platforms stand on scattered sites, each on its own axis with its own trade; bridges follow the neighbour graph of the sites.
//! Within one platform a ring walk along the rail is always kept clear, so every bridge leads to every other.
//! Building order (Prim.layer): 1 decks and walls, 2 openings cut through them, 3 things.
use super::*;
use std::f32::consts::PI;
const GAP: f32 = 37.0;
const REACH: f32 = 78.0;
pub const SEA: f32 = -28.5;
// materials, see shaders/rig.wgsl. seed = colour | damage << 4 | chance << 8
const DECK: u32 = 1; // plate with worn non-slip paint on top, primer and rust below; tag.x 1 = stair tread
const GRATE: u32 = 2; // bar grating; bars run along local z
const STEEL: u32 = 3; // painted steel of every kind
const IRON: u32 = 4; // bare rusted iron
const LEG: u32 = 5; // steel that stands in the sea
const CLAD: u32 = 6; // aluminium jacket over lagging
const WALL: u32 = 7; // house wall: +z side is outdoors (ribbed steel), -z side lined
const LINO: u32 = 8; // floor covering
const WOOD: u32 = 9;
const RUBBER: u32 = 10; // cable, hose, tyre
const LIT: u32 = 11; // tag.x 0 sodium, 1 tube, 2 flame-warm bulb
const CLOTH: u32 = 12;
const PANEL: u32 = 13; // instrument front, +z
const GLASS: u32 = 14; // dead lamps, bottles, dials
const WHITE: u32 = 15; // enamel, china, melamine
const BOXY: u32 = 16; // container: corrugated sheet
const ROPE: u32 = 17;
const GRP: u32 = 18; // moulded plastic: lifeboats, hard hats
const CEIL: u32 = 19;
const CONC: u32 = 20;
const FLANGE: u32 = 21; // ring with bolts, axis local y
const WOOL: u32 = 22; // lagging laid bare
const PAPERED: u32 = 23; // wall of a house
// colours
const GREY: u32 = 0; const YELLOW: u32 = 1; const BUFF: u32 = 2; const BLUE: u32 = 3; const GREEN: u32 = 4; const OXIDE: u32 = 5; const RED: u32 = 6; const SLATE: u32 = 7; const PALE: u32 = 8; const TAR: u32 = 9;

fn sd(c: u32, dam: u32, r: &R) -> u32 { c | dam.min(15) << 4 | (r.u() & 0xffff) << 8 }
#[derive(Clone, Copy)] struct Fr { o: Vec3, q: Quat }
impl Fr {
    fn new(o: Vec3, yaw: f32) -> Self { Fr { o, q: Quat::from_rotation_y(yaw) } }
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 { self.o + self.q * vec3(x, y, z) }
    fn on(&self, x: f32, y: f32, z: f32, yaw: f32) -> Fr { Fr { o: self.at(x, y, z), q: self.q * Quat::from_rotation_y(yaw) } }
    fn tip(&self, rx: f32, rz: f32) -> Fr { Fr { o: self.o, q: self.q * Quat::from_rotation_x(rx) * Quat::from_rotation_z(rz) } }
}
/// a frame at a whose z runs to b, y as near up as can be; and the length
fn along(a: Vec3, b: Vec3) -> (Fr, f32) { let d = b - a; let l = d.length().max(1e-4); let z = d / l; let x = if z.y.abs() > 0.999 { Vec3::X } else { Vec3::Y.cross(z).normalize() }; let y = z.cross(x); (Fr { o: a, q: Quat::from_mat3(&Mat3::from_cols(x, y, z)) }, l) }
/// chance that can be asked in the middle of building something
struct R(std::cell::RefCell<Rng>);
impl R { fn new(v: &[u32]) -> R { R(Rng::new(v).into()) } fn u(&self) -> u32 { self.0.borrow_mut().u() } fn f(&self) -> f32 { self.0.borrow_mut().f() } fn range(&self, a: f32, b: f32) -> f32 { self.0.borrow_mut().range(a, b) } fn int(&self, a: i32, b: i32) -> i32 { self.0.borrow_mut().int(a, b) } fn chance(&self, p: f32) -> bool { self.0.borrow_mut().chance(p) } fn about(&self, m: f32, s: f32) -> f32 { self.0.borrow_mut().about(m, s) } fn pick<'a, T>(&self, v: &'a [T]) -> &'a T { self.0.borrow_mut().pick(v) } }

#[derive(Clone, Copy, PartialEq, Debug)] enum T { Process, Drill, Quarters, Yard, Pumps, Control, Wells, Tanks }
use T::*;
const KINDS: [T; 8] = [Process, Quarters, Drill, Pumps, Yard, Wells, Control, Tanks];
#[derive(Clone, Debug)] struct Exit { to: u32, face: u8, t: f32, pad: Vec3, out: Vec3 }
#[derive(Clone, Debug)] struct Site { key: u32, c: Vec3, yaw: f32, kind: T, hx: f32, hz: f32, col: u32, acc: u32, dam: u32, legs: u32, exits: Vec<Exit> }
impl Site { fn fr(&self) -> Fr { Fr::new(self.c, self.yaw) } }
/// any two joined with no third inside the circle that spans them: such lines never cross
fn joined(s: &[(Vec3, u32)], max: f32) -> Vec<(usize, usize)> { let mut v = vec![]; for i in 0..s.len() { for j in 0..s.len() { if s[i].1 >= s[j].1 { continue; } let d = s[i].0.distance_squared(s[j].0); if d > max * max { continue; } let m = (s[i].0 + s[j].0) * 0.5; if (0..s.len()).any(|k| k != i && k != j && s[k].0.distance_squared(m) < d * 0.25) { continue; } v.push((i, j)); } } v }
const PAD: f32 = 1.45;
/// platforms and bridges near the box; those within 150 m of it are complete and always the same
fn net(seed: u32, a: &Aabb) -> (Vec<Site>, Vec<(usize, usize)>) {
    let s = sites(hash(&[seed, 0x51]), GAP, &a.grow(235.0)); let l = joined(&s, REACH); let first = |k: u32| hash(&[k, 5]) as usize % KINDS.len();
    let mut w: Vec<Site> = s.iter().map(|(p, k)| {
        let mut i = first(*k); let near: Vec<(usize, u32)> = s.iter().filter(|q| q.1 != *k && q.0.distance(*p) < GAP * 1.9).map(|q| (first(q.1), q.1)).collect();
        if near.iter().any(|n| n.0 == i && n.1 < *k) { for n in 0..KINDS.len() { let j = (hash(&[*k, 6]) as usize + n * 3) % KINDS.len(); if near.iter().all(|q| q.0 != j) { i = j; break; } } }
        let r = R::new(&[*k, 1]); let kind = KINDS[i];
        let (hx, hz) = match kind { Process => (r.range(9.0, 11.0), r.range(9.5, 11.5)), Drill => (r.range(9.5, 11.0), r.range(10.0, 11.5)), Quarters => (r.range(7.6, 9.0), r.range(11.2, 13.0)), Yard => (r.range(8.0, 10.5), r.range(8.5, 12.0)), Pumps => (r.range(7.8, 9.2), r.range(11.0, 13.0)), Control => (r.range(7.5, 9.5), r.range(8.0, 10.0)), Wells => (r.range(7.0, 9.0), r.range(9.0, 12.0)), Tanks => (r.range(6.5, 9.0), r.range(6.5, 9.5)) };
        let y = 2.6 * noise(*p * 0.017, 77) + r.range(-1.3, 1.3);
        Site { key: *k, c: *p + Vec3::Y * y, yaw: r.range(0.0, PI), kind, hx, hz, col: *r.pick(&[GREY, BUFF, BLUE, GREEN, PALE, SLATE, YELLOW, GREY]), acc: *r.pick(&[YELLOW, YELLOW, RED, OXIDE, BUFF]), dam: r.about(8.0, 3.0).clamp(2.0, 14.0) as u32, legs: if kind == Drill || kind == Yard { *r.pick(&[0, 2, 2]) } else { *r.pick(&[0, 0, 0, 1, 0, 2]) }, exits: vec![] } }).collect();
    let mut want: Vec<Vec<(u32, u8, f32)>> = vec![vec![]; w.len()];
    for &(i, j) in &l { for (a, b) in [(i, j), (j, i)] { let v = Quat::from_rotation_y(-w[a].yaw) * (w[b].c - w[a].c); let q = &w[a]; let e = if v.x.abs() / q.hx > v.z.abs() / q.hz { (if v.x > 0.0 { 0 } else { 1 }, v.z / v.x.abs() * q.hx) } else { (if v.z > 0.0 { 2 } else { 3 }, v.x / v.z.abs() * q.hz) }; want[a].push((w[b].key, e.0, e.1)); } }
    for (q, mut e) in w.iter_mut().zip(want) {
        for f in 0..4u8 { let lim: f32 = if f < 2 { q.hz - 2.0 } else { q.hx - 2.0 }; let mut v: Vec<usize> = (0..e.len()).filter(|&i| e[i].1 == f).collect(); v.sort_by(|a, b| e[*a].2.total_cmp(&e[*b].2).then(e[*a].0.cmp(&e[*b].0))); let n = v.len(); let gap = if n > 1 { 4.2f32.min(2.0 * lim / (n - 1) as f32) } else { 4.2 };
            for k in 0..n { let lo = if k > 0 { e[v[k - 1]].2 + gap } else { -lim }; let hi = lim - (n - 1 - k) as f32 * gap; e[v[k]].2 = e[v[k]].2.max(lo).min(hi); } }
        let fr = q.fr(); for (to, f, t) in e { let (p, out) = match f { 0 => (fr.at(q.hx + PAD * 0.8, 0.0, t), Vec3::X), 1 => (fr.at(-q.hx - PAD * 0.8, 0.0, t), Vec3::NEG_X), 2 => (fr.at(t, 0.0, q.hz + PAD * 0.8), Vec3::Z), _ => (fr.at(t, 0.0, -q.hz - PAD * 0.8), Vec3::NEG_Z) }; q.exits.push(Exit { to, face: f, t, pad: p, out: fr.q * out }); }
        q.exits.sort_by_key(|e| e.to); }
    (w, l)
}

struct S<'a> { o: &'a mut Plan, r: R, col: u32, acc: u32, dam: u32, used: Vec<[f32; 4]> }
type P3 = [f32; 3];
impl S<'_> {
    fn sc(&self, c: u32) -> u32 { let d = (self.dam as i32 + self.r.int(-3, 3)).clamp(1, 15) as u32; sd(c, d, &self.r) }
    fn put(&mut self, p: Prim, m: u32, s: u32) { self.o.add(p.mat(m).seed(s).layer(3)); }
    fn bx(&mut self, f: &Fr, c: P3, h: P3, rd: f32, m: u32, s: u32) { self.put(Prim::cuboid(f.at(c[0], c[1], c[2]), f.q, h.into(), rd.min(h[0].min(h[1]).min(h[2]) * 0.95)), m, s); }
    fn base(&mut self, f: &Fr, c: P3, h: P3, m: u32, s: u32) { self.o.add(Prim::cuboid(f.at(c[0], c[1], c[2]), f.q, h.into(), 0.004).mat(m).seed(s).layer(1)); }
    fn cut(&mut self, f: &Fr, c: P3, h: P3, m: u32, s: u32) { self.o.add(Prim::cuboid(f.at(c[0], c[1], c[2]), f.q, h.into(), 0.0).mat(m).seed(s).carve().layer(2)); }
    fn rod(&mut self, f: &Fr, a: P3, b: P3, r: f32, m: u32, s: u32) { self.rodw(f.at(a[0], a[1], a[2]), f.at(b[0], b[1], b[2]), r, m, s); }
    fn rodw(&mut self, a: Vec3, b: Vec3, r: f32, m: u32, s: u32) { self.put(Prim::rod(a, b, r, r), m, s); }
    fn pipe(&mut self, f: &Fr, a: P3, b: P3, r: f32, inner: f32, m: u32, s: u32) { self.put(Prim::pipe(f.at(a[0], a[1], a[2]), f.at(b[0], b[1], b[2]), r, inner, 0.004f32.min(r * 0.3)), m, s); }
    fn cyl(&mut self, f: &Fr, c: P3, r: f32, hh: f32, m: u32, s: u32) { self.put(Prim::cylinder(f.at(c[0], c[1], c[2]), f.q, r, hh, 0.0, 0.006f32.min(r * 0.3)), m, s); }
    fn ell(&mut self, f: &Fr, c: P3, h: P3, m: u32, s: u32) { self.put(Prim::ellipsoid(f.at(c[0], c[1], c[2]), f.q, h.into()), m, s); }
    fn hang(&mut self, a: Vec3, b: Vec3, sag: f32, r: f32, m: u32, s: u32) { self.put(Prim::bezier(a, (a + b) * 0.5 - Vec3::Y * sag * 2.0, b, r, r, 1.0), m, s); }
    /// ring whose axle is local y of the frame
    fn ring(&mut self, f: &Fr, c: P3, ring: f32, tube: f32, m: u32, s: u32) { self.put(Prim::torus(f.at(c[0], c[1], c[2]), f.q, ring, tube, 3.2), m, s); }
    /// rolled section from a to b: web and two flanges
    fn beam(&mut self, a: Vec3, b: Vec3, hh: f32, hw: f32, s: u32) { let (g, l) = along(a, b); let t = (hh * 0.055).max(0.007); self.base(&g, [0.0, 0.0, l * 0.5], [t * 0.7, hh, l * 0.5], STEEL, s); for y in [-1.0, 1.0] { self.base(&g, [0.0, y * (hh - t), l * 0.5], [hw, t, l * 0.5], STEEL, s); } }
    /// column: a wide-flange section upright at (x,z) from y0 to y1
    fn col(&mut self, f: &Fr, x: f32, z: f32, y0: f32, y1: f32, h: f32, s: u32) { let (c, e) = ((y0 + y1) * 0.5, (y1 - y0) * 0.5); self.bx(f, [x, c, z], [0.008, e, h], 0.002, STEEL, s); for k in [-1.0, 1.0] { self.bx(f, [x, c, z + k * h], [h * 0.95, e, 0.009], 0.002, STEEL, s); } self.bx(f, [x, y0 + 0.012, z], [h * 1.6, 0.013, h * 1.7], 0.003, STEEL, s); }
    /// handrail with knee rail and kick plate, from a to b (feet of the end posts)
    fn rail(&mut self, a: Vec3, b: Vec3, s: u32) { let (g, l) = along(a, b); if l < 0.12 { return; } let up = g.q.conjugate() * Vec3::Y; let u = |h: f32, z: f32| -> P3 { [up.x * h, up.y * h, up.z * h + z] }; let worn = self.r.chance(0.10) && l > 3.0; let n = (l / self.r.range(1.35, 1.75)).ceil().max(1.0) as i32; let bent = self.r.range(-0.012, 0.012);
        self.rod(&g, u(1.08, 0.0), u(1.08, l), 0.0215, STEEL, s); if worn { let (p, q) = (g.at(0.0, 0.0, 0.0) + Vec3::Y * 0.6, g.at(0.0, 0.0, l) + Vec3::Y * 0.6); self.hang(p, q, 0.05, 0.011, ROPE, s); } else { self.rod(&g, u(0.57, 0.0), u(0.57, l), 0.0165, STEEL, s); }
        self.bx(&g, [0.012, 0.075, l * 0.5], [0.0055, 0.07, l * 0.5], 0.002, STEEL, s); for i in 0..=n { let z = l * i as f32 / n as f32 + if i > 0 && i < n { self.r.range(-0.1, 0.1) } else { 0.0 }; let mut q = u(1.08, z); q[0] += if i > 0 && i < n { bent } else { 0.0 }; self.rod(&g, [0.0, -0.02, z], q, 0.0215, STEEL, s); } }
    /// rails round a rectangle, leaving gaps: (side 0 +x, 1 -x, 2 +z, 3 -z; from; to)
    fn rails(&mut self, f: &Fr, x0: f32, x1: f32, z0: f32, z1: f32, y: f32, gaps: &[(u8, f32, f32)], s: u32) { for side in 0..4u8 { let (lo, hi) = if side < 2 { (z0, z1) } else { (x0, x1) }; let mut g: Vec<(f32, f32)> = gaps.iter().filter(|g| g.0 == side).map(|g| (g.1, g.2)).collect(); g.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut at = lo; g.push((hi, hi)); for (a, b) in g { let a = a.min(hi); if a - at > 0.12 { let p = |t: f32| match side { 0 => f.at(x1, y, t), 1 => f.at(x0, y, t), 2 => f.at(t, y, z1), _ => f.at(t, y, z0) }; self.rail(p(at), p(a), s); } at = at.max(b); } } }
    /// open steel stair: f at the foot, rising along +z. half width hw
    fn stair(&mut self, f: &Fr, hw: f32, h: f32, run: f32, s: u32, rails: (bool, bool)) { let n = (h / 0.19).round().max(1.0) as i32; let (dy, dz) = (h / n as f32, run / n as f32); let k = self.sc(self.col);
        for i in 0..n { let y = dy * (i + 1) as f32; self.o.add(Prim::cuboid(f.at(0.0, y - 0.054, dz * (i as f32 + 0.5)), f.q, vec3(hw - 0.01, 0.054, (dz * 0.5 + 0.02).max(0.11)), 0.004).tag(1.0, 0.0).mat(DECK).seed(k).layer(3)); }
        for (x, on) in [(-1.0f32, rails.0), (1.0, rails.1)] { let (a, b) = (f.at(x * hw, 0.0, -0.10), f.at(x * hw, h, run)); let (g, l) = along(a, b); self.bx(&g, [0.0, 0.0, l * 0.5], [0.007, 0.13, l * 0.5], 0.002, STEEL, s); if on { self.rail(f.at(x * hw, dy, dz * 0.5), f.at(x * hw, h, run - dz * 0.5), s); } } }
    fn ladder(&mut self, f: &Fr, y0: f32, y1: f32, cage: bool) { let s = self.sc(YELLOW); for x in [-0.21, 0.21] { self.rod(f, [x, y0, 0.0], [x, y1 + 1.0, 0.0], 0.018, STEEL, s); } let mut y = y0 + 0.28; while y < y1 { self.rod(f, [-0.21, y, 0.0], [0.21, y, 0.0], 0.0105, STEEL, s); y += 0.29; } if cage { let mut y = y0 + 2.3; let y2 = y1 + 1.0; while y < y2 { self.put(Prim::torus(f.at(0.0, y, 0.33), f.q * Quat::from_rotation_y(-PI / 2.0), 0.36, 0.010, 2.35), STEEL, s); y += 0.9; } for a in [-1.0f32, 0.0, 1.0] { let (x, z) = (a.sin() * 0.36, 0.33 + a.cos() * 0.36); self.rod(f, [x, y0 + 2.3, z], [x, y2, z], 0.008, STEEL, s); } } }
    /// a pipe through points, with elbows, and flanges where it is made up of pieces
    fn run(&mut self, p: &[Vec3], r: f32, m: u32, s: u32, fl: f32) {
        let n = p.len(); let mut from = p[0]; for i in 1..n { let u = (p[i] - p[i - 1]).normalize_or(Vec3::Y); let mut to = p[i]; let mut next = p[i]; if i + 1 < n { let v = (p[i + 1] - p[i]).normalize_or(Vec3::Y); let th = u.dot(v).clamp(-1.0, 1.0).acos(); if th > 0.05 && th < 2.8 { let rr = (r * 2.6).max(0.05); let t = (rr * (th * 0.5).tan()).min(p[i].distance(p[i - 1]) * 0.49).min(p[i + 1].distance(p[i]) * 0.49); let rr = t / (th * 0.5).tan(); let per = (v - u * u.dot(v)).normalize(); let c = p[i] - u * t + per * rr; let x = (p[i] - c).normalize(); let y = u.cross(v).normalize(); let z = x.cross(y); self.put(Prim::torus(c, Quat::from_mat3(&Mat3::from_cols(x, y, z)), rr, r, th * 0.5), m, s); to = p[i] - u * t; next = p[i] + v * t; } }
            let l = from.distance(to); if l > 0.01 { self.put(Prim::pipe(from, to, r, 0.0, 0.002), m, s); if self.r.chance(fl) && l > r * 5.0 { let k = if l > 5.0 && self.r.chance(0.5) { self.r.range(0.3, 0.7) * l } else { l - r * 1.2 }; self.flange(from + (to - from) * (k / l), u, r, s); } } from = next; } }
    fn flange(&mut self, c: Vec3, ax: Vec3, r: f32, s: u32) { let w = 0.018 + r * 0.22; self.o.add(Prim::cylinder(c, Quat::from_rotation_arc(Vec3::Y, ax), r * 1.55 + 0.03, w, 0.0, 0.003).tag(r, 0.0).mat(FLANGE).seed(s).layer(3)); }
    /// gate valve at c in a pipe running along ax; the stem points to up
    fn valve(&mut self, c: Vec3, ax: Vec3, up: Vec3, r: f32, s: u32) { let q = Quat::from_mat3(&Mat3::from_cols(ax, up, ax.cross(up))); let f = Fr { o: c, q }; self.ell(&f, [0.0, 0.0, 0.0], [r * 1.5, r * 1.9, r * 1.45], STEEL, s); for x in [-1.0, 1.0] { self.flange(c + ax * x * r * 2.0, ax, r, s); } self.flange(c + up * r * 2.2, up, r * 0.85, s); let h = r * 2.4; self.cyl(&f, [0.0, h + r * 1.2, 0.0], 0.014 + r * 0.09, r * 1.5 + 0.08, IRON, s); for x in [-1.0, 1.0] { self.rod(&f, [x * r * 0.6, h, 0.0], [x * r * 0.35, h + r * 1.7 + 0.03, 0.0], 0.008 + r * 0.06, STEEL, s); }
        let y = h + r * 1.9 + 0.05; let w = r * 1.3 + 0.06; self.ring(&f, [0.0, y, 0.0], w, 0.009 + r * 0.05, STEEL, s ^ 0x700); let a = self.r.f() * 3.0; for i in 0..2 { let b = a + i as f32 * PI / 2.0; self.rod(&f, [b.cos() * w, y, b.sin() * w], [-b.cos() * w, y, -b.sin() * w], 0.007 + r * 0.03, STEEL, s ^ 0x700); } }
    // ---- lamps
    fn glow(&mut self, p: Vec3, c: Vec3, r: f32) { let s = self.r.u() % 65536; self.o.alive.push(Alive { pos: p, kind: 0, size: Vec3::splat(r * 1.5), count: 14, color: c, seed: s, par: vec4(r, 0.0, 0.0, 0.0) }); }
    /// floodlight on a post; f at the foot, shining along +z and down
    fn flood(&mut self, f: &Fr, h: f32, lit: bool) { let s = self.sc(GREY); self.rod(f, [0.0, 0.0, 0.0], [0.0, h, 0.0], 0.038, STEEL, s); self.bx(f, [0.0, 0.012, 0.0], [0.11, 0.013, 0.11], 0.003, STEEL, s); let g = f.on(0.0, h + 0.1, 0.10, 0.0).tip(0.62, self.r.range(-0.1, 0.1)); self.bx(&g, [0.0, 0.0, 0.0], [0.20, 0.15, 0.075], 0.02, STEEL, s); self.o.add(Prim::cuboid(g.at(0.0, 0.0, 0.078), g.q, vec3(0.165, 0.115, 0.008), 0.006).tag(0.0, 0.0).mat(if lit { LIT } else { GLASS }).seed(s).layer(3)); self.rod(&g, [-0.22, 0.0, 0.0], [0.22, 0.0, 0.0], 0.015, IRON, s); self.hang(g.at(0.0, 0.0, -0.08), f.at(0.03, h - 0.7, 0.0), 0.1, 0.009, RUBBER, s);
        if lit { let p = g.at(0.0, 0.0, 0.22); let c = vec3(74.0, 36.0, 9.0) * self.r.range(0.7, 1.3); let d = g.q * Vec3::Z; self.o.lights.push(Light { reach: 24.0, ..Light::spot(p, d, 82.0, 0.10, c * 0.42) }); self.glow(p, vec3(1.0, 0.50, 0.14), 1.5); } }
    /// twin tube in its box; f on what carries it, looking down, tube along local x
    fn tube(&mut self, f: &Fr, lit: bool) { let s = self.sc(PALE); self.bx(f, [0.0, -0.04, 0.0], [0.66, 0.035, 0.085], 0.01, STEEL, s); self.o.add(Prim::cuboid(f.at(0.0, -0.085, 0.0), f.q, vec3(0.60, 0.022, 0.06), 0.018).tag(1.0, 0.0).mat(if lit { LIT } else { GLASS }).seed(s).layer(3)); for x in [-0.45, 0.45] { self.rod(f, [x, -0.02, 0.0], [x, 0.25, 0.0], 0.008, IRON, s); } if lit { let p = f.at(0.0, -0.22, 0.0); self.o.lights.push(Light { reach: 15.0, ..Light::point(p, 0.10, vec3(15.0, 17.5, 15.5) * self.r.range(0.6, 1.1)) }); self.glow(p, vec3(0.62, 0.80, 0.72), 0.7); } }
    /// caged bulb on a wall: f on the wall, +z out of it
    fn bulk(&mut self, f: &Fr, lit: bool) { let s = self.sc(GREY); let g = Fr { o: f.o, q: f.q * Quat::from_rotation_x(PI / 2.0) }; self.cyl(&g, [0.0, 0.03, 0.0], 0.085, 0.032, STEEL, s); self.o.add(Prim::ellipsoid(f.at(0.0, 0.0, 0.075), f.q, vec3(0.055, 0.055, 0.075)).tag(0.0, 0.0).mat(if lit { LIT } else { GLASS }).seed(s | 15).layer(3)); for a in [0.0, PI / 2.0] { self.put(Prim::torus(f.at(0.0, 0.0, 0.06), f.q * Quat::from_rotation_z(a) * Quat::from_rotation_y(-PI / 2.0), 0.092, 0.0045, PI / 2.0), IRON, s); } self.ring(&g, [0.0, 0.085, 0.0], 0.082, 0.0045, IRON, s); self.rod(f, [0.0, 0.08, 0.02], [0.0, 0.5, 0.02], 0.010, IRON, s); if lit { let p = f.at(0.0, 0.0, 0.22); self.o.lights.push(Light { reach: 15.0, ..Light::point(p, 0.06, vec3(15.0, 7.6, 2.4) * self.r.range(0.7, 1.2)) }); self.glow(p, vec3(1.0, 0.55, 0.18), 0.6); } }

    // ---- small things; f on the deck
    fn drum(&mut self, f: &Fr, down: bool) { let s = self.sc(*self.r.pick(&[BLUE, OXIDE, GREEN, TAR, RED, BUFF])); let g = if down { Fr { o: f.at(0.0, 0.29, 0.0), q: f.q * Quat::from_rotation_x(PI / 2.0) * Quat::from_rotation_y(self.r.f() * 6.0) } } else { Fr { o: f.at(0.0, 0.44, 0.0), q: f.q } }; self.cyl(&g, [0.0; 3], 0.285, 0.43, STEEL, s); for y in [-0.432, -0.15, 0.15, 0.432] { self.ring(&g, [0.0, y, 0.0], 0.284, 0.008, STEEL, s); } if !down { self.cyl(&g, [0.19, 0.435, 0.0], 0.035, 0.012, IRON, s); } }
    fn crate_(&mut self, f: &Fr, h: P3) { let s = self.r.u(); self.bx(f, [0.0, h[1] + 0.09, 0.0], h, 0.004, WOOD, s); for x in [-0.8, 0.0, 0.8] { self.bx(f, [x * h[0], 0.045, 0.0], [0.045, 0.045, h[2]], 0.003, WOOD, s + 1); } for x in [-1.0, 1.0] { self.bx(f, [x * (h[0] - 0.05), h[1] + 0.09, 0.0], [0.04, h[1] - 0.003, h[2] + 0.014], 0.003, WOOD, s + 2); } }
    fn coil(&mut self, f: &Fr, r: f32, t: f32, m: u32) { let s = self.r.u(); for i in 0..5 { let k = self.r.range(0.93, 1.07); self.ring(&f.on(self.r.range(-0.03, 0.03), 0.0, self.r.range(-0.03, 0.03), 0.0).tip(self.r.range(-0.05, 0.05), self.r.range(-0.05, 0.05)), [0.0, t + i as f32 * t * 1.35, 0.0], r * k * (1.0 - 0.12 * (i % 2) as f32), t, m, s); } self.hang(f.at(r, t, 0.0), f.at(r + 0.9, t, self.r.range(-0.7, 0.7)), -0.005, t, m, s); }
    fn bottles(&mut self, f: &Fr) { let s0 = self.sc(self.col); let n = self.r.int(3, 6); for i in 0..n { if self.r.chance(0.15) { continue; } let s = self.sc(*self.r.pick(&[TAR, RED, GREY, BLUE])); let x = (i as f32 - n as f32 * 0.5) * 0.26; self.cyl(f, [x, 0.72, 0.0], 0.112, 0.68, STEEL, s); self.ell(f, [x, 1.39, 0.0], [0.112, 0.12, 0.112], STEEL, s); self.cyl(f, [x, 1.54, 0.0], 0.04, 0.06, IRON, s); } let w = n as f32 * 0.13 + 0.12; for y in [0.5, 1.1] { self.bx(f, [0.0, y, -0.15], [w, 0.03, 0.02], 0.002, STEEL, s0); self.rod(f, [-w, y, 0.13], [w, y, 0.13], 0.010, IRON, s0); } for x in [-w, w] { self.bx(f, [x, 0.65, -0.15], [0.03, 0.65, 0.03], 0.003, STEEL, s0); } }
    /// electric motor and pump on a skid, along x
    fn pumpset(&mut self, f: &Fr, k: f32) { let (a, b) = (self.sc(self.col), self.sc(*self.r.pick(&[BLUE, GREEN, GREY, OXIDE]))); let h = 0.62 * k; for z in [-1.0, 1.0] { self.bx(f, [0.0, 0.09, z * 0.34 * k], [1.15 * k, 0.09, 0.045], 0.004, STEEL, a); } self.bx(f, [0.0, 0.17, 0.0], [1.1 * k, 0.015, 0.36 * k], 0.003, STEEL, a);
        self.pipe(f, [-0.95 * k, h, 0.0], [-0.08 * k, h, 0.0], 0.30 * k, 0.0, STEEL, b); self.pipe(f, [-1.08 * k, h, 0.0], [-0.94 * k, h, 0.0], 0.27 * k, 0.0, STEEL, b); for i in 0..5 { self.pipe(f, [(-0.86 + 0.16 * i as f32) * k, h, 0.0], [(-0.84 + 0.16 * i as f32) * k, h, 0.0], 0.325 * k, 0.0, STEEL, b); } self.bx(f, [-0.5 * k, h + 0.30 * k, 0.12 * k], [0.16 * k, 0.09 * k, 0.12 * k], 0.01, STEEL, b); for x in [-0.8, -0.2] { self.bx(f, [x * k, 0.18 + 0.1 * k, 0.0], [0.06, 0.12 * k, 0.24 * k], 0.004, STEEL, b); }
        self.pipe(f, [-0.08 * k, h, 0.0], [0.45 * k, h, 0.0], 0.05 * k, 0.0, IRON, a); self.pipe(f, [0.02 * k, h, 0.0], [0.26 * k, h, 0.0], 0.13 * k, 0.0, STEEL, self.r.u() << 8 | 0x50 | YELLOW); self.pipe(f, [0.42 * k, h, 0.0], [0.62 * k, h, 0.0], 0.17 * k, 0.0, STEEL, a); let c = f.at(0.76 * k, h, 0.0); let x = f.q * Vec3::X; self.put(Prim::cylinder(c, Quat::from_rotation_arc(Vec3::Y, x), 0.36 * k, 0.13 * k, 0.0, 0.05 * k), STEEL, a); self.bx(f, [0.72 * k, 0.18 + 0.14 * k, 0.0], [0.07, 0.15 * k, 0.2 * k], 0.004, STEEL, a); self.flange(f.at(0.97 * k, h, 0.0), x, 0.12 * k, a);
        let r = 0.10 * k; let up = f.at(0.76 * k, h + 1.15 * k, 0.26 * k); self.run(&[f.at(0.76 * k, h, 0.26 * k), up], r, STEEL, a, 0.0); self.flange(f.at(0.76 * k, h + 0.45 * k, 0.26 * k), Vec3::Y, r, a); let v = f.at(0.76 * k, h + 0.85 * k, 0.26 * k); let z = f.q * Vec3::Z; self.valve(v, Vec3::Y, z, r * 0.8, a); }
    fn litter(&mut self, f: &Fr) { let s = self.sc(self.acc); match self.r.int(0, 9) {
        0 | 1 => { let n = self.r.int(1, 4); for i in 0..n { let g = f.on(self.r.range(-0.08, 0.08) + 0.62 * (i % 2) as f32, 0.0, 0.64 * (i / 2) as f32 + self.r.range(-0.05, 0.05), self.r.f() * 6.0); let d = n == 1 && self.r.chance(0.5); self.drum(&g, d); } }
        2 => self.crate_(f, [self.r.range(0.35, 0.6), self.r.range(0.2, 0.45), self.r.range(0.3, 0.5)]),
        3 => { let r = self.r.range(0.25, 0.42); self.coil(f, r, 0.022, ROPE) } 4 => self.coil(f, 0.45, 0.038, RUBBER), 5 => self.bottles(f), 6 => self.pumpset(f, self.r.range(0.7, 1.0)),
        7 => { let r = self.r.range(0.5, 0.8); let g = Fr { o: f.at(0.0, r, 0.0), q: f.q * Quat::from_rotation_x(PI / 2.0) }; let k = self.r.u(); for y in [-0.33, 0.33] { self.cyl(&g, [0.0, y, 0.0], r, 0.025, WOOD, k); } self.cyl(&g, [0.0; 3], r * 0.45, 0.32, WOOD, k + 1); self.cyl(&g, [0.0; 3], r * 0.8, 0.27, RUBBER, k); }
        8 => { self.bx(f, [0.0, 0.42, 0.0], [0.55, 0.42, 0.32], 0.006, STEEL, s); let g = Fr { o: f.at(0.0, 0.845, -0.32), q: f.q * Quat::from_rotation_x(if self.r.chance(0.4) { -1.3 } else { 0.0 }) }; self.bx(&g, [0.0, 0.012, 0.33], [0.57, 0.012, 0.34], 0.004, STEEL, s); for x in [-0.4, 0.4] { self.rod(f, [x, 0.6, 0.33], [x, 0.7, 0.35], 0.009, IRON, s); } }
        _ => { let n = self.r.int(3, 7); for i in 0..n { let l = self.r.range(0.8, 1.8); let r = self.r.range(0.03, 0.06); let g = f.on(0.0, r, (i as f32 - 2.5) * 0.13, self.r.range(-0.08, 0.08)); let s = self.sc(*self.r.pick(&[OXIDE, GREY, TAR])); self.pipe(&g, [-l, 0.0, 0.0], [l, 0.0, 0.0], r, r * 0.8, if self.r.chance(0.5) { IRON } else { STEEL }, s); } } } }
    /// firewater box, notice board, ring of the lifebuoy: what stands at a rail. f at the rail, +z inward
    fn station(&mut self, f: &Fr) { match self.r.int(0, 3) {
        0 => { let s = self.sc(RED); self.bx(f, [0.0, 0.75, 0.14], [0.32, 0.36, 0.12], 0.006, STEEL, s); for x in [-0.25, 0.25] { self.bx(f, [x, 0.2, 0.14], [0.02, 0.2, 0.02], 0.002, STEEL, s); } self.bx(f, [0.24, 0.75, 0.265], [0.02, 0.06, 0.008], 0.003, IRON, s); self.run(&[f.at(-0.5, 0.0, 0.12), f.at(-0.5, 0.85, 0.12), f.at(-0.3, 0.85, 0.12)], 0.04, STEEL, s, 0.0); }
        1 => { let s = sd(6, 5, &self.r); let g = Fr { o: f.at(0.0, 0.92, 0.09), q: f.q * Quat::from_rotation_x(PI / 2.0 - 0.06) }; self.ring(&g, [0.0; 3], 0.29, 0.058, GRP, s); self.rod(f, [0.0, 0.0, 0.0], [0.0, 1.5, 0.0], 0.02, STEEL, s); self.bx(f, [0.0, 1.16, 0.03], [0.1, 0.02, 0.05], 0.003, STEEL, s); }
        2 => { let s = self.sc(PALE); for x in [-0.3, 0.3] { self.rod(f, [x, 0.0, 0.0], [x, 1.9, 0.0], 0.02, STEEL, s); } self.bx(f, [0.0, 1.55, 0.02], [0.36, 0.24, 0.006], 0.003, WHITE, s); }
        _ => { let s = self.sc(RED); self.cyl(f, [0.0, 0.38, 0.12], 0.075, 0.27, STEEL, s); self.ell(f, [0.0, 0.65, 0.12], [0.075, 0.06, 0.075], STEEL, s); self.rod(f, [0.0, 0.7, 0.12], [0.07, 0.76, 0.14], 0.012, IRON, s); self.hang(f.at(0.0, 0.7, 0.12), f.at(0.09, 0.3, 0.12), -0.05, 0.010, RUBBER, s); } } }

    // ---- houses
    /// a wall in frame f from (x0,z0) to (x1,z1), floor y0, height h, outdoors on its +z side; holes: from, to, sill, top along it
    fn wall(&mut self, f: &Fr, a: [f32; 2], b: [f32; 2], y0: f32, h: f32, t: f32, holes: &[[f32; 4]], m: u32, s: u32) -> Fr { let (dx, dz) = (b[0] - a[0], b[1] - a[1]); let l = (dx * dx + dz * dz).sqrt(); let g = f.on(a[0], y0, a[1], (-dz).atan2(dx)); let mut hs = holes.to_vec(); hs.sort_by(|p, q| p[0].total_cmp(&q[0])); let mut x = 0.0; let mut wall = |x0: f32, x1: f32, y0: f32, y1: f32| { if x1 - x0 > 0.005 && y1 - y0 > 0.005 { self.o.add(Prim::cuboid(g.at((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0), g.q, vec3((x1 - x0) * 0.5, (y1 - y0) * 0.5, t), 0.004).mat(m).seed(s).layer(1)); } }; for q in &hs { wall(x, q[0], 0.0, h); wall(q[0], q[1], 0.0, q[2]); wall(q[0], q[1], q[3], h); x = q[1]; } wall(x, l, 0.0, h);
        g }
    /// window in a hole of that wall
    fn window(&mut self, g: &Fr, q: [f32; 4], dirt: f32, s: u32) { let (x, y, w, h) = ((q[0] + q[1]) * 0.5, (q[2] + q[3]) * 0.5, (q[1] - q[0]) * 0.5, (q[3] - q[2]) * 0.5); for k in [-1.0, 1.0] { self.bx(g, [x + k * w, y, 0.01], [0.03, h + 0.03, 0.065], 0.006, STEEL, s); self.bx(g, [x, y + k * h, 0.01], [w + 0.03, 0.03, 0.065], 0.006, STEEL, s); } if self.r.chance(0.8) { self.o.panes.push(Pane { c: g.at(x, y, 0.0), x: g.q * Vec3::X * w, y: Vec3::Y * h, murk: 0.0, dirt, glow: 0.0, tint: vec3(0.80, 0.88, 0.85), kind: 0.0 }); } }
    /// steel door; f on the sill in the middle of the opening, +z the side it opens to
    fn door(&mut self, f: &Fr, hw: f32, h: f32, open: f32, s: u32) { for x in [-1.0, 1.0] { self.bx(f, [x * (hw + 0.02), h * 0.5, 0.0], [0.035, h * 0.5 + 0.05, 0.075], 0.004, STEEL, s); } self.bx(f, [0.0, h + 0.02, 0.0], [hw, 0.035, 0.075], 0.004, STEEL, s); let g = Fr { o: f.at(-hw, 0.0, 0.07), q: f.q * Quat::from_rotation_y(-open) }; self.bx(&g, [hw, h * 0.5, 0.0], [hw - 0.01, h * 0.5 - 0.015, 0.021], 0.005, STEEL, s ^ 0x300); self.bx(&g, [hw, h * 0.76, 0.0], [0.13, 0.17, 0.026], 0.02, GLASS, s); for y in [0.3, h * 0.5, h - 0.3] { self.rod(&g, [0.0, y - 0.06, 0.01], [0.0, y + 0.06, 0.01], 0.013, IRON, s); } for z in [-0.05, 0.05] { self.rod(&g, [2.0 * hw - 0.1, h * 0.47, z], [2.0 * hw - 0.24, h * 0.47, z], 0.009, IRON, s); } self.rod(&g, [2.0 * hw - 0.1, h * 0.47, -0.05], [2.0 * hw - 0.1, h * 0.47, 0.05], 0.009, IRON, s); }
    fn bunk(&mut self, f: &Fr, made: bool) { let s = self.r.u(); let (x, z) = (0.42, 1.0); for (a, b) in [(-x, -z), (x, -z), (-x, z), (x, z)] { self.bx(f, [a, 0.8, b], [0.02, 0.8, 0.02], 0.004, WHITE, s); } for (i, y) in [0.40, 1.24].into_iter().enumerate() { self.bx(f, [0.0, y, 0.0], [x, 0.07, z], 0.006, WOOD, s + 5); self.bx(f, [0.0, y + 0.13, 0.0], [x - 0.03, 0.065, z - 0.03], 0.045, CLOTH, 8 + i as u32); if made || self.r.chance(0.3) { self.bx(f, [self.r.range(-0.03, 0.05), y + 0.165, 0.2], [x - 0.0, 0.05, 0.72], 0.045, CLOTH, 2 + (s + i as u32) % 4); self.put(Prim::cuboid(f.at(0.0, y + 0.23, -0.76), f.q * Quat::from_rotation_x(-0.14), vec3(0.28, 0.05, 0.17), 0.045), CLOTH, 1); } } self.rod(f, [x, 0.7, z - 0.3], [x, 1.6, z - 0.3], 0.012, IRON, s); self.rod(f, [x, 0.7, z - 0.65], [x, 1.6, z - 0.65], 0.012, IRON, s); for y in [0.75, 1.0] { self.rod(f, [x, y, z - 0.3], [x, y, z - 0.65], 0.012, IRON, s); } }
    fn table(&mut self, f: &Fr, hx: f32, hz: f32, laid: bool) { let s = self.r.u(); self.bx(f, [0.0, 0.735, 0.0], [hx, 0.016, hz], 0.006, WHITE, s); for x in [-hx + 0.3, hx - 0.3] { self.bx(f, [x, 0.36, 0.0], [0.025, 0.36, 0.03], 0.004, STEEL, 0x50 | GREY); self.bx(f, [x, 0.012, 0.0], [0.03, 0.012, hz - 0.08], 0.004, STEEL, 0x50 | GREY); } if laid { let mut x = -hx + 0.28; while x < hx - 0.2 { for z in [-1.0, 1.0] { if self.r.chance(0.72) { let g = f.on(x + self.r.range(-0.05, 0.05), 0.751, z * (hz - 0.17), self.r.range(-0.2, 0.2)); self.cyl(&g, [0.0, 0.008, 0.0], 0.115, 0.008, WHITE, 100); self.ring(&g, [0.0, 0.017, 0.0], 0.108, 0.006, WHITE, 100); if self.r.chance(0.6) { self.cyl(&g, [0.20, 0.045, z * -0.08], 0.036, 0.045, WHITE, 101); } for q in [-0.15, 0.15] { if self.r.chance(0.8) { self.bx(&g, [q, 0.003, 0.0], [0.008, 0.002, 0.09], 0.001, IRON, 7); } } } } x += self.r.range(0.55, 0.68); } self.cyl(&f.on(0.05, 0.751, 0.02, 0.0), [0.0, 0.09, 0.0], 0.032, 0.09, GLASS, s); self.cyl(&f.on(0.18, 0.751, -0.03, 0.0), [0.0, 0.03, 0.0], 0.025, 0.03, WHITE, 102); } }
    fn chair(&mut self, f0: &Fr) { let over = self.r.chance(0.18); let g = if over { Fr { o: f0.at(0.0, 0.23, 0.0), q: f0.q * Quat::from_rotation_z(PI / 2.0) } } else { *f0 }; let f = &g; let s = sd(*self.r.pick(&[RED, BLUE, GREEN]), 4, &self.r); let s2 = 0x40 | GREY; self.bx(f, [0.0, 0.45, 0.0], [0.21, 0.018, 0.20], 0.015, GRP, s); self.put(Prim::cuboid(f.at(0.0, 0.74, -0.22), f.q * Quat::from_rotation_x(-0.14), vec3(0.20, 0.13, 0.012), 0.01), GRP, s); for x in [-0.19, 0.19] { self.rod(f, [x, 0.012, -0.21], [x, 0.80, -0.225], 0.011, STEEL, s2); self.rod(f, [x, 0.012, 0.20], [x, 0.44, 0.17], 0.011, STEEL, s2); self.rod(f, [x, 0.012, -0.21], [x, 0.012, 0.20], 0.011, STEEL, s2); } }
    fn locker(&mut self, f: &Fr, n: i32) { for i in 0..n { let s = self.sc(*self.r.pick(&[GREY, GREEN, BUFF])); let g = f.on(i as f32 * 0.38, 0.0, 0.0, 0.0); self.bx(&g, [0.0, 0.95, -0.02], [0.187, 0.93, 0.22], 0.004, STEEL, s); let a = if self.r.chance(0.6) { 0.0 } else { self.r.range(0.3, 1.7) }; let d = Fr { o: g.at(-0.18, 0.0, 0.205), q: g.q * Quat::from_rotation_y(-a) }; self.bx(&d, [0.18, 0.96, 0.008], [0.177, 0.87, 0.008], 0.002, STEEL, s ^ 0x100); } }
}
include!("rig_parts.rs");
