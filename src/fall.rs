// Water in the air and on rock: the way of one jet, where it meets the water that stands there now, and what moves of it. One law for all who ask: caverns_fall.rs finds the way through the rock with it, the plan cuts it at the surface as high as it is today (Plan::meet), and the picture (fallw, filmw and strikew in caverns.src.wgsl) flies by the same numbers.
use crate::plan::Alive; use glam::*; use std::f32::consts::PI;
pub const G: f32 = 9.81;
/// water at the moment it leaves: where (on the floor of its opening), which way (level) and how fast (m/s), litres a second, half the width it has there; `drops`: it comes out of a roof and touches nothing. `under`: water that stands higher than this it cannot fall into: at an edge that is the stream it comes from
#[derive(Clone, Copy, Debug)] pub struct Jet { pub p: Vec3, pub dir: Vec3, pub v: f32, pub q: f32, pub w: f32, pub drops: bool, pub seed: u32, pub under: f32 }
impl Jet {
    /// the highest a water may stand that it still falls into, for it has to come down through the surface from above
    pub fn below(&self) -> f32 { self.under.min(self.p.y) }
}
/// one piece of its way: free, or on the rock (then `n` is the way out of it). Its velocity at `a`, how long it takes (free water only), half its width at `a` and at `b` (free: as it would be if it did not spread), how far it has come at `a`
#[derive(Clone, Copy, Debug)] pub struct Leg { pub film: bool, pub a: Vec3, pub b: Vec3, pub n: Vec3, pub v: Vec3, pub t: f32, pub w: [f32; 2], pub s: f32 }
/// free water that strikes rock: where, the way out of it, how hard, how wide; `leg`: at the end of which piece
#[derive(Clone, Copy, Debug)] pub struct Strike { pub p: Vec3, pub n: Vec3, pub v: f32, pub w: f32, pub leg: usize }
/// `wet`: it ends in water. `v`: how fast it comes down there; `w`: how wide it is by then
#[derive(Clone, Debug)] pub struct Course { pub legs: Vec<Leg>, pub hits: Vec<Strike>, pub end: Vec3, pub v: f32, pub w: f32, pub wet: bool }
/// one jet and its way over the rock, which goes on a little under the water it falls into: where it ends is asked of the water
#[derive(Clone, Debug)] pub struct Fall { pub jet: Jet, pub way: Course, /// so much of what would be drawn: many strands beside each other share it
    pub part: f32, /// water that goes over an edge only in a flood: a place on that edge, and how high the water stands over it at the most. None: it always runs
    pub over: Option<(Vec3, f32)> }

/// into how many ropes it parts
pub fn ropes(q: f32, w: f32) -> f32 { 1.0 + (5.0 * q.sqrt() + 8.0 * w).min(6.0).floor() }
/// how far a rope of water falls before it is in pieces: some 12 diameters times the root of its Weber number; it leaves rough rock, so half of that. Several ropes share the water
pub fn unbroken(q: f32, v: f32, ropes: f32) -> f32 { let v = v.max(0.3); let d = (4.0 * q * 0.001 / ropes / v / PI).sqrt(); (6.0 * d * (1000.0 * v * v * d / 0.072).sqrt()).clamp(0.12, 4.0) }
/// Half the width of free water that left with half the width `w` at speed `v0`, `y` metres lower, now that it is as fast as `v`: it draws together as it grows faster, and once it is in pieces they spread, those of a trickle less. `fallw` has the same numbers
pub fn girth(w: f32, v0: f32, v: f32, y: f32, q: f32) -> f32 { let neck = (v0.max(0.2) / v.max(0.2)).sqrt().clamp(0.30, 1.0); w * neck + 0.050 * (y - 0.6 * unbroken(q, v0, ropes(q, w))).max(0.0) * (0.5 + 0.5 * q.sqrt()).min(1.2) }
impl Leg {
    /// where it is after so much of it (0 to 1), and how fast
    pub fn at(&self, u: f32) -> (Vec3, Vec3) { if self.film { (self.a.lerp(self.b, u), self.v) } else { let t = self.t * u; (self.a + self.v * t - Vec3::Y * 0.5 * G * t * t, self.v - Vec3::Y * G * t) } }
    pub fn wide(&self, u: f32, q: f32) -> f32 { if self.film { self.w[0] + (self.w[1] - self.w[0]) * u } else { let (p, v) = self.at(u); girth(self.w[0], self.v.length(), v.length(), self.a.y - p.y, q) } }
    pub fn long(&self) -> f32 { if self.film { self.a.distance(self.b) } else { let (m, _) = self.at(0.5); self.a.distance(m) + m.distance(self.b) } }
    /// the piece up to there
    fn cut(&self, u: f32) -> Leg { let b = self.at(u).0; Leg { b, t: self.t * u, w: [self.w[0], self.w[0] + (self.w[1] - self.w[0]) * u], ..*self } }
}
impl Course {
    /// The same way as far as the water: `level` says how high open water stands over a place that lies under its surface. It ends where it goes down through that height, as fast and as wide as it is there. What stands higher than where it begins it cannot fall into (Jet::below): that is the stream it comes from, which reaches no deeper than the bed it leaves. If such water still stands over it farther down, or where it would land, then the water below stands as high as the edge or the opening, and there is no fall to be seen
    pub fn meet(&self, j: &Jet, level: &dyn Fn(Vec3) -> Option<f32>) -> Course {
        let q = j.q; for (k, l) in self.legs.iter().enumerate() { let n = (l.long() / 0.03).ceil().max(1.0) as i32; for i in 0..=n { let u = i as f32 / n as f32; let p = l.at(u).0; let Some(top) = level(p) else { continue }; if top > j.below() { if p.y < j.p.y - 0.25 { return self.drowned(); } continue; }
            /* it may have come under that height a little earlier, where the water is not known in so fine a grain: the place is where it went through it for the last time */ let (mut k, mut u) = (k, u); loop { let l = &self.legs[k]; let m = (l.long() / 0.03).ceil().max(1.0) as i32; let mut j = (u * m as f32).floor() as i32; while j >= 0 && l.at(j as f32 / m as f32).0.y <= top { j -= 1; }
                if j >= 0 { let (mut a, mut b) = (j as f32 / m as f32, ((j + 1) as f32 / m as f32).min(1.0)); for _ in 0..14 { let c = (a + b) * 0.5; if l.at(c).0.y > top { a = c; } else { b = c; } } let mut o = self.clone(); let (p, v) = l.at(b); o.legs.truncate(k + 1); o.legs[k] = l.cut(b); o.hits.retain(|h| h.leg < k); o.end = p; o.v = v.length(); o.w = l.wide(b, q); o.wet = true; return o; }
                if k == 0 { return self.drowned(); } k -= 1; u = 1.0; } } }
        if level(self.end).is_some() { self.drowned() } else { Course { wet: false, ..self.clone() } } }
    fn drowned(&self) -> Course { Course { legs: vec![], hits: vec![], end: self.legs.first().map_or(self.end, |l| l.a), v: 0.0, w: self.w, wet: true } }
}
impl Fall {
    pub fn key(&self) -> [u32; 5] { [self.jet.p.x.to_bits(), self.jet.p.y.to_bits(), self.jet.p.z.to_bits(), self.jet.seed, self.jet.q.to_bits()] }
    /// the space in which anything of it moves
    pub fn bounds(&self) -> (Vec3, Vec3) { self.way.legs.iter().flat_map(|l| [(l.a, l.w[0]), (l.b, l.wide(1.0, self.jet.q)), (l.at(0.5).0, l.w[0])]).fold((self.jet.p, self.jet.p), |b, (p, w)| (b.0.min(p - w - 0.3), b.1.max(p + w + 0.3))) }
    /// does it pass so near to a place that nothing can grow there?
    pub fn passes(&self, p: Vec3) -> bool { self.way.legs.iter().filter(|l| !l.film && p.y < l.a.y.max(l.b.y) + 0.5 && p.y > l.b.y - 0.3).any(|l| { let n = (l.long() / 0.15).ceil().max(1.0) as i32; (0..=n).any(|i| { let q = l.at(i as f32 / n as f32).0; (q.y - p.y).abs() < 0.5 && vec2(q.x - p.x, q.z - p.z).length() < l.w[0] + 0.35 }) }) }
    /// What moves of it, down to the water as it stands: a piece of water for each piece of the way, one for each strike, one for the place where it goes into the water. Always as many of them, in the same order; what is not there now has kind 9
    pub fn shown(&self, level: &dyn Fn(Vec3) -> Option<f32>) -> Vec<Alive> {
        let (j, full) = (&self.jet, &self.way); /* as much goes over an edge as the water stands over it: the law of a weir */ let much = self.over.map(|(p, most)| level(p).map_or(0.0, |l| ((l - p.y).max(0.0) / most.max(0.01)).min(1.0).powf(1.5))); let c = if much == Some(0.0) { full.drowned() } else { full.meet(j, level) }; let discharge = j.q * much.unwrap_or(1.0); let id = j.seed % 4096; let all = self.part * much.map_or(1.0, |m| 0.25 + 0.75 * m); let part = |n: f32| (n * all).max(4.0) as u32; let hidden = Alive { pos: j.p, kind: 9, size: Vec3::splat(0.01), count: 1, color: Vec3::ZERO, seed: id, par: Vec4::ZERO }; let mut o = vec![];
        for k in 0..full.legs.len() { let Some(l) = c.legs.get(k) else { o.push(hidden); continue }; let d = l.b - l.a; o.push(if l.film { let r = d.length() + l.w[0].max(l.w[1]) + 0.1; let area = d.length() * (l.w[0] + l.w[1] + 0.03); let many = part((area * (900.0 + 700.0 * j.q.min(2.0)) + 4.0).min(160.0)); if d.length() < 0.004 { hidden } else { Alive { pos: l.a, kind: 5, size: vec3(r, l.w[1], r), count: many, color: l.n * l.v.length().max(0.08), seed: id | ((l.s.max(0.0) * 100.0) as u32).min(0xfffff) << 12, par: d.extend(l.w[0]) } } }
            else { let n = ropes(discharge, l.w[0]); let out = vec2(l.v.x, l.v.z).length(); let dir = if out > 1e-4 { vec3(l.v.x, 0.0, l.v.z) / out } else { j.dir }; let many = part((n * l.t * 210.0 * (0.7 + 0.3 * j.q.min(3.0)) + 40.0).min(2200.0)); if l.t < 0.01 { hidden } else { Alive { pos: l.a, kind: 0, size: vec3(vec2(d.x, d.z).length().max(d.y.abs()) + l.w[0] + 0.3, (l.a.y - c.end.y).max(0.05), 0.0), count: many, color: vec3(out, -l.v.y, unbroken(discharge, l.v.length(), n)), seed: id, par: vec4(l.w[0], l.t, dir.x.atan2(dir.z), discharge) } } }); }
        let splash = |p: Vec3, n: Vec3, v: f32, w: f32, wet: bool| { let k = discharge.sqrt() * v; let many = part(if wet { 70.0 + 120.0 * k } else { 16.0 + 60.0 * k }.min(480.0)); Alive { pos: p, kind: 4, size: Vec3::splat(1.8), count: many, color: vec3(if wet { 1.0 } else { 0.0 }, n.x, n.z), seed: id, par: vec4(w, v, j.dir.x.atan2(j.dir.z), discharge) } };
        for k in 0..full.hits.len() { o.push(c.hits.get(k).map_or(hidden, |h| splash(h.p, h.n, h.v, h.w, false))); } o.push(if c.wet && !c.legs.is_empty() { splash(c.end, Vec3::Y, c.v, c.w, true) } else { hidden }); o }
}
#[cfg(test)] mod tests { use super::*; use crate::plan::{Aabb, Plan, Water, wet_cell, HIGH, DROWNED};
    fn leg(a: Vec3, v: Vec3, t: f32) -> Leg { let l = Leg { film: false, a, b: a, n: Vec3::Y, v, t, w: [0.05; 2], s: 0.0 }; Leg { b: l.at(1.0).0, ..l } }
    fn fall(l: Vec<Leg>) -> Fall { let e = l.last().unwrap().b; Fall { jet: Jet { p: l[0].a, dir: Vec3::X, v: 1.0, q: 0.8, w: 0.05, drops: false, seed: 5, under: f32::MAX }, way: Course { legs: l, hits: vec![], end: e, v: 0.0, w: 0.05, wet: true }, part: 1.0, over: None } }
    /// a jet that leaps up first lands where and when it must, as fast as the height it fell gives it
    #[test] fn flies_by_one_law() { let f = fall(vec![leg(vec3(0.0, 1.0, 0.0), vec3(1.0, 1.5, 0.0), 0.8)]); let c = f.way.meet(&f.jet, &|p| (p.y < 0.0).then_some(0.0)); let t = (1.5 + (1.5f32 * 1.5 + 2.0 * G).sqrt()) / G; assert!(c.wet && c.end.y.abs() < 1e-3 && (c.end.x - t).abs() < 1e-3 && (c.v - (3.25 + 2.0 * G).sqrt()).abs() < 1e-2, "{c:?}"); assert!((c.legs[0].t - t).abs() < 1e-3); }
    /// The stream it comes from does not end it; a pool that stands as high as the edge leaves nothing of it
    #[test] fn needs_lower_water() { let mut f = fall(vec![leg(vec3(0.0, 1.0, 0.0), vec3(1.0, 0.0, 0.0), 0.6)]); f.jet.under = 1.0; let own = |p: Vec3| (p.x < 0.25 && p.y < 1.1 && p.y > 0.95).then_some(1.1); let c = f.way.meet(&f.jet, &|p| own(p).or((p.y < 0.0).then_some(0.0))); assert!(c.wet && c.end.y.abs() < 1e-3, "{c:?}"); let c = f.way.meet(&f.jet, &|p| (p.y < 1.05 && p.y > 0.1).then_some(1.05)); assert!(c.legs.is_empty()); let c = f.way.meet(&f.jet, &own); assert!(!c.wet && c.legs.len() == 1); }
    /// The flood: only where its sheet really lies it takes the foot of a fall, and the same however it rose. Its splash goes sideways as well as up, and comes down more slowly
    #[test] fn ends_at_the_flood() { let f = fall(vec![leg(vec3(0.0, 2.0, 0.6), vec3(1.0, 0.0, 0.0), 0.66)]); let dry = fall(vec![leg(vec3(0.0, 2.0, 5.1), vec3(1.0, 0.0, 0.0), 0.66)]); let mut o = Plan { falls: vec![f, dry], ..Default::default() };
        let w = |level: f32, m: u32, z: f32| Water { lo: vec3(-1.0, level - 2.0, -1.0), hi: vec3(3.0, level + 0.02, z), level, murk: 0.2, tint: Vec3::ONE, flow: 0.0, mask: [0, 0, 0, m] }; o.waters.push(Water { flow: 0.5, ..w(0.0, 0, 7.0) }); /* the second half of the everyday water is never under the flood */ let n = (16usize, 12usize); o.mark(w(0.0, HIGH, 2.0), n.0, n.1, &vec![wet_cell(0.0, 1.5, true, 0.0, true); n.0 * n.1]); let _ = DROWNED;
        let a = Aabb { lo: Vec3::splat(-9.0), hi: Vec3::splat(9.0) }; o.finish(&a); assert_eq!(o.flowing, 4); let ends = |o: &Plan| -> Vec<(Vec3, f32)> { o.alive.iter().filter(|a| a.kind == 4).map(|a| (a.pos, a.par.y)).collect() }; let was = ends(&o); assert!(was.len() == 2 && was.iter().all(|e| e.0.y.abs() < 1e-3), "{was:?}"); let calm = bytemuck::cast_slice::<Water, u8>(&o.waters).to_vec();
        let mut p = o.clone(); p.surge(0.5, 0.0); for r in [0.1003, 0.9001, 0.0, 0.3337, 0.5] { o.surge(r, 0.0); } assert_eq!(bytemuck::cast_slice::<Alive, u8>(&o.alive), bytemuck::cast_slice::<Alive, u8>(&p.alive)); assert_eq!(bytemuck::cast_slice::<Water, u8>(&o.waters), bytemuck::cast_slice::<Water, u8>(&p.waters));
        let now = ends(&o); let (k, d) = (now.iter().position(|e| e.0.z < 2.0).unwrap(), now.iter().position(|e| e.0.z > 2.0).unwrap()); let (kw, dw) = (was.iter().position(|e| e.0.z < 2.0).unwrap(), was.iter().position(|e| e.0.z > 2.0).unwrap()); assert!((now[k].0.y - 0.5).abs() < 2e-3 && now[k].0.x < was[kw].0.x - 0.05 && now[k].1 < was[kw].1 - 0.5, "{now:?} {was:?}"); assert_eq!(now[d], was[dw]); o.surge(0.0, 0.0); assert_eq!(ends(&o), was); let _ = calm; }
}
