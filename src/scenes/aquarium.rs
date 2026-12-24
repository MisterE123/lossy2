//! "The Night Aquarium": a public aquarium long after closing, which goes on for ever. Halls stand on scattered sites, each shaped by where its
//! visitors come from and where its tanks could be fitted between them; galleries, glass tunnels and staff corridors follow the neighbour graph.
//! Building order (Prim.layer): 0 space hewn out, 1 walls put into it, 2 tanks, windows and ways cut through, 3 what is built in there, 4 things.
use super::*;
use std::f32::consts::{PI, TAU};
const GAP: f32 = 36.0;
const LONG: f32 = 68.4;
/// a hall with its tanks stays inside this circle
const R0: f32 = 17.5;
// materials, see shaders/aquarium.wgsl
const HALL: u32 = 1; // hollow of a public room: floor, wall and ceiling told apart by the normal. seed = style | chance << 4
const WALL: u32 = 2; // the same, standing in the space
const TANK: u32 = 3; // inside of a tank
const ROCK: u32 = 4;
const SAND: u32 = 5;
const CONC: u32 = 6;
const STEEL: u32 = 7;
const PIPE: u32 = 8;
const LIT: u32 = 9;
const FRAME: u32 = 10;
const WOOD: u32 = 11;
const CLOTH: u32 = 12;
const GRATE: u32 = 13;
const PLASTIC: u32 = 14;
const LABEL: u32 = 15;
const CORAL: u32 = 16;
const RUBBER: u32 = 17;
const BOARD: u32 = 18;
const DOOR: u32 = 19;
// hall styles
const NAVY: u32 = 0; const CHAR: u32 = 1; const TEAL: u32 = 2; const WINE: u32 = 3; const SERV: u32 = 4; const RAW: u32 = 5;
// tank styles
const DEEP: u32 = 0; const REEFY: u32 = 1; const DRIED: u32 = 2; const COLD: u32 = 3;
// living kinds, see the shader
const VOL: u32 = 0; const MOON: u32 = 1; const NETTLE: u32 = 2; const CROWN: u32 = 3; const GIANT: u32 = 4; const COMB: u32 = 5; const TINY: u32 = 6; const SHOAL: u32 = 7; const BUBBLES: u32 = 8; const SNOW: u32 = 9; const SHAFTS: u32 = 10; const SHAPE: u32 = 11; const HANDS: u32 = 12; const SPILL: u32 = 13; const DRIPS: u32 = 14;

#[derive(Clone, Copy)] struct Fr { o: Vec3, q: Quat }
impl Fr {
    fn new(o: Vec3, yaw: f32) -> Self { Fr { o, q: Quat::from_rotation_y(yaw) } }
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 { self.o + self.q * vec3(x, y, z) }
    fn on(&self, x: f32, y: f32, z: f32, yaw: f32) -> Fr { Fr { o: self.at(x, y, z), q: self.q * Quat::from_rotation_y(yaw) } }
    fn tip(&self, rx: f32, rz: f32) -> Fr { Fr { o: self.o, q: self.q * Quat::from_rotation_x(rx) * Quat::from_rotation_z(rz) } }
    fn yaw(&self) -> f32 { let d = self.q * Vec3::Z; d.x.atan2(d.z) }
}
fn yaw_to(d: Vec3) -> f32 { d.x.atan2(d.z) }
/// chance that can be asked in the middle of building something
struct R(std::cell::RefCell<Rng>);
impl R { fn new(v: &[u32]) -> R { R(Rng::new(v).into()) } fn u(&self) -> u32 { self.0.borrow_mut().u() } fn f(&self) -> f32 { self.0.borrow_mut().f() } fn range(&self, a: f32, b: f32) -> f32 { self.0.borrow_mut().range(a, b) } fn int(&self, a: i32, b: i32) -> i32 { self.0.borrow_mut().int(a, b) } fn chance(&self, p: f32) -> bool { self.0.borrow_mut().chance(p) } fn about(&self, m: f32, s: f32) -> f32 { self.0.borrow_mut().about(m, s) } fn pick<'a, T>(&self, v: &'a [T]) -> &'a T { self.0.borrow_mut().pick(v) } fn turn(&self) -> Quat { let (a, b, c) = (self.f(), self.f(), self.f()); Quat::from_euler(glam::EulerRot::XYZ, a * 6.0, b * 6.0, c * 6.0) } }

struct S<'a> { o: &'a mut Plan, r: R }
impl S<'_> {
    fn bx(&mut self, f: &Fr, c: [f32; 3], h: [f32; 3], rd: f32, m: u32, s: u32) { self.o.add(Prim::cuboid(f.at(c[0], c[1], c[2]), f.q, h.into(), rd.min(h[0].min(h[1]).min(h[2]) * 0.95)).mat(m).seed(s).layer(4)); }
    fn rod(&mut self, f: &Fr, a: [f32; 3], b: [f32; 3], r: f32, m: u32, s: u32) { self.o.add(Prim::rod(f.at(a[0], a[1], a[2]), f.at(b[0], b[1], b[2]), r, r).mat(m).seed(s).layer(4)); }
    fn pipe(&mut self, f: &Fr, a: [f32; 3], b: [f32; 3], r: f32, m: u32, s: u32) { self.o.add(Prim::pipe(f.at(a[0], a[1], a[2]), f.at(b[0], b[1], b[2]), r, 0.0, 0.004f32.min(r * 0.3)).mat(m).seed(s).layer(4)); }
    fn hang(&mut self, f: &Fr, a: [f32; 3], b: [f32; 3], sag: f32, r: f32, m: u32, s: u32) { let (p, q) = (f.at(a[0], a[1], a[2]), f.at(b[0], b[1], b[2])); self.o.add(Prim::bezier(p, (p + q) * 0.5 - Vec3::Y * sag * 2.0, q, r, r, 1.0).mat(m).seed(s).layer(4)); }
    fn cyl(&mut self, f: &Fr, c: [f32; 3], r: f32, h: f32, inner: f32, rd: f32, m: u32, s: u32) { self.o.add(Prim::cylinder(f.at(c[0], c[1], c[2]), f.q, r, h, inner, rd).mat(m).seed(s).layer(4)); }
    fn hollow(&mut self, f: &Fr, c: [f32; 3], h: [f32; 3], m: u32, s: u32, l: u32) { self.o.add(Prim::cuboid(f.at(c[0], c[1], c[2]), f.q, h.into(), 0.0).mat(m).seed(s).carve().layer(l)); }
    fn mass(&mut self, f: &Fr, c: [f32; 3], h: [f32; 3], rd: f32, m: u32, s: u32) { self.o.add(Prim::cuboid(f.at(c[0], c[1], c[2]), f.q, h.into(), rd).mat(m).seed(s).layer(3)); }
    fn light(&mut self, p: Vec3, r: f32, c: Vec3, reach: f32) { let mut l = Light::point(p, r, c); l.reach = reach; self.o.lights.push(l); }
    fn live(&mut self, kind: u32, pos: Vec3, size: Vec3, count: u32, color: Vec3, par: Vec4) { let seed = self.r.u() % 65536; self.o.alive.push(Alive { pos, kind, size, count, color, seed, par }); }
    fn tuft(&mut self, kind: u32, pos: Vec3, size: Vec3, count: u32, color: Vec3, par: Vec4) { let seed = self.r.u() % 65536; self.o.tufts.push(Alive { pos, kind, size, count, color, seed, par }); }
    fn pane(&mut self, f: &Fr, c: [f32; 3], hx: f32, hy: f32, w: &Sea, dirt: f32) { self.o.panes.push(Pane { c: f.at(c[0], c[1], c[2]), murk: w.murk, x: f.q * vec3(hx, 0.0, 0.0), dirt, y: f.q * vec3(0.0, hy, 0.0), glow: w.glow, tint: w.tint, kind: 1.0 }); }
    fn dirt(&self) -> f32 { self.r.range(0.02, 0.12) }
}
/// water as seen through glass
#[derive(Clone, Copy)] struct Sea { murk: f32, tint: Vec3, glow: f32, lamp: Vec3 }
fn sea_deep(r: &R) -> Sea { Sea { murk: 0.17, tint: vec3(0.035, 0.27, 0.62) * r.range(0.85, 1.1), glow: 0.115, lamp: vec3(9.0, 34.0, 52.0) } }
fn sea_jelly(r: &R) -> Sea { let t = *r.pick(&[vec3(0.012, 0.085, 0.50), vec3(0.010, 0.16, 0.42), vec3(0.055, 0.035, 0.42), vec3(0.006, 0.05, 0.30)]); Sea { murk: 0.55, tint: t, glow: r.range(0.10, 0.17), lamp: vec3(t.x + 0.02, t.y + 0.05, t.z + 0.1) * 15.0 } }
fn sea_reef(r: &R) -> Sea { Sea { murk: r.range(0.18, 0.30), tint: vec3(0.52, 0.86, 0.93), glow: 0.016, lamp: vec3(10.0, 14.5, 17.0) * r.range(0.8, 1.2) } }
fn sea_green(r: &R) -> Sea { Sea { murk: r.range(0.28, 0.42), tint: vec3(0.30, 0.66, 0.50), glow: 0.034, lamp: vec3(9.0, 14.0, 9.5) } }

#[derive(Clone, Copy, PartialEq, Debug)] enum Kd { Great, Jelly, Column, Dry, Plant, Reef, Flooded, Rebuild, Kelp, Jelly2 }
use Kd::*;
const KINDS: [Kd; 10] = [Great, Jelly, Column, Dry, Plant, Reef, Flooded, Rebuild, Kelp, Jelly2];
#[derive(Clone, Debug)] struct Way { to: u32, dir: Vec3, staff: bool, from: f32 }
#[derive(Clone, Debug)] struct Facet { ang: f32, d: f32, a: Vec3, b: Vec3, way: bool }
#[derive(Clone, Debug)] struct Site { key: u32, p: Vec3, kind: Kd, ways: Vec<Way>, fac: Vec<Facet>, rc: f32, h: f32, style: u32, turn: f32 }
#[derive(Clone, Copy, Debug)] struct Link { a: usize, b: usize, staff: bool }
fn ang(d: Vec3) -> f32 { d.x.atan2(d.z).rem_euclid(TAU) }
fn dir(a: f32) -> Vec3 { vec3(a.sin(), 0.0, a.cos()) }
fn gap_of(a: f32, b: f32) -> f32 { let d = (a - b).rem_euclid(TAU); d.min(TAU - d) }

/// halls and ways near the box; halls within 100 m of it are complete and always the same
fn net(seed: u32, a: &Aabb) -> (Vec<Site>, Vec<Link>) {
    let s = sites(hash(&[seed, 0xa9]), GAP, &a.grow(230.0)); let main = links(&s, LONG); let mut l: Vec<Link> = main.iter().map(|&(a, b)| Link { a, b, staff: false }).collect();
    let mut near: Vec<Vec<usize>> = vec![vec![]; s.len()]; for i in 0..s.len() { for j in 0..s.len() { if i != j && s[i].0.distance(s[j].0) < LONG { near[i].push(j); } } }
    let mut out: Vec<Vec<f32>> = vec![vec![]; s.len()]; for k in &l { let d = s[k.b].0 - s[k.a].0; out[k.a].push(ang(d)); out[k.b].push(ang(-d)); }
    // staff ways: neighbours with no third hall between them, where the public has no way, and only where there is room beside the others
    let mut extra: Vec<(usize, usize, u32)> = vec![]; for i in 0..s.len() { for &j in &near[i] { if s[i].1 >= s[j].1 || main.contains(&(i, j)) { continue; } let m = (s[i].0 + s[j].0) * 0.5; let r2 = s[i].0.distance_squared(s[j].0) * 0.25; if near[i].iter().any(|&k| k != j && s[k].0.distance_squared(m) < r2) { continue; } let d = ang(s[j].0 - s[i].0); let e = ang(s[i].0 - s[j].0); if out[i].iter().any(|x| gap_of(*x, d) < 0.72) || out[j].iter().any(|x| gap_of(*x, e) < 0.72) { continue; } extra.push((i, j, hash(&[s[i].1, s[j].1]))); } }
    let ok: Vec<bool> = extra.iter().map(|e| !extra.iter().any(|q| q.2 < e.2 && [(e.0, e.1), (e.1, e.0)].iter().any(|&(x, y)| [(q.0, q.1), (q.1, q.0)].iter().any(|&(u, v)| u == x && v != y && gap_of(ang(s[y].0 - s[x].0), ang(s[v].0 - s[u].0)) < 0.72)))).collect();
    for (e, ok) in extra.iter().zip(ok) { if ok { l.push(Link { a: e.0, b: e.1, staff: true }); } }
    let first = |k: u32| hash(&[k, 5]) as usize % KINDS.len();
    let mut v: Vec<Site> = s.iter().enumerate().map(|(n, (p, k))| { let mut i = first(*k); let nb: Vec<(usize, u32)> = near[n].iter().map(|&j| (first(s[j].1), s[j].1)).collect(); if nb.iter().any(|q| q.0 == i && q.1 < *k) { for t in 0..10 { let j = (hash(&[*k, 6]) as usize + t * 3) % KINDS.len(); if nb.iter().all(|q| q.0 != j) { i = j; break; } } }
        let r = R::new(&[*k, 1]); Site { key: *k, p: *p + Vec3::Y * r.range(-0.8, 0.8), kind: KINDS[i], ways: vec![], fac: vec![], rc: 0.0, h: 3.0, style: 0, turn: r.f() * TAU } }).collect();
    for k in &l { let d = (v[k.b].p - v[k.a].p) * vec3(1.0, 0.0, 1.0); let d = d.normalize(); let (ka, kb) = (v[k.a].key, v[k.b].key); v[k.a].ways.push(Way { to: kb, dir: d, staff: k.staff, from: 0.0 }); v[k.b].ways.push(Way { to: ka, dir: -d, staff: k.staff, from: 0.0 }); }
    for q in &mut v { q.ways.sort_by(|a, b| ang(a.dir).total_cmp(&ang(b.dir))); shape(q); } (v, l)
}
/// the widest stretch of wall without a way out: (middle angle, width)
fn widest(q: &Site) -> (f32, f32) { let n = q.ways.len(); if n == 0 { return (q.turn, TAU); } let mut b = (0.0, 0.0); for i in 0..n { let (x, y) = (ang(q.ways[i].dir), ang(q.ways[(i + 1) % n].dir)); let mut g = (y - x).rem_euclid(TAU); if n == 1 { g = TAU; } if g > b.1 { b = ((x + g * 0.5).rem_euclid(TAU), g); } } b }
const GA: f32 = 11.2; // the great window: distance of its panels from the middle of the tank
/// what the hall's outline is: a straight wall square to each way out, others between them as the angles leave room
fn shape(q: &mut Site) {
    let r = R::new(&[q.key, 2]); q.style = match q.kind { Great => *r.pick(&[CHAR, NAVY]), Jelly | Jelly2 => *r.pick(&[NAVY, CHAR]), Column => *r.pick(&[TEAL, CHAR]), Plant => SERV, Rebuild => RAW, Dry => *r.pick(&[WINE, TEAL]), _ => *r.pick(&[NAVY, TEAL, WINE, CHAR]) } | (r.u() & 0xfff) << 4;
    q.h = match q.kind { Great => r.range(4.9, 5.7), Jelly | Jelly2 => r.range(3.0, 3.7), Column => 8.4, Plant => r.range(4.6, 5.8), Reef => r.range(2.9, 3.6), Flooded => r.range(2.8, 3.3), Rebuild => r.range(3.6, 4.6), Kelp => r.range(4.6, 5.6), Dry => r.range(3.4, 4.2) };
    if q.kind == Great { for w in &mut q.ways { w.from = GA + 3.6; } return; } if q.kind == Column { for w in &mut q.ways { w.from = 9.3; } q.rc = 9.6; return; }
    let big = match q.kind { Kelp => 1.15, Jelly | Jelly2 => 1.02, Plant => 1.12, Flooded => 1.1, _ => 0.95 }; let mut f: Vec<(f32, f32, bool)> = vec![]; let n = q.ways.len();
    for w in &q.ways { f.push((ang(w.dir) + r.range(-0.16, 0.16), r.range(5.6, 9.2) * big, true)); }
    for i in 0..n.max(1) { let (x, g) = if n == 0 { (q.turn, TAU) } else { let x = ang(q.ways[i].dir); let g = (ang(q.ways[(i + 1) % n].dir) - x).rem_euclid(TAU); (x, if n == 1 { TAU } else { g }) }; let m = if g < 1.25 { 0 } else { ((g / 1.15) as i32 - 1 + r.int(0, 1)).clamp(1, 4) }; for k in 0..m { let a = x + g * (k as f32 + 1.0 + r.range(-0.18, 0.18)) / (m as f32 + 1.0); f.push((a, r.range(4.8, 8.6) * big, false)); } }
    let mut poly: Vec<(Vec3, usize)> = vec![(vec3(-13.0, 0.0, -13.0), 99), (vec3(13.0, 0.0, -13.0), 99), (vec3(13.0, 0.0, 13.0), 99), (vec3(-13.0, 0.0, 13.0), 99)]; // each corner with the wall that leaves it
    for (i, &(a, d, _)) in f.iter().enumerate() { let nn = dir(a); let mut o = vec![]; for k in 0..poly.len() { let (p, w) = poly[k]; let (u, _) = poly[(k + 1) % poly.len()]; let (e, g) = (p.dot(nn) - d, u.dot(nn) - d); if e <= 0.0 { o.push((p, w)); if g > 0.0 { o.push((p + (u - p) * (e / (e - g)), i)); } } else if g <= 0.0 { o.push((p + (u - p) * (e / (e - g)), w)); } } poly = o; }
    q.rc = poly.iter().map(|p| p.0.length()).fold(0.0, f32::max) + 0.05;
    for k in 0..poly.len() { let (a, w) = poly[k]; let b = poly[(k + 1) % poly.len()].0; if a.distance(b) < 0.02 { continue; } if w == 99 { let m = (a + b) * 0.5; let nn = vec3(b.z - a.z, 0.0, a.x - b.x).normalize_or(Vec3::X); let nn = if nn.dot(m) < 0.0 { -nn } else { nn }; q.fac.push(Facet { ang: ang(nn), d: m.dot(nn), a, b, way: false }); } else { q.fac.push(Facet { ang: f[w].0, d: f[w].1, a, b, way: f[w].2 }); } }
    for w in &mut q.ways { w.from = q.fac.iter().filter_map(|f| { let c = dir(f.ang).dot(w.dir); if c > 0.05 { Some(f.d / c) } else { None } }).fold(16.0, f32::min); }
}

// ------------------------------------------------------------------ what lives in the water
#[derive(Clone, Copy, PartialEq)] enum Life { Jellies(u32), Reef, Kelp, Grass, Bare, Dark }
struct Win { x: f32, hw: f32, y0: f32, y1: f32, round: bool }
/// a tank behind a wall. Frame: on the wall face at floor level, +z into the water
struct Tk { th: f32, dep: f32, hw: f32, lo: f32, hi: f32, life: Life, sea: Sea, wins: Vec<Win>, rail: bool }
impl S<'_> {
    fn jelly(&mut self, kind: u32, p: Vec3, r: f32, dim: f32, roam: f32) {
        let c = match kind { MOON => *self.r.pick(&[vec3(0.42, 0.66, 1.0), vec3(0.60, 0.62, 1.0), vec3(0.75, 0.55, 0.95)]), NETTLE => *self.r.pick(&[vec3(1.0, 0.46, 0.14), vec3(1.0, 0.36, 0.17), vec3(0.95, 0.60, 0.28)]), CROWN => *self.r.pick(&[vec3(0.35, 0.75, 1.0), vec3(0.30, 0.95, 0.80)]), GIANT => vec3(1.0, 0.52, 0.26), _ => vec3(0.5, 0.8, 1.0) };
        let (n, len) = match kind { MOON => (4600, 1.9), NETTLE => (7000, 8.5), CROWN => (5200, 4.5), GIANT => (15000, 5.2), COMB => (900, 3.5), _ => (0, 1.0) }; let sz = r * len + roam; let w = self.r.f(); self.live(kind, p, Vec3::splat(sz), n, c, vec4(r, dim, roam, w));
    }
    /// a mass of rockwork: lumps melted together. Returns places on top of it where things may grow
    fn reef(&mut self, c: Vec3, r: Vec3, n: i32, q: Quat) -> Vec<Vec3> { let mut v = vec![]; let sd = self.r.u() >> 8 << 4 | 1; for i in 0..n { let k = if i == 0 { 1.0 } else { self.r.range(0.35, 0.72) }; let o = if i == 0 { Vec3::ZERO } else { q * (vec3(self.r.range(-0.85, 0.85), self.r.range(-0.5, 0.62), self.r.range(-0.6, 0.6)) * r) }; let e = r * k * vec3(self.r.range(0.7, 1.05), self.r.range(0.7, 1.1), self.r.range(0.7, 1.05)); let p = c + o; let t = Quat::from_rotation_y(self.r.f() * 3.0) * Quat::from_rotation_z(self.r.range(-0.4, 0.4)); self.o.add(Prim::ellipsoid(p, q * t, e).mat(ROCK).seed(sd).blend(0.16 + 0.12 * r.min_element()).layer(3)); let a = self.r.f() * TAU; v.push(p + vec3(a.cos() * 0.42, 0.88, a.sin() * 0.42) * e); if self.r.chance(0.6) { let a = a + 2.2; v.push(p + vec3(a.cos() * 0.62, 0.74, a.sin() * 0.62) * e); } } v }
    fn coral(&mut self, p: Vec3, s: f32) { let k = self.r.u() >> 8 << 4 | self.r.u() % 7; match self.r.u() % 6 {
        0 | 1 => { let n = 5 + self.r.u() % 4; for i in 0..n { let a = i as f32 * 2.4 + self.r.f(); let l = self.r.range(0.09, 0.17) * s; let b = p + vec3(a.cos() * l * 0.55, l, a.sin() * l * 0.55); let w = 0.013 * s; self.o.add(Prim::rod(p - Vec3::Y * 0.02, b, w * 1.5, w).mat(CORAL).seed(k).blend(0.012).layer(3)); for _ in 0..2 { let e = b + vec3(self.r.range(-0.5, 0.5), self.r.range(0.45, 1.0), self.r.range(-0.5, 0.5)) * l * 0.8; self.o.add(Prim::rod(b, e, w, w * 0.6).mat(CORAL).seed(k).blend(0.01).layer(3)); } } }
        2 => { let e = vec3(0.15, 0.10, 0.14) * s * self.r.range(0.7, 1.3); let t = self.r.turn(); self.o.add(Prim::ellipsoid(p, t, e).mat(CORAL).seed(k | 8).blend(0.02).layer(3)); }
        3 => { for i in 0..3 { let e = vec3(self.r.range(0.14, 0.26), 0.014, self.r.range(0.12, 0.22)) * s; let h = 0.05 + 0.075 * i as f32; let c = p + vec3(self.r.range(-0.08, 0.08), h, self.r.range(-0.08, 0.08)) * s; let t = Quat::from_rotation_z(self.r.range(-0.2, 0.2)) * Quat::from_rotation_x(self.r.range(-0.2, 0.2)); self.o.add(Prim::ellipsoid(c, t, e).mat(CORAL).seed(k).blend(0.02).layer(3)); } self.o.add(Prim::rod(p - Vec3::Y * 0.03, p + Vec3::Y * 0.2 * s, 0.035 * s, 0.02 * s).mat(CORAL).seed(k).blend(0.03).layer(3)); }
        4 => { for _ in 0..4 { let q = p + vec3(self.r.range(-0.1, 0.1), 0.0, self.r.range(-0.1, 0.1)) * s; let h = self.r.range(0.08, 0.22) * s; let t = q + vec3(self.r.range(-0.03, 0.03), h, self.r.range(-0.03, 0.03)); self.o.add(Prim::pipe(q, t, 0.032 * s, 0.020 * s, 0.006).mat(CORAL).seed(k).blend(0.015).layer(3)); } }
        _ => { let c = *self.r.pick(&[vec3(0.42, 0.50, 0.28), vec3(0.55, 0.34, 0.44), vec3(0.50, 0.46, 0.36)]); self.tuft(2, p, Vec3::splat(0.2 * s), 110, c, vec4(0.10 * s, 0.0, 0.0, 6.0)); } } }
    fn tank(&mut self, f: &Fr, t: &Tk) {
        let (z0, z1) = (t.th, t.th + t.dep); let zm = (z0 + z1) * 0.5; let style = match t.life { Life::Jellies(_) => DEEP, Life::Dark => COLD, _ => REEFY } | (self.r.u() & 0xfff) << 4; let sd = self.r.u() & 0xffff0;
        self.o.add(Prim::cuboid(f.at(0.0, (t.lo + t.hi) * 0.5, zm), f.q, vec3(t.hw, (t.hi - t.lo) * 0.5, t.dep * 0.5), 0.12).mat(TANK).seed(style).carve().layer(2));
        for w in &t.wins { let (cy, hh) = ((w.y0 + w.y1) * 0.5, (w.y1 - w.y0) * 0.5);
            if w.round { let g = Fr { o: f.at(w.x, cy, 0.0), q: f.q * Quat::from_rotation_x(PI / 2.0) }; self.o.add(Prim::cylinder(g.at(0.0, t.th * 0.5, 0.0), g.q, w.hw, t.th * 0.5 + 0.13, 0.0, 0.0).mat(FRAME).seed(sd).carve().layer(2)); self.cyl(&g, [0.0, -0.005, 0.0], w.hw + 0.085, 0.022, w.hw - 0.004, 0.006, STEEL, sd | 1); for i in 0..10 { let a = i as f32 * TAU / 10.0 + 0.2; self.cyl(&g, [a.cos() * (w.hw + 0.045), -0.028, a.sin() * (w.hw + 0.045)], 0.012, 0.008, 0.0, 0.002, STEEL, sd | 1); } }
            else { self.o.add(Prim::cuboid(f.at(w.x, cy, t.th * 0.5), f.q, vec3(w.hw, hh, t.th * 0.5 + 0.13), 0.02).mat(FRAME).seed(sd).carve().layer(2)); let e = if w.hw > 1.6 { 0.07 } else { 0.045 };
                for (c, h) in [([w.x, w.y0 - e * 0.6, 0.0], [w.hw + e, e * 0.6, 0.028]), ([w.x, w.y1 + e * 0.5, 0.0], [w.hw + e, e * 0.5, 0.02]), ([w.x - w.hw - e * 0.5, cy, 0.0], [e * 0.5, hh, 0.02]), ([w.x + w.hw + e * 0.5, cy, 0.0], [e * 0.5, hh, 0.02])] { self.bx(f, c, h, 0.005, FRAME, sd | 2); }
                if w.hw > 1.9 { let n = (w.hw * 2.0 / 3.1).round().max(2.0) as i32; for i in 1..n { let x = w.x - w.hw + 2.0 * w.hw * i as f32 / n as f32 + self.r.range(-0.2, 0.2); self.bx(f, [x, cy, 0.13], [0.006, hh, 0.012], 0.002, FRAME, sd | 3); } } }
            let di = self.dirt(); self.pane(f, [w.x, cy, 0.12], w.hw + 0.01, hh + 0.01, &t.sea, di); if w.y0 < 1.15 && w.y1 > 1.2 && self.r.chance(0.6) { let x = w.x + self.r.range(-0.7, 0.7) * w.hw; let y = self.r.range(0.75, 1.15).max(w.y0 + 0.15); self.live(HANDS, f.at(x, y, 0.108), Vec3::splat(0.7), 64, vec3(0.6, 0.63, 0.66), vec4(f.yaw(), 0.34f32.min(w.hw * 0.5), 0.0, 0.0)); }
            if t.rail && !w.round && w.hw > 0.5 { let g = f.on(w.x, w.y0 - 0.115, -0.075, 0.0).tip(0.62, 0.0); self.bx(&g, [0.0, 0.0, 0.0], [w.hw * 0.96, 0.011, 0.075], 0.003, FRAME, sd | 4); let n = (w.hw * 1.7).ceil() as i32; for i in 0..n { if self.r.chance(0.8) { let x = w.hw * 1.8 * ((i as f32 + self.r.range(0.25, 0.75)) / n as f32 - 0.5); let lw = self.r.range(0.10, 0.19); let k = self.r.u(); self.bx(&g, [x, 0.0135, 0.0], [lw, 0.003, 0.055], 0.001, LABEL, k); } } } }
        // light: from above, out of sight over the window's top
        let top = t.hi - 0.18; let n = ((t.hw * 2.0 / 4.2).round() as i32).clamp(1, 4); let pw = match t.life { Life::Dark => 0.05, Life::Jellies(_) => 0.8, _ => 1.0 } * (t.dep * t.hw * 2.0 / n as f32 / 8.0).clamp(0.12, 1.5);
        for i in 0..n { let x = t.hw * 2.0 * ((i as f32 + 0.5) / n as f32 - 0.5) + self.r.range(-0.3, 0.3) * t.hw / n as f32; let z = z0 + (t.dep * self.r.range(0.28, 0.45)).min(2.0); self.light(f.at(x, top, z), 0.10, t.sea.lamp * pw, 6.0 + t.hw.max(t.dep) * 1.6); }
        let strong = match t.life { Life::Jellies(_) => 0.0, Life::Dark => 0.05, _ => 1.0 }; self.live(VOL, f.at(0.0, (t.lo + t.hi) * 0.5, zm - 0.1), vec3(t.hw + 0.1, (t.hi - t.lo) * 0.5 + 0.1, t.dep * 0.5 + 0.12), 0, t.sea.lamp / 22.0 * pw.max(0.25), vec4(f.yaw(), strong, if strong > 0.5 { 0.30 } else { 0.12 }, 0.0));
        if t.hw > 1.7 { self.live(SPILL, f.at(0.0, 1.6, -2.4), vec3(t.hw + 1.2, 2.4, 2.5), 0, t.sea.lamp / 60.0 * pw, vec4(f.yaw(), 1.0, 0.0, 0.0)); }
        let depth = |z: f32| (-t.sea.murk * 0.55 * (z - z0)).exp(); let sandy = !matches!(t.life, Life::Jellies(_)); let sy = t.lo + if sandy { 0.16 } else { 0.0 };
        if sandy { self.o.add(Prim::cuboid(f.at(0.0, t.lo - 0.3, zm), f.q, vec3(t.hw + 0.1, 0.46, t.dep * 0.5 + 0.1), 0.0).mat(SAND).seed(sd).layer(3)); for i in 0..2 + (t.hw * 0.7) as i32 { let k = self.r.range(0.7, 1.3) * t.dep.min(2.5); let x = self.r.range(-1.0, 1.0) * t.hw; let z = if i % 2 == 0 { z0 + 0.1 } else { self.r.range(z0, z1) }; let e = vec3(k * 0.9, k * self.r.range(0.10, 0.22), k * 0.6); self.o.add(Prim::ellipsoid(f.at(x, sy - 0.05, z), f.q, e).mat(SAND).seed(sd).blend(0.25).layer(3)); } }
        let clear = |x: f32, k: f32| x.clamp(-(t.hw - k).max(0.0), (t.hw - k).max(0.0));
        match t.life {
            Life::Jellies(sp) => { let vol = t.hw * 2.0 * t.dep * (t.hi - t.lo); let (wl, wh) = (t.wins.iter().map(|w| w.y0).fold(9.0, f32::min), t.wins.iter().map(|w| w.y1).fold(0.0, f32::max)); let big = t.dep.min(t.hw * 1.3).min((wh - wl) * 1.4);
                if sp == TINY { let k = (vol / 9.0).ceil().clamp(1.0, 4.0) as i32; for i in 0..k { let x = t.hw * 2.0 * ((i as f32 + 0.5) / k as f32 - 0.5); let s = vec3(t.hw / k as f32, (wh - wl) * 0.62, (t.dep * 0.46).min(1.6)); let c = *self.r.pick(&[vec3(0.55, 0.8, 1.0), vec3(0.9, 0.72, 0.9)]); let rr = self.r.range(0.012, 0.024); self.live(TINY, f.at(x, (wl + wh) * 0.5, z0 + s.z + 0.1), s.max(Vec3::splat(0.12)), 5200, c, vec4(rr, f.yaw(), t.sea.murk * 0.5, 0.0)); } }
                else { let rad = match sp { MOON => 0.16, NETTLE => 0.17, CROWN => 0.13, _ => 0.055 } * (big / 1.7).clamp(0.55, 1.5); let n = (vol / (rad * rad * rad * 900.0)).clamp(3.0, 13.0) as i32; let mut put: Vec<(Vec3, f32)> = vec![]; for _ in 0..n * 7 { if put.len() as i32 >= n { break; } let k = self.r.about(1.0, 0.25).clamp(0.5, 1.6) * rad; let hang = match sp { NETTLE => 2.5, CROWN => 1.2, MOON => 0.4, _ => 0.2 } * k; let z = z0 + k * 1.5 + 0.08 + self.r.f().powf(1.4) * (t.dep - k * 3.0 - 0.1).max(0.0); let p = vec3(self.r.range(-1.0, 1.0) * (t.hw - k * 1.6).max(0.0), self.r.range(wl + (wh - wl) * 0.2, wh + 0.1) + hang * 0.4, z); if put.iter().any(|q| ((q.0 - p) * vec3(1.0, 0.75, 1.0)).length() < (q.1 + k) * 1.35) { continue; } put.push((p, k)); self.jelly(sp, f.at(p.x, p.y.min(t.hi - k * 1.1), p.z), k, depth(p.z).max(0.12), k * 0.55); } } }
            Life::Reef => { let n = (t.hw * 0.95).ceil().clamp(1.0, 5.0) as i32; let hh = t.wins.iter().map(|w| w.y1).fold(0.0, f32::max) - sy; for i in 0..n { let x = t.hw * 2.0 * ((i as f32 + self.r.range(0.2, 0.8)) / n as f32 - 0.5); let e = vec3(self.r.range(0.45, 0.9) * (t.hw / n as f32).clamp(0.3, 1.3) * 1.25, hh * self.r.range(0.26, 0.62), (t.dep * self.r.range(0.24, 0.38)).min(1.4)); let z = z1 - e.z * self.r.range(0.4, 0.9); let g = self.reef(f.at(clear(x, e.x * 0.4), sy + e.y * 0.35, z.max(z0 + e.z * 1.35)), e, if t.hw > 1.0 { 4 } else { 3 }, f.q); let k = (0.55 + 0.35 * t.dep.min(2.5)).min(1.5); for p in g { if self.r.chance(0.62) { let m = k * self.r.range(0.7, 1.3); self.coral(p, m); } } }
                let c = f.at(0.0, sy + hh * 0.62, z0 + t.dep * 0.42); let fl = self.r.range(0.045, 0.075); self.shoal(c, vec3(t.hw * 0.8, hh * 0.3, t.dep * 0.33), f.yaw(), if t.hw > 1.4 { 34 } else { 9 }, fl, t.sea); if self.r.chance(0.7) { self.shoal(c, vec3(t.hw * 0.7, hh * 0.25, t.dep * 0.3), f.yaw(), 5, fl * 2.0, t.sea); } }
            Life::Kelp => { let n = (t.hw * t.dep * 0.42).ceil().clamp(2.0, 12.0) as i32; for i in 0..n { let x = self.r.range(-0.95, 0.95) * t.hw; let z = if i % 3 == 0 { self.r.range(z0 + 0.5, z0 + 1.2) } else { self.r.range(z0 + 0.8, z1 - 0.3) }; let x = if i % 3 == 0 { x.signum() * t.hw * self.r.range(0.6, 0.95) } else { x }; let h = (t.hi - sy) * self.r.range(0.7, 0.98); let e = self.r.range(0.18, 0.4); let q = self.r.turn(); self.o.add(Prim::ellipsoid(f.at(x, sy, z), q, vec3(e, e * 0.7, e * 0.8)).mat(ROCK).seed(sd | 1).blend(0.08).layer(3)); let c = vec3(0.20, 0.17, 0.045) * self.r.range(0.8, 1.35); self.tuft(0, f.at(x, sy + h * 0.5, z), vec3(0.8, h * 0.5, 0.8), 260, c, vec4(h, 0.0, 0.0, 9.0)); }
                for _ in 0..2 + (t.hw * 0.4) as i32 { let e = vec3(self.r.range(0.5, 1.1), self.r.range(0.35, 0.8), self.r.range(0.5, 0.9)) * (t.dep / 3.5).clamp(0.4, 1.4); let c = f.at(self.r.range(-0.9, 0.9) * t.hw, sy + e.y * 0.3, self.r.range(z0 + t.dep * 0.45, z1 - 0.2)); self.reef(c, e, 3, f.q); }
                let l = self.r.range(0.10, 0.16); self.shoal(f.at(0.0, (sy + t.hi) * 0.5, z0 + t.dep * 0.45), vec3(t.hw * 0.75, (t.hi - sy) * 0.22, t.dep * 0.28), f.yaw(), 90, l, t.sea); self.live(SHAFTS, f.at(0.0, (sy + t.hi) * 0.5, z0 + t.dep * 0.5), vec3(t.hw, (t.hi - sy) * 0.5, t.dep * 0.4), 16, t.sea.lamp / 14.0 * 0.016, vec4(f.yaw(), 0.0, 0.0, 0.0)); }
            Life::Grass => { for _ in 0..(t.hw * t.dep * 5.0).clamp(6.0, 60.0) as i32 { let p = f.at(self.r.range(-0.95, 0.95) * t.hw, sy + 0.02, self.r.range(z0 + 0.15, z1 - 0.1)); if noise(p * 0.9, 5) > -0.25 { let c = vec3(0.11, 0.20, 0.05) * self.r.range(0.8, 1.3); let h = self.r.range(0.28, 0.52); self.tuft(1, p, vec3(0.3, 0.6, 0.3), 70, c, vec4(h, 0.0, 0.0, 6.0)); } } let e = 0.28 * t.dep.min(2.0); let c = f.at(self.r.range(-0.7, 0.7) * t.hw, sy, z1 - e); self.reef(c, vec3(e * 1.3, e, e), 3, f.q); self.shoal(f.at(0.0, sy + 0.7, z0 + t.dep * 0.45), vec3(t.hw * 0.7, 0.25, t.dep * 0.3), f.yaw(), 16, 0.06, t.sea); }
            _ => {} }
        if sandy && t.life != Life::Dark && self.r.chance(0.55) { let x = self.r.range(-0.8, 0.8) * t.hw; self.live(BUBBLES, f.at(x, (sy + t.hi) * 0.5, z1 - 0.35), vec3(0.12, (t.hi - sy) * 0.5, 0.12), 260, t.sea.lamp / 22.0 * 0.30, Vec4::ZERO); }
        if t.hw > 1.2 { self.live(SNOW, f.at(0.0, (t.lo + t.hi) * 0.5, zm), vec3(t.hw, (t.hi - t.lo) * 0.5, t.dep * 0.5), 260, t.sea.lamp / 22.0 * 0.06, vec4(f.yaw(), 0.0, 0.0, 0.0)); }
    }
    /// size: how far the shoal swims from its middle; len: length of one fish
    fn shoal(&mut self, p: Vec3, size: Vec3, yaw: f32, n: u32, len: f32, w: Sea) { let k = self.r.f(); self.live(SHOAL, p, size + 0.25, n * 10, w.lamp / 22.0, vec4(len, yaw, w.murk, k)); }
}
