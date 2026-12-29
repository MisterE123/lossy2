//! Ask the cave builders for a short stretch of path or a cutting from a
//! shaft. This is a child of caverns so none of the level's internals have
//! to become public. No changes to the level's generation or random streams.
use super::*;

pub(in crate::scenes) fn sky(top: Vec3, r: f32, h: f32) -> Light {skylight(top, r, h)}

pub(in crate::scenes) fn slab(s: u32, at: Vec3, q: Quat, half: Vec3) -> Prim {broken(s, at, q, half, LIME)}

fn shaft(seed: u32) -> Dress {
    // A square shaft in a single bed. Flat faces make it possible to move
    // the plant with its rooting plane, without bending individual fronds.
    let air = Prim::cuboid(vec3(0., 4., 0.), Q, vec3(1.65, 4., 1.65), 0.).mat(BLOCK).carve();
    Dress { bank: false, family: LIME, base: 0., dry: false, ice: false, cold: false, f: Field::new(vec![air]),
    o: Plan::default(), r: Dice(std::cell::RefCell::new(Rng::new(&[seed]))),
    seed, keep: vec![], banks: vec![], others: vec![], rooms: vec![], jets: vec![],
    seen: HashMap::new(), skins: vec![], why: [0.; NC], many: HashMap::new() }
}

pub(in crate::scenes) fn cutting(kind: u32, seed: u32, at: Vec3) -> Alive {
    let mut bed = shaft(seed);
    let light = skylight(Vec3::Y * 7., 1.55, 7.);
    for trial in 0..128 {
        bed.o.tufts.clear();
        bed.green(&light, hash(&[seed, trial]));
        for mut q in bed.o.tufts.drain(..) {
            if q.kind != kind { continue; }
            if trial < 24 && ((kind == 0 && q.par.x < 0.53) || (kind == 2 && q.par.x < 0.37)
                || (kind == 3 && q.par.x < 0.091)) { continue; }
            // Retain the exact offsets of green() from the floor or wall.
            let wall = matches!(kind, 2|3);
            if wall {
                if q.par.z.abs()>0.001 || q.pos.y < 0.2 || q.pos.y>7.5 { continue; }
                q.pos = at + Vec3::Z * (q.pos.z + 1.65);
            } else {
                if q.pos.y.abs() > 0.04 || q.pos.x.abs().max(q.pos.z.abs())>1.5 { continue; }
                q.pos = at + Vec3::Y * q.pos.y;
            }
            return q;
        }
    }
    panic!("no plant {kind} in shaft {seed}")
}

pub(in crate::scenes) fn arrow(seed: u32, at: Vec3) -> Prim {
    let mut d = shaft(seed);
    for _ in 0..96 {
        d.o.prims.clear();
        d.people(Vec3::ZERO, Vec3::X, 1.65);
        if let Some(q) = d.o.prims.iter().find(|q| q.mat == ARROW && q.pos.z<0.) {
            let mut q = *q;
            q.pos = at;
            return q.fit();
        }
    }
    panic!("no waymark for {seed}")
}

pub(in crate::scenes) fn drip(o: &mut Plan, seed: u32, root: Vec3, foot: Vec3) {
    let mut d = (0..64).find_map(|i| leaks(root, -0.55, hash(&[seed, i]))).expect("wet roof");
    d.floor = foot;
    d.land = foot;
    d.bare = Fell::Wet;
    d.on = Fell::Wet;
    o.alive.push(falling_drop(&d));
    o.drips.push(d);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::scenes) enum Section {Walkway, Rail, Lamp}

/// Cut between two stations. The outer points give the rail its neighbours.
/// Openings break it off at the ends. Omit excavation and conduit extending
/// beyond the cut. The deck, posts, fittings and glass all come from lay_path.
pub(in crate::scenes) fn section(which: Section, seed: u32, at: Vec3, o: &mut Plan) {
    use Section::*;
    for i in 0..2048 {
        let key = hash(&[seed, i, 0x565]);
        let k = kit(key);
        if k.deck == 0 || k.wide>0.69 || k.post>1.83 { continue; }
        // Slender cable strands and 6 mm flanges vanish between samples.
        // Ask for a whole, heavy wooden handrail from the same path kit.
        if which == Rail && (k.rail != super::Rail::Timber || k.bar < 0.041) { continue; }
        let (mid, half) = match which { Walkway => (0.91, 0.90), Lamp => (2.10, 0.84), Rail => (2.5 * k.post, 0.5 * k.post + 0.15) };
        let y = match k.deck { 1 => 0.16, 2 => 0.14, _ => 0.37 };
        let p = Path { key, pts: [0., mid - half, mid + half, 11.].map(|s| (at + vec3(s - mid, y, 0.), k.wide, s)).to_vec(),
        fair: vec![0.; 4], lift: vec![0.2; 4], open: if which == Rail { vec![2. * k.post - 1., 3. * k.post + 1.] } else { vec![mid] },
        over: vec![true; 4], wet: vec![0.28; 4], ends: [true; 2], from: 0 };
        if which == Lamp && rail_side(&p) > 0. { continue; }
        if which == Rail && rail_side(&p) < 0. { continue; }
        let mut part = Plan::default();
        lay_path(&p, 1, 2, LIME, MUD, &mut part);
        part.prims.retain(|v| v.op == 0 && v.lo.x >= at.x - half - 0.09 && v.hi.x <= at.x + half + 0.09);
        if which == Rail && !part.prims.iter().any(|v| v.pos.y>at.y + y + 0.6 && v.hi.x - v.lo.x>0.9) { continue; }
        if which == Lamp && !part.prims.iter().any(|v| v.mat == LENS) { continue; }
        if which == Rail {
            // Keep both rails continuous at the hall's sampling pitch.
            // The cave's middle board is only 24 mm thick.
            for v in &mut part.prims {
                if v.mat == WOOD && v.pos.y > at.y + y + 0.22 && v.size.z > 0.55 {
                    v.size.x = v.size.x.max(0.042);
                    v.size.y = v.size.y.max(0.039);
                    *v = v.fit();
                }
            }
        }
        if which == Lamp { o.lights.extend(part.lights); }
        o.prims.extend(part.prims);
        return;
    }
    panic!("no intact {which:?} for {seed}")
}

// Compare every byte with the old inline construction in drops_in.
#[test]
fn museum_drop_matches_caves() {
    for seed in 0..64 {
        let Some(mut d) = leaks(vec3(1.6, 4.3, -12.), 0.1, seed) else { continue };
        for on in [Fell::Rock, Fell::Wet, Fell::Shallow, Fell::Deep, Fell::Soft] {
            d.on = on;
            d.land.y = 0.83 + on as u32 as f32 * 0.13;
            let mut a = Alive { pos: d.tip, kind: 3, size: Vec3::splat(0.4), count: 9, color: Vec3::ZERO, seed: d.seed % 4096, par: vec4(d.period, d.phase, 0.0, d.size) }; d.shows(&mut a);
            assert_eq!(bytemuck::bytes_of(&a), bytemuck::bytes_of(&falling_drop(&d)));
        }
    }
}

// Legacy card exhibits are confined to the Museum.
impl Dress {
    // Stubs clasp the bare rock as well. Only moss needs a stable wet bed.
    fn cushion(&mut self, lamp: &Light, at: Vec3, seed: u32, crown: bool, used: &mut u32, cap: u32) {
        let n = self.f.n(at);
        let (light, drip) = disc_sky(lamp, at, n);
        let wet = seep_water(at, drip);
        let stable = !self.f.who(at, &|_| false).1.is_some_and(|p| p.mat == MUD);
        let side = n.cross(Vec3::ONE).normalize_or(Vec3::Z);
        let p = at + 0.06 * n;
        let hollow = 2.0 * self.f.d(p) - self.f.d(p - side * 0.085) - self.f.d(p + side * 0.085);
        let shade = 1.0 - ramp_day(0.01, 0.08, light);
        let vigor = if stable { ramp_day(0.00045, 0.003, light) *
            ramp_day(0.22, 0.65, wet + 0.13 * shade + 2.8 * hollow) } else { 0.0 };
        let mut r = Rng::new(&[seed, 0x5a1]);
        if !crown && !r.chance(0.83 * vigor) { return; }
        let radius = r.range(0.024, 0.054) + 0.022 * vigor;
        let stems = (vigor * (72.0 + radius * 1450.0) * if cap < 4500 { 0.52 } else { 1.0 }) as u32;
        let count = (stems + if crown { 22 } else { 0 }).min(cap.saturating_sub(*used));
        if count < 22 { return; }
        self.o.tufts.push(Alive { pos: at + n * 0.009, kind: if crown { 5 } else { 6 },
            size: Vec3::splat(0.16), count, seed: r.u(),
            color: vec3(0.03, 0.056, 0.008).lerp(vec3(0.008, 0.029, 0.013), r.f()),
            par: vec4(radius, n.y, n.x.atan2(n.z), 4.0) });
        *used += count;
    }

    // Each trial is keyed independently. Leaf litter settles on gentler slopes,
    // but only damp pockets with an unobstructed view support a crown.
    fn green(&mut self, lamp: &Light, key: u32) {
        let high = lamp.reach - 5.0;
        let top = lamp.pos + Vec3::Y * 1.4;
        let c = top - Vec3::Y * high;
        let w = lamp.radius / 0.6;
        let mut crowns = Vec::new();
        let first = self.o.tufts.len();
        // Bound full-density leaves by the area subtended from the foot.
        // Reserve part of this allowance for small ferns on the walls.
        let budget = (11.0 * high * high).clamp(2800.0, 24000.0) as u32;
        let cap = (27.0 * (high - 6.0).powi(2) + 315.0 * (high - 18.0).max(0.0)).clamp(3200.0, 22200.0) as u32;
        let budget = budget.min(cap * 3 / 4);
        let mut used = 0;
        let trials = (w * w * 6.0).clamp(24.0, 190.0) as u32;
        for i in 0..trials {
            let id = hash(&[self.seed, key, 0x6ea, i]);
            let mut r = Rng::new(&[id]);
            let p = c + r.dir2() * (w * 1.26 * r.f().sqrt()) + Vec3::Y * 3.4;
            let Some(f) = self.f.floor(p) else { continue };
            if f.y < c.y - 1.2 || self.keep.iter().any(|(a, b)| a.distance(f) < *b) { continue; }
            let n = self.f.n(f);
            if n.y < 0.58 { continue; }
            let (light, drip) = disc_sky(lamp, f, n);
            if light < 0.001 { continue; }
            let wet = seep_water(f, drip);
            let vigor = ramp_day(0.006, 0.026, light) * ramp_day(0.19, 0.72, wet);
            let s = r.range(0.35, 0.65) * (0.86 + 0.17 * vigor);
            // A mature crown needs about three square metres of catchment.
            let fern = !self.ice && crowns.len() < (0.78 * w * w).ceil() as usize && r.chance(0.58 * vigor)
                && crowns.iter().all(|a: &Vec3| a.distance(f) > 0.54 + 0.32 * s);
            if !fern && (n.y < 0.74 || !r.chance(0.88 - 0.36 * drip)) { continue; }
            let ray = lamp.pos - (f + n * 0.06);
            if fern && self.f.cast(f + n * 0.06, ray.normalize(), ray.length() - 0.6).is_some() { continue; }
            if fern {
                let fronds = r.int(6, 12) as u32 + (vigor * 2.0) as u32;
                let pairs = r.int(15, 22) as u32;
                let cost = fronds * (12 + 2 * pairs);
                if used + cost > budget * 2 / 3 { continue; }
                used += cost;
                crowns.push(f);
                let color = vec3(0.010, 0.033, 0.017).lerp(vec3(0.040, 0.085, 0.048), r.f()) * r.range(0.58, 1.08);
                self.o.tufts.push(Alive { pos: f - Vec3::Y * 0.018, kind: 0,
                    size: Vec3::splat(s * 1.5), count: cost, color, seed: id,
                    par: vec4(s, fronds as f32, wet, 17.0) });
            } else {
                if drip > 0.82 && wet > 0.63 { continue; }
                // A forked root or twig, then one or two folded leaves.
                let cost = 4 + 12 * r.int(1, 2) as u32;
                if used + cost > budget * 2 / 3 { continue; }
                used += cost;
                self.o.tufts.push(Alive { pos: f + n * 0.024, kind: 1,
                    size: Vec3::splat(0.66), count: cost,
                    color: vec3(0.14, 0.069, 0.025) * (1.0 - 0.55 * wet), seed: id,
                    par: vec4(r.range(0.55, 1.2), n.x, n.z, 12.0) });
            }
        }
        // Probe radially from the open shaft. Select damp recesses and small
        // shelves, including those underneath the lip, independently of the
        // order in which the surrounding drawing boxes reach the player.
        if !self.ice {
            let mut sites = Vec::new();
            let limit = (0.60 * w * w).ceil() as usize;
            for i in 0..(w * high * 1.8).clamp(40.0, 240.0) as u32 {
                if sites.len() >= limit { break; }
                let id = hash(&[self.seed, key, 0xc157, i]);
                let mut r = Rng::new(&[id]);
                let radial = r.dir2();
                let below = r.range(1.2, high.max(2.5) - 0.8);
                let start = top - Vec3::Y * below;
                if self.f.d(start) < 0.35 { continue; }
                let Some(f) = self.f.cast(start, radial, w * 2.25) else { continue };
                let n = self.f.n(f);
                if n.dot(radial) > -0.48 || n.y < -0.48 || n.y > 0.78 { continue; }
                let (light, drip) = disc_sky(lamp, f, n);
                let wet = seep_water(f, drip);
                if wet < 0.35 || light < 0.001 { continue; }
                let up = Vec3::Y.reject_from_normalized(n).normalize();
                let side = up.cross(n);
                let crack = [up, side].iter().map(|&a| {
                    let p = f + n * 0.065;
                    2.0 * self.f.d(p) - self.f.d(p + a * 0.12) - self.f.d(p - a * 0.12)
                }).fold(0.0f32, f32::max);
                let ledge = ramp_day(-0.03, 0.32, n.y);
                let nook = ramp_day(0.0, 0.025, crack);
                if !r.chance((0.12 + 0.88 * nook.max(ledge)) * wet * ramp_day(0.001, 0.003, light)) { continue; }
                if sites.iter().any(|p: &Vec3| p.distance(f) < 0.33) { continue; }
                let hanging = r.chance((0.41 + 0.45 * ledge) * ramp_day(0.0025, 0.008, light));
                let (kind, size, hue, count, pairs) = if hanging {
                    (2, r.range(0.24, 0.49), vec3(0.052, 0.103, 0.012), r.int(4, 9), r.int(12, 18))
                } else {
                    (3, r.range(0.055, 0.108), vec3(0.026, 0.068, 0.025), r.int(5, 10), r.int(15, 23))
                };
                let cost = (count * (12 + 2 * pairs)) as u32;
                if used + cost + 240 > budget { continue; }
                used += cost;
                sites.push(f);
                self.o.tufts.push(Alive { pos: f + n * 0.036, kind,
                    size: Vec3::splat(size * 1.25), count: cost,
                    color: hue * r.range(0.66, 1.14), seed: id,
                    par: vec4(size, count as f32, n.x.atan2(n.z), if hanging { 12.0 } else { 6.0 }) });
            }
        }
        // Short root bundles hang from actual rock, never from empty sky.
        if !self.ice && high > NO_CLIMB + 4.0 {
            for i in 0..(w * 2.6) as u32 {
                let id = hash(&[self.seed, key, 0xb077, i]);
                let mut r = Rng::new(&[id]);
                let dir = r.dir2();
                let p = top - Vec3::Y * r.range(1.22, 1.84);
                let Some(at) = self.f.cast(p, dir, 1.4 * w) else { continue };
                let n = self.f.n(at);
                let (light, drip) = disc_sky(lamp, at, n);
                if light < 0.005 || seep_water(at, drip) < 0.18 { continue; }
                if used + 24 > budget { break; }
                used += 24;
                self.o.tufts.push(Alive { pos: at - n * 0.014, kind: 4,
                    size: Vec3::splat(1.5), count: 24, seed: id,
                    color: vec3(0.035, 0.014, 0.006),
                    par: vec4(r.range(0.48, 1.36), -dir.x, -dir.z, 36.0) });
            }
        }
        if !self.ice {
            // Each site gets one rhizome. Young neighbours must find their
            // own patch of damp ground, including the lee of fallen blocks.
            let end = self.o.tufts.len();
            for i in first..end {
                let q = self.o.tufts[i];
                if q.kind != 0 || used + 400 > cap { continue; }
                let mut r = Rng::new(&[q.seed, 0xbad]);
                if !r.chance(0.48) { continue; }
                for _ in 0..5 {
                    let p = q.pos + r.dir2() * r.range(0.20, 0.47);
                    let Some(f) = self.f.floor(p + Vec3::Y * 0.37) else { continue };
                    let n = self.f.n(f);
                    let (light, drip) = disc_sky(lamp, f, n);
                    let wet = seep_water(f, drip);
                    if n.y < 0.61 || light < 0.006 || wet < 0.29 || drip > 0.8 ||
                        (f.y - p.y).abs() > 0.24 || crowns.iter().any(|a| a.distance(f) < 0.18) { continue; }
                    if self.f.who(f, &|_| false).1.is_some_and(|h| h.mat == MUD || h.mat == BLOCK) { continue; }
                    let size = r.range(0.17, 0.29);
                    let count = 6 * 42;
                    self.o.tufts.push(Alive { pos: f - Vec3::Y * 0.018, size: Vec3::splat(size * 1.6),
                        count, seed: r.u(), color: q.color * 1.28, par: vec4(size, 6.0, wet, 9.0), ..q });
                    used += count;
                    crowns.push(f);
                    break;
                }
            }
            let end = self.o.tufts.len();
            for i in first..end {
                let q = self.o.tufts[i];
                if q.kind == 4 || q.kind == 1 { continue; }
                let at = if q.kind == 0 { q.pos + Vec3::Y * 0.031 } else { q.pos };
                self.cushion(lamp, at, q.seed, true, &mut used, cap);
                // Windblown leaves lodge behind the stipe bases. Scatter
                // from a nearby floor hit so they follow the foot of a block.
                if q.kind == 0 && used + 28 + 22 * ((end - i) as u32) < cap {
                    let mut r = Rng::new(&[q.seed, 0x7a1]);
                    let p = at + r.dir2() * 0.13 + Vec3::Y * 0.24;
                    let Some(g) = self.f.floor(p) else { continue };
                    let n = self.f.n(g);
                    if n.y < 0.65 || at.distance(g) > 0.24 || disc_sky(lamp, g, n).1 > 0.78 { continue; }
                    self.o.tufts.push(Alive { pos: g + n * 0.024, kind: 1, seed: r.u(), count: 28,
                        size: Vec3::splat(0.48), color: vec3(0.073, 0.027, 0.009),
                        par: vec4(r.range(0.52, 0.89), n.x, n.z, 6.0) });
                    used += 28;
                }
            }
            // Sample in groups. The signed distance at opposite edges
            // separates the sheltered foot of a stone from its convex top.
            for i in first..end {
                let q = self.o.tufts[i];
                if q.kind == 4 || used + 64 > cap { continue; }
                let mut r = Rng::new(&[q.seed, 0x71]);
                let normal = self.f.n(q.pos);
                for j in 0..3 {
                    let ray = vec3(r.about(0.0, 1.0), r.about(0.0, 1.0), r.about(0.0, 1.0))
                        .reject_from_normalized(normal).normalize_or(Vec3::X);
                    let p = q.pos + ray * r.range(0.052, if q.kind == 1 { 0.37 } else { 0.14 });
                    let Some(f) = self.f.cast(p + normal * 0.13, -normal, 0.23) else { continue };
                    self.cushion(lamp, f, hash(&[q.seed, j]), false, &mut used, cap);
                }
            }
        }
        self.o.alive.push(Alive { pos: top, kind: 1, size: vec3(w * 1.45, high + 1.0, w * 1.45),
            count: 192, color: vec3(0.80, 0.92, 1.0), seed: key,
            par: vec4(w, high, 1.25, 1.0) });
    }
}
