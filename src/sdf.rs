//! The same solids on the processor: for maps, tests and placing things on surfaces. Mirrors shaders/prim.wgsl.
use crate::plan::*;
fn len2(a: f32, b: f32) -> f32 { (a * a + b * b).sqrt() }
fn bx(p: Vec3, h: Vec3, r: f32) -> f32 { let q = p.abs() - (h - r); q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r }
fn h1(s: u32, i: u32) -> f32 { (hash(&[s, i]) >> 8) as f32 / 16777216.0 }
/// the shader's noise, bit for bit
pub fn gn(p: Vec3) -> f32 {
    let i = p.floor(); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let (mx, my, mz) = (0x27d4eb2du32, 0x165667b1u32, 0x9e3779b1u32); let a = [k(i.x, mx), k(i.y, my), k(i.z, mz)]; let b = [a[0].wrapping_add(mx), a[1].wrapping_add(my), a[2].wrapping_add(mz)];
    let c = |x: usize, y: usize, z: usize| { let mut h = [a[0], b[0]][x] ^ [a[1], b[1]][y] ^ [a[2], b[2]][z]; h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d); h ^= h >> 13; (vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) * (2.0 / 1023.0) - 1.0).dot(f - vec3(x as f32, y as f32, z as f32)) };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let x = |y: usize, z: usize| l(c(0, y, z), c(1, y, z), u.x); 1.35 * l(l(x(0, 0), x(1, 0), u.y), l(x(0, 1), x(1, 1), u.y), u.z)
}
fn hash3(a: u32, b: u32) -> Vec3 { let mut v = [a, b, 77].map(|x: u32| x.wrapping_mul(1664525).wrapping_add(1013904223)); let mut turn = |v: &mut [u32; 3]| { v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2])); v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0])); v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1])); }; turn(&mut v); v = v.map(|x| x ^ (x >> 16)); turn(&mut v); vec3((v[0] >> 8) as f32, (v[1] >> 8) as f32, (v[2] >> 8) as f32) / 16777216.0 }
/// a bed seen from the one beside it: see shaders/prim.wgsl
fn bed_next(d: f32, h: f32, f: f32) -> f32 { if d < 0.0 { d.max(-h.hypot((-f).max(0.0))) } else { d.min(h.max(f)) } }
/// a block that broke out of a bed: see shaders/prim.wgsl
fn whole(p: &Prim, l: Vec3) -> (f32, f32, f32, f32) { let s = p.size; let e0 = l.abs() - s; let (mut a, mut b, c) = (e0.x.max(e0.z), e0.x.min(e0.z), e0.y);
    for i in 0..p.par.x as u32 { let q = hash3(p.seed, i); let t = q.x * 6.2831853; let z = q.y * 2.0 - 1.0; let r = (1.0 - z * z).sqrt(); let nn = vec3(r * t.cos(), z, r * t.sin()); let e = nn.dot(l) - nn.abs().dot(s) * (0.42 + 0.3 * q.z); if e > a { b = a; a = e; } else if e > b { b = e; } } (a, b, c, a.max(c)) }
fn broken(p: &Prim, l: Vec3) -> f32 {
    let s = p.size; let k = p.par.z; let h = |i: u32| hash3(p.seed, i); let (a, b, c, whole) = whole(p, l); if whole > if p.op == 1 { 0.30 } else { 0.07 } || whole < -3.0 * k { return whole - p.round; }
    let o = h(91) * 60.0 + vec3(p.pos.x, p.pos.z, p.pos.y) * 0.37; let f = 0.16 / k; let flat = vec3(l.x, 0.0, l.z);
    let n1 = gn(flat * f * 1.5 + o); let n2 = gn(l * f * 3.1 + vec3(o.z, o.x, o.y)); let n3 = gn(l * f + vec3(o.y, o.z, o.x)); let n4 = n2.abs() * 1.1;
    let dice = h(92); let m = 2.0 + (dice.x * 4.99).floor(); let th = 2.0 * s.y / m; let mut j = ((l.y + s.y) / th).floor().clamp(0.0, m - 1.0); let face = |q: Vec3| { let w = q.y * 6.2831853; a + k * (0.55 * q.z + 0.9 * (n1 * w.cos() + n2 * w.sin()).abs()) };
    let edge = |i: f32| if i < 0.5 { -1e3 } else if i > m - 0.5 { 1e3 } else { (i + 0.6 * (h(100 + i as u32).x - 0.5)) * th - s.y }; let (mut lo, mut hi) = (edge(j), edge(j + 1.0)); if l.y < lo { j -= 1.0; hi = lo; lo = edge(j); } else if l.y > hi { j += 1.0; lo = hi; hi = edge(j + 1.0); }
    let g = j as u32; let mut side = face(h(100 + g)); if hi - l.y < side.abs() { side = bed_next(side, hi - l.y, face(h(101 + g))); } if l.y - lo < side.abs() { side = bed_next(side, l.y - lo, face(h(99 + g))); }
    let mut d = (c + k * (0.10 + 0.22 * n1 + 0.14 * n2)).max(side);
    d = d.max(0.5 * (a + c) + k * (0.06 + 1.30 * (n3 + 0.02).max(0.0) + 0.55 * n4));
    d = d.max(0.5 * (a + b) + k * (0.10 + 1.50 * (0.02 - n3).max(0.0) + 0.45 * n4));
    d = d.max((a + b + c) / 3.0 + k * (0.15 + 2.4 * (n1 + n3).max(0.0) + 0.4 * n4));
    if p.op != 1 && dice.y < 0.45 && k > 0.03 { let t = dice.z * 6.2831853; let u = l.x * t.cos() + l.z * t.sin() - ((dice.z * 57.0).fract() - 0.5) * s.x.min(s.z) + 0.06 * n1 + 0.03 * n2 + 0.10 * l.y; d = d.max((0.05 + 0.10 * n1) * k - u.abs() * 0.9); }
    d - p.round
}
/// the ragged rim of a hollow's ground: prim.wgsl says it in words
thread_local! { static RIM: std::cell::Cell<(Vec3, f32)> = const { std::cell::Cell::new((Vec3::MAX, 0.0)) }; }
fn rim(w: Vec3) -> f32 { let c = RIM.get(); if c.0 == w { return c.1; } let v = rim1(w); RIM.set((w, v)); v }
fn rim1(w: Vec3) -> f32 { let a = gn(w * 0.95); let b = gn(w * vec3(2.9, 1.1, 2.9) + 7.0); let j = (w.y / 0.23 + 1.6 * gn(vec3(w.x, 0.0, w.z) * 0.45 + 3.0)).floor(); (2.0 * a + 0.8 * b - 0.8 + 0.75 * (h1(j as i32 as u32, 77) - 0.5)).clamp(-1.6, 0.5) }
fn ledge(p: &Prim, w: Vec3, under: f32, dr0: f32) -> f32 {
    let k = p.par.z; let dr = dr0 + 0.35 * (under - 0.35).max(0.0); if dr < -0.7 || under < -0.6 { return dr; } if dr > 2.4 * k + 0.4 { return dr - 2.4 * k; }
    dr - k * rim(w)
}
pub fn prim(p: &Prim, w: Vec3) -> f32 {
    if p.kind == 9 { return bezier(p, w); }
    let q = Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w); let l = q.conjugate() * (w - p.pos); let s = p.size;
    match p.kind {
        0 => bx(l, s, p.round),
        1 => { let k0 = (l / s).length(); let k1 = (l / (s * s)).length(); if k1 < 1e-6 { -s.min_element() } else { k0 * (k0 - 1.0) / k1 } }
        2 => { let t = ((l.y + s.y) / (2.0 * s.y).max(1e-5)).clamp(0.0, 1.0); vec3(l.x, l.y + s.y - t * 2.0 * s.y, l.z).length() - (s.x + (p.par.x - s.x) * t) }
        3 => { let r = len2(l.x, l.z); let dr = if p.par.x > 0.0 { let m = (s.x + p.par.x) * 0.5; (r - m).abs() - (s.x - p.par.x) * 0.5 } else { r - s.x }; let dr = if p.par.z > 0.0 { ledge(p, w, s.y - l.y, dr) } else { dr }; let (a, b) = (dr + p.round, l.y.abs() - s.y + p.round); a.max(b).min(0.0) + len2(a.max(0.0), b.max(0.0)) - p.round }
        4 => { let t = ((l.y + s.y) / (2.0 * s.y)).clamp(0.0, 1.0); let r = p.par.x + (p.par.y - p.par.x) * t; let sl = (p.par.x - p.par.y) / (2.0 * s.y); let (a, b) = ((len2(l.x, l.z) - r) / (1.0 + sl * sl).sqrt() + p.round, l.y.abs() - s.y + p.round); a.max(b).min(0.0) + len2(a.max(0.0), b.max(0.0)) - p.round }
        5 => { let mut a = l.z.atan2(l.x).abs(); if a > p.par.z { a = p.par.z; let c = vec3(p.par.x * a.cos(), 0.0, p.par.x * a.sin()); return (vec3(l.x, l.y, l.z.abs()) - c).length() - p.par.y; } len2(len2(l.x, l.z) - p.par.x, l.y) - p.par.y }
        6 => { let (sp, ri) = (p.par.x, p.par.y); let e = if l.y > sp { let k0 = len2(l.x / s.x, (l.y - sp) / ri); let k1 = len2(l.x / (s.x * s.x), (l.y - sp) / (ri * ri)); if k1 < 1e-6 { -s.x.min(ri) } else { k0 * (k0 - 1.0) / k1 } } else { (l.x.abs() - s.x).max(-l.y) }; let z = l.z.abs() - s.z; if e > 0.0 && z > 0.0 { len2(e, z) } else { e.max(z) } }
        7 if p.par.z > 0.0 => broken(p, l),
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
    if p.par.z > 0.0 { let r = p.rot.w + (p.round - p.rot.w) * best.1; let k = 2.4 * p.par.z; if best.0 > r + k + 0.4 { return (best.0 - r - k) * sq.min(1.0); } let e = ka + (kb + kc * best.1) * best.1; let q = len2(e.x, e.z); let h = kb + kc * (2.0 * best.1); /* only round its two ends: along the way its sides lie in the walls */ let g = (e.dot(h).abs() / (h.length().max(1e-5) * r) / 0.45 - 0.33).clamp(0.0, 1.0); if g > 0.0 && q > 0.55 * r && best.0 > r - 0.7 { let u = ((q / r - 0.55) / 0.40).clamp(0.0, 1.0); let f = r / (r + p.par.z * rim(w) * g * u * u * (3.0 - 2.0 * u)).max(r * 0.6); best.0 = vec3(e.x * f, e.y, e.z * f).length(); } }
    (best.0 - (p.rot.w + (p.round - p.rot.w) * best.1)) * sq.min(1.0)
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 { if k <= 0.0 { return a.min(b); } let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
/// distance to the nearest solid (negative inside), and its material
pub fn map(plan: &[Prim], solid: bool, w: Vec3) -> (f32, u32) {
    let mut d = if solid { -50.0 } else { 50.0 }; let mut m = 0; let mut grown = false; for p in plan { if w.cmplt(p.lo - 3.0).any() || w.cmpgt(p.hi + 3.0).any() { continue; } let e = prim(p, w);
        match p.op { 0 => { /* beside a grown body no wide fillet (field.wgsl) */ let n = smin(d, e, if grown { p.blend.min(0.012) } else { p.blend }); if e < d { m = p.mat; grown = p.kind == Kind::Cast as u32; } d = n; } 1 => { let n = -smin(-d, e, p.blend); if -e > d { m = p.mat; grown = false; } d = n; } 3 => { d = d.max(e); } _ => { if e < 0.0 { m = p.mat; grown = false; } } } } (d, m)
}
