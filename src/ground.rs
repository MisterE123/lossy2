//! What is known of the rock round the body, and whether it is still true. The card works out a block of the field round it, 4 m wide, and hands it back some pictures later. Meanwhile, and as long as the body stands still, the solids may become others: a wider plan, something that has grown, a covering. So the solids have a number that goes up whenever some of them change that reach into the block, and a block bears the number it was asked for with.
//! A walker goes by the newest block there is (`feel`), and a new one is asked for as soon as the number is another. Whoever has to decide something once and for all (may one arrive here, is this a safe checkpoint) goes only by one that is still true (`sure`).
use crate::engine::Feel;
use glam::*;
/// side of the block, and how far the eye may go in it before another is asked for
const WIDE: f32 = 4.0; const STALE: f32 = 0.4;
#[derive(Default)] pub struct Ground { have: Option<(Feel, u32)>, /// where the block begins that is on its way, and with which number it was asked for
    ask: Option<(Vec3, u32)>, turn: u32 }
impl Ground {
    pub fn feel(&self) -> Option<&Feel> { self.have.as_ref().map(|h| &h.0) }
    pub fn sure(&self) -> Option<&Feel> { self.have.as_ref().filter(|h| h.1 == self.turn).map(|h| &h.0) }
    /// the number of the block that is felt: another one, another rock, perhaps
    pub fn turn(&self) -> u32 { self.have.as_ref().map_or(0, |h| h.1) }
    /// the number the solids have now
    pub fn number(&self) -> u32 { self.turn }
    /// the body has gone elsewhere: nothing that is known, or on its way, is the rock there
    pub fn forget(&mut self) { self.have = None; self.ask = None; }
    /// other solids, all of them
    pub fn renew(&mut self) { self.turn += 1; }
    /// other solids in this box: does it matter here?
    pub fn change(&mut self, lo: Vec3, hi: Vec3) { let near = |b: Vec3| lo.cmple(b + WIDE + 0.5).all() && hi.cmpge(b - 0.5).all(); if self.have.as_ref().is_some_and(|h| near(h.0.lo)) || self.ask.is_some_and(|a| near(a.0)) { self.turn += 1; } }
    /// is a block that begins here to be asked for?
    pub fn wants(&self, lo: Vec3) -> bool { self.ask.is_none() && !self.have.as_ref().is_some_and(|h| h.1 == self.turn && h.0.lo.distance(lo) < STALE) }
    pub fn asked(&mut self, lo: Vec3) { self.ask = Some((lo, self.turn)); }
    /// where the block begins that is on its way
    pub fn coming(&self) -> Option<Vec3> { self.ask.map(|a| a.0) }
    /// it is there. If the solids have changed since, it is no more than the newest there is
    pub fn came(&mut self, v: Vec<f32>) { if let Some((lo, turn)) = self.ask.take() { self.have = Some((Feel { lo, step: 0.125, v }, turn)); } }
}
#[cfg(test)] mod tests { use super::*;
    fn block() -> Vec<f32> { vec![1.0; 32768] }
    #[test] fn knows_what_is_out_of_date() { let mut g = Ground::default(); g.renew(); let lo = vec3(10.0, 0.0, 10.0); assert!(g.wants(lo) && g.sure().is_none()); g.asked(lo); assert!(!g.wants(lo) && g.coming() == Some(lo)); g.came(block()); assert!(g.sure().is_some() && !g.wants(lo) && !g.wants(lo + 0.2) && g.wants(lo + 0.3));
        /* the wide plan takes the place of the narrow one, and nobody has moved */ let t = g.turn(); g.renew(); assert!(g.sure().is_none() && g.feel().is_some() && g.turn() == t && g.wants(lo));
        /* and once more while the block is on its way: what comes is not good enough to arrive on, and another is asked for */ g.asked(lo); g.renew(); g.came(block()); assert!(g.sure().is_none() && g.feel().is_some() && g.wants(lo)); g.asked(lo); g.came(block()); assert!(g.sure().is_some() && g.turn() != t);
        /* something grows: far away it does not matter, close by it does, also for the block that is only on its way */ g.change(vec3(30.0, 0.0, 10.0), vec3(31.0, 3.0, 11.0)); assert!(g.sure().is_some()); g.change(vec3(13.0, 0.0, 12.0), vec3(18.0, 3.0, 13.0)); assert!(g.sure().is_none()); let far = lo + vec3(30.0, 0.0, 0.0); g.asked(far); g.change(far + 1.0, far + 2.0); g.came(block()); assert!(g.sure().is_none()); g.asked(far); g.came(block()); assert!(g.sure().is_some());
        g.asked(lo); g.forget(); g.came(block()); assert!(g.feel().is_none() && g.wants(lo), "of the place one has left nothing arrives"); }
}
