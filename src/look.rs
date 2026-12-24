//! What is it that he looks at? A ray on the processor through the solids of the plan, no longer than an arm. General: the scenes' things are told apart here by place and material;
//! what is made in the shaders (whole bookcases are one solid) is worked out again with the same sums, so that the book he takes is the book he sees.
use crate::{plan::*, sdf};
pub const REACH: f32 = 1.6;
/// a book as it stands or lies there
#[derive(Clone, Debug)] pub struct BookAt { /// number of its title on the back (assets/books/works.txt), None: nothing to be read there
    pub title: Option<usize>, /// volume of a set, and how many there are
    pub vol: Option<(u32, u32)>, /// colour of the binding in linear light; 0 cloth, 1 leather, 2 paper
    pub cover: Vec3, pub kind: u32, /// lies open, at one of the three pages that are known (0..2) or another (3)
    pub open: Option<u32>, /// how worn, 0..1
    pub worn: f32, /// thickness and height
    pub size: (f32, f32) }
#[derive(Clone, Debug)] pub enum Kind { Book(BookAt) }
/// something within reach: its number is the same whoever asks and whenever
#[derive(Clone, Debug)] pub struct Thing { pub id: u32, pub at: Vec3, pub far: f32, pub kind: Kind }

// ---- the same chance as in shaders/common.wgsl and prim.wgsl
fn cp(x: f32, y: f32, z: f32) -> Vec3 { let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let mut h = k(x, 0x27d4eb2d) ^ k(y, 0x165667b1) ^ k(z, 0x9e3779b1) ^ 0x5bd1e995; h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d); h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39); h ^= h >> 15; vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) / 1023.0 }
fn hashv(a: u32, b: u32) -> f32 { (hash(&[a, b]) >> 8) as f32 / 16777216.0 }
fn rn(s: u32, k: u32) -> f32 { hashv(s, k + 90) }
fn fract(x: f32) -> f32 { x - x.floor() } fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t } fn round(x: f32) -> f32 { x.round_ties_even() }
fn srgb(c: Vec3) -> Vec3 { c.powf(2.2) }
// ---- shaders/library.wgsl, line for line
#[derive(Clone, Copy)] struct Bk { d: f32, b: f32, ht: f32, r: Vec3, g: Vec3, set: bool, vol: f32, of: f32, id: u32 }
fn bord(i: f32, s: f32, m: f32) -> f32 { (i + 0.60 * (cp(i, s, 1.0).x - 0.5)) * m }
fn cell_of(x: f32, s: f32, m: f32) -> (f32, f32) { let mut i = (x / m).floor(); if x < bord(i, s, m) { i -= 1.0; } else if x > bord(i + 1.0, s, m) { i += 1.0; } let (a, b) = (bord(i, s, m), bord(i + 1.0, s, m)); (i, if x - a > b - x { 1.0 } else { -1.0 }) }
fn borders(x: f32, s: f32, m: f32) -> (f32, f32, f32) { let mut i = (x / m).floor(); let mut a = bord(i, s, m); let mut b = bord(i + 1.0, s, m); if x < a { i -= 1.0; b = a; a = bord(i, s, m); } else if x > b { i += 1.0; a = b; b = bord(i + 1.0, s, m); } (a, b, i) }
fn one_book(x: f32, y: f32, z: f32, b: f32, ht: f32, dep: f32, round_: bool) -> f32 { let rr = if round_ { (b * 0.85).min(0.011) } else { 0.0015 }; let k = (x.abs() / b).min(1.5); let zz = z - if round_ { (b * 0.32).min(0.007) } else { 0.0005 } * k * k; let r = rr.min(b); let q = vec2(x.abs() - (b - r), (zz - dep * 0.5).abs() - (dep * 0.5 - r)); let d2 = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r; let mut dy = y - ht; if x.abs() < b - 0.0026 && zz > 0.0045 { dy += 0.0038; } d2.max(dy) }
#[allow(clippy::too_many_arguments)] fn books(x: f32, y: f32, z: f32, w: f32, room: f32, deep: f32, s: f32, want: f32) -> Option<Bk> {
    let mut o = Bk { d: 9.0, b: 0.0, ht: 0.0, r: Vec3::ZERO, g: Vec3::ZERO, set: false, vol: 0.0, of: 0.0, id: 0 }; let sp = cp(s, 3.0, 9.0); if want <= 0.001 || sp.x > 0.35 + want { return None; }
    let m = mix(0.027, 0.041, sp.z) * if room > 0.33 { 1.25 } else { 1.0 }; let gg = 3.0 + (sp.y * 6.0).floor(); let sh = (sp.x * 91.0).floor(); let ta = if sp.y > 0.5 { 1.0 } else { -1.0 } * (0.13 + 0.22 * fract(sp.y * 17.0)); let gapy = 0.05 + 0.62 * (1.0 - want) + 0.10 * fract(sp.x * 13.0); let leans = fract(sp.y * 31.0) > 0.58;
    let mut piled = false; for c in 0..if leans { 6 } else { 3 } { let lean = c > 2; let k3 = c % 3; let t = if lean { ta } else { 0.0 }; let xx = x - t * y; let (mut a, mut e, mut i) = borders(xx, s, m); if k3 == 1 { i -= 1.0; e = a; if i < 0.0 { continue; } a = bord(i, s, m); } else if k3 == 2 { i += 1.0; a = e; e = bord(i + 1.0, s, m); } if i < 0.0 { continue; }
        let j = ((i + sh) / gg).floor(); let g = cp(j, s, 5.0); let r = i + sh - j * gg; let kind = if g.x > 0.93 && gg * m > 0.2 { 3 } else if leans && g.x > 0.78 { 2 } else if g.x > gapy { 1 } else { 0 };
        if !lean && !piled && kind == 3 { piled = true; let xa = bord(i - r, s, m); let l = gg * m; let ty = 0.036; let k = cell_of(y, s + 7.0, ty); for v in 0..2 { let iy = k.0 + v as f32 * k.1; if iy < 0.0 || iy > 1.0 + 5.0 * g.y || bord(iy + 1.0, s + 7.0, ty) > room - 0.02 { continue; } let u = cp(iy, s, 8.0 + j); let a = bord(iy, s + 7.0, ty).max(0.0); let e = bord(iy + 1.0, s + 7.0, ty); let ht = (l - 0.012).min(0.17 + 0.10 * u.x); let q = vec2(x - xa - l * 0.5 - (u.y - 0.5) * (l - ht), z - 0.014 - 0.03 * u.z); let an = (u.y - 0.5) * 0.12; let q2 = vec2(q.x * an.cos() - q.y * an.sin(), q.y * an.cos() + q.x * an.sin()); let b = ((e - a) * 0.5 - 0.0006).max(0.004); let d = one_book(y - (a + e) * 0.5, q2.x.abs(), q2.y, b, ht * 0.5, (0.68 * ht).min(deep - 0.05), u.x > 0.4); if d < o.d && xa > 0.0 && xa + l < w { o = Bk { d, b, ht, r: u, g: cp(iy, s, 6.0), set: false, vol: 0.0, of: 0.0, id: 0x4000 + (j as i32 as u32 & 0xff) * 64 + iy as u32 }; } } continue; }
        if kind == 0 || kind == 3 || (kind == 2) != lean { continue; } if lean && (if ta > 0.0 { r > gg - 2.5 } else { r < 2.0 }) { continue; }
        let u = cp(i, s, 2.0); let set = g.y > 0.42 && gg > 3.5; let v = if set { mix(g.z, u.y, 0.04) } else { u.y }; let ht = (room * (0.60 + 0.33 * v)).min(room - 0.012).min(0.42); if a < 0.001 || e > w - 0.001 || (lean && (e + t * ht > w - 0.002 || a + t * ht < 0.002)) { continue; }
        let b = (e - a) * 0.5 - 0.0005 - if u.x > 0.7 { 0.0012 } else { 0.0 }; let sb = 0.010 + if set { 0.004 * u.z } else { 0.030 * u.z * u.z + if u.x >= 0.93 { 0.02 } else { 0.0 } } + 0.012 * g.x; let d = one_book(xx - (a + e) * 0.5, y, z - sb, b, ht, if lean { (ht * 0.70).min(deep - sb - 0.004) } else { deep - sb + 0.03 }, g.z + 0.2 * u.x > 0.25) * if lean { 0.95 } else { 1.0 };
        if d < o.d { o = Bk { d, b, ht, r: u, g: if set { g } else { vec3(u.z, g.y, fract(u.x * 7.31 + u.y * 3.7)) }, set, vol: r, of: gg, id: i as u32 & 0x3fff }; if !set { o.g.y = fract(u.x * 13.7 + u.z * 5.1); } } }
    if o.d < 8.0 { Some(o) } else { None }
}
fn shelf_at(k: f32, n: f32, hh: f32, s: f32, jit: f32) -> f32 { let t = k / n; let y = hh * (t + 0.22 * t * (1.0 - t)); if jit == 0.0 || k < 0.5 || k > n - 0.5 { return y; } y + jit * (cp(k, s, 21.0).x - 0.5) }
/// distance to a bookcase with all that stands in it, and the nearest book
fn bookcase(l: Vec3, dim: Vec3, seed: u32, fill: f32, style: f32) -> (f32, Option<(Bk, u32)>) {
    let (w, h, dd) = (dim.x, dim.y, dim.z); let iron = (style + 0.5) as i32 == 1; let tu = if iron { 0.011 } else { 0.013 }; let ts = if iron { 0.0065 } else { 0.011 }; let pl = if iron { 0.045 } else { 0.085 }; let co = if iron { 0.012 } else { 0.075 }; let sd = (seed % 3989) as f32; let q = l.abs() - (dim - 0.002); let bx = q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - 0.002;
    let y = l.y + h; let zf = dd - l.z; let nb = round(2.0 * w / 0.92).max(1.0); let bw = 2.0 * w / nb; let bi = ((l.x + w) / bw).floor().clamp(0.0, nb - 1.0); let x = l.x + w - bi * bw; let up = x.min(bw - x) - tu; let hh = 2.0 * h - pl - co; let n = round(hh / 0.315).max(1.0); let jit = if seed & 4096 != 0 { 0.09 } else { 0.0 }; let sj = sd + if iron || seed & 8192 != 0 { bi * 7.0 } else { 0.0 };
    let t = ((y - pl) / hh).clamp(0.0, 1.0); let mut k = (n * (1.22 - (1.4884 - 0.88 * t).max(0.0).sqrt()) / 0.44).floor().clamp(0.0, n - 1.0); let mut b0 = shelf_at(k, n, hh, sj, jit); if y - pl < b0 && k > 0.5 { k -= 1.0; b0 = shelf_at(k, n, hh, sj, jit); } let mut b1 = shelf_at(k + 1.0, n, hh, sj, jit); if y - pl > b1 && k < n - 1.5 { k += 1.0; b0 = b1; b1 = shelf_at(k + 1.0, n, hh, sj, jit); }
    let xr = 2.0 * x / bw - 1.0; let bow = 1.0 - xr * xr; let sg = if iron { 0.002 } else { 0.006 } * bow; if k > 0.5 { b0 -= sg * (0.3 + 1.6 * fract(k * 0.618 + sj * 0.377)); } if k < n - 1.5 { b1 -= sg * (0.3 + 1.6 * fract((k + 1.0) * 0.618 + sj * 0.377)); }
    let lo = if k > 0.5 { ts } else { 0.0 }; let yy = y - pl - b0 - lo; let room = b1 - b0 - lo - if k < n - 1.5 { ts } else { 0.0 }; let set1 = if iron { 0.0 } else { 0.012 }; let inside = y > pl && y < 2.0 * h - co; let byy = yy.min(room - yy); let brd = byy.max(set1 + 0.005 - zf); let back = 2.0 * dd - 0.030 - zf; let face = if inside { set1 } else { 0.0 };
    let mut d = bx.max(up.min(brd).min(back)).max(face - zf); let s = sd * 3.0 + bi * 41.0 + k * 13.0; if !inside { return (d, None); } if zf - set1 < -0.003 { return (d.min(0.010 - zf + set1).max(bx), None); } let b = books(x - tu, yy, zf - set1, bw - 2.0 * tu, room, 2.0 * dd - 0.032 - set1, s, fill); let mut hit = None; if let Some(b) = b { let e = b.d.max(bx); if e < d { d = e; hit = Some((b, hash(&[bi as u32, k as u32, b.id]))); } } (d, hit)
}
const HIDE: [[f32; 3]; 8] = [[0.36, 0.235, 0.15], [0.27, 0.16, 0.105], [0.44, 0.31, 0.20], [0.20, 0.13, 0.10], [0.33, 0.13, 0.10], [0.30, 0.20, 0.13], [0.17, 0.19, 0.15], [0.24, 0.17, 0.13]];
const CLOTH: [[f32; 3]; 12] = [[0.22, 0.25, 0.20], [0.31, 0.14, 0.13], [0.17, 0.19, 0.24], [0.36, 0.28, 0.19], [0.14, 0.14, 0.14], [0.27, 0.19, 0.14], [0.41, 0.36, 0.27], [0.22, 0.24, 0.20], [0.34, 0.20, 0.13], [0.25, 0.26, 0.17], [0.21, 0.12, 0.14], [0.30, 0.28, 0.24]];
fn hide(t: f32) -> Vec3 { srgb(HIDE[(t * 7.99) as usize].into()) } fn cloth(t: f32) -> Vec3 { srgb(CLOTH[(t * 11.99) as usize].into()) }
fn shelved(b: &Bk, titles: usize) -> BookAt { let t = (b.g.y * titles as f32 * 0.999) as usize; let tone = 0.80 + 0.42 * fract(b.r.y * 5.0); let (cover, kind) = if b.g.x < 0.46 { (hide(fract(b.g.z * 3.0)) * tone, 1) } else if b.g.x < 0.90 { (cloth(fract(b.g.z * 5.0)) * tone, 0) } else { (srgb(vec3(0.55, 0.46, 0.33)) * tone, 2) }; BookAt { title: Some(t.min(titles - 1)), vol: if b.set { Some((b.vol as u32, b.of as u32)) } else { None }, cover, kind, open: None, worn: b.r.x, size: (b.b * 2.0, b.ht) } }
fn frame(p: &Prim, w: Vec3) -> Vec3 { Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w).conjugate() * (w - p.pos) }

/// how a scene's solid is to be taken: a case full of books, a closed book, an open one, or nothing in particular
#[derive(PartialEq, Clone, Copy)] enum As { Case, Shut, Open, School, Other }
fn as_what(scene: &str, p: &Prim) -> As { match (scene, p.mat) { ("library" | "castle", 20) => As::Case, ("library" | "castle", 27) => As::Shut, ("library" | "castle", 44) => As::Open, ("school", 20) if p.seed >> 31 == 1 && p.size.max_element() < 0.2 => As::School, _ => As::Other } }
/// the first thing along the ray that can be taken in the hand, if nothing stands before it
pub fn look(scene: &str, prims: &[Prim], solid: bool, eye: Vec3, dir: Vec3, titles: usize) -> Option<Thing> {
    let end = eye + dir * REACH; let (lo, hi) = (eye.min(end) - 0.12, eye.max(end) + 0.12); let near: Vec<(&Prim, As)> = prims.iter().filter(|p| p.lo.cmple(hi).all() && p.hi.cmpge(lo).all()).map(|p| (p, as_what(scene, p))).collect(); if !near.iter().any(|n| n.1 != As::Other) { return None; }
    // what stands within reach but is only a hair away from the line counts as well: a thin book is hard to hit
    let mut t = 0.05; for _ in 0..160 { let w = eye + dir * t; let mut d = if solid { -50.0f32 } else { 50.0 }; let mut who: Option<(&Prim, As, Option<(Bk, u32)>)> = None; for (p, a) in &near { if p.op == 2 { continue; } let gap = (p.lo - w).max(w - p.hi).max_element(); if gap > 0.25 { if p.op == 0 { d = d.min(gap); } continue; } let mut e = sdf::prim(p, w); let mut bk = None; if *a == As::Case && e < 0.05 { let r = bookcase(frame(p, w), p.size, p.seed, p.par.y, p.par.w); e = r.0; bk = r.1; }
            match p.op { 0 => { if e < d { d = e; who = Some((p, *a, bk)); } } 1 => { if -e > d { d = -e; who = None; } } _ => {} } }
        if d < 0.0012 { let (p, a, bk) = who?; let kind = match a { As::Case => { let (b, _) = bk?; shelved(&b, titles) } As::Shut => { let r0 = rn(p.seed, 1); BookAt { title: Some(p.seed as usize % titles), vol: None, cover: if r0 < 0.45 { hide(rn(p.seed, 3)) } else { cloth(rn(p.seed, 2)) }, kind: (r0 < 0.45) as u32, open: None, worn: rn(p.seed, 5), size: (p.size.y * 2.0, p.size.z * 2.0) } }
                As::Open => { let n = p.par.y as u32; BookAt { title: None, vol: None, cover: cloth(rn(p.seed, 2)), kind: 0, open: Some(n.min(3)), worn: 0.6, size: (p.size.y * 2.0, p.size.z * 2.0) } }
                As::School => { const A: [[f32; 3]; 8] = [[0.36, 0.17, 0.14], [0.18, 0.24, 0.32], [0.22, 0.29, 0.21], [0.50, 0.41, 0.28], [0.30, 0.22, 0.16], [0.56, 0.52, 0.45], [0.42, 0.33, 0.36], [0.24, 0.24, 0.24]]; BookAt { title: None, vol: None, cover: srgb(A[(p.seed & 7) as usize].into()), kind: 0, open: None, worn: 0.7, size: (p.size.min_element() * 2.0, p.size.max_element() * 2.0) } } As::Other => return None };
            return Some(Thing { id: if let Some((_, k)) = bk { hash(&[p.id, k]) } else { p.id }, at: w, far: t, kind: Kind::Book(kind) }); }
        t += (d * 0.9).max(0.0012); if t > REACH { return None; } } None
}
#[cfg(test)] mod tests { use super::*;
    /// the sums are those of the shader: a row of books has borders that never cross, and a book is found where one stands
    #[test] fn finds_a_book() { let mut n = 0; let mut seen = std::collections::HashSet::new(); for seed in 0..40u32 { let p = Prim::cuboid(vec3(0.0, 1.2, 0.0), Quat::IDENTITY, vec3(1.2, 1.2, 0.16), 0.002).mat(20).seed(seed * 7919 + 5).layer(6).tag(0.9, 0.0); for k in 0..25 { let eye = vec3(-1.0 + k as f32 * 0.08, 1.5, 0.95); if let Some(t) = look("library", &[p], false, eye, Vec3::NEG_Z, 100) { let Kind::Book(b) = &t.kind; assert!(b.size.0 > 0.004 && b.size.1 > 0.1, "{b:?}"); assert!(t.far < 1.2); n += 1; seen.insert(t.id); } } } println!("{n} looks, {} books", seen.len()); assert!(n > 500 && seen.len() > 300); }
}
