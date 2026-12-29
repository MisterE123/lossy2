//! The step of the moving water (shaders/flow.wgsl: shove and heave) once more on the processor, without its waves and froth, so that its laws can be tested in no time; and `alike`, which lets the shader itself do the same and compares.
use super::{D, N};
const DT: f32 = 1.0 / 120.0; const FILM: f32 = 0.0005; const FALL: [f32; 2] = [0.0005, 0.02]; const HOLD: f32 = 0.25; const LIFT: f32 = 0.17; const SPREAD: f32 = 0.0002; const SKIN: f32 = 3.0;
const LOOSE: [[f32; 2]; 5] = [[0.0, 0.0], [1.0, 0.0], [0.30, 0.50], [0.08, 0.17], [0.20, 0.0]];
/// one cell: its ground, its rest, 1 water or 0.75 land beside it, how much higher than at rest, speeds at its far faces, how much water stands in it (under rock: up to the roof), mud and sand in it, kind of ground, how much of its loose skin is gone
#[derive(Clone, Copy, Default)] struct Cell { b: f32, r: f32, w: f32, x: f32, u: f32, v: f32, h: f32, m: [f32; 2], kind: usize, bare: f32, /* the current of the map, and 1 where rock lies on the water */ go: [f32; 3], /* how much went over its two far faces in the last step (m of depth), and how much through its middle */ f: [f32; 2], q: [f32; 2], press: [f32; 2], half: [f32; 2] }
#[derive(Clone, Copy, Default)] struct Pot { s: f32, b: f32, r: f32, ok: bool, dry: f32, u: f32, v: f32 }
struct Sea { nx: i32, nz: i32, a: Vec<Cell>, /// someone wades: where, how fast
    legs: Option<([f32; 3], [f32; 2])>, /// its two ends along x are joined
    ring: bool, /// nothing holds it back, neither the ground nor the current of the map
    smooth: bool, /// what was cut off because it stood more than 40 cm over its rest (m3)
    cut: f64, /// at rest it comes back at this rate (none: as the shader does)
    back: Option<f32> }
// Two terms of the finite-depth pressure response. See flow.wgsl.
fn column(c: &Cell) -> f32 { (c.r - c.b).clamp(0.0, 2.5) }
fn signal(c: &Cell) -> f32 {
    let limit = 0.15 * column(c).min(D);
    c.x.clamp(-limit, limit)
}
fn linked(c: &Cell, d: &Cell) -> bool { c.r.min(d.r) - c.b.max(d.b) > FILM }
fn slope(c: &Cell, d: &Cell) -> f32 {
    let h = (c.r.min(d.r) - c.b.max(d.b)).min(2.5);
    let mut head = d.b.max(d.r + d.x) - c.b.max(c.r + c.x);
    if h > FILM {
        let w = (1.0 - 0.55 * D / h).max(0.0);
        let delta = signal(d) - signal(c);
        head += w.min(0.82) * (d.press[0] - c.press[0] - delta)
              + (w - 0.82).max(0.0) * (d.press[1] - c.press[1] - delta);
    }
    head
}
impl Sea {
    fn pressure(&self, a: &[Cell], i: i32, j: i32, half: bool, change: f32) -> [f32; 2] {
        let c = &a[self.at(i, j).unwrap()];
        let h = column(c);
        if h <= FILM { return [0.0; 2]; }
        let read = |b: &Cell| if half { b.half } else { b.press };
        let p = read(c);
        let old = if half { c.press } else { c.half };
        let mut lap = [0.0; 2];
        for (x, z) in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
            if let Some(b) = self.at(x, z).map(|k| &a[k]).filter(|b| linked(c, b)) {
                for l in 0..2 { lap[l] += read(b)[l] - p[l]; }
            }
        }
        let r = D / h.max(D);
        let freq = [1.54 * r, 4.5 * r + 0.108];
        std::array::from_fn(|l| {
            let z = freq[l] * freq[l];
            let speed = 0.35f32.min(3.0 / (8.0 + z));
            let spring = speed * z;
            let damp = 0.055 * spring.sqrt();
            p[l] + (1.0 - damp) * (p[l] - old[l]) + spring * (signal(c) + 0.5 * change - p[l])
                 + speed * lap[l] + damp * change
        })
    }
}
fn land(r: f32, b: f32, w: f32) -> f32 { if w < 0.9 { (b - r - 0.003).min(0.0) } else { 0.0 } }
fn soft(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn drag(v: f32, h: f32) -> f32 { 2.0 / (1.0 + (1.0 + 4.0 * DT * 9.8 * 0.0016 * v / h.powf(1.333)).sqrt()) }
fn gate(out: [f32; 4]) -> f32 { ((D - 4.0 * SPREAD * DT / D) / (DT * out.iter().map(|v| v.max(0.0)).sum::<f32>().max(0.001))).min(1.0) }
/// at which height the roof lies over a cell whose water stands `h` high
fn roof(p: &Pot, h: f32) -> f32 { if p.s > p.b + h + 0.01 { p.b + h } else { 1e9 } }
fn rough(i: i32, j: i32) -> f32 { ((i.wrapping_mul(73856093) ^ j.wrapping_mul(19349663)) as u32).wrapping_mul(2654435761).wrapping_shr(16) as f32 / 65535.0 }
/// how hard the current of the map pulls at water `h` deep that goes at `off` (flowPull)
fn pulled(go: [f32; 2], off: [f32; 2], h: f32) -> f32 { (9.8 * 0.0016 * (go[0] * go[0] + go[1] * go[1]) / (h.max(FILM).powf(1.333) * (go[0] - off[0]).hypot(go[1] - off[1]).max(0.001))).min(0.5) }
/// the most by which the heights of two cells beside each other count (`flowHeld`)
fn held(a: &Pot, b: &Pot) -> f32 { (a.s.min(b.s) - a.b.max(b.b)).max(0.05) }
impl Sea {
    fn new(nx: i32, nz: i32, f: impl Fn(i32, i32) -> (f32, f32)) -> Sea { let mut a = vec![]; for j in 0..nz { for i in 0..nx { let (b, r) = f(i, j); let w = if b < r { 1.0 } else { 0.75 }; let x = land(r, b, w); a.push(Cell { b, r, w, x, h: (r + x - b).max(0.0), ..Default::default() }); } } Sea { nx, nz, a, legs: None, ring: false, smooth: false, cut: 0.0, back: None } }
    fn at(&self, i: i32, j: i32) -> Option<usize> { let i = if self.ring { i.rem_euclid(self.nx) } else { i }; (i >= 0 && j >= 0 && i < self.nx && j < self.nz).then(|| (i + self.nx * j) as usize) }
    fn pot(&self, a: &[Cell], i: i32, j: i32) -> Pot { self.at(i, j).map_or(Pot::default(), |k| { let c = &a[k]; Pot { s: c.r + c.x, b: c.b, r: c.r, ok: true, dry: land(c.r, c.b, c.w), u: c.u, v: c.v } }) }
    fn old(&self, i: i32, j: i32) -> [f32; 2] { self.at(i, j).map_or([0.0; 2], |k| [self.a[k].u, self.a[k].v]) }
    /// the depth of the water that can go over the face between two cells: over the higher ground, the mean of both sides
    /// and which part of each of the two columns that is
    fn mass(&self, i: i32, j: i32, p: i32, q: i32) -> (f32, f32, f32) { let (a, b) = (&self.a[self.at(i, j).unwrap()], &self.a[self.at(p, q).unwrap()]); let l = a.b.max(b.b); let (x, y) = ((a.b + a.h - l).max(0.0), (b.b + b.h - l).max(0.0)); (0.5 * (x + y), x / a.h.max(FILM), y / b.h.max(FILM)) }
    fn went(&self, i: i32, j: i32) -> [f32; 2] { self.at(i, j).map_or([0.0; 2], |k| self.a[k].f) }
    fn through(&self, i: i32, j: i32) -> [f32; 2] { self.at(i, j).map_or([0.0; 2], |k| self.a[k].q) }
    /// the speed `v` of a face after water came in to it: so much of it, at that speed, four times
    fn handed(v: f32, m: f32, from: [(f32, f32); 4]) -> f32 { let (mut all, mut p) = (0.0, 0.0); for (q, w) in from { all += q.max(0.0); p += q.max(0.0) * (w - v); } v + p / m.max(all).max(1e-6) }
    fn near(&self, x: f32, z: f32) -> f32 { self.legs.map_or(0.0, |(p, _)| 1.0 - soft(0.24 * 0.55, 0.24 * 1.35, (x - p[0]).hypot(z - p[2]))) }
    /// puts more water on a cell
    fn pour(&mut self, k: usize, h: f32) { let c = &mut self.a[k]; c.h += h; if c.h > FILM { c.x = c.b + c.h - c.r; } }
    fn step(&mut self) {
        let g = 9.8 * DT / D; let mut n = self.a.clone();
        for j in 0..self.nz { for i in 0..self.nx { let k = self.at(i, j).unwrap(); let (me, e, s) = (self.pot(&self.a, i, j), self.pot(&self.a, i + 1, j), self.pot(&self.a, i, j + 1)); let o = self.old(i, j); let (w, t) = (self.old(i - 1, j), self.old(i, j - 1)); n[k].half = self.pressure(&self.a, i, j, false, 0.0); let (mut u, mut v) = (0.0, 0.0); let legs = self.legs.map_or([0.0; 2], |l| l.1); let go = self.a[k].go; let mid = [(o[0] + w[0]) * 0.5, (o[1] + t[1]) * 0.5]; let pull = |off: [f32; 2], h: f32| if self.smooth { 0.0 } else { DT } * if go[2] > 0.5 { 4.0 } else if go[0] * go[0] + go[1] * go[1] > 0.0004 { pulled([go[0], go[1]], off, h) } else { 0.012 + 0.048 * soft(0.015,0.08,off[0].hypot(off[1])) };
            let h = me.s.max(e.s) - me.b.max(e.b); if e.ok && h > FILM { let vz = 0.25 * (o[1] + e.v + t[1] + self.old(i + 1, j - 1)[1]); let (f, fe, fw, fn_, fc) = (self.went(i, j), self.went(i + 1, j), self.went(i - 1, j), self.went(i, j - 1), self.went(i + 1, j - 1)); let (m, a, b) = self.mass(i, j, i + 1, j); u = Self::handed(o[0], m, [(self.through(i, j)[0], w[0]), (-self.through(i + 1, j)[0], e.u), (0.5 * (a * fn_[1] + b * fc[1]), t[0]), (-0.5 * (a * f[1] + b * fe[1]), self.old(i, j + 1)[0])]) - g * slope(&self.a[k], &self.a[self.at(i + 1, j).unwrap()]).clamp(-held(&me, &e), held(&me, &e)); let l = self.near((i as f32 + 1.0) * D, (j as f32 + 0.5) * D); if !self.smooth { u *= drag(u.hypot(vz), h); } u += (legs[0] - u) * l; u += (go[0] - u) * pull([u, mid[1]], h); }
            let h = me.s.max(s.s) - me.b.max(s.b); if s.ok && h > FILM { let vx = 0.25 * (o[0] + s.u + w[0] + self.old(i - 1, j + 1)[0]); let (f, fs, fn_, fw, fc) = (self.went(i, j), self.went(i, j + 1), self.went(i, j - 1), self.went(i - 1, j), self.went(i - 1, j + 1)); let (m, a, b) = self.mass(i, j, i, j + 1); v = Self::handed(o[1], m, [(self.through(i, j)[1], t[1]), (-self.through(i, j + 1)[1], s.v), (0.5 * (a * fw[0] + b * fc[0]), w[1]), (-0.5 * (a * f[0] + b * fs[0]), self.old(i + 1, j)[1])]) - g * slope(&self.a[k], &self.a[self.at(i, j + 1).unwrap()]).clamp(-held(&me, &s), held(&me, &s)); let l = self.near((i as f32 + 0.5) * D, (j as f32 + 1.0) * D); if !self.smooth { v *= drag(v.hypot(vx), h); } v += (legs[1] - v) * l; v += (go[1] - v) * pull([mid[0], v], h); }
            let c = &mut n[k]; c.u = u.clamp(-3.2, 3.2); c.v = v.clamp(-3.2, 3.2);
            // what sinks, what is lifted
            let mv = [(o[0] + w[0]) * 0.5, (o[1] + t[1]) * 0.5]; let run = (mv[0] * mv[0] + mv[1] * mv[1]) / (HOLD * HOLD); for q in 0..2 { c.m[q] *= (-DT * FALL[q] / c.h.max(0.005) * (1.0 - run).max(0.0)).exp(); }
            if c.kind > 0 && me.s > me.b { let mut lift = (soft(0.02, 0.06, me.b - me.r) * (run - 1.0).max(0.0)).min((1.0 - c.bare) * SKIN / (DT * LIFT)); c.bare += lift * DT * LIFT / SKIN; if let Some((p, q)) = self.legs { if (p[1] - me.b).abs() < 0.30 { let r = ((i as f32 + 0.5) * D - p[0]).hypot((j as f32 + 0.5) * D - p[2]); lift += (1.0 - soft(0.24 * 0.6, 0.24 * 1.9, r)) * ((q[0] * q[0] + q[1] * q[1]) / (HOLD * HOLD) - 1.0).max(0.0) * 0.75; } } for q in 0..2 { c.m[q] += DT * LIFT * lift * LOOSE[c.kind][q]; } } } }
        let a = n; let mut cut = 0.0f64; let mut out = a.clone(); let q = |i: i32, j: i32| self.pot(&a, i, j); let give = |i: i32, j: i32| { let c = q(i, j); gate([c.u, c.v, -q(i - 1, j).u, -q(i, j - 1).v]) };
        for j in 0..self.nz { for i in 0..self.nx { let k = self.at(i, j).unwrap(); let me = q(i, j); let mut o = a[k]; let at = [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]; let go = [me.u, -q(i - 1, j).u, me.v, -q(i, j - 1).v]; let deep = (me.s - me.b).min(o.h); let over = roof(&me, o.h); let mut out4 = [0.0f32; 4]; let mut sill4 = [me.b; 4]; let (mut sum, mut many, mut fall, mut dh, mut dm) = (0.0, 0.0f32, 0.0f32, 0.0, [0.0f32; 2]);
            for f in 0..4 { let b = q(at[f].0, at[f].1); if !b.ok { continue; } fall += (b.r - me.r).abs(); let there = a[self.at(at[f].0, at[f].1).unwrap()]; let hb = (b.s - b.b).min(there.h); if hb > 0.003 { sum += b.s - b.r; many += 1.0; } let l = me.b.max(b.b); let way = DT / D * go[f];
                if way > 0.0 { let q = way * give(i, j) * ((me.b + deep).min(roof(&b, there.h)) - l).clamp(0.0, 2.5); out4[f] = q; sill4[f] = l; dh -= q; for c in 0..2 { dm[c] -= o.m[c] * q / deep.max(FILM); } } else { let q = -way * give(at[f].0, at[f].1) * ((b.b + hb).min(over) - l).clamp(0.0, 2.5); out4[f] = -q; sill4[f] = l; dh += q; for c in 0..2 { dm[c] += there.m[c] * q / hb.max(FILM); } }
                let both = deep.min(hb); if both > FILM { for c in 0..2 { dm[c] += SPREAD * DT / (D * D) * both * (there.m[c] / hb - o.m[c] / deep); } } }
            let carried = (o.h+dh).max(0.0); let back = self.back.unwrap_or((0.012 + 1.388 * soft(0.0004, 0.004, fall)).max(1.4 * soft(0.010,0.040,me.s-me.r))); let rest = (me.r + me.dry - me.b).max(0.0); if o.go[2] < 0.5 { o.h = rest + ((o.h + dh).max(0.0) - rest) * (-DT * back).exp(); } let seep = if o.go[2]>0.5 {1.0} else { (o.h / carried.max(1e-9)).min(1.0) }; for c in 0..2 { o.m[c] = (o.m[c] + dm[c]).max(0.0) * seep; }
            let top = (me.r + 0.4 - me.b).max(0.0); if o.h > top { cut += (o.h - top) as f64 * (D * D) as f64; for m in &mut o.m { *m *= top / o.h; } o.h = top; } if o.h > FILM { o.x = if o.go[2] > 0.5 { 0.0 } else { me.b + o.h - me.r }; } else { if many > 0.0 { o.x += (sum / many - o.x) * 0.5; } else { o.x *= 0.98; } o.x = o.x.min(me.b - me.r - 0.003); } /* through its middle goes what can go over both sills, each side counted by the part of the column that stands over the other one */ let p = sill4.map(|l| (me.b + o.h - l).max(0.0) / o.h.max(FILM)); let mid = |a: usize, b: usize| (p[a] * -out4[b] + p[b] * out4[a]) / (p[a] + p[b]).max(1e-3); o.f = [out4[0], out4[2]]; o.q = [mid(0, 1), mid(2, 3)]; o.press = self.pressure(&a, i, j, true, signal(&o) - signal(&a[k])); out[k] = o; } }
        self.a = out; self.cut += cut;
    }
    fn water(&self) -> f64 { self.a.iter().map(|c| c.h as f64).sum::<f64>() * (D * D) as f64 }
    fn stuff(&self, q: usize) -> f64 { self.a.iter().map(|c| c.m[q] as f64).sum::<f64>() * (D * D) as f64 }
}
/// No map exchange, friction, or external forcing. A broadband release
/// excites both pressure fields, including the shortest diagonal modes.
#[test]
fn free_rings_do_not_gain_energy() {
    for h in [0.08f32, 0.2, 1.0, 3.0] {
        let mut s = Sea::new(32, 32, |_, _| (-h, 0.0));
        s.back = Some(0.0);
        s.smooth = true;
        for j in 0..32 { for i in 0..32 {
            s.pour(s.at(i, j).unwrap(), 0.004 * (rough(i, j) - 0.5));
        } }
        let energy = |s: &Sea| s.a.iter().map(|c| {
            9.8 * (c.x as f64).powi(2) + c.h as f64 * ((c.u as f64).powi(2) + (c.v as f64).powi(2))
        }).sum::<f64>();
        let start = energy(&s);
        for step in 1..=1200 {
            s.step();
            let ratio = energy(&s) / start;
            assert!(ratio <= 1.0, "{h} m after {step} steps: {ratio}");
        }
    }
}
#[test]
fn still_shore_is_exact() {
    let mut s = bowl();
    let start = s.a.clone();
    for _ in 0..120 { s.step(); }
    for (c, was) in s.a.iter().zip(start) {
        assert_eq!((c.h, c.u, c.v, c.press, c.half), (was.h, 0.0, 0.0, [0.0; 2], [0.0; 2]));
    }
}
/// Release a round bump. Project its rings onto even modes of the closed basin
/// so that reflections count too. Two consecutive zeros are half a period
/// apart. This measures crest speed, not the speed of the packet.
#[test]
fn ring_speeds() {
    let mut worst = 0.0f64;
    for h in [0.2f32, 1.0, 3.0] {
        let n = 64;
        let mut s = Sea::new(n, n, |_, _| (-h, 0.0));
        s.back = Some(0.0);
        s.smooth = true;
        let x = |i: i32| i as f64 + 0.5 - n as f64 / 2.0;
        for j in 0..n { for i in 0..n {
            let r2 = x(i).powi(2) + x(j).powi(2);
            s.pour(s.at(i, j).unwrap(), (0.002 * (-r2).exp()) as f32);
        } }
        let water = s.water();
        let mut traces = [(); 4].map(|_| Vec::new());
        let cells = [4, 8, 16, 32];
        let basis = cells.map(|l| (0..n).map(|i| (std::f64::consts::TAU * x(i) / l as f64).cos()).collect::<Vec<_>>());
        for _ in 0..180 {
            let mut row = vec![0.0; n as usize];
            for (k, c) in s.a.iter().enumerate() { row[k % n as usize] += c.x as f64; }
            for (v, b) in traces.iter_mut().zip(&basis) {
                v.push(row.iter().zip(b).map(|(y, w)| y * w).sum::<f64>());
            }
            s.step();
        }
        assert!((s.water() / water - 1.0).abs() < 1e-6);
        for (l, v) in cells.into_iter().zip(traces) {
            let length = l as f64 * D as f64;
            let k = std::f64::consts::TAU / length;
            let want = (9.8 * (k * h as f64).tanh() / k).sqrt();
            let zeros: Vec<_> = v.windows(2).enumerate().filter(|(_, p)| (p[0] > 0.0) != (p[1] > 0.0))
                .map(|(i, p)| i as f64 + p[0] / (p[0] - p[1])).collect();
            assert!(zeros.len() >= 2, "{h} m, {length} m: {zeros:?}");
            let speed = length / (2.0 * (zeros[1] - zeros[0]) * DT as f64);
            println!("depth {h:.1} m, length {length:.2} m: {speed:.3} m/s, theory {want:.3}");
            worst = worst.max((speed / want - 1.0).abs());
        }
    }
    assert!(worst < 0.15, "worst relative phase error {worst}");
}
/// a pool 30 cm deep before a bank that rises `slope` in 1 from `lip` over the water on, and a wave `high` that runs at it; turned four ways
fn bank(turn: usize, slope: f32, lip: f32, high: f32) -> Sea {
    let (n, w) = (140, 7); let q = move |i: i32, j: i32| [i, n - 1 - i, j, n - 1 - j][turn]; let (nx, nz) = if turn < 2 { (n, w) } else { (w, n) }; let x = move |i: i32, j: i32| (q(i, j) as f32 - 40.0) * D; let start = if lip > 0.0 { 0.0 } else { -0.3 / slope };
    let mut s = Sea::new(nx, nz, |i, j| { let x = x(i, j); (if x < start { -0.3 } else { lip + slope * x }, 0.0) }); s.back = Some(0.0); let from = start - 1.2;
    for j in 0..nz { for i in 0..nx { let k = s.at(i, j).unwrap(); let e = high * (-((x(i, j) - from) / 0.35).powi(2)).exp(); if s.a[k].h > 0.2 { s.pour(k, e); let c = &mut s.a[k]; let v = (9.8f32 * 0.3).sqrt() * e / 0.3; match turn { 0 => c.u = v, 1 => c.u = -v, 2 => c.v = v, _ => c.v = -v } c.m[0] = 1.0; } } } s
}
/// how far over the line of rest the edge of the water stands: where it is 3 mm deep, read off between the cells
fn edge(s: &Sea, turn: usize, across: i32) -> f32 { let n = 140; let h = |q: i32| { let (i, j) = [(q, across), (n - 1 - q, across), (across, q), (across, n - 1 - q)][turn]; s.at(i, j).map_or(0.0, |k| s.a[k].h) }; (30..n).rev().find(|q| h(*q) > 0.003).map_or(0.0, |q| { let (a, b) = (h(q), h(q + 1)); (q as f32 - 39.5 + (a - 0.003) / (a - b)) * D }) }
/// fastest advance, over a tenth of a second
fn fastest(l: &[f32]) -> f32 { (0..l.len().saturating_sub(12)).map(|k| (l[k + 12] - l[k]) / 0.1).fold(0.0, f32::max) }
#[test] fn laps_run_up_and_drain() {
    for turn in 0..4 { for high in [0.03, 0.045, 0.06] { let mut s = bank(turn, 0.25, 0.0, high); let (v, m) = (s.water(), s.stuff(0)); let l: Vec<f32> = (0..960).map(|_| { s.step(); edge(&s, turn, 3) }).collect(); let top = l.iter().copied().fold(0.0, f32::max); let up = l.iter().position(|e| *e >= top).unwrap(); let (low, high_) = (l[0] + 0.1 * (top - l[0]), l[0] + 0.9 * (top - l[0])); let from = l.iter().position(|e| *e > low).unwrap(); let to = l.iter().position(|e| *e > high_).unwrap(); let mean = (high_ - low) / ((to - from) as f32 * DT); let fell = l[up..].iter().position(|e| *e < high_).unwrap(); let gone = l[up..].iter().position(|e| *e < low); let back = gone.map_or(0.0, |g| (high_ - low) / ((g - fell) as f32 * DT));
        println!("wave {:.1} cm, turned {turn}: up the bank {top:.2} m, on the average {mean:.2} m/s, at most {:.2}; back at {back:.2} m/s; water {:+.6} %, mud {:+.3} %", high * 100.0, fastest(&l), (s.water() / v - 1.0) * 100.0, (s.stuff(0) / m - 1.0) * 100.0);
        assert!(top >= 0.08 && (0.5..1.6).contains(&fastest(&l))); assert!(gone.is_some(), "it stays up there"); assert!(back < mean, "it drains faster than it came"); assert!((s.water() / v - 1.0).abs() < 1e-5 && s.a.iter().all(|c| c.h >= 0.0)); let far = s.stuff(0) / m; assert!(far <= 1.00001 && far > 0.97, "{far}"); } }
}
/// over a ledge just above the water a wave once ran at 9.4 m/s and grew by 7 %
#[test] fn ledge_is_not_flooded_from_nowhere() { for slope in [0.0, 0.02, 0.1] { let mut s = bank(0, slope, 0.01, 0.09); let v = s.water(); let l: Vec<f32> = (0..600).map(|_| { s.step(); edge(&s, 0, 3) }).collect(); println!("ledge rising {slope}: {:.2} m far, at most {:.2} m/s, water {:+.6} %", l.iter().copied().fold(0.0, f32::max), fastest(&l), (s.water() / v - 1.0) * 100.0); assert!(fastest(&l) < 1.6 && (s.water() / v - 1.0).abs() < 1e-5); } }
/// a wader who comes out over a low ledge at 1.5 m/s
#[test] fn wader_pushes_water_up() { let mut s = Sea::new(140, 60, |i, _| { let x = (i as f32 - 40.0) * D; (if x < -1.2 { -0.3 } else { x * 0.25 }, 0.0) }); s.back = Some(0.0); let v = s.water(); let l: Vec<f32> = (0..480).map(|k| { let x = 0.8 + (k as f32 * DT * 1.5).min(2.2); let go = k as f32 * DT * 1.5 < 2.2; s.legs = go.then_some(([x, -0.3f32.max(-(3.2 - x) * 0.25), 30.0 * D], [1.5, 0.0])); s.step(); (20..40).map(|j| edge(&s, 0, j)).fold(0.0, f32::max) }).collect(); println!("wader: {:.2} m up, at most {:.2} m/s, water {:+.6} %", l.iter().copied().fold(0.0, f32::max), fastest(&l), (s.water() / v - 1.0) * 100.0); assert!(fastest(&l) < 2.2 && (s.water() / v - 1.0).abs() < 1e-5); }
fn bowl() -> Sea { Sea::new(60, 60, |i, j| { let q = ((i - 30) as f32).hypot((j - 30) as f32) * D; (-0.4 + q * q * 0.12 + 0.08 * rough(i, j), 0.0) }) }
#[test] fn still_water_stays_still() { let mut s = bowl(); let v = s.water(); for _ in 0..2400 { s.step(); } let f = s.a.iter().map(|c| c.u.hypot(c.v)).fold(0.0, f32::max); println!("still: {f} m/s, water {:+.7} %", (s.water() / v - 1.0) * 100.0); assert!(f < 1e-4 && (s.water() / v - 1.0).abs() < 1e-6); }
fn brook(slope: f32) -> Sea { Sea::new(200, 24, |i, j| { let z = ((j as f32 - 11.5) * D).abs(); let y = -i as f32 * D * slope; (y + 0.02 * rough(i, j) + (z - 0.4).max(0.0) * 0.5, y + 0.13) }) }
/// Release a measured patch of a rapid in a closed box. Disable the
/// map exchange. Gas displaces the visible interface only.
pub(crate) fn check_rapid_volume(cells: &[(f32, f32, f32, f32)]) {
    let mut s = Sea::new(27, 27, |i, j| {
        let (bed, top, _, _) = cells[(i / 3 + 9 * (j / 3)) as usize];
        (bed, top)
    });
    s.back = Some(0.0);
    for (i, c) in s.a.iter_mut().enumerate() {
        let (_, _, u, v) = cells[i % 27 / 3 + 9 * (i / 81)];
        c.u = u;
        c.v = v;
    }
    let initial = s.water();
    assert!(initial > 0.0);
    for _ in 0..16 { s.step(); }
    assert!(((s.water() + s.cut) / initial - 1.0).abs() < 1e-5);
}
/// litres a second through a cut
fn through(s: &Sea, i: i32) -> f32 { (0..s.nz).map(|j| { let (c, d) = (s.pot(&s.a, i, j), s.pot(&s.a, i + 1, j)); (if c.u > 0.0 { c.s } else { d.s } - c.b.max(d.b)).max(0.0) * c.u * D * 1000.0 }).sum() }
#[test] fn steady_brook_stays_steady_and_clear() { for slope in [0.01, 0.03] { let mut s = brook(slope); for c in &mut s.a { c.kind = 1; } for _ in 0..3600 { s.step(); } let a = [60, 140].map(|i| through(&s, i)); let v = s.water(); for c in &mut s.a { c.m = [0.0; 2]; } for _ in 0..1200 { s.step(); } let b = [60, 140].map(|i| through(&s, i)); println!("brook falling {slope}: {a:?} l/s, ten seconds later {b:?}; murk from its own ground {:.4} per m, at most {:.3} of the light lost straight down", s.stuff(0) / s.water(), s.a.iter().map(|c| c.m[0]).fold(0.0, f32::max)); assert!((0..2).all(|k| (a[k] / b[k] - 1.0).abs() < 0.005) && (s.water() / v - 1.0).abs() < 1e-3); assert!(s.stuff(0) / s.water() < 0.05, "a brook stirs up its own bed"); } }
#[test] fn dry_channel_floods() { let mut s = Sea::new(200, 8, |i, _| { let b = -0.01 * i as f32 * D; (b, b - 0.4) }); for c in &mut s.a { c.r = c.b; c.x = -0.003; } s.back = Some(0.0); for j in 0..8 { for i in 0..50 { let k = s.at(i, j).unwrap(); s.pour(k, 0.3); } } let v = s.water(); let mut l = vec![]; for _ in 0..480 { s.step(); l.push((0..200).filter(|i| s.a[(i + 800) as usize].h > 0.003).max().unwrap() as f32 * D - 3.92); } println!("30 cm let loose on dry ground: front after 1, 2, 3, 4 s {:.2} {:.2} {:.2} {:.2} m, water {:+.6} %", l[119], l[239], l[359], l[479], (s.water() / v - 1.0) * 100.0); /* without friction it would run at 2 sqrt(g h) = 3.4 m/s */ assert!(l[479] > 3.0 && l[119] < 3.4 && (s.water() / v - 1.0).abs() < 1e-5); }
/// no water left, none made and no cell under nothing, whatever the ground and the speeds
#[test] fn no_cell_gives_more_than_it_has() { let mut s = Sea::new(40, 40, |i, j| (0.3 * rough(i, j), 0.2)); s.back = Some(0.0); for (k, c) in s.a.iter_mut().enumerate() { c.u = 6.4 * rough(k as i32, 1) - 3.2; c.v = 6.4 * rough(k as i32, 2) - 3.2; c.m = [1.0, 0.5]; } for k in 0..1600 { if s.a[k].w < 0.9 { s.a[k].m = [0.0; 2]; } } let (v, m) = (s.water(), s.stuff(0)); for _ in 0..600 { s.step(); assert!(s.a.iter().all(|c| c.h >= 0.0 && c.h.is_finite() && c.m[0] >= 0.0)); } println!("wild: water {:+.6} %, besides {:.4} % that stood too high, mud {:+.3} %", ((s.water() + s.cut) / v - 1.0) * 100.0, s.cut / v * 100.0, (s.stuff(0) / m - 1.0) * 100.0); assert!(((s.water() + s.cut) / v - 1.0).abs() < 1e-5 && s.cut / v < 2e-4 && s.stuff(0) / m <= 1.00001); }
#[test] fn silt_hangs_flows_and_spreads() {
    // still pool half a metre deep: a cloud of both kinds, 40 cm wide
    let mut s = Sea::new(80, 80, |_, _| (-0.5, 0.0)); for j in 0..80 { for i in 0..80 { let r = ((i as f32 - 39.5).powi(2) + (j as f32 - 39.5).powi(2)) * D * D / 0.04; s.a[(i + 80 * j) as usize].m = [(-r).exp(); 2]; } } let m = [s.stuff(0), s.stuff(1)]; let wide = |s: &Sea| { let mut a = [0.0f64; 2]; for j in 0..80 { for i in 0..80 { let x = (i as f64 - 39.5) * D as f64; let w = s.a[(i + 80 * j) as usize].m[0] as f64; a[0] += w * x * x; a[1] += w; } } (a[0] / a[1]).sqrt() }; let w0 = wide(&s);
    for t in 1..=4 { for _ in 0..3600 { s.step(); } println!("still pool, {:3} s: mud left {:.3}, sand left {:.5}, half width {:.2} m (was {:.2})", t * 30, s.stuff(0) / m[0], s.stuff(1) / m[1], wide(&s), w0); } let left = s.stuff(0) / m[0]; assert!((left - (-120.0f64 * 0.0005 / 0.5).exp()).abs() < 0.01, "{left}"); assert!(s.stuff(1) / m[1] < 0.01); let w = wide(&s); assert!((w * w - w0 * w0 - 2.0 * 0.0002 * 120.0).abs() < 0.004, "{w} {w0}");
    // in a brook it goes along with the water, and none is lost on the way (mud, held by water faster than HOLD)
    let mut s = brook(0.01); for _ in 0..3600 { s.step(); } for j in 9..15 { for i in 20..26 { s.a[(i + 200 * j) as usize].m[0] = 1.0; } } let mid = |s: &Sea| { let (mut a, mut b) = (0.0, 0.0); for j in 0..24 { for i in 0..200 { let m = s.a[(i + 200 * j) as usize].m[0]; a += m * i as f32 * D; b += m; } } a / b }; let (x, m) = (mid(&s), s.stuff(0)); let v = (9..15).map(|j| s.a[(30 + 200 * j) as usize].u).sum::<f32>() / 6.0; let mean = through(&s, 30) / 1000.0 / (0..24).map(|j| s.a[(30 + 200 * j) as usize].h * D).sum::<f32>(); for _ in 0..600 { s.step(); } println!("brook: water {v:.2} m/s in the middle, {mean:.2} over all, cloud {:.2} m/s, left after 5 s {:.3}", (mid(&s) - x) / 5.0, s.stuff(0) / m); let go = (mid(&s) - x) / 5.0; assert!(go > mean * 0.95 && go < v * 1.05 && s.stuff(0) / m > 0.97);
    // someone wades through a pool over mud, and over rock
    for (kind, name) in [(1, "mud"), (2, "silt"), (3, "gravel"), (0, "rock")] { let mut s = Sea::new(100, 60, |_, _| (-0.35, 0.0)); for c in &mut s.a { c.kind = kind; } let murk = |s: &Sea| { let mut m = s.a.iter().map(|c| (c.m[0] + c.m[1]) / c.h.max(0.01)).collect::<Vec<_>>(); m.sort_by(f32::total_cmp); (m[m.len() - 1], m.iter().filter(|m| **m > 0.5).count() as f32 * D * D) }; for k in 0..480 { s.legs = Some(([1.0 + k as f32 * DT * 1.2, -0.35, 2.4], [1.2, 0.0])); s.step(); } s.legs = None; let a = murk(&s); let later = if kind == 1 { 7200 } else { 1800 }; for _ in 0..later { s.step(); } let b = murk(&s); println!("waded through {name}: murk up to {:.1} per m over {:.1} m2, {} s later {:.1} over {:.1} m2", a.0, a.1, later / 120, b.0, b.1); if kind == 0 { assert!(a.0 == 0.0); } if kind == 1 { assert!(a.0 > 2.0 && b.0 > 0.5 && b.1 >= a.1); } }
}
/// A film runs over a lip into a pool: ground 21 cm over the pool's level, `film` of water on it that the map lets run at `fast`, and beyond cell 60 a pool so `deep`; at its far end the water goes away
fn lip(film: f32, fast: f32, deep: f32) -> Sea { let mut s = Sea::new(160, 9, |i, j| if j == 0 || j == 8 { (1.0, 0.0) } else if i < 60 { (0.21, 0.21 + film) } else { (-deep, 0.0) }); for (k, c) in s.a.iter_mut().enumerate() { if c.b < c.r && (k as i32 % 160) < 60 { c.go = [fast, 0.0, 0.0]; c.u = fast; } } s }
const LIPS: [(f32, f32, f32); 4] = [(0.07, 1.3, 1.4), (0.01, 1.0, 2.0), (0.05, 1.5, 0.5), (0.15, 1.5, 1.4)];
/// The film brings its own small push and no more. When the speed itself was carried the first cell of the pool stood 1.14 m under the rest of it, for good
#[test] fn a_film_brings_only_its_own_push() { for (film, fast, deep) in LIPS { let mut s = lip(film, fast, deep); let mut worst = (0.0f32, 0); for t in 0..1200 { s.step(); for j in 1..8 { for i in 140..159 { let c = &mut s.a[(j * 160 + i) as usize]; c.h = -c.b; c.x = 0.0; } } if t >= 600 { for (k, c) in s.a.iter().enumerate() { if c.b < -0.1 && c.x.abs() > worst.0 { worst = (c.x.abs(), k as i32 % 160 - 60); } } } } let u = |i: i32| s.a[(4 * 160 + i) as usize].u; let h = s.a[4 * 160 + 58].h; println!("film of {:.0} cm at {fast} m/s into {deep} m: from 5 to 10 s the pool is at most {:.1} cm off its rest (cell {}); the film goes over the lip at {:.2} m/s (its waves at {:.2}), behind it the pool goes at {:.2} {:.2} {:.2}", film * 100.0, worst.0 * 100.0, worst.1, u(59), (9.8 * h).sqrt(), u(60), u(64), u(80)); assert!(worst.0 < 0.05, "{worst:?}"); assert!(u(59) > u(50), "it falls over the lip and must not wait before it"); } }
/// the current of the map in level water comes to the speed it always had, for the ground holds it back as before
#[test] fn the_map_drives_a_brook() { for (go, h, was) in [(1.2f32, 0.06f32, 0.65f32), (1.2, 0.1, 0.79), (1.2, 0.2, 0.96), (1.2, 0.4, 1.08), (0.4, 0.1, 0.33), (0.4, 0.2, 0.36)] { let mut s = Sea::new(40, 8, |_, _| (-h, 0.0)); s.ring = true; s.back = Some(0.0); for c in &mut s.a { c.go = [go, 0.0, 0.0]; } for _ in 0..7200 { s.step(); } let u = s.a[4 * 40 + 20].u; println!("map {go} m/s, {h} m deep: {u:.2} m/s"); assert!((u - was).abs() < 0.015, "{u} instead of {was}"); } }
/// the pool of a spring, 1.6 m across and 35 cm deep, out of which a stream goes along one side; the map has its current there too, a metre far. It must not turn the pool: 0.29 m/s it was, all round
#[test] fn a_stream_does_not_turn_its_pool() { let w = |i: i32, j: i32| ((i as f32 - 9.5) * D, (j as f32 - 48.5) * D); let run = |map: bool| { let mut s = Sea::new(26, 64, |i, j| { let (x, z) = w(i, j); let rest = 0.012 * (z + 0.6).min(0.0); let pool = -0.35 + 0.30 * (x * x + z * z) / 0.64; let bed = if z < 0.3 { -0.10 + 1.6 * ((x + 0.55).abs() - 0.22).max(0.0) + rest } else { 9.0 }; (pool.min(bed), rest) }); s.back = Some(1.4); for j in 0..64 { for i in 0..26 { let (x, z) = w(i, j); if map && (x + 0.55).abs() < 0.30 && z < 0.4 { let k = s.at(i, j).unwrap(); s.a[k].go = [0.0, -1.3, 0.0]; } } }
        for _ in 0..4800 { s.step(); for c in &mut s.a[..52] { c.h = (c.r - c.b).max(0.0); if c.h > FILM { c.x = 0.0; } } } let (mut round, mut n) = (0.0, 0.0f32); for j in 1..64 { for i in 1..26 { let (x, z) = w(i, j); let r = x.hypot(z); if (0.3..0.5).contains(&r) { let at = |i: i32, j: i32| s.a[(i + 26 * j) as usize]; round += (0.5 * (at(i, j).v + at(i, j - 1).v) * x - 0.5 * (at(i, j).u + at(i - 1, j).u) * z) / r; n += 1.0; } } } (round / n, (0..26).map(|i| { let c = &s.a[26 * 30 + i]; -c.v * c.h * D * 1000.0 }).sum::<f32>()) }; let (a, b) = (run(false), run(true)); println!("a pool that is only fed and drained turns at {:.3} m/s, {:.1} l/s go out; with the current of the map at {:.3}, {:.1} l/s", a.0, a.1, b.0, b.1); assert!(a.0.abs() < 0.01 && b.0.abs() < 0.16 && b.1 > a.1); }
/// push along x (mass times speed of every face), per density
fn push(s: &Sea) -> f64 { let mut p = 0.0; for j in 0..s.nz { for i in 0..s.nx { if s.at(i + 1, j).is_some() { p += (s.mass(i, j, i + 1, j).0 * s.a[s.at(i, j).unwrap()].u) as f64; } } } p }
/// over flat ground, without friction, nothing takes push away and nothing makes any: a stream in water that stands, and a hump of water that falls apart across it
#[test] fn push_is_kept() { let mut s = Sea::new(64, 64, |_, _| (-0.4, 0.0)); s.ring = true; s.smooth = true; s.back = Some(0.0); for j in 0..64 { for i in 0..64 { let q = (i as f32 * D - 2.5, j as f32 * D - 2.5); let k = s.at(i, j).unwrap(); s.pour(k, 0.06 * (-(q.0 * q.0 + q.1 * q.1) / 0.3).exp()); s.a[k].u = if (24..40).contains(&j) { 1.0 } else { 0.0 }; } } let a = push(&s); let mut most = 0.0f64; for _ in 0..1200 { s.step(); most = most.max((push(&s) / a - 1.0).abs()); } println!("ten seconds without friction: the push is at most {:.3} % off", most * 100.0); assert!(most < 1e-3); }
/// a dam bursts, no friction (Ritter 1892): at the dam 4/9 of the height, at 2/3 of sqrt(g h); 2 s later water 3 mm deep would be 5.83 m on (when the speed itself was carried it came 2.56 m)
#[test] fn a_dam_bursts() { let mut s = Sea::new(400, 3, |_, _| (0.0, 0.0)); s.smooth = true; s.back = Some(0.0); for k in 0..1200 { if k % 400 < 150 { s.pour(k, 0.3); } } for _ in 0..240 { s.step(); } let at = s.a[550]; let front = (0..400).filter(|i| s.a[(400 + i) as usize].h > 0.003).max().unwrap() as f32 * D - 12.0; println!("dam of 30 cm, after 2 s: at the dam {:.3} m (0.133) at {:.2} m/s (1.14), front {front:.2} m on (5.83)", at.h, at.u); assert!((at.h - 0.133).abs() < 0.007 && (at.u - 1.143).abs() < 0.06 && front > 4.0 && front < 5.83); }
/// How fast waves run up a steep bank: never faster than their own waves go in the pool, sqrt(g h), and never with more than carries them as high as they come (v v / 2g against what is left to climb)
#[test] fn steep_banks_are_climbed_at_a_real_speed() { for deg in [20.0f32, 30.0, 40.0] { let t = deg.to_radians().tan(); for high in [0.04, 0.10] { let mut s = bank(0, t, 0.0, high); let l: Vec<f32> = (0..720).map(|_| { s.step(); edge(&s, 0, 3) }).collect(); let top = l.iter().copied().fold(0.0, f32::max); let up = l.iter().position(|e| *e >= top).unwrap(); let v = fastest(&l[..=up.max(13)]); let own = (9.8f32 * (0.3 + high)).sqrt(); let over = (0..up.saturating_sub(12)).map(|k| { let v = (l[k + 12] - l[k]) / 0.1; v * v * (1.0 + t * t) / (19.6 * ((top - l[k]) * t).max(0.001)) }).fold(0.0, f32::max); println!("{deg:.0} degrees, wave of {:.0} cm: {:.1} cm high ({:.1} times itself), at most {v:.2} m/s = {:.2} of sqrt(g h); v v / 2g is at most {over:.2} of what is left to climb", high * 100.0, top * t * 100.0, top * t / high, v / own); assert!(v < own && over < 1.1); } } }
/// the lip on the card: the shader alone for ten seconds, and against the mirror (ALIKE=1)
#[test] fn a_film_brings_only_its_own_push_on_the_card() { if std::env::var("ALIKE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("forms").unwrap().source(); let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true); let p = ["shove", "heave"].map(|e| g.compute(&src, e).unwrap()); let n = (N * N) as usize; let st = wgpu::BufferUsages::STORAGE;
    for (film, fast, deep) in LIPS { { let mut s = lip(film, fast, deep); let (ox, oz) = ((N - s.nx) / 2, (N - s.nz) / 2); let place = |i: i32, j: i32| (i + ox + N * (j + oz)) as usize; let (mut a, mut b) = (vec![[0.0f32; 4]; n * 5], vec![[0.0f32, 0.0, 1.0, 0.0]; n]); for j in 0..s.nz { for i in 0..s.nx { let c = &s.a[s.at(i, j).unwrap()]; let k = place(i, j); b[k] = [c.b, c.r, 1.0, c.w]; a[k] = [c.x, c.u, c.v, 0.0]; a[k + n] = [0.0, 0.0, c.h, 0.0]; a[k + 2 * n] = [c.go[0], c.go[1], 0.0, 0.0]; } }
        let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [0, 0, 0, 1]; u.at = [0.0, DT, 0.0, 0.0]; u.body = [0.0, -50.0, 0.0, 0.24]; let (a, b, bed) = (g.buf(&a, st), g.zeros(n as u64 * 48, st), g.buf(&b, st)); let mut worst = 0.0f32; let mut apart = 0.0f32; let (mut level, mut other, mut low) = (0.0f32, 0.0f32, 9.0f32);
        for part in 0..12 { u.at[2] = part as f32; let ub = g.buf(&[u], wgpu::BufferUsages::UNIFORM); let bind = p.each_ref().map(|p| g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &[(0, &ub), (1, &a), (2, &b), (3, &bed)].map(|(i, b)| wgpu::BindGroupEntry { binding: i, resource: b.as_entire_binding() }) })); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); for _ in 0..100 { for i in 0..2 { c.set_pipeline(&p[i]); c.set_bind_group(1, &bind[i], &[]); c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } } } g.queue.submit([e.finish()]); let r = g.read(&a); let r: &[[f32; 4]] = bytemuck::cast_slice(&r); for _ in 0..100 { s.step(); }
            for j in 1..8 { for i in 0..160 { let c = &s.a[s.at(i, j).unwrap()]; let q = r[place(i, j)]; if part < 2 && i < 100 { apart = apart.max((r[place(i, j) + n][2] - c.h).abs()); } } }
            /* the pool has no way out here and fills, in the mirror as on the card: a cell is measured against the level of the pool, and that level against the mirror's */ if part >= 6 { let mid = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); v[v.len() / 2] }; let of = |f: &dyn Fn(i32, i32) -> f32| (1..8).flat_map(|j| (60..160).map(move |i| (i, j))).map(|(i, j)| f(i, j)).collect::<Vec<f32>>(); let mut v = of(&|i, j| r[place(i, j)][0]); let mut w = of(&|i, j| s.a[s.at(i, j).unwrap()].x); (level, other) = (mid(&mut v), mid(&mut w)); worst = worst.max(v[v.len() - 1] - level).max(level - v[0]); low = low.min(v[0]); } }
        println!("film of {:.0} cm at {fast} m/s into {deep} m, on {}{}: from 5 to 10 s no cell of the pool is more than {:.1} cm off its level, the lowest {:.1} cm over its rest; after 10 s it has filled by {:.1} cm (mirror {:.1}); in the first second and a half shader and mirror differ by {:.2} mm at most", film * 100.0, g.name, "", worst * 100.0, low * 100.0, level * 100.0, other * 100.0, apart * 1000.0); assert!(worst < 0.05 && low > -0.05 && (level - other).abs() < 0.01 && apart < 0.002, "{worst} {low} {level} {other} {apart}"); } } }
/// A notch one cell wide in the wall at the foot of a lip, with films falling into it from three sides, as in the cave at (40.44, -57.48): it is one water with the pool before it and must stand as high (ALIKE=1)
#[test] fn a_notch_stands_as_high_as_its_pool() { if std::env::var("ALIKE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("forms").unwrap().source(); let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true); let p = ["shove", "heave"].map(|e| g.compute(&src, e).unwrap()); let n = (N * N) as usize; let st = wgpu::BufferUsages::STORAGE; let mut worst = 0.0f32;
    for (along, across, slope) in [(1.3f32, 0.0f32, 0.0f32), (1.3, 0.0, 0.15), (2.4, 0.0, 0.15), (2.4, 1.6, 0.15), (3.0, 2.0, 0.25)] { let up = |i: i32| slope * (20 - i).max(0) as f32 * D; let s = Sea::new(60, 21, |i, j| if j == 0 || j == 20 { (2.5, 0.24) } else if i >= 21 { (-1.2, 0.24) } else if i == 20 && j == 10 { (-1.19, 0.47) } else { (0.30 + up(i), 0.48 + up(i)) }); let (ox, oz) = ((N - s.nx) / 2, (N - s.nz) / 2); let place = |i: i32, j: i32| (i + ox + N * (j + oz)) as usize; let (mut a, mut b) = (vec![[0.0f32; 4]; n * 5], vec![[0.0f32, 0.0, 1.0, 0.0]; n]);
        for j in 0..s.nz { for i in 0..s.nx { let c = &s.a[s.at(i, j).unwrap()]; let k = place(i, j); let film = i < 21 && !(i == 20 && j == 10); b[k] = [c.b, c.r, 1.0, c.w]; a[k] = [c.x, if film { along } else { 0.0 }, if film { across } else { 0.0 }, 0.0]; a[k + n] = [0.0, 0.0, c.h, 0.0]; if film { a[k + 2 * n] = [along, across, 0.0, 0.0]; } } } { /* it begins almost empty */ let k = place(20, 10); a[k][0] = -1.32; a[k + n][2] = 0.34; }
        let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [0, 0, 0, 1]; u.at = [0.0, DT, 0.0, 0.0]; u.body = [0.0, -50.0, 0.0, 0.24]; let (a, b, bed) = (g.buf(&a, st), g.zeros(n as u64 * 48, st), g.buf(&b, st)); let (mut sum, mut low, mut pool) = (0.0f32, 9.0f32, 0.0f32);
        for part in 0..40 { u.at[2] = part as f32 * 0.25; let ub = g.buf(&[u], wgpu::BufferUsages::UNIFORM); let bind = p.each_ref().map(|p| g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &[(0, &ub), (1, &a), (2, &b), (3, &bed)].map(|(i, b)| wgpu::BindGroupEntry { binding: i, resource: b.as_entire_binding() }) })); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); for _ in 0..30 { for i in 0..2 { c.set_pipeline(&p[i]); c.set_bind_group(1, &bind[i], &[]); c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } } } g.queue.submit([e.finish()]);
            if part >= 20 { let r = g.read(&a); let r: &[[f32; 4]] = bytemuck::cast_slice(&r); let is = 0.47 + r[place(20, 10)][0]; let mut v: Vec<f32> = (1..20).flat_map(|j| (25..59).map(move |i| (i, j))).map(|(i, j)| 0.24 + r[place(i, j)][0]).collect(); v.sort_by(f32::total_cmp); pool = v[v.len() / 2]; sum += (is - pool) / 20.0; low = low.min(is - pool); } }
        println!("films at {along}, {across} m/s on ground falling {slope}: from 5 to 10 s the notch stands {:.1} cm off its pool on the mean, at the lowest {:.1}; the pool at {pool:.2}", sum * 100.0, low * 100.0); worst = worst.max(-sum); } assert!(worst < 0.15, "{worst}"); }
/// the shader without the waves that stand in fast water by themselves (`stir`), which the mirror leaves out
#[test] fn alike() {
    if std::env::var("ALIKE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; println!("on {}", g.name); let own = crate::scenes::get("forms").unwrap().source(); let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true); let p = ["shove", "heave"].map(|e| g.compute(&src, e).unwrap());
    for (name, mut s) in [("rough bowl with a wave", { let mut s = bowl(); for j in 25..35 { for i in 25..35 { let k = s.at(i, j).unwrap(); s.pour(k, 0.08); s.a[k].m = [1.0, 0.5]; } } s }), ("bank", bank(2, 0.25, 0.0, 0.06)), ("ledge", bank(1, 0.0, 0.01, 0.06)), ("wild", { let mut s = Sea::new(40, 40, |i, j| (0.3 * rough(i, j), 0.2)); for (k, c) in s.a.iter_mut().enumerate() { c.u = 6.4 * rough(k as i32, 1) - 3.2; c.m = [1.0, 0.5]; } s }), ("current", { let mut s = bank(2, 0.25, 0.0, 0.03); for (k, c) in s.a.iter_mut().enumerate() { c.go = [0.05, 0.4, (k % 2) as f32]; if k % 4 == 1 { /* a roof in the water */ c.h *= 0.5; } } s })] {
        s.back = None; /* in the middle of the square, away from its rim; at rest far from everything, so that the shader's own waves (over 0.25 m/s) are small */ let (ox, oz) = ((N - s.nx) / 2, (N - s.nz) / 2); let n = (N * N) as usize; let (mut a, mut b) = (vec![[0.0f32; 4]; n * 5], vec![[0.0f32; 4]; n]); for j in 0..N { for i in 0..N { b[(i + N * j) as usize][2] = 1.0; } }
        for j in 0..s.nz { for i in 0..s.nx { let c = &s.a[s.at(i, j).unwrap()]; let k = (i + ox + N * (j + oz)) as usize; b[k][0] = c.b; b[k][1] = c.r; b[k][3] = c.w; a[k] = [c.x, c.u, c.v, 0.0]; a[k + n] = [c.m[0], c.m[1], c.h, 0.0]; a[k + 2 * n] = [c.go[0], c.go[1], c.go[2], 0.0]; } }
        let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [0, 0, 0, 1]; u.at = [0.0, DT, 0.0, 0.0]; u.body = [0.0, -50.0, 0.0, 0.24]; let st = wgpu::BufferUsages::STORAGE; let (ub, a, b, bed) = (g.buf(&[u], wgpu::BufferUsages::UNIFORM), g.buf(&a, st), g.zeros(n as u64 * 48, st), g.buf(&b, st)); let bind = p.each_ref().map(|p| g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &[(0, &ub), (1, &a), (2, &b), (3, &bed)].map(|(i, b)| wgpu::BindGroupEntry { binding: i, resource: b.as_entire_binding() }) }));
        let steps = 40; let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); for _ in 0..steps { for i in 0..2 { c.set_pipeline(&p[i]); c.set_bind_group(1, &bind[i], &[]); c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } } } g.queue.submit([e.finish()]); let r = g.read(&a); let r: &[[f32; 4]] = bytemuck::cast_slice(&r); let v = s.water(); for _ in 0..steps { s.step(); }
        let (mut dh, mut dm, mut all, mut most) = (0.0f32, 0.0f32, 0.0f64, 0.0f32); for j in 0..s.nz { for i in 0..s.nx { let c = &s.a[s.at(i, j).unwrap()]; let q = r[(i + ox + N * (j + oz)) as usize + n]; dh = dh.max((q[2] - c.h).abs()); dm = dm.max((q[0] - c.m[0]).abs()); all += q[2] as f64; most = most.max((c.x - land(c.r, c.b, c.w)).abs()); } } println!("{name}: after {steps} steps the shader's depth differs by at most {:.3} mm (the wave is {:.1} mm), its mud by {dm:.5}; its water {:.6} of the mirror's, {:.6} of the start", dh * 1000.0, most * 1000.0, all * (D * D) as f64 / s.water(), all * (D * D) as f64 / v); assert!(dh < 0.0003 && (all * (D * D) as f64 / s.water() - 1.0).abs() < 2e-5, "{name}");
    }
}
/// what a step costs on the card, all cells under water that moves (PACE=1; SHADERS=folder times other shaders)
#[test] fn pace() {
    if std::env::var("PACE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("caves").unwrap().source(); let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true); let n = (N * N) as usize; let st = wgpu::BufferUsages::STORAGE;
    let mut a = vec![[0.0f32; 4]; n * 7]; let mut b = vec![[0.0f32; 4]; n]; for j in 0..N { for i in 0..N { let k = (i + N * j) as usize; let y = -0.35 + 0.1 * rough(i, j); a[k] = [0.02 * rough(j, i), 0.6 * rough(i, j) - 0.3, 0.6 * rough(j, i) - 0.3, 0.0]; a[k + n] = [rough(i, j), 0.0, a[k][0] - y, 1.99]; b[k] = [y, 0.0, 1.0, 1.0]; } }
    let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [0, 0, 0, 1]; u.at = [0.0, DT, 0.0, 0.0]; u.body = [10.0, -0.3, 10.0, 0.24]; u.bvel = [1.0, 0.0, 0.0, 1.0]; u.rain[0] = std::env::var("MIXING").is_ok() as u32 as f32; let bufs = [g.buf(&[u], wgpu::BufferUsages::UNIFORM), g.buf(&a, st), g.zeros(n as u64 * 64, st), g.buf(&b, st)]; let wait = || { let _ = g.dev.poll(wgpu::PollType::wait_indefinitely()); };
    for e in ["shove", "heave"] { let p = g.compute(&src, e).unwrap(); let bind = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &std::array::from_fn::<_, 4, _>(|i| wgpu::BindGroupEntry { binding: i as u32, resource: bufs[i].as_entire_binding() }) }); let mut v: Vec<f32> = (0..15).map(|_| { wait(); let t = std::time::Instant::now(); let mut c = g.dev.create_command_encoder(&Default::default()); { let mut c = c.begin_compute_pass(&Default::default()); c.set_pipeline(&p); c.set_bind_group(1, &bind, &[]); for _ in 0..200 { c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } } g.queue.submit([c.finish()]); wait(); t.elapsed().as_secs_f32() * 1000.0 / 200.0 }).collect(); v.sort_by(f32::total_cmp); println!("{e}: {:.4} ms (best {:.4})", v[7], v[0]); }
}
/// what spreads and what is carried off come out of the same cell: together no more than it holds
#[test] fn spreading_makes_no_silt() { let mut s = Sea::new(9, 9, |_, _| (-0.5, 0.0)); s.back = Some(0.0); let k = s.at(4, 4).unwrap(); s.a[k].m = [1.0, 1.0]; for c in &mut s.a { c.u = 0.0; } let (w, n) = (s.at(3, 4).unwrap(), s.at(4, 3).unwrap()); s.a[k].u = 3.2; s.a[k].v = 3.2; s.a[w].u = -3.2; s.a[n].v = -3.2; let m = s.stuff(0); for _ in 0..3 { s.step(); assert!(s.stuff(0) <= m * 1.000001, "{}", s.stuff(0) / m); assert!(s.a.iter().all(|c| c.m[0] >= 0.0)); } println!("a cell that gives all it has: mud {:.6} of the start", s.stuff(0) / m); }
/// a stream goes on the way the map says: in a drowned tunnel, where somebody wades against it for ten seconds, and in the open, down a slope, for three minutes
#[test] fn a_stream_keeps_its_direction() {
    /* 1.6 m wide, and so narrow (48 cm) that whoever wades fills it and drives the water before them like a piston: there it may turn, but not for longer than they are at it */ for wide in [20, 6] { let nx = 120; let mut s = Sea::new(nx, wide + 2, |_, j| (if j == 0 || j == wide + 1 { 0.2 } else { -0.6 }, 0.0)); s.ring = true; for c in &mut s.a { c.go = [-0.35, 0.0, 1.0]; } let mean = |s: &Sea| s.a.iter().filter(|c| c.h > 0.1).map(|c| c.u).sum::<f32>() / s.a.iter().filter(|c| c.h > 0.1).count() as f32; for _ in 0..600 { s.step(); } let (mut most, mut back) = (f32::MIN, 0.0); let zero = mean(&s);
        for k in 0..21600 { s.legs = (k < 1200).then(|| ([(1.0 + k as f32 * DT * 0.8) % (nx as f32 * D), -0.6, (wide + 2) as f32 * 0.5 * D], [0.8, 0.0])); s.step(); let m = mean(&s); most = most.max(m); if m > -0.3 { back = (k - 1199) as f32 * DT; } } println!("drowned tunnel {:.2} m wide, map -0.35 m/s: {zero:.3}; at most {most:.3} while somebody wades against it for ten seconds; over -0.3 for {back:.1} s after they stop; {:.3} three minutes later", wide as f32 * D, mean(&s)); assert!((mean(&s) + 0.35).abs() < 0.01 && back < 2.0 && (wide < 10 || most < -0.1)); }
    let mut s = Sea::new(100, 16, |i, j| { let z = ((j as f32 - 7.5) * D).abs(); let y = -i as f32 * D * 0.01; (y + 0.02 * rough(i, j) + (z - 0.4).max(0.0) * 0.5, y + 0.13) }); for c in &mut s.a { if c.w > 0.9 { c.go = [0.5, 0.0, 0.0]; } } for _ in 0..1200 { s.step(); } let (mut lo, mut hi) = (f32::MAX, f32::MIN); for _ in 0..180 { for _ in 0..120 { s.step(); } let q = through(&s, 50); lo = lo.min(q); hi = hi.max(q); } println!("open stream, three minutes: between {lo:.1} and {hi:.1} l/s down its bed"); assert!(lo > 0.0 && hi / lo < 1.02);
}
/// each drop lands once, whatever the pictures cut out of time, and `next_landing` lies after the moment it is asked for
#[test] fn every_drop_lands_once() { use crate::plan::*; for (period, phase, h, dt) in [(1.6f32, 0.0f32, 4.905f32, 0.02f32), (2.0, 0.37, 3.0, 1.0 / 60.0), (7.3, 0.9, 11.0, 0.1), (0.7, 0.5, 1.2, 1.0 / 144.0)] { let d = Drip { tip: glam::Vec3::Y * h, floor: glam::Vec3::NEG_Y, bare: Lands::Rock, land: glam::Vec3::ZERO, on: Lands::Deep, depth: 1.0, period, phase, size: 1.0, seed: 0 }; for from in [0.0f32, 3000.0] { let (mut t, mut last, mut n) = (from, f32::MIN, 0); while t < from + 300.0 { let was = t; t += dt; let l = d.next_landing(was); assert!(l > was); if l <= t { assert!(l - last > period * 0.9, "{l} {last}"); last = l; n += 1; } } let want = (t - from) / period; assert!((n as f32 - want).abs() <= 1.01, "{n} drops, {want} expected"); } } assert!({ let d = Drip { tip: glam::Vec3::Y * 4.905, floor: glam::Vec3::NEG_Y, bare: Lands::Rock, land: glam::Vec3::ZERO, on: Lands::Deep, depth: 1.0, period: 1.6, phase: 0.0, size: 1.0, seed: 0 }; d.next_landing(2.6) > 2.6 }); }
/// what the plan says about the current arrives in the water: the shader's own way of finding the water over a place and what it says there (ALIKE=1)
#[test] fn the_current_arrives() {
    if std::env::var("ALIKE").is_err() { return; } use crate::plan::*; use glam::*; let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("forms").unwrap().source(); let probe = "\n@compute @workgroup_size(8, 8) fn probe(@builtin(global_invocation_id) g: vec3u) { let c = flowCellOf(g); let r = courseRest(0,(vec2f(c) + 0.5) * WD); wsa[wvAt(c)] = vec4f(r, 0.0, 0.0); wsa[wvAt(c) + DRIFT] = driftAt(); }\n"; let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true) + probe; let p = g.compute(&src, "probe").unwrap(); let st = wgpu::BufferUsages::STORAGE;
    /* twelve cells of 25 cm along x and z: water in the middle under open air (x 4 to 7) and under rock (x 8, 9), round it only a height, at the edge nothing */ let e = 12usize; let mut cells = vec![0u32; e * e]; let mut go = vec![0u32; e * e]; for z in 1..11 { for x in 1..11 { let wet = (4..10).contains(&x) && (3..9).contains(&z); cells[x + e * z] = wet_cell(0.0, 0.5, x < 8, 0.0, wet); if wet { go[x + e * z] = current(vec2(1.0, -0.5), 0.0); } } } cells.extend(go);
    let w = Water { lo: vec3(2.0, -1.0, 3.0), level: 0.5, hi: vec3(5.0, 0.5, 6.0), murk: 0.1, tint: Vec3::ONE, flow: 0.0, mask: [1, e as u32, e as u32, 0] }; let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [0, 0, 0, 1]; u.at = [0.5, DT, 0.0, 1.0]; let fld: [[u32; 4]; 5] = [[0; 4], [0; 4], [0, 0, 1, 0], [0; 4], [0; 4]]; let n = (N * N) as usize; let a = g.zeros(n as u64 * 64, st);
    let (f, idx, ws, ub) = (g.buf(&fld, wgpu::BufferUsages::UNIFORM), g.buf(&cells, st), g.buf(&[w], st), g.buf(&[u], wgpu::BufferUsages::UNIFORM)); let b0 = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[(0, &f), (3, &idx), (5, &ws)].map(|(i, b)| wgpu::BindGroupEntry { binding: i, resource: b.as_entire_binding() }) }); let b1 = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &[(0, &ub), (1, &a)].map(|(i, b)| wgpu::BindGroupEntry { binding: i, resource: b.as_entire_binding() }) });
    let mut c = g.dev.create_command_encoder(&Default::default()); { let mut c = c.begin_compute_pass(&Default::default()); c.set_pipeline(&p); c.set_bind_group(0, &b0, &[]); c.set_bind_group(1, &b1, &[]); c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } g.queue.submit([c.finish()]); let r = g.read(&a); let r: &[[f32; 4]] = bytemuck::cast_slice(&r); let at = |x: f32, z: f32| { let k = ((x / D) as i32 + N * (z / D) as i32) as usize; (r[k], r[k + 2 * n]) }; let place = |x: i32, z: i32| (2.0 + (x as f32 + 0.5) * 0.25, 3.0 + (z as f32 + 0.5) * 0.25);
    for (x, z, rest, goes) in [(5, 5, 1.0, [1.0, -0.5, 0.0]), (8, 5, 1.0, [1.0, -0.5, 1.0]), (3, 5, 1.0, [0.0, 0.0, 0.0]), (1, 5, 0.75, [0.0; 3]), (0, 5, 0.0, [0.0; 3])] { let (px, pz) = place(x, z); let (q, d) = at(px, pz); println!("cell {x},{z}: kind {:.2} (1 water, 0.75 land), current {:.3} {:.3}, under rock {}", q[1], d[0], d[1], d[2]); assert!((q[1] - rest).abs() < 1e-6 && (0..2).all(|i| (d[i] - goes[i]).abs() < 1e-5), "cell {x},{z}: {q:?} {d:?}"); if rest == 1.0 && goes[0] > 0.0 { assert_eq!(d[2], goes[2]); } }
}
/// one water in every place: the simulation is built for each of them, from its own solids
#[test] fn water_moves_in_every_place() { use wgpu::naga::{front::wgsl, valid::*};
    let all: Vec<_> = crate::scenes::all().into_iter().filter(|s| !crate::scenes::BENCHES.contains(&s.id())).collect(); assert!(all.iter().any(|s| s.id() == "complex"));
    for s in all { let src = crate::gpu::compose("flow", &s.source(), &["@", "field.wgsl", "wave.wgsl", "flow.wgsl", "parcels.wgsl", "strands.wgsl"], s.bodies()); let m = wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}: {}", s.id(), e.emit_to_string(&src))); if let Err(e) = Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&m) { panic!("{}: {e:?}", s.id()); } }
}
/// the square goes one cell on and comes back before the ground is looked at again: the strip that was out holds what it held (ALIKE=1)
#[test] fn a_strip_comes_back_full() {
    if std::env::var("ALIKE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("forms").unwrap().source(); let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true); let p = ["shove", "heave"].map(|e| g.compute(&src, e).unwrap()); let n = (N * N) as usize; let st = wgpu::BufferUsages::STORAGE;
    let mut a = vec![[0.0f32; 4]; n * 5]; for k in 0..n { a[k + n] = [0.4, 0.2, 1.0, 1.99]; } let bed = vec![[-1.0f32, 0.0, 1.0, 1.0]; n]; let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.at = [0.0, DT, 0.0, 0.0]; u.body = [0.0, -50.0, 0.0, 0.24]; let (a, b, bed) = (g.buf(&a, st), g.zeros(n as u64 * 48, st), g.buf(&bed, st));
    for x in [1, 1, 0] { u.org = [x, 0, 0, 1]; let ub = g.buf(&[u], wgpu::BufferUsages::UNIFORM); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); for p in &p { let bind = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &[(0, &ub), (1, &a), (2, &b), (3, &bed)].map(|(i, b)| wgpu::BindGroupEntry { binding: i, resource: b.as_entire_binding() }) }); c.set_pipeline(p); c.set_bind_group(1, &bind, &[]); c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } } g.queue.submit([e.finish()]); }
    let r = g.read(&a); let r: &[[f32; 4]] = bytemuck::cast_slice(&r); let (mut lo, mut hi) = (f32::MAX, 0.0f32); for j in 0..N { let d = r[(N * j) as usize + n][2]; lo = lo.min(d); hi = hi.max(d); } println!("the strip that was out: between {lo:.4} and {hi:.4} m deep (1 m before)"); assert!(lo > 0.97 && hi < 1.03);
}
/// a shore that murky water keeps running up on and seeping into: the film on it is never murkier than the water it came from
#[test] fn no_mud_piles_up_on_the_shore() { let mut s = Sea::new(60, 8, |i, _| (if i < 40 { -0.3 } else { -0.3 + (i - 40) as f32 * D * 0.4 }, 0.0)); for c in &mut s.a { c.m[0] = c.h * 2.0; } let mut most = 0.0f32; for k in 0..7200 { for j in 0..8 { for i in 0..10 { let c = s.at(i, j).unwrap(); s.a[c].u = 0.35 * (k as f32 * DT * 3.0).sin(); } } s.step(); if k % 120 == 0 { most = most.max(s.a.iter().filter(|c| c.h > 0.003).map(|c| c.m[0] / c.h).fold(0.0, f32::max)); } } println!("murky water (2 per m) laps at a shore for a minute: the film at most {most:.2} per m"); assert!(most < 2.3); }
/// the real thing in a cave made for it: solids, the plan of its waters, and `Flow` as the game runs it (ALIKE=1)
struct Cave { plan: crate::plan::Plan, g: crate::gpu::Gpu, f: super::Flow, field: wgpu::BindGroup, w: Vec<crate::plan::Water>, wb: wgpu::Buffer, time: f32, feet: glam::Vec3 }
impl Cave {
    fn new(prims: Vec<crate::plan::Prim>, w: Vec<crate::plan::Water>, cells: &[Vec<u32>]) -> Option<Cave> {
        Self::with_ground(prims,w,cells,None)
    }
    fn with_ground(prims: Vec<crate::plan::Prim>, mut w: Vec<crate::plan::Water>, cells: &[Vec<u32>], ground: Option<&str>) -> Option<Cave> {
        if std::env::var("ALIKE").is_err() { return None; } use crate::plan::*; use glam::*; let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; /* a scene without broad shapes of its own, and mud on every floor */ let own = crate::scenes::get("pools").unwrap().source(); let of = "fn scene_bed(p: vec3f, h: Hit) -> u32 { return 0u; }"; assert!(own.contains(of)); let src = crate::gpu::compose("flow", &own.replace(of, "fn scene_bed(p: vec3f, h: Hit) -> u32 { return 1u; }"), &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], false);
        let src = match ground {
            None => src,
            Some(field) => src.replace("fn map(p: vec3f) -> Hit {", &format!("{field}\nfn fullScene(p: vec3f) -> Hit {{")),
        };
        let mut p = Plan { prims, ..Default::default() }; let a = Aabb { lo: vec3(-18.0, -4.0, -18.0), hi: vec3(18.0, 10.0, 18.0) }; p.finish(&a); let grid = crate::grid::Grid::build(&p.prims, &a); let mut idx = grid.idx.clone(); for (w, c) in w.iter_mut().zip(cells) { w.mask[0] = idx.len() as u32 + 1; idx.extend(c); }
        let fld: [[u32; 4]; 5] = [[grid.org[0] as u32, grid.org[1] as u32, grid.org[2] as u32, 0], [grid.dim[0], grid.dim[1], grid.dim[2], 1], [p.prims.len() as u32, 0, w.len() as u32, 0], [0; 4], [0; 4]]; let st = wgpu::BufferUsages::STORAGE; let bufs = [(0u32, g.buf(&fld, wgpu::BufferUsages::UNIFORM)), (1, g.buf(&p.prims, st)), (2, g.buf(&grid.cells, st)), (3, g.buf(&idx, st)), (5, g.buf(&w, st | wgpu::BufferUsages::COPY_DST))];
        let en: Vec<_> = bufs.iter().map(|b| wgpu::BindGroupLayoutEntry { binding: b.0, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: if b.0 == 0 { wgpu::BufferBindingType::Uniform } else { wgpu::BufferBindingType::Storage { read_only: true } }, has_dynamic_offset: false, min_binding_size: None }, count: None }).collect(); let l = g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &en }); let field = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &l, entries: &bufs.iter().map(|b| wgpu::BindGroupEntry { binding: b.0, resource: b.1.as_entire_binding() }).collect::<Vec<_>>() });
        let m = g.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) }); let f = super::Flow::new(&g, &m, &l, true); let wb = bufs.into_iter().last().unwrap().1; p.marks = idx;
        p.waters = w.clone();
        Some(Cave { plan: p, g, f, field, w, wb, time: 10.0, feet: Vec3::ZERO }) }
    /// one picture: the walker goes at `v` if they go
    fn go(&mut self, dt: f32, v: Option<glam::Vec3>, more: u32) { use glam::*; self.time += dt; if let Some(v) = v { self.feet += v * dt; } self.f.legs = super::Legs { feet: self.feet, vel: v.unwrap_or(Vec3::ZERO), wet: v.is_some() }; /* as Engine::begin does */ self.f.hear(); self.g.queue.write_buffer(&self.wb, 0, bytemuck::cast_slice(&self.w)); self.plan.waters.clone_from(&self.w); self.f.go(&self.g, None, &self.field, &self.plan, true, self.feet + Vec3::Y * 1.6, (Vec3::ZERO, 0.0, Vec3::X), None, dt, self.time, more); let _ = self.g.dev.poll(wgpu::PollType::wait_indefinitely()); }
    /// what lies in each cell of the square: x and z of its middle, its bed (ground, rest, key, kind), its water, its silt and depth
    fn look(&self) -> Vec<([f32; 2], [f32; 4], [f32; 4], [f32; 4])> { let (a, b) = (self.g.read(&self.f.a), self.g.read(&self.f.bed)); let (a, b): (&[[f32; 4]], &[[f32; 4]]) = (bytemuck::cast_slice(&a), bytemuck::cast_slice(&b)); let n = (N*N) as usize;
        let pages: &[super::pages::Page] = bytemuck::cast_slice(&b[n..]);
        let mut out = Vec::new();
        for (slot,page) in pages.iter().enumerate() {
            if page.water<0 {continue;}
            for local in 0..256 {
                let k = 256*slot+local;
                if b[k][3]<0.5 {continue;}
                let x = page.origin[0]+(local%16) as i32;
                let z = page.origin[1]+(local/16) as i32;
                out.push(([(x as f32+0.5)*D,(z as f32+0.5)*D],b[k],a[k],a[k+n]));
            }
        }
        out
    }
}
/// a sheet of water over x -16 to 16 and z -4 to 4 whose cells `f` knows by their middle: how deep, whether one sees its surface
fn sheet(level: f32, low: f32, f: impl Fn(f32, f32) -> Option<(f32, bool)>, go: glam::Vec2) -> (crate::plan::Water, Vec<u32>) { use crate::plan::*; use glam::*; let (nx, nz) = (128usize, 32usize); let mut c = vec![0u32; nx * nz]; let mut v = vec![0u32; nx * nz]; for z in 0..nz { for x in 0..nx { let q = f(-16.0 + (x as f32 + 0.5) * WET, -4.0 + (z as f32 + 0.5) * WET); c[x + nx * z] = match q { Some((d, o)) => wet_cell(0.0, d, o, 0.0, true), None => wet_cell(0.0, 0.0, false, 0.0, false) }; if q.is_some() { v[x + nx * z] = current(go, 0.0); } } } c.extend(v); (Water { lo: vec3(-16.0, low - 0.2, -4.0), level, hi: vec3(16.0, level + 0.02, 4.0), murk: 0.1, tint: Vec3::ONE, flow: 0.0, mask: [0, nx as u32, nz as u32, 0] }, c) }
fn hollow(lo: glam::Vec3, hi: glam::Vec3) -> crate::plan::Prim { crate::plan::Prim::cuboid((lo + hi) * 0.5, glam::Quat::IDENTITY, (hi - lo) * 0.5, 0.0).mat(1).carve() }
/// a passage that is quite under water: floor 0, roof 1, water level 2, with a shaft where one sees the surface. It begins at x = 8, and is full there too, though nothing comes from beyond. Its ground is found, its current runs, whoever walks there feels it and stirs up mud, and the current takes that along. The same when it is a flood that stands there, at half its height
#[test] fn a_drowned_passage_runs() { use glam::*; for flood in [false, true] {
    let rock = vec![hollow(vec3(-15.0, 0.0, -0.8), vec3(8.0, 1.0, 0.8)), hollow(vec3(4.0, 0.0, -0.8), vec3(6.0, 4.0, 0.8))]; let at = |d: f32| move |x: f32, z: f32| (z.abs() < 0.8 && x > -15.0 && x < 8.0).then_some((d, (4.0..6.0).contains(&x))); let go = vec2(-0.35, 0.0);
    let (w, c) = if flood { /* at its highest 3 m deep, 1.5 m over the everyday; now it has risen by half a metre */ let (mut w, c) = sheet(3.0, 0.0, |x, z| at(0.55)(x, z), go); w.level = 1.5; w.mask[3] = crate::plan::HIGH | 1; w.surge(0.5, 0.0); (w, c) } else { sheet(2.0, 0.0, at(2.0), go) }; let Some(mut s) = Cave::new(rock, vec![w], &[c]) else { return }; s.go(1.0 / 60.0, None, 1200); for _ in 0..120 { s.go(1.0 / 60.0, None, 0); }
    let see = |s: &Cave| s.look().into_iter().filter(|c| c.0[0].abs() < 7.95 && c.0[1].abs() < 0.77).collect::<Vec<_>>(); let v = see(&s); let bad = v.iter().filter(|c| c.1[0].abs() > 0.01).count(); let far = |shaft: bool| v.iter().filter(|c| (4.0..6.0).contains(&c.0[0]) == shaft).map(|c| c.3[2]).fold((9.0f32, 0.0f32), |a, d| (a.0.min(d), a.1.max(d))); let (deep, open) = (far(false), far(true)); let mean = v.iter().map(|c| c.2[1]).sum::<f32>() / v.len() as f32; let f = s.f.felt; println!("drowned passage{}: {} cells, {bad} without their ground, {:.3} to {:.3} m of water in it, in the shaft {:.3} to {:.3}, current {mean:.3} m/s (map -0.35), felt {f:?}", if flood { " in a flood" } else { "" }, v.len(), deep.0, deep.1, open.0, open.1);
    /* a metre up to the roof, though the level is two metres up */ assert!(bad == 0 && deep.0 > 0.97 && deep.1 < 1.03 && open.0 > 1.8 && open.1 < 2.2); assert!((mean + 0.35).abs() < 0.03, "{mean}"); let f = f.expect("nothing is felt there"); assert!((f.level - 2.0).abs() < 0.05 && (f.vel - go).length() < 0.05 && (f.deep - 2.0).abs() < 0.1); /* the walls of it are closed */ assert!(s.look().iter().filter(|c| c.0[1].abs() > 0.9).all(|c| c.3[2] == 0.0));
    let cloud = |s: &Cave| { let v = s.look(); let m: f32 = v.iter().map(|c| c.3[0]).sum(); (m * D * D, v.iter().map(|c| c.3[0] * c.0[0]).sum::<f32>() / m.max(1e-9)) }; s.feet = vec3(-0.5, 0.0, 0.0); for _ in 0..60 { s.go(1.0 / 60.0, Some(vec3(1.2, 0.0, 0.0)), 0); } let a = cloud(&s); for _ in 0..240 { s.go(1.0 / 60.0, None, 0); } let b = cloud(&s); println!("  walked against it for a second: mud {:.4} m2 at x {:.2}, four seconds later {:.4} at {:.2}", a.0, a.1, b.0, b.1); assert!(a.0 > 0.01 && b.0 > a.0 * 0.95 && b.0 <= a.0 * 1.001 && (b.1 - a.1 + 1.4).abs() < 0.35, "{a:?} {b:?}"); } }
/// A rising upper pool keeps its mud while the passage beneath stays clear.
#[test] fn storeys_do_not_mix() { use glam::*; for drowned in [false, true] { let r = |x: f32, z: f32| x.abs() < 6.0 && z.abs() < 3.0; let rock = vec![hollow(vec3(-6.0, 0.0, -3.0), vec3(6.0, 2.0, 3.0)), hollow(vec3(-6.0, 3.0, -3.0), vec3(6.0, 5.5, 3.0))]; let low = if drowned { 3.4 } else { 0.4 }; let (a, b) = (sheet(3.4, 3.0, |x, z| r(x, z).then_some((0.4, true)), Vec2::ZERO), sheet(low, 0.0, |x, z| r(x, z).then_some((low, !drowned)), Vec2::ZERO));
    let Some(mut s) = Cave::new(rock, vec![a.0, b.0], &[a.1, b.1]) else { return }; s.feet = vec3(-1.0, 3.0, 0.0); s.go(1.0 / 60.0, None, 1); for _ in 0..90 { s.go(1.0 / 60.0, Some(vec3(1.2, 0.0, 0.0)), 0); } let inside = |c: &&([f32; 2], [f32; 4], [f32; 4], [f32; 4])| c.0[0].abs() < 5.8 && c.0[1].abs() < 2.8 && c.1[0] > 2.5; let v = s.look(); let mud = v.iter().map(|c| c.3[0]).sum::<f32>() * D * D; assert!(mud > 0.05 && v.iter().filter(inside).all(|c| (c.1[0] - 3.0).abs() < 0.01), "{mud}");
    /* the flood: 24 cm in four seconds, sixty times as fast as they come */ if !drowned { for _ in 0..240 { s.w[0].level += 0.001; s.w[0].hi.y += 0.001; s.go(1.0 / 60.0, None, 0); } let v = s.look(); let now = v.iter().map(|c| c.3[0]).sum::<f32>() * D * D; let d = v.iter().filter(inside).map(|c| c.3[2]).fold((9.0f32, 0.0f32), |a, d| (a.0.min(d), a.1.max(d))); println!("mud {mud:.4} m2 in the upper pool; it rises by 24 cm: {now:.4}, depth {:.3} to {:.3}", d.0, d.1); assert!(now > mud * 0.97 && now <= mud * 1.0001); assert!(d.0 > 0.42 && d.1 < 0.66); }
    s.feet.y=0.0;
    s.go(1.0/60.0,None,0);
    let cells=s.look();
    let lower:Vec<_>=cells.iter().filter(|c| c.0[0].abs()<5.8 && c.0[1].abs()<2.8 && c.1[0]<1.0).collect();
    assert!(!lower.is_empty());
    for c in lower {
        assert!(c.3[0]+c.3[1]==0.0 && c.2[1].hypot(c.2[2])<1e-3);
        assert!((c.3[2]-low.min(2.0)).abs()<0.006);
    }
    assert!(cells.iter().filter(inside).any(|c| c.3[0]>0.0));
} }
/// Both storeys at once, across x=z=0 (a four-page corner).
/// The eye crosses a page boundary and back without moving the water.
#[test]
fn still_rims_and_two_storeys() {
    use glam::*;
    let room = |y| hollow(vec3(-3.0,y,-2.0),vec3(3.0,y+2.0,2.0));
    let pool = |y| sheet(y+0.4,y,|x,z| (x.abs()<3.0 && z.abs()<2.0).then_some((0.4,true)),Vec2::ZERO);
    let (a,b) = (pool(3.0),pool(0.0));
    // Exact interior distance of the two rectangular rooms. Keep the
    // production ground search, including walls, drying and slot reuse.
    // Compiling the whole scene traversal here stalls the software driver.
    let field = r#"fn map(p: vec3f) -> Hit {
        var h: Hit;
        let head = max(1.0-abs(p.y-1.0),1.0-abs(p.y-4.0));
        h.d = min(head,min(3.0-abs(p.x),2.0-abs(p.z)));
        return h;
    }"#;
    let Some(mut s) = Cave::with_ground(vec![room(0.0),room(3.0)],vec![a.0,b.0],&[a.1,b.1], Some(field)) else {return};
    let mass = |s:&Cave| {
        let mut litres = [0.0f64;2];
        for (_,bed,_,m) in s.look() {
            litres[(bed[1]>2.0) as usize] += m[2] as f64 * (D*D*1000.0) as f64;
        }
        litres
    };
    s.go(0.025,None,1);
    let initial = mass(&s);
    eprintln!("Initial litres {initial:?}");
    for x in [1.4,9.0,0.0] {
        s.feet.x = x;
        s.go(0.025,None,0);
        assert!(s.look().iter().all(|(_,_,a,m)| m[2]<0.001 || a[0].abs()+a[1].abs()+a[2].abs()<0.0001));
    }
    for (a,b) in initial.into_iter().zip(mass(&s)) {
        assert!(a>8000.0 && (a-b).abs()<0.001*a,"{a} -> {b}");
    }
    for y in [0.4,3.4] {
        s.f.drops.push((vec3(-0.04,y,-0.04),0.00001,4.0,s.time));
    }
    s.go(0.05,None,0);
    let mut moving = [false;2];
    for (p,bed,a,m) in s.look() {
        if p[0]>0.0 && p[1]>0.0 && m[2]>0.1 && a[0].abs()>1e-7 {
            moving[(bed[1]>2.0) as usize] = true;
        }
    }
    eprintln!("Waves across the corner {moving:?}");
    assert_eq!(moving,[true,true]);
    for (a,b) in initial.into_iter().zip(mass(&s)) {
        assert!((b-a-0.01).abs()<0.001,"{a} -> {b}");
    }
}
/// Under rock mud is mixed into the water that stands between ground and roof, wherever its level would be in the open: a metre high under six metres of level. It goes with the current as fast as that, sinks as in a metre of water, and at the mouth of the passage into a pool none is lost
#[test] fn mud_under_rock_fills_the_passage() {
    let mean = |s: &Sea| { let m: f32 = s.a.iter().map(|c| c.m[0]).sum(); (0..s.a.len()).map(|k| s.a[k].m[0] * (k as i32 % s.nx) as f32 * D).sum::<f32>() / m }; let tube = |pool: bool| { let mut s = Sea::new(200, 14, |_, j| (if j == 0 || j == 13 { 0.2 } else { -6.0 }, 0.0)); for (k, c) in s.a.iter_mut().enumerate() { let lid = !pool || k as i32 % 200 >= 80; if c.b < 0.0 { c.go = [-0.35, 0.0, lid as i32 as f32]; if lid { c.h = 1.0; } c.u = -0.35; } } s };
    let mut s = tube(false); for c in &mut s.a { if c.b < 0.0 { c.u = -0.35; } } for j in 1..13 { for i in 150..160 { let k = s.at(i, j).unwrap(); s.a[k].m = [2.0, 0.0]; } } let (x, m) = (mean(&s), s.stuff(0)); for _ in 0..1200 { s.step(); } let v = (mean(&s) - x) / 10.0; let top = s.a.iter().filter(|c| c.h > 0.1).map(|c| c.h).fold(0.0, f32::max); println!("passage a metre high, level 6 m over its ground: the cloud goes at {v:.3} m/s (current -0.35), {:.5} of it left after 10 s, water {top} m", s.stuff(0) / m); assert!((v + 0.35).abs() < 0.02 && top == 1.0 && s.stuff(0) / m > 0.99 && s.stuff(0) / m <= 1.00001);
    /* what hangs still sinks as in a metre of water */ let mut s = tube(false); for c in &mut s.a { c.go[0] = 0.0; c.u = 0.0; if c.b < 0.0 { c.m = [1.0, 1.0]; } } let m = s.stuff(1); for _ in 0..3600 { s.step(); } let left = s.stuff(1) / m; println!("  sand in it, 30 s: {left:.4} left (a metre: {:.4}, six metres: {:.4})", (-0.6f64).exp(), (-0.1f64).exp()); assert!((left - (-0.6f64).exp()).abs() < 0.01);
    /* out of its mouth into a pool of six metres */ let mut s = tube(true); for j in 1..13 { for i in 90..100 { let k = s.at(i, j).unwrap(); s.a[k].m = [2.0, 0.0]; } } let m = s.stuff(0); for _ in 0..1200 { s.step(); } let out = (0..s.a.len()).filter(|k| *k as i32 % 200 < 80).map(|k| s.a[k].m[0] as f64).sum::<f64>() * (D * D) as f64; println!("  through its mouth into a pool: {:.5} there after 10 s, {:.3} of it in the pool", s.stuff(0) / m, out / m); assert!((0.99..1.00001).contains(&(s.stuff(0) / m)) && out / m > 0.8);
}
/// The square holds one water for each cell. A sight line through an upper pool asks over cells that hold the lower one, with mud in it: that is not in its water, nor are the rings on it (ALIKE=1)
#[test] fn each_storey_has_its_own_mud() { if std::env::var("ALIKE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("forms").unwrap().source(); let probe = "\n@compute @workgroup_size(8, 8) fn probe(@builtin(global_invocation_id) g: vec3u) { let q = vec2f(g.xy) * 0.04 + 7.68; let k = wvAt(vec2i(g.xy)); wsb[k] = vec4f(siltAt(vec3f(q.x, -0.2, q.y)), siltAt(vec3f(q.x, -2.5, q.y))); let w = waveAt(q); wsb[k + SILT] = vec4f(select(vec2f(0), w.g, abs(w.rest)<0.3),select(vec2f(0),w.g,abs(w.rest+2.0)<0.3)); }\n"; let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true) + probe; let p = g.compute(&src, "probe").unwrap(); let st = wgpu::BufferUsages::STORAGE; let n = (N * N) as usize;
    /* x below 10.24 m: the lower pool, level -2, a metre deep, murk 5 per m; beyond it the upper one, level 0, half a metre deep, clear */ let mut a = vec![[0.0f32; 4]; n * 5]; let mut b = vec![[0.0f32; 4]; n]; for k in 0..n { let low = (k as i32 % N) < N / 2; if low { a[k][0] = 0.01 * (k % 2) as f32; } b[k] = if low { [-3.0, -2.0, 1.0, 1.0] } else { [-0.5, 0.0, 1.0, 1.0] }; a[k + n] = if low { [4.0, 1.0, 1.0, 0.0] } else { [0.0, 0.0, 0.5, 0.0] }; }
    let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [0, 0, 0, 1]; u.at = [0.0, DT, 2.0, 0.0];  let bufs = [g.buf(&[u], wgpu::BufferUsages::UNIFORM), g.buf(&a, st), g.zeros(n as u64 * 48, st), g.buf(&b, st)]; let bind = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &std::array::from_fn::<_, 4, _>(|i| wgpu::BindGroupEntry { binding: i as u32, resource: bufs[i].as_entire_binding() }) }); let mut c = g.dev.create_command_encoder(&Default::default()); { let mut c = c.begin_compute_pass(&Default::default()); c.set_pipeline(&p); c.set_bind_group(1, &bind, &[]); c.dispatch_workgroups(16, 16, 1); } g.queue.submit([c.finish()]); let r = g.read(&bufs[2]); let r: &[[f32; 4]] = bytemuck::cast_slice(&r);
    let (mut up, mut low, mut off, mut rings) = (0.0f32, 0.0f32, 0.0f32, [0.0f32; 2]); for z in 0..128 { for x in 0..128 { let k = x + 256 * z; let v = r[k]; up = up.max(v[0] + v[1]); low = low.max(v[2] + v[3]); if (x as f32) < 62.0 { off = off.max((v[2] - 4.0).abs() + (v[3] - 1.0).abs()); } let w = r[k + n]; rings[0] = rings[0].max(w[0].hypot(w[1])); rings[1] = rings[1].max(w[2].hypot(w[3])); } } println!("asked in the upper pool: murk at most {up:.5}; in the lower {low:.5}, off by {off:.6}; surface slope on the upper {:.5}, on the lower {:.5}", rings[0], rings[1]); assert!(up == 0.0 && (low - 5.0).abs() < 1e-3 && off < 1e-3 && rings[0] == 0.0 && rings[1] > 1e-3);
}
/// One surface for the eye and for the picture: a stream that falls by 20 cm from one cell of the plan to the next, and more gently elsewhere. What the processor knows at once (`over`) is what the waves of the card lie on, and with what the card tells of them it is the surface that is drawn, also while a wave runs over it (ALIKE=1)
#[test] fn the_eye_finds_the_drawn_surface() { use crate::plan::*; use glam::*; let (mut w, mut c) = sheet(1.0, 0.0, |x, z| (x.abs() < 10.0 && z.abs() < 2.5).then_some((1.0, true)), Vec2::ZERO); let high = |x: f32| -0.02 * (x + 16.0) - if x > 0.0 { 0.2 } else { 0.0 }; for k in 0..128 * 32 { let x = -16.0 + ((k % 128) as f32 + 0.5) * WET; let wet = c[k] >> 25 & 1 == 1; c[k] = wet_cell(high(x), 1.0 + high(x), wet, 0.0, wet); } w.mask[3] = slopes(0.84, 0.8); let mut on = w; on.mask[0] = 1; let marks = c.clone();
    let Some(mut s) = Cave::new(vec![hollow(vec3(-10.0, 0.0, -2.5), vec3(10.0, 3.0, 2.5))], vec![w], &[c]) else { return }; let (mut still, mut all, mut most, mut step) = (0.0f32, 0.0f32, 0.0f32, 0.0f32); s.go(1.0 / 60.0, None, 1);
    for i in 0..60 { let x = -0.6 + i as f32 * 0.021; s.feet = vec3(x, 0.0, 0.3); if i == 20 { s.f.splash = super::Splash { at: vec3(0.5, 0.7, 0.3), when: s.time, force: 1.0 }; } s.go(1.0 / 60.0, None, 0); s.go(1.0 / 6000.0, None, 0); s.go(1.0 / 6000.0, None, 0); let rest = on.over(&marks, x, 0.3).unwrap().0; let lens = s.f.lens.map(|l| (l.1, l.2)).expect("the card finds no water there"); let top = super::stands(rest, Some(lens)); let v = s.look(); let near = v.iter().min_by(|a, b| (a.0[0] - x).hypot(a.0[1] - 0.3).total_cmp(&(b.0[0] - x).hypot(b.0[1] - 0.3))).unwrap(); let drawn = near.1[1] + near.2[0]; still = still.max((lens.0 - rest).abs()); all = all.max((top - (lens.0 + lens.1)).abs()); most = most.max(lens.1.abs()); step = step.max((top - drawn).abs()); let one = 1.0 + ((marks[((x + 16.0) / WET) as usize + 128 * 17] & 0xffff) as f32 - 32768.0) * 0.001; if i % 10 == 0 { println!("  x {x:.2}: at rest {rest:.3} (that cell alone {one:.3}, the card {:.3}), now {top:.3}, drawn {:.3}", lens.0, lens.0 + lens.1); } } println!("at rest the two differ by at most {:.1} mm, so does the surface with its waves ({:.1} mm; they were up to {:.0} mm high); from the nearest cell {:.0} mm", still * 1000.0, all * 1000.0, most * 1000.0, step * 1000.0); assert!(still < 0.012 && all < 0.012 && most > 0.03);
}
/// late news from the card do not make the head go in and out: a ripple of 8 mm under the eye is no matter, one of 3 cm is, and another water has no say
#[test] fn the_line_of_the_water_has_a_width() { use super::{stands, under}; let turns = |a: f32| { let (mut was, mut n) = (false, 0); for i in 0..600 { let now = under(1.0, 1.0 + a * (i as f32 * 0.2).sin(), was); n += (now != was) as i32; was = now; } n }; println!("ripple of 8 mm: {} turns, of 3 cm: {}", turns(0.008), turns(0.03)); assert!(turns(0.008) == 0 && turns(0.03) > 30); assert!(stands(2.0, Some((2.01, 0.05))) == 2.05 && stands(2.0, Some((0.5, 0.05))) == 2.0 && stands(2.0, None) == 2.0); }
/// Whoever is put from a pool with waves into another that stands still at the same height hears nothing more of the first: neither its wave at the eye, nor that they were under water there. (The wave had no place to it, and the memory none either)
#[test] fn another_place_has_its_own_line() { use super::Line; use glam::*; let (a, b) = (vec3(0.0, 1.0, 0.0), vec3(50.0, 1.0, 0.0)); let wave = Some((a, 1.0f32, 0.08f32)); let mut l = Line::default(); assert!(l.ask(a, Some(1.0), wave)); /* the wave of the first pool would drown them */ assert!(!l.ask(b + Vec3::Y * 0.03, Some(1.0), wave), "drowned by a wave fifty metres away"); /* a step on it is this pool's own wave that counts */ let own = Some((b, 1.0, 0.08)); assert!(l.ask(b + vec3(0.02, 0.03, 0.0), Some(1.0), own));
    /* and just over the line: here they were under water until now, there never */ let mut l = Line::default(); l.ask(a - Vec3::Y * 0.02, Some(1.0), None); assert!(l.ask(a + Vec3::Y * 0.005, Some(1.0), None)); let mut l = Line::default(); l.ask(a - Vec3::Y * 0.02, Some(1.0), None); assert!(!l.ask(b + Vec3::Y * 0.005, Some(1.0), None), "still under the other water"); assert!(!l.ask(b, None, own)); }
/// a deep stream runs as soon as one comes to it. In this channel the walls and the open ends take some of its push, which the pull makes good only as far as the ground's hold goes: it settles at 0.50 m/s, a tenth under the 0.55 it had when it was pulled as hard as could be, and it began at 0.03 then (ALIKE=1)
#[test] fn a_deep_stream_runs_at_once() { use glam::*; let on = |x: f32, z: f32| (x.abs() < 15.0 && z.abs() < 0.8).then_some((0.5, true)); let (w, c) = sheet(0.5, 0.0, on, vec2(0.6, 0.0)); let Some(mut s) = Cave::new(vec![hollow(vec3(-15.0, 0.0, -0.8), vec3(15.0, 2.0, 0.8))], vec![w], &[c]) else { return }; let mean = |s: &Cave| { let v: Vec<f32> = s.look().iter().filter(|c| c.0[0].abs() < 3.0 && c.0[1].abs() < 0.7).map(|c| c.2[1]).collect(); v.iter().sum::<f32>() / v.len() as f32 }; s.go(1.0 / 60.0, None, 12); let a = mean(&s); for _ in 0..3 { s.go(1.0 / 60.0, None, 2400); } let b = mean(&s); println!("50 cm deep, map 0.6 m/s: after a tenth of a second {a:.3} m/s, after a minute {b:.3}"); assert!((0.5..0.6).contains(&a) && (0.48..0.6).contains(&b), "{a} {b}"); }
/// Two passages side by side, a wall of 32 cm between them: what the walker feels is the stream of their own, whether the other stands under the same level or lower, and nothing when they are put on dry ground far from both. Then what the card still had to say of the old place is no longer heard (ALIKE=1)
#[test] fn one_feels_only_ones_own_stream() { use glam::*; for low in [0.0f32, -1.5] { let rock = vec![hollow(vec3(-15.0, 0.0, -0.64), vec3(15.0, 2.0, 0.0)), hollow(vec3(-15.0, low, 0.32), vec3(15.0, low + 2.0, 1.6))]; let on = |lo: f32, hi: f32| move |x: f32, z: f32| (x.abs() < 15.0 && z > lo && z < hi).then_some((0.5, true)); let (a, b) = (sheet(0.5, 0.0, on(-0.64, 0.0), vec2(0.6, 0.0)), sheet(low + 0.5, low, on(0.32, 1.6), vec2(-0.6, 0.0)));
    let Some(mut s) = Cave::new(rock, vec![a.0, b.0], &[a.1, b.1]) else { return }; s.feet = vec3(0.0, 0.0, -0.3); s.go(1.0 / 60.0, None, 1200); for _ in 0..90 { s.go(1.0 / 60.0, None, 0); } let own: Vec<f32> = s.look().iter().filter(|c| c.0[0].abs() < 0.6 && c.0[1] > -0.6 && c.0[1] < -0.04).map(|c| c.2[1]).collect(); let own = own.iter().sum::<f32>() / own.len() as f32; let f = s.f.felt.expect("nothing is felt"); println!("own stream {own:.3} m/s, the other goes against it, its ground at {low}: felt {:.3} m/s, level {:.3}, depth {:.3}", f.vel.x, f.level, f.deep); assert!(own > 0.3 && (f.vel.x - own).abs() < 0.12 && (f.level - 0.5).abs() < 0.04 && (f.deep - 0.5).abs() < 0.05, "{f:?}");
    s.feet = vec3(0.0, 0.0, -3.5); s.go(1.0 / 60.0, None, 0); assert!(s.f.felt.is_none() && s.f.lens.is_none()); for _ in 0..4 { s.go(1.0 / 60.0, None, 0); assert!(s.f.felt.is_none(), "{:?}", s.f.felt); } } }
/// a jump so long that the keys of the cells come round again leaves nothing of the old place
#[test] fn a_long_jump_leaves_nothing() { use glam::*; let (w, c) = sheet(0.4, 0.0, |x, z| (x.abs() < 6.0 && z.abs() < 3.0).then_some((0.4, true)), Vec2::ZERO); let Some(mut s) = Cave::new(vec![hollow(vec3(-6.0, 0.0, -3.0), vec3(6.0, 2.0, 3.0))], vec![w], &[c]) else { return }; let n = |s: &Cave| { let b = s.g.read(&s.f.bed); let b: &[[f32; 4]] = bytemuck::cast_slice(&b); b.iter().filter(|b| b[2] != 0.0).count() }; s.go(1.0 / 60.0, None, 1); let a = n(&s); let was = s.f.lay.unwrap(); s.feet.x += 83886.08; s.go(1.0 / 60.0, None, 0); let l = s.f.lay.unwrap(); println!("{a} cells known; {} cells on, {} are", l.x - was.x, n(&s)); assert!(a == (N * N) as usize && (l.x - was.x - 1048576).abs() < 2 && n(&s) == 0); /* and one cell on they stay */ s.feet.x = 0.0; s.go(1.0 / 60.0, None, 1); s.feet.x = D; s.go(1.0 / 60.0, None, 0); assert!(n(&s) == (N * N) as usize); }
/// someone jumps into a pool: how hard that hits the water and how much mud it lifts does not hang on how many pictures a second there are
#[test] fn a_splash_is_the_same_at_any_rate() { use glam::*; let mut all = vec![]; for rate in [5.0f32, 10.0, 30.0, 60.0, 200.0] { let (w, c) = sheet(0.8, 0.0, |x, z| (x.abs() < 6.0 && z.abs() < 3.0).then_some((0.8, true)), Vec2::ZERO); let Some(mut s) = Cave::new(vec![hollow(vec3(-6.0, 0.0, -3.0), vec3(6.0, 3.0, 3.0))], vec![w], &[c]) else { return }; s.go(1.0 / rate, None, 1); s.f.splash = super::Splash { at: vec3(0.0, 0.8, 0.0), when: s.time, force: 1.0 }; let mut most = 0.0f32; let mut sum = [0.0f32; 2]; for k in 1..=(rate * 2.0) as usize { s.go(1.0 / rate, None, 0); if (k as f32 / rate * 5.0).fract() < 1e-3 || rate == 5.0 { let v = s.look(); let e = v.iter().map(|c| c.3[2] * (c.2[1] * c.2[1] + c.2[2] * c.2[2])).sum::<f32>() * D * D * 500.0; most = most.max(e); sum = [e, v.iter().map(|c| c.3[0]).sum::<f32>() * D * D]; } } println!("{rate:3} pictures a second: at most {most:.1} J in the water, after two seconds {:.2} J, mud {:.4} m2", sum[0], sum[1]); all.push([most, sum[1]]); } for i in 0..2 { let (lo, hi) = all.iter().fold((f32::MAX, 0.0f32), |a, v| (a.0.min(v[i]), a.1.max(v[i]))); assert!(hi / lo < 1.1, "{i}: {lo} to {hi}"); } }
/// every step has its own moment, one behind the other through all pictures, and the water keeps to the engine's clock down to two pictures a second
#[test] fn steps_have_their_own_time() { for rate in [2.0f32, 5.0, 10.0, 24.0, 60.0, 144.0, 333.0] { let dt = 1.0 / rate; let (mut rest, mut time, mut n, mut last) = (0.0f32, 100.0f32, 0u32, 100.0f64); let mut seen = std::collections::HashSet::new(); let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.splash[3] = 1.0; let when = 101.0f32; let mut ages = vec![]; let mut all = 0.0f32; for _ in 0..(rate * 4.0) as usize { time += dt; let (k, left) = super::due(rest + dt); rest = left; assert!((0.0..=DT * 1.001).contains(&rest)); u.at[2] = time; u.splash[2] = time - when; for i in 0..k { n += 1; let w = super::moment(&u, rest + (k - 1 - i) as f32 * DT, dt, n); let t = w.at[2] as f64; assert!((t - last - DT as f64).abs() < 2e-3, "{rate}: {last} {t}"); last = t; assert!(seen.insert(w.rain[1] as u32)); if w.splash[3] > 0.0 { ages.push(w.splash[2]); all += w.rain[2]; } } assert!((time as f64 - last) < DT as f64 * 1.5); } println!("{rate} pictures a second: {n} steps in 4 s; the splash is first felt {:.4} s old, in {} steps", ages[0], ages.len()); assert!(n.abs_diff(480) <= 2 && ages[0] >= 0.0 && ages[0] <= DT * 0.55 && ages.len().abs_diff(240) <= 2 && (all - 240.0).abs() < 1.2); }
    /* what lasts longer is left out, and then it goes on with the clock */ assert_eq!(super::due(3.0), (super::GO, 0.0)); /* and something that is to be so old in the last picture happens in one picture only */ for tick in [0.016f32, 0.0322, 0.1] { for age in [0.0f32, 0.016, 0.3, 1.2, 1.999, 2.0, 5.0] { let b = super::before(age, tick); assert!((b as f32 * tick - age) < 1e-4 && age - b as f32 * tick < tick * 1.001); } } }
/// the square goes one cell on, each way, with a current each way: the strip that is out neither gives nor gets anything, what lies in the square is as if there were no strip, and none of it is lost over the edge (ALIKE=1)
#[test] fn nothing_goes_over_the_edge() {
    if std::env::var("ALIKE").is_err() { return; } let g = crate::gpu::Gpu::new(&wgpu::Instance::default(), None).0; let own = crate::scenes::get("forms").unwrap().source(); let src = crate::gpu::compose("flow", &own, &["@", "field.wgsl", "wave.wgsl", "flow.wgsl"], true); let p = ["shove", "heave"].map(|e| g.compute(&src, e).unwrap()); let n = (N * N) as usize; let st = wgpu::BufferUsages::STORAGE; let bits = |v: &[f32; 4]| v.map(f32::to_bits);
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for v in [[0.5f32, 0.0], [-0.5, 0.0], [0.0, 0.5], [0.0, -0.5]] { let mut a = vec![[0.0f32; 4]; n * 5]; for k in 0..n { a[k] = [0.0, v[0], v[1], 0.0]; a[k + n] = [0.4, 0.2, 1.0, 1.99]; } let bed = vec![[-1.0f32, 0.0, 1.0, 1.0]; n]; /* the cells of the old square that are not in the new one */ let out = |k: usize| { let (i, j) = (k as i32 % N, k as i32 / N); i < dx || i >= N + dx || j < dz || j >= N + dz };
        let mut u: super::Wu = bytemuck::Zeroable::zeroed(); u.org = [dx, dz, 0, 1]; u.at = [0.0, DT, 0.0, 0.0]; u.body = [0.0, -50.0, 0.0, 0.24]; let run = |bed: &[[f32; 4]]| { let bufs = [g.buf(&[u], wgpu::BufferUsages::UNIFORM), g.buf(&a, st), g.zeros(n as u64 * 48, st), g.buf(bed, st)]; let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); for p in &p { let bind = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(1), entries: &std::array::from_fn::<_, 4, _>(|i| wgpu::BindGroupEntry { binding: i as u32, resource: bufs[i].as_entire_binding() }) }); c.set_pipeline(p); c.set_bind_group(1, &bind, &[]); c.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 1); } } g.queue.submit([e.finish()]); bytemuck::cast_slice::<u8, [f32; 4]>(&g.read(&bufs[1])).to_vec() };
        let with = run(&bed); let none = run(&(0..n).map(|k| if out(k) { [0.0; 4] } else { bed[k] }).collect::<Vec<_>>()); let kept = (0..n).filter(|k| out(*k)).all(|k| bits(&with[k]) == bits(&a[k]) && bits(&with[k + n]) == bits(&a[k + n])); let same = (0..n).filter(|k| !out(*k)).filter(|k| bits(&with[*k]) != bits(&none[*k]) || bits(&with[k + n]) != bits(&none[k + n])).count();
        /* the totals: the water all there; of the silt the rim hands on what it always does (heave) */ let rim = |k: usize| { let (i, j) = (k as i32 % N - dx, k as i32 / N - dz); let e = i.min(N - 1 - i).min(j).min(N - 1 - j) as f32; 1.0 - soft(2.0, 14.0, e) }; let (mut w, mut m) = ([0.0f64; 2], [0.0f64; 2]); for k in (0..n).filter(|k| !out(*k)) { w[0] += 1.0; w[1] += with[k + n][2] as f64; m[0] += 0.4 * (-(DT * rim(k) * 10.0) as f64).exp(); m[1] += with[k + n][0] as f64; } println!("one cell on along {dx},{dz}, current {v:?}: the strip as it was: {kept}; {same} cells otherwise than without it; water {:+.5} %, mud {:+.5} %", (w[1] / w[0] - 1.0) * 100.0, (m[1] / m[0] - 1.0) * 100.0); assert!(kept && same == 0 && (w[1] / w[0] - 1.0).abs() < 2e-5 && (m[1] / m[0] - 1.0).abs() < 2e-5); } }
}

/// Six-metre closed basin. Project the one-metre mode at the antinode.
/// Follow successive peaks so that zeros of the standing wave do not
/// count as damping. Normalise after the pressure warmup.
#[test]
fn pool_lifetime() {
    let mut s = Sea::new(75, 3, |_, _| (-1.0, 0.0));
    let mode = |k: usize| ((k % 75) as f32 * std::f32::consts::TAU / 12.5
        + std::f32::consts::PI / 12.5).cos();
    for k in 0..s.a.len() { s.pour(k, 0.003 * mode(k)); }
    let mut peaks = [0.0f32; 31];
    for peak in &mut peaks {
        for _ in 0..120 {
            s.step();
            let y = s.a.iter().enumerate().map(|(k, c)| mode(k) * c.x).sum::<f32>() / 112.5;
            *peak = peak.max(y.abs());
        }
    }
    let fraction = |n: usize| peaks[n] / peaks[1];
    println!("6 m basin, 1 m mode: at +3, 6, 12, 20, 29 s {:.3} {:.3} {:.3} {:.3} {:.3}",
        fraction(4), fraction(7), fraction(13), fraction(21), fraction(30));
    assert!(fraction(7) > 0.6 && fraction(30) < 1.0);
}
