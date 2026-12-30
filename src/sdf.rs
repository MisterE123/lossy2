//! The same solids on the processor: for maps, tests and placing things on surfaces. Mirrors shaders/prim.wgsl.
use crate::plan::*;
fn len2(a: f32, b: f32) -> f32 { (a * a + b * b).sqrt() }
fn bx(p: Vec3, h: Vec3, r: f32) -> f32 { let q = p.abs() - (h - r); q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r }
fn h1(s: u32, i: u32) -> f32 { (hash(&[s, i]) >> 8) as f32 / 16777216.0 }
/// the shader's noise, bit for bit
pub fn gn(p: Vec3) -> f32 {
    let i = p.floor(); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let (mx, my, mz) = (0x27d4eb2du32, 0x165667b1u32, 0x9e3779b1u32); let a = [k(i.x, mx), k(i.y, my), k(i.z, mz)]; let b = [a[0].wrapping_add(mx), a[1].wrapping_add(my), a[2].wrapping_add(mz)];
    // Four corners of a face together. Keep the dot products and the three interpolations in shader order.
    let face = |z: usize| {
        let h = [a[0] ^ a[1], b[0] ^ a[1], a[0] ^ b[1], b[0] ^ b[1]].map(|xy| {
            let h = xy ^ [a[2], b[2]][z];
            let h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
            h ^ (h >> 13)
        });
        let g = |shift: u32| Vec4::from_array(h.map(|v| ((v >> shift) & 1023) as f32)) * (2.0 / 1023.0) - 1.0;
        g(0) * vec4(f.x, f.x - 1.0, f.x, f.x - 1.0)
            + g(10) * vec4(f.y, f.y, f.y - 1.0, f.y - 1.0)
            + g(20) * (f.z - z as f32)
    };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let xy = |v: Vec4| l(l(v.x, v.y, u.x), l(v.z, v.w, u.x), u.y);
    1.35 * l(xy(face(0)), xy(face(1)), u.z)
}
fn pcg3(v: [u32; 3]) -> [u32; 3] { let mut v = v.map(|x: u32| x.wrapping_mul(1664525).wrapping_add(1013904223)); let turn = |v: &mut [u32; 3]| { v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2])); v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0])); v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1])); }; turn(&mut v); v = v.map(|x| x ^ (x >> 16)); turn(&mut v); v }
fn hash3(a: u32, b: u32) -> Vec3 { let v = pcg3([a, b, 77]); vec3((v[0] >> 8) as f32, (v[1] >> 8) as f32, (v[2] >> 8) as f32) / 16777216.0 }
/// a bed seen from the one beside it: see shaders/prim.wgsl
fn bed_next(d: f32, h: f32, f: f32) -> f32 { if d < 0.0 { d.max(-h.hypot((-f).max(0.0))) } else { d.min(h.max(f)) } }
/// Planes cut from a block. Both the unprepared distance and the cave's spatial index use these.
pub fn cuts(p: &Prim) -> impl Iterator<Item = (Vec3, f32)> + '_ {
    (0..p.par.x as u32).map(move |i| {
        if p.par.y < 0.0 && p.par.z > 0.0 && (-p.par.y as u32 & 7) == 4 {
            // Unit normals of a pentagon and a hexagon. Unequal offsets
            // from the seed give the cooling prism its individual sides.
            const FACES: [(f32,f32); 11] = [
                (1.,0.), (0.309017,0.951057), (-0.809017,0.587785),
                (-0.809017,-0.587785), (0.309017,-0.951057),
                (1.,0.), (0.5,0.8660254), (-0.5,0.8660254), (-1.,0.),
                (-0.5,-0.8660254), (0.5,-0.8660254)];
            let (x,z) = FACES[i as usize + if p.par.x == 6.0 { 5 } else { 0 }];
            let offset = ((p.seed >> (5 * i)) & 31) as f32;
            return (vec3(x, 0.0, z), p.size.x * (0.74 + 0.0032 * offset));
        }
        let q = if p.par.z > 0.0 { hash3(p.seed, i) }
            else { vec3(h1(p.seed, i * 3), h1(p.seed, i * 3 + 1), h1(p.seed, i * 3 + 2)) };
        if p.par.y < 0.0 && p.par.z > 0.0 {
            if p.par.x >= 3.0 {
                // Work in joint coordinates. The back two traces survive.
                // An oblique end, a flake peeling off the upper bed, then
                // one to three side and corner spalls. Distances in metres.
                let x = if p.seed & 2 == 0 { 1.0 } else { -1.0 };
                let z = if p.seed & 4 == 0 { 1.0 } else { -1.0 };
                let (u, h) = match i {
                    0 => (vec3(x * (0.34 + q.x), 0.14 + 0.59*q.y, z), 0.37 + 0.58*q.z),
                    1 => (vec3(-x*(0.18 + 0.73*q.x), 1.0, z*(q.y - 0.50)), 0.14 + 0.77*q.z),
                    2 => (vec3(x, 0.25 + 0.75*q.x, -z*(0.28 + q.y)), 0.62 + 0.64*q.z),
                    3 => (vec3(-x*(0.34 + q.x), 0.53*q.y, -z), 1.02 + 0.46*q.z),
                    _ => (vec3(x*(q.x - 0.5), 1.0, -z*(0.55 + q.y)), 0.78 + 0.72*q.z),
                };
                // A massive sheet keeps a broad bearing in its middle.
                let h = if p.size.z > 0.46 && p.size.x > 0.24 {
                    f32::max(h, u.y + 0.48*(u.x.abs()+u.z.abs()))
                } else { h };
                let v = u / p.size;
                let n = vec3(v.x + 0.25785004*v.z, v.y, 0.96618495*v.z);
                let inv = n.length_recip();
                return (n * inv, h * inv);
            }
            // Tear across a corner, leaving the opposite joint traces.
            let sign = if p.seed & 2 == 0 { 1.0 } else { -1.0 };
            let n = vec3(sign * (0.20 + q.x), 0.84 * q.y - 0.42,
                if (p.seed ^ i) & 1 == 0 { 0.78 } else { -0.78 }).normalize();
            return (n, n.abs().dot(p.size) * (0.46 + 0.24 * q.z));
        }
        let t = q.x * 6.2831853; let z = q.y * 2.0 - 1.0; let r = (1.0 - z * z).sqrt();
        let n = vec3(r * t.cos(), z, r * t.sin());
        (n, n.abs().dot(p.size) * (0.42 + 0.3 * q.z))
    })
}
pub fn block(p: &Prim, l: Vec3, planes: impl Iterator<Item = (Vec3, f32)>) -> f32 {
    if p.par.z > 0.0 { return broken(p, l, planes); }
    let mut d = bx(l, p.size, 0.0);
    for (n, h) in planes { d = d.max(n.dot(l) - h); }
    d - p.round
}
/// a block that broke out of a bed: see shaders/prim.wgsl
fn whole(p: &Prim, l: Vec3, planes: impl Iterator<Item = (Vec3, f32)>) -> (f32, f32, f32, f32) { let s = p.size; let mut e0 = l.abs() - s;
    if p.par.y < 0.0 {
        // Second joint normal in the frame whose +z runs along J1.
        e0.z = (0.25785004 * l.x + 0.96618495 * l.z).abs() - s.z;
        if (-p.par.y as u32 & 7) == 4 { e0.x = -1e3; e0.z = -1e3; }
    }
    let (mut a, mut b, c) = (e0.x.max(e0.z), e0.x.min(e0.z), e0.y);
    for (n, h) in planes { let e = n.dot(l) - h; if e > a { b = a; a = e; } else if e > b { b = e; } } (a, b, c, a.max(c)) }
fn broken(p: &Prim, l: Vec3, planes: impl Iterator<Item = (Vec3, f32)>) -> f32 {
    let s = p.size; let k = p.par.z; let h = |i: u32| hash3(p.seed, i); let (a, b, c, whole) = whole(p, l, planes); if whole > if p.op == 1 { 0.30 } else { 0.07 } || whole < -3.0 * k { return whole - p.round; }
    if p.par.y < 0.0 && p.par.x >= 3.0 && p.op == 0 {
        let joint = (l.x.abs() - s.x).max((0.25785004*l.x + 0.96618495*l.z).abs() - s.z);
        let fresh = ((a - joint) / k).clamp(0.0, 1.0);
        let u = l / s;
        let dice = h(92);
        let g = gn(l * (0.42 / k) + dice * 53.0);
        // A shell scooped out at the impact, with a torn lip. A bedding
        // face carries much less relief. The old joint has lost its arris.
        let shell = (1.0 - (u.y - dice.x).powi(2) - (u.z + 0.5 - dice.z).powi(2)).max(0.0);
        let side = a + k * (0.06 + 0.09*g + fresh*(0.84*shell + 0.52*g.abs()));
        let rim = if p.par.x.fract()>0.0 { (1.0-(u.z+0.55-dice.y+0.33*u.x).abs()*1.65+0.42*g).max(0.0) } else { 0.0 };
        let curve = if -p.par.y as u32 & 7 == 3 { 0.38*s.y*(u.z*u.z-0.32) } else { 0.0 };
        let bed = c + k * (0.04 + 0.09*g) + curve*u.y;
        let wear = p.round * (1.55 - 0.97*fresh) + k*(0.26 + 0.42*g.abs());
        let mut dist = side.max(bed).max(0.5*(side + bed) + wear + k*rim*0.92)
            .max(0.5*(side + b) + wear + k * (0.15 + 0.45*g));
        let code = -p.par.y as u32;
        if code & 7 == 1 {
            dist = dist.max((u.length_squared() - 1.37) * 0.37 * s.min_element() + k*0.36*g);
        }
        if code & 7 == 0 && k > 0.008 && dice.y < ((code >> 9) & 15) as f32 / 15.0 {
            let leaf = 0.001 * (code >> 13) as f32;
            let count = (2.0*s.y / leaf).round();
            if count > 1.0 {
                let seam = (1.0 + (dice.z*(count-1.0)).floor()) * (2.0*s.y/count) - s.y;
                dist = dist.max(p.round + 0.14*k - (l.y - seam + 0.085*k*g).abs());
            }
        }
        // A transverse fracture leaves a matching pair on the same bed.
        if code & 7 == 0 && s.z > 0.21 && p.seed & 24 == 8 {
            let fault = l.z + (dice.z - 0.5)*s.z + (dice.x - 0.5)*l.x + 0.18*l.y + 0.31*k*g;
            dist = dist.max(p.round + (0.055*s.z).min(0.028) - fault.abs());
        }
        return dist - p.round;
    }
    let o = h(91) * 60.0 + vec3(p.pos.x, p.pos.z, p.pos.y) * 0.37; let f = 0.16 / k; let flat = vec3(l.x, 0.0, l.z);
    let n1 = gn(flat * f * 1.5 + o); let n2 = gn(l * f * 3.1 + vec3(o.z, o.x, o.y)); let n3 = gn(l * f + vec3(o.y, o.z, o.x)); let n4 = n2.abs() * 1.1;
    let dice = h(92); let code = (-p.par.y) as u32;
    let mode = code & 7;
    let m = if code == 0 { 2.0 + (dice.x * 4.99).floor() }
        else if mode == 0 { (2.0 * s.y / (0.001 * (code >> 13) as f32)).round().clamp(1.0, 16.0) }
        else { 1.0 }; let th = 2.0 * s.y / m; let mut j = ((l.y + s.y) / th).floor().clamp(0.0, m - 1.0); let face = |q: Vec3| { let w = q.y * 6.2831853; a + k * (0.55 * q.z + 0.9 * (n1 * w.cos() + n2 * w.sin()).abs()) };
    let edge = |i: f32| if i < 0.5 { -1e3 } else if i > m - 0.5 { 1e3 } else { (i + if code == 0 { 0.6 * (h(100 + i as u32).x - 0.5) } else { 0.0 }) * th - s.y }; let (mut lo, mut hi) = (edge(j), edge(j + 1.0)); if l.y < lo { j -= 1.0; hi = lo; lo = edge(j); } else if l.y > hi { j += 1.0; lo = hi; hi = edge(j + 1.0); }
    let g = j as u32; let mut side = face(h(100 + g)); if hi - l.y < side.abs() { side = bed_next(side, hi - l.y, face(h(101 + g))); } if l.y - lo < side.abs() { side = bed_next(side, l.y - lo, face(h(99 + g))); }
    let mut d = (c + k * (0.10 + 0.22 * n1 + 0.14 * n2)).max(side);
    d = d.max(0.5 * (a + c) + k * (0.06 + 1.30 * (n3 + 0.02).max(0.0) + 0.55 * n4));
    d = d.max(0.5 * (a + b) + k * (0.10 + 1.50 * (0.02 - n3).max(0.0) + 0.45 * n4));
    d = d.max((a + b + c) / 3.0 + k * (0.15 + 2.4 * (n1 + n3).max(0.0) + 0.4 * n4));
    // The impact opens a parting. Keep the fracture inside the rim,
    // and never put a sheet of solid back inside the carved roof.
    if p.op != 1 && m > 1.0 && dice.y < ((code >> 9) & 15) as f32 / 15.0 && k > 0.008 {
        let seam = (1.0 + (dice.z * (m - 1.0)).floor()) * th - s.y;
        d = d.max(p.round + 0.08 * k - (l.y - seam + 0.12 * k * n1).abs());
    }
    if code != 0 {
        let wear = p.round.min(0.32 * s.min_element());
        let rim = (a - c).abs().min((a - b).abs().max(c - a));
        d += (wear * 2.0 - rim).max(0.0) * 0.43;
        if mode == 1 {
            // Dissolution attacks a projecting end from several sides.
            // A thin splinter keeps its cleavage, a thick lump loses it.
            let uv = l / s;
            let curve = (uv.length_squared() - 1.42) * 0.39 * s.min_element();
            d = d.max(curve + k * (0.5 * n2 + 0.85 * n1));
        }
        if mode == 2 {
            let shell = ((l.x.abs() - s.x) / k + 0.6).powi(2) + ((l.z.abs() - s.z) / k + 0.8).powi(2);
            d = d.max(c + k * (1.2 - shell).max(0.0));
            d = d.max((a + b + c) * 0.33333334 + k * (1.65 + 0.9 * n1));
        }
    }
    d - p.round
}
/// the ragged rim of a hollow's ground: prim.wgsl says it in words
thread_local! { static RIM: std::cell::Cell<(Vec3, [f32; 4])> = const { std::cell::Cell::new((Vec3::MAX, [0.0; 4])) }; }
thread_local! { static LUM: std::cell::Cell<(Vec3, f32)> = const { std::cell::Cell::new((Vec3::MAX, 0.0)) }; }
/// loose stone, and a pile of it (shaders/prim.wgsl)
/// a sheet that came off a roof of ice, as in shaders/prim.wgsl
fn melted(p: &Prim, l0: Vec3) -> f32 {
    let s = p.size; let k = -p.par.z; let t = h1(p.seed, 91) * 6.2831853; let u = ((l0.x * t.cos() + l0.z * t.sin()) / s.x.max(s.z)).clamp(-1.3, 1.3); let l = vec3(l0.x, l0.y + p.par.w * (u * u - 0.35), l0.z); let e = l.abs() - s; let sm = |a: f32, b: f32| { let g = (k - (a - b).abs()).max(0.0); a.max(b) + g * g * 0.25 / k }; let mut d = sm(sm(e.x, e.y), e.z);
    for i in 0..p.par.x as u32 { let a = h1(p.seed, i * 3) * 6.2831853; let z = h1(p.seed, i * 3 + 1) * 2.0 - 1.0; let r = (1.0 - z * z).sqrt(); let nn = vec3(r * a.cos(), z, r * a.sin()); d = sm(d, nn.dot(l) - nn.abs().dot(s) * (0.42 + 0.3 * h1(p.seed, i * 3 + 2))); }
    if d > 1.5 * k + 0.1 { return (d - 0.5 * k) * 0.85; } let o = Vec3::splat((p.seed & 255) as f32) * 0.37; let w = 0.42 / k.max(0.20 * s.x.max(s.z)); (d + k * (0.36 * gn(l * w + o) + 0.16 * gn(l * w * 2.3 + o + 7.0))) * 0.85
}
fn lump(w: Vec3) -> f32 { let c = LUM.get(); if c.0 == w { return c.1; } let v = (1.1 * gn(w * 0.40 + 17.0) + 0.75 * gn(w * vec3(0.95, 0.6, 0.95) + 3.0) + 0.40 * gn(w * 2.3 + 31.0)).clamp(-1.4, 1.4); LUM.set((w, v)); v }
/// A column asks at several heights, and adjacent columns share the same four stones.
/// Cache only the height of the pile. Compare all inputs by their bits, including the local coordinates.
fn pile_h(p: &Prim, x: f32, z: f32) -> f32 {
    use std::cell::Cell;
    type Entry = Option<([u32; 9], f32)>;
    thread_local! { static HEIGHTS: [Cell<Entry>; 256] = const { [const { Cell::new(None) }; 256] }; }
    let key = [x, z, p.pos.x, p.pos.z, p.size.x, p.size.y, p.size.z, p.par.x, p.round].map(f32::to_bits);
    let h = (key[0] ^ key[1].rotate_left(13) ^ key[2].rotate_left(7) ^ key[3]).wrapping_mul(0x9e3779b9);
    HEIGHTS.with(|cells| {
        let slot = &cells[(h >> 24) as usize];
        if let Some((k, v)) = slot.get() { if key == k { return v; } }
        let v = pile_height(p, x, z);
        slot.set(Some((key, v)));
        v
    })
}
fn pile_height(p: &Prim, x: f32, z: f32) -> f32 { let s = p.size; let m = s.x.min(s.z); let (ux, uy) = (x / m, z / m); let fr = |v: f32| (v * 0.173 - (v * 0.173).floor()) * 6.2831853; let (fx, fy) = (fr(p.pos.x), fr(p.pos.z)); let a = (ux * 2.6 + 1.1 * (uy * 2.1 + fy).sin() + fx).sin(); let b = (uy * 3.7 + 1.3 * (ux * 1.7 + fx).sin() + 1.3 * fy).sin();
    let v = 1.75 * (1.0 - len2(x / s.x, z / s.z) * (1.0 + 0.19 * a + 0.13 * b)); let c = 0.86 - 0.24 * (ux * 4.3 - uy * 2.9 + 2.0 * fx).sin(); let g = (0.5 - (v - c).abs()).max(0.0); let mut h = v.min(c) - 0.5 * g * g; if h < 0.0 { h *= 2.0; } 1.15 * (1.0 - 0.28 * p.round.fract()) * (s.y - p.par.x) * h }
fn pile_flat(p: &Prim) -> f32 { let e = 2.6 * (p.size.y - p.par.x) / p.size.x.min(p.size.z); 1.0 / (1.0 + e * e).sqrt() }
/// what was washed into a pile (pileSilt in prim.wgsl)
fn pile_silt(p: &Prim, x: f32, z: f32, h: f32, v: f32) -> (f32, f32) { let hi = p.size.y - p.par.x; let rel = (h / hi).clamp(0.0, 1.0); let t = p.pos.x * 0.37 + p.pos.z * 0.23; let lee = x / p.size.x * t.cos() + z / p.size.z * t.sin(); let u = ((1.35 * p.round - 0.15 - 0.75 * rel * rel + 0.30 * lee - 0.52 * v) / 0.55).clamp(0.0, 1.0); (u * u * (3.0 - 2.0 * u), (0.24 * f32::from_bits(p.seed)).min(0.40 * hi)) }
// Upper bound on pile_height. The two sines in the radial term can take
// at most .19 and .13 off 1; the cap and the smoothing only lower it.
fn pile_top(p: &Prim, r: f32) -> f32 {
    let mut h = (1.75 * (1.0 - r * 0.67)).min(1.11);
    if h < 0.0 { h *= 2.0; }
    1.15 * (1.0 - 0.28 * p.round.fract()) * (p.size.y - p.par.x) * h
}
// For an unshaped addition the caller only needs the exact distance if
// it can win or blend. A bound outside the blend gives the same minimum.
pub fn pile(p: &Prim, w: Vec3, d: f32) -> f32 {
    let l = Quat::from_vec4(p.rot).conjugate() * (w - p.pos);
    let s = p.size;
    let y = l.y - p.par.x;
    let r = len2(l.x / s.x, l.z / s.z);
    let flat = pile_flat(p);
    let top = pile_top(p, r);
    if p.par.z < -9.0 {
        let g = -p.par.z - 10.0;
        let low = (y - top) * flat;
        if low > 0.85 * g + 0.4 && low - 0.85 * g - d > p.blend { return f32::INFINITY; }
        return stack_d(p, l);
    }
    let hi = s.y - p.par.x;
    let k = -p.par.z;
    let m = s.x.min(s.z);
    let edge = heap_edge(p, l.y, r);
    if edge > 0.8 { return edge; }
    // Silt adds at most my, then a smooth maximum with lvl.
    let upper = if p.round <= 0.0 { top } else {
        let lvl = -0.05 - 0.6 * (r - 1.0).max(0.0) * m;
        let b = 0.32 * p.round * hi;
        (top + 0.40 * hi).max(lvl) + b * b * 0.25 / b.max(0.01)
    };
    if (y - upper) * flat + k * -1.4 - d > p.blend { return f32::INFINITY; }
    edge.max(heap_close(p, w, l))
}
// Both the placement shortcut and the full field must reach zero at
// the boundary, even when the height map extends past it.
fn heap_edge(p: &Prim, y: f32, r: f32) -> f32 {
    let (radius, top) = p.heap_limits();
    (y - top).max(r * p.size.x.min(p.size.z) - radius)
}
fn heap_d(p: &Prim, w: Vec3, l: Vec3) -> f32 {
    let edge = heap_edge(p, l.y, len2(l.x / p.size.x, l.z / p.size.z));
    if edge > 0.8 { return edge; }
    edge.max(heap_close(p, w, l))
}
// Broken tops protruding from the fine fraction. Four staggered
// neighbours suffice: a clipped cap goes below the fines before the
// next centre could reach it. Evaluate once per heap, not per stone.
fn scree(p: &Prim, l: Vec3, v: f32) -> f32 {
    let pitch = (0.235 * f32::from_bits(p.seed)).clamp(0.105, 0.30);
    let x = (l.x + 0.37*l.z) / pitch + 1.08*v;
    let z = (l.z - 0.21*l.x) / pitch - 0.75*v;
    let grit = gn(vec3(x*1.65, z*1.65, 1.7));
    let (i, j) = (x.floor(), z.floor());
    let mut best = -0.054 + 0.052*grit;
    for k in 0..4 {
        let (a,b) = (i + (k & 1) as f32, j + (k >> 1) as f32);
        let h = hash3(a as i32 as u32, b as i32 as u32);
        let off = (h * vec3(17.0,23.0,37.0)).fract() - 0.5;
        let dx = x - a + 0.62*off.x + 0.14*grit;
        let dz = z - b + 0.62*off.y - 0.09*grit;
        let axis = vec3(h.x-0.49999,0.0,h.z-0.49999).normalize();
        let u = dx*axis.x + dz*axis.z;
        let t = dz*axis.x - dx*axis.z;
        let r = 0.21 + 0.345*h.y;
        let rim = len2(dx,dz).max(1.37*(t+off.z*u).abs()).max(0.85*(u-0.4*t).abs());
        let cap = r*(0.18 + 0.44*h.z) + 0.61*(off.x*u + off.y*t) + 0.026*grit;
        let flank = (0.95*(r-rim)).min(0.37*r - 0.55*(u+0.72*t));
        best = best.max(cap.min(flank));
    }
    (0.78*v - (best-0.019)*pitch*0.81*pile_flat(p) / (-p.par.z).max(0.05)).clamp(-1.4,1.4)
}
fn heap_close(raw: &Prim, w: Vec3, l: Vec3) -> f32 {
    let mut p = *raw;
    let settled = p.round >= 2.0;
    if settled { p.round -= 2.0; }
    let p = &p;
    let s = p.size; let k = -p.par.z; let y = l.y - p.par.x; let v = lump(w); let mut h = pile_h(p, l.x, l.z);
    let relief = if settled { scree(p, l, v) } else { v };
    if p.round <= 0.0 { return ((y - h) * pile_flat(p) + k * relief).max(-l.y - (s.y - p.par.x).min(0.6)); }
    let hi = s.y - p.par.x; let (mx, my) = pile_silt(p, l.x, l.z, h, v); let rel = (h / hi).clamp(0.0, 1.0); let ss = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }; let m = s.x.min(s.z); let g = (1.0 - ((4.0 * l.x / m + 1.7 * v + p.pos.z).sin() + (4.6 * l.z / m - 1.3 * v + p.pos.x).sin()).abs() * 0.9).max(0.0); let scar = 1.0 - ss(0.0, 0.10, rel - 0.60 - 0.16 * v);
    h += mx * (my - 0.07 * hi * scar * ss(0.10, 0.60, rel) - 0.30 * my * g * g);
    let lvl = -0.05 - 0.6 * (len2(l.x / s.x, l.z / s.z) - 1.0).max(0.0) * m; let b = 0.32 * p.round * hi; let e = (b - (h - lvl).abs()).max(0.0); h = h.max(lvl) + e * e * 0.25 / b.max(0.01);
    ((y - h) * pile_flat(p) + k * relief * (1.0 - 0.80 * mx)).max(-l.y - (s.y - p.par.x).min(0.6)) }
#[test]
fn heap_foot_crosses_zero_at_the_old_cutoff() {
    // The height map is still negative on both sides of this rim.
    // A sign change alone would also pass with the old discontinuity.
    let rot = Quat::from_rotation_y(0.73);
    let mut p = Prim::ellipsoid(Vec3::ZERO, rot, vec3(4.0, 4.5, 2.0)).loose(0.1, 4.0);
    p.round = 0.72;
    p = p.fit();
    let radius = 1.6 * 2.0 + (0.8 + 0.32 * p.round * 0.5) / 0.7;
    for axis in [Vec3::X * 2.0, Vec3::Z] {
        for delta in [-0.002, 0.0, 0.002] {
            let w = rot * (axis * (radius + delta));
            assert!(w.cmpge(p.lo).all() && w.cmple(p.hi).all());
            assert!((prim(&p, w) - delta).abs() < 1e-5);
            assert!((pile(&p, w, 1.0) - delta).abs() < 1e-5);
        }
    }
}

fn stack_d(raw: &Prim, l: Vec3) -> f32 {
    let mut p = *raw;
    let settled = p.round >= 2.0;
    if settled { p.round -= 2.0; }
    let p = &p;
    let g = -p.par.z - 10.0; let y = l.y - p.par.x; let base = (y - pile_h(p, l.x, l.z)) * pile_flat(p); if base > 0.85 * g + 0.4 { return base - 0.85 * g; } if base < -0.8 * g { return 0.3 * g; }
    let (cx, cz) = ((l.x / g - 0.5).floor(), (l.z / g - 0.5).floor()); let mut best = (0.20 * g).max(base - 0.85 * g);
    let code = (-p.par.y) as u32;
    let mode = code & 7;
    let ratio = ((code >> 3) & 63) as f32 / 32.0;
    let leaf = (code >> 13) as f32 * 0.0005;
    let split = ((code >> 9) & 15) as f32 / 15.0;
    let wear = 0.012 + 0.105 * p.round.fract() + if mode == 1 { 0.14 } else { 0.0 };
    for i in 0..4u32 { let (cx, cz) = (cx + (i & 1) as f32, cz + (i >> 1) as f32); let id = pcg3([cx as i32 as u32, cz as i32 as u32, p.seed]); let f = |v: u32| (v >> 8) as f32 / 16777216.0; let r = vec3(f(id[0]), f(id[1]), f(id[2])); if r.z > if settled && p.round >= 1.0 { 0.96 } else if mode == 2 { 0.42 } else if mode == 4 { 0.63 } else { 0.86 } { continue; }
        let (ax, az) = ((cx + 0.5 + 0.28 * (r.x - 0.5)) * g, (cz + 0.5 + 0.28 * (r.y - 0.5)) * g); // Even the largest stone cannot come closer than this in the horizontal plane.
        let horizontal = len2(l.x - ax, l.z - az);
        if horizontal - 0.84 * g > best { continue; }
        let r2 = hash3(id[0], id[1]); let r3 = hash3(id[2], id[0]); // Truncated power tail in each of two size bands. Soft rock
        // loses the middle of the distribution to cleavage dust.
        let mut hz = if settled {
            g * (if p.round >= 1.0 { 0.26 } else { 0.18 }) / (1.0 - 0.85*r2.x).sqrt()
        } else { g * 0.185 / (1.0 - 0.83 * r2.x).sqrt() };
        let splinter = mode == 1 && r2.z < 0.68;
        if mode == 1 { hz *= if splinter { 0.52 } else { 1.24 }; }
        hz = hz.min(0.43 * g);
        let hx = if mode == 4 { hz } else { hz * ratio * (0.82 + 0.24 * r2.y) * if splinter { 0.48 } else { 1.0 } };
        let mut h = vec3(hx, 0.0, hz);
        let cap = hz * (0.48 + 0.43 * r2.z);
        let hy = if mode == 1 && !splinter { cap } else if mode == 0 {
            let target = cap * (1.0 - 0.74 * split);
            if target > leaf { (target / leaf).floor() * leaf } else { target }
        } else { cap.min(leaf) };
        let foot = if p.round >= 1.0 { 0.13 * g } else { 0.0 };
        h.y = hy + foot;
        if horizontal > 1.16 * h.length() + best { continue; }
        let hh = pile_h(p, ax, az);
        if hh < -0.12 * g { continue; }
        let lift = if settled { hy * (0.92*r3.x - 0.17) } else { hy * (0.75*r3.x - 0.35) };
        let o = l - vec3(ax, p.par.x + hh + lift - foot, az); if o.length() - h.length() * 1.16 > best { continue; }
        let yaw = -0.75 + (r3.y - 0.5) * if p.round >= 1.0 { 1.7 } else { 0.12 };
        let ta = 0.04 + (if settled { 0.58 } else { 0.32 }) * r3.z * r3.z; if p.round > 0.15 { let mut a = *p; a.round = p.round.fract(); a.seed = if p.round >= 1.0 { g / 0.42 } else { g }.to_bits(); let m = pile_silt(&a, ax, az, hh, 0.6); if 0.70 * m.0 * m.1 - 0.05 > hy * (0.75 * r3.x + 0.65) + 0.5 * h.x * ta + 0.10 * (p.size.y - p.par.x) * m.0 { continue; } } let td = r.x * 40.0; let q1 = Quat::from_xyzw((0.5 * ta).sin() * td.cos(), 0.0, (0.5 * ta).sin() * td.sin(), (0.5 * ta).cos()); let q = Quat::from_xyzw(0.0, (0.5 * yaw).sin(), 0.0, (0.5 * yaw).cos()).conjugate() * (Quat::from_vec4(p.rot) * (q1.conjugate() * o));
        let mut b = *p; b.size = h; b.pos = vec3(r.x, r.y, r3.x) * 50.0; b.seed = id[0]; b.par = vec4(if mode == 4 { 5.0 } else if settled { 3.0 } else { 1.0 } + (id[1] % 2) as f32, p.par.y, (0.15 * h.x).min(0.42 * h.y).clamp(0.004, 0.24), 0.0); b.round = h.min_element() * wear; best = best.min(broken(&b, q, cuts(&b))); }
    best }
fn rim(w: Vec3) -> [f32; 4] { let c = RIM.get(); if c.0 == w { return c.1; } let v = rim1(w); RIM.set((w, v)); v }
fn rim1(w: Vec3) -> [f32; 4] { let a = gn(w * 0.95); let b = gn(w * vec3(2.9, 1.1, 2.9) + 7.0); let t = w.y / 0.23 + 1.6 * gn(vec3(w.x, 0.0, w.z) * 0.45 + 3.0); let j = t.floor() as i32; let o = 2.0 * a + 0.8 * b - 0.8; let v = |j: i32| (o + 0.75 * (h1(j as u32, 77) - 0.5)).clamp(-1.6, 0.5); [v(j), v(j - 1), v(j + 1), t - t.floor()] }
fn ledge(p: &Prim, w: Vec3, under: f32, dr0: f32) -> f32 {
    let k = p.par.z; let dr = dr0 + 0.35 * (under - 0.35).max(0.0); if dr < -0.7 || under < -0.6 { return dr; } if dr > 2.4 * k + 0.4 { return dr - 2.4 * k; }
    let r = rim(w); bed_next(bed_next(dr - k * r[0], 0.21 * r[3], dr - k * r[1]), 0.21 * (1.0 - r[3]), dr - k * r[2])
}
/// a boardwalk, board by board (boardD in shaders/prim.wgsl)
fn board_at(p: &Prim, k: f32, n: f32) -> f32 { if k < 0.5 || k > n - 0.5 { return 0.0; } ((pcg3([k as u32 + 9000, p.pos.x.to_bits(), p.pos.z.to_bits()])[0] >> 8) as f32 / 16777216.0 - 0.5) * 0.46 }
fn board_d(p: &Prim, l: Vec3) -> f32 { let s = p.size; let ss = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }; let hull = bx(l, s + vec3(0.018, 0.012, 0.02), 0.004); if hull > 0.14 { return hull; } let rot = p.par.w; let n = (2.0 * s.z / -p.par.z).round_ties_even().max(1.0); let g = 2.0 * s.z / n; let i0 = ((l.z + s.z) / g).floor().clamp(0.0, n - 1.0); let mut best = 0.30f32;
    for j in -1..=1 { let k = i0 + j as f32; if k < 0.0 || k >= n { continue; } let id = pcg3([k as u32, p.pos.x.to_bits(), p.pos.z.to_bits()]); let f = |v: u32| (v >> 8) as f32 / 16777216.0; let r = vec3(f(id[0]), f(id[1]), f(id[2])); let r2 = hash3(id[0], id[1]); let r3 = hash3(id[2], id[0]);
        if r.z < 0.015 + 0.10 * rot && k as u32 & 1 == 1 && k < n - 1.0 { continue; }
        let e0 = board_at(p, k, n) * g; let e1 = board_at(p, k + 1.0, n) * g; let hz = 0.5 * (g + e1 - e0) * (0.975 - 0.12 * r.x * r.x); let hy = s.y * (0.78 + 0.16 * r.y); let mut ea = (0.012 + 0.075 * rot) * r2.x * r2.x - 0.014 * r3.y; let mut eb = (0.012 + 0.075 * rot) * r2.y * r2.y - 0.014 * r3.z; if r2.z < 0.16 * rot { ea += 0.08 + 0.24 * r3.x; } else if r2.z > 1.0 - 0.16 * rot { eb += 0.08 + 0.24 * r3.x; }
        let h = vec3(s.x - 0.5 * (ea + eb), hy, hz); let mut o = l - vec3(0.5 * (ea - eb), s.y - hy - 0.008 * r3.z, -s.z + (k + 0.5) * g + 0.5 * (e0 + e1) + (r.y - 0.5) * 0.03 * g); o.z -= 0.024 * (r3.x - 0.5) * o.x; o.y -= 0.022 * (r3.y - 0.5) * o.x; let e = (o.z / hz).clamp(-1.2, 1.2); let u = (o.x / h.x).clamp(-1.0, 1.0); o.y += (0.004 + 0.034 * rot * r2.y) * r3.x * (1.0 - u * u) - 0.0065 * (2.0 * r2.x - 0.6) * e * e;
        let mut d = bx(o, h, 0.004); if d < 0.03 && rot > 0.02 { let end = (1.0 - ss(0.0, 0.17, h.x - o.x.abs())) * rot; let side = ss(0.55, 1.0, e.abs()) * rot; let c = (id[0] & 1023) as f32; if end > 0.0 { d += end * (0.009 + 0.017 * gn(vec3(o.x * 21.0 + c, o.y * 30.0, o.z * 42.0))); } if side > 0.0 { d += side * 0.016 * ss(0.10, 0.45, gn(vec3(o.x * 6.0 + c, 3.7, (o.z > 0.0) as i32 as f32 * 9.0))); } }
        best = best.min(d); }
    best }
// One 4 x 4 patch of the deposit. Both skins are stored in centimetres
// (3 cm steps) so the bottom can follow a sloping ledge without sealing
// the passage underneath. See talusD in prim.wgsl.
fn talus_layers(p: &Prim, w: Vec3) -> (f32,f32,f32) {
    let v = w-p.pos;
    let rim = v.x.abs().max(v.z.abs())-p.size.x;
    let a = (v*(1.5/p.size.x)+1.5).clamp(Vec3::ZERO,Vec3::splat(2.99999));
    let i = a.z as usize;
    let shift = 7*a.x as u32;
    let skin = |rows: glam::Vec4| {
        let row = |j:usize| {
            let bits = rows[j].to_bits() >> shift;
            let x = (bits & 127) as f32;
            x+(((bits>>7)&127) as f32-x)*a.x.fract()
        };
        let h = row(i);
        (h+(row(i+1)-h)*a.z.fract()-64.0)*0.03
    };
    let top = v.y-skin(p.rot);
    let bottom = skin(p.par)-v.y;
    (rim,top,bottom)
}

fn talus_rise(w:Vec3)->f32 {
    let chip = |x:f32,z:f32| {
        let x = x + (z.floor()*0.618).rem_euclid(1.0);
        let h = hash3(x.floor() as i32 as u32,z.floor() as i32 as u32);
        let a = x-x.floor()-0.5;
        let b = z-z.floor()-0.5;
        let u = a+0.25*(h.y-0.5)+(h.z-0.5)*b;
        let v = b+0.22*(h.z-0.5)-(h.z-0.5)*a;
        let edge = (0.50-a.abs().max(b.abs())).min(0.18+0.26*h.x-u.abs())
            .min(0.32+0.12*h.y-v.abs()).min(0.44+0.17*h.x-u.abs()-v.abs()*0.69);
        (edge*1.1).min(0.045+0.20*h.x+(h.z-0.5)*u+0.09*v).max(0.0)
    };
    0.39*chip(2.33*w.x+0.61*w.z,2.89*w.z-0.38*w.x)
        + 0.165*chip(4.51*w.x-3.57*w.z,4.31*w.z+3.25*w.x)
}

pub(crate) fn talus_top(p:&Prim, w:Vec3)->f32 {
    w.y-talus_layers(p,w).1+talus_rise(w).min(0.20)
}

fn talus(p:&Prim,w:Vec3)->f32 {
    let (rim,top,bottom)=talus_layers(p,w);
    if top > 0.20 || rim > 0.04 || bottom > 0.0 { return rim.max(0.68*top.max(bottom)); }
    let rise=talus_rise(w);
    rim.max(0.68*(top-rise).max(bottom))
}

pub fn prim(p: &Prim, w: Vec3) -> f32 {
    if p.kind == 12 { return talus(p,w); }
    if p.kind == 9 { return bezier(p, w); }
    let q = Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w); let l = q.conjugate() * (w - p.pos); let s = p.size;
    match p.kind {
        0 if p.par.z < 0.0 => board_d(p, l),
        0 => bx(l, s, p.round),
        1 if p.par.z < -9.0 => stack_d(p, l),
        1 if p.par.z < 0.0 => heap_d(p, w, l),
        1 => {
            let u = l / s;
            let k0 = u.length();
            let k1 = (l / (s * s)).length();
            let d = if k1 < 1e-6 { -s.min_element() } else { k0 * (k0 - 1.0) / k1 };
            if p.mat != 8 || p.par.y > -10.0 { return d; }
            // Flowstone is backed by the old rock. Its outer face dies
            // tangent to it. A young inlet flares out below the crack.
            let inlet = if p.par.y == -10.0 { (0.70 - u.y).clamp(0.0, 1.0) } else { 0.0 };
            let x = u.x * (1.0 + 1.65 * inlet);
            let f = (1.0 - x * x - u.y * u.y).max(0.0);
            let front = f * f * (1.0 - inlet * 0.74);
            d.max((l.z - s.z * front) * 0.78)
        }
        2 => { let t = ((l.y + s.y) / (2.0 * s.y).max(1e-5)).clamp(0.0, 1.0); vec3(l.x, l.y + s.y - t * 2.0 * s.y, l.z).length() - (s.x + (p.par.x - s.x) * t) }
        3 => { let r = len2(l.x, l.z); let dr = if p.par.x > 0.0 { let m = (s.x + p.par.x) * 0.5; (r - m).abs() - (s.x - p.par.x) * 0.5 } else { r - s.x }; let dr = if p.par.z > 0.0 { ledge(p, w, s.y - l.y, dr) } else { dr }; let (a, b) = (dr + p.round, l.y.abs() - s.y + p.round); a.max(b).min(0.0) + len2(a.max(0.0), b.max(0.0)) - p.round }
        4 => { let t = ((l.y + s.y) / (2.0 * s.y)).clamp(0.0, 1.0); let r = p.par.x + (p.par.y - p.par.x) * t; let sl = (p.par.x - p.par.y) / (2.0 * s.y); let (a, b) = ((len2(l.x, l.z) - r) / (1.0 + sl * sl).sqrt() + p.round, l.y.abs() - s.y + p.round); a.max(b).min(0.0) + len2(a.max(0.0), b.max(0.0)) - p.round }
        5 => { let mut a = l.z.atan2(l.x).abs(); if a > p.par.z { a = p.par.z; let c = vec3(p.par.x * a.cos(), 0.0, p.par.x * a.sin()); return (vec3(l.x, l.y, l.z.abs()) - c).length() - p.par.y; } len2(len2(l.x, l.z) - p.par.x, l.y) - p.par.y }
        6 => { let (sp, ri) = (p.par.x, p.par.y); let e = if l.y > sp { let k0 = len2(l.x / s.x, (l.y - sp) / ri); let k1 = len2(l.x / (s.x * s.x), (l.y - sp) / (ri * ri)); if k1 < 1e-6 { -s.x.min(ri) } else { k0 * (k0 - 1.0) / k1 } } else { (l.x.abs() - s.x).max(-l.y) }; let z = l.z.abs() - s.z; if e > 0.0 && z > 0.0 { len2(e, z) } else { e.max(z) } }
        7 if p.par.z < 0.0 => melted(p, l),
        7 => block(p, l, cuts(p)),
        8 => { let n = vec3(s.y, s.x, 0.0).normalize(); bx(l, s, 0.0).max(n.dot(l)) - p.round }
        10 => { let (n, g, r) = (p.par.x, p.par.y, p.par.z); let i = (l.z / g).floor().clamp(0.0, n - 1.0); let mut d = f32::MAX; for k in -1..=1 { let c = (i + k as f32).clamp(0.0, n - 1.0); let top = (c + 1.0) * r; let h = top * 0.5 + 0.3; d = d.min(bx(l - vec3(0.0, top - h, (c + 0.5) * g), vec3(s.x, h, g * 0.5 + 0.004), 0.0)); } d - p.round }
        11 => bx(l + vec3(0.0, s.y, 0.0), s, p.round),
        19 => crate::casts::prim(p, l),
        _ => 1e3,
    }
}
fn bezier(p: &Prim, w: Vec3) -> f32 { curve_d(p, w, f32::INFINITY) }
pub fn curve_d(p: &Prim, w: Vec3, limit: f32) -> f32 {
    let (a, b, c) = (p.pos, vec3(p.rot.x, p.rot.y, p.rot.z), p.size); let mut best = (f32::MAX, 0.0); // eight chords and a refinement: never exact, never far off
    let at = |t: f32| { let u = 1.0 - t; a * (u * u) + b * (2.0 * u * t) + c * (t * t) }; let sq = if p.par.x > 0.0 { p.par.x } else { 1.0 };
    let iv = vec3(1.0, 1.0 / sq, 1.0); let _ = &at; let (ka, kb, kc) = ((a - w) * iv, 2.0 * (b - a) * iv, (a - 2.0 * b + c) * iv); let len = |t: f32| (ka + (kb + kc * t) * t).length();
    // The refinement always clamps t to [0,1]. Bound each term of
    // ka + (kb + kc*t)*t in that same order, even for a bent chord.
    let lo = ka + (kb + kc.min(Vec3::ZERO)).min(Vec3::ZERO);
    let hi = ka + (kb + kc.max(Vec3::ZERO)).max(Vec3::ZERO);
    let least = lo.max(-hi).max(Vec3::ZERO).length();
    let radius = p.rot.w + (p.round - p.rot.w).max(0.0);
    let lip = 2.4 * p.par.z.max(0.0);
    let rough = 1.4 * (-p.par.z).max(0.0);
    let lower = (least - radius - lip) * sq.min(1.0);
    if least > radius + lip + 0.4 && lower > rough + 0.7 && lower - rough > limit {
        return f32::INFINITY;
    }
    for i in 0..=6 { let t = i as f32 / 6.0; let d = len(t); if d < best.0 { best = (d, t); } }
    let (k3, k2, k1, k0) = (2.0 * kc.dot(kc), 3.0 * kb.dot(kc), kb.dot(kb) + 2.0 * ka.dot(kc), ka.dot(kb)); for _ in 0..4 { let t = best.1; let f = ((k3 * t + k2) * t + k1) * t + k0; let g = ((3.0 * k3 * t + 2.0 * k2) * t + k1).max(0.12 * k1 + 1e-6).max(1e-6); best.1 = (t - (f / g).clamp(-0.12, 0.12)).clamp(0.0, 1.0); if t.to_bits() == best.1.to_bits() { break; } } best.0 = len(best.1);
    if p.par.z > 0.0 { let r = p.rot.w + (p.round - p.rot.w) * best.1; let k = 2.4 * p.par.z; if best.0 > r + k + 0.4 { return (best.0 - r - k) * sq.min(1.0); } let e = ka + (kb + kc * best.1) * best.1; let q = len2(e.x, e.z); let h = kb + kc * (2.0 * best.1); /* only round its two ends: along the way its sides lie in the walls */ let g = (e.dot(h).abs() / (h.length().max(1e-5) * r) / 0.45 - 0.33).clamp(0.0, 1.0); if g > 0.0 && q > 0.55 * r && best.0 > r - 0.7 { let u = ((q / r - 0.55) / 0.40).clamp(0.0, 1.0); let rm = rim(w); let at = |v: f32| { let f = r / (r + p.par.z * v * g * u * u * (3.0 - 2.0 * u)).max(r * 0.6); (q * f).hypot(e.y) - r }; best.0 = (bed_next(bed_next(at(rm[0]), 0.21 * rm[3], at(rm[1])), 0.21 * (1.0 - rm[3]), at(rm[2])) + r).max(0.0); } }
    let d = (best.0 - (p.rot.w + (p.round - p.rot.w) * best.1)) * sq.min(1.0); if p.par.z < 0.0 { let k = -p.par.z; if d > 1.4 * k + 0.7 { return d - 1.4 * k; } return d + k * lump(w); } d
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 { if k <= 0.0 { return a.min(b); } let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
/// distance to the nearest solid (negative inside), and its material
pub fn map(plan: &[Prim], solid: bool, w: Vec3) -> (f32, u32) { map_over(plan, if solid { -50.0 } else { 50.0 }, w) }
/// the same, beginning with what is there before anything is built or dug
pub fn map_over(plan: &[Prim], start: f32, w: Vec3) -> (f32, u32) {
    let mut d = start; let mut m = 0; let mut grown = false; for p in plan { if w.cmplt(p.lo - 3.0).any() || w.cmpgt(p.hi + 3.0).any() { continue; } let e = prim(p, w);
        match p.op { 0 => { /* beside a grown body no wide fillet (field.wgsl) */ let n = smin(d, e, if grown { p.blend.min(0.012) } else { p.blend }); if e < d { m = p.mat; grown = p.kind == Kind::Cast as u32; } d = n; } 1 => { let n = -smin(-d, e, p.blend); if -e > d { m = p.mat; grown = false; } d = n; } 3 => { d = d.max(e); } _ => { if e < 0.0 { m = p.mat; grown = false; } } } } (d, m)
}
