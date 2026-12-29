//! The walk itself: a window, a body, a lamp in the hand.
use crate::{engine::*, ground::{Ground, Need}, gpu::Gpu, plan::*, scenes, sound};
use crate::{way::{Recorder, Step}, menu::{Menu, Pick}, saves::{Point, Word}, stay::{safe, upright, worth, Act, Care, Found, Goal, Rock, Stand, Stay}};
use std::{collections::HashSet, sync::Arc, time::Instant};
use std::f32::consts::PI;
use crate::menu::title::Caving;
use winit::{application::ApplicationHandler, event::*, event_loop::*, keyboard::{KeyCode as K, PhysicalKey}, window::*};
/// what the body feels, in its own upright world: there up is always y, however it is turned in the place itself
pub trait Field {
    fn at(&self, p: Vec3) -> f32;
    fn tell(&self, p: Vec3) -> Option<f32>;
    fn holds(&self, n: &Need) -> bool;
    fn grad(&self, p: Vec3) -> Vec3;
}
// The cached ground never contains a moving part. Ask the committed
// hinge frame alongside it for the duration of one walk step.
struct Occupied<'a>(&'a Feel,&'a crate::moving::Mechanisms);
impl Field for Occupied<'_>{
    fn at(&self,p:Vec3)->f32{self.0.at(p).min(self.1.distance(p))}
    fn tell(&self,p:Vec3)->Option<f32>{self.0.tell(p).map(|d|d.min(self.1.distance(p)))}
    fn holds(&self,n:&Need)->bool{self.0.holds(n)}
    fn grad(&self,p:Vec3)->Vec3{
        if self.0.at(p)<self.1.distance(p){return self.0.grad(p)}
        let d=|a:Vec3|self.at(p+a*0.006)-self.at(p-a*0.006);
        vec3(d(Vec3::X),d(Vec3::Y),d(Vec3::Z)).normalize_or_zero()
    }
}
impl Field for Feel {
    fn at(&self, p: Vec3) -> f32 { Feel::at(self, p) }
    fn tell(&self, p: Vec3) -> Option<f32> { Feel::tell(self, p) }
    fn holds(&self, n: &Need) -> bool { Feel::holds(self, n) }
    fn grad(&self, p: Vec3) -> Vec3 { Feel::grad(self, p) }
}
pub struct Turned<'a> { pub f: &'a dyn Field, pub q: Quat }
impl Turned<'_> { /// does this block of rock lie round this body, or is it still the one of the place it came from? (ground.rs)
    pub fn holds(&self, b: &Body) -> bool { self.f.holds(&b.need()) }
    pub fn at(&self, p: Vec3) -> f32 { self.f.at(self.q * p) } fn tell(&self, p: Vec3) -> Option<f32> { self.f.tell(self.q * p) } fn grad(&self, p: Vec3) -> Vec3 { self.q.inverse() * self.f.grad(self.q * p) } }
#[derive(Clone)] pub struct Body { pub feet: Vec3, pub vel: Vec3, pub yaw: f32, pub pitch: f32, pub high: f32, pub stride: f32, pub fall: bool, /// how long it has been pushing against something it could get under
    push: f32, /// a jump asked for a moment ago; how long off the ground; how far the knees give after landing
    leap: f32, air: f32, /// how far it has gone over the edge of a wall without anything to hold on to (m)
    over: f32, pub dip: f32, /// the turn from the body's upright world to the place; feet, velocity and yaw are in the former
    pub turn: Quat, /// what is left of the last change of gravity: the eye still leans and stands a little where it was
    lean: Quat, ease: Vec3, off: f32, /// climbing: the hand is on the jump key; hanging on a wall; pulling oneself onto a ledge without being asked
    /// the last place where the body stood free, and how high it was: never into the rock and up through it
    free: Option<(Vec3, f32)>, pub grip: bool, pub climb: bool, haul: bool, /// where the water over these feet stands (walker's own frame), what the hands ask for (ahead, right), afloat
    pub level: Option<f32>, pub drive: Vec2, pub swim: bool, /// how the water moves round these legs (walker's own frame), and how deep it is there
    pub stream: Option<(Vec3, f32)>,
    // Vertical water velocity at the swimmer, and the ungrippable rim.
    heave: f32, sea_wall: bool }
pub const STAND: f32 = 1.62; pub const STOOP: f32 = 0.95; pub const CRAWL: f32 = 0.40; pub const LIE: f32 = 0.62;
/// how much room there is over the ground at feet + o: (height of the ground there against the feet, free height above it). None: a wall, or a hole
fn room(f: &Turned, feet: Vec3, o: Vec3, from: f32) -> Option<(f32, f32)> {
    let at = |y: f32| f.at(feet + o + Vec3::Y * y); if at(from) < 0.03 { return None; } let mut y = from; for _ in 0..24 { let d = at(y); if d < 0.012 { break; } if y < -0.8 { return None; } y -= d.max(0.01); }
    let g = y; let mut t = from; for _ in 0..28 { let d = at(t); if d < 0.012 || t > g + 2.2 { break; } t += d.max(0.01); } Some((g, t - g))
}
/// The space a body takes up: balls of one radius at three heights over its feet. This is the one shape there is, for walking, swimming and looking whether there is room somewhere
struct Girth { r: f32, y: [f32; 3] }
/// Rock in a ball: how far (less than 0), and which way is out of it. Where two hollows only just meet the field is small although nothing is there: is there really something where it says the wall is?
fn touch(f: &Turned, p: Vec3, r: f32) -> Option<(f32, Vec3)> { let d = f.at(p) - r; if d >= 0.0 { return None; } let g = f.grad(p); if d > -r + 0.03 && f.at(p - g * (d + r + 0.10)) > 0.04 { return None; } Some((d, g)) }
/// water so deep that one who stands in it begins to swim; one who swims stands up again where it is 10 cm less
const DEEP: f32 = 1.22;
/// how far one is shoved aside at most when one is put somewhere; how deep a slanting roof may reach into a shoulder; and how much too narrow a place may be: rock gives nothing, but the block of the field knows it only every 12.5 cm
const ASIDE: f32 = 0.15; const LEAN: f32 = 0.12; const GIVE: f32 = 0.03;
/// Has a ball enough room here? Just between two walls the field has no slope and tells of no way out, so one looks round: rock on one side may reach into it a little, rock on two sides holds it
fn roomy(f: &Turned, p: Vec3, r: f32) -> bool { let d = f.at(p); if d >= r - GIVE { return true; } let rock: [bool; 8] = std::array::from_fn(|i| { let a = i as f32 * std::f32::consts::FRAC_PI_4; f.at(p + vec3(a.cos(), 0.0, a.sin()) * (r - GIVE)) < 0.0 }); !rock.contains(&true) || d > r - LEAN && !(0..8).any(|i| rock[i] && (3..6).any(|k| rock[(i + k) % 8])) }
/// what of the water's speed a wader is dragged along with. One stands fast as long as speed times depth stays small; from about 0.6 square metres a second on it gets hard, over 1.3 nobody stays on their feet (tests of people in flood channels: Abt 1989, Jonkman 2008)
fn shove(speed: f32, deep: f32) -> f32 { let k = speed * deep; 0.10 * (k / 0.25).min(1.0) + 0.80 * ((k - 0.45) / 0.85).clamp(0.0, 1.0) }
/// the turn nearest to q whose upright is exactly up
fn snap(q: Quat, up: Vec3) -> Quat { let z = q * Vec3::Z; let z = (z - up * z.dot(up)).normalize(); let x = up.cross(z); Quat::from_mat3(&glam::Mat3::from_cols(x, up, z)).normalize() }
impl Body {
    pub fn new(feet: Vec3, yaw: f32) -> Self { Body { feet, vel: Vec3::ZERO, yaw, pitch: 0.0, high: STAND, stride: 0.0, fall: false, push: 0.0, leap: 0.0, air: 0.0, over: 0.0, dip: 0.0, turn: Quat::IDENTITY, lean: Quat::IDENTITY, ease: Vec3::ZERO, off: 0.0, free: None, grip: false, climb: false, haul: false, level: None, drive: Vec2::ZERO, swim: false, stream: None, heave: 0., sea_wall: false } }
    /// in the air of its own will: no ground, no water, no wall
    pub fn floats(&mut self, dt: f32) { self.high += (STAND - self.high) * (1.0 - (-dt * 6.0).exp()); self.fall = true; self.air = 0.0; self.dip = 0.0; self.climb = false; self.haul = false; self.swim = false; self.push = 0.0; self.leap = 0.0; self.level = None; self.stream = None; self.free = None; }
    /// the rock it has to know to stir
    pub fn need(&self) -> Need { Need::of(self.turn * self.feet, self.turn * Vec3::Y) }
    /// where it will go in this picture, as far as one can tell (its own frame)
    pub fn way(&self, dt: f32) -> Vec3 { (self.vel - Vec3::Y * if self.fall { 9.8 * dt } else { 0.0 }) * dt }
    /// How much of its time may pass in this picture. A body goes nowhere where the rock is not known: so long it stands still, with its speed, and goes on when the next block is there
    pub fn may(&self, f: &Feel, dt: f32) -> f32 { dt * f.lets(&self.need(), self.turn * self.way(dt)) }
    /// Goes on for `dt`, by the best that is known of the rock, from block to block. Gives what is left of the time: so long it had to wait, for beyond nothing is known yet
    pub fn goes(&mut self, g: &Ground, wish: Vec3, low: f32, dt: f32) -> f32 {self.go_among(g,wish,low,dt,None)}
    fn go_among(&mut self,g:&Ground,wish:Vec3,low:f32,dt:f32,moving:Option<&crate::moving::Mechanisms>)->f32 { let mut left = dt; for _ in 0..8 { if left < 1e-5 { return 0.0; } let Some((f, _)) = g.known(&self.need(), self.turn * self.way(left)) else { break }; let own = self.may(f, left); if own < 1e-4 { break; } let field=moving.map(|m|Occupied(f,m));
        let f=field.as_ref().map_or(f as &dyn Field,|v| v as &dyn Field);
        self.step(&Turned { f, q: self.turn }, wish, low, own); left -= own; } if left < 1e-4 { 0.0 } else { left } }
    /// Put somewhere on its own way (or left where it is): of what it did there nothing goes on, neither fall nor climbing nor swimming. It still looks where it looked
    pub fn afresh(&self, to: Option<Stand>) -> Body { let s = to.unwrap_or(Stand::of(self)); let mut b = s.body(); if s.turn == self.turn { (b.yaw, b.pitch) = (self.yaw, self.pitch); } b }
    /// does it stand, or swim, where there is room for it? Only such a place is worth being set back to
    fn firm(&self, f: &Turned) -> bool { (!self.fall && self.air == 0.0 || self.swim) && !self.climb && f.holds(self) && self.clear(f).is_some() }
    fn look(&self) -> Quat { Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch) }
    pub fn eye(&self) -> Vec3 { self.feet + Vec3::Y * (self.high - self.dip.min(self.high * 0.4)) }
    /// gravity pulls another way here: the body turns about its middle until its feet find the new ground; the view leans over in under a second
    fn heed(&mut self, f: &Feel, up: Vec3, dt: f32) {
        let k = (-dt * 5.5).exp(); self.lean = Quat::IDENTITY.slerp(self.lean, k); self.ease *= k; let was = self.turn * Vec3::Y; if was.dot(up) > 0.9 { self.off = 0.0; return; } self.off += dt; if self.off < 0.12 { return; } self.off = 0.0;
        let (eye, look, vel) = (self.ease + self.turn * self.eye(), self.lean * self.turn * self.look(), self.turn * self.vel); let mid = self.turn * (self.feet + Vec3::Y * (self.high * 0.5).max(0.35));
        let arc = if was.dot(up) < -0.9 { Quat::from_axis_angle(look * Vec3::X, std::f32::consts::PI) } else { Quat::from_rotation_arc(was, up) }; let q = snap(arc * self.turn, up); let mut t = 0.0; for _ in 0..16 { let d = f.at(mid - up * t); if d < 0.02 || t > 0.8 { break; } t += d.max(0.01); }
        self.turn = q; let i = q.inverse(); self.feet = i * (mid - up * t.min(0.8)); self.vel = i * vel; self.fall = true; let d = i * (look * -Vec3::Z); self.pitch = d.y.clamp(-1.0, 1.0).asin().clamp(-1.4, 1.4); if vec2(d.x, d.z).length() > 0.05 { self.yaw = (-d.x).atan2(-d.z); } else { let r = i * (look * Vec3::X); self.yaw = (-r.z).atan2(r.x); }
        self.lean = look * (self.turn * self.look()).inverse(); self.ease = eye - self.turn * self.eye();
    }
    fn girth(&self) -> Girth { if self.swim { return Girth { r: 0.23, y: [LIE - 0.36, LIE - 0.21, LIE - 0.06] }; } let u = ((self.high - CRAWL) / (STOOP - CRAWL)).clamp(0.0, 1.0); let low = 0.27 + 0.36 * u; let top = (self.high - 0.17).max(low); Girth { r: 0.19 + 0.05 * u, y: [low, (low + top) * 0.5, top] } }
    /// which way a wall shoves one who walks: aside only. The ground carries, and under a roof one stoops
    fn aside(&self, g: Vec3) -> Option<Vec3> { let roof = g.y < -0.45; let g = vec3(g.x, 0.0, g.z); if g.length() < 0.35 || roof && self.high > CRAWL + 0.12 { None } else { Some(g.normalize()) } }
    /// Is there room for this body here, as tall as it is? The one answer for walking, landing, saving and arriving. The back must be free from the knees to the head, and no ball held by the rock (`roomy`). If one is, the walls may shove the body aside as they shove a walker, a hand's breadth at most. Where it stands then
    pub fn clear(&self, f: &Turned) -> Option<Vec3> {
        let g = self.girth(); let mut at = self.feet; let free = |at: Vec3| f.at(at + Vec3::Y * self.high) > 0.03 && (0..13).map(|k| 0.32 + k as f32 * 0.1).take_while(|y| *y == 0.32 || *y < self.high - 0.05).all(|y| f.at(at + Vec3::Y * y) > 0.05) && g.y.iter().all(|y| roomy(f, at + Vec3::Y * *y, g.r));
        for _ in 0..8 { if free(at) { return (at.distance(self.feet) < ASIDE).then_some(at); } for y in g.y { if let Some((d, n)) = touch(f, at + Vec3::Y * y, g.r).and_then(|(d, n)| Some((d, if self.swim { n } else { self.aside(n)? }))) { at -= n * d; } } } None
    }
    /// is it held by the rock, where nobody gets who is as wide as that?
    fn held(&self, f: &Turned) -> bool { let g = self.girth(); g.y.iter().any(|y| !roomy(f, self.feet + Vec3::Y * *y, g.r)) }
    /// Nobody gets into a cleft too narrow for them: a move that ends in one, from a place that is none, goes only as far aside as it can. (Exactly in the middle of a cleft no wall shoves, and one used to walk through 25 cm.) Who is in one already gets out of it any way. True: it has been stopped
    fn balks(&mut self, f: &Turned, from: Vec3) -> bool { if !self.held(f) { return false; } let to = std::mem::replace(&mut self.feet, from); if self.held(f) { self.feet = to; return false; } for p in [vec3(to.x, from.y, from.z), vec3(from.x, from.y, to.z)] { self.feet = p; if !self.held(f) { return true; } } self.feet = from; true }
    /// has it stood free right here a moment ago?
    pub fn stood(&self) -> bool { self.free.is_some_and(|q| q.0.distance(self.feet) < 0.3) }
    /// One has just arrived with the eye at this place: down on to the ground below it, as tall as there is room; if the eye is in the rock, or one cannot be there, the nearest spot that is `good`. False: there is none, and one is where there is at least room, or at least ground
    pub fn alight(&mut self, f: &Turned, good: &dyn Fn(&Body) -> bool) -> bool {
        let eye = self.feet + Vec3::Y * STAND; /* where the known rock ends there is no ground */ let ground = |p: Vec3| -> Option<(f32, f32)> { if f.tell(p)? < 0.14 { return None; } let mut y = 0.0; while y < 2.3 { let d = f.tell(p - Vec3::Y * y)?; if d < 0.03 { break; } y += d.clamp(0.015, 0.25); } if y >= 2.3 { return None; } let mut h = 0.0; while h < 1.9 { let d = f.at(p + Vec3::Y * h); if d < 0.03 { break; } h += d.clamp(0.015, 0.25); } Some((y, y + h)) };
        /* how well it does: 2 good, 1 there is room, 0 there is ground */ let mut best: [Option<(f32, Body)>; 3] = [None, None, None]; for r in [0.0f32, 0.35, 0.7, 1.05, 1.4, 1.75] { for k in 0..if r == 0.0 { 1 } else { 10 } { for dy in [0.0f32, -0.5, 0.5, -1.0, -1.5] { let a = k as f32 * 0.628; let p = eye + vec3(a.cos() * r, dy, a.sin() * r); let Some((down, room)) = ground(p).filter(|g| g.1 > 0.75) else { continue }; let tall = (room - 0.15).clamp(CRAWL, STAND); let mut b = self.clone(); b.feet = p - Vec3::Y * down; b.vel = Vec3::ZERO; b.fall = false; b.swim = false; b.climb = false;
            /* where the shoulders do not fit one may still stoop or lie */ for h in [tall, STOOP, CRAWL + 0.05] { if h > tall { continue; } b.high = h; let cost = r + dy.abs() * 0.6 + (1.75 - room).max(0.0) * 2.0 + (tall - h); let mut c = b.clone(); let rank = match b.clear(f) { Some(at) => { c.feet = at; 1 + good(&c) as usize } None => 0 }; if best[rank].as_ref().is_none_or(|b| cost < b.0) { best[rank] = Some((cost, c)); } if rank == 2 { break; } } } } if best[2].as_ref().is_some_and(|b| b.0 < r + 0.3) { break; } }
        let [ground, room, good] = best; let found = good.is_some(); if let Some((_, b)) = good.or(room).or(ground) { *self = b; } found
    }
    /// how far down from the feet the ground is, 1.1 m or more: too far to tell
    fn bed(&self, f: &Turned) -> f32 { let mut bed = 0.0; while bed < 1.4 { let d = f.at(self.feet + Vec3::Y * (0.3 - bed)); if d < 0.03 { break; } bed += d.max(0.02); } bed - 0.3 }
    /// from walking or falling to swimming: the eye stays where it is
    fn lie_down(&mut self) { self.feet.y += self.high - LIE; self.high = LIE; self.swim = true; }
    /// and back on to the ground that lies so far under it
    fn stand_up(&mut self, bed: f32) { self.feet.y -= bed; self.high = (self.high + bed).clamp(CRAWL, STAND); self.swim = false; self.fall = false; self.vel.y = 0.0; }
    /// so high the feet of one who floats are
    fn afloat(level: f32) -> f32 { level + 0.10 - LIE }
    /// Does it swim here or stand? The one answer for a body that has been put somewhere, however it got there: from the water that stands there and the ground under it, and not from what it did before, for nobody has written that down. It brings no speed along. Where one can stand with the head out one stands; else one swims, and close under the surface, or a little over it (the waves are others than they were), one floats. Out of the water nothing changes: one stands, or falls
    pub fn settle(&mut self, f: &Turned, level: Option<f32>) {
        self.vel = Vec3::ZERO; self.swim = false; self.level = level; let Some(l) = level else { return }; let bed = self.bed(f); let (deep, hangs) = (l - self.feet.y + bed, bed > 0.15); if deep < LIE - 0.1 || self.feet.y > l + 0.5 { return; }
        let out = f.at(self.feet + Vec3::Y * (deep + 0.25 - bed)) > 0.05; if out && deep < if hangs { DEEP - 0.1 } else { DEEP } { if hangs { self.stand_up(bed); } return; }
        self.lie_down(); self.fall = false; self.air = 0.0; let top = Body::afloat(l); if self.feet.y > top - 0.6 { let was = std::mem::replace(&mut self.feet.y, top); if self.clear(f).is_none() { self.feet.y = was; } }
    }
    /// under or on the water: one lies in it and goes where one looks. Space up, stoop down. False when there is ground to stand on again
    fn swims(&mut self, f: &Turned, low: f32, dt: f32) -> bool {
        let Some(l) = self.level else { self.swim = false; return false }; if self.climb { return false; } let deep = l - self.feet.y; if !self.swim { if deep < DEEP || self.high < 1.0 && deep < self.high + 0.1 { return false; } self.lie_down(); }
        let bed = self.bed(f); if l - (self.feet.y - bed) < DEEP - 0.1 && bed < 1.1 && f.at(self.feet + Vec3::Y * (LIE + 0.3)) > 0.1 && low > STOOP { self.high = LIE; self.stand_up(bed); return false; }
        let top = Body::afloat(l); let look = self.look(); let mut go = look * vec3(self.drive.x, 0.0, -self.drive.y); if self.grip { go.y += 0.9; } if low < STAND { go.y -= 0.9; } let on = self.feet.y > top - 0.12; if on && go.y > -0.35 && !(low < STAND) { go.y = go.y.max(0.0); } let go = go.normalize_or(Vec3::ZERO) * 1.35 * if self.drive.length() > 1.2 { 1.5 } else { 1.0 };
        self.stride += dt * go.length() * 0.35; let pull = 0.72 + 0.28 * (self.stride * 4.3).sin(); let mut with = self.stream.map_or(Vec3::ZERO, |s| s.0);
        // Damping acts relative to the moving surface. Fade it on a dive.
        let follow = (1.-(top-self.feet.y).max(0.)/1.2).max(0.);
        with.y += self.heave*follow; /* a swimmer goes with the water */ self.vel += (go * pull + with - self.vel) * (1.0 - (-dt * 2.2).exp()); if go == Vec3::ZERO || (self.heave!=0. && go.y.abs()<0.05) { /* who rests is borne up: hardly, deep down; close under the surface so strongly that the head stays out on the waves, too */ let d = top - self.feet.y; self.vel.y += (0.05 + d * 12.0 * (1.0 - d.max(0.0) / 0.7).max(0.0)) * dt; }
        let n = ((self.vel.length() * dt / 0.05).ceil() as i32).clamp(1, 8); for _ in 0..n { let from = self.feet; self.feet += self.vel * dt / n as f32; for _ in 0..3 { for y in [LIE - 0.06, LIE - 0.36] { if let Some((d, g)) = touch(f, self.feet + Vec3::Y * y, 0.23) { self.feet -= g * d; let v = self.vel.dot(g); if v < 0.0 { self.vel -= g * v; } } } } if self.balks(f, from) { self.vel = Vec3::ZERO; } }
        if self.feet.y > top { self.feet.y += (top - self.feet.y) * (1.0 - (-dt * 6.0).exp()); self.vel.y = self.vel.y.min(0.0); }
        let dir = vec3(go.x, 0.0, go.z).normalize_or(Vec3::ZERO); if !self.sea_wall && on && dir != Vec3::ZERO && (self.ledge(f, dir).is_some() || self.grip && f.at(self.feet + dir * 0.45 + Vec3::Y * 0.5) < 0.08) { self.push += dt; if self.push > 0.3 { self.climb = true; self.haul = !self.grip; self.swim = false; } } else { self.push = 0.0; }
        self.fall = false; self.air = 0.0; self.dip *= (-dt * 9.0).exp(); self.high += (LIE - self.high) * (1.0 - (-dt * 6.0).exp()); true
    }
    /// a ledge ahead that one can pull oneself onto: its height over the feet
    fn ledge(&self, f: &Turned, dir: Vec3) -> Option<f32> {
        for a in [0.45, 0.62, 0.8] { let o = self.feet + dir * a; let mut y = 1.75; if f.at(o + Vec3::Y * y) < 0.10 || f.at(self.feet + Vec3::Y * y) < 0.12 { continue; } for _ in 0..24 { let d = f.at(o + Vec3::Y * y); if d < 0.03 || y < 0.40 { break; } y -= d.clamp(0.015, 0.2); } if y > 0.42 && y < 1.40 && f.at(o + Vec3::Y * (y + 0.36)) > 0.24 { return Some(y); } } None
    }
    /// is there an edge to get on to, up to an arm's length ahead and no more than a knee's height over or under the feet?
    fn lip(&self, f: &Turned, dir: Vec3) -> bool { [0.25, 0.45, 0.65, 0.85].iter().any(|a| { let o = self.feet + dir * *a; let mut y = 0.55; if f.at(o + Vec3::Y * y) < 0.05 { return false; } for _ in 0..40 { let d = f.at(o + Vec3::Y * y); if d < 0.03 { return true; } y -= d.max(0.015); if y < -0.45 { return false; } } false }) }
    /// hands on the rock: up while one leans into the wall with the jump key held, down when one backs off; over the edge by itself. The speed comes in pulls. True while climbing
    fn climbs(&mut self, f: &Turned, dir: Vec3, back: bool, dt: f32) -> bool {
        if self.sea_wall { self.climb=false; self.haul=false; return false; }
        let wall = |s: &Self, d: Vec3, from: f32| [0.3, 0.55, 0.8, 1.15, 1.45].iter().any(|y| *y >= from && *y < s.high && f.at(s.feet + d * 0.46 + Vec3::Y * *y) < 0.07); let going = dir != Vec3::ZERO; let on = going && !back && wall(self, dir, 0.0);
        if !self.climb { if on && self.grip && (self.air > 0.10 || self.push > 0.12) { self.climb = true; } else if on && self.push > 0.28 && !self.fall && self.ledge(f, dir).is_some() { self.climb = true; self.haul = true; } } if !self.climb { return false; }
        if self.haul && !going || !self.haul && !self.grip { self.climb = false; self.haul = false; return false; }
        self.leap = 0.0; self.stride += dt * 1.1; let pull = 0.62 + 0.38 * (self.stride * 4.3).sin(); let side = [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z].iter().any(|d| wall(self, *d, 0.0));
        if back { if side { self.vel.y = -1.0 * pull; } else { self.climb = false; } } else if on { self.vel.y = 1.25 * pull; self.over = 0.0; } else if going { /* the wall has ended: over its edge, if there is one, and not a step farther on nothing */ self.over += vec2(self.vel.x, self.vel.z).length() * dt; if self.over > 1.1 || self.fall && !self.lip(f, dir) { self.climb = false; self.haul = false; return false; } if self.vel.y > 0.0 || self.fall { self.vel.y = 0.0; } self.haul = true; if !self.fall { self.climb = false; self.haul = false; } } else if side { self.vel.y = 0.0; } else { self.climb = false; } self.climb
    }
    /// lean: how fast one gets along at this height (1 upright)
    fn pace(&self) -> f32 { let h = self.high; if h > STOOP { 0.45 + 0.55 * (h - STOOP) / (STAND - STOOP) } else { 0.24 + 0.21 * (h - CRAWL) / (STOOP - CRAWL) } }
    pub fn step(&mut self, f: &Turned, wish: Vec3, low: f32, dt: f32) {
        if self.swims(f, low, dt) { return; } let wade = self.level.map(|l| ((l - self.feet.y) / 1.2).clamp(0.0, 1.0)).unwrap_or(0.0);
        let wish = wish * self.pace() * (1.0 - 0.55 * wade) + self.stream.map_or(Vec3::ZERO, |s| s.0 * shove(s.0.length(), s.1)); let k = 1.0 - (-dt * 10.0).exp(); self.vel.x += (wish.x - self.vel.x) * k; self.vel.z += (wish.z - self.vel.z) * k; let back = wish.dot(vec3(-self.yaw.sin(), 0.0, -self.yaw.cos())) < -0.5; let hangs = self.climbs(f, vec3(wish.x, 0.0, wish.z).normalize_or(Vec3::ZERO), back, dt); if hangs { if back { self.vel.x = 0.0; self.vel.z = 0.0; } self.air = 0.0; } else if self.fall { self.vel.y -= 9.8 * dt; } let n = (((self.vel.length() + 1.0) * dt / 0.06).ceil() as i32).clamp(1, 12); let was = self.feet; self.leap -= dt; self.air = if self.fall { self.air + dt } else { 0.0 }; self.dip *= (-dt * 9.0).exp();
        if self.leap > 0.0 && self.air < 0.12 && self.vel.y <= 0.0 && self.high > 0.85 { self.vel.y = if self.high > 1.4 { 3.95 } else { 3.0 }; self.fall = true; self.air = 0.12; self.leap = 0.0; }
        let girth = self.girth(); let from = (self.high - 0.08).min(0.46);
        for _ in 0..n { let h = dt / n as f32; let past = self.feet; self.feet += self.vel * h;
            for _ in 0..3 { for y in girth.y { if let Some((d, g)) = touch(f, self.feet + Vec3::Y * y, girth.r).and_then(|(d, g)| Some((d, self.aside(g)?))) { self.feet -= g * d; let v = self.vel.dot(g); if v < 0.0 { self.vel -= g * v; } } } }
            /* who falls on to a cleft is caught in it by the hips */ if self.balks(f, past) { let falls = self.vel.y < 0.0; self.vel = Vec3::ZERO; if falls { self.fall = false; continue; } }
            if self.vel.y > 0.0 && f.at(self.feet + Vec3::Y * (self.high + 0.02)) < 0.1 { self.vel.y = 0.0; }
            // the ground: feel downward from knee height, over the width of a foot
            let mut top = f32::MIN; for o in [Vec3::ZERO, vec3(0.1, 0.0, 0.0), vec3(-0.1, 0.0, 0.0), vec3(0.0, 0.0, 0.1), vec3(0.0, 0.0, -0.1)] { let mut y = from; for _ in 0..48 { let d = f.at(self.feet + o + Vec3::Y * y); if y < -0.7 { break; } /* close beside a wall it goes down in small steps: where they end is no ground. Counted as such, it lifted one who pressed into a cleft up to the roof */ if d < 0.012 { top = top.max(y); break; } y -= d.max(0.01); } }
            if self.vel.y > 0.0 { self.fall = true; } else if top > -0.02 || (!self.fall && top > -0.42) { let r = if self.fall { 1.0 } else { 1.0 - (-h * 16.0).exp() }; self.feet.y += top * r; if self.fall { self.dip = (-self.vel.y * 0.028).clamp(0.0, 0.30); } self.vel.y = 0.0; self.fall = false; } else { self.fall = true; } }
        /* a jaw of rock has closed round the whole body: back to where it was free */ if self.free.is_some_and(|q| q.0.distance(self.feet) > 1.0) { self.free = None; } let (knee, head) = (f.at(self.feet + Vec3::Y * 0.32), f.at(self.feet + Vec3::Y * self.high)); if knee < -0.04 && head < 0.02 { if let Some(q) = self.free { self.feet = q.0; self.high = q.1; self.vel = Vec3::ZERO; self.climb = false; self.haul = false; self.push = 0.0; } } else if self.clear(f).is_some() { self.free = Some((self.feet, self.high)); }
        if hangs && back && !self.fall { self.climb = false; }
        self.stride += vec2(self.vel.x, self.vel.z).length() * dt / self.pace().max(0.3);
        // how low must one go? Under what hangs here, and under what comes next; as low as a crawl only when leaning into it for a moment
        let mut want = low; let head = 0.15; for o in [Vec3::ZERO, vec3(0.16, 0.0, 0.0), vec3(-0.16, 0.0, 0.0), vec3(0.0, 0.0, 0.16), vec3(0.0, 0.0, -0.16)] { if let Some((g, h)) = room(f, self.feet, o, from.min(0.3)) { if h > 0.45 { want = want.min(g + h - head); } } }
        let dir = vec3(wish.x, 0.0, wish.z).normalize_or(Vec3::ZERO); let going = dir != Vec3::ZERO; let done = (self.feet - was) * vec3(1.0, 0.0, 1.0); let stuck = going && done.dot(dir) < 0.35 * wish.length() * dt; self.push = if stuck { self.push + dt } else { (self.push - dt * 0.5).max(0.0) };
        if going { for a in [0.3, 0.55, 0.8] { match room(f, self.feet, dir * a, 0.3).or_else(|| room(f, self.feet, dir * a, 0.55)) { Some((g, h)) if h > CRAWL + 0.08 && g < 0.45 => { let w = g + h - head; if w > STOOP - 0.1 || self.push > 0.22 || self.high < STOOP - 0.1 { want = want.min(w - 0.02); } } _ => break } } }
        for _ in 0..12 { if self.high > CRAWL && f.at(self.feet + Vec3::Y * (self.high + 0.04)) < 0.05 { self.high = (self.high - 0.02).max(CRAWL); } }
        let want = want.clamp(CRAWL, STAND); let quick = if want < self.high { 7.5 } else { 3.2 }; self.high += (want - self.high) * (1.0 - (-dt * quick).exp());
    }
}
/// Where one has walked. A pit between fallen blocks can hold a body that cannot climb yet: whoever tries for long and comes no further than an arm's length is set back on the way they came
/// Only places are kept where one stood, or swam, and there was room (`Body::firm`), never one in the air. Whoever is set back to one has forgotten all that came after it: else the next time would lead into the pit again
#[derive(Default)] pub struct Trail { pts: Vec<Mark>, count: u32, held: Vec3, pub tried: f32, /// the edges one has dropped from and not come back to; where one stood last; how long the way back has been asked for
    brinks: Vec<Mark>, stood: Option<Mark>, asked: f32 }
/// a place on the way, and how many came before it
#[derive(Clone, Copy)] struct Mark { s: Stand, n: u32 }
impl Trail {
    /// remember every drop too high to climb back; whoever asks for the way back (R held for a second) is set at the edge he fell from last, or a few steps back along his way. Until there is real climbing
    fn back(&mut self, s: &Stand, on: bool, ask: bool, dt: f32) -> Option<Stand> {
        let up = s.turn * Vec3::Y; let feet = s.feet; let over = |m: &Mark| (m.s.feet - feet).dot(up);
        if on { if let Some(m) = self.stood { if over(&m) > 0.82 && m.s.feet.distance(feet) < 25.0 && m.s.turn == s.turn { self.brinks.push(m); if self.brinks.len() > 12 { self.brinks.remove(0); } } } self.stood = Some(Mark { s: *s, n: self.count }); while self.brinks.last().is_some_and(|b| over(b) < 0.5 && feet.distance(b.s.feet) < 3.0) { self.brinks.pop(); } }
        if !ask { self.asked = 0.0; return None; } if self.asked < 0.0 { return None; } self.asked += dt; if self.asked < 0.9 { return None; } self.asked = -1.0;
        let to = match self.brinks.pop() { Some(b) => b, None => *self.pts.iter().rfind(|p| p.s.feet.distance(feet) > 3.0)? }; Some(self.set(to))
    }
    fn step(&mut self, s: &Stand, on: bool, trying: bool, dt: f32) -> Option<Stand> {
        let feet = s.feet; if on && self.pts.last().is_none_or(|p| p.s.feet.distance(feet) > 1.0) { self.count += 1; self.pts.push(Mark { s: *s, n: self.count }); if self.pts.len() > 60 { self.pts.remove(0); } }
        if feet.distance(self.held) > 1.7 { self.held = feet; self.tried = 0.0; } else if trying { self.tried += dt; }
        if self.tried < 14.0 { return None; } let to = *self.pts.iter().rfind(|p| p.s.feet.distance(feet) > 3.0)?; Some(self.set(to))
    }
    /// he is set back to there
    fn set(&mut self, to: Mark) -> Stand { self.pts.retain(|p| p.n <= to.n); self.brinks.retain(|p| p.n <= to.n); self.held = to.s.feet; self.tried = 0.0; self.stood = Some(to); to.s }
}
#[cfg(test)] mod tests { use super::*;
    fn on(p: Vec3) -> Stand { Stand { feet: p, turn: Quat::IDENTITY, yaw: 0.0, pitch: 0.0, high: Some(STAND) } }
    /// He walks to an edge, falls three metres and wanders about below. The way back leads to the edge; asked again it leads farther back, never into the pit or into the air
    #[test] fn the_way_back() { let mut t = Trail::default(); let dt = 1.0 / 60.0; let mut go = |t: &mut Trail, p: Vec3, firm: bool, ask: bool| { let r = t.back(&on(p), firm, ask, dt); if r.is_none() { assert!(t.step(&on(p), firm, false, dt).is_none()); } r }; for i in 0..300 { assert!(go(&mut t, vec3(i as f32 * 0.02, 5.0, 0.0), true, false).is_none()); } for i in 0..30 { assert!(go(&mut t, vec3(6.2, 5.0 - i as f32 * 0.1, 0.0), false, false).is_none()); } for i in 0..900 { assert!(go(&mut t, vec3(6.5 + (i as f32 * 0.01).sin() * 4.0, 2.0, 0.0), true, false).is_none()); }
        let mut at = vec3(9.0, 2.0, 0.0); let mut all = vec![]; for i in 0..400 { if let Some(s) = go(&mut t, at, true, i % 100 < 90) { at = s.feet; all.push(at); } } assert!(all.len() >= 2 && all[0].y == 5.0 && all[0].x > 5.9, "{all:?}"); assert!(all.iter().all(|p| p.y == 5.0) && all[1].x < 3.1, "back into the pit: {all:?}"); assert!(t.brinks.is_empty() && t.pts.iter().all(|p| p.s.feet.y == 5.0)); }
    #[test] fn set_back() { let mut t = Trail::default(); for i in 0..600 { assert!(t.step(&on(vec3(i as f32 * 0.02, 0.0, 0.0)), true, true, 1.0 / 60.0).is_none()); } let pit = vec3(12.0, -1.5, 0.0); let mut out = None; for i in 0..60 * 20 { out = t.step(&on(pit + vec3((i as f32 * 0.05).sin() * 0.6, 0.0, 0.0)), true, true, 1.0 / 60.0); if out.is_some() { break; } } let p = out.expect("not set back").feet; assert!(p.y == 0.0 && p.distance(pit) < 4.6); for _ in 0..60 * 60 { assert!(t.step(&on(p), true, false, 1.0 / 60.0).is_none(), "one may stand still for ever"); } }
    /// set back out of a long fall, or from a wall: nothing of it goes on
    #[test] fn afresh_nothing_goes_on() { let mut b = Body::new(vec3(0.0, -90.0, 0.0), 0.7); b.pitch = 0.2; b.fall = true; b.air = 13.9; b.vel.y = -40.0; b.climb = true; b.haul = true; b.swim = true; b.level = Some(-89.0); b.free = Some((b.feet, STAND)); b.over = 0.5; let c = b.afresh(Some(on(vec3(1.0, 5.0, 2.0)))); assert!(c.feet == vec3(1.0, 5.0, 2.0) && (c.yaw, c.pitch) == (0.7, 0.2) && c.vel == Vec3::ZERO && c.air == 0.0 && !c.fall && !c.climb && !c.haul && !c.swim && c.free.is_none() && c.level.is_none()); }
    /// he climbs a pillar 40 cm thick with nothing behind it but a pit, and walks on: over the edge he falls. He used to hang on nothing and go on and on
    #[test] fn nobody_walks_on_air() { let sd = |p: Vec3| { let q = vec2((p.z + 1.0).abs() - 0.2, p.y - 2.4); let pillar = q.max(Vec2::ZERO).length() + q.max_element().min(0.0); p.y.max(-(p.z + 1.0)).min(p.y + 30.0).min(pillar) }; let mut b = Body::new(Vec3::ZERO, 0.0); b.grip = true; let (mut top, mut far) = (0.0f32, 0.0f32); for _ in 0..60 * 9 { let f = crate::ground::tests::round(&b, &sd); b.step(&Turned { f: &f, q: b.turn }, vec3(0.0, 0.0, -3.0), STAND, 1.0 / 60.0); top = top.max(b.feet.y); if b.feet.y > -0.5 { far = far.min(b.feet.z); } } assert!(top > 2.2 && far > -4.5 && b.feet.y < -20.0, "highest {top}, {far} m out, ends at {}", b.feet);
        /* a high wall that ends at x = 1.5, and he climbs up along it: where it ends his hands find nothing, and he comes down */ let sd = |p: Vec3| { let q = vec2((p.z + 1.0).abs() - 0.2, p.x - 1.5); p.y.min(q.max(Vec2::ZERO).length() + q.max_element().min(0.0)) }; let mut b = Body::new(vec3(-0.5, 0.0, 0.0), 0.0); b.grip = true; let mut top = 0.0f32; for _ in 0..60 * 12 { let f = crate::ground::tests::round(&b, &sd); b.step(&Turned { f: &f, q: b.turn }, vec3(1.0, 0.0, -2.5), STAND, 1.0 / 60.0); top = top.max(b.feet.y); } assert!(top > 0.8 && b.feet.x > 1.5 && b.feet.y < 0.1 && !b.climb, "highest {top}, ends at {}", b.feet); }
    fn walk(sd: &dyn Fn(Vec3) -> f32, secs: f32) -> (Body, f32) { let mut b = Body::new(Vec3::ZERO, 0.0); let mut least = 9.0f32; for _ in 0..(secs * 60.0) as i32 { let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); b.step(&Turned { f: &Feel { lo, step: 0.125, v }, q: b.turn }, vec3(0.0, 0.0, -3.0), STAND, 1.0 / 60.0); least = least.min(b.high); } (b, least) }
    /// a roof that comes down to `gap` between 3 m and 7 m ahead and rises again
    fn under(gap: f32, steep: f32) -> impl Fn(Vec3) -> f32 { move |p| { let r = (((p.z + 5.0).abs() - 2.0) * steep).clamp(0.0, 2.0); (p.y.min((gap + r - p.y) * 0.75)).min(1.5 - p.x.abs()) } }
    #[test] fn crawls_under() { for (gap, steep) in [(1.3, 1.0), (0.9, 0.5), (0.62, 0.4), (0.62, 1.2), (0.7, 20.0)] { let (b, least) = walk(&under(gap, steep), 26.0); println!("gap {gap} steep {steep}: got to {:.1}, lowest {least:.2}, now {:.2}", b.feet.z, b.high); assert!(b.feet.z < -8.5 && b.high > 1.5); } }
    /// a floor that bends up into a wall by a quarter round of 1.6 m; on the wall, up is away from the wall
    #[test] fn walks_up_the_wall() { let r = 1.6; let sd = move |p: Vec3| { let (y, z) = (p.y, p.z + 6.0); if y < r && z < r { r - vec2(r - y, r - z).length() } else { y.min(z) } }; let up = move |p: Vec3| { let (y, z) = (p.y, p.z + 6.0); if z < y { Vec3::Z } else { Vec3::Y } };
        let mut b = Body::new(Vec3::ZERO, 0.0); let mut turns = 0; let mut last = b.turn * b.eye(); for i in 0..600 { let e = b.turn * b.eye(); let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); let f = Feel { lo, step: 0.125, v }; let t0 = b.turn; b.heed(&f, up(b.turn * (b.feet + Vec3::Y * 0.5)), 1.0 / 60.0); if b.turn != t0 { turns += 1; }
            let d = vec3(-b.yaw.sin(), 0.0, -b.yaw.cos()); let q = b.turn; b.step(&Turned { f: &f, q }, d * 3.0, STAND, 1.0 / 60.0); let e = b.ease + b.turn * b.eye(); if i % 40 == 0 { println!("{i} eye {:.2} {:.2} up {:.1} fall {} jump {:.3}", e.y, e.z, b.turn * Vec3::Y, b.fall, e.distance(last)); } assert!(i < 2 || e.distance(last) < 0.22, "the eye jumped {}", e.distance(last)); last = e; }
        let w = b.turn * b.feet; assert!(turns == 1 && w.y > 6.0 && (w.z + 6.0).abs() < 0.2, "turns {turns}, feet {w}"); }
    /// a slit in a wall 2 m thick, straight ahead or a little beside: wherever a walker gets to there is room for one, and there is none in a slit into which nobody gets
    #[test] fn room_where_one_walks() { for (wide, off) in [(0.25f32, 0.0f32), (0.33, 0.0), (0.40, 0.03), (0.45, 0.0), (0.50, 0.06), (0.60, 0.1), (0.8, 0.0)] { let sd = move |p: Vec3| { let slit = wide * 0.5 - (p.x - off).abs(); let q = (p.z + 3.0).abs() - 1.0; let wall = if q > 0.0 && slit < 0.0 { vec2(q, slit).length() } else if slit < 0.0 { q } else { slit.max(q) }; wall.min(p.y).min(3.0 - p.y) }; let field = |b: &Body| { let lo = crate::ground::corner(b.need().mid()); Feel { lo, step: 0.125, v: (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect() } };
        let mut b = Body::new(Vec3::ZERO, 0.0); let (mut n, mut fit) = (0, 0); for _ in 0..60 * 6 { let f = field(&b); let t = Turned { f: &f, q: b.turn }; b.step(&t, vec3(0.0, 0.0, -3.0), STAND, 1.0 / 60.0); n += 1; fit += b.clear(&t).is_some() as i32; } let mut c = Body::new(vec3(off, 0.0, -3.0), 0.0); let f = field(&c); let t = Turned { f: &f, q: c.turn }; let within = c.clear(&t).is_some(); c.high = CRAWL; println!("slit {wide}: got to {:.2}, room in {fit} of {n}; within it: upright {within}, lying {}", b.feet.z, c.clear(&t).is_some()); assert!(fit * 100 >= n * 98, "{wide}"); assert!(b.feet.z > -2.05 || within, "{wide}: a walker gets in where there is said to be no room"); assert!(wide > 0.35 || !within && b.feet.z > -2.2); assert!(wide < 0.44 || b.feet.z < -5.0, "one gets through"); } }
    /// a cleft in the ground: one falls on to it and is caught, and walks away from it; into a pit one falls
    #[test] fn does_not_fall_into_a_cleft() { for (wide, falls) in [(0.25f32, false), (0.35, false), (0.9, true)] { let sd = move |p: Vec3| { let slit = wide * 0.5 - p.x.abs(); (if p.y > 0.0 { if slit > 0.0 { vec2(p.y, slit).length() } else { p.y } } else { slit }).min(p.y + 3.0).min(4.0 - p.y) }; let mut b = Body::new(vec3(0.0, 0.8, 0.0), 0.0); let mut low = 9.0f32; for i in 0..60 * 5 { let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); b.step(&Turned { f: &Feel { lo, step: 0.125, v }, q: b.turn }, if i < 120 { Vec3::ZERO } else { vec3(3.0, 0.0, 0.0) }, STAND, 1.0 / 60.0); low = low.min(b.feet.y); } println!("cleft {wide}: lowest {low:.2}, ends at {:.2}", b.feet); assert!(if falls { low < -2.8 } else { low > -0.75 && b.feet.x > 1.0 && b.feet.y.abs() < 0.05 }, "{wide}"); } }
    /// arriving with the feet under the floor, or with the head in the roof
    #[test] fn alights() { for (eye, floor, roof) in [(1.62f32, 0.0f32, 2.6f32), (1.0, 0.0, 2.6), (2.7, 0.0, 2.6), (0.9, 0.0, 1.2)] { let sd = move |p: Vec3| (p.y - floor).min(roof - p.y); let mut b = Body::new(vec3(0.0, eye - STAND, 0.0), 0.0); let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); let t = b.turn; assert!(b.alight(&Turned { f: &Feel { lo, step: 0.125, v }, q: t }, &|_| true)); println!("eye {eye}: feet {:.2} high {:.2}", b.feet.y, b.high); assert!((b.feet.y - floor).abs() < 0.08 && b.high < roof && b.high > 0.7); } }
    /// a pool: a floor at -3 between z = -2 and -9, shores at 0 (the far one 0.5 above the water), water at -0.3; a roof over its middle that comes down under the water: a sump
    #[test] fn swims_through() { let sd = |p: Vec3| { let shore = if p.z > -5.5 { (p.y).max(-2.0 - p.z) } else { (p.y).max(p.z + 9.0) }; let shore = if shore > 0.0 { shore } else { shore }; let roof = vec2((p.y + 1.1).min(0.0), ((p.z + 5.5).abs() - 0.6).max(0.0)); let roof = if p.y > -1.1 { (p.z + 5.5).abs() - 0.6 } else { roof.length() }; (p.y + 3.0).min(shore).min(roof).min(3.0 - p.y).min(1.2 - p.x.abs()) };
        let mut b = Body::new(Vec3::ZERO, 0.0); let mut under = 0; for i in 0..60 * 40 { let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); b.level = Some(-0.3); b.drive = vec2(0.0, 1.0); b.pitch = if b.feet.z < -5.9 { 0.7 } else if b.feet.z < -2.3 && b.feet.y + b.high > -1.9 { -0.8 } else { 0.0 }; b.step(&Turned { f: &Feel { lo, step: 0.125, v }, q: b.turn }, vec3(0.0, 0.0, -3.0), STAND, 1.0 / 60.0); if b.feet.y + b.high < -0.35 { under += 1; } if i % 60 == 0 { print!(" {:.1}/{:.1}{}{}", b.feet.y, b.feet.z, if b.swim { "s" } else { "" }, if b.climb { "c" } else { "" }); } if b.feet.z < -11.0 { break; } } println!("  under water {:.1} s", under as f32 / 60.0); assert!(b.feet.z < -10.0 && b.feet.y > -0.1 && !b.swim && under > 60, "{}", b.feet); }
    /// a brook does not move one who stands in it, a deep fast river takes them along
    #[test] fn water_shoves() { for (v, deep, lo, hi) in [(0.6f32, 0.25f32, 0.0f32, 0.35f32), (1.2, 0.5, 0.2, 1.6), (1.8, 0.95, 4.5, 9.0)] { let sd = |p: Vec3| p.y; let mut b = Body::new(Vec3::ZERO, 0.0); for _ in 0..60 * 5 { let lo = crate::ground::corner(b.need().mid()); let v3 = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); b.level = Some(deep); b.stream = Some((vec3(v, 0.0, 0.0), deep)); b.step(&Turned { f: &Feel { lo, step: 0.125, v: v3 }, q: b.turn }, Vec3::ZERO, STAND, 1.0 / 60.0); } println!("{v} m/s, {deep} m deep: carried {:.2} m in 5 s", b.feet.x); assert!(b.feet.x >= lo && b.feet.x <= hi); } }
    /// a wall of `h` metres right ahead with flat ground on top; `grip`: the jump key held
    fn up(h: f32, grip: bool, secs: f32) -> Body { let sd = move |p: Vec3| { let (a, b) = (p.z + 2.0, p.y - h); let block = if a > 0.0 && b > 0.0 { vec2(a, b).length() } else { a.max(b) }; p.y.min(9.0 - p.y).min(block).min(1.0 - p.x.abs()) }; let mut b = Body::new(Vec3::ZERO, 0.0); b.grip = grip; for i in 0..(secs * 60.0) as i32 { let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); b.step(&Turned { f: &Feel { lo, step: 0.125, v }, q: b.turn }, vec3(0.0, 0.0, -3.0), STAND, 1.0 / 60.0); if i % 30 == 0 { print!(" {:.1}/{:.1}{}", b.feet.y, b.feet.z, if b.climb { "c" } else { "" }); } } println!("  wall {h} grip {grip}"); b }
    #[test]
    fn swimmer_rides_the_set() {
        let chart=crate::waves::Chart::new(Vec2::ZERO,10.,7,|_| (7.,1.));
        let mut b=Body::new(Vec3::Y*Body::afloat(chart.height(Vec2::ZERO,0.)),0.);
        b.swim=true;
        b.high=LIE;
        let f=Feel {lo:Vec3::splat(-2.),step:0.125,v:vec![6.;32768]};
        let mut lo=f32::MAX;
        let mut hi=f32::MIN;
        for i in 0..1800 {
            let t=i as f32/60.;
            let h=|t|chart.height(Vec2::ZERO,t);
            b.level=Some(h(t));
            b.heave=(h(t+0.05)-h(t-0.05))*10.;
            b.step(&Turned {f:&f,q:b.turn},Vec3::ZERO,STAND,1./60.);
            assert!(b.swim);
            assert!((b.feet.y-Body::afloat(h(t))).abs()<0.28);
            lo=lo.min(b.feet.y);
            hi=hi.max(b.feet.y);
        }
        assert!(hi-lo>1.);
    }
    #[test]
    fn a_crest_is_not_a_handhold() {
        let mut b = Body::new(vec3(0.,Body::afloat(crate::waves::HIGH),0.),0.);
        b.level=Some(crate::waves::HIGH);
        b.grip=true; b.sea_wall=true; b.swim=true; b.drive=Vec2::Y;
        let lo=crate::ground::corner(b.need().mid());
        let v=(0..32768).map(|i|lo.z+(i/1024) as f32*0.125+0.45).collect();
        let f=Feel {lo,step:0.125,v};
        for _ in 0..90 {
            b.step(&Turned {f:&f,q:b.turn},-Vec3::Z,STAND,1./60.);
            assert!(!b.climb && b.swim);
        }
    }
    #[test] fn climbs_out() { for (h, grip) in [(0.7, false), (1.2, false), (1.6, true), (2.4, true), (6.0, true)] { let b = up(h, grip, 4.0 + h * 1.6); assert!(b.feet.y > h - 0.1 && b.feet.z < -2.4 && !b.fall, "{h}: {}", b.feet); } let b = up(2.4, false, 6.0); assert!(b.feet.y < 0.1); }
    /// two hollow boxes that only just overlap: the field pinches between them, but the way is open
    #[test] fn no_wall_of_air() { for over in [0.02f32, 0.1, 0.3] { let bx = move |p: Vec3, z0: f32, z1: f32| { let q = (p - vec3(0.0, 1.3, (z0 + z1) * 0.5)).abs() - vec3(0.9, 1.3, (z1 - z0) * 0.5); q.max(Vec3::ZERO).length() + q.max_element().min(0.0) }; let sd = move |p: Vec3| -(bx(p, -3.0, 2.0).min(bx(p, -30.0, -3.0 + over))); let (b, _) = walk(&sd, 5.0); println!("overlap {over}: {:.2}", b.feet.z); assert!(b.feet.z < -8.0); } }
    #[test] fn jumps() { let sd = |p: Vec3| p.y.min(4.0 - p.y).min((p.z + 2.0).max(p.y - 0.95)); let mut b = Body::new(Vec3::ZERO, 0.0); let mut top = 0.0f32; for i in 0..240 { let lo = crate::ground::corner(b.need().mid()); let v = (0..32768).map(|i| sd(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect(); if i % 50 == 40 { b.leap = 0.14; } b.step(&Turned { f: &Feel { lo, step: 0.125, v }, q: b.turn }, vec3(0.0, 0.0, -3.0), STAND, 1.0 / 60.0); top = top.max(b.feet.y); } println!("jumped onto a ledge of 0.95: {:?}, highest {top:.2}", b.feet); assert!(b.feet.z < -4.0 && b.feet.y > 0.9); }
    /// the spots of the place come while the checkpoints are read: the list, a choice in it, and ] still mean what they say
    /// from the list of named places only creative mode goes anywhere; the first row always names the spot
    #[test] fn only_creative_goes_to_a_named_place() { let p = Point { mode: Default::default(), word: String::new(), auto: false, id: "caves".into(), seed: 9, stand: Stand::eye(Vec3::X, 0.0, 0.0), torch: true, when: 5, safe: false, name: "Broken fall".into(), gone: false }; let mut l = Lists { world: ("caves".into(), 7), ..Default::default() };
        for free in [false, true] { l.named = Some((vec![p.clone()], free)); assert_eq!(l.rows(9).0.len(), 2); assert!(l.rows(9).0[1].contains("Broken fall") && l.rows(9).0[1].contains("seed 9")); assert!(matches!(l.chosen(0), Choice::Name)); assert!(if free { matches!(l.chosen(1), Choice::Named(_)) && matches!(l.chosen(2), Choice::None) } else { matches!(l.chosen(1), Choice::Barred) }); } }
    #[test] fn lists_agree() { let spot = |n: &str| -> Spot { (n.into(), Vec3::ZERO, 0.0, 0.0) }; let p = Point { mode:Default::default(), word:String::new(), auto: false, id: "sewers".into(), seed: 9, stand: Stand::eye(Vec3::X, 0.0, 0.0), torch: true, when: 5, safe: true, name: String::new(), gone: false }; let mut l = Lists { kept: Some(vec![p.clone()]), ..Default::default() }; assert!(l.next(1).is_none()); l.tour = ["a", "b", "c"].map(spot).to_vec(); let (rows, now, over) = l.rows(5); assert!(rows.len() == 1 && rows[0].contains("The Underworks") && now.is_none() && over.is_some()); assert!(matches!(l.chosen(0), Choice::Kept(q) if q == p) && matches!(l.chosen(1), Choice::None));
        assert_eq!((l.next(1), l.next(-1)), (Some(0), Some(2)), "never a checkpoint"); l.at = Some(1); l.kept = None; assert_eq!(l.rows(5), (vec!["a".into(), "b".into(), "c".into()], Some(1), None)); assert!(matches!(l.chosen(2), Choice::Tour(2)) && matches!(l.chosen(3), Choice::None)); assert_eq!(l.next(1), Some(2));
        /* a find that he waits for comes; but not if he looks at the tour, or has gone elsewhere since */ let mut q = Quest::new(vec![]); q.eager = true; l.quest = Some(q); l.hunting = true; assert!(!l.come()); l.quest.as_mut().unwrap().found.push(spot("d")); assert!(l.come() && matches!(l.chosen(0), Choice::Find(0))); l.hunting = false; assert!(!l.come()); l.hunting = true; l.calm(); assert!(!l.come()); }
    #[test] fn stays_up() { let (b, least) = walk(&|p: Vec3| p.y.min(2.6 - p.y).min(p.z + 4.0), 6.0); println!("wall: {:.2} lowest {least:.2}", b.feet.z); assert!(least > 1.5); let (b, _) = walk(&|p: Vec3| p.y.min(2.6 - p.y).min(((p.z + 4.0).abs() - 0.5).max(p.y - 0.35)), 6.0); println!("step: {:.2} at {:.2}", b.feet.z, b.feet.y); assert!(b.feet.z < -5.5); }
}
/// on the way into another world: which, where in it, where else if one cannot be there, and how many pictures of its name have been shown. One thing, so that whoever changes his mind changes all of it
struct Journey { rebuild:bool, id: String, seed: u32, goal: Goal, then: Vec<Goal>, shown: u32 }
struct App { seen:bool, /// what he chose on the title before he had read what is to be read first
    after:Option<Pick>, shown:Option<Instant>, direct:bool, ctrl:bool, ime:bool, mode: crate::mode::Mode, /// what the body has gathered here (stay.rs). Only `put` and `change` make a new one
    stay: Stay, /// the places he has named
    named: crate::saves::Saves, saves: crate::saves::Saves, /// some of the old checkpoints could not be read, and he has not been told yet
    lost: bool, lists: Lists, menu: Option<Menu>, books: Option<crate::books::Reading>, going: Option<Journey>,
    /// the way gone while the notes are on: since when; `Step`. What writes it down (way.rs); was a switch pulled since the last step?
    way: (Option<Instant>, Option<Recorder>), pulled: f32, /// the spots of this place, found by a thread of their own
    seek: Option<std::sync::mpsc::Receiver<Vec<Spot>>>, ears: sound::Hearing, prints: crate::prints::Prints, id: String, seed: u32, initial: crate::picture::Picture, win: Option<Arc<Window>>, surf: Option<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>, inst: wgpu::Instance, g: Option<Arc<Gpu>>, e: Option<Engine>, b: Body, keys: HashSet<K>, held: bool, torch: bool, last: Instant, fps: f32, tick: f32, scale: f32, log: Vec<String>, awake: bool, /// when a hand last touched anything
    hand: Instant, /// notes on the screen for recordings (F3): on or off, the words, when they were last written
    notes: bool, noted: (String, f32), script: Option<(Instant, Vec<(f32, K)>)> }
/// words, eye, yaw, pitch
type Spot = (String, Vec3, f32, f32);
/// Everything that can be listed and gone to. What stands in the list (`rows`), what a choice in it means (`chosen`), and where [ and ] lead (the finds while `hunting`, else the tour: never the checkpoints) are all told from here, so they cannot speak of different things. `at`: the spot of the tour he jumped to last. `kept`: the checkpoints, while they lie over the others
#[derive(Default)] struct Lists { /// the kind of place and its seed, where he is
    world: (String, u32), tour: Vec<Spot>, at: Option<usize>, hunting: bool, quest: Option<Quest>, hunt: Option<Hunt>, kept: Option<Vec<Point>>, /// the places he has named, while they lie over the others; from here only creative mode goes there
    named: Option<(Vec<Point>, bool)> }
enum Choice { None, /// name the spot where he stands; go to one that has a name; that is not for a walker
    Name, Named(Point), Barred, Kept(Point), Find(usize), Tour(usize) }
impl Lists {
    /// the rows, which of them is where he is, and what is said over them, if not the usual words
    fn rows(&self, now: u64) -> (Vec<String>, Option<usize>, Option<String>) {
        if let Some((v, free)) = &self.named { let title = |p: &Point| crate::menu::PLACES.iter().find(|q| q.0 == p.id).map_or(p.id.clone(), |q| q.1.to_string()); let here = self.world.clone(); return (std::iter::once("+ Name the spot where you stand".to_string()).chain(v.iter().map(|p| if (p.id.clone(), p.seed) == here { p.name.clone() } else { format!("{}   {}, seed {}", p.name, title(p), p.seed) })).collect(), None, Some(match (v.is_empty(), *free) { (true, _) => "Places you have named. None yet.", (_, true) => "Places you have named. Choose where to go. Delete forgets one.", (_, false) => "Places you have named. Only creative mode (V) goes there. Delete forgets one." }.into())); }
        if let Some(v) = &self.kept { let name = |p: &Point| crate::menu::PLACES.iter().find(|q| q.0 == p.id).map_or(p.id.clone(), |q| q.1.into()); return (v.iter().map(|p| p.said(now, &name(p))).collect(), None, Some(if v.is_empty() { "No checkpoints yet. F5 sets one.".into() } else { "Checkpoints, the newest first. Choose where to go on.".into() })); }
        if !self.hunting { return (self.tour.iter().map(|q| q.0.clone()).collect(), self.at, None); }
        if let Some(q) = &self.quest { return (q.rows(), None, Some(match &q.open { None => "The finder. Choose a group.".into(), Some(o) => format!("{o}. Choose one; then ] shows the next example, [ goes back.") })); }
        let Some(h) = &self.hunt else { return (vec![], None, Some("The finder knows only the caves so far. T: spots in this place.".into())) }; (h.kinds().into_iter().map(|(k, n, s)| format!("{k}   {n} found, {s} seen")).collect(), None, Some(format!("Choose a kind; then ] shows one new example after another, [ goes back. {} places measured{}", h.places, if h.over { ", no more to come." } else { ", still searching as needed." })))
    }
    fn chosen(&self, i: usize) -> Choice { if let Some((v, free)) = &self.named { if i == 0 { Choice::Name } else if !free { Choice::Barred } else { v.get(i - 1).cloned().map_or(Choice::None, Choice::Named) } } else if let Some(v) = &self.kept { v.get(i).cloned().map_or(Choice::None, Choice::Kept) } else if self.hunting { Choice::Find(i) } else if i < self.tour.len() { Choice::Tour(i) } else { Choice::None } }
    /// the next spot of the tour, or the one before
    fn next(&self, d: i32) -> Option<usize> { let n = self.tour.len() as i32; (n > 0).then(|| match self.at { Some(k) => (k as i32 + d).rem_euclid(n), None => if d > 0 { 0 } else { n - 1 } } as usize) }
    /// he went elsewhere: a find still being looked for does not throw him there any more when it comes
    fn calm(&mut self) { if let Some(q) = &mut self.quest { q.eager = false; } if let Some(h) = &mut self.hunt { h.eager = false; } }
    /// has the find come that he waits for (or is it certain that none will)?
    fn come(&self) -> bool { self.hunting && (self.quest.as_ref().is_some_and(|q| q.eager && (q.over || q.found.len() > q.at.map_or(0, |k| k + 1))) || self.quest.is_none() && self.hunt.as_ref().is_some_and(|h| h.eager && (h.over || h.left() > 0))) }
}
/// the finder where the place itself knows what it can hold: groups of goals, one of them open, one goal chosen, its examples as they come
struct Quest { goals: Vec<(String, String)>, open: Option<String>, name: String, found: Vec<Spot>, at: Option<usize>, eager: bool, over: bool, rx: Option<std::sync::mpsc::Receiver<Option<Spot>>>, go: Arc<std::sync::atomic::AtomicBool> }
impl Quest {
    fn new(goals: Vec<(String, String)>) -> Quest { Quest { goals, open: None, name: String::new(), found: vec![], at: None, eager: false, over: false, rx: None, go: Default::default() } }
    fn groups(&self) -> Vec<String> { let mut v: Vec<String> = vec![]; for g in &self.goals { if !v.contains(&g.0) { v.push(g.0.clone()); } } v }
    fn rows(&self) -> Vec<String> { match &self.open { None => self.groups().into_iter().map(|g| { let n = self.goals.iter().filter(|q| q.0 == g).count(); format!("{g}   {n}") }).collect(), Some(o) => std::iter::once("< all groups".to_string()).chain(self.goals.iter().filter(|g| &g.0 == o).map(|g| g.1.clone())).collect() } }
    /// a thread of its own looks for the goal, two examples ahead
    fn seek(&mut self, id: &str, seed: u32, k: usize) { use std::sync::atomic::*; self.go.store(false, Ordering::Relaxed); let go = Arc::new(AtomicBool::new(true)); self.go = go.clone(); let (tx, rx) = std::sync::mpsc::sync_channel(2); self.rx = Some(rx); self.name = self.goals[k].1.clone(); self.found.clear(); self.at = None; self.over = false; self.eager = true; let id = id.to_string(); std::thread::spawn(move || { scenes::GENTLE.store(true, Ordering::Relaxed); let Some(mut s) = scenes::get(&id).and_then(|s| s.seeker(seed, k)) else { return }; loop { let q = s(&|| go.load(Ordering::Relaxed)); let end = q.is_none(); if !go.load(Ordering::Relaxed) || tx.send(q).is_err() || end { return; } } }); }
}
impl Drop for Quest { fn drop(&mut self) { self.go.store(false, std::sync::atomic::Ordering::Relaxed); } }
/// the finder at work: a thread measures the cave place after place, as long as there is too little left that he has not seen
struct Hunt { rx: std::sync::mpsc::Receiver<Option<Vec<(String, String, Vec3, f32, f32)>>>, more: Arc<std::sync::atomic::AtomicBool>, places: usize, over: bool, /// kind, words, eye, yaw, pitch, place, seen
    all: Vec<(String, String, Vec3, f32, f32, usize, bool)>, kind: String, trail: Vec<usize>, at: usize, eager: bool }
impl Hunt {
    fn new(id: String, seed: u32) -> Hunt { use std::sync::atomic::*; let (tx, rx) = std::sync::mpsc::sync_channel(1); let more = Arc::new(AtomicBool::new(true)); let m = more.clone(); std::thread::spawn(move || { let Some(s) = scenes::get(&id) else { return }; scenes::GENTLE.store(true, Ordering::Relaxed); let mut i = 0; loop { if Arc::strong_count(&m) < 2 { return; } if !m.load(Ordering::Relaxed) { std::thread::sleep(std::time::Duration::from_millis(150)); continue; } let v = s.finds_at(seed, i); let end = v.is_none(); if tx.send(v).is_err() || end { return; } i += 1; } }); Hunt { rx, more, places: 0, over: false, all: vec![], kind: String::new(), trail: vec![], at: 0, eager: false } }
    fn kinds(&self) -> Vec<(String, usize, usize)> { let mut m: std::collections::BTreeMap<&str, (usize, usize)> = Default::default(); for q in &self.all { let e = m.entry(&q.0).or_default(); e.0 += 1; e.1 += q.6 as usize; } m.into_iter().map(|(k, v)| (k.into(), v.0, v.1)).collect() }
    /// one that he has not seen, from the place he has seen least of: so neighbours that grew side by side do not follow each other
    fn fresh(&self) -> Option<usize> { let mut seen = vec![0; self.places + 1]; for q in self.all.iter().filter(|q| q.0 == self.kind && q.6) { seen[q.5] += 1; } (0..self.all.len()).filter(|i| self.all[*i].0 == self.kind && !self.all[*i].6).min_by_key(|i| (seen[self.all[*i].5], *i)) }
    fn left(&self) -> usize { self.all.iter().filter(|q| q.0 == self.kind && !q.6).count() }
    /// forward or back; None: nothing new yet
    fn step(&mut self, d: i32) -> Option<usize> { if d < 0 { if self.at == 0 || self.trail.is_empty() { return None; } self.at -= 1; return Some(self.trail[self.at]); } if self.at + 1 < self.trail.len() { self.at += 1; return Some(self.trail[self.at]); } let i = self.fresh()?; self.all[i].6 = true; self.trail.push(i); self.at = self.trail.len() - 1; Some(i) }
}
impl App {
    /// a key goes down
    fn key(&mut self, el: &ActiveEventLoop, c: K) { /* while the menu is open its keys are its own: none of them moves the body, then or afterwards */ if self.menu.as_ref().unwrap().is_open() {
            let p=self.menu.as_mut().unwrap().input(c,"",false); self.pick(el,p); return;
        } else { self.keys.insert(c); }
            if self.reads() { let b = self.books.as_mut().unwrap(); let took = b.key(c); let shut = !b.hand.reading(); if shut && !self.held { self.hold(true); } if took { return; } } if c == K::KeyE && self.e.is_some() { let (id, seed) = (self.id.clone(), self.seed); if self.books.as_mut().is_some_and(|b| b.take(&id, seed)) { self.hold(false); return; } if let Some(e) = &mut self.e { let eye = self.b.turn * self.b.feet + self.b.turn * Vec3::Y * self.b.high; if let Some((p, on)) = e.field.as_ref().and_then(|f|e.mechanisms.use_handle(&f.plan,eye,self.b.look()*Vec3::NEG_Z)).map(|at|(at,false)).or_else(||e.scene.pull(seed,eye)) { self.pulled = 1.0; self.ears.lever(p, eye, on); if on { e.relight(); } return; } } }
            match c { K::Escape | K::Tab => { self.hold(false); self.menu.as_mut().unwrap().open(); } K::F3 => { self.notes = !self.notes; self.noted.1 = 0.0; self.way = (None, None); } K::KeyG => self.find(), K::KeyT => self.tour(), K::BracketLeft | K::BracketRight if self.lists.hunting => self.stride(if c == K::BracketRight { 1 } else { -1 }), K::BracketLeft | K::BracketRight => if let Some(i) = self.lists.next(if c == K::BracketRight { 1 } else { -1 }) { self.hop(i) }, K::Space => self.b.leap = 0.14, K::KeyF => self.torch = !self.torch, K::KeyV => self.change(), K::F5 => self.save(None), K::F6 => { self.places(); self.asks(); } K::F7 => self.places(), K::F9 => self.checkpoints(), K::KeyM => { self.ears.mute(); self.said() } K::Minus => { self.ears.louder(-1.0); self.said() } K::Equal => { self.ears.louder(1.0); self.said() } K::F11 => {
                let p=&mut self.menu.as_mut().unwrap().deck.picture; p.full=!p.full; self.tune(); self.keep();
            }
            K::Digit1 | K::Digit2 | K::Digit3 | K::Digit4 | K::Digit5 | K::Digit6 | K::Digit7 | K::Digit8 | K::Digit9 => { let n = c as usize - K::Digit1 as usize; let ids: Vec<_> = scenes::all().iter().map(|s| s.id()).collect(); if let Some(i) = ids.get(n) { self.go(i); } } K::Digit0 | K::PageDown | K::PageUp => { let ids: Vec<_> = scenes::all().iter().map(|s| s.id()).filter(|i| !scenes::BENCHES.contains(i)).collect(); let at = ids.iter().position(|i| *i == self.id).unwrap_or(0); let n = match c { K::Digit0 => 9.min(ids.len() - 1), K::PageUp => (at + ids.len() - 1) % ids.len(), _ => (at + 1) % ids.len() }; let i = ids[n]; self.go(i); } _ => {} }
    }
    /// for checking the game without hands: LOSSY_KEYS="8:F3 10:G 12:Enter" presses keys so many seconds after the start
    fn hands(&mut self, el: &ActiveEventLoop) { let Some((t, v)) = &mut self.script else { return }; /* its clock begins when the veil lifts */ let dark = self.menu.as_ref().is_some_and(|m| m.veiled()); if dark { *t = Instant::now(); } if v.first().is_some_and(|k| t.elapsed().as_secs_f32() > k.0) { let k = v.remove(0).1; self.hand = Instant::now(); match k { K::KeyW | K::ShiftLeft => { self.keys.insert(k); } K::KeyS => { self.keys.remove(&K::KeyW); } /* turns right round */ K::KeyB => self.b.yaw += std::f32::consts::PI, _ => self.key(el, k) } }
        /* a walk without a walker, to see how the making keeps up: whoever comes no further turns a little; every second the count of pictures and the longest wait */
        thread_local! { static AT: std::cell::RefCell<(Vec3, Option<Instant>, Instant, f32, u32)> = std::cell::RefCell::new((Vec3::ZERO, None, Instant::now(), 0.0, 0)); } let feet = self.b.turn * self.b.feet; let walks = self.keys.contains(&K::KeyW); let turn = AT.with(|a| { let mut a = a.borrow_mut(); let now = Instant::now(); let dt = (now - a.2).as_secs_f32(); a.2 = now; a.3 = a.3.max(dt); a.4 += 1; let since = a.1.get_or_insert(now).elapsed().as_secs_f32(); if since < 1.0 { return false; } let gone = a.0.distance(feet); if let Some(e) = &self.e { let line = format!("{}made {:?} new and again, ms {:.0?}; lack {:?} {:.0} pictures, longest {:.0} ms, walked {gone:.1} m to {:.1},{:.1},{:.1}; {} pieces waiting, scale {:.2}, near {:.1}, reach {:.2}; ms plan, bodies, shares, wait for the screen {:.0} {:.0} {:.0} {:.0}; {}", if dark { "behind the veil: " } else { "" }, e.tally.0, e.tally.1, e.lack, a.4 as f32 / since, a.3 * 1000.0, feet.x, feet.y, feet.z, e.waiting, e.scale, e.near, e.q.reach, e.spent[0], e.spent[1], e.spent[2], e.spent[3], if std::env::var("TIMED").is_ok() { crate::engine::longest() } else { String::new() }); aside(move || println!("{line}")); } if let Some(e) = &mut self.e { e.spent = [0.0; 4]; e.tally = Default::default(); } *a = (feet, Some(now), now, 0.0, 0); walks && gone < 0.35 }); if turn { self.b.yaw += 0.9; } }
    /// a book is in his hands: keys, wheel and clicks are for it
    fn reads(&self) -> bool { self.books.as_ref().is_some_and(|b| b.hand.up()) }
    fn go(&mut self, id: &str) { self.travel(id, self.seed, Goal::start(), vec![]); }
    /// into another world, or into this one anew. Nothing here changes before `enter`
    fn travel(&mut self, id: &str, seed: u32, goal: Goal, then: Vec<Goal>) { if let Some(m) = &mut self.menu { m.go(id, self.e.is_none() || id != self.id || seed != self.seed); m.deck.seed=seed; } self.going = Some(Journey { rebuild:false, id: id.into(), seed, goal, then, shown: 0 }); }
    /// a menu is open, or he looks at another window: the world goes on, the body and its breath wait. Without hands (LOSSY_KEYS, ROUTE) the window never has the focus
    fn paused(&self) -> bool { self.menu.as_ref().is_some_and(|m| m.is_open()) || !self.awake && self.script.is_none() && route().is_none() }
    fn title(&mut self) {
        self.hold(false); self.going=None; self.e=None; self.seek=None; self.lists=Lists::default(); self.ears.here(false);
        self.way=(None,None); self.notes=false; self.stay=Stay::default();
        let m=self.menu.as_mut().unwrap(); m.faint=0.0; m.there(); m.root(crate::menu::title::Screen::Title);
        m.deck.worlds=self.saves.worlds(); m.deck.bodies=true; self.win.as_ref().unwrap().set_title("Lossy 2: Memories");
    }
    /// Count from the first presented frame. A press belongs to this page alone.
    fn reading_caving(&mut self,pressed:bool)->bool {
        let Some(m)=self.menu.as_mut() else { return false };
        let Some(page)=m.deck.caving else { return false };
        let seconds=self.shown.map_or(0.0,|t|t.elapsed().as_secs_f32());
        if page.done(seconds,pressed) {
            self.shown=None; m.deck.caving=None; m.dirty();
            if page==Caving::First { self.seen=true; self.keep(); }
        }
        true
    }
    /// having read it, on to where he wanted to go
    fn go_on(&mut self, el: &ActiveEventLoop) { if self.menu.as_ref().is_some_and(|m| m.deck.caving.is_none()) { if let Some(p)=self.after.take() { self.pick(el,p); } } }
    fn keep(&self) {
        if !self.direct { let (v,m)=self.ears.setting(); self.menu.as_ref().unwrap().deck.picture.save(v,m,self.seen); }
    }
    fn tune(&mut self) {
        let p=self.menu.as_ref().unwrap().deck.picture;
        let w=self.win.as_ref().unwrap();
        if w.fullscreen().is_some()!=p.full { w.set_fullscreen(p.full.then_some(Fullscreen::Borderless(None))); }
        let (s,c)=self.surf.as_mut().unwrap();
        let mode=if p.wait { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        if mode!=c.present_mode { c.present_mode=mode; s.configure(&self.g.as_ref().unwrap().dev,c); }
        if let Some(e)=&mut self.e {
            let hz=w.current_monitor().and_then(|m|m.refresh_rate_millihertz()).filter(|v|*v>0).unwrap_or(60000) as f32/1000.0;
            e.tune(p,hz);
        }
    }
    fn pick(&mut self, el: &ActiveEventLoop, p: Pick) {
        if !self.seen && matches!(p,Pick::Begin|Pick::Resume(_)) { let m=self.menu.as_mut().unwrap(); m.deck.caving=Some(Caving::First); m.dirty(); self.after=Some(p); return; }
        match p {
        Pick::Title=>self.title(),
        Pick::Resume(k)=>{ let p=self.menu.as_ref().unwrap().deck.worlds[k].clone(); self.hold(true); self.restore(p); }
        Pick::Begin=>{
            let d=&mut self.menu.as_mut().unwrap().deck;
            let (id,n)=(crate::menu::PLACES[d.place].0,d.chosen());
            self.mode=d.mode; d.word=d.name(); self.torch=true; self.hold(true); self.travel(id,n,Goal::start(),vec![]);
        }
        Pick::Tune=>self.tune(),
        Pick::Apply=>{
            self.keep();
            let q=self.menu.as_ref().unwrap().deck.picture.q;
            if self.e.as_ref().is_some_and(|e| (e.q.pool,e.q.slots,e.q.shadow)!=(q.pool,q.slots,q.shadow)) {
                let id=self.id.clone(); self.travel(&id,self.seed,Goal::at(Stand::of(&self.b),"Picture changed"),vec![]);
                self.going.as_mut().unwrap().rebuild=true;
            }
        }
        Pick::Place(i) => { let id = crate::menu::PLACES[i].0; self.hold(true); if id == self.id { self.menu.as_mut().unwrap().shut(); } else { self.go(id); } } Pick::Louder(d) => { if d<0.0 && self.ears.level()<=0.031 { if self.ears.level()>0.0 { self.ears.mute(); } }
            else { self.ears.louder(d); }
            self.said(); } Pick::Checkpoints => self.checkpoints(), Pick::Spots => self.tour(), Pick::Places => self.places(), Pick::Named => self.name(), Pick::Forget(i) => self.forgets(i), Pick::Spot(i) if matches!(self.lists.chosen(i), Choice::Name) => self.asks(), Pick::Spot(i) => { self.hold(true); match self.lists.chosen(i) { Choice::Name => {} Choice::Barred => { let m = self.menu.as_mut().unwrap(); m.shut(); m.say("Only creative mode goes to a named place (V)"); } Choice::Named(p) => self.visit(p), Choice::Kept(p) => self.restore(p), Choice::Find(i) => self.chase(i), Choice::Tour(i) => self.hop(i), Choice::None => {} } } Pick::Credits => self.menu.as_mut().unwrap().credits(), Pick::Quit => el.exit(), Pick::Close => { self.menu.as_mut().unwrap().shut(); self.hold(true); } Pick::None => {} } }
    /// survival or creative, from one moment to the next. The body stays where it is; a walker has to land first, and if there is only rock the last open place of the flight takes him, else a safe checkpoint
    fn change(&mut self) { self.mode = self.mode.other(); self.stay = if self.mode.free() { Stay::default() } else { self.b.vel = Vec3::ZERO; let mut then = self.saves.ways(&self.id, self.seed, None); then.extend(self.stay.flight.open.map(|s| Goal::at(s, "Back where there was room"))); Stay::landing(then) }; self.log.push(format!("{:?}\n", self.mode)); let w = self.mode.word(); if let Some(m) = &mut self.menu { m.say(w); } }
    /// a checkpoint here: one's own, just as one stands, or one the game sets by itself, where it has found that one can (`safe`)
    fn save(&mut self, auto: Option<Stand>) { let (own, auto) = (auto.unwrap_or(Stand::of(&self.b)), auto.is_some()); let Some(e) = self.e.as_ref().filter(|_| !self.menu.as_ref().is_some_and(|m| m.veiled())) else { return }; if e.field.as_ref().is_some_and(|f| f.plan.in_swell(own.feet)) {
            if !auto { self.menu.as_mut().unwrap().say("The swell reaches here. Choose higher ground."); }
            return;
        }
        let safe = auto || worth(&self.b, e.ground.sure_of(&self.b.need()), &|p| pool(e, &self.b, p)); let p = Point { mode:self.mode, word:self.menu.as_ref().unwrap().deck.word.clone(), auto, id: self.id.clone(), seed: self.seed, stand: own, torch: self.torch, when: crate::saves::now(), safe, name: String::new(), gone: false }; self.log.push(format!("checkpoint {:.1}, {}{}\n", p.stand.feet, if auto { "by itself" } else { "asked for" }, if safe { "" } else { ", no place to wake at" })); self.stay.due.set(p.stand.feet); self.saves.add(p); }
    /// it is said to be set when it lies on the disk, and not before
    fn written(&mut self) { while let Some(w) = self.named.heard() { match w { crate::saves::Word::Written(_, Err(x)) => { self.log.push(format!("the named places could not be written: {x}\n")); self.menu.as_mut().unwrap().say("Named places cannot be written: they last until you quit"); } crate::saves::Word::Read(n) if n > 0 => self.log.push(format!("{n} lines of the file of named places cannot be read; it is kept as .old1.txt or the next free number\n")), _ => {} } } while let Some(w) = self.saves.heard() { let m = self.menu.as_mut().unwrap();
            if self.e.is_none() && m.is_open() {
                let had=m.deck.worlds.is_empty(); m.deck.worlds=self.saves.worlds();
                if had && !m.deck.worlds.is_empty() && m.deck.page==crate::menu::title::Screen::Title && m.deck.at>0 { m.deck.at+=1; }
                m.dirty();
            }
             match w { Word::Read(0) => {} Word::Read(n) => { self.log.push(format!("{n} lines of the checkpoint file cannot be read; it is kept as .old1.txt or the next free number\n")); self.lost = true; } Word::Written(own, Ok(())) => if own { m.say("Checkpoint set. F9: all of them") }, Word::Written(_, Err(x)) => { self.log.push(format!("the checkpoints could not be written: {x}\n")); m.say("Checkpoints cannot be written: they last until you quit"); } } } if self.lost && self.menu.as_ref().is_some_and(|m| !m.veiled()) { self.lost = false; self.menu.as_mut().unwrap().say("Some old checkpoints cannot be read. Their file is kept"); } }
    fn checkpoints(&mut self) { if self.saves.waits() { let m = self.menu.as_mut().unwrap(); m.shut(); m.say("Another copy of the game still has the checkpoints"); self.hold(true); return; } let (v, h) = (self.saves.all(), self.lists.hunting); self.show(Some(v), h); }
    /// a checkpoint chosen by hand: anywhere, if there is room for a body; else the newest safe one takes its place
    fn restore(&mut self, p: Point) { if scenes::get(&p.id).is_none() {
            self.hold(false); let m=self.menu.as_mut().unwrap();
            if self.e.is_some() { m.open(); }
            m.deck.notice="This version does not have that place".into(); m.dirty(); return;
        } self.mode=p.mode; self.menu.as_mut().unwrap().deck.word=p.word.clone();
        let (g, then) = (p.goal(Care::Fits), self.saves.ways(&p.id, p.seed, Some(&p))); if p.id != self.id || p.seed != self.seed || self.e.is_none() || self.going.is_some() { self.travel(&p.id, p.seed, g, then); } else { self.place(g, then); } }
    /// the list of the places he has named
    fn places(&mut self) { if self.e.is_none() { return; } if self.named.waits() { let m = self.menu.as_mut().unwrap(); m.shut(); m.say("Another copy of the game still has the named places"); self.hold(true); return; } self.show(None, false); self.lists.world = (self.id.clone(), self.seed); self.lists.named = Some((self.named.places(&self.id, self.seed), self.mode.free())); self.relist(true); }
    /// what is this spot to be called?
    fn asks(&mut self) { if self.lists.named.is_some() && !self.menu.as_ref().unwrap().veiled() { let m = self.menu.as_mut().unwrap(); m.naming = Some(String::new()); m.dirty(); } }
    /// the name is there: the spot where he stands, or flies, and how he looks. The body waits while the list is open
    fn name(&mut self) { let Some(n) = self.menu.as_mut().unwrap().naming.take() else { return }; let n = n.trim().to_string(); let p = Point { mode: self.mode, word: self.menu.as_ref().unwrap().deck.word.clone(), auto: false, id: self.id.clone(), seed: self.seed, stand: Stand::of(&self.b), torch: self.torch, when: crate::saves::now(), safe: false, name: n.clone(), gone: false }; self.log.push(format!("named {n:?} at {:.1}\n", p.stand.feet)); self.named.add(p); self.places(); }
    fn forgets(&mut self, i: usize) { let Some(mut p) = self.lists.named.as_ref().and_then(|v| v.0.get(i.wrapping_sub(1)).cloned()) else { return }; p.gone = true; p.when = crate::saves::now().max(p.when + 1); self.named.add(p); self.places(); }
    /// to a named place, in whatever world it lies: only one who can fly gets there, and stays so
    fn visit(&mut self, p: Point) { if !self.mode.free() || scenes::get(&p.id).is_none() { return; } let g = Goal { name: p.name.clone(), ..p.goal(Care::Fits) }; let then = self.saves.ways(&p.id, p.seed, None); self.menu.as_mut().unwrap().deck.word = p.word.clone(); if p.id != self.id || p.seed != self.seed || self.going.is_some() { self.travel(&p.id, p.seed, g, then); } else { self.place(g, then); } }
    /// jumps to a spot of this place
    fn hop(&mut self, i: usize) { let Some((n, p, y, t)) = self.lists.tour.get(i).cloned() else { return }; self.lists.at = Some(i); self.place(Goal::at(Stand::eye(p, y, t), &n), vec![]); }
    fn start(&self) -> Stand { let (p, y) = scenes::get(&self.id).map_or((Vec3::ZERO, 0.0), |s| s.spawn(self.seed)); Stand::eye(p, y, 0.0) }
    /// The one way in which a body gets anywhere at once. It is a new body with a new stay: breath, fall, flight, way back and whatever was about to happen belong to the old. `then`: where to if one cannot be there, the best last
    fn put(&mut self, g: Goal, then: Vec<Goal>) { let s = g.stand.unwrap_or_else(|| self.start()); if let Some(e) = &mut self.e { e.forget(); } self.b = s.body(); self.torch = g.torch.unwrap_or(self.torch); self.stay = if self.mode.free() { Stay::default() } else { Stay::coming(&s, g.care, g.stand.is_none(), then) }; self.lists.calm(); }
    /// the same within this world, behind the veil
    fn place(&mut self, g: Goal, then: Vec<Goal>) { self.log.push(format!("jumped to {}\n", g.name)); let n = g.name.clone(); self.put(g, then); if let Some(m) = &mut self.menu { m.leap(&n); } }
    /// opens the list: the checkpoints, the finds or the tour
    fn show(&mut self, kept: Option<Vec<Point>>, hunting: bool) { self.lists.kept = kept; self.lists.named = None; self.lists.hunting = hunting; self.relist(true); self.hold(false); self.menu.as_mut().unwrap().open_spots(); }
    /// what there is goes on to the glass. fresh: it is another list than before, and not the same one grown (the checkpoints do not grow while one reads them)
    fn relist(&mut self, fresh: bool) { if !fresh && (self.lists.kept.is_some() || self.lists.named.is_some()) { return; } self.menu.as_mut().unwrap().own = self.lists.named.is_some(); let (v, now, over) = self.lists.rows(crate::saves::now()); self.menu.as_mut().unwrap().list(v, now, over, fresh); }
    fn tour(&mut self) { self.show(None, false); }
    /// the finder: a list of the kinds of things that an analysis of the finished cave has found; choose one, and [ and ] go through example after example
    fn find(&mut self) { let goals = scenes::get(&self.id).map(|s| s.goals()).unwrap_or_default(); if !goals.is_empty() { self.lists.quest.get_or_insert_with(|| Quest::new(goals)).open = None; } else if self.id == "caverns" && self.lists.hunt.is_none() { self.lists.hunt = Some(Hunt::new(self.id.clone(), self.seed)); } self.show(None, true); }
    /// chosen in the list
    fn chase(&mut self, i: usize) { if let Some(q) = &mut self.lists.quest { match q.open.clone() { None => { q.open = q.groups().get(i).cloned(); } Some(_) if i == 0 => q.open = None, Some(o) => { let Some(k) = q.goals.iter().enumerate().filter(|g| g.1.0 == o).nth(i - 1).map(|g| g.0) else { return }; q.seek(&self.id, self.seed, k); let n = q.name.clone(); self.menu.as_mut().unwrap().shut(); self.menu.as_mut().unwrap().say(&format!("Searching: {n}")); return; } } self.show(None, true); return; } let Some(h) = &mut self.lists.hunt else { return }; let Some(k) = h.kinds().get(i).map(|q| q.0.clone()) else { return }; if k != h.kind { h.kind = k; h.trail.clear(); h.at = 0; } self.stride(1); }
    fn stride(&mut self, d: i32) { if let Some(q) = &mut self.lists.quest { if q.rx.is_none() { return; } let to = match q.at { None => 0, Some(k) => k as i32 + d }; if to < 0 { self.menu.as_mut().unwrap().say("This was the first one"); return; } if let Some(f) = q.found.get(to as usize).cloned() { q.at = Some(to as usize); q.eager = false; self.place(Goal::at(Stand::eye(f.1, f.2, f.3), &format!("{}. {}", to + 1, f.0)), vec![]); } else { q.eager = !q.over; let (n, over) = (q.name.clone(), q.over); self.menu.as_mut().unwrap().say(&if over { format!("No more found: {n}") } else { format!("Searching: {n}") }); } return; } let Some(h) = &mut self.lists.hunt else { return }; match h.step(d) { Some(i) => { h.eager = false; let q = h.all[i].clone(); let n = h.at + 1; self.place(Goal::at(Stand::eye(q.2, q.3, q.4), &format!("{n}. {}", q.1)), vec![]); } None => { let end = d < 0 || h.over; h.eager = !end; self.menu.as_mut().unwrap().say(if d < 0 { "This was the first one" } else if end { "No more of these" } else { "Searching for a new one ..." }); } } }
    /// what a recording should tell: enough to stand at the same place again
    fn words(&self, cam: &Cam) -> String {
        let e = self.e.as_ref().unwrap(); let p = cam.eye; let exe = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_default(); let mut o = format!("{exe}  built from {}   {}  seed {}   {:.1} s   {}\n", env!("BUILT_FROM"), e.scene.id(), self.seed, e.exact, self.menu.as_ref().unwrap().here().map(|t| format!("jumped to: {t}")).unwrap_or("not jumped".into()));
        o += &format!("--pos {:.2},{:.2},{:.2} --yaw {:.3} --pitch {:.3} --fov {:.0}   torch {}   {}{}{}\n", p.x, p.y, p.z, cam.yaw.rem_euclid(std::f32::consts::TAU), cam.pitch, cam.fov, if self.torch { "on" } else { "off" }, if self.mode.free() { "flying (creative)" } else if self.b.swim { "swimming" } else if self.b.climb { "climbing" } else if self.b.high < 0.75 { "crawling" } else if self.b.high < 1.35 { "stooping" } else { "standing" }, if self.b.air > 0.25 { ", in the air" } else { "" }, if (cam.turn * Vec3::Y).y < 0.99 { format!(", turned {:?}", cam.turn) } else { String::new() });
        o += &match e.meets(p, cam.axes().0) { Some((d, q, m)) => format!("looking at: {}, {d:.1} m off, at {:.2},{:.2},{:.2}\n", e.scene.called(m), q.x, q.y, q.z), None => "looking at: nothing near\n".into() };
        if let Some(q) = self.lists.hunt.as_ref().and_then(|h| h.all.iter().min_by(|a, b| a.2.distance(p).total_cmp(&b.2.distance(p)))).filter(|q| q.2.distance(p) < 40.0) { o += &format!("nearest find: {}, {:.0} m off\n", q.1, q.2.distance(p)); }
        if let Some(w) = e.flow.felt { o += &format!("water: {:.2} m deep, {:.2} m/s towards {:.2}\n", w.deep, w.vel.length(), (-w.vel.x).atan2(-w.vel.y).rem_euclid(std::f32::consts::TAU)); }
        o + &format!("{:.0} fps, {:.1} ms on the card; {} pieces waiting; picture {:.2}, detail reach {:.2}, {:.1} M splats kept, full {} times", self.fps, e.ms[6] + e.ms[7], e.waiting, e.scale, e.q.reach, e.stored as f32 / 1e6, e.full)
    }
    fn said(&mut self) { self.keep(); let v = self.ears.level(); if let Some(m) = &mut self.menu { m.volume(v); } }
    fn enter(&mut self, to: Journey) { let id = to.id.as_str(); let Some(s) = scenes::get(id) else { return }; self.id = id.into(); self.seed = to.seed;
        let clock=self.e.as_ref().map_or(0.0,|e| e.exact);
        self.e = None;
        let rebuild=to.rebuild;
        if !rebuild { self.lists = Lists::default(); self.relist(true); /* a development tool: START=x,y,z,yaw,pitch */ let at: Vec<f32> = std::env::var("START").ok().map(|v| v.split(',').filter_map(|q| q.parse().ok()).collect()).or_else(|| /* a way that is gone again begins where it began: thrown there when the dark lifted he stood in nothing for seconds */ route().map(|q| vec![q[0][1], q[0][2] + STAND, q[0][3], q[0][4], q[0][5]])).unwrap_or_default(); let mut goal = to.goal; if at.len() == 5 && goal.stand.is_none() { goal.stand = Some(Stand::eye(vec3(at[0], at[1], at[2]), at[3], at[4])); } self.put(goal, to.then); { let (tx, rx) = std::sync::mpsc::channel(); let (id, seed) = (id.to_string(), self.seed); std::thread::spawn(move || { if let Some(s) = scenes::get(&id) { let _ = tx.send(s.spots(seed)); } }); self.seek = Some(rx); } self.ears.enter(s.id()); self.prints.enter(s.id(), self.seed); }
        self.menu.as_mut().unwrap().deck.bodies=s.bodies(); crate::timeline::mark("log"); self.win.as_ref().unwrap().set_title(&format!("Lossy 2: Memories — falling. The first time takes a while.")); let g=self.g.as_ref().unwrap().clone();
        let scene:Arc<dyn crate::scenes::Scene>=s.into();
        let mut reduced=false;
        loop {
            let q=self.menu.as_ref().unwrap().deck.picture.q;
            let l=g.dev.limits(); let bytes=q.pool as u64*32;
            let result=if bytes>l.max_buffer_size || bytes>l.max_storage_buffer_binding_size as u64 || q.shadow>l.max_texture_dimension_2d {
                Err("Buffer limit".into())
            } else {
                let scope=g.dev.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
                let made=Engine::new(g.clone(),scene.clone(),self.seed,q,self.surf.as_ref().unwrap().1.format);
                if pollster::block_on(scope.pop()).is_some() { Err("Out of graphics memory".into()) } else { made }
            };
            match result { Ok(e) => { self.log.push(format!("{id}: {} prepared in: {}\n", self.g.as_ref().unwrap().name, e.note)); let all = self.log.concat(); aside(move || { let _ = std::fs::write(std::env::current_exe().unwrap().with_file_name("Lossy 2 log.txt"), all); }); let mut e = e; if rebuild { e.set_clock(clock); } e.steer = true; self.e = Some(e); self.tune();
                if rebuild { self.relist(true); self.menu.as_mut().unwrap().open(); }
                if reduced {
                    let m=self.menu.as_mut().unwrap(); let t=format!("Graphics memory limited. Using {}.",m.deck.picture.value(0,m.deck.bodies));
                    m.say(&t); m.deck.notice=t; self.keep();
                }
                break;
            }
            Err(x)=>{
                self.log.push(format!("{x}\n")); eprintln!("{x}");
                if !self.menu.as_mut().unwrap().deck.picture.lower() {
                    self.title(); self.menu.as_mut().unwrap().deck.notice="Cannot prepare this place. Try a smaller window or free graphics memory.".into(); break;
                }
                reduced=true;
            } }
        }
    }
    fn hold(&mut self, on: bool) { if self.script.is_some() { self.held = on; return; } if let Some(w) = &self.win { if on { let _ = w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined)); } else { let _ = w.set_cursor_grab(CursorGrabMode::None); } w.set_cursor_visible(!on); self.held = on; self.keys.clear(); } }
    /// what the threads that look for spots have sent
    fn heard(&mut self) {
        let mut new = false; if let Some(v) = self.seek.as_ref().and_then(|r| r.try_recv().ok()) { self.seek = None; self.lists.tour = v; new = true; }
        if let Some(q) = &mut self.lists.quest { while let Some(v) = q.rx.as_ref().and_then(|r| r.try_recv().ok()) { match v { Some(v) => q.found.push(v), None => q.over = true } } }
        if let Some(h) = &mut self.lists.hunt { while let Ok(v) = h.rx.try_recv() { new = true; match v { Some(v) => { let n = h.places; h.places += 1; h.all.extend(v.into_iter().map(|q| (q.0, q.1, q.2, q.3, q.4, n, false))); } None => h.over = true } } let want = if h.kind.is_empty() { h.places < 11 } else { h.left() < 8 }; h.more.store(want, std::sync::atomic::Ordering::Relaxed); }
        if new { self.relist(false); } /* whoever reads in the menu is not thrown to a find that comes meanwhile */ if self.lists.come() && !self.menu.as_ref().unwrap().is_open() { self.stride(1); }
    }
    fn frame(&mut self) {
        self.heard(); self.written(); self.reading_caving(false);
        crate::timeline::mark("loop"); let idle = self.hand.elapsed().as_secs_f32(); if !self.awake { std::thread::sleep(std::time::Duration::from_millis(250)); } else if idle > if self.e.as_ref().is_some_and(|e| e.flood.roar > 0.0) { 900.0 } else { 90.0 } { std::thread::sleep(std::time::Duration::from_millis(120)); }
        let dt = if crate::engine::even() > 0.0 { 1.0 / crate::engine::even() } else { self.last.elapsed().as_secs_f32().min(0.1) }; self.last = Instant::now(); let busy = self.books.as_ref().is_some_and(|b| b.hand.up()); let k = |c| (!busy && self.keys.contains(&c)) as i32 as f32; let (f, r) = (vec3(-self.b.yaw.sin(), 0.0, -self.b.yaw.cos()), vec3(self.b.yaw.cos(), 0.0, -self.b.yaw.sin())); let crouch = self.keys.contains(&K::ControlLeft) || self.keys.contains(&K::KeyC); let flat = self.keys.contains(&K::KeyZ) || self.keys.contains(&K::KeyX); let low = if flat { CRAWL + 0.05 } else if crouch { STOOP } else { STAND }; let v = if self.keys.contains(&K::KeyH) { 11.0 } else if self.keys.contains(&K::ShiftLeft) { 4.6 } else { 3.0 }; let wish = (f * (k(K::KeyW) - k(K::KeyS)) + r * (k(K::KeyD) - k(K::KeyA))).normalize_or(Vec3::ZERO) * v;
        if let Some(mut j) = self.going.take() { if j.shown >= 2 && self.menu.as_ref().is_none_or(|m| m.read()) { self.enter(j); if let Some(m) = &mut self.menu { m.there(); } self.last = Instant::now(); return; } j.shown += 1; self.going = Some(j); }
        if self.e.is_none() {
            if self.going.is_none() && self.awake { std::thread::sleep(std::time::Duration::from_millis(16)); }
            let (s, c) = self.surf.as_ref().unwrap(); if let wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) = s.get_current_texture() { let v = t.texture.create_view(&Default::default()); let g = self.g.as_ref().unwrap(); let m=self.menu.as_mut().unwrap();
                m.draw(g,&v,(c.width,c.height),dt,99,true); g.queue.present(t);
                if m.deck.caving.is_some() { self.shown.get_or_insert_with(Instant::now); }
            }
            return;
        }
        crate::timeline::mark("begin"); let veiled = self.menu.as_ref().is_some_and(|m| m.veiled()); let act = self.stay.act(self.mode.free(), veiled, self.going.is_some(), self.paused()); let mut away = None; /* how much of this picture's time has passed for the body */ let mut lived = 0.0; let Some(e) = &mut self.e else { return }; /* first the world, then the body, then what becomes of it */ let need = self.b.need();
        e.select_surface(self.b.ease + self.b.turn * self.b.eye());
        if let Some(o)=&e.outside {o.support(&mut e.ground,&need);}
        e.begin(self.b.ease + self.b.turn * self.b.eye(), dt, veiled); if act == Act::Fly { let q = self.b.turn; let t = e.ground.sure_of(&need).map(|f| Turned { f, q }); let (up, down) = (k(K::Space), (!busy && (crouch || flat)) as i32 as f32); self.stay.flight.step(&mut self.b, t.as_ref(), vec2(k(K::KeyD) - k(K::KeyA), k(K::KeyW) - k(K::KeyS)), up - down, v > 4.0, dt); } else if act == Act::Arrive { let was = self.b.clone(); let rock = Rock { f: e.ground.sure_of(&need), whole: e.stands(was.turn * was.eye()) }; match self.stay.arrival.as_mut().unwrap().look(&mut self.b, rock, &|p| pool(e, &was, p), dt) { Found::Wait => {} Found::Here => self.stay.arrival = None, Found::Next(g, t) => away = Some((g, t)) } } else if act == Act::Walk && e.ground.known(&need, Vec3::ZERO).is_some_and(|(f, n)| self.stay.shaken(&self.b, &Turned { f, q: self.b.turn }, n)) { /* what stands here now was not here a moment ago */ self.log.push(format!("no room any more at {:.1}, set beside it\n", self.b.turn * self.b.feet)); self.b = self.b.afresh(None); self.stay.again(self.saves.ways(&self.id, self.seed, None)); } else if let (Act::Walk, Some((feel, _))) = (&act, e.ground.known(&need, Vec3::ZERO)) { let mid = self.b.turn * (self.b.feet + Vec3::Y * 0.5); let up = e.scene.up(self.seed, mid); self.b.heed(feel, up, dt); let q = self.b.turn; self.b.grip = !busy && self.keys.contains(&K::Space); let at = q * self.b.feet; let plain = (q * Vec3::Y).y > 0.9; self.b.level = if plain { e.surface(at) } else { None };
            self.b.heave=0.;
            self.b.sea_wall=false;
            if let Some(f)=&e.field {
                if let Some(w)=f.plan.open_sea() {
                    let off=w.off(&f.plan.marks,at.x,at.z);
                    // Inside the open basin the polished cliff and the
                    // undercut lip offer no grip, even with jump held.
                    self.b.sea_wall=off<crate::plan::RIM && off > -14. && at.y>=w.level-2.;
                    if plain && self.b.level.is_some_and(|l| (l-w.level).abs()<=crate::waves::LIMIT+0.01)
                        && f.plan.waters.iter().filter(|s| s.flow>1.).any(|s|s.over(&f.plan.marks,at.x,at.z).is_some()) {
                        let h=|t| f.plan.swell(at,t).unwrap_or_default();
                        self.b.heave=(h(e.time+0.05)-h(e.time-0.05))*10.;
                    }
                }
            }
            self.b.stream = e.flow.felt.filter(|w| plain && self.b.level.is_some() && w.at.distance(at) < 1.0 && w.deep > 0.05).map(|w| (q.inverse() * vec3(w.vel.x, 0.0, w.vel.y), (w.level - at.y).clamp(0.0, w.deep))); self.b.drive = vec2(k(K::KeyD) - k(K::KeyA), k(K::KeyW) - k(K::KeyS)) * if v > 4.0 { 1.3 } else { 1.0 }; let drift=e.outside.as_ref().filter(|_| !self.b.fall).map_or(Vec3::ZERO,|o|o.land.slip(at));
            let active=e.field.as_ref().filter(|f|!f.plan.things.is_empty()); if let Some(f)=active {e.mechanisms.tick(&f.plan,at,self.b.high,dt)} lived = dt - self.b.go_among(&e.ground, wish+drift, low, dt,active.map(|_|&e.mechanisms)); let ask = !busy && self.keys.contains(&K::KeyR); let here = Stand::of(&self.b); let firm = e.ground.known(&self.b.need(), Vec3::ZERO).is_some_and(|(f, _)| self.b.firm(&Turned { f, q })); if let Some(p) = self.stay.trail.back(&here, firm, ask, dt).or_else(|| self.stay.trail.step(&here, firm, wish != Vec3::ZERO && !self.b.swim, lived)) { self.log.push(format!("held fast at {:.1}, set back\n", here.feet)); self.b = self.b.afresh(Some(p)); self.stay.again(self.saves.ways(&self.id, self.seed, None)); } if (self.b.turn * self.b.feet).y < -400.0 || self.b.air > 14.0 { away = Some((Goal::start(), vec![])); } } if let Some((g, then)) = away { self.place(g, then); } let Some(e) = &mut self.e else { return };
        /* the way he goes is written down while the notes are on the screen (F3): five times a second, with torch, stooping and switches, into "Lossy 2 walk 1.txt", "2" and so on beside the program. ROUTE=file goes the same way again, at the same pace however fast the card is: only so can two builds be compared */
        let lifted = !self.menu.as_ref().is_some_and(|m| m.veiled()); if let Some(q) = route() { if lifted { let mut t = self.way.0.get_or_insert(Instant::now()).elapsed().as_secs_f32(); if crate::engine::even() > 0.0 { use std::sync::atomic::Ordering::SeqCst; let w = &crate::engine::WAY; let n = w.load(SeqCst); /* always from the same picture of the round */ if n > 0 || e.frame % 448 == 0 { if n == 0 { e.set_clock(60.0 + dt as f64); } w.store(n + 1, SeqCst); } t = n as f32 / crate::engine::even(); } let i = q.partition_point(|w| w[0] <= t).clamp(1, q.len() - 1); let (a, b) = (q[i - 1], q[i]); let far = Vec3::new(a[1] - b[1], a[2] - b[2], a[3] - b[3]).length() > 4.0; let s = if far { 1.0 } else { ((t - a[0]) / (b[0] - a[0]).max(1e-3)).clamp(0.0, 1.0) }; let m = |k: usize| a[k] + (b[k] - a[k]) * s; self.b.feet = vec3(m(1), m(2), m(3)); self.b.vel = if far { Vec3::ZERO } else { vec3(m(7), m(8), m(9)) }; self.b.air = 0.0; self.b.high = m(6); self.torch = b[10] > 0.5; if b[11] > 0.5 && self.pulled != b[0] { self.pulled = b[0]; { let eye = self.b.turn * self.b.feet + self.b.turn * Vec3::Y * self.b.high; if let Some((p, on)) = e.field.as_ref().and_then(|f|e.mechanisms.use_handle(&f.plan,eye,self.b.look()*Vec3::NEG_Z)).map(|at|(at,false)).or_else(||e.scene.pull(self.seed,eye)) { self.ears.lever(p, eye, on); if on { e.relight(); } } } } let d = (b[4] - a[4] + PI).rem_euclid(2.0 * PI) - PI; self.b.yaw = a[4] + d * s; self.b.pitch = m(5); self.hand = Instant::now(); if t > q[q.len() - 1][0] { println!("end of the way"); self.saves.owed().wait(); std::process::exit(0); } } }
        if lifted && route().is_none() && (self.notes || self.script.is_some()) { let t = self.way.0.get_or_insert(Instant::now()).elapsed().as_secs_f32(); let (one, id, seed) = (self.script.is_some(), &self.id, self.seed); let r = self.way.1.get_or_insert_with(|| { let here = std::env::current_exe().unwrap(); Recorder::new(here.parent().unwrap(), one, format!("# {id} seed {seed} version {}\n", here.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())) }); if r.due(t) { let (p, v) = (self.b.feet, self.b.vel); r.step([t, p.x, p.y, p.z, self.b.yaw, self.b.pitch, self.b.high, v.x, v.y, v.z, self.torch as i32 as f32, std::mem::take(&mut self.pulled)]); } }
        /* here the body is in this picture: from there on the next rock is asked for */ e.ground.pass(&self.b.need(), if act == Act::Walk && route().is_none() { lived } else { dt }, dt);
        crate::timeline::mark("stepped"); let sp = vec2(self.b.vel.x, self.b.vel.z).length().min(3.2) / 3.2 / self.b.pace().max(0.3); let creep = ((1.0 - self.b.high) / 0.5).clamp(0.0, 1.0); let bob = vec3(0.0, (self.b.stride * 4.3).sin() * (0.011 + 0.007 * creep), 0.0) * sp + r * (self.b.stride * 2.15).sin() * (0.008 + 0.022 * creep) * sp; // on hands and knees the head swings from side to side
        let cam = Cam { eye: self.b.ease + self.b.turn * (self.b.eye() + if self.b.fall { Vec3::ZERO } else { bob }), turn: self.b.lean * self.b.turn, yaw: self.b.yaw, pitch: self.b.pitch, fov: self.menu.as_ref().unwrap().deck.picture.angle as f32, torch: self.torch as i32 as f32, arm: (self.b.high / STAND).clamp(0.3, 1.0) };
        /* in with a splash: how fast they came down is what they had a moment ago, the water has braked them since */ let was = e.flow.legs; if let Some(l) = self.b.level { if !was.wet && l > self.b.feet.y + 0.02 && was.vel.y < -1.2 { e.plunge(self.b.turn * vec3(self.b.feet.x, l, self.b.feet.z), -was.vel.y); } }
        e.flow.legs = crate::flow::Legs { feet: self.b.turn * self.b.feet, vel: if act == Act::Rest { Vec3::ZERO } else { self.b.turn * self.b.vel }, wet: self.b.level.is_some_and(|l| l > self.b.feet.y + 0.02) }; crate::timeline::mark("cam"); e.dive(cam.eye); let under = e.sunk(cam.eye); let lives = act == Act::Walk && self.stay.arrival.is_none() && !self.menu.as_ref().unwrap().veiled() && route().is_none(); if lives { let b = &self.b; let at = b.turn * b.feet; if self.stay.breath.step(under, b.vel.length() / 1.6, lived) { self.log.push("out of breath\n".into()); let mut then = self.saves.ways(&self.id, self.seed, None); if let Some(g) = then.pop() { self.place(g, then); } return; } let good = Some(b).filter(|b| upright(b) && self.stay.breath.air >= 1.0 && self.stay.trail.tried < 2.0).and_then(|b| safe(b, &Turned { f: e.ground.sure_of(&b.need())?, q: b.turn }, &|p| pool(e, b, p))).map(|b| Stand::of(&b)); if self.stay.due.step(at, good.is_some(), lived) { self.save(good); } } let e = self.e.as_mut().unwrap(); self.menu.as_mut().unwrap().faint = self.stay.breath.faint(e.time); let (s, c) = self.surf.as_ref().unwrap(); let t9 = Instant::now(); crate::timeline::mark("ask"); let t = s.get_current_texture(); crate::timeline::mark("got"); e.spent[3] = e.spent[3].max(t9.elapsed().as_secs_f32() * 1e3); let t = match t { wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t, _ => { s.configure(&self.g.as_ref().unwrap().dev, c); return; } }; let view = t.texture.create_view(&Default::default()); let srgb = format!("{:?}", c.format).ends_with("Srgb"); let g = self.g.as_ref().unwrap(); crate::timeline::mark("view"); let bk = self.books.as_mut().unwrap(); if let Some(f) = &e.field { let q = cam.axes().0; let near = f.plan.prims.as_slice(); bk.watch(&self.id, near, e.env.solid, cam.eye, q, dt); } crate::timeline::mark("watched"); if bk.hand.up() { let room = bk.hand.room(g, (c.width, c.height)); e.render(&cam, dt, (c.width, c.height), &room, srgb); bk.draw(g, &view, (c.width, c.height), dt, self.torch); } else { { let m = self.menu.as_mut().unwrap(); m.patience = if e.grows() { /* PATIENCE=s: a development tool */ std::env::var("PATIENCE").ok().and_then(|v| v.parse().ok()).unwrap_or(16.0) } else { 3.0 }; if !e.placed(cam.eye) || self.stay.arrival.is_some() { m.not_yet(); } } e.render(&cam, dt, (c.width, c.height), &view, srgb); } crate::timeline::mark("rendered"); let wait = if self.stay.arrival.is_some() && self.menu.as_ref().unwrap().veiled() { /* it may turn out that one cannot be here */ 999 } else if self.menu.as_ref().unwrap().veiled() && e.enough(cam.eye) { 0 } else if !self.menu.as_ref().unwrap().veiled() || e.ready(cam.eye) { e.waiting as usize } else { 999 }; if self.menu.as_ref().unwrap().veiled() && std::env::var("PROF").is_ok() { thread_local! { static L: std::cell::Cell<(u8, Option<Instant>)> = const { std::cell::Cell::new((9, None)) }; } let st = if !e.placed(cam.eye) { 0 } else if !e.ready(cam.eye) { 1 } else { 2 }; L.with(|l| { let (o, t) = l.get(); let t = t.unwrap_or_else(Instant::now); if o != st { println!("PROF stage {o} for {:.1} s, now {} with {} pieces waiting", t.elapsed().as_secs_f32(), ["planning", "waiting for bodies", "drawing"][st as usize], e.waiting); l.set((st, Some(Instant::now()))); } else { l.set((o, Some(t))); } }); } crate::timeline::mark("ready"); self.menu.as_mut().unwrap().whisper(bk.caption()); self.menu.as_mut().unwrap().draw(self.g.as_ref().unwrap(), &view, (c.width, c.height), dt, wait, false); crate::timeline::mark("drawn"); if self.notes && !self.menu.as_ref().unwrap().is_open() { self.noted.1 -= dt; if self.noted.1 <= 0.0 { let w = self.words(&cam); self.noted = (w, 0.1); } let (g, m) = (self.g.as_ref().unwrap(), self.menu.as_mut().unwrap()); m.note(g, &view, (c.width, c.height), &self.noted.0); } let Some(e) = &mut self.e else { return }; crate::timeline::mark("show"); if shots() > 0.0 { shoot(self.g.as_ref().unwrap(), &t.texture, feet_of(&cam)); } self.g.as_ref().unwrap().queue.present(t); crate::timeline::mark("shown");
        crate::timeline::mark("sounds"); self.ears.here((self.held || busy || self.menu.as_ref().unwrap().is_open()) && idle < 180.0); if let Some(f) = &e.field { let me = sound::Me { eye: cam.eye, look: cam.turn * Quat::from_rotation_y(self.b.yaw) * Quat::from_rotation_x(self.b.pitch), feet: self.b.turn * self.b.feet, vel: if act == Act::Rest { Vec3::ZERO } else { self.b.turn * self.b.vel }, high: self.b.high, stride: self.b.stride, fall: self.b.fall, dip: self.b.dip, yaw: self.b.yaw, climb: self.b.climb, swim: self.b.swim, level: self.b.level, under }; self.ears.flood = e.flood; self.ears.mixing.clone_from(&e.flow.mixing); self.ears.underfoot=e.outside.as_ref().map(|o|o.land.footing(me.feet,&o.plan));
            self.ears.tick(&*e.scene, &f.plan, &f.grid, e.env.solid, &me, e.time, dt);
            crate::timeline::mark("heard"); if let Some(feel) = e.ground.known(&self.b.need(), Vec3::ZERO).map(|k| k.0).or(e.ground.feel()) { for mut t in std::mem::take(&mut self.ears.trod) {
                if let Some(o)=&e.outside {
                    match o.land.footing(t.at,&o.plan) {
                        sound::Ground::Gravel | sound::Ground::Sand => t.ground=sound::Ground::Sand,
                        _=>continue,
                    }
                }
                self.prints.trod(&t, feel);
            } } let sea = f.plan.waters.iter().find(|q| q.flow > 1.0 && (!q.round() || q.off(&f.plan.marks, cam.eye.x, cam.eye.z) < 15.0)).map(|q| (q.level, (q.flow - 1.0) * 0.45)); self.prints.pass(dt, sea, &|p| e.surface(p + Vec3::Y * 0.02), cam.eye); e.feet(&self.prints.seen(cam.eye)); }
        crate::timeline::mark("prints"); self.fps += (1.0 / dt.max(1e-4) - self.fps) * 0.05; self.tick += dt; if self.tick > 0.5 { let f = std::env::current_exe().unwrap().with_file_name("Lossy 2 running.txt"); let (owed, named) = (self.saves.owed(), self.named.owed()); aside(move || if std::fs::read_to_string(&f).map(|s| s != std::process::id().to_string()).unwrap_or(false) { /* it says so to the window, and all is put away as when one quits. A window that does not answer is not waited for */ LEAVE.store(true, std::sync::atomic::Ordering::SeqCst); std::thread::sleep(std::time::Duration::from_secs(4)); owed.wait(); named.wait(); std::process::exit(0); }); self.tick = 0.0; if self.awake && idle < 25.0 { aside(|| { let _ = std::fs::write(std::env::current_exe().unwrap().with_file_name("playing.txt"), "someone is playing: the lab waits"); }); } let p = cam.eye; let line = format!("{:.0} {} fps {:.0}; ms: bounce {:.1} shadow {:.1} solid {:.1} soft {:.1} light {:.1} trace {:.1} edges {:.1} water {:.1} trials {:.2} all {:.1}; drawn {:.2} M, kept {:.2} M, waiting {}, picture {:.2}, detail reach {:.2}, sought {:.0} of {:?}, full {} times, overfull {}, holding {:.0} MB; {}x{}; at {:.1},{:.1},{:.1}\n", e.time, e.scene.id(), self.fps, e.ms[0], e.ms[1], e.ms[2], e.ms[3], e.ms[4], e.ms[5], e.ms[8], e.ms[6], e.trial_ms, e.ms[7], e.drawn as f32 / 1e6, e.stored as f32 / 1e6, e.waiting, e.scale, e.q.reach, e.most, e.lists, e.full, e.over, held(self.g.as_ref().unwrap()), c.width, c.height, p.x, p.y, p.z); self.log.push(line); if self.log.len() > 1200 { self.log.drain(..600); } let all = self.log.concat(); aside(move || { let _ = std::fs::write(std::env::current_exe().unwrap().with_file_name("Lossy 2 log.txt"), all); }); crate::timeline::mark("log"); self.win.as_ref().unwrap().set_title(&format!("Lossy 2 — {}   {:.0} fps   {:.1} M splats drawn, {:.1} M kept, {} waiting, {:.0} MB   at {:.1},{:.1},{:.1} yaw {:.2}", crate::menu::name(e.scene.id()), self.fps, e.drawn as f32 / 1e6, e.stored as f32 / 1e6, e.waiting, held(self.g.as_ref().unwrap()), p.x, p.y, p.z, self.b.yaw)); }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) { if self.win.is_some() { return; } let w = Arc::new(el.create_window(Window::default_attributes().with_title("Lossy 2: Memories").with_inner_size(winit::dpi::LogicalSize::new(1600, 900)).with_active(self.script.is_none())).unwrap()); let s = self.inst.create_surface(w.clone()).unwrap(); let (g, ad) = Gpu::new(&self.inst, Some(&s)); let sz = w.inner_size(); let mut c = s.get_default_config(&ad, sz.width.max(1), sz.height.max(1)).unwrap(); c.present_mode = wgpu::PresentMode::AutoVsync; if shots() > 0.0 { c.usage |= wgpu::TextureUsages::COPY_SRC; } s.configure(&g.dev, &c); println!("{}", g.name); self.g = Some(Arc::new(g)); self.surf = Some((s, c)); self.menu = Some(Menu::new(self.g.as_ref().unwrap(), self.surf.as_ref().unwrap().1.format));  self.win = Some(w);
        let m=self.menu.as_mut().unwrap(); m.deck.picture=self.initial; m.volume(self.ears.level()); m.hush();
        self.tune();
        if self.direct {
            if let Some(t)=std::env::args().skip_while(|s| s!="--seed").nth(1).filter(|s| !s.bytes().all(|b| b.is_ascii_digit())) {
                self.menu.as_mut().unwrap().deck.word=t;
            }
            let id=self.id.clone(); self.go(&id);
        } else {
            self.title();
            // Put the words on the glass before preparing the books. Checkpoints load independently.
            self.frame();
        }
        self.books = Some(crate::books::Reading::new(self.g.as_ref().unwrap(), self.surf.as_ref().unwrap().1.format));
         self.last = Instant::now(); self.win.as_ref().unwrap().request_redraw(); }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) { if matches!(ev, WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. }) { self.hand = Instant::now(); }
        if self.menu.as_ref().is_some_and(|m|m.deck.caving.is_some()) {
            match &ev {
                WindowEvent::KeyboardInput { event, is_synthetic, .. } => {
                    if !is_synthetic && !event.repeat && event.state==ElementState::Pressed { self.reading_caving(true); self.go_on(el); }
                    return;
                }
                WindowEvent::MouseInput { state:ElementState::Pressed,.. }=>{ self.reading_caving(true); self.go_on(el); return; }
                WindowEvent::MouseWheel { .. }=>return,
                _=>{}
            }
        }
        match ev {
        WindowEvent::CloseRequested => el.exit(), WindowEvent::Resized(z) => { if let (Some((s, c)), Some(g)) = (&mut self.surf, &self.g) { c.width = z.width.max(1); c.height = z.height.max(1); s.configure(&g.dev, c); } }
        WindowEvent::MouseInput { state: ElementState::Pressed, .. } => if self.reads() { self.books.as_mut().unwrap().click() } else if self.menu.as_ref().unwrap().is_open() { let p = self.menu.as_mut().unwrap().click(); self.pick(el, p) } else if !self.held { self.hold(true) }, WindowEvent::CursorMoved { position, .. } => if let Some(m) = &mut self.menu { m.moved(position.x as f32, position.y as f32); if let Some(b) = &mut self.books { b.moved(position.x as f32, position.y as f32) } }, WindowEvent::MouseWheel { delta, .. } => { let d = match delta { winit::event::MouseScrollDelta::LineDelta(_, y) => y, winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0 }; if self.reads() { self.books.as_mut().unwrap().wheel(d) } else if let Some(m) = &mut self.menu { m.wheel(d) } }, WindowEvent::Focused(f) => { self.awake = f; if !f { self.ctrl=false; self.hold(false) } } WindowEvent::RedrawRequested => { if LEAVE.load(std::sync::atomic::Ordering::SeqCst) { el.exit(); return; } self.hands(el); self.frame(); self.win.as_ref().unwrap().request_redraw(); }
        WindowEvent::ModifiersChanged(m)=>self.ctrl=m.state().control_key(),
        WindowEvent::Ime(winit::event::Ime::Commit(t))=>{
            let m=self.menu.as_mut().unwrap(); if m.editing() { m.insert(&t); }
        }
        WindowEvent::KeyboardInput { event, .. } => {
            let code=if let PhysicalKey::Code(c)=event.physical_key { Some(c) } else { None };
            if event.state==ElementState::Released { if let Some(c)=code { self.keys.remove(&c); } }
            else if self.menu.as_ref().unwrap().is_open() {
                let Some(c)=code else {
                    let m=self.menu.as_mut().unwrap();
                    if m.editing() { m.insert(event.text.as_deref().unwrap_or("")); }
                    return;
                };
                let typing=self.menu.as_ref().unwrap().editing() && !matches!(c,K::Enter|K::Escape|K::Tab|K::NumpadEnter);
                if !event.repeat || typing || matches!(c,K::ArrowUp|K::ArrowDown|K::ArrowLeft|K::ArrowRight) {
                    let p=self.menu.as_mut().unwrap().input(c,event.text.as_deref().unwrap_or(""),self.ctrl); self.pick(el,p);
                }
            } else if !event.repeat { if let Some(c)=code { self.key(el,c); } }
        }
        _=>{} }
        let edit=self.menu.as_ref().is_some_and(|m|m.editing());
        if edit!=self.ime { self.ime=edit; self.win.as_ref().unwrap().set_ime_allowed(edit); }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, ev: DeviceEvent) { if self.script.is_some() { return; } if let (true, DeviceEvent::MouseMotion { delta }) = (self.held, ev) { self.hand = Instant::now(); self.b.yaw -= delta.0 as f32 * 0.0019; self.b.pitch = (self.b.pitch - delta.1 as f32 * 0.0019).clamp(-1.5, 1.5); } }
}
/// the water over a point, for this body: on a wall there is none
fn pool(e: &Engine, b: &Body, p: Vec3) -> Option<Pool> { if (b.turn * Vec3::Y).y > 0.9 { e.pool(p) } else { None } }
/// files are written by somebody else: a disk that is busy, or a virus scanner that looks first, once held the picture for seconds. While the last is still at it the next is let go
/// another copy of the game has started: this one ends, in the usual way
static LEAVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// a way to be gone again (ROUTE=file)
fn route() -> Option<&'static Vec<Step>> { static R: std::sync::OnceLock<Option<Vec<Step>>> = std::sync::OnceLock::new(); R.get_or_init(|| { let t = std::fs::read_to_string(std::env::var("ROUTE").ok()?).ok()?; let v = crate::way::read(&t); (v.len() > 1).then_some(v) }).as_ref() }
pub fn aside(f: impl FnOnce() + Send + 'static) { type Job = Box<dyn FnOnce() + Send>; static TO: std::sync::OnceLock<std::sync::mpsc::SyncSender<Job>> = std::sync::OnceLock::new(); let to = TO.get_or_init(|| { let (tx, rx) = std::sync::mpsc::sync_channel::<Job>(32); std::thread::spawn(move || for f in rx { f(); }); tx }); let _ = to.try_send(Box::new(f)); }
pub fn run(id: String, seed: u32, q: Quality) { let _ = std::fs::write(std::env::current_exe().unwrap().with_file_name("Lossy 2 running.txt"), std::process::id().to_string()); let el = EventLoop::new().unwrap(); el.set_control_flow(ControlFlow::Poll); let direct=cfg!(test) || crate::menu::title::scripted(&std::env::args().collect::<Vec<_>>(),|k|std::env::var_os(k).is_some());
    let (initial,v,mute,seen)=crate::picture::Picture::read(q,direct);
    let mut ears=sound::Hearing::new(); ears.set(v,mute);
    let mut a = App { seen, after:None, shown:None, direct, ctrl:false, ime:false, mode: /* a development tool: FREE=1 begins as a flier */ if std::env::var("FREE").is_ok() { crate::mode::Mode::Creative } else { Default::default() }, stay: Stay::default(), named: crate::saves::Saves::named(), saves: crate::saves::Saves::open(), lost: false, lists: Lists::default(), way: (None, None), pulled: 0.0, menu: None, books: None, going: None, seek: None, ears, prints: crate::prints::Prints::new(), id, seed, initial, win: None, surf: None, inst: wgpu::Instance::default(), g: None, e: None, b: Body::new(Vec3::ZERO, 0.0), keys: HashSet::new(), held: false, torch: true, last: Instant::now(), fps: 60.0, tick: 0.0, scale: 1.0, log: vec![], awake: true, hand: Instant::now(), notes: false, noted: (String::new(), 0.0), script: std::env::var("LOSSY_KEYS").ok().map(|t| (Instant::now(), t.split_whitespace().filter_map(|w| { let (a, k) = w.split_once(':')?; Some((a.parse().ok()?, match k { "F3" => K::F3, "G" => K::KeyG, "T" => K::KeyT, "Enter" => K::Enter, "Down" => K::ArrowDown, "Up" => K::ArrowUp, "Esc" => K::Escape, "[" => K::BracketLeft, "]" => K::BracketRight, "F" => K::KeyF, "V" => K::KeyV, "F5" => K::F5, "F9" => K::F9, "F6" => K::F6, "F7" => K::F7, "Space" => K::Space, "E" => K::KeyE, /* W: walk on, S: stand still again */ "W" => K::KeyW, "R" => K::ShiftLeft, "S" => K::KeyS, /* B: right round */ "B" => K::KeyB, _ => return None })) }).collect())) }; let _ = a.scale; let r = el.run_app(&mut a); /* checkpoints and the last steps of a recording may still be on their way to the disk */ a.way.1 = None; if !crate::way::settled() { eprintln!("the end of the way could not be written"); } if !a.named.owed().wait() { eprintln!("the last named place could not be written"); } if !a.saves.owed().wait() { eprintln!("the last checkpoint could not be written"); } r.unwrap(); }

/// a development tool: SHOTS=2 keeps a picture of the screen every two seconds, as shot-0012.3.png beside the program, so that a walk without a walker can be looked at afterwards
fn shots() -> f32 { static S: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *S.get_or_init(|| std::env::var("SHOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0)) }
fn feet_of(c: &crate::engine::Cam) -> String { format!("{:.2},{:.2},{:.2} {:.3} {:.3}", c.eye.x, c.eye.y, c.eye.z, c.yaw, c.pitch) }
fn shoot(g: &Arc<Gpu>, t: &wgpu::Texture, whence: String) {
    static LAST: std::sync::Mutex<Option<(Instant, u32)>> = std::sync::Mutex::new(None); let start = { let mut l = LAST.lock().unwrap(); let (t0, n) = l.get_or_insert((Instant::now(), 0)); if shots() > 0.1 && t0.elapsed().as_secs_f32() < *n as f32 * shots() { return; } *n += 1; if crate::engine::even() > 0.0 { crate::engine::WAY.load(std::sync::atomic::Ordering::SeqCst) as f32 / crate::engine::even() } else { t0.elapsed().as_secs_f32() } }; /* END=40: a test run closes itself so long after its first picture. A limit from outside counts the building of shaders too, and has cut off many a run */ if ends() > 0.0 && start > ends() { println!("END at {start:.1}"); std::process::exit(0); }
    let (w, h) = (t.width(), t.height()); let row = (w * 4).div_ceil(256) * 256; let b = g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut e = g.dev.create_command_encoder(&Default::default()); e.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }); g.queue.submit([e.finish()]);
    let bgr = format!("{:?}", t.format()).starts_with("Bgra"); let k = b.clone(); b.slice(..).map_async(wgpu::MapMode::Read, move |r| { if r.is_err() { return; } let raw = k.slice(..).get_mapped_range().unwrap().to_vec(); if shots() <= 0.1 { film(raw, (w, h, row), start, bgr, whence); return; } std::thread::spawn(move || { let mut px = Vec::with_capacity((w * h * 3) as usize); for y in 0..h as usize { for x in 0..w as usize { let q = &raw[y * row as usize + x * 4..]; px.extend(if bgr { [q[2], q[1], q[0]] } else { [q[0], q[1], q[2]] }); } } crate::trace::save(&format!("shot-{start:06.1}.png"), w, h, &px); println!("SHOT {start:.1} {whence}"); }); });
}
fn ends() -> f32 { static E: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *E.get_or_init(|| std::env::var("END").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0)) }
/// SHOTS=0.01: every picture, a quarter as wide, one behind the other in film.raw, and in film.txt when and where: for what comes and goes
fn film(raw: Vec<u8>, (w, h, row): (u32, u32, u32), start: f32, bgr: bool, whence: String) {
    static TO: std::sync::OnceLock<std::sync::mpsc::SyncSender<(Vec<u8>, String)>> = std::sync::OnceLock::new();
    let to = TO.get_or_init(|| { let (tx, rx) = std::sync::mpsc::sync_channel::<(Vec<u8>, String)>(64); std::thread::spawn(move || { use std::io::Write; let mut f = std::io::BufWriter::new(std::fs::File::create("film.raw").unwrap()); let mut n = std::fs::File::create("film.txt").unwrap(); for (v, s) in rx { let _ = f.write_all(&v); let _ = f.flush(); let _ = writeln!(n, "{s}"); } }); tx });
    /* FILMBOX=x,y: not the whole picture but a piece of it as sharp as it is, with that corner: for what shimmers */ static BOX: std::sync::OnceLock<Option<(usize, usize)>> = std::sync::OnceLock::new(); let cut = *BOX.get_or_init(|| std::env::var("FILMBOX").ok().and_then(|v| { let (a, b) = v.split_once(',')?; Some((a.parse().ok()?, b.parse().ok()?)) })); /* FILMBY=2: half as wide instead of a quarter */ static BY: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); let k = *BY.get_or_init(|| std::env::var("FILMBY").ok().and_then(|v| v.parse().ok()).unwrap_or(4).clamp(1, 8)); let (w1, h1) = (w / k, h / k);
    let ((x0, y0), by) = match cut { Some((x, y)) => ((x.min((w - w1) as usize), y.min((h - h1) as usize)), 1), None => ((0, 0), k as usize) };
    let mut px = Vec::with_capacity((w1 * h1 * 3) as usize); for y in 0..h1 as usize { for x in 0..w1 as usize { let q = &raw[(y0 + y * by) * row as usize + (x0 + x * by) * 4..]; px.extend(if bgr { [q[2], q[1], q[0]] } else { [q[0], q[1], q[2]] }); } } let _ = to.try_send((px, format!("{} {} {start:.3} {whence}", w1, h1)));
}
