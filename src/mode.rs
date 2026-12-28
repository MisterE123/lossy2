//! Two ways to be here. Survival: a body with weight, that has to find its way. Creative: an eye that goes where it looks, through rock as well, with all equipment at hand. V changes from one to the other at any moment.
//! What equipment there is and what it does will hang on this too (docs/PLAYER.md): in creative nothing has to be found and nothing is used up.
use crate::play::{Body, STAND, Turned};
use glam::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)] pub enum Mode { #[default] Survival, Creative }
impl Mode {
    pub fn other(self) -> Mode { match self { Mode::Survival => Mode::Creative, Mode::Creative => Mode::Survival } }
    pub fn free(self) -> bool { self == Mode::Creative }
    /// said in the corner when it changes
    pub fn word(self) -> &'static str { match self { Mode::Survival => "Survival: on your own feet", Mode::Creative => "Creative: fly where you look. Space up, C down, Shift fast" } }
}
/// the last place on a flight where there was room for a body, and on the way to being one again: how long it has looked for ground
#[derive(Default)] pub struct Flight { open: Option<Vec3> }
/// metres a second: at ease, with Shift, and with H (the development key for speed)
const EASE: f32 = 5.0; const FAST: f32 = 13.0;
impl Flight {
    /// one step through the air, or through the rock. drive: right, ahead; up: -1 to 1
    pub fn step(&mut self, b: &mut Body, f: Option<&Turned>, drive: Vec2, up: f32, fast: bool, dt: f32) {
        let look = Quat::from_rotation_y(b.yaw) * Quat::from_rotation_x(b.pitch); let go = (look * vec3(drive.x, 0.0, -drive.y) + Vec3::Y * up).clamp_length_max(1.0) * if fast { FAST } else { EASE };
        b.vel += (go - b.vel) * (1.0 - (-dt * 7.0).exp()); if go == Vec3::ZERO && b.vel.length() < 0.02 { b.vel = Vec3::ZERO; } b.feet += b.vel * dt; b.floats(dt);
        if let Some(f) = f { if f.at(b.feet + Vec3::Y * STAND) > 0.30 && f.at(b.feet + Vec3::Y * 0.8) > 0.30 { self.open = Some(b.feet); } }
    }
    /// back on one's feet: where there is room one simply drops from here; in the rock, the nearest spot with ground and air, or else the last open place of the flight
    pub fn land(&mut self, b: &mut Body, f: &Turned) {
        let room = |p: Vec3| f.at(p + Vec3::Y * STAND) > 0.14 && f.at(p + Vec3::Y * 0.8) > 0.26; b.vel = Vec3::ZERO; if !room(b.feet) { b.alight(f); if !(f.at(b.feet + Vec3::Y * b.high) > 0.02 && f.at(b.feet + Vec3::Y * 0.35) > 0.02) { if let Some(p) = self.open { b.feet = p; } } } self.open = None;
    }
}
#[cfg(test)] mod tests { use super::*; use crate::engine::Feel;
    /// a cave: a room 6 m wide and 3 m high in endless rock; the body knows two metres of it round its eye
    fn cave(b: &Body) -> Feel { let sd = |p: Vec3| (3.0 - p.x.abs()).min(3.0 - p.z.abs()).min(p.y).min(3.0 - p.y); let lo = ((b.feet + Vec3::Y * b.high - vec3(2.0, 2.75, 2.0)) / 0.125).floor() * 0.125; Feel { lo, step: 0.125, v: (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect() } }
    #[test] fn flies_and_lands() { let q = Quat::IDENTITY; let mut b = Body::new(Vec3::ZERO, 0.0); let mut fl = Flight::default(); let dt = 1.0 / 60.0; let mut go = |b: &mut Body, fl: &mut Flight, n: i32, d: Vec2, up: f32| for _ in 0..n { let f = cave(b); fl.step(b, Some(&Turned { f: &f, q }), d, up, false, dt); };
        /* up, and it stays there */ go(&mut b, &mut fl, 12, Vec2::ZERO, 1.0); go(&mut b, &mut fl, 60, Vec2::ZERO, 0.0); let y = b.feet.y; assert!(y > 0.3, "{y}"); go(&mut b, &mut fl, 120, Vec2::ZERO, 0.0); assert!((b.feet.y - y).abs() < 1e-3);
        /* into the rock ahead, far; then a body again: back in the room */ go(&mut b, &mut fl, 120, vec2(0.0, 1.0), 0.0); assert!(b.feet.z < -5.0, "{}", b.feet.z); let f = cave(&b); fl.land(&mut b, &Turned { f: &f, q }); assert!(b.feet.z.abs() < 3.0 && b.feet.x.abs() < 3.0, "{}", b.feet);
        for _ in 0..120 { let f = cave(&b); b.step(&Turned { f: &f, q }, Vec3::ZERO, STAND, dt); } assert!(b.feet.y.abs() < 0.05 && !b.fall, "{}", b.feet); assert_eq!(Mode::Survival.other().other(), Mode::Survival); }
}
