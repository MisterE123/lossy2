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
    Dress { bank: false, family: LIME, skins: vec![], base: 0., dry: false, ice: false, cold: false, f: Field::new(vec![air]),
    o: Plan::default(), r: Dice(std::cell::RefCell::new(Rng::new(&[seed]))),
    seed, keep: vec![], banks: vec![], others: vec![], rooms: vec![], jets: vec![],
    seen: HashMap::new(), feeder: None, lava: false, why: [0.; NC], many: HashMap::new() }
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
