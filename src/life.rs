//! What a body needs. So far: air. Under water it lasts about a minute at rest and half that at work; near the end the sight closes in, and who finds no air then wakes at the last checkpoint. (Warmth, strength and load will stand here too: docs/PLAYER.md)
/// seconds a held breath lasts at rest, and at hard work; seconds from the last of it until the dark; seconds until one has one's breath back
const REST: f32 = 62.0; const WORK: f32 = 34.0; const DARK: f32 = 5.0; const BACK: f32 = 6.0;
#[derive(Clone, Copy, Debug)] pub struct Breath { /// 1: lungs full, 0: spent; below that the dark comes on, -1: gone
    pub air: f32 }
impl Default for Breath { fn default() -> Self { Breath { air: 1.0 } } }
impl Breath {
    /// gets: how much of a usual breath one can take: 0 under water, 1 in the open, between them where rock presses the chest. work: 0 at rest, 1 as hard as one can, which needs more air. True when it is over
    pub fn step(&mut self, gets: f32, work: f32, dt: f32) -> bool {
        let work = work.clamp(0.0, 1.0); let need = 0.3 + 0.5 * work; if gets >= need { self.air = (self.air.max(0.0) + dt / BACK * ((gets - need) / (1.0 - need))).min(1.0); return false; }
        self.air -= (1.0 - gets / need) * if self.air > 0.0 { dt * ((1.0 - work) / REST + work / WORK) } else { dt / DARK }; self.air <= -1.0
    }
    /// how far the sight has closed in: from a quarter of a breath on, in the beat of the heart
    pub fn faint(&self, time: f32) -> f32 { let t = ((0.28 - self.air) / 1.28).clamp(0.0, 1.0); if t <= 0.0 { return 0.0; } let beat = (time * std::f32::consts::TAU * 1.5).sin().max(0.0).powi(3); (t * (1.0 + 0.16 * beat * (1.0 - t)) + 0.10 * beat * (t * 8.0).min(1.0) * (1.0 - t)).clamp(0.0, 1.0) }
}
#[cfg(test)] mod tests { use super::*;
    fn lasts(work: f32) -> f32 { let mut b = Breath::default(); let mut t = 0.0; while !b.step(0.0, work, 1.0 / 60.0) { t += 1.0 / 60.0; assert!(t < 200.0); } t }
    #[test] fn a_breath_lasts() { let (r, w) = (lasts(0.0), lasts(1.0)); assert!((60.0..75.0).contains(&r) && (34.0..45.0).contains(&w), "{r} {w}"); let mut b = Breath::default(); for _ in 0..60 * 20 { assert!(!b.step(0.0, 1.0, 1.0 / 60.0)); } assert!(b.faint(0.3) == 0.0); for _ in 0..60 * 15 { b.step(0.0, 1.0, 1.0 / 60.0); } assert!(b.air < 0.0 && b.faint(0.0) > 0.2); for _ in 0..60 * 7 { assert!(!b.step(1.0, 1.0, 1.0 / 60.0)); } assert!(b.air == 1.0 && b.faint(0.0) == 0.0); }
    /// A pressed chest: at rest a third of a breath is enough, at work it is not; and who gets hardly any faints, later than under water
    #[test] fn shallow_breaths() { let lasts = |gets: f32, work: f32| { let mut b = Breath::default(); (0..60 * 600).find(|_| b.step(gets, work, 1.0 / 60.0)).map(|i| i as f32 / 60.0) }; let (rest, work, little) = (lasts(0.35, 0.0), lasts(0.35, 1.0), lasts(0.1, 0.3)); println!("shallow_breaths: {rest:?} {work:?} {little:?}"); assert!(rest.is_none() && work.unwrap() > 55.0 && little.unwrap() > 60.0); }
}
