//! The pile of rock the caves lie in: beds laid down one on another, tilted, gently folded, broken by faults.
//! A bed is found from its height in the pile alone, so it runs on through the whole country and can be followed with the eye. Mirrors the first part of shaders/caverns.src.wgsl.
use super::gn;
use crate::plan::*;
pub(super) const SUBN: [f32; 18] = [2.0, 7.0, 2.0, 8.0, 7.0, 4.0, 4.0, 2.0, 1.0, 1.0, 3.0, 2.0, 1.0, 2.0, 3.0, 1.0, 1.0, 1.0];
const TYP: [usize; 16] = [0, 1, 2, 3, 1, 0, 4, 2, 1, 5, 6, 3, 0, 4, 2, 1]; const THK: [f32; 7] = [1.9, 0.72, 0.34, 0.95, 0.5, 9.0, 0.4];
const RKS: [u32; 42] = [0, 0, 0, 13, 0, 2, 0, 5, 5, 7, 13, 1, 1, 1, 4, 1, 3, 1, 2, 2, 2, 12, 2, 2, 6, 6, 7, 6, 6, 13, 8, 8, 8, 8, 8, 8, 3, 3, 1, 3, 5, 3]; const RES: [f32; 14] = [0.55, -0.05, 0.35, -0.35, -1.0, 0.25, -0.15, 0.45, 0.6, 0.1, 0.5, -0.9, 0.3, 0.5];
fn cp(x: f32, y: f32, z: f32) -> Vec3 { let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let mut h = k(x, 0x27d4eb2d) ^ k(y, 0x165667b1) ^ k(z, 0x9e3779b1) ^ 0x5bd1e995; h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d); h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39); h ^= h >> 15; vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) / 1023.0 }
fn edge(i: f32, n: f32, key: f32) -> f32 { if n > 0.5 { if i <= 0.0 { return 0.0; } if i >= n { return n; } } i + (cp(i, key, 3.0).x - 0.5) * 0.72 }
pub(super) fn split(q: f32, lo: f32, hi: f32, n: f32, key: f32) -> (f32, f32, f32) { let u = (hi - lo) / n.max(1.0); let x = (q - lo) / u; let mut i = x.floor(); if n > 0.5 { i = i.clamp(0.0, n - 1.0); } let (mut a, mut b) = (edge(i, n, key), edge(i + 1.0, n, key)); if x < a { i -= 1.0; b = a; a = edge(i, n, key); } else if x >= b { i += 1.0; a = b; b = edge(i + 1.0, n, key); } (i, lo + a * u, lo + b * u) }
/// one bed: lower and upper height in the pile, how far it stands out of a wall (m), which rock
#[derive(Clone, Copy, Debug)] pub struct Bed { pub lo: f32, pub hi: f32, pub r: f32, pub rock: u32, pub h: f32, pub key: f32 }
pub fn bed(q: f32) -> Bed {
    let a = split(q, 0.0, 5.2, 0.0, 3.0); let hm = cp(a.0, 71.0, 5.0); let ty = TYP[(hm.x * 15.99) as usize]; let n = ((a.2 - a.1) / THK[ty] + 0.5).floor().max(1.0); let b = split(q, a.1, a.2, n, a.0 * 7.0 + 1.0); let hb = cp(a.0, b.0, 9.0);
    let mut rock = RKS[ty * 6 + (hb.x * 5.99) as usize]; if b.0 > n - 1.5 && n > 2.5 && cp(a.0 + 1.0, 71.0, 5.0).y > 0.70 { rock = 11; }
    Bed { lo: b.1, hi: b.2, r: (RES[rock as usize] + (hb.y - 0.5) * 1.1).clamp(-1.0, 1.0) * 0.16 * (b.2 - b.1).min(0.9), rock, h: hb.z, key: a.0 * 11.0 + b.0 * 3.0 + 2.0 }
}
fn ss(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn relief(q: f32) -> f32 { let b = bed(q); let up = b.hi - q < q - b.lo; let a = (b.hi - q).min(q - b.lo).max(0.0); let t = (b.hi - b.lo).min(0.9); let c = bed(if up { b.hi + 0.004 } else { b.lo - 0.004 }); let tc = (c.hi - c.lo).min(0.9); let v = (b.r * tc + c.r * t) / (t + tc); v + (b.r - v) * ss(0.0, 0.5 * t, a) }
/// how far the block of country at p slipped, and the distance to the nearest fault
pub fn fault(p: Vec3) -> (f32, f32) { let (mut o, mut d) = (0.0, 99f32); for k in 0..2 { let f = k as f32; let t = 0.68 + 1.47 * f; let s = p.dot(vec3(t.cos(), 0.24 - 0.44 * f, t.sin())); let c = split(s, 0.0, 88.0 + 47.0 * f, 0.0, 31.0 + f); o += (cp(c.0, 41.0 + f, 7.0).x - 0.5) * (2.6 + 1.6 * f); d = d.min((s - c.1).min(c.2 - s)); } (o, d.max(0.0)) }
/// height in the pile of rock at p
pub fn height(p: Vec3) -> f32 { height_at(p, fault(p).0) }
pub(super) fn height_at(p: Vec3, slip: f32) -> f32 { p.y + 0.07 * p.x - 0.045 * p.z + 4.0 * gn(vec3(p.x * 0.007, 0.0, p.z * 0.007) + 3.5) + 0.10 * gn(p * 0.17) + slip }
/// everything there is to know about the rock at p
pub fn strata(p: Vec3) -> Bed { bed(height(p)) }
/// what the beds and faults add to the distance (scene_macro in the shader)
pub fn shape(p: Vec3) -> f32 { let (slip, f) = fault(p); 0.06 * (1.0 - ss(0.0, 0.35, f)) - relief(height_at(p, slip)) * ss(0.0, 0.45, f) }
