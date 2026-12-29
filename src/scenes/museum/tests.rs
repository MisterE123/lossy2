use super::*;
use std::collections::VecDeque;

#[test]
fn addresses_and_destinations() {
    let mut larger = LIST.to_vec();
    // Add a kind in the first room, before every following family.
    let next = larger.iter().position(|k| k.room != Room::Formations).unwrap();
    larger.insert(next, LIST[0]);
    let m = Museum::default();
    let views = m.views(7);
    let names: HashSet<_> = views.iter().map(|v| &v.0).collect();
    let extra = m.trial_views().len();
    assert_eq!(names.len(), LIST.len() * 20 + extra);
    assert_eq!(m.spots(7).len(), LIST.len() + extra);
    assert_eq!(m.goals().len(), LIST.len() + extra);
    for (row, new) in rows(LIST).zip(rows(&larger).filter(|r| r.i != next)) {
        let mut seek = m.seeker(7, row.i).unwrap();
        let e = row.e;
        // The public copy comes without docs/.
        let here = !e.note.starts_with("docs/") || std::path::Path::new("docs").is_dir();
        if !e.note.is_empty() { assert!(!here || std::path::Path::new(e.note).is_file()); }
        else { assert_eq!([e.made, e.fact, e.measure, e.capture], [""; 4]); }
        for s in 1..=5 {
            assert_eq!(row.at(s), new.at(s));
            assert_eq!(seek(&|| true).unwrap().1, row.view(s, 2.).0);
            for d in [0.4, 1., 2., 6.] { assert!(names.contains(&format!("{}-{s}-{d}", e.slug))); }
        }
    }
}

#[test]
fn only_local_work() {
    let m = Museum::default();
    let mut empty = Plan::default();
    m.plan(7, &Aabb::around(vec3(30., 1., -13.), Vec3::splat(3.)), &mut empty);
    assert!(empty.bodies.is_empty() && empty.tufts.is_empty() && empty.prims.iter().all(|p| p.op == 1));
    assert!(empty.geology[5 + 2 * COLS..].iter().all(|&x|x == 0));
    for r in rows(LIST) {
        let mut o = Plan::default();
        let a = Aabb::around(r.at(3) + Vec3::Y, vec3(1.51, 5., 1.51));
        m.plan(7, &a, &mut o);
        let directory = &o.geology[5 + 2 * COLS..][..LIST.len()];
        assert_eq!(directory.iter().filter(|v| **v != 0).count(), 1);
        assert_ne!(directory[r.i], 0);
        assert_eq!(o.bodies.len(), usize::from(matches!(r.e.piece, Piece::Form(..))));
        assert_eq!(o.prims.iter().filter(|p| p.mat == PAPER).count(), 1);
        o.finish(&a);
        let mut b = Plan::default();
        m.plan(7, &a.grow(1.75), &mut b);
        b.finish(&a);
        assert_eq!(bytemuck::cast_slice::<_, u8>(&o.prims), bytemuck::cast_slice::<_, u8>(&b.prims), "{}", r.e.slug);
    }
}

#[test]
fn walk_to_each_plate() {
    // Flood fill on a 20 cm grid at walking height. Use the actual cuts,
    // padded solid footprints and a 48 cm wide walker, including in doors.
    let scene = Museum::default();
    let mut plan = Plan::default();
    let mut lo = Vec3::ZERO;
    let mut hi = lo;
    for r in rows(LIST) { lo = lo.min(r.at(1)); hi = hi.max(r.at(5)); }
    let a = Aabb { lo: lo - 20., hi: hi + 20. };
    scene.plan(7, &a, &mut plan);
    let nx = ((a.hi.x - a.lo.x) * 5.) as usize + 1;
    let nz = ((a.hi.z - a.lo.z) * 5.) as usize + 1;
    let mut cells = vec![0u8; nx * nz];
    let cell = |p: Vec3| { let q = ((p - a.lo) * 5.).round(); (q.x as usize, q.z as usize) };
    let index = |p| { let (x, z) = cell(p); x + z * nx };
    for op in [1, 0] {
        for p in plan.prims.iter().filter(|p| p.op == op) {
            if p.lo.y >= 1.82 || p.hi.y<0.03 { continue; }
            if op == 1 && (p.lo.y>0.02 || p.hi.y<1.82) { continue; }
            let radius = if op == 1 { -0.27 } else { 0.24 };
            let (x0, z0) = cell(p.lo - radius);
            let (x1, z1) = cell(p.hi + radius);
            if x1<x0 { continue; }
            for z in z0..=z1 { cells[z * nx + x0..=z * nx + x1].fill(op as u8); }
        }
    }
    let start = index(scene.spawn(7).0);
    assert_eq!(cells[start], 1);
    let mut work = VecDeque::from([start]);
    while let Some(i) = work.pop_front() {
        for j in [i - 1, i + 1, i - nx, i + nx] { if cells[j] == 1 { cells[j] = 2; work.push_back(j); } }
    }
    for r in rows(LIST) { for s in 1..=5 {
        assert_eq!(cells[index(r.label(s) + Vec3::Z)], 2, "{} {s}", r.e.slug);
    } }
}

#[test]
fn shaders() {
    use wgpu::naga::{front::wgsl, valid::*};
    let own = Museum::default().source();
    for (name, parts) in [
    ("gen", vec!["@", "field.wgsl", "pack.wgsl", "gen.wgsl"]),
    ("shade", vec!["@", "field.wgsl", "wave.wgsl", "shade.wgsl"]),
    ("alive", vec!["@", "field.wgsl", "alive.wgsl"]),
    ] {
        let src = crate::gpu::compose(name, &own, &parts, true);
        let m = wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
        Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&m)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
    }
}

// Record the actual occupied cells while the coarsest grid is in hand.
// Retaining these measurements avoids growing each of the 120 forms twice.
#[derive(Clone, Copy)]
pub(super) struct Sample {
    hold: Hold,
    cell: f32,
    lo: Vec3,
    hi: Vec3,
    landing_distance: f32,
}

pub(super) fn sample(c: &::forms::base::Cast, landing: f32) -> Sample {
    let mut lo = Vec3::MAX;
    let mut hi = Vec3::MIN;
    for (i, &d) in c.d.iter().enumerate() {
        if d >= 0. { continue; }
        let p = c.place(i % c.n[0], i / c.n[0] % c.n[1], i / c.n[0] / c.n[1]);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    Sample { hold: c.hold, cell: c.cell, lo, hi, landing_distance: c.dist(Vec3::Y * landing) }
}

#[test]
fn objects_touch_their_mounts() {
    let mut spaces = vec![];
    for row in rows(LIST) { for s in 1..=5 {
        let mut o = Plan::default();
        let at = row.at(s);
        exhibit(&mut o, row, s);
        let mut label = Plan::default();
        frame(&mut label, row, s, true);
        let plate = label.prims.iter().find(|p| p.mat == PAPER).unwrap();
        let what = format!("{} {s}", row.e.name);
        let mut lo = plate.lo;
        let mut hi = plate.hi;
        let mut check = |a: Vec3, b: Vec3| {
            assert!(!Aabb { lo: plate.lo, hi: plate.hi }.hits(a, b), "label {what}: {a} {b}");
            lo = lo.min(a); hi = hi.max(b);
        };
        let lid = label.prims.iter().find(|p| p.mat == STEEL && p.pos.y>0.82 && p.pos.y<0.85).unwrap();
        assert!(o.prims.iter().any(|p| p.op == 0 && p.lo.y <= lid.hi.y && p.hi.y >= lid.lo.y), "{what} is off its stand");
        for p in &o.prims { check(p.lo, p.hi); }
        match row.e.piece {
            Piece::Form(hold, _, _) => {
                let mount = measure(row, s, &row.recipe(s));
                let c = mount.sample;
                assert_eq!(c.hold, hold, "{what}");
                let (a, b) = (c.lo, c.hi);
                let root = row.mount(s);
                let axis = if hold == Hold::Wall { 2 } else { 1 };
                assert!(a[axis] <= c.cell && b[axis] >= -c.cell, "root {what} {a} {b}");
                assert!(o.prims.iter().any(|p| crate::sdf::prim(p, root).abs()<0.0001), "{what}");
                let cast = o.prims.iter().find(|p| p.kind == Kind::Cast as u32).unwrap();
                assert_eq!(cast.seed, row.recipe(s).key);
                assert!((1.0..=4.0).contains(&cast.round));
                let (a, b) = (a * cast.round, b * cast.round);
                assert!((root + a).cmpge(cast.lo).all() && (root + b).cmple(cast.hi).all());
                check(root + a, root + b);
                if hold == Hold::Stand {
                    assert_eq!(o.drips.len(), 1, "{what}");
                    let d = o.drips[0];
                    assert!(d.tip.y>d.floor.y && (d.floor.y - root.y).abs() <= b.y + c.cell * cast.round);
                    assert_eq!(d.floor, root + Vec3::Y * (mount.landing * cast.round));
                    assert!(c.landing_distance.abs() < c.cell || d.floor == root, "{what}");
                }
            }
            Piece::Coat(n) => assert!(o.prims.iter().any(|p| covers::of(p) == Some(covers::tag(n, 0.) as usize - 10))),
            Piece::Plant(_)|Piece::Bed(Litter) => {
                assert!(!o.tufts.is_empty(), "{what}");
                for q in &o.tufts {
                    assert!(o.prims.iter().any(|p| crate::sdf::prim(p, q.pos).abs()<0.043), "{what}");
                    let rad = q.size.x;
                    assert!((q.pos.x - at.x).abs() + rad<PITCH/2.);
                }
            }
            Piece::Arrow => {
                let arrow = o.prims.iter().find(|p| p.op == 2).unwrap();
                assert!(o.prims.iter().any(|p| p.op == 0 && crate::sdf::prim(p, arrow.pos).abs()<0.01));
            }
            Piece::Path(_) => assert!(o.prims.iter().any(|p| p.mat == 30)),
            Piece::Bed(Breakdown) => {
                let stones: Vec<_> = o.prims.iter().filter(|p| p.mat == 5).collect();
                assert!(stones.len() >= 5);
                for stone in stones {
                    assert!(stone.lo.y < TOP + 0.142 && stone.hi.y > TOP + 0.142);
                    assert!((stone.pos.x - at.x).abs() + stone.size.length() <= 0.751);
                    assert!((stone.pos.z - at.z).abs() + stone.size.length() <= 0.661);
                }
            }
            Piece::Bed(Cracked) => {
                let crust = o.prims.iter().find(|p| covers::of(p).is_some()).unwrap();
                assert!(o.prims.iter().any(|p| p.mat == 2 && crate::sdf::prim(p, crust.pos).abs() < 0.001));
            }
            Piece::Bed(_)|Piece::Film => assert!(o.prims.iter().any(|p| p.size.x == 0.75 && p.size.z == 0.66)),
            Piece::Glacier => assert!(o.prims.iter().any(|p| p.mat == 27 && p.par.w == -2.)),
        }
        for other in &spaces { let other: &Aabb = other; assert!(!other.hits(lo, hi), "adjacent cases at {what}"); }
        spaces.push(Aabb { lo, hi });
    } }
}

#[test]
fn switch_belongs_to_one_case() {
    let m = Museum::default();
    let r = rows(LIST).next().unwrap();
    let p = r.switch(3);
    let lights = || {
        let mut o = Plan::default();
        m.plan(7, &Aabb::around(p, Vec3::splat(4.)), &mut o);
        o.lights.len()
    };
    let n = lights();
    assert_eq!(m.pull(7, p), Some((p, true)));
    assert_eq!(lights(), n - 1);
    assert_eq!(m.pull(7, p), Some((p, true)));
    assert_eq!(lights(), n);
}
