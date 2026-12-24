//! What is heard. The game thread looks about (a few rays through the solids each frame), decides what sounds and from where, and sends that over a ring; the sound thread (dsp.rs) makes it.
//! Nothing is recorded: every sound is worked out from what makes it (places.rs). Nothing is a loop: each thing has a clock of its own that never agrees with another.
mod dsp; mod field; mod hear; mod places;
use crate::{grid::Grid, plan::*, scenes::Scene};
pub use field::Ground;
pub use hear::hear;
use dsp::*; use field::*; use places::*;
use std::{f32::consts::{PI, TAU}, sync::{atomic::Ordering::*, Arc}};

/// the listener's body this frame. In VR `eye` and `look` are the headset's pose; the rest stays
#[derive(Clone, Copy)] pub struct Me { pub eye: Vec3, pub look: Quat, pub feet: Vec3, pub vel: Vec3, pub high: f32, pub stride: f32, pub fall: bool, pub dip: f32, pub yaw: f32 }

// ---- the way out
/// The card is opened and kept by a thread of its own, so that a slow or missing device never holds the picture up. Where there is none the game is silent and nothing else changes.
fn open(ring: Arc<Ring>) {
    #[cfg(windows)] { let _ = std::thread::Builder::new().name("sound".into()).spawn(move || {
        use cpal::traits::*; use std::sync::{atomic::AtomicBool, mpsc};
        struct Lent(Option<Box<Mixer>>, mpsc::Sender<Box<Mixer>>); impl Drop for Lent { fn drop(&mut self) { if let Some(m) = self.0.take() { let _ = self.1.send(m); } } }
        let mut mixer = Some(Box::new(Mixer::new(ring.clone(), 48000.0)));
        loop { let lost = Arc::new(AtomicBool::new(false)); let (tx, rx) = mpsc::channel(); let made = (|| { let d = cpal::default_host().default_output_device()?; let c = d.default_output_config().ok()?; if c.sample_format() != cpal::SampleFormat::F32 { return None; } let ch = c.channels() as usize; let mut m = mixer.take()?; m.retune(c.sample_rate() as f32); let mut lent = Lent(Some(m), tx.clone()); let l2 = lost.clone(); let mut first = true;
                let s = d.build_output_stream(&c.config(), move |o: &mut [f32], _: &cpal::OutputCallbackInfo| { if first { flush_small(); first = false; } if let Some(m) = &mut lent.0 { m.fill(o, ch); } }, move |e| if !matches!(e, cpal::StreamError::BufferUnderrun) { l2.store(true, SeqCst) }, None).ok()?; s.play().ok()?; Some(s) })();
            if made.is_some() { ring.born.fetch_add(1, SeqCst); }
            let mut n = 0; loop { std::thread::sleep(std::time::Duration::from_millis(250)); n += 1; if lost.load(SeqCst) || made.is_none() && n > 12 { break; } } // the headphones were pulled out: take whatever is there now
            drop(made); drop(tx); if mixer.is_none() { mixer = rx.recv_timeout(std::time::Duration::from_secs(2)).ok().or_else(|| Some(Box::new(Mixer::new(ring.clone(), 48000.0)))); } } }); }
    #[cfg(not(windows))] { let _ = ring; }
}

// ---- things that sound
#[derive(Clone, Copy, PartialEq, Debug)] enum Does { Goes(Live), /// drips somewhere here: fall and depth are found when the first drop falls
    Drips, Now(Happens) }
#[derive(Clone, Copy, PartialEq, Debug)] enum Happens { Tick, Creak, Iron, Slap, Groan, Chain, Bird, Frog, Chirps, Frond, Scurry, Ping, Far }
struct Emitter { id: u32, pos: Vec3, does: Does, gain: f32, /// how far it is worth asking about
    reach: f32, r: Rng, next: f32, slot: Option<u8>, way: Way, via: Option<Vec3>, asked: f32, fall: Option<(Vec3, f32, f32)>, kept: bool, beat: f32 }
/// how a sound gets here: where it seems to come from, what is left of it, what is left of its highs
#[derive(Clone, Copy, Debug)] struct Way { pos: Vec3, gain: f32, cut: f32 }
#[derive(Clone, Copy, Default)] struct Sector { dist: f32, w: f32, sky: bool, take: [f32; 3], known: bool }
/// what a place is like as a whole
struct Air0 { trim: f32, still: f32, hiss: f32, mains: f32, damp: f32, /// how eagerly drops fall where nothing in the plan says so: share of places five metres apart
    drips: f32 }
fn air_of(id: &str) -> Air0 { let a = |trim, still, hiss, mains, damp, drips| Air0 { trim, still, hiss, mains, damp, drips }; match id {
    "caverns" => a(2.6, 0.00042, 260.0, 50.0, 0.0, 0.36), "bunker" => a(1.9, 0.00060, 200.0, 50.0, 0.0, 0.10), "sewers" => a(1.7, 0.00070, 320.0, 50.0, 0.0, 0.30), "dark" => a(2.0, 0.00030, 150.0, 50.0, 0.03, 0.0), "aquarium" => a(1.7, 0.00120, 260.0, 60.0, 0.0, 0.04), "pools" => a(1.6, 0.00080, 380.0, 50.0, 0.0, 0.12), "beach" => a(1.0, 0.00100, 1500.0, 60.0, 0.0, 0.0), "rig" => a(0.8, 0.00200, 260.0, 60.0, 0.0, 0.0), _ => a(1.5, 0.0003, 300.0, 50.0, 0.0, 0.0) } }
fn dirs(i: usize) -> Vec3 { const D: [[f32; 3]; TAPS] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [-1., 0., 0.], [0., -1., 0.], [0., 0., -1.], [1., 1., 1.], [-1., 1., -1.], [1., -1., -1.], [-1., -1., 1.], [-1., 1., 1.], [1., 1., -1.], [1., -1., 1.], [-1., -1., -1.]]; Vec3::from(D[i]).normalize() }
fn gn(p: Vec3) -> f32 { // as in shaders/common.wgsl: the waves are heard where they are seen
    let i = p.floor(); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let (mx, my, mz) = (0x27d4eb2du32, 0x165667b1u32, 0x9e3779b1u32); let a = [k(i.x, mx), k(i.y, my), k(i.z, mz)]; let b = [a[0].wrapping_add(mx), a[1].wrapping_add(my), a[2].wrapping_add(mz)];
    let c = |x: usize, y: usize, z: usize| { let mut h = [a[0], b[0]][x] ^ [a[1], b[1]][y] ^ [a[2], b[2]][z]; h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d); h ^= h >> 13; (vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) * (2.0 / 1023.0) - 1.0).dot(f - vec3(x as f32, y as f32, z as f32)) };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let x = |y: usize, z: usize| l(c(0, y, z), c(1, y, z), u.x); 1.35 * l(l(x(0, 0), x(1, 0), u.y), l(x(0, 1), x(1, 1), u.y), u.z) }
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// one stretch of shore that is listened to: where its waves break, and how steep it is
struct Shore { x: f32, brk: Option<Vec3>, edge: Vec3, slot: [Option<u8>; 2], was: f32, burst: f32, amp: f32 }

pub struct Hearing {
    ring: Arc<Ring>, id: &'static str, air: Air0, born: u32, r: Rng, now: f32, busy: [f32; VOICES], pub muted: bool, volume: f32,
    sect: [Sector; TAPS], turn: usize, room: Option<Room>, said: f32, first: u32, es: Vec<Emitter>, key: (i32, i32, i32, usize), cursor: usize, shores: Vec<Shore>, sea: Option<(f32, f32)>, crumbs: Vec<Vec3>,
    // the body
    step: f32, side: bool, was: Option<Me>, still_for: f32, moving: bool, last_step: f32, effort: f32, breath: f32, inward: bool, brush: f32, ground: Ground, wade: f32, wading: Option<u8>, gust: f32,
    // what does not belong
    odd: f32, later: Vec<(f32, Late)>, glide: Vec<(u8, Vec3, Vec3, f32)>, echo: Option<(Way, i32)>, tail: Vec<Way>, pub log: Vec<String>, leaves: f32, /// milliseconds this took, the worst and the mean, for the log
    pub cost: [f32; 2] }
#[derive(Clone, Copy)] enum Late { Ev(Event, Way, f32), Step(Way, f32) }

impl Hearing {
    pub fn new() -> Hearing { let ring = Ring::new(); open(ring.clone()); Self::on(ring) }
    fn on(ring: Arc<Ring>) -> Hearing { Hearing { ring, id: "", air: air_of(""), born: 0, r: Rng::new(&[std::process::id(), 5]), now: 0.0, busy: [0.0; VOICES], muted: false, volume: 1.0, sect: [Sector::default(); TAPS], turn: 0, room: None, said: 0.0, first: 0, es: vec![], key: (0, 0, 0, 0), cursor: 0, shores: vec![], sea: None, crumbs: vec![], step: 0.0, side: false, was: None, still_for: 0.0, moving: false, last_step: 0.0, effort: 0.0, breath: 0.0, inward: true, brush: 0.0, ground: Ground::Concrete, wade: 0.0, wading: None, gust: 0.0, odd: 200.0, later: vec![], glide: vec![], echo: None, tail: vec![], log: vec![], leaves: 0.0, cost: [0.0; 2] } }
    /// a new place: everything that sounded fades
    pub fn enter(&mut self, id: &'static str) { self.ring.put(Msg::Hush); let v = (self.volume, self.muted, self.born, self.now + 0.5); let r = Rng::new(&[self.r.u(), 9]); let ring = self.ring.clone(); let busy = self.busy.map(|b| if b > self.now { self.now + 1.0 } else { 0.0 }); *self = Self::on(ring); self.busy = busy; self.r = r; (self.volume, self.muted, self.born, self.now) = v; self.id = id; self.air = air_of(id); self.odd = self.now + self.r.range(170.0, 420.0); self.ring.put(Msg::Still(self.air.still * self.air.trim, self.air.hiss)); self.loud(); }
    fn loud(&self) { self.ring.put(Msg::Loud(if self.muted { 0.0 } else { self.volume })); }
    pub fn mute(&mut self) { self.muted = !self.muted; self.loud(); }
    pub fn louder(&mut self, by: f32) { self.volume = (self.volume * 10f32.powf(by * 2.0 / 20.0)).clamp(0.03, 3.2); self.muted = false; self.loud(); }
    pub fn volume_db(&self) -> f32 { 20.0 * self.volume.log10() }

    // ---- voices
    fn slot(&mut self, secs: f32) -> Option<u8> { let i = (0..VOICES).find(|i| self.busy[*i] <= self.now)?; self.busy[i] = self.now + secs; Some(i as u8) }
    fn place(&self, w: &Way, me: Vec3, gain: f32) -> Place { let d = w.pos.distance(me); let big = self.room.map(|r| r.path).unwrap_or(10.0); Place { pos: w.pos, gain: w.gain * gain * self.air.trim, cut: w.cut, wet: w.gain * gain * self.air.trim / (1.0 + d / (big * 4.0 + 4.0)) } }
    fn once(&mut self, p: Patch, w: &Way, gain: f32, me: Vec3) -> Option<u8> { let mut p = p; p.wait += (w.pos.distance(me) / 343.0).min(1.0); let len = p.wait + if p.len.is_finite() { p.len } else { 10.0 }; let s = self.slot(len + 0.1)?; let at = self.place(w, me, gain); let seed = self.r.u(); if self.ring.put(Msg::Start(s, seed, p, at)) { Some(s) } else { None } }
    fn going(&mut self, p: Patch, w: &Way, gain: f32, me: Vec3) -> Option<u8> { if self.busy.iter().filter(|b| b.is_infinite()).count() >= 34 { return None; } let s = self.slot(f32::INFINITY)?; let at = self.place(w, me, gain); let seed = self.r.u(); if self.ring.put(Msg::Start(s, seed, p, at)) { Some(s) } else { self.busy[s as usize] = 0.0; None } }
    fn end(&mut self, s: u8, secs: f32) { self.ring.put(Msg::Stop(s, secs)); self.busy[s as usize] = self.now + secs + 0.1; }

    // ---- the way of a sound through the place
    fn way(&mut self, w: &World, eye: Vec3, pos: Vec3, via: &mut Option<Vec3>) -> Way {
        let (thick, gap) = w.between(eye, pos); if thick < 0.05 { *via = None; let soft = smooth(0.0, 0.14, gap); return Way { pos, gain: 0.72 + 0.28 * soft, cut: 6000.0 + 14000.0 * soft }; }
        if thick < 0.22 && !w.solid { *via = None; return Way { pos, gain: 0.55, cut: 2600.0 }; } // round a post or a trunk
        // through an opening: some point one can see that sees it too
        let ok = |c: Vec3| w.between(eye, c).0 < 0.05 && w.between(c, pos).0 < 0.05; let good = |c: Vec3| { let (a, b) = (c - eye, pos - c); let l = a.length() + b.length(); let bend = 1.0 - a.normalize_or(Vec3::X).dot(b.normalize_or(Vec3::X)); Way { pos: eye + a.normalize_or(Vec3::X) * l, gain: 0.72 / (1.0 + 0.9 * bend), cut: 7000.0 / (1.0 + 3.0 * bend) } };
        if let Some(c) = *via { if ok(c) { return good(c); } *via = None; } for _ in 0..2 { let n = self.crumbs.len(); let c = if n > 0 && self.r.chance(0.35) { self.crumbs[(self.r.u() as usize) % n] } else { let i = (self.r.u() as usize) % TAPS; let s = self.sect[i]; if !s.known || s.sky || s.dist < 1.2 { continue; } eye + dirs(i) * s.dist * self.r.range(0.35, 0.92) }; if ok(c) { *via = Some(c); return good(c); } }
        Way { pos, gain: if w.solid { 0.16 } else { 0.24 } / (1.0 + 1.6 * thick), cut: 420.0 / (1.0 + 1.1 * thick) } // only what comes through the wall itself
    }
    /// somewhere in the open that cannot be seen from here
    fn hidden(&mut self, w: &World, me: &Me, near: f32, far: f32) -> Option<Vec3> { for _ in 0..10 { let d = (self.r.dir2() + me.look * Vec3::Z * 0.6).normalize_or(Vec3::X); let p = me.eye + d * self.r.range(near, far) + Vec3::Y * self.r.range(-0.6, 0.4); if w.at(p).unwrap_or(-1.0) > 0.35 && w.between(me.eye, p).0 > 0.1 { return Some(p); } } None }

    // ---- the room
    fn look_round(&mut self, w: &World, eye: Vec3) {
        let i = self.turn % TAPS; self.turn += 1; let j = (vec3(self.r.f(), self.r.f(), self.r.f()) - 0.5) * 0.75; let d = (dirs(i) + j).normalize(); let far = 48.0; let met = w.ray(eye, d, far); let mix = if self.first < TAPS as u32 * 2 { 0.7 } else { 0.30 }; let s = &mut self.sect[i]; let k = if s.known { mix } else { 1.0 };
        let (sky, dist, slant, take, cut) = match met { Met::Sky => (true, 60.0, 1.0, [1.0; 3], 1000.0), Met::Wall { dist, slant, g } => { let t = g.takes(); (false, dist, slant, t, 9000.0 / (1.0 + 9.0 * t[2]) / (1.0 + dist * 0.02)) } };
        s.sky = sky; s.known = true; s.dist += (dist - s.dist) * k; let ww = (dist * dist / slant.max(0.3)).min(3000.0); s.w += (ww - s.w) * k; for b in 0..3 { s.take[b] += (take[b] - s.take[b]) * k; }
        self.ring.put(Msg::Wall(i as u8, if sky || dist > 40.0 { Tap { dir: d, dist: 40.0, gain: 0.0, cut } } else { Tap { dir: d, dist, gain: (1.0 - take[1]).sqrt() * 0.62, cut } })); self.first += 1;
        if self.now < self.said || self.first < TAPS as u32 { return; } self.said = self.now + 0.12;
        let n = self.sect.iter().filter(|s| !s.sky).count() as f32; let near = self.sect.iter().filter(|s| !s.sky).map(|s| s.dist).sum::<f32>() / n.max(1.0); let sa = TAU * 2.0 / TAPS as f32; let (mut v, mut sf, mut a) = (0.0f32, 0.0f32, [0.0f32; 3]); let mut tall = 0.0f32;
        for s in &self.sect { let d = if s.sky { near.clamp(3.0, 20.0) } else { s.dist.min(60.0) }; let q = if s.sky { d * d } else { s.w }; v += d * d * d / 3.0 * sa; sf += q * sa; for b in 0..3 { a[b] += q * sa * if s.sky { 1.0 } else { (s.take[b] + self.air.damp + 0.01).min(0.95) }; } tall = tall.max(d); }
        let shut = smooth(0.35, 0.85, n / TAPS as f32); let path = (4.0 * v / sf.max(0.1)).clamp(0.5, 45.0); let air = [0.0004, 0.0012, 0.0062]; let mut rt = [0.0; 3]; for b in 0..3 { let mean = (a[b] / sf).min(0.97); rt[b] = (0.161 * v / (-(1.0 - mean).ln() * sf + 4.0 * air[b] * v)).clamp(0.12, 8.0); }
        let level = (16.0 * PI / (a[1] / (1.0 - a[1] / sf).max(0.05)).max(4.0)).sqrt().min(1.0) * 0.8 * shut; let mut r = Room { path, rt, level };
        if self.leaves > 0.0 && shut < 0.5 { r = Room { path: 14.0, rt: [0.5, 0.8, 0.45], level: 0.045 * self.leaves.min(1.0) }; } // trunks and leaves give a little back
        let k = if self.first < TAPS as u32 * 3 { 1.0 } else { 0.22 }; let q = self.room.map(|o| { let m = |a: f32, b: f32| a + (b - a) * k; Room { path: m(o.path, r.path), rt: [m(o.rt[0], r.rt[0]), m(o.rt[1], r.rt[1]), m(o.rt[2], r.rt[2])], level: m(o.level, r.level) } }).unwrap_or(r); self.room = Some(q); self.ring.put(Msg::Room(q));
    }
    /// (the size of the room as heard, seconds of its echo, its strength), for the log
    pub fn room(&self) -> (f32, f32, f32) { self.room.map(|r| (r.path, r.rt[1], r.level)).unwrap_or_default() }

    // ---- what there is to hear hereabouts
    fn take_stock(&mut self, w: &World) {
        for e in &mut self.es { e.kept = false; } let mut found: Vec<(Vec3, Does, f32, f32, u32)> = vec![]; let m = self.air.mains; let id = self.id;
        for s in &w.plan.sounds { let v = match s.kind { "bulb hum" => (Does::Goes(Live::Hum(m)), 1.0, 9.0), "hum" => (Does::Goes(Live::Tube(m)), 1.6, 16.0), "drip" | "tap_drip" => (Does::Drips, if s.kind == "tap_drip" { 0.6 } else { 1.0 }, 30.0), "waterfall" | "fall" => (Does::Goes(Live::Fall(3.0)), 1.0, 90.0), "stream" => (Does::Goes(Live::Stream), 1.0, 40.0), "creak" => (Does::Now(Happens::Creak), 0.5, 22.0), "tick" => (Does::Now(Happens::Tick), 1.0, 14.0), "bubbles" => (Does::Goes(Live::Bubbles), 0.7, 14.0), "pump hum" => (Does::Goes(Live::Pump), 1.0, 26.0), "street_far" => (Does::Goes(Live::Street), 1.0, 26.0), "iron_tick" => (Does::Now(Happens::Iron), 0.8, 34.0), "deep water" => (Does::Goes(Live::Deep), 1.0, 40.0), "wind" => (if id == "bunker" { Does::Goes(Live::Vent) } else { Does::Goes(Live::Leaves) }, 1.0, 34.0), "wind in steel" => (Does::Goes(Live::Wind), 1.2, 60.0), "insects" => (if s.seed % 3 == 1 { Does::Goes(Live::Cicada) } else { Does::Goes(Live::Cricket) }, 0.5, 60.0), _ => continue }; found.push((s.pos, v.0, v.1, v.2, s.seed));
            match (s.kind, id) { ("heavy sea", _) => {} ("wind in steel", _) => { let k = s.seed; let q = |i: u32| (hash(&[k, i]) % 1000) as f32 / 1000.0; for i in 0..5 { found.push((s.pos + vec3(q(i) * 36.0 - 18.0, 1.1 + 5.0 * q(i + 20), q(i + 40) * 36.0 - 18.0), Does::Goes(Live::Rail([52.0, 88.0, 131.0, 240.0, 410.0][i as usize] * (0.85 + 0.3 * q(i + 60)))), 1.0, 30.0, k ^ i)); } found.push((s.pos - Vec3::Y * 1.5, Does::Now(Happens::Groan), 1.0, 60.0, k)); found.push((s.pos + vec3(q(7) * 20.0 - 10.0, 4.0, q(8) * 20.0 - 10.0), Does::Now(Happens::Chain), 0.7, 40.0, k)); if k % 2 == 0 { found.push((s.pos + vec3(q(9) * 16.0 - 8.0, 1.2, q(10) * 16.0 - 8.0), Does::Goes(Live::Generator), 0.8, 70.0, k)); } } _ => {} } }
        for l in &w.plan.lights { if l.kind > 1 || l.color.max_element() <= 0.01 { continue; } let k = hash(&[l.pos.x.to_bits(), l.pos.z.to_bits()]); match id { "rig" => found.push((l.pos, if l.color.x > l.color.z * 1.6 { Does::Goes(Live::Hum(m)) } else { Does::Goes(Live::Tube(m)) }, if k % 5 == 0 { 2.2 } else { 0.8 }, 9.0, k)), "aquarium" => if k % 3 == 0 { found.push((l.pos, Does::Goes(Live::Tube(m)), 0.5, 7.0, k)) }, "pools" => if k % 2 == 0 { found.push((l.pos, Does::Goes(Live::Tube(m)), 0.7, 10.0, k)) }, _ => {} } if id == "aquarium" && k % 7 == 1 { found.push((l.pos, Does::Now(Happens::Ping), 1.0, 12.0, k)); } }
        for q in &w.plan.alive { match (id, q.kind) { ("caverns", 0) | ("sewers", 0) => for e in found.iter_mut().filter(|e| matches!(e.1, Does::Goes(Live::Fall(_))) && (e.0 - q.pos).length() < q.size.y * 2.0 + 3.0) { e.1 = Does::Goes(Live::Fall(q.size.y)); }, ("aquarium", 14) => found.push((q.pos, Does::Drips, 0.8, 20.0, q.seed)), ("beach", 1) => for e in found.iter_mut().filter(|e| matches!(e.1, Does::Goes(Live::Fall(_))) && (e.0 - q.pos).length() < 12.0) { e.1 = Does::Goes(Live::Fall(q.par.x)); }, _ => {} } }
        if id == "aquarium" { for p in w.plan.panes.iter() { let k = hash(&[p.c.x.to_bits(), p.c.z.to_bits()]); if p.x.length() * p.y.length() > 0.9 && k % 3 == 0 { found.push((p.c + Vec3::Y * p.y.length() * 0.8, Does::Goes(Live::Filter), 0.55 + 0.25 * p.x.length().min(4.0) / 4.0, 16.0, k)); } } }
        if id == "beach" { let mut n = 0; for t in w.plan.tufts.iter().step_by(23) { if !matches!(t.kind, 1 | 4 | 5 | 13) || t.pos.y < 2.2 { continue; } n += 1; if n % 5 != 0 { continue; } let k = t.seed; found.push((t.pos, if t.kind == 1 && k % 3 == 0 { Does::Now(Happens::Frond) } else { Does::Goes(Live::Leaves) }, 1.0, 26.0, k)); } for s in w.plan.sounds.iter().filter(|s| s.kind == "insects") { let k = s.seed; found.push((s.pos + Vec3::Y * 14.0, Does::Now(Happens::Bird), 1.0, 75.0, k)); found.push((s.pos - Vec3::Y * 0.7, if k % 2 == 0 { Does::Now(Happens::Frog) } else { Does::Now(Happens::Chirps) }, 0.8, 45.0, k ^ 3)); } }
        let mut waters: Vec<&Water> = w.plan.waters.iter().filter(|q| q.flow <= 1.0 && q.hi.x - q.lo.x < 200.0).collect(); waters.sort_by_key(|q| hash(&[q.lo.x.to_bits(), q.lo.z.to_bits()])); let every = match id { "sewers" => 1, "caverns" => 2, _ => 3 }; let mut taken: Vec<Vec3> = vec![];
        for q in waters.iter() { let k = hash(&[q.lo.x.to_bits(), q.lo.z.to_bits(), 3]); if k % every != 0 { continue; } let c = vec3((q.lo.x + q.hi.x) * 0.5, q.level + 0.05, (q.lo.z + q.hi.z) * 0.5); let gap = if id == "sewers" { 9.0 } else { 5.0 }; if taken.iter().any(|t| t.distance_squared(c) < gap * gap) || w.at(c + Vec3::Y * 0.2).unwrap_or(-1.0) < 0.05 { continue; } let v = match id { "sewers" => (Does::Goes(Live::Stream), 0.55 + 0.45 * (k % 97) as f32 / 97.0, 24.0), "pools" | "aquarium" | "caverns" => (Does::Now(Happens::Slap), 0.6, 18.0), "beach" => continue, _ => continue }; taken.push(c); found.push((c, v.0, v.1, v.2, k)); }
        if id == "pools" { for (p, k) in sites(911, 6.5, &Aabb::around(w_mid(w), vec3(34.0, 1.0, 34.0))) { let c = vec3(p.x, 0.06, p.z); if w.at(c + Vec3::Y * 0.1).unwrap_or(-1.0) > 0.08 && w.at(c - Vec3::Y * 0.12).unwrap_or(-1.0) > 0.04 { found.push((c, if k % 3 == 0 { Does::Goes(Live::Lap) } else { Does::Now(Happens::Slap) }, 0.8, 22.0, k)); } } }
        if self.air.drips > 0.0 { let mid = w_mid(w); for (p, k) in sites(407, 4.2, &Aabb::around(mid, vec3(26.0, 1.0, 26.0))) { if (hash(&[k, 8]) % 1000) as f32 / 1000.0 < self.air.drips { found.push((vec3(p.x, f32::NAN, p.z), Does::Drips, 0.7 + 0.5 * (k % 100) as f32 / 100.0, 24.0, k)); } } }
        match id { "sewers" => for s in w.plan.sounds.iter().take(6) { found.push((s.pos, Does::Now(Happens::Scurry), 0.8, 30.0, s.seed ^ 77)); }, "bunker" => for s in w.plan.sounds.iter().filter(|s| s.kind == "bulb hum" && s.seed % 5 == 0).take(5) { found.push((s.pos + Vec3::Y, Does::Goes(Live::Vent), 0.8, 30.0, s.seed ^ 5)); found.push((s.pos, Does::Now(Happens::Far), 0.8, 70.0, s.seed ^ 6)); }, "dark" => for s in w.plan.sounds.iter().filter(|s| s.kind == "creak").take(6) { found.push((s.pos - Vec3::Y * 1.1, Does::Now(Happens::Far), 0.5, 40.0, s.seed ^ 6)); }, _ => {} }
        for (pos, does, gain, reach, seed) in found { let id = hash(&[pos.x.to_bits(), pos.z.to_bits(), seed, match does { Does::Goes(_) => 1, Does::Drips => 2, Does::Now(h) => 3 + h as u32 }]); if let Some(e) = self.es.iter_mut().find(|e| e.id == id) { e.kept = true; e.gain = gain; continue; } let mut r = Rng::new(&[id, 3]); let next = self.now + r.range(0.5, 12.0); let beat = 1.1 * (r.f() * 2.8).exp(); self.es.push(Emitter { id, pos, does, gain, reach, r, next, slot: None, way: Way { pos, gain: 0.0, cut: 300.0 }, via: None, asked: 0.0, fall: None, kept: true, beat }); }
        let gone: Vec<u8> = self.es.iter().filter(|e| !e.kept).filter_map(|e| e.slot).collect(); for s in gone { self.end(s, 1.2); } self.es.retain(|e| e.kept);
        self.sea = w.plan.waters.iter().find(|q| q.flow > 1.0).map(|q| (q.level, (q.flow - 1.0) * 0.45)); let n = w.plan.tufts.iter().filter(|t| t.pos.distance(w_mid(w)) < 14.0).count(); self.leaves = n as f32 / 260.0;
    }

    pub fn tick(&mut self, scene: &dyn Scene, plan: &Plan, grid: &Grid, solid: bool, me: &Me, time: f32, dt: f32) {
        let t0 = std::time::Instant::now(); self.now += dt; let w = World { scene, plan, grid, solid }; let born = self.ring.born.load(Relaxed);
        if born != self.born { self.born = born; self.busy = [0.0; VOICES]; for e in &mut self.es { e.slot = None; } for s in &mut self.shores { s.slot = [None; 2]; } self.wading = None; self.glide.clear(); self.loud(); self.ring.put(Msg::Still(self.air.still * self.air.trim, self.air.hiss)); }
        self.ring.put(Msg::Head(me.eye, me.look)); let key = (grid.org[0], grid.org[1], grid.org[2], plan.prims.len()); if key != self.key { self.key = key; self.take_stock(&w); self.shores.clear_far(&mut self.busy, &self.ring, self.now, me.eye); }
        self.look_round(&w, me.eye); if self.crumbs.last().map(|c| c.distance(me.eye) > 2.6).unwrap_or(true) { self.crumbs.push(me.eye); if self.crumbs.len() > 40 { self.crumbs.remove(0); } }
        self.body(&w, me, dt); if !self.es.is_empty() { let n = self.es.len(); let t1 = std::time::Instant::now(); let mut asked = 0; for _ in 0..n.min(140) { self.cursor = (self.cursor + 1) % n; if self.tend(&w, me, self.cursor) { asked += 1; if asked >= 2 && t1.elapsed().as_micros() > 60 { break; } } } }
        if self.sea.is_some() { self.shore(&w, me, time, dt); } self.odd_things(&w, me); let ms = t0.elapsed().as_secs_f32() * 1000.0; self.cost[0] = (self.cost[0] * 0.999).max(ms); self.cost[1] += (ms - self.cost[1]) * 0.01;
        let now = self.now; let mut due = vec![]; self.later.retain(|q| if q.0 <= now { due.push(q.1); false } else { true }); for q in due { match q { Late::Ev(e, w, g) => { let p = event(e, &mut self.r); self.once(p, &w, g, me.eye); } Late::Step(w, g) => { let gr = self.ground; for (part, wait) in [(Part::Heel, 0.0), (Part::Ball, 0.11)] { let mut p = step(gr, part, 0.8, 0.0, &mut self.r); p.wait += wait; self.once(p, &w, g, me.eye); } } } }
        let gl = std::mem::take(&mut self.glide); for (s, p, v, until) in gl { if now < until { let p2 = p + v * dt; let at = self.place(&Way { pos: p2, gain: 0.8, cut: 9000.0 }, me.eye, 1.0); self.ring.put(Msg::Move(s, at)); self.glide.push((s, p2, v, until)); } }
        self.was = Some(*me);
    }

    /// looks after one emitter; true if it had to ask the field
    fn tend(&mut self, w: &World, me: &Me, i: usize) -> bool {
        let now = self.now; let eye = me.eye; let mut e = std::mem::replace(&mut self.es[i], Emitter { id: 0, pos: Vec3::ZERO, does: Does::Drips, gain: 0.0, reach: 0.0, r: Rng::new(&[1]), next: 0.0, slot: None, way: Way { pos: Vec3::ZERO, gain: 0.0, cut: 0.0 }, via: None, asked: 0.0, fall: None, kept: true, beat: 1.0 }); let mut asked = false;
        let at = if e.pos.y.is_nan() { vec3(e.pos.x, eye.y, e.pos.z) } else { e.pos }; let d = at.distance(eye); let near = d < e.reach * if e.slot.is_some() { 1.12 } else { 1.0 };
        match e.does {
            Does::Goes(k) => { if !near { if let Some(s) = e.slot.take() { self.end(s, 1.5); } } else if now >= e.asked { asked = true; e.way = self.way(w, eye, e.pos, &mut e.via); e.asked = now + 0.12 + d * 0.012; let edge = smooth(e.reach, e.reach * 0.6, d); let g = e.gain * edge; let heard = e.way.gain * g / d.max(1.0); match e.slot { None => if heard > 0.004 { let mut r = Rng::new(&[e.id, 11]); let p = live(k, &mut r); e.slot = self.going(p, &e.way, g, eye); }, Some(s) => { let p = self.place(&e.way, eye, g); self.ring.put(Msg::Move(s, p)); if matches!(k, Live::Cicada | Live::Cricket) { let v = (noise(vec3(now * 0.071, 0.5, 0.5), e.id) * 1.9 + 0.35).clamp(0.0, 1.0); self.ring.put(Msg::Hands(s, [v * v, 1.0, 1.0, 1.0])); } if matches!(k, Live::Leaves | Live::Rail(_) | Live::Wind) { let g = self.wind(now, e.pos); self.ring.put(Msg::Hands(s, [0.25 + 1.1 * g, 0.75 + 0.45 * g, 0.4 + 1.2 * g, 0.3 + 1.7 * g])); } if heard < 0.0015 { self.end(s, 1.0); e.slot = None; } } } } }
            Does::Drips => if near && now >= e.next { if e.fall.is_none() { asked = true; let o = at; if w.at(o).unwrap_or(-1.0) < 0.10 { e.next = now + 7.0; self.es[i] = e; return true; } let top = w.roof(o, 16.0); let low = w.floor(o, 16.0); match (top, low) { (Some(t), Some(b)) if t - b > 0.4 => { let water = w.water(vec3(o.x, b, o.z)).map(|q| q.level).filter(|l| *l > b && *l < t); let y = water.unwrap_or(b); e.fall = Some((vec3(o.x, y, o.z), t - y, water.map(|l| l - b).unwrap_or(0.0))); } _ => { e.next = now + 9.0; self.es[i] = e; return true; } } }
                let (p, h, deep) = e.fall.unwrap(); asked = true; e.way = self.way(w, eye, p + Vec3::Y * 0.05, &mut e.via); let mut size = Rng::new(&[e.id, 4]).range(0.7, 1.5); if e.r.chance(0.12) { size *= 0.6; } let q = drip(h, deep, size, &mut e.r); self.once(q, &e.way, e.gain, eye); if e.r.chance(0.10) { let mut q = drip(h * 0.5, deep, size * 0.5, &mut e.r); q.wait += e.r.range(0.05, 0.16); self.once(q, &e.way, e.gain * 0.6, eye); }
                // a drop leaves when it is heavy enough: nearly even, never quite; and the seep behind it comes and goes over minutes
                let slow = 2f32.powf(1.3 * noise(vec3(now * 0.013, 0.5, 0.5), e.id)); e.next = now + (e.beat * slow * (1.0 + 0.05 * (e.r.f() - 0.5))).max(0.22); if e.r.chance(0.02) { e.next += e.r.range(3.0, 20.0); } },
            Does::Now(h) => if now >= e.next { if !near { e.next = now + e.r.range(1.0, 5.0); } else { asked = true; let wait = |e: &mut Emitter, a: f32| a * (0.15 - (1.0 - e.r.f() * 0.999).ln()); let mut pos = e.pos; if h == Happens::Slap { if let Some(q) = w.water(pos) { pos.y = q.level; } } e.way = self.way(w, eye, pos, &mut e.via); let g = e.gain; let way = e.way; let (ev, g, next) = match h {
                Happens::Tick => (Event::Tick, g, 1.0 + 0.004 * (e.r.f() - 0.5)), Happens::Creak => (if e.r.chance(0.5) { Event::Creak } else { Event::Settle }, g * e.r.range(0.3, 1.0), wait(&mut e, 34.0)), Happens::Iron => { let n = e.r.int(1, 4); let mut t = 0.0; for _ in 1..n { t += e.r.range(0.3, 2.4); self.later.push((now + t, Late::Ev(Event::Iron, way, g * e.r.range(0.2, 0.8)))); } (Event::Iron, g, wait(&mut e, 26.0)) }
                Happens::Slap => (Event::Slap(e.r.range(0.8, 2.2)), g * e.r.range(0.35, 1.0), wait(&mut e, 5.5)), Happens::Groan => (Event::Groan(e.r.range(0.7, 1.9)), g * e.r.range(0.4, 1.0), wait(&mut e, 23.0)), Happens::Chain => (Event::Chain, g * (0.3 + self.wind(now, pos)), wait(&mut e, 13.0)),
                Happens::Bird => { let f = e.r.int(1, 5); let mut t = 0.0; for _ in 1..f { t += e.r.range(0.16, 0.7); self.later.push((now + t, Late::Ev(Event::Whistle, way, g * e.r.range(0.4, 1.0)))); } (Event::Whistle, g, wait(&mut e, 38.0)) } Happens::Frog => { let f = e.r.int(1, 6); let mut t = 0.0; for _ in 1..f { t += e.r.range(0.45, 1.2); self.later.push((now + t, Late::Ev(Event::Frog, way, g * e.r.range(0.6, 1.0)))); } (Event::Frog, g, wait(&mut e, 27.0)) } Happens::Chirps => (Event::Chirps, g * 0.7, wait(&mut e, 16.0)),
                Happens::Frond => (Event::Frond, g * self.wind(now, pos), wait(&mut e, 15.0)), Happens::Scurry => { let p = event(Event::Scurry, &mut e.r); let v = e.r.dir2() * e.r.range(1.2, 2.6); let until = now + p.len; if let Some(s) = self.once(p, &way, g, eye) { if way.cut > 5000.0 { self.glide.push((s, way.pos, v, until)); } } e.next = now + wait(&mut e, 48.0); self.es[i] = e; return true; } Happens::Ping => (Event::Ping, g, wait(&mut e, 21.0)), Happens::Far => { let k = *e.r.pick(&[Event::Door, Event::Settle, Event::Drop, Event::Settle]); (k, g * e.r.range(0.15, 0.5), wait(&mut e, 110.0)) } };
                let p = event(ev, &mut e.r); self.once(p, &way, g, eye); e.next = now + next; if h == Happens::Tick { e.next = now + (next - (now - e.next).min(0.5)).max(0.3); } } }
        }
        self.es[i] = e; asked
    }
    /// the same gust reaches one place after another
    fn wind(&self, now: f32, p: Vec3) -> f32 { let s = p.x * 0.94 + p.z * 0.34; let t = now - s / 7.0; (0.5 + 0.62 * noise(vec3(t * 0.097, p.x * 0.01, p.z * 0.01), 71) + 0.33 * noise(vec3(t * 0.31, 3.3, p.x * 0.03), 72)).clamp(0.0, 1.3) }

    // ---- the sea
    fn shore(&mut self, w: &World, me: &Me, time: f32, dt: f32) {
        let Some((level, amp)) = self.sea else { return }; let eye = me.eye; if amp > 0.5 || level < eye.y - 9.0 { // nothing but water far below: its roar all round, and the swell among the legs
            for k in 0..5 { let a = k as f32 * 2.4 + 0.7; let r = if k < 2 { 16.0 } else { 30.0 }; let p = vec3(eye.x + a.cos() * r, level, eye.z + a.sin() * r); if self.shores.len() <= k { self.shores.push(Shore { x: a, brk: None, edge: p, slot: [None; 2], was: 0.0, burst: 0.0, amp }); let mut rr = Rng::new(&[k as u32, 61]); let q = live(if k < 2 { Live::Legs } else { Live::Sea }, &mut rr); let way = Way { pos: p, gain: 1.0, cut: 5000.0 }; let s = self.going(q, &way, 1.0, eye); self.shores[k].slot[0] = s; }
                if (self.turn + k * 5) % 24 == 0 { let (th, _) = w.between(eye, eye + (p - eye) * 0.55); let g = if th < 0.05 { 1.0 } else { 0.62 }; let way = Way { pos: p, gain: g, cut: if th < 0.05 { 6000.0 } else { 1500.0 } }; if let Some(s) = self.shores[k].slot[0] { let at = self.place(&way, eye, 1.0); self.ring.put(Msg::Move(s, at)); } } } return; }
        const STEP: f32 = 13.0; let i0 = (eye.x / STEP).floor(); if self.turn % 9 == 0 { for k in -2..=3 { let i = i0 + k as f32; let x = (i + 0.37 + 0.5 * noise(vec3(i * 0.71, 0.3, 0.1), 5)) * STEP; if self.shores.iter().any(|s| (s.x - x).abs() < 1.0) { continue; }
            // walk down the sand to where the ground lies 1.2 m under the sea
            let mut z = eye.z + 24.0; let (mut edge, mut brk) = (None, None); while z > eye.z - 66.0 { let y = w.floor(vec3(x, level + 3.2, z), 6.5); let y = y.unwrap_or(level - 3.0); if y < level && edge.is_none() { edge = Some(vec3(x, level, z)); } if y < level - 1.15 { if edge.is_some() { brk = Some(vec3(x, level, z)); } break; } z -= 1.5; }
            if let (Some(e), Some(b)) = (edge, brk) { self.shores.push(Shore { x, brk: Some(b), edge: e, slot: [None; 2], was: 0.0, burst: 0.0, amp }); } else { self.shores.push(Shore { x, brk: None, edge: Vec3::ZERO, slot: [None; 2], was: 0.0, burst: 0.0, amp }); } break; } }
        let mut all = std::mem::take(&mut self.shores); for (n, s) in all.iter_mut().enumerate() { let Some(b) = s.brk else { continue }; if (s.x - eye.x).abs() > STEP * 3.6 { for q in &mut s.slot { if let Some(v) = q.take() { self.end(v, 1.0); } } continue; }
            // the phase of the breaker here, as the shader has it
            let k = time / 7.3 + 0.55 * gn(vec3(b.x * 0.05, b.z * 0.05, 3.0)) + 0.14 * gn(vec3(b.x * 0.19, b.z * 0.19, 5.0)); let ph = ((1.15f32 + 0.6).sqrt() * 2.1 + k).rem_euclid(1.0); if ph < s.was - 0.5 { s.amp = 0.55 + 0.9 * (hash(&[(k * 0.999) as i32 as u32, n as u32, s.x as i32 as u32]) % 1000) as f32 / 1000.0; } s.was = ph;
            let hit = if ph > 0.88 { smooth(0.88, 0.99, ph) * 0.55 } else { (-(ph) * 4.8).exp() }; let ke = time / 7.3 + 0.55 * gn(vec3(s.edge.x * 0.05, s.edge.z * 0.05, 3.0)) + 0.14 * gn(vec3(s.edge.x * 0.19, s.edge.z * 0.19, 5.0)); let s0 = (1.627 + ke).rem_euclid(1.0); let up = smooth(0.0, 0.10, s0) * (1.0 - smooth(0.12, 0.34, s0)); let back = smooth(0.26, 0.5, s0) * (1.0 - smooth(0.6, 0.97, s0)); s.burst += (hit - s.burst) * (1.0 - (-dt / 0.05).exp());
            let a = amp / 0.25 * s.amp; for (j, p) in [(0, b), (1, s.edge)] { if s.slot[j].is_none() { let mut r = Rng::new(&[n as u32, j as u32, s.x as i32 as u32]); let q = live(if j == 0 { Live::Surf } else { Live::Wash }, &mut r); let way = Way { pos: p + Vec3::Y * 0.3, gain: 1.0, cut: 14000.0 }; s.slot[j] = self.going(q, &way, 1.0, eye); }
                if let Some(v) = s.slot[j] { if j == 0 { self.ring.put(Msg::Hands(v, [(0.10 + 0.95 * s.burst) * a, 0.55 + 0.75 * s.burst, 0.35 + 0.9 * s.burst, 0.3 + s.burst])); } else { self.ring.put(Msg::Hands(v, [(0.06 + 0.95 * up + 0.55 * back) * a, 0.75 + 0.4 * up - 0.1 * back, 0.6 + 0.6 * up, 0.25 + up + 0.8 * back])); } if (self.turn + n * 7 + j * 3) % 20 == 0 { let (th, _) = w.between(eye, p + Vec3::Y * 0.6); let c = if th < 0.05 { 14000.0 } else { 2600.0 / (1.0 + th) }; let at = self.place(&Way { pos: p + Vec3::Y * 0.3, gain: if th < 0.05 { 1.0 } else { 0.55 }, cut: c }, eye, 1.0); self.ring.put(Msg::Move(v, at)); } } } }
        all.append(&mut self.shores); self.shores = all;
        // and beyond them the whole sea
    }

    // ---- the body
    fn body(&mut self, w: &World, me: &Me, dt: f32) {
        let Some(was) = self.was else { return }; let run = vec2(me.vel.x, me.vel.z).length(); let crawl = me.high < 0.80; let right = vec3(me.yaw.cos(), 0.0, -me.yaw.sin()); let ahead = vec3(-me.yaw.sin(), 0.0, -me.yaw.cos()); let own = |p: Vec3| Way { pos: p, gain: 1.0, cut: 2e4 }; let k = 1.0 / self.air.trim; // the body is as loud as it is, whatever the place
        self.last_step += dt; let phase = (me.stride * 4.3 + PI * 0.5) / TAU; let hit = phase.floor() != self.step && !me.fall && run > 0.12; let mut stepped = hit && self.last_step > 0.20; if phase.floor() != self.step { self.step = phase.floor(); self.side = (me.stride * 2.15).sin() > 0.0; }
        let halt = self.moving && run < 0.35 && !me.fall; if run > 0.9 { self.moving = true; } else if halt { self.moving = false; stepped = true; self.side = !self.side; } self.still_for = if run < 0.2 { self.still_for + dt } else { 0.0 };
        let landed = was.fall && !me.fall && me.dip > 0.02;
        if stepped || landed { self.last_step = 0.0; let s = if self.side { 0.09 } else { -0.09 }; let foot = me.feet + right * s + ahead * if crawl { 0.32 } else { 0.10 }; let o = foot + Vec3::Y * 0.25; let y = w.floor(o, 1.1).unwrap_or(foot.y); let g = w.mat(vec3(foot.x, y - 0.012, foot.z)); let mut wade = w.water(vec3(foot.x, y + 0.02, foot.z)).map(|q| q.level - y).unwrap_or(0.0).max(0.0); if let Some((l, amp)) = self.sea { if y < l + amp * 0.8 && wade < amp { wade = (l + amp * 0.35 - y).max(0.0); } }
            self.ground = g; self.wade = wade; let at = vec3(foot.x, y + 0.03, foot.z); let force = if landed { 1.0 + me.dip * 6.0 } else if halt { 0.42 } else { (0.38 + 0.62 * (run / 3.0).min(1.0) + 0.42 * ((run - 3.0) / 1.6).clamp(0.0, 1.3)) * if crawl { 0.7 } else { 1.0 } }; let away = w.water(me.eye).is_none(); let _ = away;
            let mut parts: Vec<(Part, f32, f32, Vec3)> = vec![]; if landed { let o = right * s * 2.0; parts.push((Part::Land, 0.0, force, Vec3::ZERO)); parts.push((Part::Land, self.r.range(0.012, 0.05), force * 0.75, -o)); parts.push((Part::Scuff, 0.05, force * 0.8, Vec3::ZERO)); } else if crawl { parts.push((Part::Hand, 0.0, 1.0, Vec3::ZERO)); parts.push((Part::Knee, self.r.range(0.14, 0.24), 0.8, -ahead * 0.55 - right * s * 2.0)); parts.push((Part::Scuff, self.r.range(0.18, 0.3), 1.0, -ahead * 0.7 - right * s * 2.0)); } else { let gap = (0.125 / (run / 2.4).max(0.75)) * self.r.range(0.8, 1.25); if run > 4.0 { parts.push((Part::Ball, 0.0, force * 1.7, ahead * 0.05)); parts.push((Part::Heel, 0.02, force * 0.35, Vec3::ZERO)); } else { parts.push((Part::Heel, 0.0, force, Vec3::ZERO)); parts.push((Part::Ball, gap, force, ahead * 0.17)); } if self.r.chance(0.75) { parts.push((Part::Scuff, gap + self.r.range(0.10, 0.24), force, ahead * 0.12)); } }
            for (p, t, f, o) in parts { let mut q = step(g, p, f, wade, &mut self.r); q.wait += t; self.once(q, &own(at + o), k, me.eye); }
            if wade > 0.015 { let f = force; let q = splash(wade, f, false, &mut self.r); self.once(q, &own(vec3(at.x, y + wade, at.z)), k, me.eye); let mut q = splash(wade, f, true, &mut self.r); q.wait += self.r.range(0.20, 0.34); self.once(q, &own(vec3(at.x, y + wade, at.z) + ahead * 0.2), k * 0.8, me.eye); }
            if run > 3.4 || crawl || landed || self.r.chance(0.35) { let q = event(Event::Cloth, &mut self.r); let g = if run > 3.4 || landed { 1.0 } else { 0.55 }; self.once(q, &own(me.eye - Vec3::Y * 0.5 * me.high), k * g, me.eye); }
            // someone who walks when you walk
            if let Some((way, n)) = self.echo { self.later.push((self.now + self.r.range(0.34, 0.44), Late::Step(way, 1.0))); self.echo = if n > 1 { Some((way, n - 1)) } else { None }; if halt { self.later.push((self.now + self.r.range(0.62, 0.9), Late::Step(way, 0.8))); self.echo = None; } } }
        // breath: work done and paid back
        let want = if run > 4.0 { 1.0 } else if crawl && run > 0.2 { 0.55 } else { 0.0 }; self.effort += (want - self.effort) * (1.0 - (-dt / if want > self.effort { 9.0 } else { 14.0 }).exp()); self.breath -= dt; if self.breath <= 0.0 && self.effort > 0.16 { let e = self.effort; self.breath = 1.75 - 0.95 * e + self.r.range(-0.08, 0.1); self.inward = !self.inward; let mut q = event(if self.inward { Event::BreathIn } else { Event::BreathOut }, &mut self.r); let f = 0.8 + 0.5 * (1.0 - e); for a in &mut q.air { a.env.a *= f; a.env.h *= f; a.env.d *= f; } self.once(q, &own(me.eye + me.look * vec3(0.0, -0.08, -0.13)), k * 0.35 * smooth(0.1, 0.9, e), me.eye); }
        // a sleeve along the wall
        if run > 0.5 { for s in [-1.0, 1.0] { let p = me.eye + right * s * 0.20 - Vec3::Y * 0.42 * me.high.min(1.2); if w.at(p).map(|d| d < 0.13).unwrap_or(false) { self.brush -= run * dt; if self.brush <= 0.0 { self.brush = self.r.range(0.3, 1.3); let g = w.mat(p + right * s * 0.12); let q = event(Event::Brush(g), &mut self.r); self.once(q, &own(p), k, me.eye); } } } }
        // deep in water it goes on washing about the legs
        let on = self.wade > 0.22 && run > 0.4 && self.last_step < 1.0; if on && self.wading.is_none() { let q = live(Live::Wash, &mut self.r); self.wading = self.going(q, &own(me.feet + Vec3::Y * self.wade), k * 0.0, me.eye); } if let Some(s) = self.wading { let g = if on { (run / 3.0).min(1.2) * self.wade.min(0.8) } else { 0.0 }; let p = self.place(&own(me.feet + Vec3::Y * self.wade), me.eye, k * g); self.ring.put(Msg::Move(s, p)); if self.still_for > 2.0 { self.end(s, 0.5); self.wading = None; } }
    }

    // ---- once in some minutes, something that has no business here. Never explained, never where one can see it
    fn odd_things(&mut self, w: &World, me: &Me) {
        if self.now < self.odd || me.fall { return; } let Some(p) = self.hidden(w, me, 7.0, 26.0) else { self.odd = self.now + 4.0; return }; self.odd = self.now + self.r.range(230.0, 560.0); let mut via = None; let mut way = self.way(w, me.eye, p, &mut via); for _ in 0..6 { if via.is_some() { break; } way = self.way(w, me.eye, p, &mut via); }
        way.gain = way.gain.max(0.10); way.cut = way.cut.clamp(330.0, 1500.0); let far = 0.75; let k = self.r.u() % 10; let n = self.now; let name = match k {
            0 => { let q = event(Event::Bell, &mut self.r); let mut u = way; u.cut = 520.0; u.pos = me.eye + (way.pos - me.eye).normalize_or(Vec3::X) * 34.0; self.once(q, &u, far * 1.6, me.eye); "a school bell" } 1 => { let q = event(Event::Cup, &mut self.r); way.cut = 2400.0; self.once(q, &way, far, me.eye); let mut q = event(Event::Saucer, &mut self.r); q.wait += self.r.range(0.05, 0.09); self.once(q, &way, far, me.eye); "a cup set down" }
            2 => { let q = event(Event::Bolt, &mut self.r); self.once(q, &way, far * 0.6, me.eye); self.later.push((n + self.r.range(0.7, 1.4), Late::Ev(Event::Door, way, far))); "a door two rooms on" } 3 | 4 | 5 => { way.gain = 0.55; way.cut = 1900.0; let c = self.r.int(5, 9); self.echo = Some((way, c)); "steps that keep yours" } 6 => { let q = event(Event::Scrape, &mut self.r); self.once(q, &way, far, me.eye); "a chair" }
            7 => { let q = event(Event::Train, &mut self.r); let mut u = way; u.cut = 140.0; self.once(q, &u, 1.3, me.eye); "a train" } 8 => { let mut t = 0.0; let mut gap = 0.66; let mut g = 1.0; for _ in 0..9 { self.later.push((n + t, Late::Ev(Event::Ball(g), way, far))); t += gap; gap *= 0.83; g *= 0.8; } "a ball let fall" } _ => { let q = event(Event::Murmur, &mut self.r); way.cut = 700.0; self.once(q, &way, far, me.eye); "voices" } };
        self.log.push(format!("{:.0} s: {name}, {:.0} m away, through {}", self.now, way.pos.distance(me.eye), if via.is_some() { "an opening" } else { "the wall" }));
    }
    #[cfg(test)] fn mixer(ring: Arc<Ring>) -> Mixer { Mixer::new(ring, 48000.0) }
}
fn w_mid(w: &World) -> Vec3 { let g = w.grid; vec3(g.org[0] as f32 * 2.0 + g.dim[0] as f32, g.org[1] as f32 * 2.0 + g.dim[1] as f32, g.org[2] as f32 * 2.0 + g.dim[2] as f32) }
trait Clear { fn clear_far(&mut self, busy: &mut [f32; VOICES], ring: &Ring, now: f32, eye: Vec3); }
impl Clear for Vec<Shore> { /// stretches of shore that could not be known before are asked for again; far ones are let go
    fn clear_far(&mut self, busy: &mut [f32; VOICES], ring: &Ring, now: f32, eye: Vec3) { self.retain(|s| { let keep = s.slot[0].is_some() && (s.brk.is_none() || (s.x - eye.x).abs() < 48.0); if !keep { for v in s.slot.iter().flatten() { ring.put(Msg::Stop(*v, 1.0)); busy[*v as usize] = now + 1.1; } } keep }); } }
