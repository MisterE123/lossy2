//! Which group of eight to make next. Only closed matter may veto a split.
//! The sparse surface samples can be wrong and only affect queue order.
use crate::engine::{Engine, Field};
use crate::grid::CS;
use crate::plan::{Aabb, Kind, Op, Plan, Prim};
use glam::{IVec3, Quat, Vec3};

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

// A rectangle strictly inside opaque matter. Its thickness need never
// fill a grid cell. A gap between two rectangles is never bridged.
#[derive(Clone, Copy)]
struct Wall {
    at: Vec3,
    normal: Vec3,
    sides: [(Vec3, f32); 2],
}

impl Wall {
    fn new(at: Vec3, rotation: Quat, half: Vec3) -> Self {
        let n = if half.x < half.y.min(half.z) { 0 } else if half.y < half.z { 1 } else { 2 };
        let axis = |i: usize| rotation * Vec3::AXES[i];
        Self { at, normal: axis(n), sides: [1, 2].map(|j| {
            let i = (n + j) % 3;
            (axis(i), half[i])
        }) }
    }

    // Intersect every possible sightline with the mid-plane at once.
    // The intersection is a weighted average of the endpoints, weights
    // being their opposite distances to the plane. Bound both coordinates
    // at the two extreme weights. If the eye can reach the plane, its
    // entire footprint there must be covered too, so it cannot walk round.
    fn hides(&self, eye: Vec3, walk: f32, centre: Vec3, radius: Vec3) -> bool {
        let a = eye - self.at;
        let b = centre - self.at;
        let d = a.dot(self.normal);
        let z = -d.signum() * b.dot(self.normal);
        let r = radius.dot(self.normal.abs());
        if d.abs() < 0.001 || z <= r { return false; }
        let near = (d.abs() - walk).max(0.0);
        let far = d.abs() + walk;
        let first = near / (near + z + r);
        let last = far / (far + z - r);
        self.sides.iter().all(|&(u, width)| {
            let x = a.dot(u);
            let y = b.dot(u);
            let h = radius.dot(u.abs());
            [first, last].into_iter().all(|t| {
                (x + (y - x) * t).abs() + walk * (1.0 - t) + h * t < width
            })
        })
    }
}

fn walls(plan: &Plan, depth: impl Fn(u32) -> Option<f32>) -> Vec<Wall> {
    let mut out = Vec::new();
    // Primitives are in field evaluation order. A later subtraction,
    // intersection or paint can invalidate the material guarantee.
    let mut cuts: Vec<&Prim> = Vec::new();
    for p in plan.prims.iter().rev() {
        // An intersection can remove matter *outside* its own bounds.
        // Only additions after the last intersection can stand as proof.
        if p.op == Op::Keep as u32 { break; }
        if p.op != Op::Add as u32 {
            cuts.push(p);
            continue;
        }
        if p.kind != Kind::Box as u32 || p.par.z != 0.0 { continue; }
        let Some(inset) = depth(p.mat) else { continue };
        let half = p.size - (inset + p.round + 0.005);
        if half.min_element() <= 0.0 || half.max_element() < 0.8 { continue; }
        let rot = Quat::from_array(p.rot.to_array());
        let wall = Wall::new(p.pos, rot, half);
        if wall.sides.iter().any(|&(_, w)| w < 0.4) { continue; }
        let bounds = Aabb { lo: p.lo, hi: p.hi };
        let mut holes = Vec::new();
        for &q in &cuts {
            if !bounds.hits(q.lo, q.hi) { continue; }
            // Enclose each opening in the frame of the wall. In particular
            // a hollow room is an outer box with a second box cut out.
            let (c, r, basis) = if q.kind == Kind::Box as u32 && q.par.z == 0.0 {
                (q.pos, q.size + q.blend + 0.02, Quat::from_array(q.rot.to_array()))
            } else {
                ((q.lo + q.hi) * 0.5, (q.hi - q.lo) * 0.5, Quat::IDENTITY)
            };
            let m = glam::Mat3::from_quat(rot.conjugate() * basis);
            let extent = m.x_axis.abs() * r.x + m.y_axis.abs() * r.y + m.z_axis.abs() * r.z;
            holes.push(Aabb::around(rot.conjugate() * (c - p.pos), extent + inset));
        }
        if holes.is_empty() { out.push(wall); continue; }
        // Cut the six inner faces into disjoint rectangles. Dropping
        // fragments only admits more sightlines, even at a tiny window.
        for axis in 0..3 {
            let i = (axis + 1) % 3;
            let j = (axis + 2) % 3;
            for sign in [-1.0, 1.0] {
                let mut face = Aabb::around(Vec3::ZERO, half);
                face.lo[axis] = sign * half[axis];
                face.hi[axis] = face.lo[axis];
                let mut parts = vec![face];
                for hole in &holes {
                    if !hole.hits(face.lo, face.hi) { continue; }
                    for k in (0..parts.len()).rev() {
                        if !hole.hits(parts[k].lo, parts[k].hi) { continue; }
                        let mut b = parts.swap_remove(k);
                        for u in [i, j] {
                            if hole.lo[u] - b.lo[u] > 0.8 {
                                let mut left = b;
                                left.hi[u] = hole.lo[u];
                                parts.push(left);
                            }
                            if b.hi[u] - hole.hi[u] > 0.8 {
                                let mut right = b;
                                right.lo[u] = hole.hi[u];
                                parts.push(right);
                            }
                            b.lo[u] = b.lo[u].max(hole.lo[u]);
                            b.hi[u] = b.hi[u].min(hole.hi[u]);
                        }
                    }
                }
                for b in parts {
                    out.push(Wall::new(p.pos + rot * ((b.lo + b.hi) * 0.5), rot, (b.hi - b.lo) * 0.5));
                }
            }
        }
    }
    out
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
    walls: Option<Vec<Wall>>,
    nearby: Vec<Wall>,
    static_count: usize,
    eye: Vec3,
    walk: f32,
    area: Option<Aabb>,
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
        self.eye = eye;
        self.area = Some(f.area);
        self.walk = ahead.length().max(3.0);
        self.lead = (self.walk / CS).ceil() as i32;
        let c = (eye / CS).floor().as_ivec3();
        let changed = self.walls.is_none() || self.center != c;
        let all = self.walls.get_or_insert_with(|| walls(&f.plan, |m| engine.scene.opaque_depth(m)));
        if changed {
            self.center = c;
            self.nearby.clear();
            let mid = (c.as_vec3() + 0.5) * CS;
            self.nearby.extend(all.iter().copied().filter(|w| {
                let v = mid - w.at;
                v.dot(w.normal).abs() < 32.0 &&
                    w.sides.iter().all(|&(u, h)| v.dot(u).abs() < 32.0 + h)
            }));
            // Only initial rock can seal a cell by absence of a carve.
            // An initially empty cell needs the continuous proof above.
            if engine.env.solid { self.flood(c, |p| open(f, p)); }
            self.static_count = self.nearby.len();
        }
        self.nearby.truncate(self.static_count);
        for &h in &f.plan.things {
            if !engine.mechanisms.shut(h) { continue; }
            let rot = Quat::from_rotation_y(h.yaw);
            let offset = Vec3::new(h.width * h.side(), h.height, 0.0) * 0.5;
            let at = h.pivot + rot * (offset + Vec3::Z * h.middle());
            // A hand can reach the handle before the next pieces arrive.
            if eye.distance(at) < self.walk + h.width + 1.7 { continue; }
            self.nearby.push(Wall::new(at, rot, offset.abs() + Vec3::new(-0.01, -0.01, 0.03)));
        }
        if self.steps.is_empty() { return ahead; }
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
        // Allow a surface on either side of a cell face, including splat radius.
        let b = b.grow(0.6);
        if b.has(self.eye) || (self.steps.is_empty() && self.nearby.is_empty()) { return true; }
        let walk = if lead == 0 { 0.0 } else { self.walk };
        let cover = !self.nearby.is_empty() && self.area.is_some_and(|a|
            a.grow(-walk).has(self.eye) && a.has(b.lo) && a.has(b.hi));
        let closed = |lo: Vec3, hi: Vec3| {
            let mid = (lo + hi) * 0.5;
            let half = (hi - lo) * 0.5;
            cover && self.nearby.iter().any(|w| w.hides(self.eye, walk, mid, half))
        };
        if closed(b.lo, b.hi) { return false; }
        let a = (b.lo / CS).floor().as_ivec3() - self.center;
        let z = (b.hi / CS).floor().as_ivec3() - self.center;
        let extra = 2 * lead + 1;
        if a.abs().max(z.abs()).max_element() + extra > R { return true; }
        // Rock can hide part of a piece and a partition the rest. In
        // initial air every cell is reachable unless a wall proves otherwise.
        for k in a.z..=z.z { for j in a.y..=z.y { for i in a.x..=z.x {
            let p = IVec3::new(i, j, k);
            if !self.steps.is_empty() && self.steps[index(p)] as i32 > p.abs().max_element() + extra { continue; }
            let lo = (self.center + p).as_vec3() * CS;
            if !closed(lo.max(b.lo), (lo + CS).min(b.hi)) { return true; }
        }}}
        false
    }

    // Answer one octree step at a time. The coarse backing remains for
    // torch shadows and reflection. Lamps and sound query the plan directly.
    pub fn wanted(&self, p: Piece) -> (i32, Reason) {
        if !p.split { return (p.level, Reason::Turn); }
        if !self.possible(p.bounds, self.lead) { return (p.level, Reason::Backing); }
        let level = p.level - 1;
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
    fn a_thin_rotated_partition_and_a_floor_stop_only_covered_rays() {
        for q in [Quat::from_rotation_y(0.7), Quat::from_rotation_x(1.57)] {
            let w = Wall::new(Vec3::ZERO, q, Vec3::new(6.0, 6.0, 0.035));
            let eye = q * Vec3::Z * 1.0;
            let target = -eye * 6.0;
            assert!(w.hides(eye, 3.0, target, Vec3::splat(2.0)));
            assert!(!w.hides(eye, 7.0, target, Vec3::ONE));
            assert!(!w.hides(eye, 0.0, target, Vec3::splat(7.0)));
        }
    }

    #[test]
    fn a_slit_through_a_hollow_room_is_open() {
        let mut p = Plan::default();
        let block = |c,h| Prim::cuboid(c, Quat::IDENTITY, h, 0.0);
        p.add(block(Vec3::ZERO, Vec3::splat(5.0)));
        p.add(block(Vec3::ZERO, Vec3::splat(4.8)).carve());
        let covered = |p: &Plan| walls(p, |_| Some(0.025)).iter().any(|w|
            w.hides(Vec3::ZERO, 0.0, Vec3::Z * 8.0, Vec3::ONE));
        assert!(covered(&p));
        p.add(block(Vec3::Z * 5.0, Vec3::new(0.005, 2.0, 1.0)).carve());
        assert!(!covered(&p));
        assert!(walls(&p, |_| None).is_empty());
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
