//! What is heard. The game thread looks about (a few rays through the solids each frame), decides what sounds and from where, and sends that over a ring; the sound thread (dsp.rs) makes it.
//! Nothing is recorded: every sound is worked out from what makes it (places.rs). Nothing is a loop: each thing has a clock of its own that never agrees with another.
mod dsp; mod field; mod hear; mod places; mod ring; mod steps; mod web;
use crate::{grid::Grid, plan::*, scenes::Scene};
pub use field::Ground; pub use steps::Gait;
pub use hear::{hear, touch};
/// what the ground is here
pub fn ground(scene: &dyn Scene, plan: &Plan, grid: &Grid, solid: bool, p: Vec3) -> Ground { World { scene, plan, grid, solid, time: 0.0 }.mat(p) }
use dsp::*; use field::*; use places::*; use steps::*;
use std::{f32::consts::{PI, TAU}, sync::{atomic::Ordering::*, Arc}};

/// the listener's body this frame. In VR `eye` and `look` are the headset's pose; the rest stays
#[derive(Clone, Copy)] pub struct Me { pub eye: Vec3, pub look: Quat, pub feet: Vec3, pub vel: Vec3, pub high: f32, pub stride: f32, pub fall: bool, pub dip: f32, pub yaw: f32, /// hanging on a wall; afloat; where the water over the feet stands; is the head under water
    pub climb: bool, pub swim: bool, pub level: Option<f32>, pub under: bool }
/// a foot or a hand has just come down: where, which way is out of the ground and which way it points. For whoever wants to leave a mark there (prints.rs)
#[derive(Clone, Copy, Debug)] pub struct Trod { pub at: Vec3, pub up: Vec3, pub ahead: Vec3, pub left: bool, pub gait: Gait, pub speed: f32, pub ground: Ground, pub wade: f32, /// on all fours: only a knee, only a hand. None: whoever tells of it knows of a hand, and the knee behind it is thought of
    pub knee: Option<bool> }

// ---- the way out
/// The card is opened and kept by a thread of its own, so that a slow or missing device never holds the picture up. Where there is none the game is silent and nothing else changes.
fn open(ring: Arc<Ring>) {
    #[cfg(windows)] { let _ = std::thread::Builder::new().name("sound".into()).spawn(move || {
        use cpal::traits::*; use std::sync::{atomic::AtomicBool, mpsc};
        struct Lent(Option<Box<Mixer>>, mpsc::Sender<Box<Mixer>>); impl Drop for Lent { fn drop(&mut self) { if let Some(m) = self.0.take() { let _ = self.1.send(m); } } }
        let mut mixer = Some(Box::new(Mixer::new(ring.clone(), 48000.0)));
        loop { let lost = Arc::new(AtomicBool::new(false)); let (tx, rx) = mpsc::channel(); let made = (|| { let d = cpal::default_host().default_output_device()?; let c = d.default_output_config().ok()?; if c.sample_format() != cpal::SampleFormat::F32 || c.sample_rate() < 8000 || c.channels() == 0 { return None; } let ch = c.channels() as usize; let mut m = mixer.take()?; m.retune(c.sample_rate() as f32); let mut lent = Lent(Some(m), tx.clone()); let l2 = lost.clone(); let mut first = true;
                let s = d.build_output_stream(&c.config(), move |o: &mut [f32], _: &cpal::OutputCallbackInfo| { if first { flush_small(); first = false; } if let Some(m) = &mut lent.0 { m.fill(o, ch); } }, move |e| if !matches!(e, cpal::StreamError::BufferUnderrun) { l2.store(true, SeqCst) }, None).ok()?; s.play().ok()?; Some(s) })();
            if made.is_some() { ring.born.fetch_add(1, SeqCst); }
            let mut n = 0; loop { std::thread::sleep(std::time::Duration::from_millis(250)); n += 1; if lost.load(SeqCst) || made.is_none() && n > 12 { break; } } // the headphones were pulled out: take whatever is there now
            drop(made); drop(tx); if mixer.is_none() { mixer = rx.recv_timeout(std::time::Duration::from_secs(2)).ok().or_else(|| Some(Box::new(Mixer::new(ring.clone(), 48000.0)))); } } }); }
    #[cfg(not(windows))] { let _ = ring; }
}

// ---- things that sound
#[derive(Clone, Copy, PartialEq, Debug)] enum Does { Goes(Live), /// drips somewhere here: fall and depth are found when the first drop falls
    Drips, Now(Happens) }
#[derive(Clone, Copy, PartialEq, Debug)] enum Happens { Tick, Creak, Iron, Slap, Groan, Chain, Bird, Frog, Chirps, Frond, Scurry, Ping, Far, Hinge }
struct Emitter { id: u32, pos: Vec3, does: Does, gain: f32, /// how far it is worth asking about
    reach: f32, r: Rng, next: f32, slot: Option<u8>, way: Way, via: Option<u32>, asked: f32, fall: Option<(Vec3, f32, f32)>, kept: bool, beat: f32, heard: f32 }
/// how a sound gets here: where it seems to come from, what is left of it, what is left of its highs
#[derive(Clone, Copy, Debug)] struct Way { pos: Vec3, gain: f32, cut: f32, size: f32 }
#[derive(Clone, Copy, Default)] struct Sector { dist: f32, w: f32, sky: bool, take: [f32; 3], known: bool }
/// what a place is like as a whole
struct Air0 { trim: f32, still: f32, hiss: f32, mains: f32, damp: f32 }
fn air_of(id: &str) -> Air0 { let a = |trim, still, hiss, mains, damp| Air0 { trim, still, hiss, mains, damp }; match id {
    "caverns" | "caves" => a(3.0, 0.00031, 260.0, 50.0, 0.02), "bunker" | "complex" => a(3.0, 0.00028, 200.0, 50.0, 0.02), "sewers" => a(1.7, 0.00024, 260.0, 50.0, 0.02), "dark" => a(2.0, 0.00015, 150.0, 50.0, 0.07), "aquarium" => a(7.0, 0.00026, 260.0, 60.0, 0.03), "pools" => a(2.2, 0.00035, 260.0, 50.0, 0.041999999999999996), "lot" | "trailer" => a(3.0, 0.00017, 260.0, 60.0, 0.02), "meadow" => a(2.4, 0.00017, 260.0, 60.0, 0.02), "forest" => a(2.4, 0.00019, 260.0, 60.0, 0.02), "beach" => a(2.6, 0.00016, 260.0, 60.0, 0.02), "school" => a(2.6, 0.00019, 240.0, 60.0, 0.04), "library" => a(2.4, 0.00016, 180.0, 50.0, 0.05), "castle" => a(2.4, 0.00016, 160.0, 50.0, 0.05), "playcastle" => a(2.4, 0.00017, 260.0, 60.0, 0.02), "rig" => a(4.6, 0.00024, 260.0, 60.0, 0.02), _ => a(1.5, 0.00010, 260.0, 50.0, 0.02) } }
/// open country: nothing is heard round corners there
fn outdoors(id: &str) -> bool { matches!(id, "beach" | "lot" | "trailer" | "meadow" | "forest" | "playcastle") }
fn dirs(i: usize) -> Vec3 { const D: [[f32; 3]; TAPS] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [-1., 0., 0.], [0., -1., 0.], [0., 0., -1.], [1., 1., 1.], [-1., 1., -1.], [1., -1., -1.], [-1., -1., 1.], [-1., 1., 1.], [1., 1., -1.], [1., -1., 1.], [-1., -1., -1.]]; Vec3::from(D[i]).normalize() }
fn gn(p: Vec3) -> f32 { // as in shaders/common.wgsl: the waves are heard where they are seen
    let i = p.floor(); let f = p - i; let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let k = |v: f32, m: u32| (v as i32 as u32).wrapping_mul(m); let (mx, my, mz) = (0x27d4eb2du32, 0x165667b1u32, 0x9e3779b1u32); let a = [k(i.x, mx), k(i.y, my), k(i.z, mz)]; let b = [a[0].wrapping_add(mx), a[1].wrapping_add(my), a[2].wrapping_add(mz)];
    let c = |x: usize, y: usize, z: usize| { let mut h = [a[0], b[0]][x] ^ [a[1], b[1]][y] ^ [a[2], b[2]][z]; h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d); h ^= h >> 13; (vec3((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) * (2.0 / 1023.0) - 1.0).dot(f - vec3(x as f32, y as f32, z as f32)) };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let x = |y: usize, z: usize| l(c(0, y, z), c(1, y, z), u.x); 1.35 * l(l(x(0, 0), x(1, 0), u.y), l(x(0, 1), x(1, 1), u.y), u.z) }
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }


/// one stretch of shore that is listened to: where its waves break, and how steep it is
struct Shore { x: f32, brk: Option<Vec3>, edge: Vec3, slot: [Option<u8>; 2], was: f32, burst: f32, amp: f32 }

pub struct Hearing {
    ring: Arc<Ring>, id: &'static str, air: Air0, born: u32, r: Rng, now: f32, /// the same, summed finely: in a coarse number a picture is nothing any more after some days, and all that waits for its time would wait for ever
    exact: f64, busy: [f32; VOICES], pub muted: bool, volume: f32, /// is someone in the game (the mouse caught, a hand lately on it)? Otherwise it is silent: it may stand open all night
    here: bool,
    sect: [Sector; TAPS], turn: usize, room: Option<Room>, said: f32, first: u32, es: Vec<Emitter>, key: (i32, i32, i32, usize), cursor: usize, bays: Vec<ring::Bay>, shores: Vec<Shore>, coast: f32, beyond: [Option<u8>; 2], /* the streams in flood, and its rumble from afar */ pub flood: crate::flow::Flood, pub mixing: Vec<(Vec3,f32,f32)>, rumble: [Option<u8>; 2], sea: Option<(f32, f32)>, web: web::Web,
    // the body
    step: f32, side: bool, was: Option<Me>, still_for: f32, moving: bool, last_step: f32, effort: f32, breath: f32, inward: bool, brush: f32, ground: Ground, wade: f32, wading: Option<u8>,
    // what does not belong
    odd: f32, later: Vec<(f32, Late)>, glide: Vec<(u8, Vec3, Vec3, f32)>, echo: Option<(Way, i32)>, pub trod: Vec<Trod>, /// what a simulated body says has come down; None: steps are thought up from the way walked
    pub stroke: Option<(Vec3,f32)>, pub own: Option<Vec<Trod>>, /// 0..1: how short of breath a simulated body is; it breathes louder and faster then
    pub short: f32, soak: f32, below: f32, float: bool, drop: f32, pub log: Vec<String>, traced: Vec<String>, tracing: bool, leaves: f32, /// milliseconds this took, the worst and the mean, for the log
    pub cost: [f32; 3], found: Vec<(Vec3, Does, f32, f32, u32)>, part: Option<u32>, strip: u32, /// what may sound now: the few that count most here, and the three drips nearest
    top: Vec<u32>, wet: Vec<u32>, ranked: f32, /// drops that are seen are heard when they land: the three nearest tips
    drops: Vec<(Drip, Option<u32>, f32)>, /// up to which moment their landings are dealt with
    fell: f32 }
#[derive(Clone, Copy)] enum Late { Ev(Event, Way, f32), Step(Way, f32) }

impl Hearing {
    pub fn new() -> Hearing { let ring = Ring::new(); open(ring.clone()); Self::on(ring) }
    fn on(ring: Arc<Ring>) -> Hearing { Hearing { ring, id: "", air: air_of(""), born: 0, r: Rng::new(&[std::process::id(), 5]), now: 0.0, exact: 0.0, busy: [0.0; VOICES], muted: false, volume: 1.0, here: true, sect: [Sector::default(); TAPS], turn: 0, room: None, said: 0.0, first: 0, es: vec![], key: (0, 0, 0, 0), cursor: 0, bays: vec![], shores: vec![], coast: f32::NAN, beyond: [None; 2], flood: Default::default(), mixing: vec![], rumble: [None; 2], sea: None, web: Default::default(), step: 0.0, side: false, was: None, still_for: 0.0, moving: false, last_step: 0.0, effort: 0.0, breath: 0.0, inward: true, brush: 0.0, ground: Ground::Concrete, wade: 0.0, wading: None, odd: 200.0, later: vec![], glide: vec![], echo: None, trod: vec![], stroke: None, own: None, short: 0.0, soak: 0.0, below: 0.0, float: false, drop: 0.0, log: vec![], traced: vec![], tracing: false, leaves: 0.0, cost: [0.0; 3], found: vec![], part: None, strip: 0, top: vec![], wet: vec![], ranked: 0.0, fell: 0.0, drops: vec![] } }
    /// a new place: everything that sounded fades
    pub fn enter(&mut self, id: &'static str) { self.ring.put(Msg::Hush); self.ring.put(Msg::Under(0.0)); let here = self.here; let v = (self.volume, self.muted, self.born, self.now + 0.5); let r = Rng::new(&[self.r.u(), 9]); let ring = self.ring.clone(); let busy = self.busy.map(|b| if b > self.now { self.now + 1.0 } else { 0.0 }); *self = Self::on(ring); self.busy = busy; self.r = r; (self.volume, self.muted, self.born, self.now) = v; self.exact = self.now as f64; self.here = here; self.id = id; self.air = air_of(id); self.odd = self.now + self.r.range(380.0, 800.0); self.ring.put(Msg::Still(self.air.still * self.air.trim, self.air.hiss)); self.loud(); }
    fn loud(&self) { self.ring.put(Msg::Loud(if self.muted || !self.here { 0.0 } else { self.volume * 0.40 })); }
    pub fn here(&mut self, on: bool) { if on != self.here { self.here = on; self.loud(); } }
    /// how loud it is set, 1 = as made; 0 = muted
    pub fn level(&self) -> f32 { if self.muted { 0.0 } else { self.volume } }
    pub fn setting(&self) -> (f32,bool) { (self.volume,self.muted) }
    pub fn set(&mut self, volume:f32, muted:bool) { self.volume=volume; self.muted=muted; self.loud(); }
    pub fn mute(&mut self) { self.muted = !self.muted; self.loud(); }
    pub fn louder(&mut self, by: f32) { self.volume = (self.volume * 10f32.powf(by * 2.0 / 20.0)).clamp(0.03, 3.2); self.muted = false; self.loud(); }

    // ---- voices
    fn slot(&mut self, secs: f32) -> Option<u8> { let i = (0..VOICES).find(|i| self.busy[*i] <= self.now)?; self.busy[i] = self.now + secs; Some(i as u8) }
    fn place(&self, w: &Way, me: Vec3, gain: f32) -> Place { let d = w.pos.distance(me); let big = self.room.map(|r| r.path).unwrap_or(10.0); Place { pos: w.pos, gain: w.gain * gain * self.air.trim, cut: w.cut, size: w.size, wet: w.gain * gain * self.air.trim / (1.0 + d / (big * 4.0 + 4.0)) * (2.5 * big / d.max(0.1)).min(1.0).powi(2) } }
    fn once(&mut self, p: Patch, w: &Way, gain: f32, me: Vec3) -> Option<u8> { if self.tracing { let e = p.gain * gain * w.gain * self.air.trim / w.pos.distance(me).max(0.3) * (p.air[0].amp + p.air[1].amp + p.modes.iter().map(|m| m[2]).sum::<f32>() * 0.3 + p.grains[0].amp + p.grains[1].amp); self.traced.push(format!("{:.2} s {e:.4} at {:.1} m: noise {:.0}-{:.0} Hz {:.3}, grains {:.3}, body {:.0} Hz", self.now + p.wait, w.pos.distance(me), p.air[0].lo, p.air[0].hi, p.air[0].amp, p.grains[0].amp, p.modes[0][0])); } let mut p = p; p.wait += (w.pos.distance(me) / 343.0).min(1.0); let len = p.wait + if p.len.is_finite() { p.len } else { 10.0 }; let s = self.slot(len + 0.1)?; let at = self.place(w, me, gain); let seed = self.r.u(); if self.ring.put(Msg::Start(s, seed, p, at)) { Some(s) } else { None } }
    /// a big switch in a box of sheet iron is thrown over; if there is current, a relay falls in somewhere behind it
    pub fn lever(&mut self, pos: Vec3, me: Vec3, on: bool) { let k = self.r.range(0.94, 1.06); let no = [0.0; 3]; let w = Way { pos, gain: 1.0, cut: 1.2e4, size: 0.3 }; let snap = Patch { len: 0.7, gain: 0.16, blow: [0.0012, 1.0], modes: [[310.0 * k, 0.16, 0.8], [742.0 * k, 0.11, 0.6], [1290.0 * k, 0.07, 0.45], [2210.0 * k, 0.05, 0.3], no, no], ..Default::default() }; self.once(Patch { gain: 0.05, len: 0.3, ..snap }, &w, 1.0, me); self.once(Patch { wait: 0.085, ..snap }, &w, 1.0, me); if on { self.once(Patch { wait: 0.34, len: 0.6, gain: 0.20, blow: [0.004, 1.0], modes: [[92.0 * k, 0.14, 1.0], [205.0 * k, 0.09, 0.6], [560.0 * k, 0.04, 0.25], no, no, no], ..Default::default() }, &w, 1.0, me); } }
    fn going(&mut self, p: Patch, w: &Way, gain: f32, me: Vec3) -> Option<u8> { if self.busy.iter().filter(|b| b.is_infinite()).count() >= 34 { return None; } let s = self.slot(f32::INFINITY)?; let at = self.place(w, me, gain); let seed = self.r.u(); if self.ring.put(Msg::Start(s, seed, p, at)) { Some(s) } else { self.busy[s as usize] = 0.0; None } }
    fn end(&mut self, s: u8, secs: f32) { self.ring.put(Msg::Stop(s, secs)); self.busy[s as usize] = self.now + secs + 0.1; }

    // ---- the way of a sound through the place
    fn way(&mut self, w: &World, eye: Vec3, pos: Vec3, via: &mut Option<u32>) -> Way {
        let (thick, gap) = w.between(eye, pos); if thick < 0.05 { let soft = smooth(0.0, 0.14, gap); return Way { pos, gain: 0.72 + 0.28 * soft, cut: 6000.0 + 14000.0 * soft, size: 0.3 }; }
        if thick < 0.22 && !w.solid { return Way { pos, gain: 0.55, cut: 2600.0, size: 0.3 }; } // round a post or a trunk
        // by the shortest way round, from the last opening on it. Which points see the source is found out one at a time, and stays true
        let mut best = via.and_then(|id| self.web.get(id)).map(|n| (n.id, n.far + n.p.distance(pos))); if best.is_none() { *via = None; } let n = self.web.nodes.len(); let mut close: Option<(usize, f32)> = None; for _ in 0..14 { if n == 0 { break; } let i = (self.r.u() as usize) % n; let q = &self.web.nodes[i]; let d = q.p.distance(pos); if d < 16.0 && q.far + d < best.map(|b| b.1 - 0.4).unwrap_or(95.0) && close.map(|c| d < c.1).unwrap_or(true) { close = Some((i, d)); } }
        if let Some((i, d)) = close { let q = &self.web.nodes[i]; if w.between(q.p, pos).0 < 0.03 { *via = Some(q.id); best = Some((q.id, q.far + d)); } }
        let wall = Way { pos, gain: if w.solid { 0.14 } else { 0.24 } / (1.0 + 1.6 * thick), cut: 420.0 / (1.0 + 1.1 * thick), size: 0.3 }; // or only what comes through the wall itself
        match best.and_then(|b| self.web.get(b.0).map(|q| (q, b.1))) { Some((q, l)) => { let bend = q.bend + 0.4; let g = 0.80 / (1.0 + 0.30 * bend); Way { pos: eye + (q.first - eye).normalize_or(Vec3::X) * l, gain: g.max(0.18), cut: (8500.0 / (1.0 + 0.9 * bend)).max(900.0), size: 0.3 } } None => wall }
    }

    // ---- the room
    fn look_round(&mut self, w: &World, eye: Vec3) {
        let i = self.turn % TAPS; self.turn += 1; let j = (vec3(self.r.f(), self.r.f(), self.r.f()) - 0.5) * 0.75; let d = (dirs(i) + j).normalize(); let far = 48.0; let met = w.ray(eye, d, far); let mix = if self.first < TAPS as u32 * 2 { 0.7 } else { 0.30 }; let s = &mut self.sect[i]; let k = if s.known { mix } else { 1.0 };
        let (sky, dist, slant, take, cut) = match met { Met::Sky => (true, 60.0, 1.0, [1.0; 3], 1000.0), Met::Wall { dist, slant, g } => { let t = g.takes(); (false, dist, slant, t, 5200.0 / (1.0 + 7.0 * t[2]) / (1.0 + dist * 0.02)) } };
        s.sky = sky; s.known = true; s.dist += (dist - s.dist) * k; let ww = (dist * dist / slant.max(0.3)).min(3000.0); s.w += (ww - s.w) * k; for b in 0..3 { s.take[b] += (take[b] - s.take[b]) * k; }
        self.ring.put(Msg::Wall(i as u8, if sky || dist > 40.0 { Tap { dir: d, dist: 40.0, gain: 0.0, cut } } else { Tap { dir: d, dist, gain: (1.0 - take[1]).sqrt() * 0.42, cut } })); self.first += 1;
        if self.now < self.said || self.first < TAPS as u32 { return; } self.said = self.now + 0.12;
        let n = self.sect.iter().filter(|s| !s.sky).count() as f32; let near = self.sect.iter().filter(|s| !s.sky).map(|s| s.dist).sum::<f32>() / n.max(1.0); let sa = TAU * 2.0 / TAPS as f32; let (mut v, mut sf, mut a) = (0.0f32, 0.0f32, [0.0f32; 3]); let mut tall = 0.0f32;
        for s in &self.sect { let d = if s.sky { near.clamp(3.0, 20.0) } else { s.dist.min(60.0) }; let q = if s.sky { d * d } else { s.w }; v += d * d * d / 3.0 * sa; sf += q * sa; for b in 0..3 { a[b] += q * sa * if s.sky { 1.0 } else { (s.take[b] + self.air.damp + 0.01).min(0.95) }; } tall = tall.max(d); }
        let shut = smooth(0.35, 0.85, n / TAPS as f32); let path = (4.0 * v / sf.max(0.1)).clamp(0.5, 45.0); let air = [0.0004, 0.0016, 0.0140]; let mut rt = [0.0; 3]; for b in 0..3 { let mean = (a[b] / sf).min(0.97); rt[b] = (0.161 * v / (-(1.0 - mean).ln() * sf + 4.0 * air[b] * v)).clamp(0.10, 5.5); } rt[2] = rt[2].min(rt[1] * 0.55);
        let level = (16.0 * PI / (a[1] / (1.0 - a[1] / sf).max(0.05)).max(4.0)).sqrt().min(0.8) * 0.42 * shut; let mut r = Room { path, rt, level };
        if self.leaves > 0.0 && shut < 0.5 { r = Room { path: 14.0, rt: [0.5, 0.8, 0.45], level: 0.045 * self.leaves.min(1.0) }; } // trunks and leaves give a little back
        let k = if self.first < TAPS as u32 * 3 { 1.0 } else { 0.22 }; let q = self.room.map(|o| { let m = |a: f32, b: f32| a + (b - a) * k; Room { path: m(o.path, r.path), rt: [m(o.rt[0], r.rt[0]), m(o.rt[1], r.rt[1]), m(o.rt[2], r.rt[2])], level: m(o.level, r.level) } }).unwrap_or(r); self.room = Some(q); self.ring.put(Msg::Room(q)); let breath = (0.55 + 0.05 * q.path.min(24.0)) * (1.0 + 0.45 * noise(vec3(self.now * 0.061, 0.5, 0.5), 41)); self.ring.put(Msg::Still(self.air.still * self.air.trim * breath, self.air.hiss * (1.25 - 0.02 * q.path.min(24.0)) * (1.0 + 0.2 * noise(vec3(self.now * 0.037, 0.5, 0.5), 43))));
    }
    /// (the size of the room as heard, seconds of its echo, its strength), for the log
    pub fn room(&self) -> (f32, f32, f32) { self.room.map(|r| (r.path, r.rt[1], r.level)).unwrap_or_default() }

    // ---- what there is to hear hereabouts
    /// a new stretch of the place is gone through a part at a time, one part a frame
    fn take_stock(&mut self, w: &World) {
        let Some(part) = self.part else { return }; self.part = Some(part + 1); let mut found = std::mem::take(&mut self.found); let m = self.air.mains; let id = self.id; match part {
        0 => { for e in &mut self.es { e.kept = false; } found.clear();
        // what the wind plays on, what bears the load, what hangs loose, what turns: known by their shape
        let (mut thin, mut stout, mut slack, mut drums) = (vec![], vec![], vec![], vec![]); if id == "rig" { for p in &w.plan.prims { match p.kind { 2 if p.size.x < 0.035 && p.size.y > 0.7 => thin.push(p.pos), 2 if p.size.x > 0.28 && p.size.y > 1.5 => stout.push(p.pos), 9 if p.round < 0.03 => slack.push((p.pos + p.size) * 0.5), 3 if p.par.x == 0.0 && p.size.x > 0.3 && p.size.x < 1.3 && p.size.y > 0.5 => drums.push(p.pos), _ => {} } } }
        for s in &w.plan.sounds {
            if id == "complex" {
                // These sources already know whether there is current or water.
                let (does, reach) = match s.kind {
                    "choke" => (Does::Goes(Live::Hum(m)), 7.0),
                    "winding" => (Does::Goes(Live::Tube(m)), 12.0),
                    "motor" => (Does::Goes(Live::Pump), 26.0),
                    "duct" => (Does::Goes(Live::Vent), 17.0),
                    "drip" => (Does::Drips, 21.0),
                    "deep water" => (Does::Goes(Live::Deep), 13.0),
                    "iron_tick" => (Does::Now(Happens::Iron), 25.0),
                    "hinge" => (Does::Now(Happens::Hinge), 36.0),
                    "creak" => (Does::Now(Happens::Creak), 15.0),
                    _ => continue,
                };
                found.push((s.pos, does, s.gain, reach, s.seed));
                continue;
            }
            if matches!(id, "caves" | "caverns") && matches!(s.kind, "fall" | "waterfall") { continue; }
            if s.kind == "drip" && !w.plan.drips.is_empty() { continue; } let v = match s.kind { "bulb hum" => (Does::Goes(Live::Hum(m)), 1.0, 16.0), "hum" => (Does::Goes(Live::Tube(m)), 1.6, 16.0), "drip" | "tap_drip" => (Does::Drips, if s.kind == "tap_drip" { 0.6 } else { 1.0 }, 30.0), "waterfall" | "fall" => (Does::Goes(Live::Fall(3.0)), 1.0, 90.0), "stream" => (Does::Goes(Live::Stream), 1.3, 50.0), "rain" => (Does::Goes(Live::Rain), 1.0, 18.0), "hiss" => (Does::Goes(Live::Gas), 1.0, 4.0), "clock" => (Does::Now(Happens::Tick), 1.0, 14.0), "glass" => (Does::Now(Happens::Ping), 0.7, 12.0), "creak" => (Does::Now(Happens::Creak), 0.5, 22.0), "tick" => (Does::Now(Happens::Tick), 1.0, 14.0), "bubbles" => (Does::Goes(Live::Bubbles), 0.8, 20.0), "pump hum" => (Does::Goes(Live::Pump), 1.0, 45.0), "street_far" => (Does::Goes(Live::Street), 1.0, 26.0), "iron_tick" => (Does::Now(Happens::Iron), 0.8, 34.0), "deep water" => (Does::Goes(Live::Deep), 1.0, 40.0), "wind" => (if matches!(id, "bunker" | "complex") { Does::Goes(Live::Vent) } else { Does::Goes(Live::Leaves) }, 1.0, 34.0), "wind in steel" => (Does::Goes(Live::Wind), 1.2, 60.0), "leaves" => (Does::Goes(Live::Leaves), 1.3, 40.0), "insects" => (if (s.seed / 3) % 2 == 1 { Does::Goes(Live::Cicada) } else { Does::Goes(Live::Cricket) }, 0.5, 60.0), _ => continue }; found.push((s.pos, v.0, v.1, v.2, if s.kind == "drip" { 7 } else { s.seed }));
            match (s.kind, id) { ("heavy sea", _) => {} ("wind in steel", _) => { let k = s.seed; let q = |i: u32| (hash(&[k, i]) % 1000) as f32 / 1000.0; let near = |v: &Vec<Vec3>, i: u32, least: f32| -> Option<Vec3> { let p = s.pos + vec3(q(i) * 36.0 - 18.0, 1.0 + 4.0 * q(i + 20), q(i + 40) * 36.0 - 18.0); v.iter().filter(|c| c.distance(p) < least).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).copied() };
                for i in 0..5 { if let Some(p) = near(&thin, i, 9.0) { found.push((p, Does::Goes(Live::Rail([52.0, 88.0, 131.0, 240.0, 410.0][i as usize] * (0.85 + 0.3 * q(i + 60)))), 1.0, 30.0, k ^ i)); } } for i in 0..2 { if let Some(p) = near(&stout, 7 + i, 30.0) { found.push((p, Does::Now(Happens::Groan), 1.0, 60.0, k ^ i)); } } if let Some(p) = near(&slack, 9, 14.0) { found.push((p, Does::Now(Happens::Chain), 0.7, 40.0, k)); } if k % 2 == 0 { if let Some(p) = near(&drums, 10, 14.0) { found.push((p, Does::Goes(Live::Generator), 0.8, 70.0, k)); } } } _ => {} } }
        for l in &w.plan.lights { if l.kind > 1 || l.color.max_element() <= 0.01 { continue; } let k = hash(&[l.pos.x.to_bits(), l.pos.z.to_bits()]); match id { "rig" => found.push((l.pos, if l.color.x > l.color.z * 1.6 { Does::Goes(Live::Hum(m)) } else { Does::Goes(Live::Tube(m)) }, if k % 5 == 0 { 2.2 } else { 0.8 }, 9.0, k)), "aquarium" => { if k % 3 == 0 { found.push((l.pos, Does::Goes(Live::Tube(m)), 0.8, 12.0, k)); } if k % 3 == 1 { found.push((l.pos, Does::Goes(Live::Filter), 0.7, 26.0, k)); } }, "pools" => { if k % 2 == 0 { found.push((l.pos, Does::Goes(Live::Tube(m)), 0.7, 12.0, k)); } if k % 4 == 1 { found.push((l.pos, Does::Goes(Live::Vent), 0.5, 40.0, k)); } }, _ => {} } if id == "aquarium" && k % 7 == 1 { found.push((l.pos, Does::Now(Happens::Ping), 1.0, 12.0, k)); } }
        }
        1 => {
        // lamps that glow by the mains, grilles the air is drawn through, wide ducts
        if matches!(id, "pools" | "aquarium" | "bunker") { let mut have: Vec<Vec3> = vec![]; for p in &w.plan.prims { let duct = id == "bunker" && p.kind == 3 && p.par.x == 0.0 && p.size.x > 0.10 && p.size.x < 0.45 && p.size.y > 0.8; let lamp = w.scene.hums(p.mat); if !duct && !lamp && !(id != "bunker" && p.op == 0 && p.size.max_element() < 1.2 && w.scene.ground(p.mat, p.pos) == Ground::Grating) { continue; } let k = hash(&[p.pos.x.to_bits(), p.pos.z.to_bits()]); let apart = if lamp { 2.5 } else { 9.0 }; if k % 3 == 0 && lamp || have.iter().any(|h| h.distance_squared(p.pos) < apart * apart) { continue; } have.push(p.pos); found.push(if lamp { (p.pos, Does::Goes(Live::Tube(m)), if k % 7 == 1 { 1.5 } else { 0.5 }, 14.0, k) } else { (p.pos, Does::Goes(Live::Vent), 0.9, 42.0, k) }); } }
        if id == "aquarium" { for s in w.plan.sounds.iter().filter(|s| s.kind == "bubbles") { found.push((s.pos + Vec3::Y * 1.4, Does::Goes(Live::Filter), 0.8, 34.0, s.seed ^ 9)); } }
        for q in &w.plan.alive { match (id, q.kind) { ("caverns" | "caves", 0) | ("sewers", 0) => for e in found.iter_mut().filter(|e| matches!(e.1, Does::Goes(Live::Fall(_))) && (e.0 - q.pos).length() < q.size.y * 2.0 + 3.0) { e.1 = Does::Goes(Live::Fall(q.size.y)); }, ("aquarium", 14) => found.push((q.pos, Does::Drips, 0.8, 20.0, q.seed)), ("beach", 1) => for e in found.iter_mut().filter(|e| matches!(e.1, Does::Goes(Live::Fall(_))) && (e.0 - q.pos).length() < 12.0) { e.1 = Does::Goes(Live::Fall(q.par.x)); }, _ => {} } }
        for (p, gas) in w.plan.impacts() {
            if gas.abs() > 0.001 {
                found.push((p, Does::Goes(Live::Fall(1.0 + 42.0 * gas.abs())),
                    (gas.abs() * 15.0).sqrt(), 48.0, 0xbabb));
            }
        }
        if id == "aquarium" { for p in w.plan.panes.iter() { let k = hash(&[p.c.x.to_bits(), p.c.z.to_bits()]); if p.x.length() * p.y.length() > 0.4 && k % 2 == 0 { found.push((p.c + Vec3::Y * p.y.length() * 0.8, Does::Goes(Live::Filter), 0.55 + 0.25 * p.x.length().min(4.0) / 4.0, 16.0, k)); } } }
        }
        2 => {
        // the open places: grass and leaves near by, crickets in the low growth, a bird far off, a road beyond the fog
        if matches!(id, "meadow" | "forest" | "trailer" | "playcastle") { for t in w.plan.tufts.iter().step_by(37) { let k = hash(&[t.pos.x.to_bits(), t.pos.z.to_bits()]); if k % 6 == 0 && t.size.max_element() > 0.4 { found.push((t.pos, Does::Goes(Live::Leaves), if id == "forest" { 0.8 } else { 0.45 }, 20.0, k)); } } }
        if matches!(id, "meadow" | "forest" | "trailer" | "lot" | "playcastle") { for (p, k) in sites(733, 17.0, &Aabb::around(w_mid(w), vec3(60.0, 1.0, 60.0))) { let y = w.floor(vec3(p.x, w_mid(w).y + 12.0, p.z), 30.0).unwrap_or(w_mid(w).y); let g = vec3(p.x, y + 0.3, p.z); match (id, k % 8) { ("lot", 0) => found.push((g + Vec3::Y * 2.0, Does::Goes(Live::Street), 2.5, 70.0, k)), ("lot", _) => {} ("trailer", 0) => found.push((g + Vec3::Y * 2.0, Does::Goes(Live::Street), 1.6, 70.0, k)), (_, 1 | 2) => found.push((g, Does::Goes(Live::Cricket), 0.30, 50.0, k)), ("trailer", 3) => found.push((g, Does::Now(Happens::Chirps), 0.5, 45.0, k)), ("forest" | "meadow" | "playcastle", 4 | 5) => found.push((g + Vec3::Y * 9.0, Does::Now(Happens::Bird), 0.9, 75.0, k)), _ => {} } } }
        if id == "beach" { let mut n = 0; for t in w.plan.tufts.iter().step_by(23) { if !matches!(t.kind, 1 | 4 | 5 | 13) || t.pos.y < 2.2 { continue; } n += 1; if n % 5 != 0 { continue; } let k = t.seed; found.push((t.pos, if t.kind == 1 && k % 3 == 0 { Does::Now(Happens::Frond) } else { Does::Goes(Live::Leaves) }, 1.0, 26.0, k)); } for s in w.plan.sounds.iter().filter(|s| s.kind == "insects") { let k = s.seed; for i in 1..4u32 { let q = |n: u32| (hash(&[k, i, n]) % 1000) as f32 / 1000.0; let high = q(3) > 0.6; found.push((s.pos + vec3(q(1) * 18.0 - 9.0, if high { 6.0 + 9.0 * q(4) } else { -0.6 }, q(2) * 18.0 - 9.0), Does::Goes(if high { Live::Cicada } else { Live::Cricket }), 0.25 + 0.5 * q(5), 48.0, k ^ i)); } found.push((s.pos + Vec3::Y * 14.0, Does::Now(Happens::Bird), 1.0, 75.0, k)); found.push((s.pos - Vec3::Y * 0.7, if k % 2 == 0 { Does::Now(Happens::Frog) } else { Does::Now(Happens::Chirps) }, 0.8, 45.0, k ^ 3)); } }
        }
        3 => {
        let mut waters: Vec<&Water> = w.plan.waters.iter().filter(|q| q.flow <= 1.0 && !q.gone() && q.hi.x - q.lo.x < 200.0).collect(); waters.sort_by_key(|q| hash(&[q.lo.x.to_bits(), q.lo.z.to_bits()])); let every = match id { "sewers" => 1, "caverns" | "caves" => 2, _ => 3 }; let mut taken: Vec<Vec3> = vec![];
        // One voice at the strongest boil of each running sheet.
        for q in &waters {
            if !q.celled() || q.mask[3] & 0xffff == 0 { continue; }
            let nx = q.mask[1] as usize;
            let n = nx * q.mask[2] as usize;
            let start = q.mask[0] as usize - 1 + 2 * n;
            let mut best = 0.001;
            let mut at = Vec3::ZERO;
            for (i, &v) in w.plan.marks[start..start + n].iter().enumerate() {
                if v & 4095 == 0 { continue; }
                let gas = ((v & 63) as f32).powi(2) + ((v >> 6 & 63) as f32).powi(2);
                let depth = gas * (0.085 / 3969.0);
                if depth <= best { continue; }
                let x = q.lo.x + (i % nx) as f32 * 0.25 + 0.125;
                let z = q.lo.z + (i / nx) as f32 * 0.25 + 0.125;
                if let Some((y, _, _)) = q.over(&w.plan.marks, x, z) {
                    best = depth;
                    at = vec3(x, y + 0.08, z);
                }
            }
            if best > 0.001 { found.push((at, Does::Goes(Live::Stream), (best * 14.0).sqrt(), 24.0, 0xbabc)); }
        }
        for q in waters.iter() { let k = hash(&[q.lo.x.to_bits(), q.lo.z.to_bits(), 3]); if k % every != 0 { continue; } let c = vec3((q.lo.x + q.hi.x) * 0.5, q.level + 0.05, (q.lo.z + q.hi.z) * 0.5); let gap = if id == "sewers" { 9.0 } else { 5.0 }; if taken.iter().any(|t| t.distance_squared(c) < gap * gap) || w.at(c + Vec3::Y * 0.2).unwrap_or(-1.0) < 0.05 { continue; } let v = match id { "sewers" => (Does::Goes(Live::Stream), 0.55 + 0.45 * (k % 97) as f32 / 97.0, 24.0), "pools" | "aquarium" => (Does::Now(Happens::Slap), 0.6, 18.0), "beach" => continue, _ => continue }; taken.push(c); found.push((c, v.0, v.1, v.2, k)); }
        }
        4 => {
        if id == "pools" { for (p, k) in sites(911, 6.5, &strip(w_mid(w), 34.0, self.strip)) { let c = vec3(p.x, 0.06, p.z); if w.at(c + Vec3::Y * 0.1).unwrap_or(-1.0) > 0.08 && w.at(c - Vec3::Y * 0.12).unwrap_or(-1.0) > 0.04 { found.push((c, if k % 2 == 0 { Does::Goes(Live::Lap) } else { Does::Now(Happens::Slap) }, 0.8, 22.0, k)); } } }
            self.strip += 1; if self.strip < 10 && id == "pools" { self.part = Some(4); } else { self.strip = 0; }
        }
        5 => {
        }
        6 => {
        match id { "sewers" => for s in w.plan.sounds.iter().filter(|s| s.seed % 3 == 0) { found.push((s.pos, Does::Now(Happens::Scurry), 0.8, 30.0, s.seed ^ 77)); }, "bunker" => for s in w.plan.sounds.iter().filter(|s| s.kind == "bulb hum" && s.seed % 5 == 0) { found.push((s.pos + Vec3::Y, Does::Goes(Live::Vent), 0.8, 30.0, s.seed ^ 5)); found.push((s.pos, Does::Now(Happens::Far), 0.8, 70.0, s.seed ^ 6)); }, "dark" => for s in w.plan.sounds.iter().filter(|s| s.kind == "creak" && s.seed % 4 == 0) { found.push((s.pos - Vec3::Y * 1.1, Does::Now(Happens::Far), 0.5, 40.0, s.seed ^ 6)); }, _ => {} }
        }
        _ => { let n = found.len(); if n > 0 { self.part = Some(7); }
        for (pos, does, gain, reach, seed) in found.drain(n.saturating_sub(48)..) { let id = hash(&[pos.x.to_bits(), pos.z.to_bits(), seed, match does { Does::Goes(_) => 1, Does::Drips => 2, Does::Now(h) => 3 + h as u32 }]); if let Some(e) = self.es.iter_mut().find(|e| e.id == id) { e.kept = true; e.gain = gain; continue; } let reach = if matches!(does, Does::Goes(Live::Tube(_) | Live::Hum(_))) { reach.min(8.0) } else { reach }; // one hears a lamp when one stands under it
            let mut r = Rng::new(&[id, 3]); let next = self.now + r.range(0.5, 25.0); let beat = 6.0 * (r.f() * 2.3).exp(); self.es.push(Emitter { id, pos, does, gain, reach, r, next, slot: None, way: Way { pos, gain: 0.0, cut: 300.0, size: 0.3 }, via: None, asked: 0.0, fall: None, kept: true, beat, heard: 0.0 }); }
            if n > 48 { self.found = found; return; } self.part = None;
        let gone: Vec<u8> = self.es.iter().filter(|e| !e.kept).filter_map(|e| e.slot).collect(); for s in gone { self.end(s, 1.2); } self.es.retain(|e| e.kept);
        /* the one in the caves has a round shore: sound/ring.rs */ self.sea = w.plan.waters.iter().find(|q| q.flow > 1.0 && q.mask[0] == 0).map(|q| (q.level, (q.flow - 1.0) * 0.45)); let n = w.plan.tufts.iter().filter(|t| t.pos.distance(w_mid(w)) < 14.0).count(); self.leaves = n as f32 / 260.0; } }
        self.found = found;
    }

    pub fn tick(&mut self, scene: &dyn Scene, plan: &Plan, grid: &Grid, solid: bool, me: &Me, time: f32, dt: f32) {
        let t0 = std::time::Instant::now(); self.exact += dt as f64; self.now = self.exact as f32; let w = World { scene, plan, grid, solid, time }; let born = self.ring.born.load(Relaxed);
        if born != self.born && self.ring.room() > 1500 { self.ring.put(Msg::Hush); self.born = born; self.busy = [0.0; VOICES]; for e in &mut self.es { e.slot = None; } for s in &mut self.shores { s.slot = [None; 2]; } self.bays.clear(); self.beyond = [None; 2]; self.rumble = [None; 2]; self.wading = None; self.glide.clear(); self.loud(); self.ring.put(Msg::Still(self.air.still * self.air.trim, self.air.hiss)); }
        self.ring.put(Msg::Head(me.eye, me.look)); let key = (grid.org[0], grid.org[1], grid.org[2], plan.prims.len()); if key != self.key { self.key = key; self.part = Some(0); self.strip = 0; self.shores.clear_far(&mut self.busy, &self.ring, self.now, me.eye); }
        if self.part.is_some() { let t1 = std::time::Instant::now(); self.take_stock(&w); self.cost[2] = self.cost[2].max(t1.elapsed().as_secs_f32() * 1000.0); }
        self.look_round(&w, me.eye); if !outdoors(self.id) { let mut r = self.r.clone(); self.web.grow(&w, me.eye, self.now, &mut r); self.r = r; }
        self.falling(&w, me.eye, time);
        if self.now >= self.ranked { self.ranked = self.now + 0.5; let mut v: Vec<(f32, u32)> = self.es.iter().filter(|e| matches!(e.does, Does::Goes(_)) && e.heard > 0.0).map(|e| (e.heard * if e.slot.is_some() { 1.6 } else { 1.0 }, e.id)).collect(); v.sort_by(|a, b| b.0.total_cmp(&a.0)); self.top = v.iter().take(if self.id == "rig" { 4 } else { 3 }).map(|q| q.1).collect(); let mut v: Vec<(f32, u32)> = self.es.iter().filter(|e| e.does == Does::Drips).map(|e| (e.pos.distance(me.eye) * if self.wet.contains(&e.id) { 0.8 } else { 1.0 }, e.id)).filter(|q| q.0 < 18.0).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); self.wet = v.iter().take(3).map(|q| q.1).collect(); }
        self.body(&w, me, dt); if !self.es.is_empty() { let n = self.es.len(); let t1 = std::time::Instant::now(); let mut asked = 0; for _ in 0..n.min(140) { self.cursor = (self.cursor + 1) % n; if self.tend(&w, me, self.cursor) { asked += 1; if asked >= 2 && t1.elapsed().as_micros() > 60 { break; } } } }
        if self.sea.is_some() { self.shore(&w, me, time, dt); } self.round_shore(&w, me, time, dt); self.afar(&w, me.eye); self.odd_things(&w, me); let ms = t0.elapsed().as_secs_f32() * 1000.0; self.cost[0] = (self.cost[0] * 0.999).max(ms); self.cost[1] += (ms - self.cost[1]) * 0.01;
        let now = self.now; let mut due = vec![]; self.later.retain(|q| if q.0 <= now { due.push(q.1); false } else { true }); for q in due { match q { Late::Ev(e, w, g) => { let p = event(e, &mut self.r); self.once(p, &w, g, me.eye); } Late::Step(w, g) => { let gr = self.ground; for (mut p, t, _) in footfall(gr, Gait::Walk, 2.6, self.side, 0.0, &mut self.r) { p.wait += t; self.once(p, &w, g, me.eye); } } } }
        let gl = std::mem::take(&mut self.glide); for (s, p, v, until) in gl { if now < until { let p2 = p + v * dt; let at = self.place(&Way { pos: p2, gain: 0.8, cut: 9000.0, size: 0.3 }, me.eye, 1.0); self.ring.put(Msg::Move(s, at)); self.glide.push((s, p2, v, until)); } }
        self.was = Some(*me);
    }

    fn falling(&mut self, w: &World, eye: Vec3, time: f32) {
        if self.now >= self.ranked { let old = std::mem::take(&mut self.drops); let had = |d: &Drip| old.iter().find(|o| o.0.tip == d.tip); let mut v: Vec<(f32, &Drip)> = w.plan.drips.iter().filter(|d| d.period > 0.5 && d.on != Lands::Drowned && d.land.is_finite() && d.tip.is_finite()).map(|d| (d.land.distance(eye) * if had(d).is_some() { 0.8 } else { 1.0 }, d)).filter(|q| q.0 < 18.0).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); self.drops = v.iter().take(3).map(|q| /* the drop as it is planned now; of the one before only what was heard, and the way to it if it falls to the same place */ had(q.1).map_or((*q.1, None, -1e9), |o| (*q.1, o.1.filter(|_| o.0.land.distance(q.1.land) < 0.3), o.2))).collect(); }
        /* from the last time on, not from now: over a slow picture a drop may have landed in between */ let from = if (0.0..0.5).contains(&(time - self.fell)) { self.fell } else { time }; self.fell = time; let mut all = std::mem::take(&mut self.drops); for (d, via, last) in &mut all { /* where it lands changes with the water (`Plan::settle`) */ if let Some(n) = w.plan.drips.iter().find(|n| n.tip == d.tip && n.land != d.land) { if n.land.distance(d.land) > 0.05 { *via = None; } *d = *n; } if d.on == Lands::Drowned { continue; } let mut at = d.next_landing(from); if (at - *last).abs() <= d.period * 0.5 { at = d.next_landing(at.max(time)); } if at - time < 0.05 && (at - *last).abs() > d.period * 0.5 { *last = at; let up = d.land + Vec3::Y * 0.05; let mut way = self.way(w, eye, up, via); way.size = 0.9; let mut r = self.r.clone(); let h = (d.tip.y - d.land.y).max(0.05); let mut q = drip(h, d.on, d.size, &mut r); q.wait = (at - time).max(0.0); let mut two = None; if matches!(d.on, Lands::Shallow | Lands::Deep) && r.chance(0.18) { let mut p = drip(h * 0.4, d.on, d.size * 0.55, &mut r); p.wait = q.wait + r.range(0.03, 0.12); two = Some(p); } self.r = r; self.once(q, &way, 1.0, eye); if let Some(p) = two { self.once(p, &way, 0.6, eye); } } } self.drops = all;
    }
    /// looks after one emitter; true if it had to ask the field
    fn tend(&mut self, w: &World, me: &Me, i: usize) -> bool {
        let now = self.now; let eye = me.eye; let mut e = std::mem::replace(&mut self.es[i], Emitter { id: 0, pos: Vec3::ZERO, does: Does::Drips, gain: 0.0, reach: 0.0, r: Rng::new(&[1]), next: 0.0, slot: None, way: Way { pos: Vec3::ZERO, gain: 0.0, cut: 0.0, size: 0.3 }, via: None, asked: 0.0, fall: None, kept: true, beat: 1.0, heard: 0.0 }); let mut asked = false;
        let at = if e.pos.y.is_nan() { vec3(e.pos.x, eye.y, e.pos.z) } else { e.pos }; let d = at.distance(eye); let near = d < e.reach * if e.slot.is_some() { 1.12 } else { 1.0 };
        match e.does {
            Does::Goes(k) => { if !near { e.heard = 0.0; if let Some(s) = e.slot.take() { self.end(s, 1.5); } } else if now >= e.asked { asked = true; e.way = self.way(w, eye, e.pos, &mut e.via); e.way.size = width(k); e.asked = now + 0.12 + d * 0.012; let edge = smooth(e.reach, e.reach * 0.6, d); let mut g = e.gain * edge;
                if matches!(k,Live::Fall(_)) {
                    if let Some(&(_,watts,air))=self.mixing.iter().find(|(p,_,_)|p.distance_squared(e.pos)<0.01) {
                        g = edge*(1.275*watts/(32.0+watts)).sqrt()*(0.55+0.45*air.sqrt());
                    }
                } if k == Live::Stream { g *= 1.0 + 2.2 * self.flood.rise.min(1.2); } let heard = e.way.gain * g / d.max(1.0) * live(k, &mut Rng::new(&[e.id, 11])).gain; e.heard = heard; let may = self.top.contains(&e.id); match e.slot { None => if heard > 0.0025 && may { let mut r = Rng::new(&[e.id, 11]); let p = live(k, &mut r); e.slot = self.going(p, &e.way, g, eye); }, Some(s) => { let p = self.place(&e.way, eye, g); self.ring.put(Msg::Move(s, p)); if matches!(k, Live::Cicada | Live::Cricket) { let v = (noise(vec3(now * 0.071, 0.5, 0.5), e.id) * 1.9 + 0.35).clamp(0.0, 1.0); self.ring.put(Msg::Hands(s, [v * v, 1.0, 1.0, 1.0])); } if matches!(k, Live::Leaves | Live::Rail(_) | Live::Wind) { let g = self.wind(now, e.pos); self.ring.put(Msg::Hands(s, [0.12 + 1.15 * g * g, 0.75 + 0.45 * g, 0.4 + 1.0 * g, 0.2 + 1.7 * g * g])); } if heard < 0.0012 || !may { self.end(s, 2.5); e.slot = None; } } } } }
            Does::Drips => if now >= e.next && !self.wet.contains(&e.id) { e.next = now + e.r.range(1.0, e.beat); } else if near && now >= e.next { if e.fall.is_none() { let o = at; if w.at(o).unwrap_or(-1.0) < 0.10 { e.next = now + 7.0; self.es[i] = e; return true; } let top = w.roof(o, 16.0); let low = w.floor(o, 16.0); match (top, low) { (Some(t), Some(b)) if t - b > 0.4 => { let water = w.water(vec3(o.x, b, o.z)).map(|q| q.top).filter(|l| *l > b && *l < t); let y = water.unwrap_or(b); e.fall = Some((vec3(o.x, y, o.z), t - y, water.map(|l| l - b).unwrap_or(0.0))); } _ => { e.next = now + 9.0; self.es[i] = e; return true; } } }
                let Some((p, h, deep)) = e.fall else { self.es[i] = e; return true }; asked = true; e.way = self.way(w, eye, p + Vec3::Y * 0.05, &mut e.via); e.way.size = 0.9; let mut size = Rng::new(&[e.id, 4]).range(0.7, 1.5); if e.r.chance(0.12) { size *= 0.6; } let on = if deep > 0.12 { Lands::Deep } else if deep > 0.01 { Lands::Shallow } else { match w.mat(p - Vec3::Y * 0.01) { Ground::Silt | Ground::Sand | Ground::WetSand | Ground::Litter | Ground::Grass | Ground::Carpet | Ground::Cloth => Lands::Soft, _ => Lands::Rock } }; let q = drip(h, on, size, &mut e.r); self.once(q, &e.way, e.gain, eye); if deep > 0.015 && e.r.chance(0.18) { let mut q = drip(h * 0.4, on, size * 0.5, &mut e.r); q.wait += e.r.range(0.03, 0.12); self.once(q, &e.way, e.gain * 0.6, eye); }
                // a drop leaves when it is heavy enough: nearly even, never quite; and the seep behind it comes and goes over minutes
                let slow = 2f32.powf(1.3 * noise(vec3(now * 0.013, 0.5, 0.5), e.id)); e.next = now + (e.beat * slow * (1.0 + 0.16 * (e.r.f() + e.r.f() - 1.0))).max(0.22); if e.r.chance(0.05) { e.next += e.beat * e.r.range(0.3, 1.0) + if e.r.chance(0.3) { e.r.range(3.0, 20.0) } else { 0.0 }; } },
            Does::Now(h) => if now >= e.next { if !near { e.next = now + e.r.range(1.0, 5.0); } else { asked = true; let wait = |e: &mut Emitter, a: f32| a * 2.4 * (0.3 - (1.0 - e.r.f() * 0.999).ln()); let mut pos = e.pos; if h == Happens::Slap { if let Some(q) = w.water(pos) { pos.y = q.top; } } e.way = self.way(w, eye, pos, &mut e.via); e.way.size = if h == Happens::Groan { 4.0 } else { 0.9 }; let g = e.gain; let way = e.way; let (ev, g, next) = match h {
                Happens::Tick => (Event::Tick, g, 1.0 + 0.004 * (e.r.f() - 0.5)), Happens::Creak => (if e.r.chance(0.5) { Event::Creak } else { Event::Settle }, g * e.r.range(0.3, 1.0), wait(&mut e, 34.0)), Happens::Iron => { let n = e.r.int(1, 4); let mut t = 0.0; for _ in 1..n { t += e.r.range(0.3, 2.4); self.later.push((now + t, Late::Ev(Event::Iron, way, g * e.r.range(0.2, 0.8)))); } (Event::Iron, g, wait(&mut e, 26.0)) }
                Happens::Slap => (Event::Slap(e.r.range(0.8, 2.2)), g * e.r.range(0.35, 1.0), wait(&mut e, 5.5)), Happens::Groan => (Event::Groan(e.r.range(0.7, 1.9)), 0.42 * g * e.r.range(0.4, 1.0), wait(&mut e, 23.0)), Happens::Chain => (Event::Chain, g * (0.3 + self.wind(now, pos)), wait(&mut e, 13.0)),
                Happens::Bird => { let f = e.r.int(1, 5); let mut t = 0.0; for _ in 1..f { t += e.r.range(0.16, 0.7); self.later.push((now + t, Late::Ev(Event::Whistle, way, g * e.r.range(0.4, 1.0)))); } (Event::Whistle, g, wait(&mut e, 38.0)) } Happens::Frog => { let f = e.r.int(1, 6); let mut t = 0.0; for _ in 1..f { t += e.r.range(0.45, 1.2); self.later.push((now + t, Late::Ev(Event::Frog, way, g * e.r.range(0.6, 1.0)))); } (Event::Frog, g, wait(&mut e, 27.0)) } Happens::Chirps => (Event::Chirps, g * 0.7, wait(&mut e, 16.0)),
                Happens::Frond => (Event::Frond, g * self.wind(now, pos), wait(&mut e, 15.0)), Happens::Scurry => { let p = event(Event::Scurry, &mut e.r); let v = e.r.dir2() * e.r.range(1.2, 2.6); let until = now + p.len; if let Some(s) = self.once(p, &way, g, eye) { if way.cut > 5000.0 { self.glide.push((s, way.pos, v, until)); } } e.next = now + wait(&mut e, 48.0); self.es[i] = e; return true; } Happens::Ping => (Event::Ping, g, wait(&mut e, 21.0)), Happens::Hinge => (Event::Door, g, wait(&mut e, 104.0)), Happens::Far => { let k = *e.r.pick(&[Event::Door, Event::Settle, Event::Drop, Event::Settle]); (k, g * e.r.range(0.15, 0.5), wait(&mut e, 110.0)) } };
                let p = event(ev, &mut e.r); self.once(p, &way, g, eye); e.next = now + next; if h == Happens::Tick { e.next = now + (next - (now - e.next).min(0.5)).max(0.3); } } }
        }
        self.es[i] = e; asked
    }
    /// the same gust reaches one place after another
    fn wind(&self, now: f32, p: Vec3) -> f32 { let s = p.x * 0.94 + p.z * 0.34; let t = now - s / 7.0; (0.5 + 0.62 * noise(vec3(t * 0.045, p.x * 0.01, p.z * 0.01), 71) + 0.18 * noise(vec3(t * 0.13, 3.3, p.x * 0.03), 72)).clamp(0.0, 1.3) }

    /// a flood is heard before it is seen: a rumble without a place, that comes through the rock. Loud where a stream runs near by, else hardly more than a feeling
    fn afar(&mut self, w: &World, eye: Vec3) {
        let f = self.flood; if f.roar < 0.004 { for s in std::mem::take(&mut self.rumble).into_iter().flatten() { self.end(s, 4.0); } return; }
        let near = w.plan.waters.iter().any(|q| q.mask[3] & crate::plan::HIGH != 0 && q.lo.x < eye.x + 6.0 && q.hi.x > eye.x - 6.0 && q.lo.z < eye.z + 6.0 && q.hi.z > eye.z - 6.0); for k in 0..2 { let p = eye + vec3(if k == 0 { -14.0 } else { 11.0 }, -5.0, if k == 0 { 6.0 } else { -13.0 }); let way = Way { pos: p, gain: 1.0, cut: 160.0 + 380.0 * f.roar, size: 12.0 }; if self.rumble[k].is_none() { let q = live(if k == 0 { Live::Deep } else { Live::Sea }, &mut Rng::new(&[k as u32, 63])); self.rumble[k] = self.going(q, &Way { gain: 0.0, ..way }, 0.0, eye); }
            if let Some(v) = self.rumble[k] { if (self.turn + k * 9) % 18 == 0 { let g = f.roar * if near { 1.5 } else { 0.5 }; let at = self.place(&way, eye, g); self.ring.put(Msg::Move(v, at)); } } }
    }

    // ---- the sea
    fn shore(&mut self, w: &World, me: &Me, time: f32, dt: f32) {
        let Some((level, amp)) = self.sea else { return }; let eye = me.eye; if amp > 0.5 || level < eye.y - 9.0 { // nothing but water far below: its roar all round, and the swell among the legs
            for k in 0..5 { let a = k as f32 * 2.4 + 0.7; let r = if k < 2 { 16.0 } else { 30.0 }; let p = vec3(eye.x + a.cos() * r, level, eye.z + a.sin() * r); if self.shores.len() <= k { self.shores.push(Shore { x: a, brk: None, edge: p, slot: [None; 2], was: 0.0, burst: 0.0, amp }); let mut rr = Rng::new(&[k as u32, 61]); let q = live(if k < 2 { Live::Legs } else { Live::Sea }, &mut rr); let way = Way { pos: p, gain: 1.0, cut: 5000.0, size: 9.0 }; let s = self.going(q, &way, 1.0, eye); self.shores[k].slot[0] = s; }
                if (self.turn + k * 5) % 24 == 0 { let (th, _) = w.between(eye, eye + (p - eye) * 0.55); let g = if th < 0.05 { 1.0 } else { 0.62 }; let way = Way { pos: p, gain: g, cut: if th < 0.05 { 6000.0 } else { 1500.0 }, size: 9.0 }; if let Some(s) = self.shores[k].slot[0] { let at = self.place(&way, eye, 1.0); self.ring.put(Msg::Move(s, at)); } } } return; }
        const STEP: f32 = 13.0; let i0 = (eye.x / STEP).floor(); if self.turn % 9 == 0 { for k in -2..=3 { let i = i0 + k as f32; let x = (i + 0.37 + 0.5 * noise(vec3(i * 0.71, 0.3, 0.1), 5)) * STEP; if self.shores.iter().any(|s| (s.x - x).abs() < 1.0) { continue; }
            // walk down the sand to where the ground lies 1.2 m under the sea
            let mut z = eye.z + 24.0; let (mut edge, mut brk) = (None, None); while z > eye.z - 66.0 { let y = w.floor(vec3(x, level + 3.2, z), 6.5); let y = y.unwrap_or(level - 3.0); if y < level && edge.is_none() { edge = Some(vec3(x, level, z)); } if y < level - 1.15 { if edge.is_some() { brk = Some(vec3(x, level, z)); } break; } z -= 1.5; }
            if let (Some(e), Some(b)) = (edge, brk) { self.shores.push(Shore { x, brk: Some(b), edge: e, slot: [None; 2], was: 0.0, burst: 0.0, amp }); } else { self.shores.push(Shore { x, brk: None, edge: Vec3::ZERO, slot: [None; 2], was: 0.0, burst: 0.0, amp }); } break; } }
        let mut all = std::mem::take(&mut self.shores); for (n, s) in all.iter_mut().enumerate() { let Some(b) = s.brk else { continue }; if (s.x - eye.x).abs() > STEP * 3.6 { for q in &mut s.slot { if let Some(v) = q.take() { self.end(v, 1.0); } } continue; }
            // the phase of the breaker here, as the shader has it
            let k = time / 7.3 + 0.55 * gn(vec3(b.x * 0.05, b.z * 0.05, 3.0)) + 0.14 * gn(vec3(b.x * 0.19, b.z * 0.19, 5.0)); let ph = ((1.15f32 + 0.6).sqrt() * 2.1 + k).rem_euclid(1.0); if ph < s.was - 0.5 { s.amp = 0.55 + 0.9 * (hash(&[(k * 0.999) as i32 as u32, n as u32, s.x as i32 as u32]) % 1000) as f32 / 1000.0; } s.was = ph;
            let hit = if ph > 0.88 { smooth(0.80, 1.0, ph) } else { (-(ph) * 3.9).exp() }; let ke = time / 7.3 + 0.55 * gn(vec3(s.edge.x * 0.05, s.edge.z * 0.05, 3.0)) + 0.14 * gn(vec3(s.edge.x * 0.19, s.edge.z * 0.19, 5.0)); let s0 = (1.627 + ke).rem_euclid(1.0); let up = smooth(0.0, 0.10, s0) * (1.0 - smooth(0.12, 0.34, s0)); let back = smooth(0.26, 0.5, s0) * (1.0 - smooth(0.6, 0.97, s0)); s.burst += (hit - s.burst) * (1.0 - (-dt / 0.14).exp());
            let a = amp / 0.25 * s.amp; for (j, p) in [(0, b), (1, s.edge)] { if s.slot[j].is_none() { let mut r = Rng::new(&[n as u32, j as u32, s.x as i32 as u32]); let q = live(if j == 0 { Live::Surf } else { Live::Wash }, &mut r); let way = Way { pos: p + Vec3::Y * 0.3, gain: 1.0, cut: 14000.0, size: 5.0 }; s.slot[j] = self.going(q, &way, 1.0, eye); }
                if let Some(v) = s.slot[j] { if j == 0 { self.ring.put(Msg::Hands(v, [(0.10 + 0.95 * s.burst) * a, 0.55 + 0.75 * s.burst, 0.35 + 0.9 * s.burst, 0.3 + s.burst])); } else { self.ring.put(Msg::Hands(v, [(0.06 + 0.95 * up + 0.55 * back) * a, 0.75 + 0.4 * up - 0.1 * back, 0.6 + 0.6 * up, 0.25 + up + 0.8 * back])); } if (self.turn + n * 7 + j * 3) % 20 == 0 { let (th, _) = w.between(eye, p + Vec3::Y * 0.6); let c = if th < 0.05 { 14000.0 } else { 2600.0 / (1.0 + th) }; let at = self.place(&Way { pos: p + Vec3::Y * 0.3, gain: if th < 0.05 { 1.0 } else { 0.55 }, cut: c, size: 5.0 }, eye, 1.0); self.ring.put(Msg::Move(v, at)); } } } }
        all.append(&mut self.shores); self.shores = all;
        // and beyond them the whole coast, all its breakers run together: this is what is left of it deep in the trees
        let last = self.shores.iter().filter_map(|s| s.brk).map(|b| b.z).fold(f32::NAN, f32::min); if !last.is_nan() { self.coast = last; } if self.coast.is_nan() { self.coast = eye.z - 60.0; } let far = self.coast.min(eye.z - 12.0); for k in 0..2 { let p = vec3(eye.x + if k == 0 { -55.0 } else { 48.0 }, level + 1.0, far - 18.0); if self.beyond[k].is_none() { let q = live(Live::Sea, &mut Rng::new(&[k as u32, 62])); self.beyond[k] = self.going(q, &Way { pos: p, gain: 0.0, cut: 2500.0, size: 30.0 }, 1.0, eye); } if let Some(v) = self.beyond[k] { if (self.turn + k * 9) % 18 == 0 { let trees = smooth(20.0, 90.0, eye.z - self.coast); let at = self.place(&Way { pos: p, gain: 2.6 - 1.9 * trees, cut: 2600.0 - 1700.0 * trees, size: 30.0 }, eye, 1.0); self.ring.put(Msg::Move(v, at)); } } }
    }

    // ---- the body
    fn body(&mut self, w: &World, me: &Me, dt: f32) {
        let Some(was) = self.was else { return }; let up = { let u = (me.eye - me.feet).normalize_or(Vec3::Y); if u.y > 0.6 { Vec3::Y } else { u } }; let run = (me.vel - up * me.vel.dot(up)).length(); let crawl = me.high < 0.80; let a = me.look * Vec3::NEG_Z; let ahead = (a - up * a.dot(up)).try_normalize().unwrap_or((me.look * Vec3::Y).cross(up).cross(up).normalize_or(Vec3::X)); let right = ahead.cross(up); let own = |p: Vec3| Way { pos: p, gain: 1.0, cut: 2e4, size: 0.4 }; let k = 1.0 / self.air.trim; // the body is as loud as it is, whatever the place
        self.trod.clear(); self.wet_body(w, me, &was, up, k, dt); if me.swim { self.moving = false; self.still_for = 0.0; self.wade = 0.0; if let Some(s) = self.wading.take() { self.end(s, 0.4); } return; }
        // hands on the rock, one after the other
        if me.climb { let n = (me.stride * 4.3 / PI).floor(); if n != self.step { self.step = n; self.side = !self.side; let s = if self.side { 0.17 } else { -0.17 }; let o = me.feet + up * (1.05 + 0.28 * self.r.f()).min(me.high) + right * s; let mut t = 0.0; while t < 0.9 { let d = w.at(o + ahead * t).unwrap_or(1.0); if d < 0.015 { break; } t += d.clamp(0.01, 0.3); } if t < 0.9 { let at = o + ahead * t; let n = w.grad(at - ahead * 0.02); let g = w.mat(at + ahead * 0.012); self.ground = g; self.trod.push(Trod { at, up: n, ahead: up, left: self.side, gait: Gait::Climb, speed: 0.0, ground: g, wade: 0.0, knee: None }); for (mut q, t, _) in footfall(g, Gait::Climb, 0.0, self.side, 0.0, &mut self.r) { q.wait += t; self.once(q, &own(at), k, me.eye); } let q = event(Event::Cloth, &mut self.r); let g = self.r.range(0.5, 1.2); self.once(q, &own(me.eye - up * 0.4), k * g, me.eye); } } self.effort = (self.effort + dt * 0.06).min(0.8); }
        self.last_step += dt; let phase = (me.stride * 4.3 + PI * 0.5) / TAU; let hit = phase.floor() != self.step && !me.fall && !me.climb && run > 0.12; let mut stepped = hit && self.last_step > 0.20; if !me.climb && phase.floor() != self.step { self.step = phase.floor(); self.side = !self.side; }
        let halt = self.moving && run < 0.35 && !me.fall; if run > 0.9 { self.moving = true; } else if halt { self.moving = false; stepped = true; self.side = !self.side; } self.still_for = if run < 0.2 { self.still_for + dt } else { 0.0 };
        let landed = was.fall && !me.fall && me.dip > 0.045;
        /* a simulated body (being.rs) tells itself what came down and where: nothing is thought up here */ if let Some(v) = self.own.take() { for t in v { self.last_step = 0.0; self.ground = t.ground; self.wade = t.wade; self.side = !t.left; self.trod.push(t); let lag = self.r.range(0.0, 0.006); self.tread(&t, run, lag, k, me); } } else if stepped || landed { self.last_step = 0.0; let s = if self.side { 0.09 } else { -0.09 }; let foot = me.feet + right * s + ahead * if crawl { 0.32 } else { 0.10 }; let mut t = 0.0; for _ in 0..40 { let d = w.at(foot + up * (0.25 - t)).unwrap_or(0.0); if d < 0.015 || t > 1.1 { break; } t += d.max(0.01); } let on = if t > 1.1 { foot } else { foot + up * (0.25 - t) }; let g = w.mat(on - up * 0.012); let y = on.y; let mut wade = if up == Vec3::Y { w.water(on + Vec3::Y * 0.02).map(|q| q.top - y).unwrap_or(0.0).max(0.0) } else { 0.0 }; if let Some((l, amp)) = self.sea { if y < l + amp * 0.8 && wade < amp { wade = (l + amp * 0.35 - y).max(0.0); } }
            self.ground = g; self.wade = wade; let at = on + up * 0.03; let gait = if landed { Gait::Land } else if halt { Gait::Halt } else if crawl { Gait::Crawl } else if run > 3.9 { Gait::Run } else { Gait::Walk }; let speed = if landed { (me.dip / 0.028).min(9.0) } else { run };
            // the eye rises and falls by the clock; feet do not: a little late, more or less, and in slow spells hurried or dragging
            let lag = (0.034 + 0.024 * noise(vec3(self.now * 0.23, 0.5, 0.5), 91) + self.r.about(0.0, 0.018)).clamp(0.0, 0.09) * if run > 3.9 { 0.6 } else { 1.0 };
            let t = Trod { at: on, up, ahead, left: !self.side, gait, speed, ground: g, wade, knee: None }; self.trod.push(t); self.tread(&t, run, lag, k, me); }
        // breath: work done and paid back
        let want = if run > 4.0 { 1.0 } else if crawl && run > 0.2 { 0.55 } else { 0.0 }; let want = f32::max(want, self.short); self.effort += (want - self.effort) * (1.0 - (-dt / if want > self.effort { 9.0 } else { 14.0 }).exp()); self.breath -= dt; if self.breath <= 0.0 && self.effort > 0.30 { let e = self.effort; self.breath = 1.75 - 0.95 * e + self.r.range(-0.08, 0.1); self.inward = !self.inward; let mut q = event(if self.inward { Event::BreathIn } else { Event::BreathOut }, &mut self.r); let f = 0.8 + 0.5 * (1.0 - e); for a in &mut q.air { a.env.a *= f; a.env.h *= f; a.env.d *= f; } self.once(q, &own(me.eye + me.look * vec3(0.0, -0.08, -0.13)), k * 0.15 * smooth(0.2, 0.95, e), me.eye); }
        // a sleeve along the wall
        if run > 0.5 { for s in [-1.0, 1.0] { let p = me.eye + right * s * 0.20 - up * 0.42 * me.high.min(1.2); if w.at(p).map(|d| d < 0.09).unwrap_or(false) { self.brush -= run * dt; if self.brush <= 0.0 { self.brush = self.r.range(0.5, 2.6); let g = w.mat(p + right * s * 0.12); let q = event(Event::Brush(g), &mut self.r); let g = self.r.range(0.12, 0.4); self.once(q, &own(p), k * g, me.eye); } } } }
        // deep in water it goes on washing about the legs
        let on = self.wade > 0.22 && run > 0.4 && self.last_step < 1.0; if on && self.wading.is_none() { let q = live(Live::Wash, &mut self.r); self.wading = self.going(q, &own(me.feet + Vec3::Y * self.wade), k * 0.0, me.eye); } if let Some(s) = self.wading { let g = if on { 0.35 * (run / 3.0).min(1.2) * self.wade.min(0.8) * (0.16 + 0.20 * (0.5 + 0.5 * (me.stride * 4.3 + 0.8).sin()).powi(2)) } else { 0.0 }; let p = self.place(&own(me.feet + Vec3::Y * self.wade), me.eye, k * g); self.ring.put(Msg::Move(s, p)); if self.still_for > 2.0 { self.end(s, 0.5); self.wading = None; } }
    }

    /// what one foot or hand sounds like that has just come down
    fn tread(&mut self, t: &Trod, run: f32, lag: f32, k: f32, me: &Me) {
        let Trod { at: on, up, ahead, gait, speed, ground: g, wade, .. } = *t; let at = on + up * 0.03; let (crawl, landed, halt) = (gait == Gait::Crawl, gait == Gait::Land, gait == Gait::Halt); let own = |p: Vec3| Way { pos: p, gain: 1.0, cut: 2e4, size: 0.4 };
            for (mut q, t, o) in footfall(g, gait, speed, self.side, wade, &mut self.r) { q.wait += t + lag; self.once(q, &own(at + ahead * o), k, me.eye); }
            if wade > 0.015 { let f = match gait { Gait::Land => 1.8, Gait::Run => 1.5, Gait::Halt => 0.4, _ => (run / 2.9).clamp(0.2, 1.2) }; let mut q = splash(wade, f, false, &mut self.r); q.wait += lag; self.once(q, &own(at + up * wade), k, me.eye); if self.r.chance(0.85) { let mut q = splash(wade, f, true, &mut self.r); q.wait += lag + self.r.range(0.17, 0.33); self.once(q, &own(at + up * wade + ahead * 0.25), k * 0.8, me.eye); } }
            if run > 3.4 && self.r.chance(0.8) || crawl || landed || self.r.chance(0.12) { let mut q = event(Event::Cloth, &mut self.r); q.wait += self.r.range(0.0, 0.2); let g = self.r.range(0.4, 1.0); self.once(q, &own(me.eye - up * 0.5 * me.high), k * g, me.eye); }
            // someone who walks when you walk
            if let Some((way, n)) = self.echo { self.later.push((self.now + self.r.range(0.34, 0.44), Late::Step(way, 1.0))); self.echo = if n > 1 { Some((way, n - 1)) } else { None }; if halt { self.later.push((self.now + self.r.range(0.62, 0.9), Late::Step(way, 0.8))); self.echo = None; } }
    }

    /// in the water, under it, and out of it again
    fn wet_body(&mut self, w: &World, me: &Me, was: &Me, up: Vec3, k: f32, dt: f32) {
        let own = |p: Vec3| Way { pos: p, gain: 1.0, cut: 2e4, size: 0.5 }; let below = me.under; if below != (self.below > 0.0) { self.ring.put(Msg::Under(below as i32 as f32)); if !below { if self.below > 7.0 { let mut q = event(Event::Gasp, &mut self.r); q.wait += 0.12; self.once(q, &own(me.eye), k * 0.5, me.eye); self.effort = self.effort.max(0.6); } self.below = 0.0; let q = event(Event::Pull, &mut self.r); self.once(q, &own(me.eye - Vec3::Y * 0.1), k * 0.8, me.eye); } } if below { self.below += dt; }
        let surface = |l: f32| vec3(me.feet.x, l, me.feet.z); let speed = -was.vel.y; if let Some(l) = me.level { let deep = l - me.feet.y; if deep > 0.35 && (l - was.feet.y < 0.30 || was.level.is_none()) && speed > 1.6 { let f = (speed / 5.0).clamp(0.3, 1.6); let q = event(Event::Plunge(f), &mut self.r); self.once(q, &own(surface(l)), k, me.eye); let mut q = event(Event::Air, &mut self.r); q.wait += 0.25; self.once(q, &own(me.eye), k * 0.7, me.eye); } self.soak = self.soak.max((deep / 0.9).clamp(0.0, 1.0)); }
        if let Some((at,speed))=self.stroke.take() {
            let q=event(if below {Event::Sweep} else {Event::Pull},&mut self.r);
            self.once(q,&own(at),k*(speed*0.42).clamp(0.18,1.),me.eye);
        }
        if me.swim { let n = (me.stride * 4.3 / TAU).floor(); if n != self.step || !self.float { self.step = n; self.side = !self.side; let going = me.vel.length() > 0.25; let l = me.level.unwrap_or(me.eye.y); let side = me.look * Vec3::X * if self.side { 0.35 } else { -0.35 }; if going && (below || self.own.is_none()) { let mut q = event(if below { Event::Sweep } else { Event::Pull }, &mut self.r); q.wait += self.r.range(0.0, 0.12); let g = self.r.range(0.6, 1.1); self.once(q, &own(if below { me.eye + side - Vec3::Y * 0.2 } else { surface(l) + side + me.look * Vec3::NEG_Z * 0.4 }), k * g, me.eye); } if below && self.below > 1.5 && self.r.chance(0.30) { let q = event(Event::Air, &mut self.r); self.once(q, &own(me.eye + me.look * vec3(0.0, -0.05, -0.12)), k * 0.8, me.eye); } } self.effort = (self.effort + dt * 0.03 * (me.vel.length() > 1.6) as i32 as f32).min(0.7); }
        self.float = me.swim; if below { self.breath = self.breath.max(0.6); }
        // out again: it runs from one, then drips, then only now and then
        if me.level.map(|l| l - me.feet.y < 0.25).unwrap_or(true) && self.soak > 0.03 { self.soak *= (-dt / 16.0).exp(); self.drop -= dt; if self.drop <= 0.0 { self.drop = self.r.range(0.05, 0.40) / (self.soak * self.soak).max(0.02); let o = me.feet + vec3(self.r.range(-0.22, 0.22), 0.0, self.r.range(-0.22, 0.22)); let on = match w.mat(o - up * 0.02) { Ground::Silt | Ground::Sand | Ground::WetSand | Ground::Litter | Ground::Grass | Ground::Carpet | Ground::Cloth => Lands::Soft, _ => Lands::Wet }; let q = drip(self.r.range(0.4, 1.3), on, self.r.range(0.6, 1.0), &mut self.r); let g = self.r.range(0.3, 0.9); self.once(q, &own(o), k * g, me.eye); } }
    }
    // ---- once in some minutes, something that has no business here. Never explained, never where one can see it
    fn odd_things(&mut self, w: &World, me: &Me) {
        if self.id == "complex" || self.now < self.odd || me.fall { return; } let walking = self.still_for < 1.1; if walking && self.now < self.odd + 30.0 { return; } // best when one has stopped to listen
        let mut r = self.r.clone(); r.u(); let p = if outdoors(self.id) { Some(me.eye + (r.dir2() + me.look * Vec3::Z).normalize_or(Vec3::X) * r.range(24.0, 45.0)) } else { self.web.hidden(w, me.eye, 8.0, 34.0, &mut r) }; self.r = r; let Some(p) = p else { self.odd = self.now + 4.0; return }; self.odd = self.now + self.r.range(400.0, 900.0); let mut via = None; let mut way = self.way(w, me.eye, p, &mut via); for _ in 0..6 { if via.is_some() { break; } way = self.way(w, me.eye, p, &mut via); }
        way.gain = way.gain.max(0.10); way.cut = way.cut.clamp(330.0, 1500.0); let far = match self.id { "dark" | "caverns" | "caves" | "bunker" | "complex" => 0.20, "beach" | "rig" => 0.6, _ => 0.32 }; let k = if walking { 4 } else { [0, 1, 2, 6, 7, 8, 9][(self.r.u() % 7) as usize] }; let n = self.now; let name = match k {
            0 => { let q = event(Event::Bell, &mut self.r); let mut u = way; u.cut = 520.0; u.pos = me.eye + (way.pos - me.eye).normalize_or(Vec3::X) * 34.0; self.once(q, &u, far * 1.6, me.eye); "a school bell" } 1 => { let q = event(Event::Cup, &mut self.r); way.cut = 2400.0; self.once(q, &way, far, me.eye); let mut q = event(Event::Saucer, &mut self.r); q.wait += self.r.range(0.05, 0.09); self.once(q, &way, far, me.eye); "a cup set down" }
            2 => { let q = event(Event::Bolt, &mut self.r); self.once(q, &way, far * 0.6, me.eye); self.later.push((n + self.r.range(0.7, 1.4), Late::Ev(Event::Door, way, far))); "a door two rooms on" } 3 | 4 | 5 => { way.gain = 0.55; way.cut = 1900.0; let c = self.r.int(5, 9); self.echo = Some((way, c)); "steps that keep yours" } 6 => { let q = event(Event::Scrape, &mut self.r); self.once(q, &way, far, me.eye); "a chair" }
            7 => { let q = event(Event::Train, &mut self.r); let mut u = way; u.cut = 140.0; self.once(q, &u, far * 0.8, me.eye); "a train" } 8 => { let mut t = 0.0; let mut gap = 0.66; let mut g = 1.0; for _ in 0..9 { self.later.push((n + t, Late::Ev(Event::Ball(g), way, far))); t += gap; gap *= 0.83; g *= 0.8; } "a ball let fall" } _ => { let q = event(Event::Murmur, &mut self.r); way.cut = 700.0; self.once(q, &way, far, me.eye); "voices" } };
        self.log.push(format!("{:.0} s: {name}, {:.0} m away, through {}", self.now, way.pos.distance(me.eye), if via.is_some() { "an opening" } else { "the wall" }));
    }
    #[cfg(test)] fn mixer(ring: Arc<Ring>) -> Mixer { Mixer::new(ring, 48000.0) }
}
/// one tenth of the square round c, so that asking for all of it does not cost one frame
fn strip(c: Vec3, half: f32, n: u32) -> Aabb { let w = half * 0.2; let x = c.x - half + w * n as f32; Aabb { lo: vec3(x, c.y - 1.0, c.z - half), hi: vec3(x + w, c.y + 1.0, c.z + half) } }
fn w_mid(w: &World) -> Vec3 { let g = w.grid; vec3(g.org[0] as f32 * 2.0 + g.dim[0] as f32, g.org[1] as f32 * 2.0 + g.dim[1] as f32, g.org[2] as f32 * 2.0 + g.dim[2] as f32) }
trait Clear { fn clear_far(&mut self, busy: &mut [f32; VOICES], ring: &Ring, now: f32, eye: Vec3); }
impl Clear for Vec<Shore> { /// stretches of shore that could not be known before are asked for again; far ones are let go
    fn clear_far(&mut self, busy: &mut [f32; VOICES], ring: &Ring, now: f32, eye: Vec3) { self.retain(|s| { let keep = s.slot[0].is_some() && (s.brk.is_none() || (s.x - eye.x).abs() < 48.0); if !keep { for v in s.slot.iter().flatten() { ring.put(Msg::Stop(*v, 1.0)); busy[*v as usize] = now + 1.1; } } keep }); } }
