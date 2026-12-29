//! How much room there is, and what one does with it: the surroundings, judged with some inertia, choose the stance, how low one goes and whether one turns sideways.
use super::{build::*, pose::Stance, rock::*, *};

#[derive(Clone, Copy, Default, Debug)]
pub struct Sense {
    /// free height the body makes use of now (m from ground to roof, eased); height of the ground it stands on (eased)
    pub room: f32, pub ground: f32,
    /// the rock under the hips, if any within reach
    pub floor: Option<f32>,
    /// how long one has pushed and not come on; how long no gap has asked for turning sideways
    pub push: f32,
    /// how uneven the ground has been under the last few steps: height from one foot to the next (m)
    pub rough: f32,
    /// crawling: how much room there is left and right of the middle line, from the feet to an arm's length ahead (m, eased)
    pub aside: [f32; 4],
    /// how far to the right the middle of the hole ahead lies: whoever creeps into one lines himself up with it (m)
    pub line: f32, wide: f32, want: f32, asked: f32, turn: f32 }
impl Sense { pub fn reset(&mut self, room: f32, ground: f32) { *self = Sense { room, want: room, ground, floor: Some(ground), wide: 9.0, aside: [SIDES; 4], ..Default::default() }; } }

/// the stance for so much room; each keeps on a little beyond where the next would begin
pub fn stance(now: Option<Stance>, room: f32) -> Stance { let keep = |s| if now == Some(s) { 0.08 } else { 0.0 };
    if room > 1.12 - keep(Stance::Upright) { Stance::Upright } else if room > 0.70 - keep(Stance::Crawl) { Stance::Crawl } else { Stance::Lie } }

/// up or down no further than this: more room than anybody needs
const FAR: f32 = 2.1;
/// arms and knees need no more room to the side than this
const SIDES: f32 = 0.7;
impl Figure {
    pub(super) fn sense(&mut self, rock: &dyn Rock, water: &dyn Water, will: &Will) {
        self.since += TICK; let (mid, vel) = self.body.middle(); let go = level(will.go).clamp_length_max(1.0); let going = go.length() > 0.05; if going { self.path = go.normalize(); }
        self.level = water.level(mid);
        // four senses, one after the other, each thirty times a second: what is under and over the body, ahead, to the sides
        match self.ticks % 4 {
            0 => { let mut room = 9.0f32; for k in [PELVIS, CHEST, HEAD] { let p = self.body.cores[k].x; let down = fall(rock, p, Vec3::NEG_Y, FAR); let up = fall(rock, p, Vec3::Y, FAR); self.report.asked += 12; if k == PELVIS { self.feel.floor = down.map(|d| p.y - d); } if let (Some(d), Some(u)) = (down, up) { room = room.min(d + u); } } self.feel.want = room; }
            1 if going && self.stance != Stance::Swim => { let p = self.body.cores[PELVIS].x; let ground = self.feel.ground; let low = self.stance != Stance::Upright;
                let slow = vel.dot(self.path) < 0.35 * self.pace(will) * go.length(); self.feel.push = if slow { (self.feel.push + TICK * 4.0).min(1.5) } else { (self.feel.push - TICK * 2.0).max(0.0) };
                let mut room = 9.0f32; let reach: &[f32] = if low { &[0.5, 0.8, 1.1] } else { &[0.35, 0.6, 0.85] };
                for a in reach { let at = |y: f32| vec3(p.x + self.path.x * a, y, p.z + self.path.z * a); let mut found = None;
                    for y in [p.y, ground + 0.45, ground + 0.16] { if y > p.y + 0.01 { continue; } if let Some(d) = fall(rock, at(y), Vec3::NEG_Y, 1.4) { self.report.asked += 6; let u = fall(rock, at(y), Vec3::Y, FAR).unwrap_or(FAR); self.report.asked += 6; if (y - d - ground).abs() < 0.6 && d + u > 0.17 { found = Some(d + u); break; } } }
                    match found { Some(h) if h > 1.04 || low || self.feel.push > 0.25 => room = room.min(h), Some(_) => {} None => break } }
                self.feel.asked = room; }
            1 => { self.feel.push = 0.0; self.feel.asked = 9.0; }
            2 if self.stance == Stance::Upright => { let z = &self.sizes; let need = z.shoulders_wide(false) + 0.06; let y = self.body.cores[CHEST].x.y; let across = self.path.cross(Vec3::Y); let p = self.body.cores[CHEST].x; let mut tight = false;
                if self.path != Vec3::ZERO { for a in [0.0, 0.3, 0.55] { let at = vec3(p.x, y, p.z) + self.path * a; let l = fall(rock, at, -across, 0.6); let r = fall(rock, at, across, 0.6); self.report.asked += 10; if let (Some(l), Some(r)) = (l, r) { if l + r < need && l + r > 0.17 { tight = true; } } else if l.is_none() && r.is_none() && rock.at(at) < 0.0 { break; } } }
                self.feel.wide = if tight { 0.0 } else { self.feel.wide + TICK * 4.0 };
                if tight && self.feel.turn == 0.0 { // the shoulder that is nearer to the gap goes first
                    let right = facing(self.yaw).cross(Vec3::Y); self.feel.turn = if right.dot(self.path) < -0.05 { -1.0 } else { 1.0 }; } if self.feel.wide > 0.5 { self.feel.turn = 0.0; } }
            2 if self.stance != Stance::Swim => { let f = facing(self.yaw); let right = f.cross(Vec3::Y); let c = self.body.cores[CHEST].x; let y = (self.feel.ground + 0.12).min(c.y); let mut free = [SIDES; 4]; let mut line = 0.0;
                for (a, k) in [(0.0, 0), (0.25, 0), (0.5, 0), (0.75, 0), (-0.25, 2), (-0.45, 2), (-0.7, 2), (-0.95, 2)] { let at = vec3(c.x, y, c.z) + f * a; self.report.asked += 1; if rock.at(at) < 0.04 { continue; } let d = [0, 1].map(|s| fall(rock, at, right * hand_of(s), SIDES)); self.report.asked += 10; for s in 0..2 { free[k + s] = free[k + s].min(d[s].unwrap_or(SIDES)); } if let ([Some(l), Some(r)], true) = (d, a > 0.0) { line = 0.5 * (r - l); } }
                self.feel.line += (line - self.feel.line) * 0.3;
                for s in 0..4 { let d = free[s] - self.feel.aside[s]; self.feel.aside[s] += d.clamp(-3.0 * TICK * 4.0, 0.6 * TICK * 4.0); } }
            _ => {} }
        let want = self.feel.want.min(self.feel.asked.max(0.2)).min(will.low + 0.16).max(0.18); let r = &mut self.feel; r.room = if want < r.room { (r.room - 2.6 * TICK).max(want) } else { (r.room + 1.3 * TICK).min(want) }.min(2.2);
        // stance, one step at a time: from the belly one gets on hands and knees before one stands
        let lie = self.stance == Stance::Swim; let depth = self.level.map_or(-9.0, |l| l - self.feel.floor.unwrap_or(l - 9.0)); let head = self.body.cores[HEAD].x.y; let h = self.sizes.kind.height;
        /* one who swims on stands up only where the water is no deeper than his hips: to the chest it carries him, his feet find no hold, and it takes him back out. Who stays where he is may stand there */ let stands = if level(will.go).length() > 0.05 { 0.45 } else { 0.62 };
        let deep = if lie { depth > (stands * h).min(self.feel.want - 0.25) } else { depth > 0.72 * h || self.stance != Stance::Upright && self.level.is_some_and(|l| l > head + 0.08) }; let deep = deep && self.level.is_some_and(|l| l > mid.y - 0.45);
        let next = if deep { Stance::Swim } else if self.limp > 0.0 { Stance::Lie } else { let s = stance(Some(self.stance), self.feel.room); match (self.stance, s) { (Stance::Lie, Stance::Upright) => Stance::Crawl, (Stance::Upright, Stance::Lie) => Stance::Crawl, _ => s } };
        if next != self.stance && (self.since > 0.3 || next == Stance::Swim) { if self.stance == Stance::Swim { self.feel.room = self.feel.room.min(1.0 + self.flat); } self.stance = next; self.since = 0.0; self.release(); }
        self.swim = self.stance == Stance::Swim;
        // sideways, asked for or needed
        let to = if self.stance != Stance::Upright { 0.0 } else if will.side.abs() > 0.5 { will.side.signum() } else { self.feel.turn }; if to != 0.0 && self.side == 0.0 { self.release(); } self.side += (to - self.side).clamp(-2.5 * TICK, 2.5 * TICK);
    }
    /// m/s one wants to go with this will in this stance
    pub(super) fn pace(&self, will: &Will) -> f32 { let z = &self.sizes; let e = will.effort.clamp(0.0, 1.0); match self.stance {
        Stance::Upright => { let firm = (1.0 - 2.0 * (self.feel.rough - 0.05).max(0.0)).max(0.6); /* nobody strides over boulders as on a road */ let up = ((self.feel.room - 1.05) / 0.65).clamp(0.0, 1.0); (z.walk + (z.run - z.walk) * e * up) * will.pace * firm * (0.5 + 0.5 * up) * (1.0 - 0.65 * self.side.abs()) }
        Stance::Crawl => z.crawl * (1.0 + 0.5 * e) * will.pace, Stance::Lie => z.lie * (1.0 + 0.4 * e) * will.pace, Stance::Swim => 1.0 } }
}
