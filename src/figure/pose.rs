//! What shape the body wants to have: how high the hips, how far each part of the back leans. Only the wish of the muscles; bones and rock have the last word (solve.rs).
use super::{build::*, kind::*, rock::Rock};
use crate::kit::Place;
use glam::*;

/// how one holds oneself, which says what one stands on: feet; hands and knees; belly, hands and toes; nothing but water
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Stance { Upright, Crawl, Lie, Swim }

/// hip: height of the hip joints over the ground; lean: how far pelvis, waist, chest and head lean forward (radians, 0 upright)
#[derive(Clone, Copy, Debug)] pub struct Pose { pub hip: f32, pub lean: [f32; 4] }
impl Pose {
    fn of(hip: f32, deg: [f32; 4]) -> Pose { Pose { hip, lean: deg.map(f32::to_radians) } }
    pub fn mix(a: Pose, b: Pose, t: f32) -> Pose { let mut p = a; p.hip += (b.hip - a.hip) * t; for k in 0..4 { p.lean[k] += (b.lean[k] - a.lean[k]) * t; } p }
}
/// the tallest and the lowest of each stance
fn ends(z: &Sizes, s: Stance) -> (Pose, Pose) { let h = z.kind.height; let lie = 0.5 * z.hips_deep() + 0.01;
    match s {
        Stance::Upright => (Pose::of(z.hip, [2.0, 3.0, 4.0, 0.0]), Pose::of(0.34 * h, [50.0, 68.0, 80.0, 32.0])),
        Stance::Crawl => (Pose::of(z.thigh + KNEE - 0.02, [80.0, 84.0, 74.0, 30.0]), Pose::of(0.19 * h, [84.0, 92.0, 92.0, 62.0])),
        Stance::Lie => (Pose::of(lie + 0.03, [88.0, 86.0, 80.0, 45.0]), Pose::of(lie, [90.0, 90.0, 90.0, 90.0])),
        Stance::Swim => (Pose::of(z.hip, [30.0, 30.0, 26.0, 5.0]), Pose::of(z.hip, [84.0, 84.0, 80.0, 45.0])) } }

/// the cores, for hips at this place: each its middle and its turn. head: which way the trunk faces (yaw), and how far the head is turned and rolled against that
pub fn chain(z: &Sizes, hip: Vec3, yaw: f32, lean: &[f32; 4], head_yaw: f32) -> [(Vec3, Quat); 4] {
    let mut at = hip; let mut low = 0.0; let mut out = [(Vec3::ZERO, Quat::IDENTITY); 4];
    for c in 0..4 { let q = Quat::from_rotation_y(yaw) * if c == HEAD { Quat::from_rotation_y(head_yaw) } else { Quat::IDENTITY } * Quat::from_rotation_x(-lean[c]); let top = if c == HEAD { z.spine[4] } else { z.spine[c] };
        out[c] = (at + q * (Vec3::Y * (z.core_up(c) - low)), q); at += q * (Vec3::Y * (top - low)); low = top; } out }
/// how much height such a body fills, from the ground to the crown, the back or the helmet
pub fn top(z: &Sizes, p: &Pose) -> f32 { let c = chain(z, Vec3::Y * p.hip, 0.0, &p.lean, 0.0); let b = &z.bulk; let up = |k: usize| (c[k].1 * Vec3::Z).y;
    let back = |k: usize, g: Girth, o: f32, bulk: f32| c[k].0.y + up(k).abs() * (0.5 * g.deep + bulk) + (c[k].1 * Vec3::Y).y.abs() * o;
    let skull = c[3].0.y + 0.5 * z.head.deep * up(3).abs() + z.crown_in().y * (c[3].1 * Vec3::Y).y.abs() + b[Place::Head as usize];
    back(0, z.hips, 0.09, b[Place::Hips as usize]).max(back(2, z.chest, 0.12, b[Place::Chest as usize])).max(skull) }
/// the pose of this stance that fits under a roof this high over the ground: the tallest that does, or the lowest there is
pub fn fit(z: &Sizes, s: Stance, room: f32) -> Pose { let (tall, low) = ends(z, s); if top(z, &tall) <= room { return tall; } let (mut a, mut b) = (0.0, 1.0); for _ in 0..9 { let m = 0.5 * (a + b); if top(z, &Pose::mix(tall, low, m)) <= room { b = m; } else { a = m; } } Pose::mix(tall, low, b) }
/// swimming: 0 upright in the water, 1 stretched out along the way
pub fn afloat(z: &Sizes, flat: f32) -> Pose { let (a, b) = ends(z, Stance::Swim); Pose::mix(a, b, flat) }

/// Two bones from a to c: where the joint between them lies, on the side `way`. Closed form.
pub fn bend(a: Vec3, c: Vec3, la: f32, lb: f32, way: Vec3) -> Vec3 {
    let d = c - a; let l = d.length().clamp((la - lb).abs() + 0.01, la + lb - 1e-4); let n = d.normalize_or(Vec3::NEG_Y); let x = (la * la - lb * lb + l * l) / (2.0 * l); let y = (la * la - x * x).max(0.0).sqrt();
    a + n * x + (way - n * way.dot(n)).normalize_or(n.any_orthonormal_vector()) * y }

/// The back finds its way under (or over) what hangs into it: hips stay, each joint of the spine is moved out of the rock, then the lengths are put right again from both ends (FABRIK, Aristidou 2011). Gives the cores' turns, bent as far as was needed
pub fn duck(z: &Sizes, rock: &dyn Rock, hip: Vec3, turns: &mut [Quat; 4], asked: &mut u32) {
    let mut p = [hip; 5]; let mut low = 0.0; let mut len = [0.0; 4]; for c in 0..4 { let t = if c == HEAD { z.spine[4] } else { z.spine[c] }; len[c] = t - low; p[c + 1] = p[c] + turns[c] * (Vec3::Y * len[c]); low = t; }
    let was = p; let c = Place::Chest as usize; let need = [0.0, 0.5 * z.belly.deep, 0.5 * z.chest.deep + z.bulk[c] + 0.01, 0.09, 0.05 + z.bulk[Place::Head as usize]]; let mut moved = false;
    for k in 1..5 { let d = rock.at(p[k]); *asked += 1; if d < need[k] { let g = rock.grad(p[k]); *asked += 4; p[k] += g * (need[k] - d).min(0.12); moved = true; } } if !moved { return; }
    for _ in 0..2 { for k in (0..4).rev() { p[k] = p[k + 1] + (p[k] - p[k + 1]).normalize_or(Vec3::NEG_Y) * len[k]; } p[0] = hip; for k in 0..4 { p[k + 1] = p[k] + (p[k + 1] - p[k]).normalize_or(Vec3::Y) * len[k]; } }
    for k in 0..4 { let (a, b) = ((was[k + 1] - was[k]) / len[k], (p[k + 1] - p[k]) / len[k]); turns[k] = Quat::from_rotation_arc(a, b) * turns[k]; } }
