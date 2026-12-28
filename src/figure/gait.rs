//! Hands, knees and feet: each either stands on a spot of rock and carries, or swings to the next one. Feet, crawling and creeping are the same few rules with other numbers (`Rule`): there is no recorded walk.
//! A standing limb is held by friction alone (solve.rs): if the pull is stronger it slides, and that is a slip.
use super::{build::*, drive::Aim, pose::*, rock::*, solve::*, *};

/// what a limb stands on
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Tip { Sole, Knee, Toe, Palm }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum State { Free, Stands, Swings }
#[derive(Clone, Copy, Debug)]
pub struct Limb { pub arm: bool, pub s: usize, pub tip: Tip, pub state: State,
    /// a hand on the wall for balance: it carries no weight
    pub leans: bool,
    /// seconds in this state; how long the swing takes; seconds without touching anything while it should stand
    pub t: f32, pub long: f32, pub off: f32,
    /// the swing of its two points (heel and ball; for knee, toe and hand both are the same) from, to; the highest it must pass over
    from: [Vec3; 2], pub to: [Vec3; 2], over: f32, aimed: u32,
    /// where it is to come down as judged last: `to` goes over to it without a jerk
    pub goal: ([Vec3; 2], f32),
    /// the way toes or fingers point; how the sole lay on the rock when it came down (heel to ball)
    pub toe: Vec3, pub flat: Vec3,
    /// how far the standing sole is rolled up over its ball (radians)
    pub roll: f32,
    /// where heel and ball rest as long as the foot stands, and the rock's normal there: found once, when it comes down (`plant`), held by the solver (`Skin::plant`). None: that end hangs over an edge
    pub plant: [Option<(Vec3, Vec3)>; 2],
    /// share of the body's weight it is asked to carry
    pub share: f32 }
impl Limb { pub fn shift(&mut self, by: Vec3) { for p in self.from.iter_mut().chain(&mut self.to).chain(&mut self.goal.0) { *p += by; } self.over += by.y; self.goal.1 += by.y; for p in self.plant.iter_mut().flatten() { p.0 += by; } } }
pub fn limbs() -> [Limb; 4] { std::array::from_fn(|l| Limb { arm: l < 2, s: l % 2, tip: if l < 2 { Tip::Palm } else { Tip::Sole }, state: State::Free, leans: false, t: 0.0, long: 0.3, off: 0.0, from: [Vec3::ZERO; 2], to: [Vec3::ZERO; 2], over: 0.0, aimed: 0, goal: ([Vec3::ZERO; 2], 0.0), toe: Vec3::NEG_Z, flat: Vec3::NEG_Z, roll: 0.0, plant: [None; 2], share: 0.0 }) }

/// How one pair of limbs goes. stride: m from one print of a limb to its next; duty: share of the time it stands; lift: how high it swings over what lies there; quick: the shortest swing (s); out, fore: where it stands under (or before) its joint
#[derive(Clone, Copy, Debug)] pub struct Rule { pub tip: Tip, pub stride: f32, pub duty: f32, pub lift: f32, pub quick: f32, pub out: f32, pub fore: f32, /// how much further it stays behind than it reached ahead: a foot rolls off over its ball
    pub trail: f32 }
/// up or down no more than this in one step
const REACH: f32 = 0.45;
/// a sole rises no further than this over its ball (radians)
pub const ROLL: f32 = 0.95;

/// a spot found for a limb: where its two points come to lie (their middles, a skin's thickness over the rock)
struct Spot { at: [Vec3; 2], cost: f32 }

impl Figure {
    /// None: this limb has nothing to stand on in this stance
    fn rule(&self, l: usize, v: f32) -> Option<Rule> { let z = &self.sizes; let s = z.kind.height / DEFAULT.height; let side = self.side.abs(); let arm = l < 2; let raise = if arm { self.tight.raise[l] } else { 0.0 }; let drawn = self.drawn(l); let inside = |out: f32| out.min((self.feel.aside[l] - 0.07).max(0.06));
        Some(match (self.stance, arm) {
            // 0.66 m a step at 1.4 m/s (more would need hips that tip and heels that strike, which these feet do not have), longer steps when faster; running, both feet are off the ground for a moment
            (Stance::Upright, false) => { let run = ((v - 1.7) / 1.5).clamp(0.0, 1.0); let bent = ((self.sizes.hip - self.wish.pose.hip) / (0.3 * s)).clamp(0.0, 1.0); Rule { tip: Tip::Sole, stride: (1.32 * s * (v / 1.4).max(0.0).sqrt()).clamp(0.55, 2.2) * (1.0 - 0.6 * side) * (1.0 - 0.3 * bent), duty: 0.62 - 0.22 * run, lift: 0.07 + 0.05 * run, quick: 0.28, out: (z.hips_apart + 0.01) * (1.0 - side) + 0.16 * s * side, fore: 0.0, trail: 0.07 * s * (1.0 - side) } }
            (Stance::Crawl, false) => Rule { tip: Tip::Knee, stride: (0.62 * s * (v / 0.6).max(0.0).sqrt()).clamp(0.3, 0.75), duty: 0.62, lift: 0.03, quick: 0.2, out: inside(z.hips_apart + 0.02), fore: 0.0, trail: 0.0 },
            (Stance::Crawl, true) => Rule { tip: Tip::Palm, stride: (0.62 * s * (v / 0.6).max(0.0).sqrt()).clamp(0.3, 0.75), duty: 0.62, lift: 0.05, quick: 0.2, out: inside(z.shoulder * (1.0 - 0.3 * raise)), fore: 0.05 + 0.25 * raise, trail: 0.0 },
            // knees need room to the side to push from; without it only the ankles are left, and short steps, and the toes trail as far behind
            // as a leg reaches that folds no further than the knee has room (nearer than that the shin would swing out and catch)
            (Stance::Lie, false) => { let half = 0.5 * z.leg_long(); let bow = 0.10 * s; let straight = 2.0 * (half * half - bow * bow).sqrt() + 0.86 * (z.sole - z.heel) + 0.06 * s; let behind = 0.76 * s + (straight - 0.76 * s) * drawn; Rule { tip: Tip::Toe, stride: (0.34 - 0.22 * drawn) * s, duty: 0.66, lift: 0.015, quick: 0.25, out: inside(z.hips_apart + 0.10 * (1.0 - drawn)), fore: -behind, trail: 0.0 } }
            (Stance::Lie, true) => Rule { tip: Tip::Palm, stride: 0.34 * s, duty: 0.66, lift: 0.02, quick: 0.25, out: inside((z.shoulder + 0.03) * (1.0 - 0.5 * raise)), fore: (0.26 + 0.12 * raise.max(2.5 * drawn)) * s, trail: 0.0 },
            _ => return None }) }
    /// from the spine to the outside of this shoulder, as it is held now
    pub(super) fn half(&self, s: usize) -> f32 { self.sizes.shoulder + SHOULDER - self.sizes.tuck * self.tight.raise[s] }
    /// 0: room enough to spread elbows and knees; 1: only as much as the shoulders take, so arms go ahead and legs lie straight behind
    fn drawn(&self, l: usize) -> f32 { if self.stance == Stance::Upright { return 0.0; } let own = if l < 2 { self.half(l) } else { self.sizes.hips_apart + KNEE + self.sizes.bulk[4] }; 1.0 - ((self.feel.aside[l] - own - 0.04) / 0.24).clamp(0.0, 1.0 - self.tight.bump[l]) }
    fn tip_nodes(l: &Limb) -> [usize; 2] { match l.tip { Tip::Sole => [heel(l.s), ball(l.s)], Tip::Knee => [knee(l.s); 2], Tip::Toe => [ball(l.s); 2], Tip::Palm => [hand(l.s); 2] } }
    fn tip_skins(l: &Limb) -> [usize; 2] { match l.tip { Tip::Sole => [leg_skin(l.s) + 6, leg_skin(l.s) + 7], Tip::Knee => [leg_skin(l.s) + 2; 2], Tip::Toe => [leg_skin(l.s) + 7; 2], Tip::Palm => [arm_skin(l.s) + 4; 2] } }
    pub(super) fn tip(&self, l: &Limb) -> [Vec3; 2] { Self::tip_nodes(l).map(|n| self.body.nodes[n].x) }
    /// N on the tip, and the way out of the rock there
    pub(super) fn tip_load(&self, l: &Limb) -> (f32, Vec3) { let [a, b] = Self::tip_skins(l).map(|k| &self.body.skins[k]); let n = if a.load > b.load { a.n } else { b.n }; (if l.tip == Tip::Sole { a.load + b.load } else { a.load }, n) }
    /// the joint a limb hangs from
    pub(super) fn root(&self, l: &Limb) -> End { if l.arm { self.shoulder(l.s) } else { self.hip(l.s) } }
    /// where toes point: ahead; sideways in a slot, each foot outwards
    fn toe_for(&self, l: &Limb) -> Vec3 { let f = facing(self.yaw); let r = f.cross(Vec3::Y); let o = r * hand_of(l.s); if l.arm { return (f + o * 0.15).normalize(); } let side = self.side.abs(); (f * (1.0 - side) + o * (side + 0.12 * (1.0 - side))).normalize() }
    /// the spot on the level where a limb stands best while the body stands still
    fn home(&self, l: &Limb, r: &Rule) -> Vec3 { let f = facing(self.yaw); let right = f.cross(Vec3::Y); let o = right * (hand_of(l.s) * r.out); if r.tip == Tip::Sole { level(self.body.middle().0) + o + f * r.fore } else { let j = self.body.pos(self.root(l)); let mid = if l.arm { self.body.cores[CHEST].x } else { self.body.cores[PELVIS].x }; let along = f * (j - mid).dot(f); level(mid + along) + o + f * r.fore } }

    /// A standing foot rolls over its ball as the hip goes ahead of it: ankle and heel for this angle of the sole against the ground
    pub(super) fn rolled(&self, l: &Limb, angle: f32) -> (Vec3, Vec3) { let z = &self.sizes; let b = self.body.nodes[ball(l.s)].x; let side = l.flat.cross(Vec3::Y).normalize_or(Vec3::X); let d = Quat::from_axis_angle(side, -angle) * l.flat; let q = side.cross(d); (b - d * (z.sole - z.heel) + q * (z.ankle - SOLE), b - d * z.sole) }
    /// the angle the sole must have so that the leg reaches from this hip to it, if that is under `most`
    pub(super) fn roll(&self, l: &Limb, hip: Vec3, most: f32) -> f32 { let long = self.sizes.leg_long() * 0.99; let far = |a: f32| self.rolled(l, a).0.distance(hip); if far(0.0) <= long { return 0.0; } let (mut a, mut b) = (0.0, most); for _ in 0..6 { let m = 0.5 * (a + b); if far(m) > long { a = m; } else { b = m; } } b }

    /// The foot has come down: where do its two ends rest? The ball is moved the last millimetres on to the rock, then the heel is turned about it until it touches as well (or the other way round, if it is the heel that stands). Everything after this holds to these places
    fn plant(&mut self, rock: &dyn Rock, k: usize) {
        let mut l = self.limbs[k]; l.plant = [None; 2]; if l.tip != Tip::Sole { self.limbs[k] = l; return; } let [h, b] = self.tip(&l); let r = Self::tip_skins(&l).map(|k| self.body.skins[k].r); let long = self.sizes.sole; let mut asked = 0;
        let mut rest = |p: Vec3, r: f32| -> Option<(Vec3, Vec3)> { let mut p = p; let mut n = Vec3::Y; for i in 0..4 { let d = rock.at(p) - r; asked += 1; if d > 0.03 { return None; } if i > 0 && d.abs() < 0.001 { break; } n = rock.grad(p); asked += 3; p -= n * d.clamp(-0.02, 0.02); }
            // in the cleft between two stones the nearer one is not all that carries: both do
            let q = p + n * 0.012; let d = rock.at(q) - r; asked += 1; if d < 0.006 { let m = rock.grad(q); asked += 3; if m.dot(n) < 0.6 { n = (n + m).normalize_or(n); } } (rock.at(p) - r < 0.006 && n.y > 0.3).then_some((p, n)) };
        let (first, from, to, sign) = match rest(b, r[1]) { Some(q) => (Some(q), 1, h, -1.0), None => (rest(h, r[0]), 0, b, 1.0) }; let Some((p, n)) = first else { self.limbs[k] = l; return }; let other = 1 - from;
        // turned about the end that rests: never further than the rock is away, so it cannot go through
        let mut d = (to - p).normalize_or(l.toe); let side = d.cross(Vec3::Y).normalize_or(Vec3::X); let mut end = None; for _ in 0..10 { let q = p + d * long; let gap = rock.at(q) - r[other]; asked += 1; if gap.abs() < 0.0015 { let m = rock.grad(q); asked += 3; if m.y > 0.3 { end = Some((q, m)); } break; } d = Quat::from_axis_angle(side, -(gap / long).clamp(-0.2, 0.2)) * d; if d.y.abs() > 0.72 { break; } }
        l.plant[from] = Some((p, n)); l.plant[other] = end; /* where one end hangs the foot lies as on the level */ let d = if let Some((q, _)) = end { q - p } else { level(to - p) }; l.flat = (d * sign).normalize_or(l.toe); self.report.asked += asked; self.limbs[k] = l; }
    /// what the solver is to hold: the ball as long as the foot stands, the heel until it rolls off
    pub(super) fn pin(&mut self, k: usize, free: bool) { let l = self.limbs[k]; if l.arm { return; } let skins = [leg_skin(l.s) + 6, leg_skin(l.s) + 7]; let on = l.state == State::Stands && l.tip == Tip::Sole && !free; let down = if self.jump.is_some() { 0.0 } else { 30.0 + 0.25 * l.share * self.sizes.weight() }; for i in 0..2 { self.body.skins[skins[i]].plant = l.plant[i].filter(|_| on && (i == 1 || l.roll < 0.02)).map(|(p, n)| (p, n, down)); } }

    pub(super) fn release(&mut self) { for l in &mut self.limbs { if l.leans { l.leans = false; l.state = State::Free; l.t = 0.0; } } }

    /// Look for ground round `want`: nine spots 6 cm apart, felt from above. The flattest near the wished place wins; heel and ball must both be carried
    fn search(&mut self, rock: &dyn Rock, l: &Limb, want: Vec3, toe: Vec3, ground: f32) -> Option<Spot> {
        let across = toe.cross(Vec3::Y); let z = self.sizes; let r = Self::tip_skins(l).map(|k| self.body.skins[k].r); let two = l.tip == Tip::Sole; let mut asked = 0;
        // no higher than there is air: under a roof one feels from below it
        let top = if self.stance == Stance::Lie { (self.body.cores[if l.arm { CHEST } else { PELVIS }].x.y - ground).clamp(0.05, 0.2) } else if self.stance == Stance::Crawl { 0.32 } else { REACH + 0.04 }; let deep = if two { REACH } else { 0.3 };
        let mut feel = |x: Vec3| -> Option<Vec3> { for h in [top, top * 0.45, 0.07] { asked += 1; let p = vec3(x.x, ground + h, x.z); if rock.at(p) < 0.02 { continue; } asked += 6; return fall(rock, p, Vec3::NEG_Y, h + deep).map(|d| p - Vec3::Y * d); } None };
        let mut best: Option<Spot> = None; let mut slopes = 0;
        for (n, (i, k)) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)].into_iter().enumerate() { let c = want + toe * (i as f32 * 0.06) + across * (k as f32 * 0.06);
            let Some(mut a) = feel(c - toe * if two { z.sole * 0.5 } else { 0.0 }) else { continue }; let mut b = if two { match feel(c + toe * z.sole * 0.5) { Some(b) => b, None => continue } } else { a };
            // a tilted sole covers less ground: feel again where its two ends really come down
            if two { for _ in 0..2 { let t = (a.y - b.y) / z.sole; if t.abs() < 0.12 { break; } let half = z.sole * 0.5 / (1.0 + t * t).sqrt(); if let (Some(p), Some(q)) = (feel(c - toe * half), feel(c + toe * half)) { a = p; b = q; } } }
            // a sole tilted by more than 35 degrees slides off; a rock under its arch would carry it alone
            let tilt = (a.y - b.y).abs() / z.sole; if two && tilt > 0.7 { continue; } let arch = if two { feel(c).map_or(0.0, |m| (m.y - 0.5 * (a.y + b.y) - 0.012).max(0.0)) } else { 0.0 };
            let off = (i * i + k * k) as f32 * 0.0036; let cost = off.sqrt() * 0.8 + tilt * 0.35 + arch * 8.0 + (0.5 * (a.y + b.y) - ground).abs() * 0.08; if best.as_ref().is_some_and(|q| cost >= q.cost - 1e-4) { continue; }
            // the flank of a stone carries nobody for long: how steep is it under heel and ball?
            let steep = if two { let up = rock.grad(a + Vec3::Y * r[0]).y.min(rock.grad(b + Vec3::Y * r[1]).y); slopes += 6; (0.97 - up).max(0.0) } else { 0.0 }; let cost = cost + steep * 0.6 + if steep > 0.27 { 1.0 } else { 0.0 }; if best.as_ref().is_none_or(|q| cost < q.cost - 1e-4) { best = Some(Spot { at: [a + Vec3::Y * r[0], b + Vec3::Y * r[1]], cost }); }
            // good enough: level ground right where it was wanted
            if n == 0 && cost < 0.03 { break; } }
        self.report.asked += asked + slopes;
        // the skin is a ball: on a slope it touches beside its lowest point, so lift it until it just touches
        if let Some(s) = &mut best { for (p, r) in s.at.iter_mut().zip(r) { let d = rock.at(*p); self.report.asked += 1; if d < r { p.y += (r - d).min(0.03) * 1.05; } } } best }

    fn swing(&mut self, rock: &dyn Rock, k: usize, r: &Rule, v: Vec3) {
        let mut l = self.limbs[k]; let sp = v.length(); let tip = r.tip; let long = if sp > 0.12 { ((1.0 - r.duty) * r.stride / sp).clamp(r.quick, 0.45) } else { 0.32 };
        // it should be down again before the other one of the pair has to go: so the two keep step by themselves
        let other = self.limbs[k ^ 1]; let long = if sp > 0.12 && other.state == State::Stands && other.tip == tip { let behind = (self.home(&other, r) - self.print(&other)).dot(v / sp); long.min((r.duty * r.stride * 0.5 + r.trail - behind) / sp - 0.06).max(r.quick) } else { long };
        l.tip = tip; l.state = State::Swings; l.t = 0.0; l.long = long; l.leans = false; l.off = 0.0; l.aimed = 0; l.toe = self.toe_for(&l); l.from = self.tip(&l); l.to = l.from; l.over = l.from[0].y.max(l.from[1].y) + r.lift; self.limbs[k] = l; self.aim(rock, k, r, v); }
    /// where a standing limb has its print, on the level: the middle of the sole as it came down, though the heel may be up by now
    fn print(&self, l: &Limb) -> Vec3 { let b = self.tip(l)[1]; level(if l.tip == Tip::Sole { b - l.flat * (self.sizes.sole * 0.5) } else { b }) }
    /// how far ahead of its home a limb may come down: half a stride, but no further than the leg reaches from this height
    fn stretch(&self, l: &Limb, r: &Rule) -> f32 { let want = r.duty * r.stride * 0.5 - r.trail; if l.tip != Tip::Sole { return want; } let z = &self.sizes; let up = self.body.pos(self.root(l)).y - self.feel.ground - z.ankle; let long = z.leg_long() * 0.985; want.min((long * long - up * up).max(0.0).sqrt() + 0.5 * z.sole - z.heel + 0.02) }
    /// choose (again) where the swinging limb comes down
    fn aim(&mut self, rock: &dyn Rock, k: usize, r: &Rule, v: Vec3) {
        let mut l = self.limbs[k]; let sp = v.length(); let home = self.home(&l, r); let ahead = if sp > 0.12 { v * (l.long - l.t).max(0.0) + v / sp * self.stretch(&l, r) } else { Vec3::ZERO }; let ground = self.feel.ground; l.toe = self.toe_for(&l);
        for cut in [1.0, 0.6, 0.25] { if let Some(s) = self.search(rock, &l, home + ahead * cut, l.toe, ground) { l.goal.0 = s.at;
            // what lies between here and there: over it, not through it
            let (a, b) = (0.5 * (l.from[0] + l.from[1]), 0.5 * (s.at[0] + s.at[1])); let mut over = a.y.max(b.y); if self.stance != Stance::Lie { for t in [0.2, 0.4, 0.6, 0.8] { let p = a.lerp(b, t); let from = over.max(ground + 0.3); if let Some(d) = fall(rock, vec3(p.x, from, p.z), Vec3::NEG_Y, 1.0) { over = over.max(from - d + self.body.skins[Self::tip_skins(&l)[1]].r); } self.report.asked += 5; } }
            l.goal.1 = over + r.lift; if l.aimed == 0 { l.to = l.goal.0; l.over = l.goal.1; } l.aimed += 1; self.limbs[k] = l; return; } }
        // nothing to stand on anywhere: the limb hangs
        l.state = State::Free; l.t = 0.0; self.limbs[k] = l; }

    pub(super) fn gait(&mut self, rock: &dyn Rock, will: &Will) {
        let (mid, vel) = self.body.middle(); self.speed += (vel - self.speed) * (TICK * 12.0); let v = level(self.speed); let sp = v.length(); let limp = self.limp > 0.0;
        for k in 0..4 { let mut l = self.limbs[k]; l.t += TICK; let rule = if limp { None } else { self.rule(k, sp) }; let (load, n) = self.tip_load(&l); let mut fresh = false;
            if l.state == State::Swings && !l.leans { let k = (TICK / (0.4 * (l.long - l.t).max(0.0) + TICK)).min(1.0); for i in 0..2 { let d = l.goal.0[i] - l.to[i]; l.to[i] += d * k; } l.over += (l.goal.1 - l.over) * k; }
            match l.state {
                State::Stands => { if load < 2.0 { l.off += TICK; } else { l.off = 0.0; } if l.off > if l.t < 0.12 { 0.04 } else { 0.10 } || limp || self.stance == Stance::Swim || l.tip == Tip::Sole && l.roll > 0.9 * ROLL && load < 120.0 { /* unloaded, at the end of its leg, or behind for good: it lets go */ l.state = State::Free; l.t = 0.0; l.leans = false; } }
                State::Swings => { let done = l.t / l.long; let hit = load > 12.0 && n.y > 0.45 && done > 0.55; /* a foot that only brushes a stone on its way goes on */ let near = self.tip(&l)[1].distance(l.to[1]) < NEAR;
                    if limp || self.stance == Stance::Swim || rule.is_none() && !l.leans { l.state = State::Free; l.t = 0.0; }
                    else if hit && near || load > 40.0 && n.y > 0.45 && done > 0.9 || done >= 1.0 && near && load > 2.0 || done > 1.4 && load > 2.0 { l.state = State::Stands; l.t = 0.0; l.off = 0.0; l.flat = (l.to[1] - l.to[0]).normalize_or(l.toe); fresh = true; let p = self.tip(&l)[1]; if l.tip == Tip::Sole { let up = (p.y - self.tip(&self.limbs[k ^ 1])[1].y).abs().min(0.5); self.feel.rough += (up - self.feel.rough) * 0.4; } let skin = &self.body.skins[Self::tip_skins(&l)[1]]; let nv = self.body.nodes[Self::tip_nodes(&l)[1]].v;
                        self.report.touches.push(Touch { part: skin.part, left: l.s == 0, down: true, at: p - n * skin.r, up: n, ahead: l.toe, load: load.max(self.sizes.weight() * 0.5 * (!l.leans) as u8 as f32), speed: nv.length().max(0.3 + 0.35 * sp), slip: Vec3::ZERO, ground: skin.stuff.ground, wade: self.level.map_or(0.0, |w| (w - p.y).max(0.0)) }); }
                    else if done > 1.5 { l.state = State::Free; l.t = 0.0; } }
                // whatever comes down on rock that can carry it stands there
                State::Free => if let (Some(r), true) = (&rule, load > 15.0 && n.y > 0.5 && !limp) { if r.tip == l.tip { l.state = State::Stands; l.t = 0.0; l.off = 0.0; l.toe = self.toe_for(&l); let [h, p] = self.tip(&l); l.flat = (p - h).normalize_or(l.toe); fresh = true; let skin = &self.body.skins[Self::tip_skins(&l)[1]]; self.report.touches.push(Touch { part: skin.part, left: l.s == 0, down: true, at: p - n * skin.r, up: n, ahead: l.toe, load, speed: self.body.nodes[Self::tip_nodes(&l)[1]].v.length(), slip: Vec3::ZERO, ground: skin.stuff.ground, wade: self.level.map_or(0.0, |w| (w - p.y).max(0.0)) }); } } }
            // it slid off its place, or never had one: look again where it stands
            if l.state == State::Stands && l.tip == Tip::Sole && !fresh { let at = self.tip(&l); let off = (0..2).any(|i| (i == 1 || l.roll < 0.02) && l.plant[i].is_some_and(|q| q.0.distance(at[i]) > SLID)); fresh = (off || l.plant == [None; 2] || l.plant[1].is_none() && l.roll > 0.02) && load > 15.0; }
            self.limbs[k] = l; if fresh { self.plant(rock, k); }
            if let (State::Swings, Some(r), false) = (l.state, &rule, l.leans) { if l.aimed == 1 && l.t > 0.4 * l.long || l.aimed == 2 && l.t > 0.65 * l.long { let v = if l.t < 0.3 * l.long || sp > 0.35 { v } else { self.path * sp.max(0.6 * (self.feel.push > 0.12) as u8 as f32) }; self.aim(rock, k, r, v); } } }
        // height of what carries the body: the nearer a limb stands under the middle, the more it says
        let (mut g, mut w) = (0.0, 0.0); for k in 0..4 { let l = self.limbs[k]; if l.state != State::Stands || l.leans { continue; } let [a, b] = self.tip(&l); let p = 0.5 * (a + b); let r = self.body.skins[Self::tip_skins(&l)[1]].r; let c = 1.0 / (0.02 + level(p - mid).length_squared()) * (l.t / 0.10).min(1.0); g += (p.y - r) * c; w += c; }
        if w > 0.0 { let to = g / w; let d = to - self.feel.ground; self.feel.ground += d * (14.0 * TICK); } else if let Some(f) = self.feel.floor { if self.stance == Stance::Swim || self.limp > 0.0 || mid.y - f < 0.5 { self.feel.ground += (f - self.feel.ground) * (14.0 * TICK); } else { self.feel.ground = self.feel.ground.min(self.body.cores[PELVIS].x.y - 0.3).max(self.body.cores[PELVIS].x.y - self.sizes.hip); } } else { self.feel.ground = self.body.cores[PELVIS].x.y - self.sizes.hip; }
        if limp || self.stance == Stance::Swim { return; }
        // who goes next: the one that is furthest from where it should stand
        let falling = w == 0.0 && self.air > 0.06; if falling { return; }
        let mut need: [(f32, usize); 4] = std::array::from_fn(|k| (0.0, k)); let mut rules = [None; 4]; let mut swinging = 0;
        // two that stand side by side would wait for each other: then the first goes early
        let spots: [Vec3; 4] = std::array::from_fn(|k| { let [a, b] = self.tip(&self.limbs[k]); level(0.5 * (a + b)) }); let states = self.limbs.map(|l| l.state); let dir = v.normalize_or(Vec3::ZERO); let even = |k: usize| k % 2 == 0 && states[k ^ 1] == State::Stands && (spots[k] - spots[k ^ 1]).dot(dir).abs() < 0.08;
        for k in 0..4 { let l = self.limbs[k]; if l.state == State::Swings && !l.leans { swinging += 1; } rules[k] = self.rule(k, sp); let Some(r) = rules[k] else { if l.arm { if l.state == State::Stands && !l.leans && self.limbs[2..].iter().all(|l| l.state != State::Stands || l.tip == Tip::Sole) { self.limbs[k].state = State::Free; self.limbs[k].t = 0.0; } } continue }; if l.state == State::Swings { continue; }
            if l.state == State::Free || l.tip != r.tip || l.leans { need[k].0 = 3.0 + if l.arm { 0.5 } else { 0.0 }; continue; }
            let off = self.home(&l, &r) - self.print(&l); let half = r.duty * r.stride * 0.46; let turn = 1.0 - l.toe.dot(self.toe_for(&l));
            need[k].0 = if sp > 0.12 { let d = v / sp; let lag = off.dot(d) - r.trail; let half = if even(k) { half * 0.25 } else { half }; (lag / half).max((off - d * lag).length() / 0.17) } else { off.length() / 0.12 }.max(turn / 0.25);
            // a foot at the end of its leg goes whether the time has come or not
            if l.tip == Tip::Sole && sp > 0.12 && off.dot(v) > 0.0 && self.roll(&l, self.body.pos(self.root(&l)), ROLL) > 0.36 * ROLL { need[k].0 = need[k].0.max(1.5); } }
        // stopped by something and still wanting to go on: a foot tries further ahead, and higher
        let blocked = self.feel.push > 0.12 && sp < 0.35; if blocked { let d = self.path; for k in [0, 2] { let (Some(r), true, true) = (rules[k], states[k] == State::Stands, states[k + 1] == State::Stands) else { continue }; let on = [k, k + 1].map(|k| (self.print(&self.limbs[k]) - self.home(&self.limbs[k], &r)).dot(d)); if on[0].max(on[1]) < 0.12 { let k = if on[0] <= on[1] { k } else { k + 1 }; for n in &mut need { if n.1 == k { n.0 = n.0.max(1.2); } } } } }
        let v = if blocked { self.path * 0.6 } else { v }; let sp = v.length();
        need.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (n, k) in need { if n < 1.0 { break; } let Some(r) = rules[k] else { continue }; let l = self.limbs[k]; let other = self.limbs[k ^ 1]; let running = sp > 2.2 && !l.arm; let pairs = if rules[0].is_some() { 2 } else { 1 };
            // one of a pair at a time, and never all that carries: the other must have come down first
            if swinging >= pairs { break; } if other.state == State::Swings && !other.leans && !(running && other.t > 0.6 * other.long) { continue; } let sure = other.state == State::Stands || running || l.state == State::Free || n > 2.5 && other.state != State::Swings; if !sure { continue; }
            self.swing(rock, k, &r, v); swinging += 1; }
        if self.ticks % 6 == 0 && self.stance == Stance::Upright && self.side.abs() < 0.3 { self.lean(rock, will); } }

    /// a free hand looks for a wall to hold on to
    fn lean(&mut self, rock: &dyn Rock, will: &Will) {
        let f = facing(self.yaw); let right = f.cross(Vec3::Y); let slow = self.speed.length() < 2.0; for s in 0..2 { let l = self.limbs[s]; if self.sizes.load.busy[s] || !slow { if l.leans { self.limbs[s].leans = false; self.limbs[s].state = State::Free; } continue; }
            let j = self.body.pos(self.shoulder(s)); let reach = self.sizes.upper + self.sizes.fore; if l.leans { let p = if l.state == State::Swings { l.to[0] } else { self.tip(&l)[0] }; let away = p - j; if away.length() > reach * 1.02 || away.dot(f) < -0.25 { self.limbs[s].leans = false; self.limbs[s].state = State::Free; self.limbs[s].t = 0.0; } continue; }
            if l.state != State::Free || l.t < 0.15 { continue; } let ahead = level(will.go).clamp_length_max(1.0) * 0.18; let p = j + right * (hand_of(s) * 0.22) + f * 0.22 + ahead - Vec3::Y * 0.12; let d = rock.at(p); self.report.asked += 1; if !(-0.12..0.24).contains(&d) { continue; } let n = rock.grad(p); self.report.asked += 5; let q = p - n * (d - PALM); let d = rock.at(q); if (d - PALM).abs() > 0.03 || q.distance(j) > reach * 0.95 || q.distance(j) < 0.2 || n.y < -0.5 { continue; }
            let from = self.tip(&l); self.limbs[s] = Limb { state: State::Swings, leans: true, tip: Tip::Palm, t: 0.0, long: 0.3, off: 0.0, from, to: [q; 2], goal: ([q; 2], 0.0), over: from[0].y.max(q.y), aimed: 9, toe: (Vec3::Y * 0.7 + f - n * n.dot(f)).normalize_or(f), ..l }; } }

    /// where every node of the limbs should be now
    pub(super) fn limb_aims(&mut self) {
        let f = facing(self.yaw); let right = f.cross(Vec3::Y); let up = Vec3::Y; let z = self.sizes; let mid = self.body.middle().0; let front = self.body.cores[PELVIS].q * Vec3::NEG_Z;
        for k in 0..4 { let l = self.limbs[k]; let o = right * hand_of(l.s); let s = l.s; let j = self.body.pos(self.root(&l)); let t = (l.t / l.long).min(1.0);
            // the two points of the tip on their way: heel first off the ground, ball last; first up, then over
            let go = |i: usize| -> Vec3 { let t = if l.tip == Tip::Sole { (t * 1.04 - 0.04 * i as f32).clamp(0.0, 1.0) } else { t }; let w = (t / OVER).min(1.0); let s = w - (std::f32::consts::TAU * w).sin() / std::f32::consts::TAU; let (a, b) = (l.from[i], l.to[i]); let p = a.lerp(b, s); let rise = l.over - a.y.max(b.y); let sy = if b.y > a.y + 0.05 { smooth(t * 1.7) } else if b.y < a.y - 0.05 { smooth((t - 0.41) * 1.7) } else { s }; vec3(p.x, a.y + (b.y - a.y) * sy + rise.max(0.0) * (std::f32::consts::PI * t).sin(), p.z) };
            // once it should be down, press until it is
            let sink = Vec3::Y * (0.10 * (l.t - l.long).clamp(0.0, 0.3)); let tuck = o * (0.10 * self.tight.bump[s]); let cap = if l.arm { z.arm_pull } else { z.leg_pull };
            if l.arm { let way = match self.stance { Stance::Upright => -f * 0.8 + o * 0.4 - up * 0.3, Stance::Crawl => -f * 0.6 + o * (0.6 - 0.55 * self.drawn(s)), /* a pulling arm folds, and the elbow goes where there is room for it: to the side, or up where the walls are near and the roof is not */ _ => { let d = self.drawn(s); let high = d * ((self.feel.room - 0.27) / 0.1).clamp(0.0, 1.0); o * (1.0 - 0.5 * d - 0.4 * high) + up * (0.25 * (1.0 - d) + high) } }; self.body.hinges[s].way = way;
                let point = match l.state { State::Stands => { let h = self.body.nodes[hand(s)].x; if l.leans { let n = self.body.skins[arm_skin(s) + 4].n; self.aim_at(hand(s), h - n * 0.02, 60.0); } h } State::Swings => { let p = go(0) - sink - tuck; self.aim_at(hand(s), p, cap); p } State::Free if self.stance == Stance::Swim => continue,
                    State::Free => { // the arm swings with the other foot, as anybody's does; higher and bent when running, for balance out to the sides when falling
                        let foot = level(self.body.nodes[ankle(1 - s)].x - mid).dot(f); let run = ((self.speed.length() - 1.7) / 1.3).clamp(0.0, 1.0); let air = (self.air * 3.0).min(1.0); let long = z.upper + z.fore + z.hand; let bent = ((z.hip - self.wish.pose.hip) / 0.35).clamp(0.0, 1.0); let p = j - up * (long * (0.93 - 0.35 * run - 0.4 * air - 0.25 * bent)) + f * (0.05 + (0.35 + 0.1 * run) * foot * (1.0 - self.side.abs()) + 0.12 * run + 0.15 * bent) + o * (0.07 + 0.3 * air + 0.05 * self.side.abs()); let p = if self.tight.raise[s] > 0.0 && self.stance != Stance::Upright { p.lerp(j + f * long * 0.9, self.tight.raise[s]) } else if self.tight.raise[s] > 0.0 { p.lerp(j + self.path * 0.45 + up * 0.35, self.tight.raise[s]) } else { p }; self.aim_at(hand(s), p, cap); p } };
                let back = if l.state == State::Free { (j - point).normalize_or(up) } else if l.leans { -l.toe } else if self.stance == Stance::Lie { (-f * 0.95 + up * 0.3).normalize() } else { (-f * 0.5 + up * 0.85).normalize() }; let w = point + back * z.hand; self.aim_at(wrist(s), w, cap); let w = if l.state == State::Stands { self.body.nodes[wrist(s)].x } else { w }; let e = bend(j, w, z.upper, z.fore, way) - tuck; self.aim_at(elbow(s), e, cap); }
            else { let toe = (l.toe + f * 0.3).normalize_or(f); let way = match self.stance { Stance::Lie => o + f * 0.2, Stance::Upright => (toe + front * 0.3).normalize_or(f), _ => front }; self.body.hinges[2 + s].way = way; let h = z.ankle - SOLE;
                // a foot from its ankle: toes along d, sole towards q
                let foot = |a: Vec3, d: Vec3, q: Vec3| { let heel = a - d * z.heel + q * h; [heel, heel + d * z.sole] };
                let ankle_over = |a: Vec3, b: Vec3| { let d = (b - a).normalize_or(f); let r = d.cross(up).normalize_or(right); a + d * z.heel + r.cross(d) * h };
                match (l.state, l.tip) {
                    (State::Free, _) if self.stance == Stance::Swim => continue,
                    (State::Free, _) => { let a = j - up * (0.9 * z.leg_long()) + f * 0.06 + o * 0.03; let a = if self.stance == Stance::Upright { a } else { j - f * (0.8 * z.leg_long()) - up * 0.05 }; let (d, q) = if self.stance == Stance::Upright { (l.toe, -up) } else { ((-f * 0.9 - up * 0.4).normalize(), (up * 0.9 - f * 0.4).normalize()) }; let [h, b] = foot(a, d, q); self.aim_at(heel(s), h, cap * 0.3); self.aim_at(ball(s), b, cap * 0.3); self.aim_at(ankle(s), a, cap); let e = bend(j, a, z.thigh, z.shin, way); self.aim_at(knee(s), e, cap); }
                    (State::Swings, Tip::Sole) => { let (h, b) = (go(0) - sink, go(1) - sink); self.aim_at(heel(s), h, cap); self.aim_at(ball(s), b, cap); let a = ankle_over(h, b); self.aim_at(ankle(s), a, cap); let e = bend(j, a, z.thigh, z.shin, way); self.aim_at(knee(s), e, cap); }
                    (_, Tip::Sole) => { let turn = self.roll(&l, j, ROLL); self.limbs[k].roll = turn; let (a, h) = self.rolled(&l, turn); self.aim_at(ankle(s), a, cap); self.aim_at(heel(s), h, cap); let a = self.body.nodes[ankle(s)].x; let e = bend(j, a, z.thigh, z.shin, way); self.aim_at(knee(s), e, cap); }
                    (st, Tip::Knee) => { let kn = if st == State::Swings { let p = go(0) - sink; self.aim_at(knee(s), p, cap); p } else { self.body.nodes[knee(s)].x }; let a = kn - f * z.shin + up * 0.015; let (d, q) = ((-f * 0.86 - up * 0.5).normalize(), (up * 0.86 - f * 0.5).normalize()); let [h, b] = foot(a, d, q); self.aim_at(ankle(s), a, cap); self.aim_at(heel(s), h, 60.0); self.aim_at(ball(s), b, 60.0); }
                    (st, _) => { let b = if st == State::Swings { let p = go(0) - sink; self.aim_at(ball(s), p, cap); p } else { self.body.nodes[ball(s)].x }; let (d, q) = ((-f * 0.86 - up * 0.5).normalize(), (up * 0.86 - f * 0.5).normalize()); let hl = b - d * z.sole; let a = hl + d * z.heel - q * h; self.aim_at(heel(s), hl, 80.0); self.aim_at(ankle(s), a, cap * 0.6); let a = if st == State::Swings { a } else { self.body.nodes[ankle(s)].x }; let e = self.beside(bend(j, a, z.thigh, z.shin, way)); let far = 0.02 + 0.4 * (1.0 - self.drawn(k)); let e = e - o * ((e - j).dot(o) - far).max(0.0); self.aim_at(knee(s), e, cap * (1.0 - 0.7 * self.drawn(k))); } } } } }
    /// flat on the belly the knees lie beside the body, not in the floor: pushing there would only lift the hips against the roof
    fn beside(&self, knee: Vec3) -> Vec3 { let least = self.feel.ground + KNEE + self.sizes.bulk[4] + 0.005; vec3(knee.x, knee.y.max(least), knee.z) }
    pub(super) fn aim_at(&mut self, node: usize, x: Vec3, cap: f32) { let now = self.ticks + 1; let a = &mut self.wish.aims[node]; let v = if a.when + 1 == now { ((x - a.x) / TICK).clamp_length_max(9.0) } else { self.body.nodes[node].v }; *a = Aim { x, v, cap, when: now }; }
}
/// A foot is over its spot after so much of the swing, and only then comes down: touching the ground while it still goes ahead it would stand beside the spot that was looked at (4 cm on the mean, as it once was)
const OVER: f32 = 0.86;
/// so near to its spot it must be to stand there before its time (m)
const NEAR: f32 = 0.05;
/// a planted foot that is this far off its place has slid: there it takes a new one (m)
const SLID: f32 = 0.007;
fn smooth(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// all limbs at once where they stand while the body is at rest, on level ground at this height
pub fn plant(f: &mut Figure, ground: f32, ahead: Vec3) {
    f.wish = drive::Wish::default(); f.wish.pose.hip = f.body.cores[PELVIS].x.y - ground; let up = Vec3::Y; let z = f.sizes; let right = ahead.cross(up); let h = z.ankle - SOLE;
    for k in 0..4 { let mut l = f.limbs[k]; l.leans = false; l.off = 0.0; l.t = 1.0; l.toe = f.toe_for(&l); l.flat = l.toe; let o = right * hand_of(l.s); let s = l.s; let j = f.body.pos(f.root(&l)); let rule = f.rule(k, 0.0); l.state = if rule.is_some() { State::Stands } else { State::Free }; if let Some(r) = &rule { l.tip = r.tip; } let at = rule.map(|r| f.home(&l, &r)); let n = &mut f.body.nodes;
        if l.arm { let (p, way) = match at { Some(p) => (vec3(p.x, ground + PALM, p.z), o - ahead * 0.5), None => (j - up * (z.upper + z.fore + z.hand) * 0.93 + ahead * 0.05 + o * 0.07, o * 0.4 - ahead) }; let w = p + (j - p).normalize_or(up) * z.hand; n[hand(s)].x = p; n[wrist(s)].x = w; n[elbow(s)].x = bend(j, w, z.upper, z.fore, way); }
        else { let p = at.unwrap_or(j); let foot = |a: Vec3, d: Vec3, q: Vec3| { let hl = a - d * z.heel + q * h; [hl, hl + d * z.sole] }; let (d, q) = ((-ahead * 0.86 - up * 0.5).normalize(), (up * 0.86 - ahead * 0.5).normalize());
            let (kn, a, ft) = match l.tip { Tip::Knee => { let kn = vec3(p.x, ground + KNEE + z.bulk[4], p.z); let a = kn - ahead * z.shin + up * 0.015; (kn, a, foot(a, d, q)) }
                Tip::Toe => { let b = vec3(p.x, ground + SOLE, p.z); let hl = b - d * z.sole; let a = hl + d * z.heel - q * h; (bend(j, a, z.thigh, z.shin, o), a, [hl, b]) }
                _ => { let a = vec3(p.x, ground + z.ankle, p.z) + l.toe * (z.heel - 0.5 * z.sole); (bend(j, a, z.thigh, z.shin, l.toe), a, foot(a, l.toe, -up)) } };
            n[knee(s)].x = kn; n[ankle(s)].x = a; n[heel(s)].x = ft[0]; n[ball(s)].x = ft[1]; }
        f.limbs[k] = l; } }
