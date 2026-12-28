//! Being somewhere. A body gets from one place to another at once in many ways: the start, a spot of the tour, a find, a checkpoint, the air that ran out, V in the middle of the rock. All of them go through here. `Stand` says where and how one stands, `Goal` what is asked of the place, `Arrival` holds the body until the rock round it is known, looks whether one can be there, and otherwise names the next goal.
//! Everything a body gathers while it is at a place (breath, the way it came, the last open spot of a flight, how long it has been safe) is one thing, `Stay`. Put somewhere else, or changed from walker to flier, a body gets a new one: so nothing of the old place can act in the new.
use crate::{engine::Feel, life::Breath, mode::Flight, plan::Pool, play::{Body, Trail, Turned, CRAWL, LIE, STAND, STOOP}, saves::Due};
use glam::*;
/// where the feet stand in the place itself, how the body is turned there, the view, and how tall one was, if that is known (a spot of the tour only knows an eye)
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Stand { pub feet: Vec3, pub turn: Quat, pub yaw: f32, pub pitch: f32, pub high: Option<f32> }
impl Stand {
    pub fn of(b: &Body) -> Stand { Stand { feet: b.turn * b.feet, turn: b.turn, yaw: b.yaw, pitch: b.pitch, high: Some(b.high) } }
    pub fn eye(p: Vec3, yaw: f32, pitch: f32) -> Stand { Stand { feet: p - Vec3::Y * STAND, turn: Quat::IDENTITY, yaw, pitch, high: None } }
    pub fn body(&self) -> Body { let mut b = Body::new(self.turn.inverse() * self.feet, self.yaw); b.turn = self.turn; b.pitch = self.pitch.clamp(-1.5, 1.5); b.high = self.high.unwrap_or(STAND).clamp(CRAWL, STAND); b }
}
/// what is asked of a place. Fits: room for a body, here or an arm's length off; in water one swims, in the air one falls. Safe: after the air ran out, so firm ground and air to breathe
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Care { Fits, Safe }
/// somewhere to be put. No stand: where the place begins
#[derive(Clone, Debug, PartialEq)] pub struct Goal { pub stand: Option<Stand>, pub care: Care, pub name: String, pub torch: Option<bool> }
impl Goal {
    pub fn start() -> Goal { Goal { stand: None, care: Care::Fits, name: "Back where it began".into(), torch: None } }
    pub fn at(s: Stand, name: &str) -> Goal { Goal { stand: Some(s), care: Care::Fits, name: name.into(), torch: None } }
}
/// water that stands higher over the ground than this carries or drowns one who lies down in it. Less is no danger: whole passages have a brook on their floor
const SHALLOW: f32 = 0.35;
/// Speed times depth (m2/s) at which water begins to drag at the legs (`shove` in play.rs); somebody who has just woken stands in less
const QUIET: f32 = 0.25;
/// what the water over a point of the place is
pub type Water<'a> = &'a dyn Fn(Vec3) -> Option<Pool>;
/// Can this body be left in this water? As fast as it goes there, not as this body has felt it so far: one who has just been put somewhere has felt nothing yet. If nobody knows how fast it goes, it cannot
fn calm(b: &Body, w: Option<Pool>) -> bool { let feet = (b.turn * b.feet).y; w.is_none_or(|w| { let deep = w.level - feet; deep < SHALLOW.min(b.high * 0.5) && w.speed.is_some_and(|v| v * deep.max(0.0) < QUIET) }) }
/// is there ground right under these feet? Anywhere under them: one may stand on an edge
fn borne(b: &Body, f: &Turned) -> bool { [Vec3::ZERO, vec3(0.1, 0.0, 0.0), vec3(-0.1, 0.0, 0.0), vec3(0.0, 0.0, 0.1), vec3(0.0, 0.0, -0.1)].iter().any(|o| { let mut y = 0.3; for _ in 0..30 { if y < -0.3 { return false; } let d = f.at(b.feet + *o + Vec3::Y * y); if d < 0.015 { return true; } y -= d.max(0.01); } false }) }
/// Could one be left standing here and live? The one answer for the checkpoints the game sets, for the mark on those set by hand, and for the place one wakes at
pub fn safe(b: &Body, f: &Turned, water: Water) -> bool { !b.fall && !b.swim && !b.climb && f.holds(b) && b.clear(f).is_some() && borne(b, f) && calm(b, water(b.turn * b.feet)) }
/// Sets a body down where it has been put: just as it is, if one knows that it stood so (`exact`) and it is good; else at the nearest spot with ground and air. False: one cannot be here
fn lands(b: &mut Body, f: &Turned, water: Water, care: Care, exact: bool) -> bool { let good = |b: &Body| match care { Care::Fits => b.clear(f).is_some(), Care::Safe => safe(b, f, water) }; if (exact || water(b.turn * b.feet).is_some()) && good(b) { b.feet = b.clear(f).unwrap_or(b.feet); return true; } b.alight(f, &good) }
/// would one who drowned be put here? Asked when a checkpoint is set by hand, with the very test that is made on the way back. Not known (true, it is tried then) while the rock is not
pub fn worth(b: &Body, f: Option<&Feel>, water: Water) -> bool { let mut c = Stand::of(b).body(); let t = f.map(|f| Turned { f, q: c.turn }).filter(|t| t.holds(&c)); t.is_none_or(|t| lands(&mut c, &t, water, Care::Safe, true)) }
/// the rock round a body as far as it is certain: `f` is the one that is there now (Ground::sure), and `whole`: nothing that grows there is still to come (Engine::stands)
#[derive(Clone, Copy)] pub struct Rock<'a> { pub f: Option<&'a Feel>, pub whole: bool }
/// how long one waits at most for what still has to grow (s): it may be that there is no room for it on the card
const GROWS: f32 = 6.0;
/// A body that has been put somewhere and is not yet there: it neither falls nor breathes. `then`: where to go if one cannot be here, the best last
pub struct Arrival { care: Care, exact: bool, need: f32, known: f32, then: Vec<Goal> }
#[derive(Debug, PartialEq)] pub enum Found { Wait, Here, Next(Goal, Vec<Goal>) }
impl Arrival {
    /// `known`: for so long the rock has been the same. Another plan, or something that has grown there, and it begins anew
    pub fn look(&mut self, b: &mut Body, rock: Rock, water: Water, dt: f32) -> Found {
        let Some(t) = rock.f.map(|f| Turned { f, q: b.turn }).filter(|t| t.holds(b)) else { self.known = 0.0; return Found::Wait }; self.known += dt; if self.known < if rock.whole { self.need } else { self.need + GROWS } { return Found::Wait; }
        if lands(b, &t, water, self.care, self.exact) { return Found::Here; } /* nowhere left to go: then here, as well as may be */ match self.then.pop() { Some(g) => Found::Next(g, std::mem::take(&mut self.then)), None => Found::Here }
    }
}
/// who moves the body in this picture
#[derive(Debug, PartialEq)] pub enum Act { /// it has yet to arrive
    Arrive, /// nobody
    Rest, Fly, Walk }
/// what a body has gathered where it is. New: an eye that flies
#[derive(Default)] pub struct Stay { pub breath: Breath, pub trail: Trail, pub flight: Flight, pub due: Due, pub arrival: Option<Arrival>, /// the number of the rock it felt last (Ground::turn)
    rock: u32 }
impl Stay {
    /// put there from elsewhere. The rock must have been the same for a moment
    pub fn coming(s: &Stand, care: Care, then: Vec<Goal>) -> Stay { Stay { arrival: Some(Arrival { care, exact: s.high.is_some(), need: 0.4, known: 0.0, then }), ..Default::default() } }
    /// a flier becomes a walker where it is: with room about it, it drops from there
    pub fn landing(then: Vec<Goal>) -> Stay { Stay { arrival: Some(Arrival { care: Care::Fits, exact: true, need: 0.0, known: 0.0, then }), ..Default::default() } }
    /// set back a few steps on its own way: breath and way stay
    pub fn again(&mut self) { self.due.calm(); self.arrival = Some(Arrival { care: Care::Fits, exact: false, need: 0.4, known: 0.0, then: vec![] }); }
    /// The rock is another than it was a moment ago, and now there is no room where this body has just stood: something has grown there, or a wider plan knows better
    pub fn shaken(&mut self, b: &Body, f: &Turned, turn: u32) -> bool { turn != std::mem::replace(&mut self.rock, turn) && b.stood() && f.holds(b) && b.clear(f).is_none() }
    /// `paused`: a menu is open, or he looks at another window. The world goes on, the body and its breath wait. An arrival goes on too: it is loading, not play
    pub fn act(&self, free: bool, veiled: bool, paused: bool) -> Act { if free { if veiled || paused { Act::Rest } else { Act::Fly } } else if self.arrival.is_some() { Act::Arrive } else if paused { Act::Rest } else { Act::Walk } }
}
/// so tall that the game may set a checkpoint: not lying in a hole
pub fn upright(b: &Body) -> bool { b.high > STOOP - 0.1 }
#[cfg(test)] mod tests { use super::*;
    const DT: f32 = 1.0 / 60.0;
    /// the block of rock a body knows round its eye
    fn felt(b: &Body, sd: &dyn Fn(Vec3) -> f32) -> Feel { let lo = ((b.turn * (b.feet + Vec3::Y * b.high) - vec3(2.0, 2.75, 2.0)) / 0.125).floor() * 0.125; Feel { lo, step: 0.125, v: (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect() } }
    fn dry(_: Vec3) -> Option<Pool> { None }
    /// water that is known to stand still
    fn still(level: f32) -> Option<Pool> { Some(Pool { level, speed: Some(0.0) }) }
    fn all(f: &Feel) -> Rock<'_> { Rock { f: Some(f), whole: true } }
    fn hall(p: Vec3) -> f32 { p.y.min(6.0 - p.y) }
    /// goes from goal to goal as the game does; how many were tried
    fn travel(first: Goal, then: Vec<Goal>, sd: &dyn Fn(Vec3) -> f32, water: Water) -> (Body, Stay, Goal, i32) { let (mut g, mut then, mut n) = (first, then, 1); loop { let s = g.stand.unwrap_or(Stand::eye(vec3(0.0, STAND, 0.0), 0.0, 0.0)); let mut b = s.body(); let mut stay = Stay::coming(&s, g.care, then); let next = loop { let f = felt(&b, sd); match stay.arrival.as_mut().unwrap().look(&mut b, all(&f), water, DT) { Found::Wait => {} Found::Here => break None, Found::Next(g, t) => break Some((g, t)) } }; match next { None => { stay.arrival = None; return (b, stay, g, n); } Some((h, t)) => { g = h; then = t; n += 1; } } } }
    fn point(feet: Vec3) -> Goal { Goal { care: Care::Safe, ..Goal::at(Stand { feet, turn: Quat::IDENTITY, yaw: 1.0, pitch: 0.2, high: Some(STAND) }, &format!("{}", feet.x)) } }
    #[test] fn wakes_where_it_is_safe() { /* dry floor to x = 20, then a pool 3 m deep with water at -0.2; solid rock beyond x = 40 */ let sd = |p: Vec3| (if p.x < 20.0 { p.y } else { p.y + 3.0 }).min(6.0 - p.y).min(40.0 - p.x); let water = |p: Vec3| (p.x > 20.0 && p.x < 40.0 && p.y < -0.2).then_some(-0.2).and_then(still);
        let (a, pool, rock, high) = (point(vec3(5.0, 0.0, 0.0)), point(vec3(30.0, -2.0, 0.0)), point(vec3(60.0, 0.0, 0.0)), point(vec3(9.0, 3.5, 0.0))); let all = vec![Goal::start(), a.clone(), pool.clone(), rock.clone(), high];
        let mut then = all.clone(); let (b, _, g, n) = travel(then.pop().unwrap(), then, &sd, &water); assert!(g == a && n == 4 && b.feet.distance(vec3(5.0, 0.0, 0.0)) < 0.05 && b.yaw == 1.0, "{g:?} {n}");
        /* none is safe: the start */ let (b, _, g, _) = travel(rock.clone(), vec![Goal::start(), pool.clone()], &sd, &water); assert!(g == Goal::start() && b.feet.length() < 0.1);
        /* chosen by hand one may well be put into the pool, but not into the rock */ let by_hand = |g: &Goal| Goal { care: Care::Fits, ..g.clone() }; assert_eq!(travel(by_hand(&pool), vec![Goal::start(), a.clone()], &sd, &water).3, 1); assert_eq!(travel(by_hand(&rock), vec![Goal::start(), a.clone()], &sd, &water).2, a);
        /* a little above the ground is good enough, for one is set down on it */ let (b, _, _, n) = travel(point(vec3(3.0, 0.6, 0.0)), vec![], &sd, &water); assert!(n == 1 && b.feet.y.abs() < 0.05, "{n} {} {}", b.feet, b.high); }
    #[test] fn marks_what_is_no_use() { let water = |p: Vec3| (p.y < 1.4).then_some(1.4).and_then(still); let mut b = Body::new(vec3(0.0, 0.3, 0.0), 0.0); let f = felt(&b, &hall); assert!(worth(&b, Some(&f), &dry) && !worth(&b, Some(&f), &water) && worth(&b, None, &water)); b.feet.y = -30.0; let f = felt(&b, &hall); assert!(!worth(&b, Some(&f), &dry)); }
    #[test] fn as_it_stood() { /* on a wall: up is z */ let q = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2); let mut b = Body::new(vec3(4.0, 1.0, 2.0), 0.7); b.turn = q; b.pitch = -0.4; b.high = 0.8; let c = Stand::of(&b).body(); let see = |b: &Body| b.turn * (Quat::from_rotation_y(b.yaw) * Quat::from_rotation_x(b.pitch) * Vec3::NEG_Z); assert!((c.turn * c.eye()).distance(b.turn * b.eye()) < 1e-4 && see(&c).distance(see(&b)) < 1e-4);
        /* a crawlway of 0.7 m under the end of a hall: he lies there as he lay */ let sd = |p: Vec3| p.y.min(if p.x > 0.0 { 0.7 - p.y } else { (6.0 - p.y).min(vec2(p.x, (p.y - 0.7).min(0.0)).length()) }); let mut g = point(vec3(0.9, 0.0, 0.0)); g.stand.as_mut().unwrap().high = Some(0.5); g.care = Care::Fits; let (b, _, _, n) = travel(g, vec![], &sd, &dry); assert!(n == 1 && b.high == 0.5 && b.feet == vec3(0.9, 0.0, 0.0), "{} {}", b.feet, b.high); }
    /// V in the air drops, V in the rock goes to where there is room, and nothing moves before the rock is known
    #[test] fn flier_lands() { let mut b = Body::new(vec3(0.0, 2.0, 0.0), 0.0); let mut s = Stay::landing(vec![]); for _ in 0..200 { assert_eq!(s.arrival.as_mut().unwrap().look(&mut b, Rock { f: None, whole: true }, &dry, DT), Found::Wait); } /* the block of another place is not the rock here */ let old = felt(&Body::new(vec3(50.0, 0.0, 0.0), 0.0), &hall); assert_eq!(s.arrival.as_mut().unwrap().look(&mut b, all(&old), &dry, DT), Found::Wait); assert_eq!(s.act(false, false, false), Act::Arrive); let f = felt(&b, &hall); assert_eq!(s.arrival.as_mut().unwrap().look(&mut b, all(&f), &dry, DT), Found::Here); assert_eq!(b.feet.y, 2.0);
        let mut b = Body::new(vec3(0.0, -40.0, 0.0), 0.0); let open = Goal::at(Stand::eye(vec3(0.0, 2.0, 0.0), 0.0, 0.0), "open"); let f = felt(&b, &hall); assert_eq!(Stay::landing(vec![Goal::start(), open.clone()]).arrival.unwrap().look(&mut b, all(&f), &dry, DT), Found::Next(open, vec![Goal::start()])); }
    #[test] fn who_moves() { let s = Stay::default(); let c = Stay::coming(&Stand::eye(Vec3::ZERO, 0.0, 0.0), Care::Fits, vec![]); /* free, veiled, paused */ assert_eq!(s.act(true, true, false), Act::Rest, "a flier does not fall behind the veil"); assert_eq!(s.act(true, false, false), Act::Fly); assert_eq!((s.act(true, false, true), s.act(false, false, true)), (Act::Rest, Act::Rest)); assert_eq!((s.act(false, false, false), s.act(false, true, false)), (Act::Walk, Act::Walk)); assert_eq!((c.act(false, true, true), c.act(false, false, false)), (Act::Arrive, Act::Arrive)); assert!(c.breath.air == 1.0 && LIE < STOOP); }
    /// the game sets none before the ground under one is known, none in the water, none in the air
    #[test] fn safe_ground() { let mut b = Body::new(Vec3::ZERO, 0.0); let f = felt(&b, &hall); let t = Turned { f: &f, q: b.turn }; assert!(safe(&b, &t, &dry)); assert!(safe(&b, &t, &|_| still(0.3)) && !safe(&b, &t, &|_| still(0.5))); b.feet.y = 0.9; assert!(!safe(&b, &t, &dry)); b.feet = vec3(5.0, 0.0, 0.0); assert!(!safe(&b, &t, &dry), "the block does not reach here"); }
    /// 30 cm of water at a metre a second: a new body, that has never felt it, is told the same as one that stands in it, when a checkpoint is set by hand, by the game, and on waking. And where nobody knows how fast it goes nobody is left
    #[test] fn water_that_pulls() { let runs = |v: Option<f32>| move |p: Vec3| (p.x < 10.0).then_some(Pool { level: 0.3, speed: v }); let b = Body::new(Vec3::ZERO, 0.0); let f = felt(&b, &hall); let t = Turned { f: &f, q: b.turn }; for (v, good) in [(Some(1.0), false), (Some(0.5), true), (None, false)] { let w = runs(v); assert_eq!((safe(&b, &t, &w), worth(&b, Some(&f), &w)), (good, good), "{v:?}"); let (_, _, g, _) = travel(point(Vec3::ZERO), vec![point(vec3(30.0, 0.0, 0.0))], &hall, &w); assert_eq!(g.stand.unwrap().feet.x, if good { 0.0 } else { 30.0 }); }
        /* chosen by hand one may go into it */ assert_eq!(travel(Goal { care: Care::Fits, ..point(Vec3::ZERO) }, vec![Goal::start()], &hall, &runs(Some(1.0))).3, 1); }
    /// a cleft 25 cm wide in a hall, seen from every side of the lattice of the block, upright or slanting: nobody lands there, nobody is said to be safe there, and one is set beside it
    #[test] fn a_cleft_is_no_place() { for k in 0..8 { for (wide, slant) in [(0.25f32, 0.0f32), (0.25, 0.4), (0.20, 0.0), (0.33, 0.0)] { let x0 = k as f32 * 0.0156; let sd = move |p: Vec3| { let x = (p.x - x0 - p.y * slant) * (1.0 / (1.0 + slant * slant).sqrt()); let cleft = (wide * 0.5 - x.abs()).max(p.z - 1.2); cleft.min(p.y).min(6.0 - p.y) }; let mut b = Body::new(vec3(x0 + slant * 1.0, 0.0, 0.0), 0.4); let f = felt(&b, &sd); let t = Turned { f: &f, q: b.turn }; assert!(b.clear(&t).is_none() && !safe(&b, &t, &dry), "{k} {wide} {slant}"); assert!(lands(&mut b, &t, &dry, Care::Fits, true)); assert!((b.feet.z > 1.3 || wide > 0.3 && b.high < STOOP) && b.feet.y.abs() < 0.05, "{k} {wide} {slant}: {}", b.feet); } } }
    /// a beam at the height of the chest, between the two places that used to be asked. Under it one may lie
    #[test] fn a_beam_at_the_chest() { for (y, wide, thick) in [(0.7f32, 0.10f32, 0.10f32), (0.9, 0.10, 0.10), (1.1, 0.10, 0.10), (1.3, 0.10, 0.10), /* a shelf, thin and wide */ (0.83, 0.6, 0.04), (1.25, 0.6, 0.04)] { let sd = move |p: Vec3| { let q = vec2(p.x.abs() - wide, (p.y - y).abs() - thick); p.y.min(6.0 - p.y).min(q.max(Vec2::ZERO).length() + q.max_element().min(0.0)) }; let mut b = Body::new(Vec3::ZERO, 0.0); let f = felt(&b, &sd); let t = Turned { f: &f, q: b.turn }; assert!(b.clear(&t).is_none() && !safe(&b, &t, &dry), "{y}"); assert!(lands(&mut b, &t, &dry, Care::Safe, true) && b.clear(&t).is_some()); assert!(b.feet.x.abs() > 0.2 || b.high < y - 0.1 || b.feet.y > y, "{y}: {} {}", b.feet, b.high); } }
    /// the plan is replaced while one arrives: the rock of the old one is not good enough however long one waits, the new one has to stay for a moment, and what is to be decided is decided on it
    #[test] fn another_plan_while_arriving() { use crate::ground::Ground; let narrow = |p: Vec3| hall(p); let wide = |p: Vec3| hall(p).min(vec2(p.x, p.z).length() - 0.5); let s = point(Vec3::ZERO).stand.unwrap(); let mut b = s.body(); let mut a = Stay::coming(&s, Care::Fits, vec![Goal::start()]).arrival.unwrap(); let mut g = Ground::default(); g.renew(); let block = |g: &mut Ground, b: &Body, sd: &dyn Fn(Vec3) -> f32| { let f = felt(b, sd); if g.wants(f.lo) { g.asked(f.lo); } g.came(f.v); };
        block(&mut g, &b, &narrow); for _ in 0..20 { assert_eq!(a.look(&mut b, Rock { f: g.sure(), whole: true }, &dry, DT), Found::Wait); } let lo = g.feel().unwrap().lo; g.asked(lo + 1.0); /* now it is replaced, while a block of the old one is still on its way */ g.renew(); for _ in 0..200 { assert_eq!(a.look(&mut b, Rock { f: g.sure(), whole: true }, &dry, DT), Found::Wait); } g.came(felt(&b, &narrow).v); assert!(g.sure().is_none());
        block(&mut g, &b, &wide); let mut n = 0; let to = loop { match a.look(&mut b, Rock { f: g.sure(), whole: true }, &dry, DT) { Found::Wait => n += 1, r => break r } }; assert!(to == Found::Here && (20..30).contains(&n), "{n}"); let f = felt(&b, &wide); assert!(vec2(b.feet.x, b.feet.z).length() > 0.6 && b.clear(&Turned { f: &f, q: b.turn }).is_some(), "{}", b.feet);
        /* something is still to grow there: one waits for it, but not for ever */ let mut a = Stay::coming(&s, Care::Fits, vec![]).arrival.unwrap(); let mut b = s.body(); let f = felt(&b, &narrow); let mut n = 0; while a.look(&mut b, Rock { f: Some(&f), whole: false }, &dry, DT) == Found::Wait { n += 1; } assert!((300..500).contains(&n), "{n}"); }
    /// something grows where one stands: one is set beside it. It does not matter elsewhere, nor to one who is only told of new rock
    #[test] fn it_grows_where_one_stands() { let grown = |p: Vec3| hall(p).min(vec2(p.x, p.z).length() - 0.5); let mut b = Body::new(Vec3::ZERO, 0.0); let mut s = Stay::default(); let f = felt(&b, &hall); let t = Turned { f: &f, q: b.turn }; assert!(!s.shaken(&b, &t, 1)); b.step(&t, Vec3::ZERO, STAND, DT); assert!(!s.shaken(&b, &t, 1) && !s.shaken(&b, &t, 2)); let f = felt(&b, &grown); let t = Turned { f: &f, q: b.turn }; assert!(!s.shaken(&b, &t, 2) && s.shaken(&b, &t, 3)); s.again(); let r = loop { match s.arrival.as_mut().unwrap().look(&mut b, all(&f), &dry, DT) { Found::Wait => {} r => break r } }; assert!(r == Found::Here && b.clear(&t).is_some() && b.feet.y.abs() < 0.05, "{}", b.feet); }
}
