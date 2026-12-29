//! From wishes to forces. Every force here has an end: a muscle pulls two parts against each other, what lifts and drives the trunk is pushed off the rock by the limbs that stand on it, no harder than they can and no harder than friction bears (solve.rs then lets the rock answer).
use super::{build::*, gait::*, pose::*, rock::*, solve::*, *};

/// a node that should be at x and move with v; no more than cap newtons for it. when: the step it was set in
#[derive(Clone, Copy, Debug, Default)] pub struct Aim { pub x: Vec3, pub v: Vec3, pub cap: f32, pub when: u64 }
#[derive(Clone, Copy, Debug)]
pub struct Wish { pub pose: Pose, /// the cores' turns
    pub turns: [Quat; 4], pub aims: [Aim; 14], /// height the hips should have (world), and the speed on the level
    pub hip: f32, pub go: Vec3, /// N the limbs may drive the trunk with, and lift it with
    pub push: f32, pub lift: f32, /// Nm on the trunk from side to side (wiggling)
    pub sway: Vec3 }
impl Default for Wish { fn default() -> Self { Wish { pose: Pose { hip: 0.9, lean: [0.0; 4] }, turns: [Quat::IDENTITY; 4], aims: [Aim::default(); 14], hip: 0.0, go: Vec3::ZERO, push: 0.0, lift: 0.0, sway: Vec3::ZERO } } }

/// a neck turns the head no faster than this (rad/s). Without it a head that the rock had held and let go flew to its pose at 35, and the eye with it at 9 m/s
const GLANCE: f32 = 8.0;
/// how fast muscles pull a part to where it should be (1/s): limbs, trunk, height
const LIMB: f32 = 34.0; const TURN: f32 = 16.0; const RISE: f32 = 13.0;
/// how fast a back bends and straightens (rad/s): getting up from lying takes most of a second; bending down is quicker, a low roof does not wait
const RISES: f32 = 1.8; const STOOPS: f32 = 4.5;

impl Figure {
    /// once a step: what shape, how high, how fast, and where every limb should be
    pub(super) fn wishes(&mut self, rock: &dyn Rock, will: &Will) {
        let z = self.sizes; let swim = self.stance == Stance::Swim; let going = level(will.go).length() > 0.05;
        // falling: soft from 7 m/s on (2.5 m), and after a hard landing one lies there for a moment
        if will.limp { self.limp = 0.4; } let down = -self.body.cores[PELVIS].v.y; if self.air > 0.15 && down > 7.0 && !swim { self.limp = 0.8; } else if self.limp > 0.0 && self.air == 0.0 && self.body.middle().1.length() < 1.2 || swim { self.limp -= TICK; } let to = if self.limp > 0.0 { 0.06 } else { 1.0 }; self.tone += (to - self.tone) * if to < self.tone { 14.0 * TICK } else { 3.0 * TICK };
        // the way one faces: where one looks; sideways in a gap; along the hole when lying in it
        let to = if self.side.abs() > 0.05 && self.path != Vec3::ZERO { let along = (-self.path.x).atan2(-self.path.z); round(0.0, along + self.side.signum() * std::f32::consts::FRAC_PI_2) } else { will.yaw };
        // (the way the trunk really faces, whatever the stance is called: ahead as far as it is upright, headwards as far as it lies, and lying it may be rolled on its side)
        let real = { let q = self.body.cores[CHEST].q; let up = (q * Vec3::Y).y.clamp(0.0, 1.0); let u = q * Vec3::NEG_Z * up + q * Vec3::Y * (1.0 - up); (-u.x).atan2(-u.z) }; let rate = match self.stance { Stance::Upright => 5.0, Stance::Crawl => 2.0, Stance::Lie => 1.0, Stance::Swim => 2.0 }; let d = round(self.yaw, to); self.yaw = round(0.0, self.yaw + d.clamp(-rate * TICK, rate * TICK) * (1.0 - (-d.abs() * 12.0).exp()));
        // rock may keep the trunk from turning: the wish waits for it
        let off = round(real, self.yaw); if self.limp <= 0.0 && off.abs() > 0.6 { self.yaw = round(0.0, real + off.clamp(-0.6, 0.6)); }
        let want = if swim { afloat(&z, self.flat) } else { fit(&z, self.stance, self.feel.room) }; let down = want.hip < self.wish.pose.hip; let mut k = if down { 9.0 } else { 6.0 } * TICK;
        // no back straightens faster than muscles do: a share of the way alone would throw the head up at 6 m/s when one gets up from lying
        let far = (0..want.lean.len()).map(|i| (want.lean[i] - self.wish.pose.lean[i]).abs()).fold(0.0, f32::max); k = k.min(if down { STOOPS } else { RISES } * TICK / far.max(1e-3)); self.wish.pose = Pose::mix(self.wish.pose, want, k); let p = self.wish.pose;
        let look = round(self.yaw, will.yaw).clamp(-1.2, 1.2); let mut lean = p.lean;
        // a caver swims with the head out: at the surface it is lifted, and the chest a little; under water it lies in line, so that it glides
        if swim { if let Some(l) = self.level { let up = (1.0 - (l - self.body.cores[HEAD].x.y) / 0.5).clamp(0.0, 1.0) * if will.go.y < -0.35 || will.up < 0.0 || will.small > 0.5 { 0.0 } else { self.flat }; lean[CHEST] -= 0.30 * up; lean[HEAD] -= 1.0 * up; } } if self.stance == Stance::Upright { lean[HEAD] = (lean[HEAD] - will.pitch * 0.7).clamp(lean[CHEST] - 1.2, lean[CHEST] + 0.7); lean[1] += 0.05 * self.speed.length().min(3.0) * 0.6; lean[2] += 0.05 * self.speed.length().min(3.0); }
        let hip = self.body.cores[PELVIS].at(Vec3::Y * -z.core_up(PELVIS)); let c = chain(&z, hip, self.yaw, &lean, look); let mut turns = c.map(|c| c.1);
        // walking, the hips turn with the leg that goes ahead and the shoulders against them
        if self.stance == Stance::Upright && self.side.abs() < 0.3 { let f = facing(self.yaw); let d = (self.body.nodes[ankle(1)].x - self.body.nodes[ankle(0)].x).dot(f).clamp(-0.7, 0.7); turns[0] = Quat::from_rotation_y(d * 0.14) * turns[0]; turns[2] = Quat::from_rotation_y(-d * 0.12) * turns[2]; }
        // flat in a low place the head goes on its side
        if self.stance == Stance::Lie { let low = ((0.36 - self.feel.room) / 0.06).clamp(0.0, 1.0); turns[HEAD] = turns[HEAD] * Quat::from_rotation_y(low * 1.45); }
        if swim { let q = Quat::from_axis_angle(facing(self.yaw).cross(Vec3::Y), self.feel_pitch()); for t in &mut turns { *t = q * *t; } }
        let mut asked = 0; if !swim && self.limp <= 0.0 { duck(&z, rock, hip, &mut turns, &mut asked); } self.report.asked += asked;
        // throwing the weight about: by the player, or by himself when he pushes with all he has and is held
        let t = self.ticks as f32 * TICK; let own = if will.effort > 0.6 && self.tight.held > 0.4 { (t * 9.0).sin() } else { 0.0 }; let w = (will.wiggle + own).clamp(-1.0, 1.0); let up = self.body.cores[CHEST].q * Vec3::Y;
        // where the roof touches the back, rolling only wedges the shoulders: there one snakes along flat, and skin that slides sideways holds less ahead
        let roll = if self.stance == Stance::Lie { ((self.feel.room - z.chest_deep(1.0)) / 0.25).clamp(0.1, 1.0) } else { 1.0 }; self.wish.sway = up * (w * 0.35 * z.trunk_turn * roll); if w != 0.0 { for (k, a) in [(PELVIS, -0.10), (WAIST, 0.0), (CHEST, 0.16)] { turns[k] = Quat::from_rotation_y(a * w) * Quat::from_axis_angle(up, a * w * roll) * turns[k]; } }
        self.wish.turns = turns;
        // height: over the ground that carries, but no higher than every standing leg reaches
        let mut hip = self.feel.ground + p.hip; if self.stance == Stance::Upright { let long = z.leg_long() * 0.992; let mut least = f32::MAX; let mut any = false; for l in &self.limbs[2..] { if l.tip != Tip::Sole { continue; }
            // the leg that is about to come down must reach its spot too: on the way down a step the other knee gives
            if l.state == State::Swings && l.t > 0.55 * l.long { let a = l.to[0] + l.toe * z.heel + Vec3::Y * (z.ankle - SOLE); let flat = level(self.body.pos(self.hip(l.s)) + level(self.speed) * (l.long - l.t).max(0.0) - a).length_squared(); any = true; least = least.min(a.y + (long * long - flat).max(0.25).sqrt()); }
            if l.state != State::Stands { continue; } any = true; let j = self.body.pos(self.hip(l.s)); let behind = level(j - self.body.nodes[ball(l.s)].x).dot(l.toe); 
            // a foot that is behind stands on its ball: the heel comes up and lends the leg some length
            let (a, _) = self.rolled(l, ROLL * 0.75 * (behind / 0.35).clamp(0.0, 1.0)); least = least.min(a.y + (long * long - level(j - a).length_squared()).max(0.04).sqrt()); } if any { hip = hip.min(least); } }
        // a jump: down a little, then up with all one has
        let on = will.up > 0.5; let fresh = on && !self.asked_up; self.asked_up = on; if fresh && self.stance == Stance::Upright && self.air < 0.1 && self.jump.is_none() && self.feel.room > 1.4 && self.limp <= 0.0 { self.jump = Some(0.0); }
        // (the knees need 15 cm to push over, or the legs are straight before there is any speed)
        if let Some(t) = &mut self.jump { *t += TICK; let t = *t; let now = self.body.cores[PELVIS].at(Vec3::Y * -z.core_up(PELVIS)).y - self.feel.ground; let low = p.hip - now; if t < 1.0 { if t > 0.22 || low > 0.16 { self.jump = Some(1.0); } else { hip -= 0.6; } } else if t > 1.4 || low < -0.01 || self.air > 0.02 || self.body.middle().1.y > z.leap { self.jump = None; } if self.jump.is_some_and(|t| t >= 1.0) { hip = f32::INFINITY; } }
        self.wish.hip = hip;
        let v = self.waded(self.pace(will), will); let mut go = level(will.go).clamp_length_max(1.0) * v; if self.limp > 0.0 { go = Vec3::ZERO; }
        let mid = self.body.middle().0; if !going && !swim { // at rest one stands over one's feet
            let (mut c, mut n) = (Vec3::ZERO, 0.0); for l in &self.limbs { if l.state == State::Stands && !l.leans && (l.tip == Tip::Sole || l.tip == Tip::Toe) { let [a, b] = self.tip(l); c += 0.5 * (a + b); n += 1.0; } } if n > 1.5 && self.stance == Stance::Upright { go = (level(c / n - mid) * 3.0).clamp_length_max(0.4); } }
        if w != 0.0 { go += facing(self.yaw).cross(Vec3::Y) * (w * 0.25); } if going && (self.stance == Stance::Lie || self.stance == Stance::Crawl) { let f = facing(self.yaw); /* away from what one bumps into, if there is room on the other side */ let room = |s: usize| ((self.feel.aside[s] - self.half(s)) / 0.05).clamp(0.0, 1.0); /* with one shoulder drawn in the middle of the body is not where the spine is */ let line = self.feel.line + 0.5 * (self.half(0) - self.half(1)); if go.dot(f) > 0.0 { go += f.cross(Vec3::Y) * ((line * 1.5).clamp(-0.15, 0.15) + 0.2 * (self.tight.bump[0] * room(1) - self.tight.bump[1] * room(0))); } } self.wish.go = go;
        let e = will.effort.clamp(0.0, 1.0); let of = |a: [f32; 2]| a[0] + (a[1] - a[0]) * e; let prone = self.stance == Stance::Lie || self.stance == Stance::Crawl; self.wish.push = if prone { of(z.creep) } else { of(z.drive) }; self.wish.lift = if self.stance == Stance::Lie { of(z.creep) * 1.7 } else { f32::MAX };
        if self.limp <= 0.0 { self.limb_aims(); }
        // which way a knee can give is the hip's affair, not the world's: ahead or outwards as the pelvis lies now, a little inwards, never back. So also for one who lies there limp
        let q = self.body.cores[PELVIS].q; for s in 0..2 { let h = &mut self.body.hinges[2 + s]; h.front = q * Vec3::NEG_Z; let w = &mut h.way; let mut p = q.conjugate() * *w; p.z = p.z.min(-0.1); let o = hand_of(s); p.x = o * (p.x * o).max(p.z * 0.4); *w = (q * p).normalize_or(q * Vec3::NEG_Z); }
    }
    /// swimming one points where one goes, up and down as well
    fn feel_pitch(&self) -> f32 { let v = self.wish.go; let l = level(v).length(); if v.length() < 0.05 { 0.0 } else { v.y.atan2(l.max(0.05)).clamp(-1.2, 1.2) * self.flat } }

    /// once a substep: weight, water, legs, back, limbs
    pub(super) fn drive(&mut self, water: &dyn Water, sub: usize) {
        for c in &mut self.body.cores { c.v.y -= GRAVITY * H; } for n in &mut self.body.nodes { n.v.y -= GRAVITY * H; }
        if self.level.is_some() { self.soak(water, sub); } else { self.sunk = 0.0; }
        let (mid, vel) = self.body.middle(); let mass = self.sizes.mass; let tone = self.tone;
        // --- the limbs that stand push the trunk up and along
        let mut w = [0.0; 4]; let mut sum = 0.0; for k in 0..4 { let l = &self.limbs[k]; if l.state != State::Stands || l.leans || self.limp > 0.0 { continue; } let [a, b] = self.tip(l); w[k] = 1.0 / (0.015 + level(0.5 * (a + b) - mid).length_squared()) * (l.t / 0.06).clamp(0.05, 1.0); if l.arm { w[k] *= 0.6; } sum += w[k]; }
        let mut held = 0.0; if sum > 0.0 { let float = self.lifted(); let hip = self.body.cores[PELVIS].at(Vec3::Y * -self.sizes.core_up(PELVIS)).y; let low = self.stance != Stance::Upright; let base = GRAVITY * (1.0 - float);
            let a = if self.wish.hip == f32::INFINITY { (self.sizes.leap - vel.y) / 0.03 } else { RISE * RISE * (self.wish.hip - hip) - 2.0 * RISE * vel.y * if low { 1.0 } else { 0.9 } }; let up = (mass * (base + a)).clamp(0.0, self.wish.lift * tone);
            let mut legs = [0.0; 4]; let mut got = 0.0; for k in 0..4 { if w[k] > 0.0 { let cap = if self.limbs[k].arm { self.sizes.arm_push } else { self.sizes.leg_push }; legs[k] = (up * w[k] / sum).min(cap); got += legs[k]; } }
            // what one cannot carry the others take over
            if got < up - 1.0 { for k in 0..4 { if w[k] > 0.0 { let cap = if self.limbs[k].arm { self.sizes.arm_push } else { self.sizes.leg_push }; let more = (cap - legs[k]).min(up - got).max(0.0); legs[k] += more; got += more; } } }
            // along the ground no more than the soles bear, nor than the muscles give. Uphill a part of what they bear is needed not to slide back, downhill it comes on top
            let to = level(self.wish.go - vel).normalize_or(Vec3::ZERO); let mut bears = 0.0; let able: [f32; 4] = std::array::from_fn(|k| if w[k] > 0.0 { self.able(k) * legs[k] } else { 0.0 }); let ables = able.iter().sum::<f32>().max(1.0); for k in 0..4 { if w[k] > 0.0 { let l = &self.limbs[k]; let [a, b] = Self::skins_of(l); let mu = 0.5 * (self.body.skins[a].mu + self.body.skins[b].mu); let (mu, n) = (0.9 * mu.max(0.02), (self.body.skins[a].n + self.body.skins[b].n).normalize_or(Vec3::Y)); let steep = if n.y > 0.3 { (-level(n).dot(to) / n.y).clamp(-1.0, 1.0) } else { 0.0 }; bears += ((mu - steep) / (1.0 + mu * steep).max(0.3)).clamp(0.02, 1.2) * able[k]; } }
            let flat = (level(self.wish.go - vel) * (mass / 0.06)).clamp_length_max(bears.min(self.wish.push * tone)); self.tight.push(flat);
            let force = flat + Vec3::Y * got; let trunk: f32 = self.body.cores.iter().map(|c| c.m).sum(); for c in &mut self.body.cores { c.v += force * (H / trunk); } self.report.work += (force.dot(vel) * H).max(0.0); held = got;
            for k in 0..4 { if legs[k] <= 0.0 { self.limbs[k].share = 0.0; continue; } self.limbs[k].share = legs[k] / self.sizes.weight(); let l = self.limbs[k]; let f = -(Vec3::Y * legs[k] + flat * (able[k] / ables)) * H; let [a, b] = Self::nodes_of(&l);
                if l.tip == Tip::Sole { let (pa, pb) = (self.body.nodes[a].x, self.body.nodes[b].x); let d = pb - pa; let s = ((mid + vel * 0.08 - pa).dot(d) / d.length_squared()).clamp(0.0, 1.0); let s = if self.wish.go.length() < 0.2 { 0.3 + 0.4 * s } else if l.roll < 0.02 { /* until it rolls off, the whole sole stays down */ s.clamp(0.15, 0.80) } else { s }; self.body.kick(End::Node(a), f * (1.0 - s)); self.body.kick(End::Node(b), f * s); } else { self.body.kick(End::Node(a), f); } } }
        for l in &mut self.limbs { if l.state != State::Stands { l.share = 0.0; } }
        // --- the back: turned to its pose with what the ground gives to hold on to; in the air parts turn only against each other
        let hold = if self.climb { 1.0 } else if self.limp > 0.0 { 0.0 } else { (held / self.sizes.weight() * 1.6).clamp(self.support.min(1.0), 1.0) } * tone; let sway = self.wish.sway; // a swimmer trims himself with his hands, a jumper with his arms: a little of it is always there
        let least = if self.limp > 0.0 { 0.0 } else if self.stance == Stance::Swim { 0.16 * tone } else if self.jump.is_some() || self.air > 0.0 && self.air < 0.7 { 0.45 * tone } else { 0.12 * tone }; let skull = hold.max(least);
        for k in 0..4 { let c = &self.body.cores[k]; let err = turned(self.wish.turns[k] * c.q.conjugate()); let err = if k == HEAD { err.clamp_length_max(2.0 * GLANCE / TURN) } else { err }; let mut a = err * (TURN * TURN) - c.w * (2.0 * TURN); let l = a.length(); if l < 1e-6 { continue; } let axis = a / l; let i = c.about(axis) * 2.5; let cap = if k == HEAD { self.sizes.neck_turn } else { self.sizes.trunk_turn }; let t = (i * l).min(cap); a = axis * t; let j = a * (H * skull); let c = &mut self.body.cores[k]; let d = c.unturn(j); c.w += d; if k == CHEST && sway != Vec3::ZERO { let d = c.unturn(sway * (H * hold)); c.w += d; } }
        if hold < 0.99 { for (a, b) in [(PELVIS, WAIST), (WAIST, CHEST), (CHEST, HEAD)] { let (ca, cb) = (&self.body.cores[a], &self.body.cores[b]); let want = self.wish.turns[a].conjugate() * self.wish.turns[b]; let err = ca.q * turned(want * (ca.q.conjugate() * cb.q).conjugate()); let err = if b == HEAD { err.clamp_length_max(2.0 * GLANCE / TURN) } else { err }; let x = err * (TURN * TURN) - (cb.w - ca.w) * (2.0 * TURN); let l = x.length(); if l < 1e-6 { continue; } let axis = x / l; let i = 1.0 / (1.0 / ca.about(axis) + 1.0 / cb.about(axis)); let cap = if b == HEAD { self.sizes.neck_turn } else { self.sizes.trunk_turn }; let j = axis * ((i * l).min(cap) * H * (1.0 - hold) * tone); let (da, db) = (ca.unturn(j), cb.unturn(j)); self.body.cores[a].w -= da; self.body.cores[b].w += db; } }
        // --- the limbs: each node to its aim, the joint it hangs from takes the other end of the pull
        let now = self.ticks + 1; let t = sub as f32 * H; let light = GRAVITY * (1.0 - self.sunk.min(1.0)); let mut gave = 0.0; for k in 0..14 { let a = self.wish.aims[k]; if a.when != now { continue; } let n = &self.body.nodes[k]; let x = a.x + a.v * t; let f = (n.m * (LIMB * LIMB * (x - n.x) + 2.0 * LIMB * (a.v - n.v) + Vec3::Y * light)).clamp_length_max(a.cap * tone); let s = if k < 6 { k / 3 } else { (k - 6) / 4 }; let root = if k < 6 { self.shoulder(s) } else { self.hip(s) }; let rel = n.v - self.body.vel(root); gave += f.dot(rel) * H; self.body.kick(End::Node(k), f * H); self.body.kick(root, -f * H); }
        // what one limb gives up when it is braked helps another along; what is left over in a moment is lost, not stored
        self.report.work += gave.max(0.0); }
    /// How much of its share of the drive a limb can give (0..1): stretched out behind him it has nothing left to push with, and what is
    /// pushed off its tip then only pulls at the joint again. Lying in a narrow pipe that is so for both legs, and the hands do the work
    fn able(&self, k: usize) -> f32 { let l = &self.limbs[k]; if self.stance == Stance::Upright { return 1.0; } let z = &self.sizes; let j = self.body.pos(self.root(l)); let (tip, long) = if l.arm { (wrist(l.s), z.upper + z.fore) } else if l.tip == Tip::Knee { (knee(l.s), z.thigh / 0.8) } else { (ankle(l.s), z.leg_long()) };
        let d = self.body.nodes[tip].x - j; if d.dot(self.wish.go) > 0.0 { return 1.0; } ((0.985 * long - d.length()) / (0.04 * long)).clamp(0.0, 1.0) }
    fn nodes_of(l: &Limb) -> [usize; 2] { match l.tip { Tip::Sole => [heel(l.s), ball(l.s)], Tip::Knee => [knee(l.s); 2], Tip::Toe => [ball(l.s); 2], Tip::Palm => [hand(l.s); 2] } }
    pub(super) fn skins_of(l: &Limb) -> [usize; 2] { match l.tip { Tip::Sole => [leg_skin(l.s) + 6, leg_skin(l.s) + 7], Tip::Knee => [leg_skin(l.s) + 2; 2], Tip::Toe => [leg_skin(l.s) + 7; 2], Tip::Palm => [arm_skin(l.s) + 4; 2] } }

    /// at the end of a step: in the air or not, how the knees gave, how far one has walked
    pub(super) fn balance(&mut self) { let on = self.climb || self.limbs.iter().any(|l| l.state == State::Stands && !l.leans) || self.support > 0.12 || self.stance == Stance::Swim; self.air = if on { 0.0 } else { self.air + TICK }; self.fall = self.air > 0.05;
        let hip = self.body.cores[PELVIS].at(Vec3::Y * -self.sizes.core_up(PELVIS)).y; self.dip = if self.fall || self.stance != Stance::Upright { 0.0 } else { (self.feel.ground + self.wish.pose.hip - hip - 0.03).clamp(0.0, 0.5) }; self.stride += level(self.body.middle().1).length() * TICK / match self.stance { Stance::Upright => 1.0, Stance::Crawl => 0.45, _ => 0.3 }; }
}
