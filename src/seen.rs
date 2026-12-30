//! What can be seen at all. From the eye, and from places the walker can reach
//! within about a second, the card marches a cube of distances through the field
//! (shaders/sight.wgsl). A box is wanted if one of these views looks farther than
//! the box is near, somewhere in the solid angle the box covers, widened by a
//! texel. No limit of range, every storey, every level. What no view sees is
//! neither made nor drawn (Engine::visit).
use crate::engine::{Engine, Field};
use crate::gpu::{Back, Gpu};
use crate::plan::Aabb;
use glam::{Quat, Vec3};
use std::cell::RefCell;
use std::collections::HashMap;

/// texels along a cube face (as in sight.wgsl)
const N: usize = 64;
const RAYS: usize = 6 * N * N;
const VIEWS: usize = 6;
const DOORS: usize = 16;
/// how far to each side the walker is thought to get
const STEP: f32 = 2.5;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Look { eye: [f32; 4], off: [f32; 4], doors: [[f32; 4]; 2 * DOORS] }

/// one view: where from, and for every face the farthest distance in squares of 1, 2, 4 .. N texels
struct View { at: Vec3, faces: Vec<Vec<f32>> }

impl View {
    fn new(at: Vec3, deep: &[f32]) -> Self {
        let faces = deep.chunks_exact(N * N).map(|d| {
            // widened by a texel, so that slits and door cracks lose nothing
            let mut all: Vec<f32> = (0..N * N).map(|i| {
                let (x, y) = (i % N, i / N);
                let mut far = 0.0f32;
                for v in y.saturating_sub(1)..=(y + 1).min(N - 1) {
                    for u in x.saturating_sub(1)..=(x + 1).min(N - 1) { far = far.max(d[u + N * v]); }
                }
                far + 0.3
            }).collect();
            let (mut from, mut n) = (0, N);
            while n > 1 {
                for y in 0..n / 2 {
                    for x in 0..n / 2 {
                        let i = from + 2 * x + n * 2 * y;
                        all.push(all[i].max(all[i + 1]).max(all[i + n]).max(all[i + n + 1]));
                    }
                }
                from += n * n;
                n /= 2;
            }
            all
        }).collect();
        Self { at, faces }
    }

    fn sees(&self, b: Aabb) -> bool {
        if b.has(self.at) { return true; }
        let near = self.at.clamp(b.lo, b.hi).distance(self.at);
        let (lo, hi) = (b.lo - self.at, b.hi - self.at);
        (0..6).any(|face| {
            let a = face / 2;
            let (w0, w1) = if face & 1 == 0 { (lo[a], hi[a]) } else { (-hi[a], -lo[a]) };
            if w1 <= 0.0 { return false; }
            let w0 = w0.max(1e-3);
            let span = |i: usize| {
                let l = if lo[i] < 0.0 { lo[i] / w0 } else { lo[i] / w1 };
                let h = if hi[i] > 0.0 { hi[i] / w0 } else { hi[i] / w1 };
                (l <= 1.0 && h >= -1.0).then(|| [l, h].map(|x| (((x.clamp(-1.0, 1.0) + 1.0) * 0.5 * N as f32) as usize).min(N - 1)))
            };
            let (Some(x), Some(y)) = (span((a + 1) % 3), span((a + 2) % 3)) else { return false };
            farther(&self.faces[face], near, x, y)
        })
    }
}

/// is any texel of the rectangle farther than `near`?
fn farther(all: &[f32], near: f32, x: [usize; 2], y: [usize; 2]) -> bool {
    fn go(all: &[f32], near: f32, x: [usize; 2], y: [usize; 2], level: u32, u: usize, v: usize) -> bool {
        let size = 1 << level;
        let (u0, v0) = (u * size, v * size);
        if u0 > x[1] || v0 > y[1] || u0 + size <= x[0] || v0 + size <= y[0] { return false; }
        let start: usize = (0..level).map(|l| (N >> l) * (N >> l)).sum();
        if all[start + u + (N >> level) * v] <= near { return false; }
        if level == 0 || (u0 >= x[0] && v0 >= y[0] && u0 + size - 1 <= x[1] && v0 + size - 1 <= y[1]) { return true; }
        (0..4).any(|i| go(all, near, x, y, level - 1, 2 * u + (i & 1), 2 * v + (i >> 1)))
    }
    go(all, near, x, y, N.trailing_zeros(), 0, 0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reason { Eye, Turn, Step }

impl Reason {
    /// The old score measures apparent splat width, smaller goes first.
    /// Give siblings one score. Negative scores already repair exposed holes.
    pub fn priority(self, score: f32) -> f32 {
        if score < 0.0 { return score; }
        match self {
            Self::Eye => score * 0.15,
            Self::Step => score + 3.0,
            Self::Turn => score,
        }
    }
}

pub struct Piece {
    pub bounds: Aabb,
    pub level: i32,
    // The existing screen footprint and thin sheet tests, at this distance.
    pub split: bool,
}

struct Card { pipe: wgpu::ComputePipeline, layout: wgpu::BindGroupLayout, ub: wgpu::Buffer, out: wgpu::Buffer }

#[derive(Default)]
pub struct Sight {
    card: Option<Card>,
    /// the set in use, its first view the eye's, and where the eye stood for it
    views: Vec<View>,
    from: Vec3,
    toward: Vec3,
    /// the set being made: what was asked, how many are sent, what is on its way and what has come
    asked: Option<(Vec3, Vec3, Look)>,
    sent: usize,
    coming: Vec<Back>,
    new: Vec<View>,
    stale: bool,
    eye: Vec3,
    known: RefCell<HashMap<[u32; 4], u8>>,
    gaze: Vec3,
    looked: Vec3,
    hits: Vec<Vec3>,
}

impl Sight {
    pub fn new(g: &Gpu, pipe: wgpu::ComputePipeline, layout: wgpu::BindGroupLayout) -> Self {
        let buf = |size, usage| g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
        let ub = buf(std::mem::size_of::<Look>() as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let out = buf((4 + RAYS) as u64 * 4, wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
        Self { card: Some(Card { pipe, layout, ub, out }), ..Self::default() }
    }

    /// a new plan: what is in use stays until the new one has been looked through
    pub fn renew(&mut self) { self.stale = true; }

    fn send(&mut self, g: &Gpu, f: &Field) {
        let (Some(card), Some((eye, ahead, mut look))) = (&self.card, self.asked) else { return };
        let off = [Vec3::ZERO, ahead, Vec3::X * STEP, Vec3::NEG_X * STEP, Vec3::Z * STEP, Vec3::NEG_Z * STEP][self.sent / 2];
        let half = self.sent % 2;
        look.eye = eye.extend(3.0 * half as f32).to_array();
        look.off = off.extend(look.off[3]).to_array();
        g.queue.write_buffer(&card.ub, 0, bytemuck::bytes_of(&look));
        let bg = g.bind(&card.layout, &[&card.ub, &card.out]);
        let mut e = g.dev.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_compute_pass(&Default::default());
            p.set_pipeline(&card.pipe);
            p.set_bind_group(0, &f.bg, &[]);
            p.set_bind_group(1, &bg, &[]);
            p.dispatch_workgroups(N as u32 / 8, N as u32 / 8, 3);
        }
        // half a view in a picture: a whole one was 10 ms of the card
        let back = (half == 1).then(|| {
            let back = g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: (4 + RAYS) as u64 * 4, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            e.copy_buffer_to_buffer(&card.out, 0, &back, 0, back.size());
            back
        });
        crate::timeline::send(g, e, "sight");
        if let Some(back) = back { self.coming.push(Back::of(&back)); }
        self.sent += 1;
    }

    fn receive(&mut self) {
        while let Some(got) = self.coming.first().and_then(|b| b.come::<f32>()) {
            self.coming.remove(0);
            let Some(v) = got else { self.asked = None; self.coming.clear(); self.new.clear(); return };
            self.new.push(View::new(Vec3::new(v[0], v[1], v[2]), &v[4..]));
        }
        if self.new.len() == VIEWS {
            /* a development tool: SIGHT=1 tells of each set how far its views look */
            if std::env::var("SIGHT").is_ok() {
                let v: Vec<String> = self.new.iter().map(|v| { let top: Vec<f32> = v.faces.iter().map(|f| f[f.len() - 1].min(999.0)).collect(); let mut mid: Vec<f32> = v.faces.iter().flat_map(|f| f[..N * N].iter().copied()).collect(); mid.sort_by(f32::total_cmp); format!("{:.0} med {:.1} far {:.0}%{:.0?}", v.at, mid[mid.len() / 2], mid.iter().filter(|&&d| d > 999.0).count() as f32 / mid.len() as f32 * 100.0, top) }).collect();
                println!("SIGHT {:?} asked before {} cached", v.first(), self.known.borrow().len());
            }
            self.views = std::mem::take(&mut self.new);
            self.from = self.asked.take().map_or(self.from, |a| a.0);
            self.known.get_mut().clear();
        }
    }

    pub fn update(&mut self, engine: &Engine, eye: Vec3, gaze: Vec3, ahead: Vec3) -> Vec3 {
        let Some(f) = &engine.field else { return ahead };
        if gaze == Vec3::ZERO {
            self.hits.clear();
            self.gaze = gaze;
        } else if self.looked.distance_squared(eye) >= 1.0 || self.gaze.dot(gaze) <= 0.97 {
            self.looked = eye;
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
        self.receive();
        // somewhere else all at once: nothing is known of what can be seen from here
        if !self.views.is_empty() && self.from.distance(eye) > 4.0 { self.views.clear(); self.known.get_mut().clear(); }
        let reach = ahead.length().clamp(0.0, 5.0);
        let ahead = ahead.clamp_length_max(5.0);
        let mut look = Look { eye: [0.0; 4], off: [0.0; 4], doors: [[0.0; 4]; 2 * DOORS] };
        let mut doors = 0;
        for &h in &f.plan.things {
            if doors == DOORS { break; }
            if !engine.mechanisms.shut(h) { continue; }
            let along = Quat::from_rotation_y(h.yaw) * Vec3::X;
            let at = h.pivot + along * h.width * h.side() * 0.5 + Vec3::Y * h.height * 0.5
                + Quat::from_rotation_y(h.yaw) * Vec3::Z * h.middle();
            // A hand can reach the handle before the next pieces arrive.
            if eye.distance(at) < reach.max(STEP) + h.width + 1.7 { continue; }
            look.doors[2 * doors] = at.extend(h.width * 0.5 - 0.01).to_array();
            look.doors[2 * doors + 1] = along.extend(h.height * 0.5 - 0.01).to_array();
            doors += 1;
        }
        look.off[3] = doors as f32;
        if self.asked.is_none() {
            let old = self.views.is_empty() || self.stale || self.from.distance(eye) > 1.5
                || reach > 0.8 && self.toward.distance(ahead) > 3.0;
            if old {
                self.stale = false;
                self.asked = Some((eye, ahead, look));
                self.toward = ahead;
                self.sent = 0;
                self.new.clear();
            }
        }
        if self.sent < 2 * VIEWS { self.send(&engine.g, f); }
        // the second visit goes where the walker can get, not through a wall
        match self.views.get(1) { Some(v) if reach > 0.8 => v.at - self.from, _ => ahead }
    }

    /// which view sees the box first: 0 the eye's own
    fn seen(&self, b: Aabb) -> Option<usize> {
        /* a development tool: NOSIGHT=1 takes everything for visible, to compare */
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if self.views.is_empty() || *OFF.get_or_init(|| std::env::var("NOSIGHT").is_ok()) { return Some(0); }
        let key = [b.lo.x.to_bits(), b.lo.y.to_bits(), b.lo.z.to_bits(), (b.hi.x - b.lo.x).to_bits()];
        let v = *self.known.borrow_mut().entry(key).or_insert_with(|| {
            // Allow a surface on either side of a face, including splat radius.
            let b = b.grow(0.6);
            if b.has(self.eye) { return 0; }
            self.views.iter().position(|v| v.sees(b)).map_or(u8::MAX, |i| i as u8)
        });
        (v != u8::MAX).then_some(v as usize)
    }

    /// no line of sight from here or from where the walker can be in a moment
    pub fn hidden(&self, b: Aabb) -> bool { self.seen(b).is_none() }

    // Answer one octree step at a time.
    pub fn wanted(&self, p: Piece) -> (i32, Reason) {
        if !p.split { return (p.level, Reason::Turn); }
        let b = p.bounds.grow(0.15);
        let why = if self.hits.iter().any(|&h| b.has(h)) { Reason::Eye }
            else if self.seen(p.bounds) == Some(0) { Reason::Turn } else { Reason::Step };
        (p.level - 1, why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// a room: walls `d` off in every direction
    fn round(d: f32) -> Vec<f32> { vec![d; RAYS] }
    fn cube(x: f32, y: f32) -> Aabb { let lo = Vec3::new(x, y, -0.5); Aabb { lo, hi: lo + 1.0 } }

    #[test]
    fn what_lies_behind_the_walls_is_hidden_at_any_distance() {
        let mut s = Sight::default();
        assert!(!s.hidden(cube(200.0, 0.0)));
        s.views = vec![View::new(Vec3::ZERO, &round(5.0))];
        for (x, y) in [(10.0, 0.0), (200.0, 0.0), (0.0, -30.0), (-90.0, 60.0)] { assert!(s.hidden(cube(x, y))); }
        assert!(!s.hidden(cube(3.0, 0.0)));
        assert!(!s.hidden(cube(5.2, 0.0)));
    }

    #[test]
    fn a_slit_of_one_ray_and_a_step_to_the_side_open_it() {
        let mut deep = round(5.0);
        // the ray just beside the middle of the face towards +x
        deep[N / 2 + N * (N / 2)] = 1e4;
        let mut s = Sight::default();
        s.views = vec![View::new(Vec3::ZERO, &deep)];
        assert!(!s.hidden(cube(200.0, 0.0)));
        assert!(s.hidden(cube(200.0, 60.0)));
        assert!(s.hidden(cube(-200.0, 0.0)));
        let mut s = Sight::default();
        s.views = vec![View::new(Vec3::ZERO, &round(5.0)), View::new(Vec3::Z * 2.0, &round(30.0))];
        let p = Piece { bounds: cube(20.0, 0.0), level: 1, split: true };
        assert_eq!(s.wanted(p), (0, Reason::Step));
    }
}
