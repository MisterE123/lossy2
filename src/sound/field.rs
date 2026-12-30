//! The place, asked with the ears: how far to the nearest solid, what it is made of, what stands between here and there. Everything on the game thread, a few rays at a time.
use crate::{grid::{Grid, CS}, plan::*, scenes::Scene};

/// what a surface is to the foot and to the ear
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Ground { Rock, WetRock, Silt, Gravel, Rubble, Concrete, Brick, Plaster, Plate, Grating, Tile, Lino, Carpet, Cloth, Sand, WetSand, Litter, Grass, Wood, Glass, Bone, Rubber, Water, Salt }
impl Ground {
    /// share of the sound it keeps: low, middle, high (as measured for such things, a little more for what is rough)
    pub fn takes(self) -> [f32; 3] { use Ground::*; match self { Rock | WetRock => [0.06, 0.12, 0.26], Silt => [0.12, 0.25, 0.40], Gravel | Rubble | Salt => [0.15, 0.35, 0.45], Concrete | Brick => [0.02, 0.05, 0.12], Plaster => [0.10, 0.05, 0.06], Plate => [0.09, 0.05, 0.04], Grating => [0.6, 0.6, 0.6], Tile | Glass => [0.015, 0.02, 0.03], Lino => [0.03, 0.05, 0.08], Carpet => [0.08, 0.25, 0.55], Cloth => [0.15, 0.45, 0.65], Sand => [0.15, 0.35, 0.55], WetSand => [0.05, 0.12, 0.25], Litter | Grass => [0.20, 0.45, 0.70], Wood => [0.12, 0.08, 0.09], Bone => [0.12, 0.25, 0.35], Rubber => [0.05, 0.10, 0.10], Water => [0.01, 0.012, 0.03] } }
}
pub struct World<'a> { pub scene: &'a dyn Scene, pub plan: &'a Plan, pub grid: &'a Grid, pub solid: bool, /// the engine's seconds
    pub time: f32 }
/// what a ray met
#[derive(Clone, Copy, Debug)] pub enum Met { Wall { dist: f32, slant: f32, g: Ground }, Sky }
impl<'a> World<'a> {
    fn cell(&self, w: Vec3) -> Option<&[u32]> { let g = self.grid; let c = [(w.x / CS).floor() as i32 - g.org[0], (w.y / CS).floor() as i32 - g.org[1], (w.z / CS).floor() as i32 - g.org[2]]; if (0..3).any(|k| c[k] < 0 || c[k] >= g.dim[k] as i32) { return None; } let q = g.cells[(c[0] as u32 + g.dim[0] * (c[1] as u32 + g.dim[1] * c[2] as u32)) as usize]; Some(&g.idx[q[0] as usize..(q[0] + q[1]) as usize]) }
    /// metres to the nearest solid, never more than 1.3 (the index knows no further); None beyond what is known
    pub fn at(&self, w: Vec3) -> Option<f32> { let c = self.cell(w)?; let far = 1.3; let mut d = if self.solid { -far } else { far }; for &k in c { let p = &self.plan.prims[k as usize]; if p.op == 2 || w.cmplt(p.lo - far).any() || w.cmpgt(p.hi + far).any() { continue; } let e = crate::sdf::prim(p, w); d = match p.op { 0 => crate::sdf::smin(d, e, p.blend), 1 => -crate::sdf::smin(-d, e, p.blend), _ => d.max(e) }; } Some(d.min(far)) }
    /// what the surface here is
    pub fn mat(&self, w: Vec3) -> Ground { let mut d = if self.solid { -50.0 } else { 50.0f32 }; let mut m = 0; if let Some(c) = self.cell(w) { for &k in c { let p = &self.plan.prims[k as usize]; if w.cmplt(p.lo - 0.4).any() || w.cmpgt(p.hi + 0.4).any() { continue; } let e = crate::sdf::prim(p, w); match p.op { 0 => { let n = crate::sdf::smin(d, e, p.blend); if e < d { m = p.mat; } d = n; } 1 => { let n = -crate::sdf::smin(-d, e, p.blend); if -e > d { m = p.mat; } d = n; } 3 => d = d.max(e), _ => if e < 0.0 { m = p.mat; } } } } self.scene.ground(m, w) }
    pub fn grad(&self, w: Vec3) -> Vec3 { let e = 0.04; let f = |o: Vec3| self.at(w + o).unwrap_or(0.0); vec3(f(Vec3::X * e) - f(Vec3::X * -e), f(Vec3::Y * e) - f(Vec3::Y * -e), f(Vec3::Z * e) - f(Vec3::Z * -e)).normalize_or(Vec3::Y) }
    /// the highest water the point p lies over or in, as it stands just now
    pub fn water(&self, p: Vec3) -> Option<Stand> { self.plan.stand(p.x, p.z, self.time, None).filter(|s| p.y >= s.bed - 0.5).max_by(|a, b| a.top.total_cmp(&b.top)) }
    pub fn ray(&self, o: Vec3, d: Vec3, far: f32) -> Met {
        let mut t = 0.05; for _ in 0..90 { let p = o + d * t; match self.at(p) { None => return if self.solid { Met::Wall { dist: t, slant: 0.7, g: self.scene.ground(0, p) } } else { Met::Sky }, Some(s) if s < 0.02 + t * 0.002 => { let n = self.grad(p); let mut m = Met::Wall { dist: t, slant: n.dot(d).abs().max(0.15), g: self.mat(p - n * 0.01) }; if let Some(q) = self.wet(o, d, t) { m = Met::Wall { dist: q, slant: d.y.abs().max(0.15), g: Ground::Water }; } return self.glass(o, d, t).map(|q| Met::Wall { dist: q, slant: 0.7, g: Ground::Glass }).unwrap_or(m); } Some(s) => t += s.max(0.04 + t * 0.002) } if t > far { break; } }
        if let Some(q) = self.wet(o, d, t.max(if self.solid { t } else { 200.0 })) { return Met::Wall { dist: q, slant: d.y.abs().max(0.15), g: Ground::Water }; } if let Some(q) = self.glass(o, d, t) { return Met::Wall { dist: q, slant: 0.7, g: Ground::Glass }; } if self.solid { Met::Wall { dist: t, slant: 0.6, g: self.scene.ground(0, o + d * t) } } else { Met::Sky }
    }
    fn wet(&self, o: Vec3, d: Vec3, t: f32) -> Option<f32> { if d.y > -0.03 { return None; } let mut b: Option<f32> = None; for w in &self.plan.waters { let q = (w.level - o.y) / d.y; if q > 0.05 && q < b.unwrap_or(t) { let p = o + d * q; if w.over(&self.plan.marks, p.x, p.z).is_some_and(|q| q.2) { b = Some(q); } } } b }
    fn glass(&self, o: Vec3, d: Vec3, t: f32) -> Option<f32> { let mut b: Option<f32> = None; for g in &self.plan.panes { let n = g.x.cross(g.y); let k = n.dot(d); if k.abs() < 1e-6 { continue; } let q = n.dot(g.c - o) / k; if q > 0.02 && q < b.unwrap_or(t) { let p = o + d * q - g.c; if p.dot(g.x).abs() <= g.x.length_squared() && p.dot(g.y).abs() <= g.y.length_squared() { b = Some(q); } } } b }
    /// metres of solid between two points, and the narrowest the way gets. Ends set in a wall do not count.
    pub fn between(&self, a: Vec3, b: Vec3) -> (f32, f32) { let l = a.distance(b); if l < 0.3 { return (0.0, 1.0); } let d = (b - a) / l; let end = l - 0.35; let (mut t, mut thick, mut gap) = (0.12f32, 0.0f32, 1.0f32); for _ in 0..110 { if t >= end { break; } let Some(s) = self.at(a + d * t) else { t += 2.0; if self.solid { thick += 2.0; } continue }; if s < 0.0 { let st = (-s).max(0.06).min(end - t + 0.01); thick += st; t += st; if thick > 1.0 { return (thick, 0.0); } } else { if l - t > 0.8 && t > 0.4 { gap = gap.min(s); } t += s.max(0.05); } } if self.glass(a, d, end).is_some() { thick += 0.25; } (thick, gap) }
    /// down to the ground from p: its height
    pub fn floor(&self, p: Vec3, far: f32) -> Option<f32> { let mut y = 0.0; for _ in 0..60 { let d = self.at(p - Vec3::Y * y)?; if d < 0.015 { return Some(p.y - y); } y += d.max(0.01); if y > far { return None; } } None }
    pub fn roof(&self, p: Vec3, far: f32) -> Option<f32> { let mut y = 0.0; for _ in 0..60 { let d = self.at(p + Vec3::Y * y)?; if d < 0.015 { return Some(p.y + y); } y += d.max(0.01); if y > far { return None; } } None }
}
