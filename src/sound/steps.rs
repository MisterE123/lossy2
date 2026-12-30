//! Feet. A soft boot at a walk is a quiet thing: weight settling into the ground (a dull knock under 300 Hz, gone in a twentieth of a second), a few grains crushed one by one, seldom a drag of the sole.
//! Heel and toe are two different knocks a tenth of a second apart. No two steps are alike: weight, place, what lies underfoot and the moment all differ, and the left boot is not the right one.
use super::{dsp::*, field::Ground, places::*};
use crate::plan::Rng;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Gait { Walk, Run, /// one foot set beside the other
    Halt, Crawl, Land, /// a hand on the rock; afloat (no foot on anything)
    Climb, Swim }
/// what one ground answers. knock: Hz, seconds to -60 dB, strength; give: the soft body of the contact (lo, hi, strength, seconds); skin: what little is heard above it; grit: fewest, most, lo, hi Hz, seconds each rings, strength; drag: how often the sole drags, lo, hi, strength
struct Way { knock: [f32; 3], give: [f32; 4], skin: [f32; 4], grit: [f32; 6], drag: [f32; 4], /// how long the grains go on falling after the weight has come
    spread: f32 }
fn way(g: Ground) -> Way { use Ground::*; let w = |knock, give, skin, grit, drag, spread| Way { knock, give, skin, grit, drag, spread }; match g {
    Rock => w([94.0, 0.115, 1.0], [130.0, 430.0, 0.075, 0.080], [600.0, 2100.0, 0.0085, 0.022], [2.0, 9.0, 1500.0, 5200.0, 0.0016, 0.055], [0.16, 420.0, 2300.0, 0.0080], 0.13),
    WetRock => w([88.0, 0.120, 1.0], [110.0, 380.0, 0.085, 0.095], [420.0, 1500.0, 0.0120, 0.040], [1.0, 6.0, 1200.0, 3800.0, 0.0022, 0.045], [0.13, 320.0, 1700.0, 0.0080], 0.15),
    Silt => w([61.0, 0.130, 1.0], [70.0, 270.0, 0.110, 0.130], [200.0, 800.0, 0.0110, 0.090], [0.0, 3.0, 420.0, 1300.0, 0.0070, 0.030], [0.22, 160.0, 750.0, 0.0100], 0.20),
    Gravel => w([76.0, 0.090, 0.55], [150.0, 620.0, 0.060, 0.090], [500.0, 2600.0, 0.0060, 0.070], [11.0, 16.0, 800.0, 4600.0, 0.0034, 0.3600], [0.30, 700.0, 3000.0, 0.0060], 0.19),
    Rubble => w([84.0, 0.100, 0.75], [140.0, 520.0, 0.070, 0.090], [420.0, 1900.0, 0.0070, 0.040], [3.0, 11.0, 480.0, 3000.0, 0.0065, 0.2210], [0.25, 420.0, 2200.0, 0.0080], 0.22),
    Concrete | Brick | Plaster => w([106.0, 0.085, 0.90], [150.0, 500.0, 0.070, 0.055], [800.0, 2700.0, 0.0085, 0.014], [0.0, 6.0, 2000.0, 6200.0, 0.0013, 0.038], [0.14, 700.0, 3000.0, 0.0055], 0.10),
    Tile | Glass => w([122.0, 0.070, 0.75], [180.0, 640.0, 0.062, 0.045], [1000.0, 3400.0, 0.0120, 0.012], [0.0, 3.0, 2200.0, 6000.0, 0.0012, 0.026], [0.09, 900.0, 3300.0, 0.0050], 0.08),
    Plate => w([92.0, 0.140, 0.60], [120.0, 420.0, 0.055, 0.070], [500.0, 2300.0, 0.0060, 0.016], [0.0, 4.0, 1800.0, 5200.0, 0.0016, 0.030], [0.12, 600.0, 2800.0, 0.0050], 0.10),
    Grating => w([98.0, 0.090, 0.42], [160.0, 560.0, 0.042, 0.045], [700.0, 3000.0, 0.0055, 0.014], [0.0, 4.0, 1900.0, 5200.0, 0.0016, 0.030], [0.08, 800.0, 3000.0, 0.0045], 0.12),
    Lino | Rubber => w([100.0, 0.080, 0.90], [130.0, 430.0, 0.066, 0.055], [520.0, 1600.0, 0.0050, 0.016], [0.0, 1.0, 1800.0, 3600.0, 0.0012, 0.016], [0.10, 500.0, 2000.0, 0.0050], 0.08),
    Carpet | Cloth => w([72.0, 0.085, 0.80], [80.0, 270.0, 0.068, 0.085], [350.0, 1500.0, 0.0028, 0.060], [0.0, 0.0, 1500.0, 3000.0, 0.0010, 0.0], [0.16, 350.0, 1500.0, 0.0040], 0.08),
    Salt => w([72.0, 0.080, 0.55], [110.0, 520.0, 0.050, 0.070], [900.0, 3800.0, 0.0090, 0.035], [2.0, 8.0, 1600.0, 6500.0, 0.0012, 0.060], [0.12, 800.0, 4200.0, 0.0060], 0.14),
    Sand => w([60.0, 0.080, 0.42], [100.0, 480.0, 0.045, 0.100], [700.0, 4200.0, 0.0170, 0.1300], [0.0, 4.0, 1800.0, 4800.0, 0.0011, 0.022], [0.30, 600.0, 3600.0, 0.0070], 0.16),
    WetSand => w([65.0, 0.090, 0.65], [100.0, 420.0, 0.068, 0.090], [350.0, 2000.0, 0.0091, 0.0800], [0.0, 2.0, 900.0, 2600.0, 0.0030, 0.018], [0.18, 350.0, 1800.0, 0.0060], 0.14),
    Litter => w([64.0, 0.085, 0.50], [100.0, 470.0, 0.050, 0.095], [650.0, 3600.0, 0.0096, 0.1100], [6.0, 16.0, 800.0, 5400.0, 0.0017, 0.2640], [0.34, 600.0, 3600.0, 0.0065], 0.24),
    Grass => w([62.0, 0.085, 0.48], [95.0, 400.0, 0.050, 0.095], [650.0, 3400.0, 0.0145, 0.1300], [0.0, 3.0, 1300.0, 3800.0, 0.0013, 0.022], [0.32, 600.0, 3200.0, 0.0065], 0.18),
    Wood => w([88.0, 0.120, 0.70], [120.0, 430.0, 0.055, 0.060], [450.0, 1900.0, 0.0060, 0.016], [0.0, 2.0, 1600.0, 4200.0, 0.0014, 0.022], [0.12, 450.0, 2000.0, 0.0055], 0.10),
    Bone => w([110.0, 0.060, 0.55], [180.0, 700.0, 0.050, 0.050], [600.0, 2300.0, 0.0060, 0.020], [3.0, 10.0, 520.0, 2600.0, 0.0050, 0.110], [0.2, 500.0, 2400.0, 0.0060], 0.20),
    Water => w([70.0, 0.08, 0.2], [100.0, 400.0, 0.03, 0.08], [400.0, 1500.0, 0.0, 0.05], [0.0, 0.0, 1500.0, 3000.0, 0.001, 0.0], [0.0, 400.0, 1500.0, 0.0], 0.1),
} }
/// plates, bars and boards sing where they are struck: a mode with a node under the boot stays silent
fn sings(g: Ground, r: &mut Rng) -> Option<([[f32; 3]; 5], f32)> { use Ground::*; let (f, ratio, t, a, blow): (f32, [f32; 5], f32, f32, f32) = match g { Plate => (r.range(105.0, 175.0), [1.0, 1.73, 2.81, 4.13, 6.02], 0.30, 0.55, 0.0055), Grating => (r.range(270.0, 420.0), [1.0, 1.41, 2.76, 3.61, 5.40], 0.24, 1.1, 0.0020), Wood => (r.range(125.0, 210.0), [1.0, 1.62, 2.33, 3.71, 5.2], 0.095, 0.55, 0.005), _ => return None };
    let x = r.range(0.08, 0.92); let mut o = [[0.0; 3]; 5]; for (i, q) in ratio.iter().enumerate() { let node = ((i + 1) as f32 * std::f32::consts::PI * x).sin().abs(); o[i] = [f * q * r.range(0.985, 1.015), t * q.powf(-0.6) * r.range(0.7, 1.25), a * node * q.powf(-0.35)]; } Some((o, blow)) }
/// a handful of grains crushed one by one: most of them hardly heard, now and then a big one
fn grit(p: &mut Patch, n: usize, from: f32, span: f32, lo: f32, hi: f32, ring: f32, amp: f32, r: &mut Rng) { let mut v: Vec<Tick> = (0..n.min(TICKS)).map(|_| { let u = r.f(); let big = (0.045 * (1.0 - r.f() * 0.997).powf(-0.62)).min(0.6); let hz = lo * (hi / lo).powf(r.f()) * (1.0 - 0.35 * big); Tick { at: from + span * u * u.sqrt(), hz, ring: ring * r.range(0.5, 1.5), amp: amp * big * if r.chance(0.5) { 1.0 } else { -1.0 } } }).collect(); v.sort_by(|a, b| a.at.total_cmp(&b.at)); for (o, t) in p.ticks.iter_mut().zip(v) { *o = t; } }

/// one knock of the sole. weight 1 = a heel at a walk; slow: how gently it comes down (1 heel, 2 toe)
fn knock(g: Ground, weight: f32, slow: f32, wade: f32, tone: f32, r: &mut Rng) -> Patch {
    let w = way(g); let v = |r: &mut Rng, s: f32| 2f32.powf(r.about(0.0, s)); let mut p = Patch { len: 0.9, gain: STEP * weight * 10f32.powf(r.about(0.0, 0.075)), ..Default::default() }; let col = tone * v(r, 0.10); let rise = r.range(0.0055, 0.0085) * slow.sqrt();
    p.blow = [rise * 2.0, 1.0]; p.modes[0] = [w.knock[0] * col, w.knock[1] * v(r, 0.25), w.knock[2] * 0.52]; if let Some((m, b)) = sings(g, r) { p.blow[0] = b * slow; for (i, q) in m.iter().enumerate() { p.modes[i + 1] = *q; } p.modes[0][2] *= 0.6; } else { p.modes[1] = [w.knock[0] * col * r.range(1.55, 2.2), w.knock[1] * 0.6, w.knock[2] * r.range(0.25, 0.75)]; }
    let hard = weight.max(0.2).powf(0.35); p.air[0] = Air { pink: 0.5, ..AIR(w.give[0] * 1.2 * col, w.give[1] * 1.15 * v(r, 0.25) * hard, w.give[2] * 1.7 * v(r, 0.35), Env3 { a: rise, h: 0.0, d: w.give[3] * slow * v(r, 0.3) }) }; p.air[1] = AIR(w.skin[0] * v(r, 0.25), w.skin[1] * v(r, 0.3) * hard, w.skin[2] * 5.0 * v(r, 0.5), Env3 { a: 0.003 + rise * if w.skin[3] > 0.05 { 3.0 } else { 0.5 }, h: 0.0, d: w.skin[3] * v(r, 0.35) });
    let n = w.grit[0] + (w.grit[1] - w.grit[0]) * r.f() * if r.chance(0.3) { 0.3 } else { 1.0 }; grit(&mut p, (n * weight.min(1.6).sqrt() + 0.5) as usize, 0.004, w.spread * slow.sqrt(), w.grit[2], w.grit[3], w.grit[4], w.grit[5] * 6.0 * loose(g), r); if g == Ground::Grating { p.tap = 0.35; }
    if wade > 0.01 { let d = (wade / 0.4).min(1.0); p.gain *= 1.0 - 0.75 * d; p.dull = 1700.0 - 1300.0 * d; } p }
/// how loud a heel at a walk is, at one metre
const STEP: f32 = 0.140;
#[allow(non_snake_case)] fn AIR(lo: f32, hi: f32, amp: f32, env: Env3) -> Air { Air { lo, hi, amp, env, ..NO_AIR } }

/// one step: what sounds, how many seconds from now, how far ahead of the heel
pub fn footfall(g: Ground, gait: Gait, speed: f32, left: bool, wade: f32, r: &mut Rng) -> Vec<(Patch, f32, f32)> {
    let w = way(g); let (side, tone) = if left { (1.0, 1.0) } else { (0.90, 1.045) }; let mut o = vec![]; match gait {
        Gait::Walk | Gait::Halt => { let f = if gait == Gait::Halt { 0.38 } else { (speed / 2.9).clamp(0.12, 1.3).powf(1.5) } * side; let gap = (0.122 / (speed / 2.8).clamp(0.6, 1.25)) * r.range(0.82, 1.24); let flat = r.chance(0.05); // now and then the foot comes down whole
            if !flat && gait == Gait::Walk { o.push((knock(g, f, 1.0, wade, tone, r), 0.0, 0.0)); } o.push((knock(g, f * if flat { 0.85 } else { r.range(0.36, 0.62) }, 1.9, wade, tone * 0.93, r), if flat { 0.03 } else { gap }, 0.17));
            if loose(g) > 2.0 && wade < 0.02 { o.push((roll(g, f, r), gap * r.range(0.15, 0.6), 0.08)); }
            if r.chance(w.drag[0]) && wade < 0.05 { o.push((drag(g, &w, f, r), gap + r.range(0.09, 0.2), 0.14)); } if matches!(g, Ground::Rock | Ground::WetRock | Ground::Gravel | Ground::Rubble | Ground::Litter) && r.chance(0.045) { o.push((stone(g, r), gap + r.range(0.02, 0.24), 0.2)); } }
        // the whole weight comes down on the ball of the foot: deeper and longer, not faster copies of a walk
        Gait::Run => { let f = 1.75 * side * (speed / 4.6).clamp(0.6, 1.4); let mut p = knock(g, f, 1.35, wade, tone * 0.84, r); p.modes[0][1] *= 1.35; p.air[0].env.d *= 1.4; o.push((p, 0.0, 0.10)); if loose(g) > 2.0 && wade < 0.02 { for t in [0.012, 0.07] { o.push((roll(g, f, r), t * r.range(0.7, 1.4), 0.1)); } } o.push((knock(g, f * 0.28, 1.2, wade, tone, r), r.range(0.022, 0.05), 0.0)); if r.chance(w.drag[0] * 1.5) && wade < 0.05 { o.push((drag(g, &w, 1.3, r), r.range(0.11, 0.19), 0.15)); } if r.chance(0.05) && w.grit[1] > 5.0 { o.push((stone(g, r), r.range(0.06, 0.3), 0.3)); } }
        Gait::Crawl => { let mut p = knock(g, 0.20, 1.6, wade, 1.5, r); p.air[1].amp *= 1.5; o.push((p, 0.0, 0.0)); o.push((knock(g, 0.42, 2.2, wade, 0.8, r), r.range(0.15, 0.28), -0.6)); if r.chance(0.6) { o.push((drag(g, &w, 0.9, r), r.range(0.2, 0.36), -0.75)); } }
        Gait::Climb => { let mut p = knock(g, 0.16, 1.7, 0.0, 1.55, r); p.air[1].amp *= 1.6; o.push((p, 0.0, 0.0)); if r.chance(0.45) { o.push((drag(g, &w, 0.7, r), r.range(0.15, 0.5), 0.0)); } if r.chance(0.12) && w.grit[1] > 2.0 { o.push((stone(g, r), r.range(0.2, 0.7), 0.0)); } } Gait::Swim => {}
        Gait::Land => { let f = 1.2 + speed * 0.5; let mut p = knock(g, f, 1.4, wade, 0.80, r); p.modes[0][1] *= 1.6; p.air[0].env.d *= 1.5; o.push((p, 0.0, 0.0)); o.push((knock(g, f * r.range(0.5, 0.85), 1.3, wade, 0.88, r), r.range(0.015, 0.06), 0.05)); if r.chance(0.7) { o.push((drag(g, &w, 1.4, r), r.range(0.06, 0.14), 0.1)); } }
    } o }
fn drag(g: Ground, w: &Way, f: f32, r: &mut Rng) -> Patch { let h = r.range(0.03, 0.10); let mut p = Patch { len: 0.7, gain: STEP * f.min(1.5).sqrt() * r.range(0.4, 1.2), ..Default::default() }; p.air[0] = Air { pink: 0.5, bend: r.range(-1.5, 1.0), ..AIR(w.drag[1] * r.range(0.8, 1.3), w.drag[2] * r.range(0.7, 1.2), w.drag[3] * 2.2, Env3 { a: h, h: 0.0, d: h * 2.6 }) }; let n = (w.grit[1] * r.f() * 0.5) as usize; grit(&mut p, n, h * 0.4, h * 1.6, w.grit[2], w.grit[3], w.grit[4], w.grit[5] * 2.6 * loose(g), r); p }
/// ground that is nothing but grains: they are most of what one hears there
fn loose(g: Ground) -> f32 { match g { Ground::Gravel => 2.1, Ground::Rubble => 1.4, Ground::Litter => 2.1, Ground::Bone => 1.3, _ => 1.0 } }
/// more of them than one voice can tell: the finer ones, all through the roll of the foot
fn roll(g: Ground, f: f32, r: &mut Rng) -> Patch { let w = way(g); let mut p = Patch { len: 0.8, gain: STEP * f * r.range(0.6, 1.2), ..Default::default() }; grit(&mut p, r.int(8, 16) as usize, 0.0, w.spread * 1.5, w.grit[2] * 1.5, w.grit[3] * 1.25, w.grit[4] * 0.7, w.grit[5] * 3.5 * loose(g), r); p }
/// a stone that turns under the sole and settles
fn stone(g: Ground, r: &mut Rng) -> Patch { let mut p = Patch { len: 0.9, gain: STEP * r.range(0.35, 1.0), ..Default::default() }; if g == Ground::Litter { p.ticks[0] = Tick { at: 0.0, hz: r.range(700.0, 1700.0), ring: 0.007, amp: 0.8 }; p.ticks[1] = Tick { at: r.range(0.004, 0.02), hz: r.range(1500.0, 3200.0), ring: 0.003, amp: 0.4 }; return p; } let f = r.range(520.0, 1500.0); let mut t = 0.0; let mut a = 0.55; for i in 0..r.int(2, 5) as usize { p.ticks[i] = Tick { at: t, hz: f * r.range(0.85, 1.2), ring: r.range(0.006, 0.014), amp: a }; t += r.range(0.025, 0.11); a *= r.range(0.3, 0.9); } p }

/// salt crust giving way under a sole: a thin dry skin snapping in many places,
/// the plates knocking on one another, then crumbs settling into the damp
pub fn crunch(broke: u32, cracked: u32, r: &mut Rng) -> Vec<(Patch, f32)> {
    let mut o = vec![];
    let much = (broke as f32 * 0.16 + cracked as f32 * 0.05).min(1.0);
    if broke + cracked == 0 { return o; }
    // the snaps: sharp, short, crowded at first
    for i in 0..if broke > 0 { 2 } else { 1 } {
        let mut p = Patch { len: 0.6, gain: STEP * (0.55 + 1.3 * much) * r.range(0.8, 1.2), ..Default::default() };
        let n = (5.0 + 11.0 * much) as usize;
        grit(&mut p, n, 0.0, 0.05 + 0.09 * i as f32, if i == 0 { 1400.0 } else { 700.0 }, if i == 0 { 7500.0 } else { 3200.0 }, 0.0018, 2.6, r);
        o.push((p, i as f32 * r.range(0.015, 0.05)));
    }
    if broke > 0 {
        let mut p = Patch { len: 0.9, gain: STEP * (0.5 + much), ..Default::default() };
        p.air[0] = Air { pink: 0.3, ..AIR(900.0, 5200.0 * r.range(0.8, 1.2), 0.06 + 0.07 * much, Env3 { a: 0.004, h: 0.02, d: 0.09 + 0.12 * much }) };
        p.air[1] = AIR(90.0, 420.0, 0.10 * much, Env3 { a: 0.012, h: 0.0, d: 0.11 });
        p.grains[0] = Grains { rate: 55.0 + 120.0 * much, lo: 1800.0, hi: 6800.0, ring: 0.004, amp: 0.20, env: Env3 { a: 0.01, h: 0.04, d: 0.30 }, rise: 0.0, strike: 0.0, clump: 0.7 };
        o.push((p, 0.012));
    }
    o
}

/// the water a leg moves: a soft push as it goes in, drops and a run-off as it comes out
pub fn splash(wade: f32, force: f32, out: bool, r: &mut Rng) -> Patch { let d = (wade / 0.55).clamp(0.05, 1.0); let q = force.min(1.8) * r.range(0.6, 1.3) * if out { 0.5 } else { 1.0 }; let mut p = Patch { gain: 0.030, len: 1.8, ..Default::default() }; let e = |a: f32, d: f32| Env3 { a, h: 0.0, d };
    p.air[0] = Air { pink: 0.6, wob: 0.5, rate: 7.0, slide: 0.5, ..AIR(260.0 - 90.0 * d, r.range(1700.0, 3000.0) * (1.0 - 0.3 * d), 0.17 * q, e(if out { r.range(0.09, 0.16) } else { 0.018 + 0.05 * d }, 0.24 + 0.35 * d)) }; if d > 0.4 { p.air[1] = Air { pink: 0.7, ..AIR(90.0, 380.0, 0.13 * q * d, e(0.06, 0.45)) }; }
    p.grains[0] = Grains { rate: if out { 26.0 } else { 40.0 + 40.0 * d }, lo: 420.0, hi: 2300.0, ring: 0.045, amp: 0.34 * q, env: Env3 { a: 0.05, h: 0.05, d: if out { 0.9 } else { 0.55 } }, rise: 2.5, strike: 0.0, clump: 0.6 }; if !out && d < 0.3 { let n = r.int(1, 6) as usize; grit(&mut p, n, 0.02, 0.25, 1500.0, 5000.0, 0.002, 0.20, r); } p }
