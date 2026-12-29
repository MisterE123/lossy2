//! The body put together from its sizes: which core and node is what, where the skin lies, which joint goes how far.
use super::{kind::*, solve::*, Part};
use crate::kit::Place;
use glam::*;

pub const PELVIS: usize = 0; pub const WAIST: usize = 1; pub const CHEST: usize = 2; pub const HEAD: usize = 3;
/// nodes: side 0 is left, 1 right
pub const fn elbow(s: usize) -> usize { s * 3 } pub const fn wrist(s: usize) -> usize { s * 3 + 1 } pub const fn hand(s: usize) -> usize { s * 3 + 2 }
pub const fn knee(s: usize) -> usize { 6 + s * 4 } pub const fn ankle(s: usize) -> usize { 7 + s * 4 } pub const fn heel(s: usize) -> usize { 8 + s * 4 } pub const fn ball(s: usize) -> usize { 9 + s * 4 }
/// -1 left, 1 right
pub fn hand_of(s: usize) -> f32 { s as f32 * 2.0 - 1.0 }
/// how thick flesh lies round shoulder joint, sole, knee, hand, elbow and the bones between (m, without clothes)
pub const SHOULDER: f32 = 0.05; pub const SOLE: f32 = 0.025; pub const KNEE: f32 = 0.055; pub const PALM: f32 = 0.022; pub const ELBOW: f32 = 0.04; const THIGH: f32 = 0.072; const SHIN: f32 = 0.05; const ARM: f32 = 0.045; const WRIST: f32 = 0.03;
/// where things stand in `Flesh::skins`: chest and belly come first and are soft; then hips (16), shoulders (2), head (8); five to an arm, eight to a leg
pub const SOFT: usize = 24; pub const fn arm_skin(s: usize) -> usize { SOFT + 26 + s * 5 } pub const fn leg_skin(s: usize) -> usize { SOFT + 36 + s * 8 }
/// where the bones of side s begin in `Flesh::bones`: upper arm, forearm, hand, thigh, shin, ankle-heel, ankle-ball, sole, then the stops (first that of the elbow)
pub const BONES: usize = 15; pub const fn bone(s: usize, k: usize) -> usize { s * BONES + k }
/// balls of skin round the trunk
const RIB: f32 = 0.035;

impl Sizes {
    /// the hip joint in the pelvis, the shoulder joint in the chest; ahead: 0 the arm hangs, 1 it reaches out over the head, and the shoulder goes with it, up and in
    pub fn hip_in(&self, s: usize) -> Vec3 { vec3(hand_of(s) * self.hips_apart, -0.3 * self.spine[0], 0.0) }
    pub fn shoulder_in(&self, s: usize, ahead: f32) -> Vec3 { vec3(hand_of(s) * (self.shoulder - self.tuck * ahead), self.spine[2] - 0.042 * self.kind.height / DEFAULT.height + 0.05 * ahead - self.core_up(CHEST), 0.0) }
    /// height of a core's middle over the hip joints, standing straight
    pub fn core_up(&self, c: usize) -> f32 { let s = &self.spine; match c { PELVIS => 0.3 * s[0], WAIST => 0.5 * (s[0] + s[1]), CHEST => 0.5 * (s[1] + s[2]), _ => s[3] } }
    /// the eyes in the head
    pub fn eye_in(&self) -> Vec3 { vec3(0.0, self.eye - 0.53 * self.kind.height - self.spine[3], -0.45 * self.head.deep) }
    /// crown and neck in the head, neck in the chest
    pub fn crown_in(&self) -> Vec3 { vec3(0.0, self.spine[4] - self.spine[3], 0.0) }
}
/// Eight spots round a rounded box: one at each side, three in front, three behind, so that a flat wall meets three of a ring at once, as it meets ribs and breastbone. (x, z, faces front or back)
fn ring(g: Girth, bulk: f32) -> [(Vec2, bool); 8] { let (w, d) = (g.wide * 0.5 + bulk - RIB, g.deep * 0.5 + bulk - RIB); let r = |x: f32, z: f32, f| (vec2(x * w, z * d), f);
    [r(-1.0, 0.0, false), r(1.0, 0.0, false), r(-0.62, -0.97, true), r(0.0, -1.0, true), r(0.62, -0.97, true), r(-0.62, 0.97, true), r(0.0, 1.0, true), r(0.62, 0.97, true)] }

pub fn flesh(z: &Sizes) -> Flesh {
    let s = z.kind.height / DEFAULT.height; let b = |p: Place| z.bulk[p as usize]; let core = |i: usize, v: Vec3| On::End(End::Core(i, v));
    let mut skins = Vec::with_capacity(96);
    // two plates press six spots in front and six behind: the springs of both sides stand in a row
    let soft = |k: f32, rows: f32| 1.0 / (2.0 * k / (3.0 * rows));
    let mut trunk = |c: usize, y: f32, g: Girth, bulk: f32, k: f32, rows: f32, give: f32, front: Part, back: Part| for (o, flat) in ring(g, bulk) {
        let part = if o.y > 0.01 { back } else { front }; let (soft, give) = if flat { (soft(k, rows), give * 0.5) } else { (soft(k, rows) * 0.4, give * 0.4) };
        skins.push(Skin::new(core(c, vec3(o.x, y, o.y)), RIB, part, o.x < 0.0, soft, give)); };
    let ribs = z.chest.deep - z.chest_least;
    trunk(CHEST, 0.07 * s, Girth { wide: z.chest.wide * 0.96, ..z.chest }, b(Place::Chest), z.chest_k, 2.0, ribs, Part::Chest, Part::Back); trunk(CHEST, -0.07 * s, z.chest, b(Place::Chest), z.chest_k, 2.0, ribs, Part::Chest, Part::Back);
    trunk(WAIST, 0.0, z.belly, b(Place::Chest), z.belly_k, 1.0, z.belly_give, Part::Belly, Part::Back);
    trunk(PELVIS, 0.04 * s, z.hips, b(Place::Hips), z.hips_k, 2.0, z.hips_give, Part::Hips, Part::Hips); trunk(PELVIS, -0.06 * s, Girth { wide: z.hips.wide * 0.97, deep: z.hips.deep * 0.94 }, b(Place::Hips), z.hips_k, 2.0, z.hips_give, Part::Hips, Part::Hips);
    for k in 0..2 { skins.push(Skin::new(core(CHEST, z.shoulder_in(k, 0.0)), SHOULDER + b(Place::Chest), Part::Shoulder, k == 0, 1.0 / 20000.0, 0.02)); }
    // the head is bone, and so is a helmet: longer than broad
    let hb = b(Place::Head); let (hw, hd, hr) = (z.head.wide * 0.5 + hb - 0.05, z.head.deep * 0.5 + hb * 1.25 - 0.05, 0.05); let top = z.crown_in().y + hb * 0.7 - hr;
    for v in [vec3(0.0, top, 0.0), vec3(-hw, 0.03, 0.0), vec3(hw, 0.03, 0.0), vec3(0.0, 0.03, -hd), vec3(0.0, 0.03, hd), vec3(0.0, -0.085 * s, 0.03 - z.head.deep * 0.5 + 0.02), vec3(0.0, top * 0.65, -hd * 0.72), vec3(0.0, top * 0.65, hd * 0.72)] { skins.push(Skin::new(core(HEAD, v), hr, Part::Head, v.x < 0.0, 0.0, 0.0)); }
    for k in 0..2 { let l = k == 0; let a = b(Place::Arms); let sh = End::Core(CHEST, z.shoulder_in(k, 0.0)); let n = End::Node;
        skins.push(Skin::new(On::Mid(sh, n(elbow(k)), 0.55), ARM + a, Part::Arm, l, 1.0 / 30000.0, 0.01)); skins.push(Skin::new(On::End(n(elbow(k))), ELBOW + a, Part::Elbow, l, 0.0, 0.0));
        skins.push(Skin::new(On::Mid(n(elbow(k)), n(wrist(k)), 0.5), ARM - 0.005 + a, Part::Arm, l, 0.0, 0.0)); skins.push(Skin::new(On::End(n(wrist(k))), WRIST, Part::Hand, l, 0.0, 0.0)); skins.push(Skin::new(On::End(n(hand(k))), PALM, Part::Hand, l, 0.0, 0.0)); }
    for k in 0..2 { let l = k == 0; let g = b(Place::Legs); let hip = End::Core(PELVIS, z.hip_in(k)); let n = End::Node;
        for t in [0.35, 0.7] { skins.push(Skin::new(On::Mid(hip, n(knee(k)), t), THIGH + g, Part::Thigh, l, 1.0 / 15000.0, 0.015)); }
        skins.push(Skin::new(On::End(n(knee(k))), KNEE + g, Part::Knee, l, 0.0, 0.0)); for t in [0.35, 0.7] { skins.push(Skin::new(On::Mid(n(knee(k)), n(ankle(k)), t), SHIN + g, Part::Shin, l, 1.0 / 40000.0, 0.005)); }
        skins.push(Skin::new(On::End(n(ankle(k))), 0.035, Part::Shin, l, 0.0, 0.0)); skins.push(Skin::new(On::End(n(heel(k))), SOLE, Part::Heel, l, 0.0, 0.0)); skins.push(Skin::new(On::End(n(ball(k))), SOLE, Part::Ball, l, 0.0, 0.0)); }

    if z.load.pack {
        for x in [-0.065,0.065] { for y in [-0.12,0.04] {
            skins.push(Skin::new(core(CHEST,vec3(x,y,z.chest.deep*0.5+0.08)),0.095,Part::Back,x<0.,1./18000.,0.018));
        }}
    }
    let give = z.kind.supple; let deg = |x: f32, y: f32, z: f32| vec3(x, y, z) * std::f32::consts::PI / 180.0 * give;
    let up = |c: usize| z.core_up(c); let joint = |a: usize, b: usize, y: f32, lo: Vec3, hi: Vec3| Joint { a, b, oa: Vec3::Y * (y - up(a)), ob: Vec3::Y * (y - up(b)), lo, hi };
    // about right: bending forward is negative; about up: twisting; about back: sideways
    let joints = [joint(PELVIS, WAIST, z.spine[0], deg(-40.0, -10.0, -20.0), deg(20.0, 10.0, 20.0)), joint(WAIST, CHEST, z.spine[1], deg(-40.0, -30.0, -25.0), deg(20.0, 30.0, 25.0)), joint(CHEST, HEAD, z.spine[2], deg(-55.0, -80.0, -45.0), deg(75.0, 80.0, 45.0))];
    let mut bones = Vec::with_capacity(32); let far = f32::INFINITY;
    for k in 0..2 { let n = End::Node; let sh = End::Core(CHEST, z.shoulder_in(k, 0.0)); let hip = End::Core(PELVIS, z.hip_in(k)); let mut bone = |a, b, lo, hi| bones.push(Bone { a, b, lo, hi });
        bone(sh, n(elbow(k)), z.upper, z.upper); bone(n(elbow(k)), n(wrist(k)), z.fore, z.fore); bone(n(wrist(k)), n(hand(k)), z.hand, z.hand);
        bone(hip, n(knee(k)), z.thigh, z.thigh); bone(n(knee(k)), n(ankle(k)), z.shin, z.shin);
        let (hl, bl) = (vec2(z.heel, z.ankle - SOLE).length(), vec2(z.sole - z.heel, z.ankle - SOLE).length()); bone(n(ankle(k)), n(heel(k)), hl, hl); bone(n(ankle(k)), n(ball(k)), bl, bl); bone(n(heel(k)), n(ball(k)), z.sole, z.sole);
        // how far joints close: elbow 145 degrees, wrist, knee 150; the ankle from 30 degrees up to 50 down; the hips let the knee come to the chest, not into it
        let third = |a: f32, b: f32, deg: f32| (a * a + b * b - 2.0 * a * b * deg.to_radians().cos()).sqrt();
        bone(sh, n(wrist(k)), third(z.upper, z.fore, 35.0), far); bone(n(elbow(k)), n(hand(k)), third(z.fore, z.hand, 95.0), far); bone(hip, n(ankle(k)), third(z.thigh, z.shin, 30.0 / give), far); bone(n(knee(k)), n(ball(k)), third(z.shin, bl, 78.0), third(z.shin, bl, 172.0));
        bone(End::Core(CHEST, Vec3::ZERO), n(knee(k)), 0.24 * s, far); bone(End::Core(CHEST, Vec3::Y * -0.05), n(elbow(k)), z.chest.wide * 0.5 + 0.015, far); bone(End::Core(WAIST, Vec3::ZERO), n(wrist(k)), z.belly.wide * 0.5 + 0.02, far); }
    bones.push(Bone { a: End::Node(knee(0)), b: End::Node(knee(1)), lo: 0.11, hi: far }); bones.push(Bone { a: End::Node(ankle(0)), b: End::Node(ankle(1)), lo: 0.085, hi: far });
    let hinge = |a: End, mid, c| Hinge { a, mid, c, way: Vec3::ZERO, front: Vec3::ZERO }; let sh = |k| End::Core(CHEST, z.shoulder_in(k, 0.0)); let hip = |k| End::Core(PELVIS, z.hip_in(k));
    let hinges = [hinge(sh(0), elbow(0), wrist(0)), hinge(sh(1), elbow(1), wrist(1)), hinge(hip(0), knee(0), ankle(0)), hinge(hip(1), knee(1), ankle(1))];
    let c = |i: usize, size: Vec3| Core::new(z.core[i], size); let sp = &z.spine;
    let cores = [c(PELVIS, vec3(z.hips.wide, 0.26 * s, z.hips.deep)), c(WAIST, vec3(z.belly.wide, sp[1] - sp[0] + 0.06, z.belly.deep)), c(CHEST, vec3(z.chest.wide, sp[2] - sp[1], z.chest.deep)), c(HEAD, vec3(0.19, 0.25, 0.21))];
    let mut nodes = [Node::new(1.0); 14]; for k in 0..2 { for (i, m) in z.arm.iter().enumerate() { nodes[elbow(k) + i].m = *m; } for (i, m) in z.leg.iter().enumerate() { nodes[knee(k) + i].m = *m; } }
    Flesh { cores, nodes, joints, bones, hinges, skins }
}
