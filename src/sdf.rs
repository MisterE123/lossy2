//! The same solids on the processor: for maps, tests and placing things on surfaces. Mirrors shaders/prim.wgsl.
use crate::plan::*;
fn len2(a: f32, b: f32) -> f32 { (a * a + b * b).sqrt() }
fn bx(p: Vec3, h: Vec3, r: f32) -> f32 { let q = p.abs() - (h - r); q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r }
fn h1(s: u32, i: u32) -> f32 { (hash(&[s, i]) >> 8) as f32 / 16777216.0 }
pub fn prim(p: &Prim, w: Vec3) -> f32 {
    if p.kind == 9 { return bezier(p, w); }
    let q = Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w); let l = q.conjugate() * (w - p.pos); let s = p.size;
    match p.kind {
        0 => bx(l, s, p.round),
        1 => { let k0 = (l / s).length(); let k1 = (l / (s * s)).length(); if k1 < 1e-6 { -s.min_element() } else { k0 * (k0 - 1.0) / k1 } }
        2 => { let t = ((l.y + s.y) / (2.0 * s.y).max(1e-5)).clamp(0.0, 1.0); vec3(l.x, l.y + s.y - t * 2.0 * s.y, l.z).length() - (s.x + (p.par.x - s.x) * t) }
        3 => { let r = len2(l.x, l.z); let dr = if p.par.x > 0.0 { let m = (s.x + p.par.x) * 0.5; (r - m).abs() - (s.x - p.par.x) * 0.5 } else { r - s.x }; let (a, b) = (dr + p.round, l.y.abs() - s.y + p.round); a.max(b).min(0.0) + len2(a.max(0.0), b.max(0.0)) - p.round }
        4 => { let t = ((l.y + s.y) / (2.0 * s.y)).clamp(0.0, 1.0); let r = p.par.x + (p.par.y - p.par.x) * t; let sl = (p.par.x - p.par.y) / (2.0 * s.y); let (a, b) = ((len2(l.x, l.z) - r) / (1.0 + sl * sl).sqrt() + p.round, l.y.abs() - s.y + p.round); a.max(b).min(0.0) + len2(a.max(0.0), b.max(0.0)) - p.round }
        5 => { let mut a = l.z.atan2(l.x).abs(); if a > p.par.z { a = p.par.z; let c = vec3(p.par.x * a.cos(), 0.0, p.par.x * a.sin()); return (vec3(l.x, l.y, l.z.abs()) - c).length() - p.par.y; } len2(len2(l.x, l.z) - p.par.x, l.y) - p.par.y }
        6 => { let (sp, ri) = (p.par.x, p.par.y); let e = if l.y > sp { let k0 = len2(l.x / s.x, (l.y - sp) / ri); let k1 = len2(l.x / (s.x * s.x), (l.y - sp) / (ri * ri)); if k1 < 1e-6 { -s.x.min(ri) } else { k0 * (k0 - 1.0) / k1 } } else { (l.x.abs() - s.x).max(-l.y) }; let z = l.z.abs() - s.z; if e > 0.0 && z > 0.0 { len2(e, z) } else { e.max(z) } }
        7 => { let mut d = bx(l, s, 0.0); let n = p.par.x as u32; for i in 0..n { let a = h1(p.seed, i * 3) * 6.2831853; let z = h1(p.seed, i * 3 + 1) * 2.0 - 1.0; let r = (1.0 - z * z).sqrt(); let nn = vec3(r * a.cos(), z, r * a.sin()); let e = (nn.abs() * s).dot(Vec3::ONE); d = d.max(nn.dot(l) - e * (0.42 + 0.3 * h1(p.seed, i * 3 + 2))); } d - p.round }
        8 => { let n = vec3(s.y, s.x, 0.0).normalize(); bx(l, s, 0.0).max(n.dot(l)) - p.round }
        10 => { let (n, g, r) = (p.par.x, p.par.y, p.par.z); let i = (l.z / g).floor().clamp(0.0, n - 1.0); let mut d = f32::MAX; for k in -1..=1 { let c = (i + k as f32).clamp(0.0, n - 1.0); let top = (c + 1.0) * r; let h = top * 0.5 + 0.3; d = d.min(bx(l - vec3(0.0, top - h, (c + 0.5) * g), vec3(s.x, h, g * 0.5 + 0.004), 0.0)); } d - p.round }
        11 => bx(l + vec3(0.0, s.y, 0.0), s, p.round),
        19 => crate::casts::prim(p, l),
        _ => 1e3,
    }
}
fn bezier(p: &Prim, w: Vec3) -> f32 {
    let (a, b, c) = (p.pos, vec3(p.rot.x, p.rot.y, p.rot.z), p.size); let mut best = (f32::MAX, 0.0); // eight chords and a refinement: never exact, never far off
    let at = |t: f32| { let u = 1.0 - t; a * (u * u) + b * (2.0 * u * t) + c * (t * t) }; let sq = if p.par.x > 0.0 { p.par.x } else { 1.0 };
    let iv = vec3(1.0, 1.0 / sq, 1.0); let _ = &at; let (ka, kb, kc) = ((a - w) * iv, 2.0 * (b - a) * iv, (a - 2.0 * b + c) * iv); let len = |t: f32| (ka + (kb + kc * t) * t).length();
    for i in 0..=6 { let t = i as f32 / 6.0; let d = len(t); if d < best.0 { best = (d, t); } }
    let (k3, k2, k1, k0) = (2.0 * kc.dot(kc), 3.0 * kb.dot(kc), kb.dot(kb) + 2.0 * ka.dot(kc), ka.dot(kb)); for _ in 0..4 { let t = best.1; let f = ((k3 * t + k2) * t + k1) * t + k0; let g = ((3.0 * k3 * t + 2.0 * k2) * t + k1).max(0.12 * k1 + 1e-6).max(1e-6); best.1 = (t - (f / g).clamp(-0.12, 0.12)).clamp(0.0, 1.0); } best.0 = len(best.1);
    (best.0 - (p.rot.w + (p.round - p.rot.w) * best.1)) * sq.min(1.0)
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 { if k <= 0.0 { return a.min(b); } let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
/// distance to the nearest solid (negative inside), and its material
pub fn map(plan: &[Prim], solid: bool, w: Vec3) -> (f32, u32) {
    let mut d = if solid { -50.0 } else { 50.0 }; let mut m = 0; for p in plan { if w.cmplt(p.lo - 3.0).any() || w.cmpgt(p.hi + 3.0).any() { continue; } let e = prim(p, w);
        match p.op { 0 => { let n = smin(d, e, p.blend); if e < d { m = p.mat; } d = n; } 1 => { let n = -smin(-d, e, p.blend); if -e > d { m = p.mat; } d = n; } 3 => { d = d.max(e); } _ => { if e < 0.0 { m = p.mat; } } } } (d, m)
}
