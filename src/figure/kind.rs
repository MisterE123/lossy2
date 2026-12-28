//! What kind of body it is, and every length, mass and force that follows from that. No number of a body stands anywhere else: whoever needs one asks `Sizes`.
use crate::kit::{Load, Place};
use glam::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyType {
    /// m, kg
    pub height: f32, pub mass: f32,
    /// -1 narrow, 1 broad
    pub build: f32,
    pub strength: f32, pub stamina: f32,
    /// litres
    pub lungs: f32,
    /// how far joints and ribs give; like strength and stamina 1 = usual
    pub supple: f32 }
/// a slim caver
pub const DEFAULT: BodyType = BodyType { height: 1.78, mass: 80.0, build: 0.0, strength: 1.0, stamina: 1.0, lungs: 5.5, supple: 1.0 };
impl Default for BodyType { fn default() -> Self { DEFAULT } }

/// a trunk part as a rounded box: breadth and depth (m) of the living body without clothes
#[derive(Clone, Copy, Debug)] pub struct Girth { pub wide: f32, pub deep: f32 }

/// Everything the solver knows about this body with this load. Metres, kg, newtons, seconds.
#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub kind: BodyType, pub load: Load,
    /// with everything on
    pub mass: f32,
    /// height of the eyes standing, and how high the hands reach
    pub eye: f32, pub reach: f32,
    /// height of the hip joints standing at ease
    pub hip: f32,
    pub thigh: f32, pub shin: f32, pub upper: f32, pub fore: f32, pub hand: f32,
    /// the ankle over the ground; heel to ball of the foot, along the ground; how far the heel lies behind the ankle
    pub ankle: f32, pub sole: f32, pub heel: f32,
    /// the spine from the hip joints up: joint pelvis-waist, waist-chest, neck, middle of the head, crown
    pub spine: [f32; 5],
    /// half the distance of the hip joints, of the shoulder joints; how much of the latter a shoulder gives when its arm goes ahead
    pub hips_apart: f32, pub shoulder: f32, pub tuck: f32,
    pub chest: Girth, pub belly: Girth, pub hips: Girth, /// head: ear to ear, brow to back
    pub head: Girth,
    /// what lies on head, chest, hips, arms, legs (from the load)
    pub bulk: [f32; 5],
    /// how much deeper the chest gets with a full breath, how much flatter with an empty one
    pub breath: f32,
    /// the chest is never pressed flatter than this: bone. How far hips and belly give, front and back together
    pub chest_least: f32, pub hips_give: f32, pub belly_give: f32,
    /// N/m between two plates, front and back
    pub chest_k: f32, pub hips_k: f32, pub belly_k: f32,
    /// mass of the four cores (pelvis with half the thighs, waist, chest with shoulders, head) and of elbow, wrist, hand, knee, ankle, heel, ball
    pub core: [f32; 4], pub arm: [f32; 3], pub leg: [f32; 4],
    /// litres of the same without the air in the lungs; litres of air in full lungs; what clothes and gear take up, their air with it
    pub core_l: [f32; 4], pub arm_l: [f32; 3], pub leg_l: [f32; 4], pub lungs: f32, pub worn_l: f32,
    /// the most one leg, one arm can push with (N); what all limbs together push the trunk ahead with: upright and prone, at ease and with all one has
    pub leg_push: f32, pub arm_push: f32, pub drive: [f32; 2], pub creep: [f32; 2],
    /// turning moments (Nm) of the trunk's muscles, of the neck
    pub trunk_turn: f32, pub neck_turn: f32,
    /// what a hand and a foot can be moved with in the air or in water (N)
    pub arm_pull: f32, pub leg_pull: f32,
    /// m/s: walking and running, on hands and knees, on the belly
    pub walk: f32, pub run: f32, pub crawl: f32, pub lie: f32,
    /// the upward speed a jump off both feet ends with
    pub leap: f32,
    /// m2 that push water: a hand with its forearm set broad, a foot with its shin; Cd x area of the trunk from the front, and across
    /// how much quicker than usual one strokes: the power of a stroke grows with the cube of its beat, that of the muscles with their strength
    pub beat: f32,
    pub palm: f32, pub fin: f32, pub bow: f32, pub flank: f32 }

/// kg/l of a man with empty lungs (measured: 1.049, docs/PLAYER.md S19). Limbs are denser than that, so that the legs sink and the chest floats
const EMPTY: f32 = 1.049; const LIMB: f32 = 1.075; const SKULL: f32 = 1.09;
/// kg/l of cloth, rubber and plastic. Of the air in clothes a third stays after the first minute
const WORN: f32 = 1.2;

impl BodyType {
    pub fn sizes(&self, load: &Load) -> Sizes {
        let h = self.height; let s = h / DEFAULT.height;
        let k = self.mass / h / 44.9; let deep = k.powf(0.8); let wide = k.powf(0.3) * (1.0 + 0.06 * self.build);
        let force = self.strength * (self.mass / 80.0).powf(0.67);
        // shares of the mass after de Leva 1996: head 7 %, trunk 43, an arm 5, a leg 20. A limb's part hangs half on the joint above, half on the one below
        let m = self.mass; let half = |p: Place, share: f32| load.mass[p as usize] * share;
        let core = [m * (0.113 + 0.14) , m * 0.105, m * (0.212 + 0.027) + half(Place::Chest, 1.0), m * 0.07 + half(Place::Head, 1.0)];
        let arm = [m * 0.0215 + half(Place::Arms, 0.1), m * 0.009, m * 0.006 + half(Place::Arms, 0.4)];
        let leg = [m * 0.0925, m * 0.0255 + half(Place::Legs, 0.2), m * 0.006 + half(Place::Legs, 0.15), m * 0.006 + half(Place::Legs, 0.15)];
        // litres: the limbs and the head by their own density, the trunk what is left over so that the whole is as measured
        let total = m / EMPTY; let arm_l = [m * 0.0215 / LIMB, m * 0.009 / LIMB, m * 0.006 / LIMB]; let leg_l = [m * 0.0925 / LIMB, m * 0.0255 / LIMB, m * 0.006 / LIMB, m * 0.006 / LIMB]; let skull = m * 0.07 / SKULL;
        let rest = total - skull - 2.0 * (arm_l.iter().sum::<f32>() + leg_l.iter().sum::<f32>()); let trunk = m * (0.253 + 0.105 + 0.239);
        let core_l = [rest * m * 0.253 / trunk, rest * m * 0.105 / trunk, rest * m * 0.239 / trunk, skull];
        Sizes { kind: *self, load: *load, mass: m + load.mass.iter().sum::<f32>(),
            eye: 0.91 * h, reach: 1.18 * h, hip: 0.525 * h, thigh: 0.245 * h, shin: 0.246 * h, upper: 0.186 * h, fore: 0.146 * h, hand: 0.055 * h,
            ankle: 0.045 * h, sole: 0.105 * h, heel: 0.030 * h,
            spine: [0.10 * s, 0.26 * s, 0.555 * s, 0.71 * s, 0.835 * s],
            hips_apart: 0.085 * s * wide, shoulder: 0.175 * s * wide, tuck: 0.08 * s,
            chest: Girth { wide: 0.34 * wide, deep: 0.225 * deep }, belly: Girth { wide: 0.31 * wide, deep: 0.22 * deep }, hips: Girth { wide: 0.35 * wide, deep: 0.21 * deep }, head: Girth { wide: 0.155, deep: 0.20 },
            bulk: load.bulk, breath: 0.015 * self.lungs / DEFAULT.lungs,
            chest_least: 0.17 * deep * (1.0 - 0.05 * (self.supple - 1.0)), hips_give: 0.02 * self.supple, belly_give: 0.07,
            // N/m of a rib cage pressed flat over its whole breadth, not at one point (there it gives far more easily)
            chest_k: 12000.0, hips_k: 5000.0, belly_k: 1500.0,
            core, arm, leg, core_l, arm_l, leg_l, lungs: self.lungs, worn_l: load.mass.iter().sum::<f32>() / WORN + load.float * 0.3,
            leg_push: 1500.0 * force, arm_push: 420.0 * force, drive: [380.0 * force, 560.0 * force], creep: [320.0 * force, 480.0 * force],
            trunk_turn: 260.0 * force, neck_turn: 45.0 * force, arm_pull: 170.0 * force, leg_pull: 420.0 * force,
            walk: 1.4 * s.sqrt(), run: 3.2 * s.sqrt() * self.strength.sqrt().min(1.3), crawl: 0.6 * s.sqrt(), lie: 0.32 * s.sqrt(), leap: 2.9 * self.strength.sqrt() * (80.0 / m).powf(0.17),
            beat: force.cbrt(), palm: 0.05 * s * s, fin: 0.055 * s * s, bow: 0.055 * s * s * wide * deep + load.drag, flank: 0.42 * s * wide } }
    }
impl Sizes {
    /// weight of all of it (N)
    pub fn weight(&self) -> f32 { self.mass * super::GRAVITY }
    /// depth of the clothed chest; breath 0 out, 1 in
    pub fn chest_deep(&self, breath: f32) -> f32 { self.chest.deep + 2.0 * self.bulk[Place::Chest as usize] + self.breath * (2.0 * breath - 1.0) }
    pub fn hips_deep(&self) -> f32 { self.hips.deep + 2.0 * self.bulk[Place::Hips as usize] }
    /// breadth over both shoulders; with one arm ahead
    pub fn shoulders_wide(&self, ahead: bool) -> f32 { 2.0 * (self.shoulder + super::build::SHOULDER + self.bulk[Place::Chest as usize]) - if ahead { self.tuck } else { 0.0 } }
    /// straight leg from the hip joint to the ankle
    pub fn leg_long(&self) -> f32 { self.thigh + self.shin }
}
