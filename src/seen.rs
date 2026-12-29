//! Which group of eight to make next. Only the flood may veto a split.
//! The sparse surface samples can be wrong and only affect queue order.
use crate::engine::{Engine, Field};
use crate::grid::CS;
use crate::plan::{Aabb, Op};
use glam::{IVec3, Vec3};

const R: i32 = 20;
const SIDE: i32 = 2 * R + 1;
const UNVISITED: u8 = 254;
const ROCK: u8 = 255;
fn index(p: IVec3) -> usize {
    let p = p + R;
    (p.x + SIDE * (p.y + SIDE * p.z)) as usize
}

// Air on the card includes small formations and changes as they arrive.
// For the walk take a superset, straight from the same plan as field.map.
// In initially solid rock only carve and keep can open a cell. Count even
// their 1.5 m index margins, and ignore all added material, including doors.
fn open(f: &Field, cell: IVec3) -> bool {
    let lo = cell.as_vec3() * CS;
    if !f.area.has(lo) || !f.area.has(lo + CS) { return true; }
    let g = &f.grid;
    let p = cell - IVec3::from_array(g.org);
    if p.min_element() < 0 || p.as_uvec3().cmpge(g.dim.into()).any() { return true; }
    let i = p.x + g.dim[0] as i32 * (p.y + g.dim[1] as i32 * p.z);
    let [start, n] = g.cells[i as usize];
    g.idx[start as usize..(start + n) as usize].iter().any(|&k| {
        let op = f.plan.prims[k as usize].op;
        op != Op::Add as u32 && op != Op::Paint as u32
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reason { Eye, Turn, Step, Backing }

impl Reason {
    /// The old score measures apparent splat width, smaller goes first.
    /// Give siblings one score. Negative scores already repair exposed holes.
    pub fn priority(self, score: f32) -> f32 {
        if score < 0.0 { return score; }
        match self {
            Self::Eye => score * 0.15,
            Self::Step => score + 3.0,
            Self::Turn | Self::Backing => score,
        }
    }
}

pub struct Piece {
    pub bounds: Aabb,
    pub level: i32,
    // The existing screen footprint and thin sheet tests, at this distance.
    pub split: bool,
}

#[derive(Default)]
pub struct Sight {
    center: IVec3,
    steps: Vec<u8>,
    queue: Vec<IVec3>,
    lead: i32,
    from: Vec3,
    gaze: Vec3,
    hits: Vec<Vec3>,
}

impl Sight {
    // A diagonal costs one too. A straight line of L-infinity length d
    // samples only neighbouring cells at intervals <= CS, even through a
    // pinhole. A walk of s followed by a line back can add at most 2s.
    fn flood(&mut self, center: IVec3, mut air: impl FnMut(IVec3)->bool) {
        self.center = center;
        self.steps.resize(SIDE.pow(3) as usize, UNVISITED);
        self.steps.fill(UNVISITED);
        self.queue.clear();
        self.queue.push(IVec3::ZERO);
        self.steps[index(IVec3::ZERO)] = 0;
        let mut head = 0;
        while head < self.queue.len() {
            let p = self.queue[head];
            head += 1;
            let n = self.steps[index(p)] + 1;
            if n > R as u8 { break; }
            for z in -1..=1 { for y in -1..=1 { for x in -1..=1 {
                let q = p + IVec3::new(x, y, z);
                let s = &mut self.steps[index(q)];
                if *s != UNVISITED { continue; }
                if air(q + center) {
                    *s = n;
                    self.queue.push(q);
                } else { *s = ROCK; }
            }}}
        }
    }

    pub fn update(&mut self, engine: &Engine, eye: Vec3, gaze: Vec3, ahead: Vec3) -> Vec3 {
        let Some(f) = &engine.field else { return ahead };
        if gaze == Vec3::ZERO {
            self.hits.clear();
            self.gaze = gaze;
        } else if self.from.distance_squared(eye) >= 1.0 || self.gaze.dot(gaze) <= 0.97 {
            self.from = eye;
            self.gaze = gaze;
            self.hits.clear();
            let right = gaze.cross(Vec3::Y).normalize_or_zero();
            let up = right.cross(gaze);
            for y in -1..=1 { for x in -2..=2 {
                let ray = (gaze + (right * x as f32 + up * y as f32) * 0.35).normalize();
                if let Some((_, p, _)) = engine.meets(eye, ray) { self.hits.push(p); }
            }}
        }
        // Where the world is air to begin with, a wall between two places does
        // not prove that there is no way round it: nothing is ruled out there.
        // What the eye meets still comes first.
        if !engine.env.solid { self.steps.clear(); self.queue.clear(); return ahead; }
        let c = (eye / CS).floor().as_ivec3();
        if c != self.center || self.steps.is_empty() { self.flood(c, |p| open(f, p)); }
        self.lead = (ahead.length().max(3.0) / CS).ceil() as i32;
        if ahead.length() < 0.8 { return ahead; }
        // Aim the existing second visit into the nearest reachable passage.
        let goal = eye + ahead;
        let mut best = eye;
        for &p in &self.queue {
            if self.steps[index(p)] as i32 > self.lead { break; }
            let lo = (p + c).as_vec3() * CS;
            let at = goal.clamp(lo + 0.01, lo + CS - 0.01);
            if at.distance_squared(goal) < best.distance_squared(goal) { best = at; }
        }
        best - eye
    }

    fn possible(&self, b: Aabb, lead: i32) -> bool {
        if self.steps.is_empty() { return true; }
        // Allow a surface on either side of a cell face, including splat radius.
        let b = b.grow(0.6);
        let a = (b.lo / CS).floor().as_ivec3() - self.center;
        let z = (b.hi / CS).floor().as_ivec3() - self.center;
        let extra = 2 * lead + 1;
        if a.abs().max(z.abs()).max_element() + extra > R { return true; }
        if a.max(-z).max_element() <= 0 { return true; }
        for k in a.z..=z.z { for j in a.y..=z.y { for i in a.x..=z.x {
            let p = IVec3::new(i, j, k);
            if self.steps[index(p)] as i32 <= p.abs().max_element() + extra { return true; }
        }}}
        false
    }

    // Answer one octree step at a time. The coarse backing remains for
    // torch shadows and reflection. Lamps and sound query the plan directly.
    pub fn wanted(&self, p: Piece) -> (i32, Reason) {
        if !self.possible(p.bounds, self.lead) { return (p.level, Reason::Backing); }
        let level = p.level - i32::from(p.split);
        let b = p.bounds.grow(0.15);
        let why = if self.hits.iter().any(|&h| b.has(h)) { Reason::Eye }
            else if self.possible(p.bounds, 0) { Reason::Turn } else { Reason::Step };
        (level, why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(x: i32, y: i32) -> Piece {
        let lo = Vec3::new(x as f32, y as f32, 0.0) * CS + 0.8;
        Piece { bounds: Aabb { lo, hi: lo + 0.4 }, level: 1, split: true }
    }

    #[test]
    fn only_closed_rock_stops_a_split() {
        let mut s = Sight::default();
        assert_eq!(s.wanted(piece(4, 0)).0, 0);
        s.lead = 2;
        s.flood(IVec3::ZERO, |p| p.x != 1);
        assert_eq!(s.wanted(piece(4, 0)), (1, Reason::Backing));
        assert_eq!(s.wanted(piece(-4, 0)), (0, Reason::Turn));
        // Beyond the measured region we cannot exclude a way around.
        assert_eq!(s.wanted(piece(R, 0)).0, 0);
        s.flood(IVec3::ZERO, |p| p.x == p.y);
        assert_eq!(s.wanted(piece(4, 4)), (0, Reason::Turn));
    }

    #[test]
    fn a_step_opens_the_bend_before_the_eye_gets_there() {
        let mut s = Sight::default();
        s.lead = 2;
        s.flood(IVec3::ZERO, |p| p.x != 1 || p.y == 4);
        assert_eq!(s.wanted(piece(4, 0)), (0, Reason::Step));
        s.hits.push(piece(4, 0).bounds.lo);
        assert_eq!(s.wanted(piece(4, 0)), (0, Reason::Eye));
    }
}
