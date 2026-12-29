//! What is known of the rock round the body, and whether it is still true. The card works out a block of the field, 3.9 m wide, and hands it back some pictures later. Meanwhile the solids may become others: a wider plan, something that has grown, a covering. So the solids have a number that goes up whenever some of them change that reach into a block, and a block bears the number it was asked for with.
//! Three rules, for whoever moves or decides anything:
//! 1. What a body asks about in one step is a `Need`: one box, the same for laying a block, for telling whether a block is one of this place, and for how far one may go in it. However the body is turned, and however small it makes itself.
//! 2. Outside a block nobody knows anything (`Feel::tell`). A body goes only so far as its need stays in a block that is known (`Feel::lets`): beyond, its time stands still until the next one comes. So that this never happens on the way, the way is covered without a gap (`due`), from here to where the body will be when a block that is asked for now arrives. A fall at 25 m/s needs two or three blocks a picture for that where the pictures are slow.
//! 3. One walks by the best block there is (`known`): a true one, or for half a second one of which something has changed since. Whoever has to decide something once and for all (may one arrive here, is this a safe checkpoint) goes only by a true one (`sure_of`).
use crate::engine::Feel;
use glam::*;
/// between two values of a block, and from its first to its last
pub const STEP: f32 = 0.125; const WIDE: f32 = 31.0 * STEP;
/// how far below the feet, above them and beside them a body asks in one step (play.rs: `room`, `ledge`, `clear`)
const BELOW: f32 = 0.85; const ABOVE: f32 = 1.90; const BESIDE: f32 = 0.50;
/// so far from where it should lie a block does as well; so many are kept, and so many may be on their way; so long (s) one walks by one that is out of date
const STALE: f32 = 0.25; const KEPT: usize = 12; const MOST: usize = 12; const OLD: f32 = 0.5;
/// where a block begins that has this in its middle
pub fn corner(mid: Vec3) -> Vec3 { ((mid - WIDE * 0.5) / STEP).round() * STEP }
/// what a body has to know of the rock to move by a step, in the place itself
#[derive(Clone, Copy, Debug)] pub struct Need { pub lo: Vec3, pub hi: Vec3 }
impl Need {
    pub fn of(feet: Vec3, up: Vec3) -> Need { let (a, b) = (feet - up * BELOW, feet + up * ABOVE); let side = (Vec3::ONE - up * up).max(Vec3::ZERO).map(f32::sqrt) * BESIDE; Need { lo: a.min(b) - side, hi: a.max(b) + side } }
    pub fn mid(&self) -> Vec3 { (self.lo + self.hi) * 0.5 }
    fn on(&self, by: Vec3) -> Need { Need { lo: self.lo + by, hi: self.hi + by } }
    /// does it lie within a block that begins there?
    fn within(&self, lo: Vec3) -> bool { self.lo.cmpge(lo - 1e-4).all() && self.hi.cmple(lo + WIDE + 1e-4).all() }
    /// what part of this way (0 to 1) it can go before it sticks out of that block
    fn part(&self, lo: Vec3, way: Vec3) -> f32 { if !self.within(lo) { return 0.0; } (0..3).map(|i| { let room = if way[i] > 0.0 { lo[i] + WIDE - self.hi[i] } else { self.lo[i] - lo[i] }; if way[i].abs() < 1e-6 { 1.0 } else { room.max(0.0) / way[i].abs() } }).fold(1.0, f32::min) }
}
impl Feel {
    /// None: that is outside, and nobody knows
    pub fn tell(&self, p: Vec3) -> Option<f32> { let q = (p - self.lo) / self.step; (q.cmpge(Vec3::ZERO).all() && q.cmple(Vec3::splat(31.0)).all()).then(|| self.at(p)) }
    pub fn holds(&self, n: &Need) -> bool { n.within(self.lo) }
    /// What part of this way (0 to 1) is there before one would need to know what lies outside
    pub fn lets(&self, n: &Need, way: Vec3) -> f32 { n.part(self.lo, way) }
}
/// one that is there: the number it was asked for with, and how long ago
struct Block { feel: Feel, turn: u32, age: f32 }
/// one that is on its way
struct Asked { lo: Vec3, turn: u32, age: f32 }
pub struct Ground { have: Vec<Block>, ask: std::collections::VecDeque<Asked>, turn: u32, /// what the body needs, how fast it goes (m/s), how long a block is on its way, and how long the last picture took
    at: Option<Need>, go: Vec3, late: f32, beat: f32 }
impl Default for Ground { fn default() -> Self { Ground { have: vec![], ask: Default::default(), turn: 0, at: None, go: Vec3::ZERO, late: 0.05, beat: 0.0 } } }
impl Ground {
    /// the newest there is, wherever it lies
    pub fn feel(&self) -> Option<&Feel> { self.have.last().map(|b| &b.feel) }
    pub fn sure(&self) -> Option<&Feel> { self.have.iter().rev().find(|b| b.turn == self.turn).map(|b| &b.feel) }
    /// the number of the newest block: another one, another rock, perhaps
    pub fn turn(&self) -> u32 { self.have.last().map_or(0, |b| b.turn) }
    /// what a body that needs this and is going this way walks by, and its number: the one that is true, then the one that lets it go farthest. None: it cannot stir
    pub fn known(&self, n: &Need, way: Vec3) -> Option<(&Feel, u32)> { let far = |b: &Block| b.feel.lets(n, way); self.have.iter().filter(|b| b.feel.holds(n) && (b.turn == self.turn || b.age < OLD)).max_by(|a, b| a.turn.cmp(&b.turn).then(far(a).total_cmp(&far(b)))).map(|b| (&b.feel, b.turn)) }
    /// what a decision about this body may be made by
    pub fn sure_of(&self, n: &Need) -> Option<&Feel> { self.have.iter().rev().find(|b| b.turn == self.turn && b.feel.holds(n)).map(|b| &b.feel) }
    /// how far it is to the rock from here, by the newest that knows it
    pub fn tell(&self, p: Vec3) -> Option<f32> { self.have.iter().rev().find_map(|b| b.feel.tell(p)) }
    /// the number the solids have now
    pub fn number(&self) -> u32 { self.turn }
    /// the body has gone elsewhere: nothing that is known, or on its way, is the rock there
    pub fn forget(&mut self) { self.have.clear(); self.ask.clear(); self.at = None; self.go = Vec3::ZERO; }
    /// other solids, all of them
    pub fn renew(&mut self) { self.turn += 1; }
    /// other solids in this box: does it matter here?
    pub fn change(&mut self, lo: Vec3, hi: Vec3) { let near = |b: Vec3| lo.cmple(b + WIDE + 0.5).all() && hi.cmpge(b - 0.5).all(); if self.have.iter().any(|h| near(h.feel.lo)) || self.ask.iter().any(|a| near(a.lo)) { self.turn += 1; } }
    /// Once in a picture, when the body has moved: what it needs now, how much of the time it could go on (`Body::goes`), and how long the picture took. How fast it is, is told by where it gets to: what it means to do says little on a stair or against a wall. One that waits goes on as fast as before, and one that was put elsewhere stands
    pub fn pass(&mut self, n: &Need, lived: f32, dt: f32) { for a in &mut self.ask { a.age += dt; } for b in &mut self.have { b.age += dt; } self.beat = dt; let was = self.at.replace(*n); if let Some(w) = was.filter(|_| lived > 1e-4) { let by = n.mid() - w.mid(); if by.length() < 60.0 * lived { self.go += (by / lived - self.go) * (1.0 - (-lived / 0.05).exp()); } else { self.go = Vec3::ZERO; } } }
    /// Where the blocks begin that are to be asked for now: as many as are needed so that the way is covered, from here to where the body will be when they come and a picture and a half farther; and one that has the place where it will be in its middle, for it may turn aside there. None that is here already and true, or on its way
    pub fn due(&self) -> Vec<Vec3> { let Some(n) = self.at else { return vec![] }; let mut out: Vec<Vec3> = vec![]; let true_ones: Vec<Vec3> = self.have.iter().map(|b| (b.feel.lo, b.turn)).chain(self.ask.iter().map(|a| (a.lo, a.turn))).filter(|b| b.1 == self.turn).map(|b| b.0).collect(); let v = self.go.length(); let dir = self.go / v.max(1e-6); let long = v * (self.late + self.beat * 1.5);
        let mut s = 0.0; for _ in 0..MOST { let p = n.on(dir * s); let mut far = true_ones.iter().chain(&out).map(|lo| if v < 1e-3 { p.within(*lo) as u32 as f32 } else { p.part(*lo, dir * 3.0) * 3.0 }).fold(0.0, f32::max); if far < 0.05 { out.push(corner(p.mid() + dir * if v < 1e-3 { 0.0 } else { 0.4 })); far = 0.8; } s += far; if s >= long { break; } }
        let lo = corner(n.mid() + self.go * (self.late + self.beat * 0.5)); if !true_ones.iter().chain(&out).any(|l| l.distance(lo) < STALE) { out.push(lo); }
        /* where all changes all the time two on their way to one place are enough */ out.retain(|lo| self.ask.iter().filter(|a| a.lo.distance(*lo) < STALE).count() < 2); out.truncate(MOST.saturating_sub(self.ask.len())); out }
    pub fn asked(&mut self, lo: Vec3) { self.ask.push_back(Asked { lo, turn: self.turn, age: 0.0 }); }
    /// where the block begins that comes next
    pub fn coming(&self) -> Option<Vec3> { self.ask.front().map(|a| a.lo) }
    /// It is there, or (None) the card has lost it, and it is asked for anew. If the solids have changed since, it is no more than the newest there is. Of too many the one goes that is out of date, then the one farthest off, and sooner one that lies behind
    pub fn came(&mut self, v: Option<Vec<f32>>) { let Some(a) = self.ask.pop_front() else { return }; let Some(v) = v else { return }; self.late += (a.age.min(0.4) - self.late) * 0.3; self.have.push(Block { feel: Feel { lo: a.lo, step: STEP, v }, turn: a.turn, age: a.age }); while self.have.len() > KEPT { let m = self.at.map_or(a.lo + WIDE * 0.5, |n| n.mid()); let far = |b: &Block| { let d = b.feel.lo + WIDE * 0.5 - m; d.length() * if d.dot(self.go) < 0.0 { 3.0 } else { 1.0 } }; let i = (0..self.have.len() - 1).max_by(|i, j| { let (p, q) = (&self.have[*i], &self.have[*j]); q.turn.cmp(&p.turn).then(far(p).total_cmp(&far(q))) }).unwrap(); self.have.remove(i); } }
}
#[cfg(test)] pub mod tests { use super::*; use crate::play::{Body, Turned, STAND};
    /// a block as the card would give it
    pub fn block(lo: Vec3, sd: &dyn Fn(Vec3) -> f32) -> Vec<f32> { (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * STEP)).collect() }
    /// the block a body has round it that has stood here for a while
    pub fn round(b: &Body, sd: &dyn Fn(Vec3) -> f32) -> Feel { let lo = corner(b.need().mid()); Feel { lo, step: STEP, v: block(lo, sd) } }
    fn ones() -> Option<Vec<f32>> { Some(vec![1.0; 32768]) }
    #[test] fn knows_what_is_out_of_date() { let mut g = Ground::default(); g.renew(); let n = Need::of(vec3(10.0, 0.0, 10.0), Vec3::Y); let lo = corner(n.mid()); let stand = |g: &mut Ground, by: Vec3| { g.pass(&n.on(by), 0.0, 0.0); g.due() }; assert!(g.due().is_empty(), "nobody has said where it is"); assert_eq!(stand(&mut g, Vec3::ZERO), [lo]); assert!(g.sure().is_none()); g.asked(lo); assert!(g.due().is_empty() && g.coming() == Some(lo)); g.came(ones()); assert!(g.sure().is_some() && g.due().is_empty() && stand(&mut g, Vec3::splat(0.05)).is_empty() && stand(&mut g, Vec3::splat(0.3)).len() == 1); stand(&mut g, Vec3::ZERO);
        /* the wide plan takes the place of the narrow one, and nobody has moved */ let t = g.turn(); g.renew(); assert!(g.sure().is_none() && g.feel().is_some() && g.turn() == t && g.due() == [lo]);
        /* and once more while the block is on its way: what comes is not good enough to arrive on, and another is asked for */ g.asked(lo); g.renew(); g.came(ones()); assert!(g.sure().is_none() && g.feel().is_some() && g.due() == [lo]); g.asked(lo); g.came(ones()); assert!(g.sure().is_some() && g.turn() != t); /* it changes with every picture: two are on their way, no more */ for _ in 0..5 { g.renew(); for l in g.due() { g.asked(l); } } assert_eq!(g.ask.len(), 2); while g.coming().is_some() { g.came(ones()); } g.asked(lo); g.came(ones());
        /* something grows: far away it does not matter, close by it does, also for the block that is only on its way */ g.change(vec3(30.0, 0.0, 10.0), vec3(31.0, 3.0, 11.0)); assert!(g.sure().is_some()); g.change(vec3(11.0, 0.0, 9.0), vec3(18.0, 3.0, 13.0)); assert!(g.sure().is_none()); let far = lo + vec3(30.0, 0.0, 0.0); g.asked(far); g.change(far + 1.0, far + 2.0); g.came(ones()); assert!(g.sure().is_none()); g.asked(far); g.came(ones()); assert!(g.sure().is_some());
        g.asked(lo); g.forget(); g.came(ones()); assert!(g.feel().is_none() && g.due().is_empty() && stand(&mut g, Vec3::ZERO) == [lo], "of the place one has left nothing arrives"); /* the card has lost it */ g.asked(lo); g.came(None); assert!(g.feel().is_none() && g.due() == [lo]); }
    /// by rock that has changed one walks half a second, no longer; by one that is true for ever
    #[test] fn old_rock_carries_a_moment() { let n = Need::of(Vec3::ZERO, Vec3::Y); let mut g = Ground::default(); g.asked(corner(n.mid())); g.came(ones()); let secs = |g: &mut Ground| { let mut t = 0; while g.known(&n, Vec3::ZERO).is_some() && t < 600 { g.pass(&n, 1.0 / 60.0, 1.0 / 60.0); t += 1; } t }; assert_eq!(secs(&mut g), 600); g.renew(); assert_eq!(secs(&mut g), 0); g.asked(corner(n.mid())); g.came(ones()); g.renew(); assert!((28..33).contains(&secs(&mut g))); assert!(g.sure_of(&n).is_none()); }
    /// Outside nobody knows anything, and however one is turned the block that is laid round a body holds what it needs: upside down in a hall one once waited for ever
    #[test] fn laid_and_looked_for_alike() { for up in [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z, vec3(0.6, 0.8, 0.0)] { for high in [0.4, 0.95, STAND] { for k in 0..40 { let mut b = Body::new(Vec3::splat(k as f32 * 0.0371) + vec3(-7.0, 3.0, 11.0), 0.3); b.turn = Quat::from_rotation_arc(Vec3::Y, up); b.high = high; let n = b.need(); let f = Feel { lo: corner(n.mid()), step: STEP, v: vec![] }; assert!(f.holds(&n) && Turned { f: &f, q: b.turn }.holds(&b), "{up} {high}"); /* and there is some room to go every way */ for w in [Vec3::X, Vec3::Y, Vec3::Z] { assert!(f.lets(&n, w * 0.45) == 1.0 && f.lets(&n, w * -0.45) == 1.0, "{up}"); } assert!(f.lets(&n, up * -20.0) < 0.1 && f.lets(&n, Vec3::ZERO) == 1.0); } } }
        let f = Feel { lo: Vec3::ZERO, step: STEP, v: vec![2.0; 32768] }; assert_eq!((f.tell(Vec3::ONE), f.tell(vec3(1.0, -0.01, 1.0)), f.tell(vec3(1.0, 1.0, 3.9))), (Some(2.0), None, None)); assert_eq!(f.at(vec3(1.0, 5.0, 1.0)), 0.0, "nobody stands or falls where nothing is known"); }
    /// The game in small: the rock comes `late` pictures after it was asked for, each of them lasts `dt`. Gives where the body was after each picture, and what part of its time it had to wait
    pub fn play(b: &mut Body, sd: &dyn Fn(Vec3) -> f32, late: usize, dts: &dyn Fn(usize) -> f32, wish: Vec3, n: usize) -> (Vec<Vec3>, f32) { let mut g = Ground::default(); let mut on: std::collections::VecDeque<(usize, Vec3)> = Default::default(); let (mut way, mut lost, mut all) = (vec![], 0.0, 0.0); for i in 0..n { let dt = dts(i); while on.front().is_some_and(|a| a.0 <= i) { let (_, lo) = on.pop_front().unwrap(); g.came(Some(block(lo, sd))); } let left = b.goes(&g, wish, STAND, dt); if way.len() > 5 { lost += left; all += dt; } g.pass(&b.need(), dt - left, dt); for lo in g.due() { g.asked(lo); on.push_back((i + late, lo)); } way.push(b.feet); } (way, lost / f32::max(all, 1e-3)) }
    /// A fall of 32 m on to a ledge 30 cm thick, over a pit: at every rate of pictures, and with halts in between, one lands on the ledge. At a playable rate the fall is never held up; at 10 a second, or where the pictures halt, it takes a little longer
    #[test] fn nobody_falls_through() { let sd = |p: Vec3| { let slab = (p.y + 32.0).abs() - 0.15; slab.min(p.y + 80.0).min(6.0 - p.x.abs()).min(6.0 - p.z.abs()) }; let mut said = vec![]; for (fps, late, halts) in [(60.0f32, 3usize, false), (60.0, 5, false), (30.0, 3, false), (144.0, 4, false), (20.0, 3, false), (10.0, 3, false), (60.0, 3, true)] { let mut b = Body::new(Vec3::ZERO, 0.0); b.fall = true; let (way, held) = play(&mut b, &sd, late, &|i| if halts && i % 40 > 36 { 0.1 } else { 1.0 / fps }, Vec3::ZERO, (fps * 12.0) as usize); let t = way.iter().position(|p| p.y < -31.7).unwrap_or(99999) as f32 / fps; said.push(format!("{fps} a second, {late} late, halts {halts}: down after {t:.2} s, held up {:.1} %, ends at {:.2}", held * 100.0, b.feet.y)); assert!((b.feet.y + 31.85).abs() < 0.05 && !b.fall, "{said:?}"); assert!(held < if halts { 0.25 } else if fps < 15.0 { 0.12 } else if fps < 25.0 { 0.01 } else { 1e-3 }, "{said:?}"); } println!("{}", said.join("\n")); }
    /// Walking, running, jumping down a stair, and turning on the spot: nobody ever has to wait for the rock
    #[test] fn walking_is_never_held_up() { let sd = |p: Vec3| { let k = (-p.z / 1.4).floor().clamp(0.0, 40.0); let stair = |k: f32| p.y + k * 0.55; (stair(k).max(-(p.z + k * 1.4))).min(stair(k + 1.0)).min(3.0 - p.x.abs()) }; for (fps, late) in [(60.0f32, 3usize), (60.0, 5), (30.0, 3), (25.0, 4)] { for v in [3.0, 4.6, 11.0] { let mut b = Body::new(vec3(0.0, 0.0, 2.0), 0.0); let (way, held) = play(&mut b, &sd, late, &|_| 1.0 / fps, vec3(0.0, 0.0, -v), (fps * 8.0) as usize); assert!(held < 1e-3 && way.last().unwrap().z < -8.0, "{fps} {late} {v}: held up {:.2} %, got to {}", held * 100.0, way.last().unwrap()); } } }
}
