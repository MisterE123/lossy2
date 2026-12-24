//! What runs on the sound card's own clock: voices, a head, a room, a limiter. Nothing in here waits, locks or asks for memory once it has been made.
//! Every voice is the same small instrument, told by a `Patch` what it is: breath through a gap, a body that rings, grains that fall, a wheel that hums, two things that stick and slip.
use glam::{Quat, Vec3};
use std::{cell::UnsafeCell, f32::consts::{PI, TAU}, mem::MaybeUninit, sync::{atomic::{AtomicU32, AtomicUsize, Ordering::*}, Arc}};

pub const VOICES: usize = 64; pub const TAPS: usize = 14; const LINES: usize = 16; const B: usize = 32;

// ---- what a voice is told
/// rises over a, holds h, falls by 60 dB over d seconds; h = INFINITY for things that go on
#[derive(Clone, Copy, Debug)] pub struct Env3 { pub a: f32, pub h: f32, pub d: f32 }
pub const ON: Env3 = Env3 { a: 0.05, h: f32::INFINITY, d: 1.0 };
pub const fn env(a: f32, h: f32, d: f32) -> Env3 { Env3 { a, h, d } }
/// noise between lo and hi Hz with rms `amp`; tone 0 white .. 1 pink; q > 0 = one narrow band in the middle instead. wob: how deep its strength wanders and how often per second; slide: the same wandering moves the band by so many octaves
#[derive(Clone, Copy, Debug)] pub struct Air { pub lo: f32, pub hi: f32, pub amp: f32, pub env: Env3, pub pink: f32, pub q: f32, pub wob: f32, pub rate: f32, pub slide: f32, /// steady gliding, octaves per second
    pub bend: f32 }
/// little separate events at random moments: `rate` per second, each ringing `ring` seconds at a pitch between lo and hi, sliding by `rise` octaves per second (bubbles rise). strike: how much of each goes into the modes
#[derive(Clone, Copy, Debug)] pub struct Grains { pub rate: f32, pub lo: f32, pub hi: f32, pub ring: f32, pub amp: f32, pub env: Env3, pub rise: f32, pub strike: f32, /// 0 evenly scattered in time .. 1 in flurries
    pub clump: f32 }
/// a turning or buzzing thing: hz of its cycle, edge 1 round .. 80 sharp, how far its pitch drifts (share) and its strength wanders
#[derive(Clone, Copy, Debug)] pub struct Tone { pub hz: f32, pub edge: f32, pub amp: f32, pub drift: f32, pub wob: f32, /// chop: how far the noise bands follow the same cycle
    pub chop: f32, pub env: Env3 }
/// stick and slip: jerks per second at the start and the end, how uneven, how hard. They only sound through the modes
#[derive(Clone, Copy, Debug)] pub struct Slip { pub r0: f32, pub r1: f32, pub uneven: f32, pub amp: f32, pub env: Env3 }
/// one small dry sound at a known moment: seconds from the start, Hz, seconds to -60 dB, strength
#[derive(Clone, Copy, Debug)] pub struct Tick { pub at: f32, pub hz: f32, pub ring: f32, pub amp: f32 }
pub const TICKS: usize = 16;
#[derive(Clone, Copy, Debug)] pub struct Patch { /// seconds before it starts; seconds it lasts at most
    pub wait: f32, pub len: f32, pub gain: f32, pub air: [Air; 2], pub grains: [Grains; 2], /// in order of time; strength 0 ends the list. tap: how far they ring the modes too
    pub ticks: [Tick; TICKS], pub tap: f32, /// Hz, seconds to -60 dB, amplitude
    pub modes: [[f32; 3]; 6], /// length and strength of the blow that rings them at the start
    pub blow: [f32; 2], pub tone: Tone, pub slip: Slip, /// the modes glide, octaves per second (a bubble closes and its note rises)
    pub bend: f32, /// everything leaves through a low-pass here
    pub dull: f32 }
pub const NO_AIR: Air = Air { lo: 100.0, hi: 1000.0, amp: 0.0, env: ON, pink: 0.0, q: 0.0, wob: 0.0, rate: 0.3, slide: 0.0, bend: 0.0 };
pub const NO_GRAINS: Grains = Grains { rate: 0.0, lo: 500.0, hi: 2000.0, ring: 0.01, amp: 0.0, env: ON, rise: 0.0, strike: 0.0, clump: 0.0 };
impl Default for Patch { fn default() -> Self { Patch { wait: 0.0, len: f32::INFINITY, gain: 1.0, air: [NO_AIR; 2], grains: [NO_GRAINS; 2], ticks: [Tick { at: 0.0, hz: 1000.0, ring: 0.002, amp: 0.0 }; TICKS], tap: 0.0, modes: [[0.0; 3]; 6], blow: [0.0; 2], tone: Tone { hz: 0.0, edge: 2.0, amp: 0.0, drift: 0.0, wob: 0.0, chop: 0.0, env: ON }, slip: Slip { r0: 0.0, r1: 0.0, uneven: 0.3, amp: 0.0, env: ON }, bend: 0.0, dull: 0.0 } } }
/// where a voice is heard from: its place in the world (or that of the opening it comes through), what is lost on the way, how much of it feeds the room
#[derive(Clone, Copy, Debug)] pub struct Place { pub pos: Vec3, pub gain: f32, pub cut: f32, pub wet: f32, /// metres it is wide: nearer than that it is all round one and grows no louder
    pub size: f32 }
/// one wall as heard: the way to it, metres, share given back, what is left of the highs (Hz)
#[derive(Clone, Copy, Debug, Default)] pub struct Tap { pub dir: Vec3, pub dist: f32, pub gain: f32, pub cut: f32 }
#[derive(Clone, Copy, Debug)] pub struct Room { /// mean way between two walls, m
    pub path: f32, /// seconds to -60 dB: low, middle, high
    pub rt: [f32; 3], /// strength of the late sound against the direct sound at 1 m
    pub level: f32 }
#[derive(Clone, Copy)] pub enum Msg { Start(u8, u32, Patch, Place), Move(u8, Place), /// live hands on a voice: strength of all, brightness, strength of the second noise, rate of grains
    Hands(u8, [f32; 4]), Stop(u8, f32), Wall(u8, Tap), Room(Room), /// the head: place and turning (VR hands its pose in here)
    Head(Vec3, Quat), /// noise of the air itself, rms; its brightness
    Still(f32, f32), /// the ears are under water, 0..1
    Under(f32), Loud(f32), Hush }

// ---- one writer, one reader, no locks
pub struct Ring { buf: Box<[UnsafeCell<MaybeUninit<Msg>>]>, head: AtomicUsize, tail: AtomicUsize, /// the card's clock and rate, for the writer to look at; counts restarts of the device
    pub rate: AtomicU32, pub born: AtomicU32 }
unsafe impl Sync for Ring {} unsafe impl Send for Ring {}
impl Ring {
    pub fn new() -> Arc<Ring> { Arc::new(Ring { buf: (0..2048).map(|_| UnsafeCell::new(MaybeUninit::uninit())).collect(), head: 0.into(), tail: 0.into(), rate: 48000.into(), born: 0.into() }) }
    /// only the game thread calls this. Full = dropped
    pub fn put(&self, m: Msg) -> bool { let h = self.head.load(Relaxed); if h - self.tail.load(Acquire) >= self.buf.len() { return false; } unsafe { (*self.buf[h % self.buf.len()].get()).write(m); } self.head.store(h + 1, Release); true }
    pub fn room(&self) -> usize { self.buf.len() - (self.head.load(Relaxed) - self.tail.load(Acquire)) }
    /// only the sound thread calls this
    fn get(&self) -> Option<Msg> { let t = self.tail.load(Relaxed); if t == self.head.load(Acquire) { return None; } let m = unsafe { (*self.buf[t % self.buf.len()].get()).assume_init_read() }; self.tail.store(t + 1, Release); Some(m) }
}

// ---- small tools
#[derive(Clone, Copy)] struct Dice(u32);
impl Dice { fn u(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x } fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16777216.0 } fn w(&mut self) -> f32 { self.u() as i32 as f32 / 2147483648.0 } }
/// exp(-k) I0(k): the mean of exp(k (cos - 1)) over a turn
fn i0e(k: f32) -> f32 { if k < 3.75 { let t = (k / 3.75) * (k / 3.75); (1.0 + t * (3.5156 + t * (3.0899 + t * (1.2067 + t * (0.2660 + t * 0.0361))))) * (-k).exp() } else { let t = 3.75 / k; (0.39894 + t * (0.01329 + t * 0.00225)) / k.sqrt() } }
fn pole(hz: f32, sr: f32) -> f32 { 1.0 - (-TAU * (hz / sr).min(0.49)).exp() }
/// two-pole filter that may be moved while it runs
#[derive(Clone, Copy, Default)] struct Svf { a: f32, b: f32, g: f32, k: f32, h: f32 }
impl Svf { fn set(&mut self, hz: f32, q: f32, sr: f32) { self.g = (PI * (hz / sr).clamp(0.0002, 0.45)).tan(); self.k = 1.0 / q; self.h = 1.0 / (1.0 + self.g * (self.g + self.k)); }
    /// (low, band with unit peak, high)
    #[inline] fn go(&mut self, x: f32) -> (f32, f32, f32) { let v3 = x - self.b; let v1 = self.h * (self.a + self.g * v3); let v2 = self.b + self.g * v1; self.a = 2.0 * v1 - self.a; self.b = 2.0 * v2 - self.b; (v2, v1 * self.k, x - self.k * v1 - v2) } }
/// a value that wanders between -1 and 1 and never comes back the same way
#[derive(Clone, Copy, Default)] struct Slow { a: f32, b: f32, t: f32, sp: f32 }
impl Slow { fn go(&mut self, rate: f32, dt: f32, d: &mut Dice) -> f32 { self.t += dt * rate * self.sp; if self.t >= 1.0 || self.sp == 0.0 { self.t = 0.0; self.a = self.b; self.b = d.w(); self.sp = 0.55 + 1.1 * d.f(); } let t = self.t * self.t * (3.0 - 2.0 * self.t); self.a + (self.b - self.a) * t } }
#[derive(Clone, Copy, Default)] struct Rotor { x: f32, y: f32, c: f32, s: f32, w: f32, r: f32, amp: f32 }
impl Rotor { fn set(&mut self, hz: f32, t60: f32, sr: f32) { self.w = TAU * (hz / sr).min(0.45); self.r = (-6.9078 / (t60.max(1e-4) * sr)).exp(); self.c = self.r * self.w.cos(); self.s = self.r * self.w.sin(); }
    #[inline] fn go(&mut self, e: f32) -> f32 { let x = self.x + e; self.x = x * self.c - self.y * self.s; self.y = x * self.s + self.y * self.c; self.y } fn quiet(&self) -> bool { self.x.abs() + self.y.abs() < 1e-6 } }
fn shape(e: &Env3, t: f32) -> f32 { if t < e.a { let q = t / e.a; return q * q * (3.0 - 2.0 * q); } let t = t - e.a - e.h; if t <= 0.0 { 1.0 } else { (-6.9078 * t / e.d.max(1e-4)).exp() } }

#[derive(Clone, Copy, Default)] struct AirS { lo: Svf, hi: Svf, slow: Slow, slow2: Slow, p: [f32; 3], g: f32, g0: f32, norm: f32 }
struct Voice { on: bool, p: Patch, d: Dice, t: f32, air: [AirS; 2], pool: [Rotor; 12], next: usize, tick: usize, modes: [Rotor; 6], flurry: [Slow; 2], ph: f32, drift: Slow, wob: Slow, slip: f32, jerk: f32, jerk_n: f32, blow: f32, dull: f32, out: f32, /// fading away: gain lost per second
    fade: f32, life: f32, hands: [f32; 4], want: [f32; 4], place: Place, goal: Place, cut: [f32; 2], line: [f32; 256], at: usize, ear: [Ear; 2], fresh: bool, felt: f32 }
#[derive(Clone, Copy, Default)] struct Ear { late: f32, gain: f32, x1: f32, y1: f32, b0: f32, b1: f32, a1: f32, pinna: f32, back: f32 }
impl Voice {
    fn new() -> Voice { Voice { on: false, p: Patch::default(), d: Dice(1), t: 0.0, air: [AirS::default(); 2], pool: [Rotor::default(); 12], next: 0, tick: 0, modes: [Rotor::default(); 6], flurry: [Slow::default(); 2], ph: 0.0, drift: Slow::default(), wob: Slow::default(), slip: 0.0, jerk: 0.0, jerk_n: 0.0, blow: 0.0, dull: 0.0, out: 0.0, fade: 0.0, life: 1.0, hands: [1.0; 4], want: [1.0; 4], place: Place { pos: Vec3::ZERO, gain: 0.0, cut: 2e4, wet: 0.0, size: 0.3 }, goal: Place { pos: Vec3::ZERO, gain: 0.0, cut: 2e4, wet: 0.0, size: 0.3 }, cut: [0.0; 2], line: [0.0; 256], at: 0, ear: [Ear::default(); 2], fresh: true, felt: 0.0 } }
    fn start(&mut self, seed: u32, p: Patch, at: Place, sr: f32) {
        *self = Voice::new(); self.on = true; self.p = p; self.d = Dice(seed | 1); for _ in 0..4 { self.d.u(); } self.t = -p.wait; self.place = at; self.goal = at; self.ph = self.d.f() * TAU;
        for (s, a) in self.air.iter_mut().zip(&p.air) { let w = if a.q > 0.0 { (a.lo * a.hi).sqrt() / a.q * 1.57 } else { (a.hi - a.lo).max(30.0) }; s.norm = 1.732 * if a.pink > 0.5 { 1.25 / ((a.hi / a.lo.max(20.0)).ln().max(0.2)).sqrt() } else { (sr * 0.5 / w).sqrt() }; }
        for (m, q) in self.modes.iter_mut().zip(&p.modes) { if q[2] != 0.0 { m.set(q[0], q[1], sr); m.amp = q[2]; } }
        if !p.len.is_finite() { self.life = 0.0; } // what goes on is faded in
    }
    /// one block of its own sound, into o
    fn make(&mut self, o: &mut [f32; B], sr: f32) {
        let dt = 1.0 / sr; let bt = B as f32 * dt; *o = [0.0; B]; let first = if self.t < 0.0 { ((-self.t * sr) as usize).min(B) } else { 0 }; let t0 = self.t; self.t += bt; if first >= B { return; } let t = (t0 + bt * 0.5).max(0.0);
        for i in 0..4 { self.hands[i] += (self.want[i] - self.hands[i]) * (1.0 - (-bt / 0.04).exp()); }
        let turn = if self.p.tone.hz > 0.0 { let dr = 1.0 + self.p.tone.drift * self.drift.go(0.23, bt, &mut self.d); TAU * self.p.tone.hz * dr * dt } else { 0.0 };
        let tw = 1.0 + self.p.tone.wob * self.wob.go(0.7, bt, &mut self.d); let edge = self.p.tone.edge; let mean = i0e(edge); let tnorm = 1.0 / (i0e(edge * 2.0) - mean * mean).max(1e-4).sqrt(); let ta = self.p.tone.amp * tw * shape(&self.p.tone.env, t) * tnorm;
        let mut wheel = [0.0f32; B]; if turn > 0.0 { for w in wheel.iter_mut().skip(first) { self.ph += turn; if self.ph > TAU { self.ph -= TAU; } *w = (edge * (self.ph.cos() - 1.0)).exp() - mean; } if ta > 0.0 { for i in first..B { o[i] += wheel[i] * ta; } } }
        let chop = self.p.tone.chop;
        for k in 0..2 { let a = self.p.air[k]; if a.amp == 0.0 { continue; } let e = shape(&a.env, t); let s = &mut self.air[k]; let w = if a.wob + a.slide.abs() > 0.0 { s.slow.go(a.rate, bt, &mut self.d) * 0.7 + s.slow2.go(a.rate * 3.17, bt, &mut self.d) * 0.3 } else { 0.0 }; let mv = 2f32.powf(a.slide * w + a.bend * t.min(8.0)) * self.hands[1]; let g = a.amp * s.norm * e * (1.0 + a.wob * w).max(0.0) * if k == 1 { self.hands[2] } else { 1.0 }; if e < 1e-5 { continue; }
            if a.q > 0.0 { s.lo.set((a.lo * a.hi).sqrt() * mv, a.q, sr); } else { s.lo.set(a.lo * mv.min(1.6), 0.6, sr); s.hi.set(a.hi * mv, 0.6, sr); } s.g0 = s.g; s.g = g;
            for i in first..B { let mut x = self.d.w(); if a.pink > 0.0 { s.p[0] = 0.99765 * s.p[0] + x * 0.0990460; s.p[1] = 0.96300 * s.p[1] + x * 0.2965164; s.p[2] = 0.57000 * s.p[2] + x * 1.0526913; let q = (s.p[0] + s.p[1] + s.p[2] + x * 0.1848) * 0.45; x += (q - x) * a.pink; } let y = if a.q > 0.0 { s.lo.go(x).1 } else { let h = s.lo.go(x).2; s.hi.go(h).0 }; let u = i as f32 / B as f32; o[i] += y * (s.g0 + (s.g - s.g0) * u) * if chop > 0.0 { (1.0 - chop + chop * 2.2 * (wheel[i] + mean)).max(0.0) } else { 1.0 }; } }
        let mut hit = [0.0f32; B]; let mut fresh = [false; 12];
        for k in 0..2 { let g = self.p.grains[k]; if g.rate == 0.0 { continue; } let e = shape(&g.env, t); if e < 1e-3 { continue; } let f = if g.clump > 0.0 { let v = self.flurry[k].go(2.3 + 3.0 * g.clump, bt, &mut self.d); (1.0 - g.clump + g.clump * 3.0 * v.max(0.0).powi(2) * 2.0).max(0.0) } else { 1.0 }; let odds = ((g.rate * e.max(0.15) * f * self.hands[3] * dt).min(0.9) * 4294967296.0) as u32;
            for i in first..B { if self.d.u() < odds { let v = self.d.f(); let v = v * v * v * 0.95 + 0.05; let a = g.amp * e * v * 1.6; if g.strike > 0.0 { hit[i] += g.strike * v; } if a > 0.0 { let n = self.next; self.next = (n + 1) % 12; let hz = g.lo * (g.hi / g.lo).powf(self.d.f()); let ring = g.ring * (0.5 + self.d.f()) * (g.lo / hz).powf(0.35); let r = &mut self.pool[n]; let keep = (r.x, r.y); r.set(hz, ring, sr); r.x = keep.0 * 0.3; r.y = keep.1; r.x += if v > 0.5 { a } else { -a }; r.amp = g.rise; } } } }
        while let Some(q) = self.p.ticks.get(self.tick).filter(|q| q.amp != 0.0 && q.at < t0 + bt) { self.tick += 1; let i = (((q.at - t0).max(0.0) * sr) as usize).min(B - 1); let n = self.next; self.next = (n + 1) % 12; let r = &mut self.pool[n]; let keep = (r.x, r.y); r.set(q.hz, q.ring, sr); r.amp = 0.0; r.x = keep.0; r.y = keep.1; for v in o.iter_mut().take(i).skip(first) { *v += r.go(0.0); } r.x += q.amp; hit[i] += q.amp.abs() * self.p.tap; for v in o.iter_mut().skip(i) { *v += r.go(0.0); } fresh[n] = true; }
        for (n, r) in self.pool.iter_mut().enumerate() { if fresh[n] || r.quiet() { continue; } if r.amp != 0.0 { let w = (r.w * 2f32.powf(r.amp * bt)).min(2.4); r.w = w; r.c = r.r * w.cos(); r.s = r.r * w.sin(); } for v in o.iter_mut().skip(first) { *v += r.go(0.0); } }
        let sl = self.p.slip; if sl.amp > 0.0 { let e = shape(&sl.env, t); let q = (t / (sl.env.a + sl.env.h.min(60.0) + sl.env.d)).min(1.0); let rate = sl.r0 * (sl.r1 / sl.r0).powf(q); for h in hit.iter_mut().skip(first) { self.slip += rate * dt * self.jerk_n; if self.slip >= 1.0 || self.jerk_n == 0.0 { self.slip = 0.0; self.jerk_n = 1.0 + sl.uneven * self.d.w() * 0.9; self.jerk = sl.amp * e * (0.4 + 0.6 * self.d.f()); } self.jerk *= 0.80; *h += self.jerk * 0.2; } }
        if self.p.blow[1] != 0.0 { let n = (self.p.blow[0] * sr).max(2.0); if self.blow < n { for h in hit.iter_mut().skip(first) { if self.blow < n { *h += self.p.blow[1] * (1.0 - (TAU * (self.blow + 0.5) / n).cos()) / n; self.blow += 1.0; } } } }
        for m in self.modes.iter_mut() { if m.amp == 0.0 { continue; } if self.p.bend != 0.0 { m.w = (m.w * 2f32.powf(self.p.bend * bt)).min(2.4); m.c = m.r * m.w.cos(); m.s = m.r * m.w.sin(); } for i in first..B { let y = m.go(hit[i] * m.amp); o[i] += y; } if m.quiet() { m.x = 0.0; m.y = 0.0; } }
        if self.p.dull > 0.0 { let a = pole(self.p.dull * self.hands[1], sr); for v in o.iter_mut() { self.dull += a * (*v - self.dull); *v = self.dull; } }
        let l0 = self.life; if self.fade > 0.0 { self.life -= self.fade * bt; if self.life <= 0.0 { self.on = false; self.life = 0.0; } } else if self.life < 1.0 { self.life = (self.life + bt / 0.7).min(1.0); }
        if self.t > self.p.len { self.on = false; self.life = 0.0; } let (g0, g1) = (l0 * l0 * self.p.gain * self.hands[0], self.life * self.life * self.p.gain * self.hands[0]); let g0 = if self.out == 0.0 { g1 } else { g0 }; self.out = 1.0; for (i, v) in o.iter_mut().enumerate() { *v *= g0 + (g1 - g0) * i as f32 / B as f32; }
    }
}
/// a wide thing close by has no side
fn vec3x(h: Vec3, f: f32) -> Vec3 { let l = h.length(); Vec3::new(h.x * f, h.y, h.z - (1.0 - f) * l) }
const HEAD: f32 = 0.0875; const C: f32 = 343.0;
/// a round head of 8.75 cm: how late (samples) and how shaded a sound from `v` (x right, y up, z behind) comes to an ear on side s
fn listen(v: Vec3, s: f32, sr: f32) -> Ear {
    let v = v.normalize_or(Vec3::NEG_Z); let cos = (v.x * s).clamp(-1.0, 1.0); let th = cos.acos(); // angle between the ear's axis and the sound
    let late = HEAD / C * if th < PI * 0.5 { 1.0 - cos } else { 1.0 + th - PI * 0.5 }; let al = 1.05 + 0.95 * (th / (150f32.to_radians()) * PI).min(PI * 1.2).cos(); // Brown and Duda's one pole, one zero shadow
    let w0 = C / HEAD; let k = 2.0 * sr; let d = 2.0 * w0 + k; Ear { late: late * sr, gain: 1.0, b0: (2.0 * w0 + al * k) / d, b1: (2.0 * w0 - al * k) / d, a1: (2.0 * w0 - k) / d, back: ((v.z.max(0.0)) * 0.42 + (-v.y).max(0.0) * 0.30 - v.y.max(0.0) * 0.10).clamp(-0.1, 0.55), ..Default::default() } }

/// the late sound of a room: sixteen ways of different length that all feed each other, each losing what the walls and the air take
struct Hall { buf: Vec<f32>, mask: usize, cap: usize, at: usize, len: [f32; LINES], lo: [f32; LINES], hi: [f32; LINES], g: [[f32; 3]; LINES], out: f32, out_t: f32, room: Room, in_g: f32, in_t: f32, wave: f32, al: f32, ah: f32, pre: [[f32; 1024]; 2], pat: usize, /// half the ways breathe a little, so that no note stays
    sway: [(f32, f32); LINES / 2] }
impl Hall {
    fn new(sr: f32) -> Hall { let cap = ((sr * 0.30) as usize).next_power_of_two(); let mut h = Hall { buf: vec![0.0; cap * LINES], mask: cap - 1, cap, at: 0, len: [100.0; LINES], lo: [0.0; LINES], hi: [0.0; LINES], g: [[0.0; 3]; LINES], out: 0.0, out_t: 0.0, room: Room { path: 3.0, rt: [0.3; 3], level: 0.0 }, in_g: 0.0, in_t: 0.0, wave: 0.0, al: pole(260.0, sr), ah: pole(2900.0, sr), pre: [[0.0; 1024]; 2], pat: 0, sway: [(2.0, 0.0); LINES / 2] }; h.build(3.0, sr); h }
    fn build(&mut self, path: f32, sr: f32) { self.room.path = path; let m = (path / C * sr).clamp(sr * 0.0032, self.cap as f32 * 0.52); for i in 0..LINES { let u = (i as f32 + 0.5) / LINES as f32; let j = ((i as f32 * 12.9898).sin() * 43758.547).fract().abs(); let l = m * (0.38 * (1.0 - u) + u * 1.75 + 0.09 * (j - 0.5)) * 0.94; self.len[i] = l.floor(); if i > 0 && self.len[i] <= self.len[i - 1] { self.len[i] = self.len[i - 1] + 3.0; } self.len[i] = self.len[i].min(self.cap as f32 - 8.0); } }
    fn tune(&mut self, r: &Room, sr: f32) { let path = self.room.path; self.room = *r; self.room.path = path; let mean = self.len.iter().sum::<f32>() / LINES as f32; for i in 0..LINES { for b in 0..3 { self.g[i][b] = 10f32.powf(-3.0 * self.len[i] / (r.rt[b].clamp(0.05, 14.0) * 1.16 * sr)); } }
        // each turn through the lines gives back half of what is in them to each ear; the sum of all turns is made to be level^2
        let t = r.rt[1].clamp(0.05, 14.0); let sum = 0.5 * t * sr / (13.8155 * mean); let want = r.level * 1.4 / (sum + 0.5).sqrt(); self.out_t = want; }
    #[inline] fn go(&mut self, x: f32) -> (f32, f32) {
        self.in_g += (self.in_t - self.in_g) * 0.0004; self.out += (self.out_t - self.out) * 0.0003; let mut x = x * self.in_g; for (k, n) in [(0usize, 211usize), (1, 487)] { let i = (self.pat + 1024 - n) & 1023; let d = self.pre[k][i]; let v = x - 0.6 * d; self.pre[k][self.pat] = v; x = d + 0.6 * v; } self.pat = (self.pat + 1) & 1023;
        let mut v = [0.0f32; LINES]; for i in 0..LINES { let base = i * self.cap; let l = self.len[i]; let y = if i % 2 == 1 { self.sway[i / 2].0 += self.sway[i / 2].1; let f = l - self.sway[i / 2].0; let n = f as usize; let q = f - n as f32; let a = self.buf[base + ((self.at + self.cap - n) & self.mask)]; let b = self.buf[base + ((self.at + self.cap - n - 1) & self.mask)]; a + (b - a) * q } else { self.buf[base + ((self.at + self.cap - l as usize) & self.mask)] };
            let g = &self.g[i]; self.lo[i] += self.al * (y - self.lo[i]); self.hi[i] += self.ah * (y - self.hi[i]); v[i] = g[0] * self.lo[i] + g[1] * (self.hi[i] - self.lo[i]) + g[2] * (y - self.hi[i]); }
        let (mut l, mut r) = (0.0, 0.0); for i in 0..LINES { let s = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 }; if i % 2 == 0 { l += v[i] * s; } else { r += v[i] * s; } }
        let mut h = 1; while h < LINES { let mut i = 0; while i < LINES { for j in i..i + h { let (a, b) = (v[j], v[j + h]); v[j] = a + b; v[j + h] = a - b; } i += h * 2; } h *= 2; }
        for i in 0..LINES { let s = if (i * 5 + i / 3) % 2 == 0 { 0.25 } else { -0.25 }; self.buf[i * self.cap + self.at] = v[i] * 0.25 + x * s + 1e-18; } self.at = (self.at + 1) & self.mask; if self.at & 63 == 0 { self.wave += 64.0 / 48000.0; if self.wave > 3000.0 { self.wave = 0.0; } let d = (self.len[0] * 0.03).clamp(3.0, 9.0); for k in 0..LINES / 2 { let to = d * (1.5 + (self.wave * (1.3 + k as f32 * 0.37) + k as f32 * 1.7).sin()); self.sway[k].1 = (to - self.sway[k].0) / 64.0; } } (l * self.out, r * self.out) }
}
#[derive(Clone, Copy, Default)] struct TapS { now: Tap, goal: Tap, open: f32, lp: f32, ear: [Ear; 2], len: f32 }

pub struct Mixer { ring: Arc<Ring>, pub sr: f32, voices: Vec<Voice>, halls: [Hall; 2], live: usize, wait: f32, late: Vec<f32>, lat: usize, gap: f32, taps: [TapS; TAPS], early: Vec<f32>, eat: usize, eye: Vec3, look: Quat, eye_t: Vec3, look_t: Quat, still: [f32; 4], dice: Dice, sn: [f32; 6], loud: f32, loud_t: f32, hold: [f32; 512], hat: usize, peak: f32, duck: f32, buf: [[f32; 2]; B], used: usize, dc: [f32; 4], deep: f32, deep_t: f32, mud: [f32; 4], /// what went out, for whoever wants to look
    pub most: f32 }
impl Mixer {
    pub fn new(ring: Arc<Ring>, sr: f32) -> Mixer { ring.rate.store(sr as u32, Relaxed); Mixer { ring, sr, voices: (0..VOICES).map(|_| Voice::new()).collect(), halls: [Hall::new(sr), Hall::new(sr)], live: 0, wait: 0.0, late: vec![0.0; ((sr * 0.10) as usize).next_power_of_two()], lat: 0, gap: 0.0, taps: [TapS::default(); TAPS], early: vec![0.0; ((sr * 0.45) as usize).next_power_of_two()], eat: 0, eye: Vec3::ZERO, look: Quat::IDENTITY, eye_t: Vec3::ZERO, look_t: Quat::IDENTITY, still: [0.0, 900.0, 0.0, 900.0], dice: Dice(0x1234567), sn: [0.0; 6], loud: 0.0, loud_t: 1.0, hold: [0.0; 512], hat: 0, peak: 0.0, duck: 1.0, buf: [[0.0; 2]; B], used: B, dc: [0.0; 4], deep: 0.0, deep_t: 0.0, mud: [0.0; 4], most: 0.0 } }
    #[cfg_attr(not(windows), allow(dead_code))] pub fn retune(&mut self, sr: f32) { if sr != self.sr { *self = Mixer::new(self.ring.clone(), sr); } }
    fn hear(&mut self, m: Msg) { if let Msg::Start(_, _, _, at) | Msg::Move(_, at) = &m { if !(at.pos.is_finite() && at.gain.is_finite() && at.cut > 1.0 && at.wet.is_finite()) { return; } } if let Msg::Head(p, q) = &m { if !p.is_finite() || !(q.length_squared() > 0.5) { return; } } if let Msg::Room(r) = &m { if !(r.path.is_finite() && r.level.is_finite() && r.rt.iter().all(|t| t.is_finite())) { return; } } if let Msg::Wall(_, t) = &m { if !(t.dir.is_finite() && t.dist.is_finite() && t.gain.is_finite()) { return; } } match m {
        Msg::Start(i, s, p, at) => { let sr = self.sr; if let Some(v) = self.voices.get_mut(i as usize) { v.start(s, p, at, sr); } }
        Msg::Move(i, at) => if let Some(v) = self.voices.get_mut(i as usize) { v.goal = at; }, Msg::Hands(i, h) => if let Some(v) = self.voices.get_mut(i as usize) { v.want = h; }, Msg::Stop(i, t) => if let Some(v) = self.voices.get_mut(i as usize) { v.fade = 1.0 / t.max(0.01); },
        Msg::Wall(i, t) => if let Some(q) = self.taps.get_mut(i as usize) { q.goal = t; }, Msg::Head(p, q) => { if p.distance(self.eye_t) > 6.0 { self.eye = p; self.look = q; } self.eye_t = p; self.look_t = q; }
        Msg::Room(r) => { let sr = self.sr; let r = Room { path: r.path.clamp(0.5, 60.0), rt: r.rt, level: r.level.clamp(0.0, 4.0) }; let r = Room { path: r.path.max(r.rt[1] * 5.0), ..r }; // a small hard room has far more notes of its own than sixteen short ways: longer ones stand in for them, the near walls are heard as echoes of their own
            let k = r.path / self.halls[self.live].room.path; if (k > 1.45 || k < 0.69) && self.wait <= 0.0 { self.halls[self.live].in_t = 0.0; self.live = 1 - self.live; let h = &mut self.halls[self.live]; h.buf.fill(0.0); h.lo = [0.0; LINES]; h.hi = [0.0; LINES]; h.in_g = 0.0; h.build(r.path, sr); self.wait = 0.8; } let h = &mut self.halls[self.live]; h.in_t = 1.0; h.tune(&r, sr); }
        Msg::Still(a, hz) => { self.still[2] = a; self.still[3] = hz; } Msg::Under(u) => self.deep_t = if u.is_finite() { u.clamp(0.0, 1.0) } else { 0.0 }, Msg::Loud(g) => self.loud_t = g, Msg::Hush => for v in &mut self.voices { if v.on && v.fade == 0.0 { v.fade = 2.5; } } } }
    fn block(&mut self) {
        while let Some(m) = self.ring.get() { self.hear(m); } let sr = self.sr; let bt = B as f32 / sr; self.wait -= bt; let k = 1.0 - (-bt / 0.012).exp(); self.eye += (self.eye_t - self.eye) * k; let q = if self.look.dot(self.look_t) < 0.0 { -self.look_t } else { self.look_t }; self.look = (self.look + (q - self.look) * k).normalize(); let inv = self.look.conjugate(); let eye = self.eye;
        let (mut dry, mut send, mut echo) = ([[0.0f32; 2]; B], [0.0f32; B], [0.0f32; B]); let mut o = [0.0f32; B];
        for v in &mut self.voices { if !v.on { continue; } v.make(&mut o, sr); if !o.iter().all(|x| x.abs() < 100.0) { v.on = false; continue; } let was = v.place; let g = v.goal; let kk = 1.0 - (-bt / 0.09).exp(); v.place.pos += (g.pos - v.place.pos) * (kk * 0.7); v.place.gain += (g.gain - v.place.gain) * kk; v.place.cut *= (g.cut / v.place.cut).powf(kk); v.place.wet += (g.wet - v.place.wet) * kk;
            let rel = v.place.pos - eye; let d = rel.length(); let h = inv * rel; let wide = v.place.size.max(0.3); let near = 1.0 / (d * d + wide * wide).sqrt(); let h = { let f = d / (d + wide * 0.35); vec3x(h, f) }; let a = pole((v.place.cut / (1.0 + d * 0.004)).min(20000.0), sr); let full = v.place.cut > 19000.0 && d < 12.0;
            if !full { for x in o.iter_mut() { v.cut[0] += a * (*x - v.cut[0]); v.cut[1] += a * (v.cut[0] - v.cut[1]); *x = v.cut[1]; } }
            // near by, the room hears a thing before the ears do; far off, its walls get less of it
            let wet0 = was.wet; let wet = v.place.wet; let far = 1.0 / (1.0 + 0.7 * d.max(wide)); for i in 0..B { let x = o[i] * (wet0 + (wet - wet0) * i as f32 / B as f32); send[i] += x; echo[i] += x * far; }
            let mut e = [listen(h, -1.0, sr), listen(h, 1.0, sr)]; for (s, e) in e.iter_mut().enumerate() { let side = if s == 0 { -HEAD } else { HEAD }; let de = (h - Vec3::X * side).length().max(0.12); e.gain = v.place.gain * near * (d.max(0.35) / de.max(0.30)).clamp(0.7, 1.4); if v.fresh { v.ear[s] = *e; } }
            v.fresh = false; let mut sum = 0.0; for x in &o { sum += x * x; } v.felt += (sum / B as f32 * (v.place.gain * near) * (v.place.gain * near) - v.felt) * 0.004; for i in 0..B { v.line[(v.at + i) & 255] = o[i]; }
            for s in 0..2 { let (p, n) = (v.ear[s], e[s]); let mut q = Ear { x1: p.x1, y1: p.y1, pinna: p.pinna, ..n }; let ab = pole(4200.0, sr); for i in 0..B { let u = i as f32 / B as f32; let l = p.late + (n.late - p.late) * u; let li = l as usize; let f = l - li as f32; let x0 = v.line[(v.at + i + 256 - li) & 255]; let x1 = v.line[(v.at + i + 255 - li) & 255]; let x = (x0 + (x1 - x0) * f) * (p.gain + (n.gain - p.gain) * u); let y = n.b0 * x + n.b1 * q.x1 - n.a1 * q.y1; q.x1 = x; q.y1 = y + 1e-20; q.pinna += ab * (y - q.pinna); dry[i][s] += y - (y - q.pinna) * (p.back + (n.back - p.back) * u); } v.ear[s] = q; } v.at = (v.at + B) & 255; }
        // the walls near by, one echo from each
        let n = self.early.len(); for i in 0..B { self.early[(self.eat + i) & (n - 1)] = echo[i]; } for t in &mut self.taps { let jump = (t.goal.dist - t.now.dist).abs() > 0.8 + 0.12 * t.now.dist; let o0 = t.open; if jump { t.open = (t.open - bt / 0.05).max(0.0); if t.open == 0.0 { t.now = t.goal; t.len = 0.0; } } else { t.open = (t.open + bt / 0.08).min(1.0); let m = (t.goal.dist - t.now.dist).clamp(-4.5 * bt, 4.5 * bt); t.now.dist += m; t.now.gain += (t.goal.gain - t.now.gain) * 0.01; t.now.cut += (t.goal.cut - t.now.cut) * 0.01; t.now.dir = t.goal.dir; } if t.now.gain < 1e-4 { continue; }
            let l1 = (2.0 * t.now.dist / C * sr).min(n as f32 - 200.0); let l0 = if t.len == 0.0 { l1 } else { t.len }; t.len = l1; let a = pole(t.now.cut.max(300.0), sr); let h = inv * t.now.dir; let g = 1.7 * t.now.gain / (2.0 * t.now.dist.max(0.4)); let e = [listen(h, -1.0, sr), listen(h, 1.0, sr)]; let p = if t.ear[0].b0 == 0.0 { e } else { t.ear }; let (mut z, mut r) = (t.lp, [p[0].y1, p[1].y1]);
            for i in 0..B { let u = i as f32 / B as f32; let gg = g * (o0 + (t.open - o0) * u); for s in 0..2 { let l = l0 + (l1 - l0) * u + p[s].late + (e[s].late - p[s].late) * u; let li = l as usize; let f = l - li as f32; let w = self.eat + i + 2 * n - li; let x = self.early[w & (n - 1)] * (1.0 - f) + self.early[(w - 1) & (n - 1)] * f; r[s] += a * (x - r[s]); let sh = 0.62 + 0.38 * if s == 0 { -h.x } else { h.x }; dry[i][s] += r[s] * gg * sh; } z = r[0]; } t.lp = z; t.ear = e; t.ear[0].y1 = r[0] + 1e-20; t.ear[1].y1 = r[1] + 1e-20; } self.eat = (self.eat + B) & (n - 1);
        let n = self.late.len(); let want = (self.halls[self.live].room.path / C * 0.75).min(0.075) * sr; let g0 = self.gap; self.gap += (want - self.gap) * 0.0015; for i in 0..B { self.late[(self.lat + i) & (n - 1)] = send[i]; } for i in 0..B { let l = g0 + (self.gap - g0) * i as f32 / B as f32; let k = l as usize; let f = l - k as f32; let j = self.lat + i + n - k; send[i] = self.late[j & (n - 1)] * (1.0 - f) + self.late[(j - 1) & (n - 1)] * f; } self.lat = (self.lat + B) & (n - 1); // a great space answers late
        for i in 0..B { for h in &mut self.halls { if h.in_t == 0.0 && h.in_g < 1e-3 && self.wait <= -6.0 { continue; } let (l, r) = h.go(send[i]); dry[i][0] += l; dry[i][1] += r; } }
        // the air itself, different at each ear
        { let s = &mut self.still; let kk = 1.0 - (-bt / 0.8).exp(); s[0] += (s[2] - s[0]) * kk; s[1] += (s[3] - s[1]) * kk; let a = pole(s[1], sr); let b = pole(45.0, sr); let nrm = s[0] * 1.732 * (sr * 0.5 / (s[1] * 1.2)).sqrt(); if s[0] > 1e-7 { for d in dry.iter_mut() { for e in 0..2 { let q = &mut self.sn[e * 3..e * 3 + 3]; q[0] += a * (self.dice.w() - q[0]); q[1] += a * (q[0] - q[1]); q[2] += b * (q[1] - q[2]); d[e] += (q[1] - q[2]) * nrm; } } } }
        // under water the drum of the ear hears little above some hundred hertz, both sides nearly the same, and the head hums along
        { let d0 = self.deep; self.deep += (self.deep_t - self.deep) * (1.0 - (-bt / 0.05).exp()); if self.deep > 0.001 { let a = pole(430.0, sr); for (i, d) in dry.iter_mut().enumerate() { let u = d0 + (self.deep - d0) * i as f32 / B as f32; for e in 0..2 { let m = &mut self.mud[e * 2..e * 2 + 2]; m[0] += a * (d[e] - m[0]); m[1] += a * (m[0] - m[1]); } let mid = (self.mud[1] + self.mud[3]) * 0.5; for e in 0..2 { let y = (mid * 0.7 + self.mud[e * 2 + 1] * 0.3) * 1.15; d[e] += (y - d[e]) * u; } } } }
        // never louder than the ear can take
        let look = ((sr * 0.0015) as usize).min(250); let l0 = self.loud; self.loud += (self.loud_t - self.loud) * (1.0 - (-bt / 0.06).exp()); let rel = 1.0 - (-1.0 / (0.25 * sr)).exp(); let att = 1.0 - (-1.0 / (0.0004 * sr)).exp();
        for i in 0..B { let g = l0 + (self.loud - l0) * i as f32 / B as f32; let mut x = [dry[i][0] * g, dry[i][1] * g]; for s in 0..2 { let y = x[s] - self.dc[s * 2] + 0.9993 * self.dc[s * 2 + 1]; self.dc[s * 2] = x[s]; self.dc[s * 2 + 1] = y; x[s] = if y.is_finite() { y } else { 0.0 }; } let p = x[0].abs().max(x[1].abs()); self.peak = if p > self.peak { p } else { self.peak + (p - self.peak) * rel }; let want = if self.peak > 0.60 { (0.60 + 0.25 * (1.0 - (-(self.peak - 0.60) / 0.5).exp())) / self.peak } else { 1.0 }; self.duck += (want - self.duck) * if want < self.duck { att } else { rel };
            let h = self.hat; let past = [self.hold[(h + 512 - look * 2) & 511], self.hold[(h + 513 - look * 2) & 511]]; self.hold[h] = x[0]; self.hold[h + 1] = x[1]; self.hat = (h + 2) & 511; for s in 0..2 { let y = past[s] * self.duck; let y = if y.abs() > 0.8 { y.signum() * (0.8 + 0.18 * ((y.abs() - 0.8) / 0.18).tanh()) } else { y }; self.most = self.most.max(y.abs()); self.buf[i][s] = y; } }
    }
    /// the strongest voices of the last moment: (slot, rms at the ear, metres, first noise), for looking into it
    pub fn who(&self) -> Vec<(usize, f32, f32, f32)> { let mut v: Vec<_> = self.voices.iter().enumerate().filter(|v| v.1.on).map(|(i, v)| (i, v.felt.sqrt(), v.place.pos.distance(self.eye), v.p.air[0].lo)).collect(); v.sort_by(|a, b| b.1.total_cmp(&a.1)); v }
    /// fills a card's buffer of any size and number of channels: the first two get the ears
    pub fn fill(&mut self, out: &mut [f32], ch: usize) { for f in out.chunks_mut(ch.max(1)) { if self.used >= B { self.block(); self.used = 0; } let v = self.buf[self.used]; self.used += 1; if ch == 1 { f[0] = (v[0] + v[1]) * 0.5; } else { f.fill(0.0); for (o, x) in f.iter_mut().zip(v) { *o = x; } } } }
    #[cfg(test)] pub fn hall_test(sr: f32, room: Room, secs: f32) -> Vec<(f32, f32)> { let mut h = Hall::new(sr); h.build(room.path, sr); h.tune(&room, sr); h.in_g = 1.0; h.in_t = 1.0; h.out = h.out_t; (0..(secs * sr) as usize).map(|i| h.go(if i == 0 { 1.0 } else { 0.0 })).collect() }
}
/// very small numbers are slow numbers: tell the processor to call them nothing
#[cfg_attr(not(windows), allow(dead_code))] pub fn flush_small() { #[cfg(target_arch = "x86_64")] unsafe { let mut c: u32 = 0; std::arch::asm!("stmxcsr [{0}]", "or dword ptr [{0}], 0x8040", "ldmxcsr [{0}]", in(reg) &mut c); } }
