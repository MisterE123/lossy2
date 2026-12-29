//! Water: every part floats by its own volume, water pulls at every part, and nothing but hands and feet that push it back drives the swimmer (docs/PLAYER.md, chapter 3).
use super::{build::*, pose::bend, rock::*, *};

/// kg/m3 of water; drag of a hand or a leg across the flow (Cd); of an edge-on limb, as a share of its broad side
const WATER: f32 = 1000.0; const CD: f32 = 1.2; const EDGE: f32 = 0.1;
/// seconds of one stroke at ease and as fast as one can
const BEAT: [f32; 2] = [1.5, 1.0];

/// The frog stroke as places of hand and foot seen from shoulder and hip: (when, ahead, out, down) in shares of the reach of arm and leg, and how broad the limb stands from there on
const ARM: [([f32; 4], f32); 6] = [([0.00, 0.98, 0.10, 0.04], EDGE), ([0.16, 0.98, 0.12, 0.05], 1.0), ([0.27, 0.45, 0.72, 0.30], 1.0), ([0.40, 0.02, 0.45, 0.42], EDGE), ([0.52, 0.18, 0.10, 0.34], EDGE), ([0.74, 0.92, 0.08, 0.08], EDGE)];
const LEG: [([f32; 4], f32); 6] = [([0.00, -0.98, 0.06, 0.02], EDGE), ([0.38, -0.98, 0.06, 0.02], EDGE), ([0.62, -0.52, 0.24, 0.10], 1.0), ([0.68, -0.66, 0.46, 0.08], 1.0), ([0.80, -0.98, 0.08, 0.02], EDGE), ([0.90, -0.98, 0.06, 0.02], EDGE)];
fn along(p: &[([f32; 4], f32); 6], t: f32) -> (Vec3, f32) { let k = p.iter().rposition(|q| q.0[0] <= t).unwrap_or(0); let (a, b) = (&p[k], &p[(k + 1) % 6]); let end = if k == 5 { 1.0 + b.0[0] } else { b.0[0] }; let s = ((t - a.0[0]) / (end - a.0[0])).clamp(0.0, 1.0); let s = s * s * (3.0 - 2.0 * s) * 0.5 + s * 0.5; (vec3(a.0[1], a.0[2], a.0[3]).lerp(vec3(b.0[1], b.0[2], b.0[3]), s), a.1) }

impl Figure {
    /// how flat one lies, where hands and feet are in the stroke
    pub(super) fn strokes(&mut self, will: &Will) {
        let z = self.sizes; let top = self.level.is_some_and(|l| self.body.cores[HEAD].x.y > l - 0.12); let mut go = will.go.clamp_length_max(1.0); go.y += will.up * 0.9;
        // near the surface one swims with the head out, unless one looks or wants down
        let out = self.level.map_or(0.0, |l| l + 0.12 - self.body.cores[HEAD].at(z.eye_in()).y); if go.length() > 0.1 && go.y > -0.35 && will.small < 0.5 && out > 0.0 && out < 0.9 { go.y = go.y.max(0.7 * (out / 0.25).min(1.0)); } if (top && out < 0.0 || out < -0.1) && go.y > 0.0 { go.y = 0.0; } let go = go.clamp_length_max(1.0); let going = go.length() > 0.1; self.wish.go = go; self.wish.push = 0.0;
        self.flat += ((if going { 1.0 } else { 0.0 }) - self.flat).clamp(-0.6 * TICK, 1.2 * TICK);
        // whoever does not go anywhere treads water near the surface, as much as it takes to keep the mouth out; sinking on purpose one does nothing
        let eye = self.body.cores[HEAD].at(z.eye_in()).y; let low = self.level.map_or(0.0, |l| l + 0.12 - eye - 0.35 * self.vel.y); let tread = if will.up < 0.0 || will.small > 0.5 || low > 0.7 || going || self.limp > 0.0 { 0.0 } else { (low / 0.12).clamp(0.0, 1.0) };
        let rate = if going { let e = will.effort.clamp(0.0, 1.0); go.length() * z.beat / (BEAT[0] + (BEAT[1] - BEAT[0]) * e) } else { tread * 1.4 * z.beat };
        // a hand that cannot keep up holds up the beat: so strength decides the speed
        let mut lag = 0.0f32; for s in 0..2 { for n in [hand(s), ankle(s)] { let a = &self.wish.aims[n]; if a.when == self.ticks { lag = lag.max(a.x.distance(self.body.nodes[n].x)); } } }
        self.stroke = (self.stroke + rate * TICK * (1.0 - (lag - 0.10).max(0.0) / 0.25).clamp(0.1, 1.0)).fract(); 
        let (arm, leg) = (z.upper + z.fore + z.hand, z.leg_long()); let chest = self.body.cores[CHEST].q; let pelvis = self.body.cores[PELVIS].q; let still = 1.0 - self.flat;
        for s in 0..2 { let o = Vec3::X * hand_of(s);
            // in the chest's own frame ahead is up along the spine, down is to the front
            let (p, _) = along(&ARM, self.stroke); let rest = vec3(0.35, 0.75, 0.45); let p = p.lerp(rest, still); let j = self.body.pos(self.shoulder(s)); let h = j + chest * (Vec3::Y * p.x * arm + o * p.y * arm + Vec3::NEG_Z * p.z * arm); let w = h + (j - h).normalize_or(Vec3::Y) * z.hand; let way = chest * (o + Vec3::Z * 0.3); self.body.hinges[s].way = way; self.aim_at(hand(s), h, z.arm_pull); self.aim_at(wrist(s), w, z.arm_pull); let e = bend(j, w, z.upper, z.fore, way); self.aim_at(elbow(s), e, z.arm_pull);
            let (p, broad) = along(&LEG, self.stroke); let rest = vec3(-0.86, 0.10, 0.22); let p = p.lerp(rest, still * (1.0 - tread.min(1.0))); let j = self.body.pos(self.hip(s)); let a = j + pelvis * (Vec3::Y * p.x * leg + o * p.y * leg + Vec3::NEG_Z * p.z * leg); let way = pelvis * (o * 0.8 + Vec3::NEG_Z * 0.7); self.body.hinges[2 + s].way = way; let e = bend(j, a, z.thigh, z.shin, way); self.aim_at(knee(s), e, z.leg_pull); self.aim_at(ankle(s), a, z.leg_pull);
            // the foot stands broad in the kick, trails with straight toes else
            let d = if broad > 0.5 { pelvis * (o * 0.85 + Vec3::NEG_Z * 0.4 + Vec3::NEG_Y * 0.1) } else { pelvis * (Vec3::NEG_Y * 0.9 + Vec3::NEG_Z * 0.35) }.normalize(); let q = { let back = (a - e).normalize_or(Vec3::NEG_Y); (back - d * back.dot(d)).normalize_or(pelvis * Vec3::Z) }; let hl = a - d * z.heel + q * (z.ankle - SOLE); self.aim_at(heel(s), hl, 90.0); self.aim_at(ball(s), hl + d * z.sole, 90.0); } }

    /// On foot in the water nobody is faster than it lets him: from the ankles to the hips the pace goes down to 0.7 m/s, 1.0 with all he has. Whoever wants more there, with half his weight borne, only hops on the spot
    pub(super) fn waded(&self, v: f32, will: &Will) -> f32 { let Some(l) = self.level else { return v }; if self.stance == Stance::Swim { return v; } let s = ((l - self.feel.ground) / self.sizes.hip).clamp(0.0, 1.0).powf(1.5); let most = 0.7 + 0.3 * will.effort.clamp(0.0, 1.0); if v > most { v / (1.0 + (v / most - 1.0) * s) } else { v } }
    /// how much of its weight the water bears
    pub(super) fn lifted(&self) -> f32 { self.sunk.clamp(0.0, 1.0) }
    /// share of a ball of radius r round p that is under the surface
    fn under(level: f32, y: f32, r: f32) -> f32 { let t = ((level - y) / (2.0 * r) + 0.5).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

    /// weight taken off by the water, and its pull
    pub(super) fn soak(&mut self, water: &dyn Water, sub: usize) {
        let Some(l) = self.level else { return }; let z = self.sizes; let mut lift = 0.0; let last = sub == SUB - 1;
        for k in 0..4 { let c = self.body.cores[k]; let r = [0.14, 0.12, 0.14, 0.12][k]; let u = Self::under(l, c.x.y, r); if u <= 0.0 { continue; }
            // the air in the chest is pressed together with depth: a tenth less a metre down
            let air = if k == CHEST { z.lungs * self.breath / (1.0 + (l - c.x.y).max(0.0) * 0.1) } else { 0.0 }; let up = (z.core_l[k] + air + if k == CHEST { z.worn_l } else { 0.0 }) * 0.001 * WATER * GRAVITY * u; lift += up; self.body.cores[k].v.y += up * H / c.m;
            // slim from the front, broad across
            let v = c.v - water.flow(c.x); let share = [0.32, 0.18, 0.34, 0.16][k]; let up = c.q * Vec3::Y; let a = v.dot(up); let b = v - up * a; let slow = |v: f32, area: f32| { let k = 0.5 * WATER * area * share * u * v * H / c.m; k / (1.0 + k) }; let d = up * (a * slow(a.abs(), z.bow * 1.3)) + b * slow(b.length(), z.flank * 1.1); let c = &mut self.body.cores[k]; c.v -= d; c.w *= 1.0 - (2.5 * u * H).min(0.5); }
        let (_, hand_broad) = along(&ARM, self.stroke); let (_, foot_broad) = along(&LEG, self.stroke); let swim = self.stance == Stance::Swim;
        for k in 0..14 { let n = self.body.nodes[k]; let u = Self::under(l, n.x.y, 0.05); if u <= 0.0 { continue; } let (arm, i) = if k < 6 { (true, k % 3) } else { (false, (k - 6) % 4) }; let vol = if arm { z.arm_l[i] } else { z.leg_l[i] }; let up = vol * 0.001 * WATER * GRAVITY * u; lift += up; let v = n.v - water.flow(n.x);
            // hand with forearm: 4 parts to hand and wrist, 1 to the elbow; foot with shin likewise
            let broad = if !swim { 0.7 } else if arm { hand_broad } else { foot_broad }; let area = if arm { z.palm * [0.15, 0.40, 0.45][i] } else { [0.5 * z.fin, 0.35 * z.fin, 0.30 * z.fin, 0.35 * z.fin][i] } * if arm && i == 0 || !arm && i == 0 { EDGE + 0.3 * (broad - EDGE) } else { broad } * if swim { self.strong } else { 1.0 };
            let sp = v.length(); let q = 0.5 * WATER * CD * area * u * sp * H / n.m; let dv = v * (-q / (1.0 + q)); let m = &mut self.body.nodes[k]; m.v += dv; m.v.y += up * H / n.m;
            if last && (arm && i == 2 || !arm && i == 3 || i == 1) { self.report.paddles.retain(|p| p.at.distance_squared(n.x) > 1e-3); self.report.paddles.push(Paddle { at: n.x, vel: n.v, area: area * u, force: dv * (-n.m / H) }); } }
        let to = lift / self.sizes.weight(); self.sunk += (to - self.sunk) * 0.2; if self.report.paddles.len() > 8 { let cut = self.report.paddles.len() - 8; self.report.paddles.drain(..cut); } }
}
