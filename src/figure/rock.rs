//! What the body can know of the world: how far the rock is, what it is made of, where the water stands and how it runs. The game feeds this from its three grids (`Feel`), tests from a formula.
use super::Part;
use glam::*;

/// the matter under one spot
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    /// the game's own number for the ground (sound::Ground as u8); the body only passes it on to whoever hears its touches
    pub ground: u8,
    /// friction of a dry boot sole on it when it is dry (limestone 0.7, mud 0.2, ice 0.08), 0..1 how wet it is, how sharp (over 0.5 it catches cloth)
    pub mu: f32, pub wet: f32, pub jag: f32 }
impl Default for Stuff { fn default() -> Self { Stuff { ground: 0, mu: 0.7, wet: 0.0, jag: 0.0 } } }

pub trait Rock {
    /// distance to the rock in metres, negative inside it
    fn at(&self, p: Vec3) -> f32;
    /// the way out of the rock at p. A coarse grid should take steps as wide as its cells: overrule it there
    fn grad(&self, p: Vec3) -> Vec3 { const E: f32 = 0.008; let d = self.at(p);
        let one_sided = vec3(self.at(p + Vec3::X * E) - d, self.at(p + Vec3::Y * E) - d, self.at(p + Vec3::Z * E) - d); one_sided.normalize_or(Vec3::Y) }
    fn stuff(&self, _p: Vec3) -> Stuff { Stuff::default() }
}
impl<F: Fn(Vec3) -> f32> Rock for F { fn at(&self, p: Vec3) -> f32 { self(p) } }

pub trait Water {
    /// height of the surface over (or under) p, if there is water at that place at all
    fn level(&self, p: Vec3) -> Option<f32>;
    fn flow(&self, _p: Vec3) -> Vec3 { Vec3::ZERO }
}
/// no water anywhere
pub struct Dry; impl Water for Dry { fn level(&self, _p: Vec3) -> Option<f32> { None } }
/// a pool or stream of one level and one current
pub struct Pool { pub level: f32, pub flow: Vec3 }
impl Water for Pool { fn level(&self, _p: Vec3) -> Option<f32> { Some(self.level) } fn flow(&self, _p: Vec3) -> Vec3 { self.flow } }

/// rock x wetness x cloth: what holds this part of the body on that ground
pub fn friction(s: &Stuff, part: Part, sole: f32, grip: f32) -> f32 {
    let wet = 1.0 - 0.29 * s.wet; // 0.7 dry to 0.5 wet, as for limestone
    let cloth = match part { Part::Heel | Part::Ball => 1.0 + sole, Part::Hand => 0.95 + grip, Part::Knee | Part::Elbow => 0.95, Part::Head => 0.6, _ => 0.86 };
    (s.mu * wet * cloth).clamp(0.02, 1.5) }

/// straight down (or up) from p through free space until the rock: how far, if within `most`. None if p itself lies in it
pub fn fall(rock: &dyn Rock, p: Vec3, dir: Vec3, most: f32) -> Option<f32> {
    let mut t = 0.0; let mut d = rock.at(p); if d < 0.0 { return None; }
    for _ in 0..32 { if d < 0.003 { return Some(t); } t += d.max(0.004); if t > most { return None; } d = rock.at(p + dir * t); } None }
