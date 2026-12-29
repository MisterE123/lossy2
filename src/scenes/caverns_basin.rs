// The open sea as a hollow in the rock. Part of caverns.rs.
// caverns_sea.rs says where the shore runs (`Sea::shore`) and where the caves are; here it is hewn out. The open water is a few great upright cylinders, as large as the shore allows; the cliffs are cut into its rim in stretches some 20 m long, each a thing of its own, so that a plan at the shore takes only the stretches it needs.
// A cliff over the sea follows the joints of the rock and not the line of the water: tall flat faces with corners between them, that lean out over the water because the foot is worn away faster than the wall. At the height of the water a notch, 1 to 3 m deep (Phang Nga, Railay). What fell lies at the foot, half in the water.
/// how high it is open over the water: far over what one can see in that air
const OPEN: f32 = 150.0;
/// the depth of the bed at the foot of the cliffs and out in the middle
const FOOT: f32 = 3.0; const MIDST: f32 = 7.0;
/// a piece of the basin: the open water, or a stretch of its shore
#[derive(Clone, Copy, Debug)] struct Bay { /// on the shore, in the middle of the stretch
    at: Vec3, /// over the sea it belongs to
    sea: u32, open: bool }
impl Bay {
    /// where `hanging` looks for rock that nothing holds: half the length of a stretch, and as far as its neighbours look too. The order of the jobs (caverns.rs, ahead) must know it as well
    fn looks(&self) -> Aabb { const HALF: f32 = 18.0; Aabb { lo: self.at - vec3(HALF, FOOT + 2.0, HALF), hi: self.at + vec3(HALF, 33.0, HALF) } }
}
/// is the sea in the game? SEA=0 leaves it out, to compare. The trial map has it always
fn seas_on() -> bool { static ON: OnceLock<bool> = OnceLock::new(); *ON.get_or_init(|| std::env::var("SEA").map_or(true, |v| v != "0")) }
impl Sea {
    /// the line of the cliffs, every couple of metres: place and the way out into the rock
    fn coast(&self) -> Vec<(Vec3, Vec3)> { const N: usize = 384; let at = |k: usize| { let a = (k % N) as f32 / N as f32 * std::f32::consts::TAU; let d = vec3(a.cos(), 0.0, a.sin()); vec3(self.c.x, self.y, self.c.z) + d * self.shore(d) }; (0..N).map(|k| { let t = at(k + 2) - at(k + N - 2); let n = vec3(t.z, 0.0, -t.x).normalize_or(Vec3::X); (at(k), if n.dot(flat(at(k) - self.c)) < 0.0 { -n } else { n }) }).collect() }
    /// the coast in pieces of some 20 m: from which point to which
    fn stretches(&self, co: &[(Vec3, Vec3)]) -> Vec<(usize, usize)> { let mut v = vec![]; let mut a = 0; while a < co.len() { let mut l = 0.0; let mut b = a; while b < co.len() && l < 20.0 { l += co[b].0.distance(co[(b + 1) % co.len()].0); b += 1; } /* no short rest at the end */ if co.len() - b < 6 { b = co.len(); } v.push((a, b)); a = b; } v }
    /// how deep the bed lies under the water, `off` metres from the cliff
    fn deep(&self, p: Vec3, off: f32) -> f32 { let u = (-off / 30.0).clamp(0.0, 1.0); FOOT + (MIDST - FOOT) * u * u * (3.0 - 2.0 * u) + 0.5 * gn(vec3(p.x / 17.0, 2.0, p.z / 17.0)) }
    /// upright cylinders that together leave open all water farther than a few metres from the cliffs: always the one next that wins most
    fn discs(&self) -> Vec<(Vec3, f32)> { const NEAR: f32 = 4.0; let co = self.coast(); let far = |p: Vec3| co.iter().map(|q| (q.0.x - p.x).powi(2) + (q.0.z - p.z).powi(2)).fold(f32::MAX, f32::min).sqrt(); let m = (self.r * 1.6 / 4.0) as i32; let mut cells: Vec<Vec3> = vec![]; let mut may: Vec<(Vec3, f32)> = vec![]; for z in -m..=m { for x in -m..=m { let p = self.c + vec3(x as f32, 0.0, z as f32) * 4.0; if self.off(p) > -NEAR { continue; } let f = far(p); if f < NEAR + 2.0 { continue; } cells.push(p); if (x + z) % 2 == 0 { may.push((p, (f - NEAR).min(118.0))); } } }
        let mut out = vec![]; while !cells.is_empty() && out.len() < 40 { let Some((n, best)) = may.iter().map(|(p, r)| (cells.iter().filter(|c| flat(**c - *p).length_squared() < r * r).count(), (*p, *r))).max_by(|a, b| a.0.cmp(&b.0).then(a.1.1.total_cmp(&b.1.1))) else { break }; if n < 2 { break; } cells.retain(|c| flat(*c - best.0).length_squared() >= best.1 * best.1); out.push(best); }
        // That leaves the ground between the points of the grid. Where three circles did not quite meet, a needle of rock stood in the open
        // sea up to the sky, and the roughness of the rock broke it into pieces hanging in the air. So the rest is looked for metre by metre:
        // a place is only open if it lies well inside a circle, and each needle gets the widest circle that takes all of it.
        const FINE: f32 = 1.0; const IN: f32 = 0.9; let held = |p: Vec3, v: &[(Vec3, f32)]| v.iter().any(|(c, r)| flat(p - *c).length() < r - IN);
        let m = (self.r * 1.6 / FINE) as i32; let mut left: Vec<(Vec3, f32)> = vec![]; for z in -m..=m { for x in -m..=m { let p = self.c + vec3(x as f32, 0.0, z as f32) * FINE; if self.off(p) > -NEAR || held(p, &out) { continue; } let f = far(p) - NEAR; if f > IN + 0.1 { left.push((p, f)); } } }
        while let Some(best) = left.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)) { out.push(best); left.retain(|(p, _)| flat(*p - best.0).length() >= best.1 - IN); } out }
}
/// everything of the basin whose middle lies in one region
fn basin_feats(seed: u32, i: i32, j: i32, lands: &Lands, put: &mut dyn FnMut(u32, What, Plan, Vec<Rockfall>)) {
    let mine = |p: Vec3| ((p.x / REG).floor() as i32, (p.z / REG).floor() as i32) == (i, j);
    for q in &lands.seas { let reach = q.r * 1.7 + REG; if (q.c.x - (i as f32 + 0.5) * REG).abs() > reach || (q.c.z - (j as f32 + 0.5) * REG).abs() > reach { continue; }
        let k = lands.v.iter().find(|c| c.key == q.key).unwrap(); let rm = walls(k); let rock = CoastRock::new(seed, k); let up = |y: f32| vec3(0.0, q.y + y, 0.0);
        for (n, (p, r)) in q.open.get_or_init(|| q.discs()).iter().copied().enumerate() { if !mine(p) { continue; } let mut o = Plan::default(); let p = flat(p); let low = -MIDST - 2.5; let v = &mut o.prims; v.push(Prim::cylinder(p + up((OPEN + low) * 0.5), Q, r, (OPEN - low) * 0.5, 0.0, 1.5).mat(rm).carve().blend(0.8)); v.push(Prim::cylinder(p + up(-MIDST - 2.0), Q, r + 5.0, 2.0, 0.0, 0.3).mat(SAND).tag(1.0, 0.0).layer(L_FILL).blend(RUNS)); put(hash(&[q.key, 0x3e8, n as u32]), What::S(Bay { at: p + up(0.0), sea: q.key, open: true }), o, vec![]); }
        for (n, (p, w, h)) in q.stacks.iter().enumerate() { if !mine(*p) { continue; } let mut o = Plan::default(); stack(seed, &rock, flat(*p) + up(0.0), *w, *h, rm, hash(&[q.key, 0x3e9, n as u32]), &mut o.prims); put(hash(&[q.key, 0x3e9, n as u32]), What::S(Bay { at: flat(*p) + up(0.0), sea: q.key, open: true }), o, vec![]); }
        let co = q.coast(); for (n, (a, b)) in q.stretches(&co).into_iter().enumerate() { let mid = co[(a + b) / 2]; if !mine(mid.0) { continue; } let key = hash(&[q.key, 0x3ea, n as u32]); let mut o = Plan::default(); let mut events = vec![]; cliff(seed, q, &rock, &co[a..b], rm, key, q.beaches.contains(&(n as u32)), &mut o, &mut events); put(key, What::S(Bay { at: mid.0, sea: q.key, open: false }), o, events); } }
}
/// how softly sand runs up to what stands in it. Less than the 40 cm from which on a pile and its blocks give only a rough distance (heapD, stackD in prim.wgsl): with more, the sand had a step wherever that began. All of it bears the mark 1: nothing but sand. Without a mark mud and stones lie in patches among it (bed in caverns.src.wgsl), as floods leave them in a cave; the waves have long sorted them
const RUNS: f32 = 0.36;
/// The two joint traces are the ones that lead the sea caves. Measure dip
/// within one fault block, but find each parting at its actual slipped height.
struct CoastRock {
    along: Vec3,
    cross: Vec3,
    spacing: f32,
    work: f32,
}
impl CoastRock {
    fn new(seed: u32, c: &Country) -> Self {
        let along = strike(c.c, seed);
        let cross = yawq(c.lay.twist.to_radians()) * along;
        let mut r = Rng::new(&[seed, c.key, 0x3ed]);
        Self { along, cross, spacing: r.range(3.8, 6.4) / (0.6 + c.lay.j),
            work: r.range(0.28, 0.95) }
    }
    fn face(&self, n: Vec3) -> Vec3 {
        let a = self.along.cross(Vec3::Y);
        let b = self.cross.cross(Vec3::Y);
        [a, -a, b, -b].into_iter().max_by(|a,b| a.dot(n).total_cmp(&b.dot(n))).unwrap()
    }
    fn parting(p: Vec3) -> Vec3 {
        let z = strata::height(p);
        let b = strata::bed(z);
        let delta = if z - b.lo < b.hi - z { b.lo - z } else { b.hi - z };
        p + Vec3::Y * delta
    }
    fn bed(p: Vec3, dir: Vec3) -> Quat {
        let rise = |d| strata::height_at(p + d, 0.0) - strata::height_at(p - d, 0.0);
        let normal = vec3(rise(Vec3::X * 2.0), 4.0, rise(Vec3::Z * 2.0)).normalize();
        Quat::from_rotation_arc(Vec3::Y, normal) * yawq(facing(dir))
    }
}
/// one stretch of the cliffs
fn cliff(seed: u32, q: &Sea, rock: &CoastRock, line: &[(Vec3, Vec3)], rm: u32, key: u32, beach: bool, o: &mut Plan, events: &mut Vec<Rockfall>) {
    let mut r = Rng::new(&[seed, key, 0x3eb]); let v = &mut o.prims; let work = rock.work;
    let mouth = |p: Vec3| q.caves.iter().flat_map(|k| &k.pts[..k.pts.len().min(5)]).map(|s| flat(s.p - p).length() - s.w).fold(1e9, f32::min); let long: f32 = line.windows(2).map(|w| w[0].0.distance(w[1].0)).sum(); let at = |t: f32| line[((t * line.len() as f32) as usize).min(line.len() - 1)];
    // A block can miss the lip of a skew mouth yet cross its approach
    // farther out. Reserve the whole channel, as for an isolated stack.
    let clear = |at: Vec3, radius: f32| q.caves.iter().all(|c| {
        let a = c.pts[3].p;
        let axis = flat(c.pts[0].p - a).normalize_or(Vec3::X);
        let d = flat(at - a);
        (d - axis * d.dot(axis).clamp(0.0, 22.0)).length() > radius + c.pts[2].w + 0.6
    });
    // first everything before the cliff, up to its line, joined to the great cylinders: whatever the faces do, no rock is left hanging in the air between them
    let k = (long / 4.5).ceil().max(2.0) as i32; for i in 0..=k { let (p, n) = at((i as f32 / k as f32).min(0.999)); let e = r.range(4.6, 5.6); let low = -FOOT - 1.5; v.push(Prim::cylinder(p - n * (e + r.range(-0.2, 0.5)) + Vec3::Y * (OPEN - 4.0 + low) * 0.5, Q, e, (OPEN - 4.0 - low) * 0.5, 0.0, 0.8).mat(rm).carve().blend(0.7)); }
    // the faces: each along a joint, from the bed up into the fog
    let m = (long / r.range(6.0, 8.5)).ceil().max(2.0) as i32; for i in 0..m { let (p, n) = at((i as f32 + r.range(0.25, 0.75)) / m as f32); let dir = rock.face(n); let dir = Quat::from_rotation_y(r.about(0.0, 0.07)) * dir; let skew = 1.0 - dir.dot(n).clamp(0.0, 1.0);
        let wide = r.range(4.2, 8.0) * (1.0 - 0.5 * skew); let lean = r.range(0.02, 0.10); let out = r.range(-1.3, 1.5) - 2.0 * skew; let (lo, hi) = (-FOOT - r.range(0.6, 2.0), OPEN - 15.0); let rot = yawq(facing(dir)) * Quat::from_rotation_x(-lean); let deep = 7.5; let axis = rot * Vec3::Y;
        v.push(Prim::cuboid(p + dir * (out - deep) + axis * (lo + hi) * 0.5, rot, vec3(wide, (hi - lo) * 0.5, deep), r.range(0.35, 1.0)).mat(rm).carve().blend(0.45));
        // Keep the upper wall whole. Below, the weak beds retreat as
        // far as the next joint, leaving a buttress between neighbouring cuts.
        let side = dir.cross(Vec3::Y);
        let foot = p + dir * out;
        if r.chance(0.55) {
            let h = r.range(4.0, 15.0);
            let back = r.range(1.2, 2.8);
            let w = wide * r.range(0.41, 0.92);
            let turn = r.about(0.0, 0.05);
            let under = r.range(0.3, 1.15);
            let at = foot + side * r.range(-0.4, 0.4) * wide;
            let round = r.range(0.15, 0.48);
            let lip = CoastRock::parting(at + Vec3::Y * h);
            let weak = strata::strata(lip - Vec3::Y * 0.07).r < 0.0;
            if mouth(at) > w {
                let cut = CoastRock::bed(lip, dir) * yawq(turn);
                let hh = (lip.y - q.y + FOOT + 1.0) * 0.5;
                let reach = back + work * if weak { 2.0 * under } else { 0.42 };
                v.push(Prim::cuboid(lip + cut * vec3(0.0, -hh, reach - 5.0),
                    cut, vec3(w, hh, 5.0), round).mat(rm).carve().blend(0.22));
            }
        }
        // the notch, where the water stands and gnaws: deepest a little over its middle height
        let back = r.range(1.0, 2.7); let hh = r.range(0.85, 1.25); v.push(Prim::cuboid(p + dir * (out + back - 6.0) + Vec3::Y * (hh - 0.65), yawq(facing(dir)), vec3(wide + back * 0.7, hh, 6.0), hh * 0.92).mat(rm).carve().blend(0.35));
        let mut fallen = false;
        for _ in 0..r.int(1, 3) {
            let h = 2.0 + 16.0 * r.f().powf(1.4);
            let yaw = r.about(0.0, 0.065);
            let tilt = r.about(0.0, 0.025);
            let roll = r.about(0.0, 0.025);
            let e = vec3(r.range(0.8, 2.6), r.range(0.4, 1.3), r.range(0.7, 1.8));
            let base = foot + side * r.range(-0.85, 0.85) * wide;
            if mouth(base) <= e.x + 0.8 { continue; }
            let lip = CoastRock::parting(base + (Vec3::Y - dir * lean) * h);
            let dip = CoastRock::bed(lip, dir) * Quat::from_euler(glam::EulerRot::YXZ, yaw, tilt, roll);
            let start = v.len();
            scar(v, lip + dip * Vec3::Y * e.y, e, 2, rm);
            for face in &mut v[start..] { face.par.y = -7.0; }
            let at = base - n * (e.z + 1.8);
            if !beach && !fallen && e.x * e.y > 1.7 && clear(at, (e.x * 0.8).hypot(e.z) + 1.6) {
                let size = vec3(e.x * 0.8, 2.8, e.z);
                let fall = dip * Quat::from_rotation_z((roll * 15.0).clamp(-0.55, 0.55));
                v.push(broken(hash(&[key, i as u32]), at - Vec3::Y * 1.84, fall, size, rm).mat(rm).layer(L_SKIN).blend(0.09));
                fallen = true;
            }
        }
        // Open a gully along the joint leading inland, stopping below
        // the continuous upper wall. Preserve the free channel at a mouth.
        if r.chance(0.35) {
            let cut = r.range(0.42, 1.4) * (0.55 + work);
            let back = r.range(1.3, 3.2) + work * 1.35;
            let at = foot + side * r.range(-0.9, 0.9) * wide;
            let h = r.range(10.0, 18.0);
            let lo = r.range(-1.5, 1.0);
            let deep = r.range(4.0, 6.0);
            if mouth(at) > cut + 1.6 {
                v.push(Prim::cuboid(at + rot * vec3(0.0, (lo+h)*0.5, back-deep), rot,
                    vec3(cut, (h-lo)*0.5, deep), 0.14).mat(rm).carve().blend(0.15));
            }
        }
    }
    // the sand comes up towards the cliff
    let (p, n) = at(0.5); let w = long * 0.5 + 9.0; let y = -q.deep(p, 0.0); v.push(Prim::ellipsoid(p - n * 3.0 + Vec3::Y * (y - 4.0), yawq(facing(n)), vec3(w, 4.0, 19.0)).mat(SAND).tag(1.0, 0.0).layer(L_FILL).blend(RUNS));
    if beach { let up = r.range(0.7, 1.3); v.push(Prim::ellipsoid(p + n * 1.5 + Vec3::Y * (up - 7.0), yawq(facing(n)), vec3(w * 0.72, 7.0, 15.0)).mat(SAND).tag(1.0, 0.0).layer(L_FILL).blend(RUNS)); }
    // what came down lies at the foot; the waves carry off the small pieces
    for _ in 0..if beach { 1 } else { r.int(0, 3) } { let (p, n) = at(r.f()); let w = r.range(2.2, 6.0).max(if beach { 4.0 } else { 0.0 }); if mouth(p) < w + 1.5 { continue; } let base = if beach { -1.8 } else { y };
        let high = (r.range(1.6, 4.6) + if beach { 1.8 } else { 0.0 }).min(w * 0.75);
        pile(events, p - n * r.range(-0.8, 1.8) + Vec3::Y * base, r.f() * 6.0, (w, w * r.range(0.6, 0.95)), high, breaking(p + Vec3::Y * (base + high + w), rm, 0.0));
        r.f();
    }
}
/// Where a cave comes out beside a notch or a chute, a bit of rock may have been cut free on all sides. Whatever hangs together with neither the walls nor the bed has long fallen: it is dug away. Looked for on a grid of half a metre; where the rock or the air is thick a coarser one will do. What only a skin joins to the wall hangs too
fn hanging(seed: u32, f: &Feat, b: &Bay) -> Vec<Prim> {
    const ST: f32 = 0.5; const SKIN_: f32 = -0.12; let a = b.looks(); let mut all = Plan::default(); for q in feats(seed, &a) { all.prims.extend(kept(seed, &q).iter().filter(|p| p.op != Op::Paint as u32 && p.layer < L_THING).cloned()); } all.finish(&a); let rock = Field::over(all.prims, a.lo, a.hi);
    let m = ((a.hi - a.lo) / (9.0 * ST)).floor().as_ivec3().max(IVec3::ONE) * 3; let n = m * 3; let id = |c: IVec3| (c.x + n.x * (c.z + n.z * c.y)) as usize; let at = |c: IVec3| a.lo + (c.as_vec3() + 0.5) * ST; let mut full = vec![false; (n.x * n.y * n.z) as usize];
    let wide: Vec<Option<bool>> = { let w = m / 3; (0..w.x * w.y * w.z).map(|i| { let d = rock.d(at(ivec3(i % w.x, i / (w.x * w.z), i / w.x % w.z) * 9 + 4)); (d.abs() > 4.0).then_some(d < 0.0) }).collect() };
    for y in 0..m.y { for z in 0..m.z { for x in 0..m.x { let c = ivec3(x, y, z) * 3; if let Some(d) = wide[((x / 3) + m.x / 3 * (z / 3 + m.z / 3 * (y / 3))) as usize] { if d { for k in 0..27 { full[id(c + ivec3(k % 3, k / 9, k / 3 % 3))] = true; } } continue; } let d = rock.d(at(c + 1)); for k in 0..27 { let e = c + ivec3(k % 3, k / 9, k / 3 % 3); full[id(e)] = if d.abs() > 1.25 { d < 0.0 } else { rock.d(at(e)) < SKIN_ }; } } } }
    let near = [IVec3::X, -IVec3::X, IVec3::Y, -IVec3::Y, IVec3::Z, -IVec3::Z]; let inside = |c: IVec3| c.cmpge(IVec3::ZERO).all() && c.cmplt(n).all(); let edge = |c: IVec3| c.cmpeq(IVec3::ZERO).any() || c.cmpeq(n - 1).any(); let cells = || (0..n.y).flat_map(move |y| (0..n.z).flat_map(move |z| (0..n.x).map(move |x| ivec3(x, y, z)))); let mut go: Vec<IVec3> = cells().filter(|c| edge(*c) && full[id(*c)]).collect(); while let Some(c) = go.pop() { if !std::mem::replace(&mut full[id(c)], false) { continue; } go.extend(near.iter().map(|e| c + *e).filter(|e| inside(*e) && full[id(*e)])); }
    /* what is left hangs. Two metres of it at a time, that no more than itself goes */ let mut bits: std::collections::BTreeMap<[i32; 3], (Vec3, Vec3)> = Default::default(); for c in cells().filter(|c| full[id(*c)]) { let p = at(c); let e = bits.entry((c / 4).to_array()).or_insert((p, p)); e.0 = e.0.min(p); e.1 = e.1.max(p); } let mat = f.body.prims.iter().find(|p| p.op == Op::Carve as u32).map_or(LIME, |p| p.mat); bits.values().take(60).map(|(l, h)| roomy(Prim::ellipsoid((*l + *h) * 0.5, Quat::IDENTITY, (*h - *l) * 0.5 * 1.5 + 0.75).mat(mat).carve().blend(0.10))).collect()
}
/// Keep an intact core down to the sand. A downward-facing fracture
/// which would cut the whole base off is not a possible surviving rib.
fn sea_rib(c: Vec3, rot: Quat, e: Vec3, key: u32) -> Prim {
    let mut rib = Prim::cuboid(c, rot, e, 0.08);
    for i in 0..32 {
        let trial = Prim::block(c, rot, e, 4, hash(&[key, i]), 0.055);
        if crate::sdf::cuts(&trial).all(|(n, h)| -n.y * e.y + 0.18 * e.x.min(e.z) < h) {
            rib = trial;
            break;
        }
    }
    rib
}
/// A strip of cliff left between two long joints. Cross
/// joints divide it into ribs. Each bears on the seabed, even across a cleft.
fn stack(seed: u32, rock: &CoastRock, p: Vec3, w: f32, h: f32, rm: u32, key: u32, v: &mut Vec<Prim>) {
    let mut r = Rng::new(&[seed, key, 0x3ec]);
    let age = (rock.work + r.range(-0.22, 0.22)).clamp(0.1, 1.0);
    let long = if r.chance(0.72) { rock.along } else { rock.cross };
    let side = long.cross(Vec3::Y);
    let half = w * (0.62 - 0.24 * age);
    let count = (2.0 * w / rock.spacing + age).ceil().clamp(2.0, 6.0) as i32;
    let step = 2.0 * w / count as f32;
    let cleft = 1 + (r.u() % (count - 1) as u32) as i32;
    let high = r.range(-0.55, 0.55);
    let mut a = -w;
    for i in 0..count {
        let b = if i + 1 == count { w } else { -w + step * (i as f32 + r.range(0.8, 1.2)) };
        let gap = if i == cleft { (0.18 + age * 0.56).min(step * 0.26) } else { -0.12 };
        let u = (a + gap + b) * 0.5 / w;
        let mid = p + long * (w * u) + side * half * r.range(-0.23, 0.23);
        let width = half * (1.0 - 0.36 * u.abs()) * r.range(0.82, 1.15);
        let loss = (u - high).abs() * (0.29 + 0.36 * age) + r.range(-0.08, 0.08);
        let top = CoastRock::parting(mid + Vec3::Y * h * (1.0 - loss));
        let rot = CoastRock::bed(mid, long);
        let axis = rot * Vec3::Y;
        let cap = (top.y - p.y).clamp(h * 0.22, h * 1.08);
        let base = -MIDST - 3.0;
        let len = (b - a - gap) * 0.5;
        let c = mid + axis * ((cap + base) * 0.5 / axis.y);
        v.push(sea_rib(c, rot, vec3(width, (cap - base) * 0.5 / axis.y, len), hash(&[key, i as u32]))
            .mat(rm).layer(L_SKIN).blend(0.09));
        // An outer leaf survives up to a lower parting on the sheltered side.
        let face = if r.chance(0.5) { side } else { -side };
        let ledge = mid + face * width * 0.92;
        let lip = CoastRock::parting(ledge + Vec3::Y * cap * r.range(0.22, 0.91));
        let rise = (lip.y - p.y).clamp(0.28, cap);
        let e = vec3(width * r.range(0.25, 0.48), (rise - base) * 0.5, len * r.range(0.48, 0.94));
        v.push(sea_rib(ledge + axis * ((rise + base) * 0.5), rot, e, r.u())
            .mat(rm).layer(L_SKIN).blend(0.08));
        // Wave quarrying removes only part of one face, never an entire course.
        let bite = (age * width * 0.63).min(1.1);
        let hit = mid - face * (width + 0.36) + Vec3::Y * 0.28;
        v.push(Prim::cuboid(hit, yawq(facing(long)), vec3(0.36 + bite, 0.42 + 0.32 * age, len * 1.07), 0.24)
            .carve().layer(L_DUG).mat(rm).blend(0.12));
        // At a weak bed below a harder one the lower face retreats.
        // Stop inside this rib. The course above still bears on its core.
        if width > 0.9 && cap > 3.0 {
            let mut joint = Rng::new(&[key, i as u32, 0x3f8]);
            let at = mid + axis * (cap * joint.range(0.28, 0.83) / axis.y);
            let lip = CoastRock::parting(at);
            let lower = strata::strata(lip - Vec3::Y * 0.04);
            let upper = strata::strata(lip + Vec3::Y * 0.04);
            if upper.r > lower.r && lip.y > p.y + 1.1 && lip.y < top.y - 0.5 {
                let depth = (0.13 + (upper.r - lower.r) * (1.4 + age)).min(width * 0.36);
                let hh = ((lower.hi - lower.lo) * 0.45).clamp(0.08, 0.57);
                let centre = lip - face * width - axis * hh + long * len * joint.range(-0.3, 0.3);
                v.push(Prim::cuboid(centre, rot, vec3(depth, hh, len * 0.81), 0.055)
                    .carve().layer(L_DUG).mat(rm).blend(0.055));
            }
        }
        a = b;
    }
    // Broken wave platform. Its high end is buried in the standing ribs.
    for sign in [-1.0, 1.0] {
        let run = w * r.range(0.36, 0.63);
        let rot = yawq(facing(long * sign)) * Quat::from_rotation_x(r.range(0.19, 0.46));
        let end = p + long * sign * w * 0.76 + side * half * r.range(-0.55,0.55);
        let up = rot * Vec3::Y;
        v.push(Prim::cuboid(end - up * 4.9, rot, vec3(half * 1.18, 5.0, run), 0.19)
            .mat(rm).layer(L_SKIN).blend(0.21));
        for _ in 0..r.int(2, 5) {
            let d = r.range(0.32, 0.83) * half.min(1.8);
            let at = end + rot * vec3(r.range(-0.97, 0.97) * half, -0.12, r.range(-0.4, 0.83) * run);
            let turn = rot * yawq(r.range(-0.85,0.85)) * Quat::from_rotation_z(r.range(-0.6,0.6));
            v.push(breaking(at + Vec3::Y * run, rm, 0.3).fragment(r.u(), at, turn, d)
                .mat(rm).layer(L_SKIN).blend(0.06));
        }
    }
}
// ---- its water
// A place owns one travel-time table, even if a new plan sees only a
// cave mouth. Keep just the last few, independently of the country cache.
fn wave_chart(seed: u32, q: &Sea) -> Arc<crate::waves::Chart> {
    static CACHE: Kept<(u32,u32),Arc<crate::waves::Chart>> = OnceLock::new();
    once(&CACHE,(seed,q.key),3,|| {
        let smooth = |a: f32,b: f32,x: f32| {
            let u=((x-a)/(b-a)).clamp(0.,1.);
            u*u*(3.-2.*u)
        };
        let co = q.coast();
        let stretches = q.stretches(&co);
        let banks: Vec<_> = q.beaches.iter().map(|&i| {
            let (a,b) = stretches[i as usize];
            let (p,n) = co[(a+b)/2];
            let length: f32 = co[a..b].windows(2).map(|v| v[0].0.distance(v[1].0)).sum();
            (p+n*1.5,n,(length*0.5+9.)*0.72)
        }).collect();
        let radius = co.iter().map(|p| flat(p.0-q.c).length()).fold(0.,f32::max);
        let wind = vec3(0.933,0.,0.36);
        Arc::new(crate::waves::Chart::new(vec2(q.c.x,q.c.z),radius+crate::plan::CALM,q.key,|x| {
            let p = vec3(x.x,q.y,x.y);
            let off = q.off(p);
            if off >= crate::plan::CALM { return (FOOT,0.); }
            let mut depth = q.deep(p,off).min(MIDST);
            // The same footprint as the raised ellipsoid in cliff. Take
            // the upper beach profile, so even the highest beach is safe.
            for &(centre,n,width) in &banks {
                let v = p-centre;
                let r2 = (v.dot(n)/15.).powi(2)+(v.dot(n.cross(Vec3::Y))/width).powi(2);
                if r2 < 1. { depth = depth.min(5.7-7.*(1.-r2).sqrt()); }
            }
            let mut exposure = Water::calmed(off);
            if off > -4. {
                for cave in &q.caves {
                    if p.x<cave.lo.x || p.x>cave.hi.x || p.z<cave.lo.z || p.z>cave.hi.z {continue;}
                    if let Some(pt) = cave.pts.iter().min_by(|a,b| flat(a.p-p).length_squared().total_cmp(&flat(b.p-p).length_squared())) {
                        if flat(pt.p-p).length() < pt.w+2. { depth=depth.min(q.y-pt.p.y); }
                    }
                }
            }
            // A stack casts a spreading, weakening wave shadow. Upwind
            // reaches cut off by a headland lose part of the set too.
            for &(at,r,_) in &q.stacks {
                let v = flat(p-at);
                let along = v.dot(wind);
                if along > 0. && along < 50. {
                    let across = v.dot(wind.cross(Vec3::Y)).abs();
                    exposure *= 1.-0.72*(1.-smooth(0.,r+0.24*along,across))
                        *smooth(0.,r,along)*(1.-smooth(r,50.,along));
                }
            }
            if off > -32. {
                let up = q.off(p-wind*14.).min(q.off(p-wind*7.));
                exposure *= 1.-0.54*smooth(-2.,6.,up);
            }
            (depth.max(0.),exposure)
        }))
    })
}
const WAVE: f32 = crate::waves::NORMAL;
/// green water, clear for some metres
const SEA_TINT: Vec3 = vec3(0.26, 0.60, 0.53); const SEA_MURK: f32 = 0.2;
fn sea_water(y: f32) -> Water { Water { mask: [0; 4], lo: vec3(0.0, y - MIDST - 3.0, 0.0), hi: vec3(0.0, y + crate::waves::HIGH, 0.0), level: y, murk: SEA_MURK, tint: SEA_TINT, flow: 1.0 + WAVE / 0.45 } }
/// The sea that reaches into an area, lights it or stands in caves there, as the first of its waters. This alone says whether a plan has it: `Plan::finish` leaves it in, though its own water may lie outside
fn open_seas(seed: u32, a: &Aabb, out: &mut Plan) { if !seas_on() && seed & GAME != 0 { return; } let mid = (a.lo + a.hi) * 0.5; let half = flat(a.hi - a.lo).length() * 0.5; /* its water in the caves asks its table how far in it is, however long the cave: no plan has the one without the other */ let rides = out.waters.iter().any(|w| w.flow > 1.0); let l = Lands::near(seed, mid, half + if rides { SEAS } else { 100.0 }); let Some(q) = l.seas.iter().min_by(|p, q| p.off(mid).total_cmp(&q.off(mid))) else { return }; if !rides && (q.off(mid) > half + crate::plan::CALM + 10.0 || q.y > a.hi.y + 60.0 || q.y < a.lo.y - 60.0) { return; } out.sea(sea_water(q.y), q.c, |d| q.shore(d)); out.waves = Some(wave_chart(seed,q)); }
/// So far a wave runs into the rock beyond the last water, in cells: the surface has to reach the rock everywhere
const LAPS: usize = 3;
/// so far the sea goes round corners from the line of one of its caves, in cells (8 m)
const TURNS: usize = 32;
/// the rock one has to know to say where the sea stands in a tile of its caves. The order of the jobs (caverns.rs, ahead) must know it too
fn sea_rock(y: f32, i: i32, j: i32) -> Aabb { let m = (TURNS + LAPS + 2) as f32 * WS; let lo = vec3(i as f32 * WT, y, j as f32 * WT); Aabb { lo: lo - vec3(m, MIDST + 2.0, m), hi: lo + vec3(WT + m, 2.0, WT + m) } }
/// the sea in one tile: the sheet that is drawn, over each cell how deep down it goes and where the first rock is over it (looked for up to 2 m), if it stands there, and its height
type SeaCells = (Option<Pond>, Vec<Option<(f32, f32)>>, f32);
fn sea_ponds(seed: u32, i: i32, j: i32) -> Arc<Vec<SeaCells>> { static C: Kept<(u32, i32, i32), Arc<Vec<SeaCells>>> = OnceLock::new(); once(&C, (seed, i, j), 900, || Arc::new(sea_poured(seed, i, j))) }
/// does the sea come into a tile with cells of its caves? Then it asks for the rock round there
fn sea_comes(seed: u32, i: i32, j: i32) -> Vec<(Arc<Sea>, Vec<usize>)> { let lo = vec3(i as f32 * WT, 0.0, j as f32 * WT); let m = (TURNS + LAPS + 1) as f32 * WS; sea_caves(seed, lo - m, lo + WT + m) }
/// The sea as the courses of the rivers know it, over a stretch of ground: asked with the middle of a cell and with the bottom and the top of the air there, the height of the sea if it stands in that air. To all other water that height is given, and it is where that water ends, on dry days and in a flood
fn sea_in(seed: u32, lo: Vec3, hi: Vec3) -> impl Fn(Vec3, f32, f32) -> Option<f32> { let (a, b) = (home(lo), home(hi)); let by: HashMap<(i32, i32), Arc<Vec<SeaCells>>> = (a.1..=b.1).flat_map(|j| (a.0..=b.0).map(move |i| (i, j))).map(|t| (t, sea_ponds(seed, t.0, t.1))).filter(|t| !t.1.is_empty()).collect(); let e = (WT / WS) as usize + 2;
    move |p, b, r| { if by.is_empty() { return None; } let t = home(p); let c = |v: f32, i: i32| ((v - i as f32 * WT) / WS) as usize + 1; by.get(&t)?.iter().find_map(|(_, bed, y)| bed[c(p.x, t.0) + e * c(p.z, t.1)].filter(|d| b < *y && r > d.0).map(|_| *y)) } }
/// The water in the caves of the sea, in one tile: the sea itself at its own height, as cells, for a cave has no round shore. It begins where the open water ends (plan::RIM), and is one surface with it: the same height, the same waves (sea.wgsl, calmed).
/// The sea stands where it can come to. A cave of the sea falls towards its mouth all along, so on its line, where that lies under the sea, there is sea water; from there it goes on from column to column through the open air, never through rock. The way it may go is bounded, so every tile finds the same without knowing the whole cave.
/// With it goes how far down it goes in every cell, and its height: there no other water stands (`pour`). The rim of the open water counts among them, for it lies in tiles too that no cave comes to
fn sea_poured(seed: u32, i: i32, j: i32) -> Vec<SeaCells> {
    let lo = vec3(i as f32 * WT, 0.0, j as f32 * WT); let mut out = vec![]; let e = (WT / WS) as usize + 2; let m = TURNS + LAPS; let n = e + 2 * m;
    for (q, caves) in sea_comes(seed, i, j) { let y = q.y; let at = |k: usize| lo + vec3(((k % n) as f32 - m as f32 - 0.5) * WS, y, ((k / n) as f32 - m as f32 - 0.5) * WS);
        // on the line of a cave, but for the last metres to its walls
        let mut from = vec![]; for c in caves { for s in q.caves[c].pts.windows(2) { let (a, d) = (flat(s[0].p), flat(s[1].p - s[0].p)); let w = s[0].w.min(s[1].w); let w = (0.6 * w).max(w - 4.0).max(WS * 0.8); let g = |v: f32, o: f32| (((v - o) / WS + m as f32 + 1.0).max(0.0) as usize).min(n); for z in g(a.z.min(a.z + d.z) - w, lo.z)..g(a.z.max(a.z + d.z) + w, lo.z) { for x in g(a.x.min(a.x + d.x) - w, lo.x)..g(a.x.max(a.x + d.x) + w, lo.x) { let k = x + n * z; let p = flat(at(k)); let u = ((p - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); if (p - a - d * u).length() < w && s[0].p.y + (s[1].p.y - s[0].p.y) * u < y - 0.05 { from.push((k,s[0].p.y + (s[1].p.y - s[0].p.y)*u)); } } } } }
        if from.is_empty() { continue; } from.sort_by(|a,b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))); from.dedup_by_key(|v| v.0); let a = sea_rock(y, i, j); let fl = rock_at(seed, a.lo, a.hi);
        // the water of one column: how high it goes (lower than the sea under a low roof, or under a wall that leans over it), and its bottom
        let column = |k: usize| -> Option<(f32, f32)> { let p = at(k); let u = if fl.d(p) > 0.0 { 0.0 } else { [0.4f32, 0.9, 1.5, 2.1, 2.7, 3.4, 4.1, 5.0].into_iter().find(|u| fl.d(p - Vec3::Y * *u) > 0.0)? }; let p = p - Vec3::Y * u; Some((p.y, fl.cast(p, Vec3::NEG_Y, 9.0).map_or(y - MIDST, |g| g.y))) };
        let mut wet: Vec<Option<(f32, f32)>> = vec![None; n * n]; let mut asked = vec![false; n * n]; let mut now = vec![]; for (k,bed) in from {
            asked[k] = true;
            wet[k] = column(k);
            // Another passage can cross just below the waterline. The
            // first floor hit from above then belongs to the bridge. Seed
            // the submerged passage underneath from its own axis as well.
            if wet[k].is_none_or(|(_,bottom)| bottom > bed + 0.12) {
                // The mapped floor lies below local banks and the bed's relief.
                let top = wet[k].map_or(y, |(_,bottom)| bottom);
                if let Some(p) = (1..=8).map(|i| at(k).with_y(bed + 0.18*i as f32))
                    .take_while(|p| p.y < top).find(|p| fl.d(*p) > 0.025) {
                    let bottom = fl.cast(p,Vec3::NEG_Y,MIDST).map_or(bed, |q| q.y);
                    wet[k] = Some((wet[k].map_or(p.y,|v| v.0),bottom));
                }
            }
            if wet[k].is_some() { now.push(k); }
        }
        let beside = |k: usize| { let (x, z) = (k % n, k / n); [(x > 0, k.wrapping_sub(1)), (x + 1 < n, k + 1), (z > 0, k.wrapping_sub(n)), (z + 1 < n, k + n)].into_iter().filter(|q| q.0).map(|q| q.1) }; let mut seen: HashMap<usize, Option<(f32, f32)>> = HashMap::new();
        for _ in 0..TURNS { let mut next = vec![]; for k in now { let (h, b) = wet[k].unwrap(); for o in beside(k) { if asked[o] { continue; } let c = *seen.entry(o).or_insert_with(|| column(o)); if c.is_some_and(|c| c.0.min(h) > c.1.max(b)) { asked[o] = true; wet[o] = c; next.push(o); } } } now = next; }
        let bead = |k: usize, d: f32, open: bool| Bead { bubbles: Vec2::ZERO, x: (k % n) as i32 - m as i32, z: (k / n) as i32 - m as i32, t: Tarn { level: y, murk: SEA_MURK, flow: 1.0 + WAVE / 0.45, ice: false }, d, open, own: true, go: Vec2::ZERO, need: 0.0, share: 1.0, lip: 0, under: None, sheet: 0 };
        // the rim of the open water is its own: here begins what it leaves
        let mut s: Sheet = (0..n * n).map(|k| wet[k].filter(|_| q.off(at(k)) > crate::plan::RIM - 0.4).map(|(h, b)| bead(k, (y - b).max(0.05), h == y))).collect();
        /* never through a thin wall into the air behind it */ for _ in 0..LAPS { let more: Vec<usize> = (0..n * n).filter(|k| s[*k].is_none_or(|b| !b.open) && beside(*k).any(|o| s[o].is_some_and(|b| b.open)) && fl.d(at(*k)) <= 0.0).collect(); for k in more { let d = s[k].map_or(0.1, |b| b.d); s[k] = Some(bead(k, d, true)); } }
        let own = |k: usize| k % e + m + n * (k / e + m); out.push((pond((0..e * e).map(|k| s[own(k)]).collect(), &[], false), (0..e * e).map(|k| wet[own(k)].map(|w| { let p = vec3(at(own(k)).x, w.0, at(own(k)).z); (w.1, if w.0 < y { w.0 } else { fl.cast(p, Vec3::Y, 2.0).map_or(y + 2.0, |g| g.y) }) })).collect(), y)); }
    for q in seas_in(seed, lo, lo + WT) { if q.off(lo + vec3(WT, 0.0, WT) * 0.5) < crate::plan::RIM + WT { out.push((None, (0..e * e).map(|k| (q.off(lo + vec3(((k % e) as f32 - 0.5) * WS, 0.0, ((k / e) as f32 - 0.5) * WS)) < crate::plan::RIM).then_some((q.y - MIDST, q.y))).collect(), q.y)); } }
    out
}
/// places to see a sea from, for the finder: on its beaches, looking out; afloat on it or before one of its stacks; or in its caves, some way in, looking back at the day
fn sea_sights(seed: u32, c: &Country, what: Shore) -> Vec<(String, Vec3, f32, f32)> {
    let l = Lands::near(seed, c.c, 200.0); let Some(q) = l.seas.iter().find(|q| q.key == c.key) else { return vec![] }; let yaw = |d: Vec3| (-d.x).atan2(-d.z);
    let afloat = |p: Vec3, yaw: f32, pitch: f32, name: String| { let e = vec3(p.x, q.y + 0.75, p.z); (field(seed, e - vec3(3.0, 3.0, 3.0), e + 3.0).d(e) > 0.4).then_some((name, e, yaw, pitch)) };
    if what == Shore::Water { return afloat(q.c, 0.0, 0.08, format!("Open sea, {:.0} m across, on the water", q.r * 2.0)).into_iter().collect(); }
    if what == Shore::Stack { /* from the side of the open water, so far off that all of it is in sight */
        return q.stacks.iter().filter_map(|(p, w, h)| { let d = flat(q.c - *p).normalize_or(Vec3::X); let off = w * 1.5 + h.max(4.0) * 1.3; afloat(flat(*p) + d * off, yaw(-d), 0.12, format!("Sea stack, {h:.0} m high")) }).collect(); }
    if what == Shore::Cave { let mut v: Vec<&SeaCave> = q.caves.iter().filter(|k| k.pts.len() > 12 && k.pts[2].w > 1.6).collect(); v.sort_by(|a, b| (b.pts[2].w * b.pts.len() as f32).total_cmp(&(a.pts[2].w * a.pts.len() as f32))); return v.into_iter().take(5).filter_map(|k| { let i = ((4.0 + k.pts[2].w * 2.2) / 2.0) as usize + 2; let i = i.min(k.pts.len() - 4); let p = k.pts[i].p; let fl = field(seed, vec3(p.x - 3.0, q.y - 2.0, p.z - 3.0), vec3(p.x + 3.0, q.y + 4.0, p.z + 3.0)); let e = vec3(p.x, q.y + 0.75, p.z); if fl.d(e) < 0.4 { return None; } Some((format!("Sea cave, {:.0} m wide, {:.0} m deep into the cliff", k.pts[2].w * 2.0, k.pts.len() as f32 * 2.0 - 4.0), e, yaw(flat(k.pts[1].p - p)), 0.04)) }).collect(); }
    let co = q.coast(); let st = q.stretches(&co); q.beaches.iter().filter_map(|b| { let (a, e) = st[*b as usize]; let fl = { let m = flat(co[(a + e) / 2].0); field(seed, m + vec3(-16.0, q.y - 3.0, -16.0), m + vec3(16.0, q.y + 6.0, 16.0)) }; (a..e).flat_map(|k| [0.0f32, 1.5, 3.0].map(|b| (k, b))).filter_map(|(k, back)| { let (p, n) = co[k]; let o = flat(p) - n * back + Vec3::Y * (q.y + 2.4); if fl.d(o) < 0.3 { return None; } /* there is no roof here: what stands high enough is the sky */ let e = fl.floor(o)? + Vec3::Y * 1.6; if fl.d(e) < 0.3 { return None; } let free = fl.cast(e, -n, 14.0).map_or(14.0, |h| h.distance(e)); (e.y > q.y + 1.7 && free > 9.0).then_some((e, n, free - (k as f32 - ((a + st[*b as usize].1) / 2) as f32).abs() * 0.3)) }).max_by(|x, y| x.2.total_cmp(&y.2)).map(|(e, n, _)| (format!("Open sea, {:.0} m across, from a beach", q.r * 2.0), e, yaw(-n), 0.05)) }).collect()
}
#[cfg(test)] mod basin_tests { use super::*;
    /// these tests need the sea in the game: without SEA=1 one calls itself again with it
    fn with_sea(name: &str) -> bool { if seas_on() { return true; } let o = std::process::Command::new(std::env::current_exe().unwrap()).args([&format!("scenes::caverns::basin_tests::{name}"), "--exact", "--nocapture"]).env("SEA", "1").output().unwrap(); print!("{}", String::from_utf8_lossy(&o.stdout)); assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).contains("1 passed"), "{}", String::from_utf8_lossy(&o.stderr)); false }
    #[test]
    fn coast2_floor_blocks_leave_the_throat_clear() {
        if !with_sea("coast2_floor_blocks_leave_the_throat_clear") { return; }
        let mut count = 0;
        for seed in [7, 18, 3] {
            let (_, sea) = seas(seed | GAME, 5).into_iter().next().unwrap();
            for cave in &sea.caves {
                for pair in cave.pts.windows(2) {
                    let (a, b) = (&pair[0], &pair[1]);
                    let make = || {
                        let mut prims = Vec::new();
                        joint_cave(&mut prims, a, b, LIME, cave.key, &mut Rng::new(&[seed, cave.key]));
                        prims
                    };
                    let v = make();
                    assert_eq!(bytemuck::cast_slice::<Prim, u8>(&v), bytemuck::cast_slice::<Prim, u8>(&make()));
                    let right = flat(b.p - a.p).normalize_or(Vec3::Z).cross(Vec3::Y);
                    for rock in v.iter().filter(|p| p.op == Op::Add as u32) {
                        let clearance = (rock.pos - (a.p + b.p) * 0.5).dot(right).abs() - rock.size.x;
                        assert!(clearance > 0.9, "floor block in the passage at {:?}", rock.pos);
                        assert!(rock.lo.y < sea.y - MIDST);
                        count += 1;
                    }
                }
            }
        }
        assert!(count > 0);
    }
    #[test]
    fn sea_spectrum_stays_in_its_envelope() {
        let mut pl = Plan::default();
        pl.sea(sea_water(0.0), Vec3::ZERO, |_| 80.0);
        pl.waves = Some(Arc::new(crate::waves::Chart::new(Vec2::ZERO,40.,7,|p| (if p.x>20. {1.} else {7.},1.))));
        assert!(pl.in_swell(vec3(0.,1.9,0.)));
        assert!(!pl.in_swell(vec3(0.,crate::waves::HIGH+0.1,0.)));
        // A river may lie between the open sea and a cave sheet in the
        // plan. Its place in the list cannot hide a dangerous checkpoint.
        let mut cave=sea_water(0.);
        cave.lo=vec3(25.,-1.,-2.);
        cave.hi=vec3(29.,crate::waves::HIGH,2.);
        pl.waters.push(Water { flow:0.1, ..cave });
        pl.waters.push(cave);
        let saved=pl.waters[0].hi.x;
        pl.waters[0].hi.x=20.;
        assert!(pl.in_swell(vec3(26.,0.25,0.)));
        pl.waters[0].hi.x=saved;
        for (start,min,max) in [(0.,1.0,1.5),(1540.,3.,4.),(3100.,0.,0.15)] {
            let mut heights = vec![];
            let mut crossings = vec![];
            let (mut low,mut high,mut last) = (0f32,0f32,0f32);
            for i in 0..3200 {
                let t = start+i as f32*0.05;
                let p = vec3(0.3,0.,-1.8);
                let h = pl.swell(p,t).unwrap();
                let sea = pl.stand(p.x,p.z,t,None).next().unwrap();
                assert_eq!(sea.top,h);
                assert!(h.abs()<=pl.crest(&sea,p.x,p.z));
                assert!(pl.swell(vec3(26.,0.,0.),t).unwrap().abs()<=0.38);
                if last<0. && h>=0. {
                    if !crossings.is_empty() {heights.push(high-low);}
                    crossings.push(t);
                    low=0.; high=0.;
                }
                low=low.min(h); high=high.max(h); last=h;
            }
            let mean = heights.iter().sum::<f32>()/heights.len() as f32;
            let period = (crossings.last().unwrap()-crossings[0])/heights.len() as f32;
            println!("at {start} s: {mean:.3} m, {period:.3} s");
            assert!((min..max).contains(&mean) && (7.0..10.0).contains(&period));
        }
    }
    /// the seas next to where one starts, the nearest first
    /// out on the water nothing stands but the stacks: no needles left over between the shafts that open the sky
    #[test] fn no_needles_in_the_open_sea() {
        let (mut n, mut many, mut worst) = (0, 0, vec![]);
        for seed in [7u32, 18, 3, 593250511] { for (_, q) in seas(seed | GAME, 6).into_iter().take(6) {
            let v = q.discs(); many = many.max(v.len()); n += 1; let co = q.coast(); let m = (q.r * 1.6 / 0.5) as i32;
            for z in -m..=m { for x in -m..=m { let p = q.c + vec3(x as f32, 0.0, z as f32) * 0.5; if q.off(p) > -4.0 { continue; } let f = co.iter().map(|c| flat(c.0 - p).length()).fold(f32::MAX, f32::min); if f < 5.6 { continue; } if !v.iter().any(|(c, r)| flat(p - *c).length() < *r - 0.3) { worst.push((seed, p, f)); } } }
        } }
        println!("{n} seas, at most {many} shafts, {} places of needles {:.1?}", worst.len(), &worst[..worst.len().min(4)]); assert!(worst.is_empty());
    }
    fn seas(seed: u32, r: i32) -> Vec<(Country, Arc<Sea>)> { let mut v = vec![]; for x in -r..=r { for z in -r..=r { let c = country(seed, x, z); if c.kind == Prov::Sea { let l = Lands::near(seed, c.c, 200.0); let q = l.seas.iter().find(|q| q.key == c.key).unwrap().clone(); v.push((c, q)); } } } v.sort_by(|a, b| a.0.c.length().total_cmp(&b.0.c.length())); v }
    /// for the eye: where the seas are, and good places to look from (SEED=7)
    #[test] fn where_() { if !with_sea("where_") { return; } let s = std::env::var("SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7u32) | GAME; for (c, q) in seas(s, 5).into_iter().take(3) { println!("SEA at {:.1},{:.1},{:.1}: half width {:.0}, layout {:?}, {} cylinders, {} stacks, beaches {:?}", q.c.x, q.y, q.c.z, q.r, c.lay.ground, q.discs().len(), q.stacks.len(), { let co = q.coast(); let st = q.stretches(&co); q.beaches.iter().map(|b| { let (a, b) = st[*b as usize]; co[(a + b) / 2] }).map(|(p, n)| format!("{:.1},{:.1} out {:.2},{:.2}", p.x, p.z, n.x, n.z)).collect::<Vec<_>>() }); for (p, w, h) in &q.stacks { println!("  stack {:.1},{:.1} w {w:.1} h {h:.1}", p.x, p.z); } for k in &q.caves { let (a, b) = (k.pts[2], k.pts.last().unwrap()); let d = flat(b.p - a.p).normalize_or(Vec3::X); println!("  cave at {:.1},{:.1},{:.1} w {:.1} h {:.1}, {} points, inland {:.2},{:.2}, yaw in {:.2}{}, ends {:.1},{:.1},{:.1}", a.p.x, a.p.y, a.p.z, k.pts[2].w, k.pts[2].h, k.pts.len(), d.x, d.z, (-d.x).atan2(-d.z), if k.on { " ON" } else { "" }, b.p.x, b.p.y, b.p.z); } } }
    /// all rock of an area, as it stands in the end
    fn rocks(s: u32, lo: Vec3, hi: Vec3) -> Field { rock_at(s, lo, hi) }
    /// who swims out meets cliffs all round, and no cliff lies back so far that one could go up it: there is a roof over the water, or a wall that stands upright for as high as nobody climbs
    #[test] fn cliffs_all_round() { if !with_sea("cliffs_all_round") { return; } for seed in [7u32, 18, 3] { let s = seed | GAME; let (_, q) = seas(s, 5).into_iter().next().unwrap(); let bad: Mutex<Vec<String>> = Default::default(); let mouths: Mutex<i32> = Default::default(); const N: usize = 180;
        many(N, &|k| { let a = k as f32 / N as f32 * std::f32::consts::TAU; let d = vec3(a.cos(), 0.0, a.sin()); let r = q.shore(d); let o = vec3(q.c.x, q.y, q.c.z) + d * (r - 14.0).max(6.0); let e = vec3(q.c.x, q.y, q.c.z) + d * (r + 24.0); let fl = rocks(s, o.min(e) - vec3(3.0, 4.0, 3.0), o.max(e) + vec3(3.0, 32.0, 3.0)); let at = |y: f32| -> Option<f32> { let o = o + Vec3::Y * y; if fl.d(o) < 0.0 { return Some(-1.0); } fl.cast(o, d, 37.0).map(|p| flat(p - o).length()) };
            let v: Vec<Option<f32>> = (0..=14).map(|i| at(1.0 + i as f32 * 2.0)).collect(); if v[9..].iter().any(|x| x.is_none()) { bad.lock().unwrap().push(format!("open rock at {k}: {v:.1?}")); return; } if v[..3].iter().any(|x| x.is_none()) { *mouths.lock().unwrap() += 1; }
            /* steepest stretch of 12 m: how far the wall goes back over it */ let up = (9 * v[5..9].iter().any(|x| x.is_none()) as usize..9).filter_map(|i| Some(v[i + 6]? - v[i]?)).fold(f32::MAX, f32::min); /* over the mouth of a tall cave the roof is what nobody climbs */ if up > 2.4 && up < 1e6 { bad.lock().unwrap().push(format!("a slope of {up:.1} m on 12 at {k}: {v:.1?}")); } });
        let bad = bad.into_inner().unwrap(); println!("seed {seed}: {} mouths of caves in {N} directions, {} bad", mouths.into_inner().unwrap(), bad.len()); assert!(bad.is_empty(), "{bad:#?}"); } }
    /// out on the water there is no rock but the stacks and what stands round them, and the water is deep enough everywhere away from the shore
    #[test] fn water_is_open() { if !with_sea("water_is_open") { return; } for seed in [7u32, 18, 3] { let s = seed | GAME; let (_, q) = seas(s, 5).into_iter().next().unwrap(); let bad: Mutex<Vec<Vec3>> = Default::default(); let n = 13i32; many((n * n) as usize, &|k| { let (x, z) = (k as i32 % n - n / 2, k as i32 / n - n / 2); let c = vec3(q.c.x, q.y, q.c.z) + vec3(x as f32, 0.0, z as f32) * 28.0; if q.off(c) > 14.0 { return; } let fl = rocks(s, c - vec3(14.0, 9.0, 14.0), c + vec3(14.0, 26.0, 14.0)); for i in 0..14 { for j in 0..14 { let p = c + vec3(i as f32 * 2.0 - 13.0, 0.0, j as f32 * 2.0 - 13.0); if q.off(p) > -13.0 || q.stacks.iter().any(|t| flat(p - t.0).length() < t.1 * 1.6 + 1.5) { continue; } for y in [-1.5, 0.5, 4.0, 11.0, 23.0] { if fl.d(p + Vec3::Y * y) < 0.05 { let who = fl.who(p + Vec3::Y * y, &|_| false); println!("rock in the water at {:.1} off {:.1}: {:?}", p + Vec3::Y * y, q.off(p), who.1.map(|p| (stuff(p.mat), p.layer, p.kind, p.pos, p.size))); bad.lock().unwrap().push(p + Vec3::Y * y); } } } } }); let bad = bad.into_inner().unwrap(); println!("seed {seed}: {} places where rock stands in open water", bad.len()); assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(12)]); } }
    /// the sea and the water in its caves are one: along every cave that lies under its height there is water of that height, without a gap at the mouth
    #[test] fn one_water() { if !with_sea("one_water") { return; } for seed in [7u32] { let s = seed | GAME; let (_, q) = seas(s, 5).into_iter().next().unwrap(); let (n, dry): (Mutex<i32>, Mutex<Vec<String>>) = Default::default(); many(q.caves.len(), &|c| { let v = &q.caves[c].pts; for p in v.iter().step_by(2).filter(|p| p.p.y < q.y - 0.25) { *n.lock().unwrap() += 1; let mut pl = Plan::default(); let a = Aabb::around(p.p, vec3(3.0, 6.0, 3.0)); pools_in(s, &a, &mut pl); open_seas(s, &a, &mut pl); let fl = rocks(s, p.p - vec3(1.0, 1.0, 1.0), vec3(p.p.x + 1.0, q.y + 0.5, p.p.z + 1.0)); let Some(at) = (1..9).map(|k| p.p + Vec3::Y * (0.05 + (q.y - 0.1 - p.p.y) * k as f32 / 8.0)).find(|a| fl.d(*a) > 0.15) else { continue }; let l = pl.wet_at(at, 0.6).map(|w| w.1); if /* a stream that comes down into its head may stand higher */ l.is_none_or(|l| l < q.y - 0.01) { dry.lock().unwrap().push(format!("{:.1} off {:.1}: {l:?}, air at {:.1}", p.p, q.off(p.p), at.y)); } } }); let dry = dry.into_inner().unwrap(); println!("seed {seed}: {} points of sea caves under the sea, {} without it", n.into_inner().unwrap(), dry.len()); assert!(dry.is_empty(), "{dry:#?}"); } }
    /// the sheet of the open sea goes a few metres into the cliffs: it reaches the rock everywhere, and no dry room lies in there under it
    #[test] fn sea_reaches_the_rock() { if !with_sea("sea_reaches_the_rock") { return; } for seed in [7u32, 18] { let s = seed | GAME; for (_, q) in seas(s, 5).into_iter().take(2) { let co = q.coast(); let (short, dry): (Mutex<Vec<String>>, Mutex<Vec<String>>) = Default::default(); many(co.len() / 2, &|k| { let (p, n) = co[k * 2]; let fl = rocks(s, p + n * 6.0 - vec3(11.0, 3.0, 11.0), p + n * 6.0 + vec3(11.0, 2.0, 11.0)); let cave = |w: Vec3| q.caves.iter().any(|c| c.pts.iter().any(|s| flat(s.p - w).length() < s.w * 1.35 + 2.6)); let mut open = true; for i in -4..=36 { let w = p + n * i as f32 * 0.4 - Vec3::Y * 0.35; let air = fl.d(w) > 0.05; if !air { open = false; continue; } let off = q.off(w); if cave(w) { continue; } if open && off > crate::plan::RIM { short.lock().unwrap().push(format!("{:.1} off {off:.1}", w)); break; } if !open && off > 0.0 && off < crate::plan::RIM && q.caves.iter().all(|c| flat(c.pts[2].p - w).length() > 14.0) && fl.cast(w, -n, 7.0).is_some_and(|h| h.distance(w) > 0.8) { dry.lock().unwrap().push(format!("{:.1} off {off:.1}", w)); break; } } }); let (short, dry) = (short.into_inner().unwrap(), dry.into_inner().unwrap()); println!("seed {seed}: {} directions, the sheet ends in the air at {}: {short:?}\n  hollows behind the first rock: {dry:?}", co.len() / 2, short.len()); assert!(short.len() < 3); } } }
    /// what the switch changes: nothing in a region that no sea reaches
    #[test] fn others_stay_as_they_were() { let word = |s: u32| -> Vec<String> { let v: Vec<(i32, i32)> = (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z))).collect(); let o: Mutex<Vec<String>> = Default::default(); many(v.len(), &|k| { let (i, j) = v[k]; let h = |v: &Vec<u32>| hash(v); let f: Vec<u32> = net_feats(s, i, j).iter().flat_map(|f| f.body.prims.iter().flat_map(|p| [p.pos.x.to_bits(), p.pos.y.to_bits(), p.size.x.to_bits(), p.mat])).collect(); o.lock().unwrap().push(format!("REGION {i} {j} {:08x} {}", h(&f), f.len())); }); let mut o = o.into_inner().unwrap(); o.sort(); o };
        if std::env::var("WORDS").is_ok() { for l in word(7 | GAME) { println!("{l}"); } let l: Vec<String> = seas(7 | GAME, 5).iter().map(|q| format!("{:.0},{:.0}", q.0.c.x, q.0.c.z)).collect(); println!("SEAS {}", l.join(" ")); return; }
        let ask = |on: &str| -> Vec<String> { let o = std::process::Command::new(std::env::current_exe().unwrap()).args(["scenes::caverns::basin_tests::others_stay_as_they_were", "--exact", "--nocapture"]).env("SEA", on).env("WORDS", "1").output().unwrap(); String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.starts_with("REGION") || l.starts_with("SEAS")).map(|l| l.to_string()).collect() }; let (a, b) = (ask("0"), ask("1")); let seas: Vec<Vec3> = b.iter().find(|l| l.starts_with("SEAS")).unwrap()[4..].split_whitespace().map(|q| { let v: Vec<f32> = q.split(',').map(|x| x.parse().unwrap()).collect(); vec3(v[0], 0.0, v[1]) }).collect(); let (mut same, mut other) = (0, vec![]); for l in a.iter().filter(|l| l.starts_with("REGION")) { let w: Vec<&str> = l.split(' ').collect(); let c = vec3(w[1].parse::<f32>().unwrap() + 0.5, 0.0, w[2].parse::<f32>().unwrap() + 0.5) * REG; if b.contains(l) { same += 1; } else { other.push(seas.iter().map(|q| { let d = (*q - c).abs(); d.x.max(d.z) - REG * 0.5 }).fold(1e9, f32::min)); } } let far = other.iter().copied().fold(0.0, f32::max); println!("{same} regions are the same with the sea, {} are not; the farthest of these begins {far:.0} m from the middle of a sea", other.len()); assert!(!other.is_empty() && same > other.len() && far < 2.0 * CG); }
    /// every cave opens out on to the water: from its first metres one sees the open sea
    #[test] fn mouths_open() { if !with_sea("mouths_open") { return; } for seed in [7u32, 18, 3] { let s = seed | GAME; let (_, q) = seas(s, 5).into_iter().next().unwrap(); let shut: Mutex<Vec<String>> = Default::default(); many(q.caves.len(), &|c| { let v = &q.caves[c].pts; let a = v[3.min(v.len() - 1)].p; let d = flat(v[0].p - a).normalize_or(Vec3::X); let e = a + d * 16.0; let fl = rocks(s, a.min(e) - vec3(3.0, 4.0, 3.0), a.max(e) + vec3(3.0, 12.0, 3.0)); let o = vec3(a.x, q.y + 0.5, a.z); let hit = if fl.d(o) < 0.0 { Some(0.0) } else { fl.cast(o, d, 15.0).map(|p| p.distance(o)) }; if let Some(h) = hit { let who = fl.who(o + d * (h + 0.05), &|_| false); shut.lock().unwrap().push(format!("cave at {:.1} w {:.1}: rock after {h:.1} m, off {:.1}: {:?}", a, v[2].w, q.off(o + d * h), who.1.map(|p| (stuff(p.mat), p.layer, p.kind, p.size)))); } }); let shut = shut.into_inner().unwrap(); println!("seed {seed}: {} of {} caves are shut\n{}", shut.len(), q.caves.len(), shut.join("\n")); assert!(shut.len() * 6 < q.caves.len()); } }
    /// no rock hangs in the air: whatever stands over the water at the coast is one with the walls or stands on the bed
    #[test] fn nothing_floats() { if !with_sea("nothing_floats") { return; } for seed in [7u32, 18] { let s = seed | GAME; let (_, q) = seas(s, 5).into_iter().next().unwrap(); let co = q.coast(); let bad: Mutex<Vec<String>> = Default::default(); const N: i32 = 16; const ST: f32 = 0.45; /* on a coarser grid a neck of rock is overlooked */ let (nx, ny) = (88i32, 80i32); many(N as usize, &|k| { let (p, n) = co[k * co.len() / N as usize]; let lo = vec3(p.x, q.y - 5.0, p.z) - n * 12.0 - vec3(nx as f32, 0.0, nx as f32) * ST * 0.5; let hi = lo + vec3(nx as f32, ny as f32, nx as f32) * ST; let fl = rocks(s, lo, hi); let at = |i: i32| vec3((i % nx) as f32 + 0.5, (i / nx / nx) as f32 + 0.5, (i / nx % nx) as f32 + 0.5) * ST + lo; let all = nx * nx * ny; let mut d: Vec<bool> = (0..all).map(|i| fl.d(at(i)) < -0.12).collect(); let full = d.clone(); let mut go: Vec<i32> = (0..all).filter(|i| { let (x, z, y) = (i % nx, i / nx % nx, i / nx / nx); (x == 0 || z == 0 || y == 0 || x == nx - 1 || z == nx - 1 || y == ny - 1) && d[*i as usize] }).collect(); while let Some(i) = go.pop() { if !std::mem::replace(&mut d[i as usize], false) { continue; } let (x, z, y) = (i % nx, i / nx % nx, i / nx / nx); for (ok, j) in [(x > 0, i - 1), (x + 1 < nx, i + 1), (z > 0, i - nx), (z + 1 < nx, i + nx), (y > 0, i - nx * nx), (y + 1 < ny, i + nx * nx)] { if ok && d[j as usize] { go.push(j); } } }
            let left: Vec<i32> = (0..all).filter(|i| d[*i as usize]).collect(); /* less than half a cubic metre may still hang by a rib thinner than the grid */ /* and a larger piece may have a neck that lies between the points of the grid: from there the rock is followed in steps of 15 cm, whether it leads to what is held */ let held = |p: Vec3| { let c = ((p - lo) / ST).floor().as_ivec3(); let j = c.x + nx * (c.z + nx * c.y); c.cmpge(IVec3::ZERO).all() && c.x < nx && c.z < nx && c.y < ny && full[j as usize] && !d[j as usize] && fl.d(at(j)) < -0.12 && at(j).distance(p) < 0.15 }; let joined = |i: i32| { let o = at(i); let mut seen = std::collections::HashSet::from([IVec3::ZERO]); let mut go = vec![IVec3::ZERO]; while let Some(c) = go.pop() { if held(o + c.as_vec3() * 0.15) { return true; } for e in [IVec3::X, -IVec3::X, IVec3::Y, -IVec3::Y, IVec3::Z, -IVec3::Z] { let e = c + e; if e.abs().max_element() <= 20 && fl.d(o + e.as_vec3() * 0.15) < -0.03 && seen.insert(e) { go.push(e); } } } false }; let left: Vec<i32> = if left.len() > 4 { left.into_iter().filter(|i| !joined(*i)).collect() } else { left }; if left.len() > 4 { bad.lock().unwrap().push(format!("{} cells at {:.1}", left.len(), at(left[0]))); } }); let bad = bad.into_inner().unwrap(); println!("seed {seed}: rock without hold at {} of {N} places", bad.len()); assert!(bad.is_empty(), "{bad:#?}"); } }
    /// for the eye: what was dug away or put at a place (AT=x,y,z)
    #[test] fn dug_by() { let Ok(p) = std::env::var("AT") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let c = vec3(q[0], q[1], q[2]); let s = 7 | GAME; for f in feats(s, &Aabb::around(c, Vec3::splat(1.0))) { if let What::S(b) = &f.what { if !b.open { println!("a stretch at {:.1}, {:.1} to {:.1}, {} pieces dug away", b.at, f.lo, f.hi, hanging(s, &f, b).len()); } } for p in laid(s, &f).iter() { let d = crate::sdf::prim(p, c); if d < 0.3 { println!("{d:.2} {} {} op {} layer {} kind {} at {:.1} size {:.1}", f.key, match &f.what { What::S(b) => if b.open { "open sea" } else { "cliff" }, _ => "else" }, p.op, p.layer, p.kind, p.pos, p.size); } } } }
    /// for the eye: which waters are known at a place (AT=x,y,z)
    #[test] fn wets() { let Ok(p) = std::env::var("AT") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let p = vec3(q[0], q[1], q[2]); let mut pl = Plan::default(); let a = Aabb::around(p, vec3(3.0, 6.0, 3.0)); pools_in(7 | GAME, &a, &mut pl); open_seas(7 | GAME, &a, &mut pl); println!("{:?}", pl.wet_at(p, 0.6)); for w in &pl.waters { println!("level {:.2} flow {:.2} round {} box {:.1} {:.1} off {:.1}", w.level, w.flow, w.round(), w.lo, w.hi, if w.round() { w.off(&pl.marks, p.x, p.z) } else { 0.0 }); } }
    /// for the eye: how far it is to the rock along a line (LINE=x,y,z,x,y,z), every 20 cm
    #[test] fn along() { let Ok(p) = std::env::var("LINE") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let (a, b) = (vec3(q[0], q[1], q[2]), vec3(q[3], q[4], q[5])); let fl = rocks(7 | GAME, a.min(b) - 1.5, a.max(b) + 1.5); let n = (a.distance(b) / 0.2) as i32; for i in 0..=n { let w = a.lerp(b, i as f32 / n as f32); let (d, m) = fl.who(w, &|_| false); println!("{w:.1} {d:.2} {:?}", m.map(|p| (p.op, p.layer, p.kind, p.pos, p.size))); } }
    /// for the eye: how long a place takes to plan when nothing of it is known, at the sea and elsewhere (PACE=1; run it alone)
    #[test] fn pace() { if std::env::var("PACE").is_err() || !with_sea("pace") { return; } let s = 7 | GAME; let v = seas(s, 5); let q = &v[0].1; let shore = q.coast()[40].0; let mut long: Vec<&SeaCave> = q.caves.iter().filter(|c| c.pts.len() > 8).collect(); long.sort_by_key(|c| std::cmp::Reverse(c.pts.len())); let mut to: Vec<(&str, Vec3)> = vec![("ordinary", vec3(0.0, 0.0, 0.0)), ("ordinary", vec3(-900.0, 0.0, 300.0)), ("ordinary", vec3(700.0, 0.0, -900.0)), ("out on the water", q.c), ("at the cliffs", shore), ("at the cliffs of the next", v[1].1.coast()[200].0)]; to.extend(long.iter().take(3).map(|c| ("in a sea cave", c.pts[c.pts.len() / 2].p)));
        /* one arrives, and then walks on, five times 7 m: single steps say little, for now and then a large thing comes into reach */ for (n, p) in to { let mut took = vec![]; let mut most = 0; for k in 0..6 { let p = p + vec3(6.0, 0.0, 4.0) * k as f32; let t = std::time::Instant::now(); let a = Aabb::around(vec3(p.x, q.y.max(-4.0), p.z), vec3(74.0, 40.0, 74.0)); let pl = crate::trace::plan(&crate::scenes::caverns::Caves, s, &a); most = most.max(pl.prims.len()); took.push(t.elapsed().as_secs_f32()); eprintln!("STEP {n} {k}: {:.2} s", took[k]); } println!("{n} {:.0},{:.0}: {:.2} s, up to {most} solids; walking on {:.2?} s", p.x, p.z, took[0], &took[1..]); } }
}
