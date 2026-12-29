// The new map as a place one can walk in: from the lines and numbers of caverns_net.rs to solids. Part of caverns.rs.
// A way is dug point by point as the map says (width, height, fallen rock, water, what grew), never out of a list of pieces. All of the old cave's makers know a seed with GAME in it as "the new map".
const GAME: u32 = 1 << 30;
/// a stretch of one way, some 14 m: its points (floor, half width, height ...) and what grew at each
#[derive(Clone)] struct Piece { key: u32, /// the cave of the sea that it is part of
    cave: Option<u32>, stage: u32, prov: Prov, pts: Vec<Pt>, has: Vec<Grown>, why: Vec<[f32; NC]>, first: bool, last: bool, /// where water runs in a bed, and does not stand
    runs: Vec<bool> }
/// a room: the hall of the map, the way its beds strike, and the ways that come into it (direction, height over its floor)
#[derive(Clone)] struct Chamber { h: Hall, key: u32, yaw: f32, stone: usize, cover: f32, live: bool, ways: Vec<Vec3>, bed: u32, why: [f32; NC] }
impl Piece { fn at(&self, f: f32) -> (Pt, Vec3) { let n = self.pts.len() - 1; let x = f.clamp(0.0, 0.9999) * n as f32; let (i, u) = (x as usize, x.fract()); let (a, b) = (self.pts[i], self.pts[i + 1]); let mut q = if u < 0.5 { a } else { b }; q.p = a.p.lerp(b.p, u); let l = |x: f32, y: f32| x + (y - x) * u; q.w = l(a.w, b.w); q.h = l(a.h, b.h); q.pile = l(a.pile, b.pile); q.cover = l(a.cover, b.cover); (q, flat(b.p - a.p).normalize_or(Vec3::X)) }
    fn len(&self) -> f32 { self.pts.windows(2).map(|w| w[0].p.distance(w[1].p)).sum() } }
/// which rock the walls are of
fn walls(c: &Country) -> u32 { match c.kind { Prov::Ice if c.rock() == Prov::Ice => ICE, k => rockmat(k) } }
/// how large the pieces are that broke off the edges of a block
fn chips(h: Vec3) -> f32 { (0.15 * h.x.min(h.z)).min(0.42 * h.y).clamp(0.004, 0.24) }
include!("caverns_fracture.rs");

/// A broken lip still in place at a stream or skylight.
fn broken(u: u32, at: Vec3, q: Quat, half: Vec3, family: u32) -> Prim {
    let law = breaking(at, family, 0.0);
    let mut p = law.fragment(u, at, q, half.max_element());
    p.size = half;
    p.par.z = chips(half);
    p.fit()
}
/// what fell and lies as it came to rest: rubble, and on it blocks of two sizes, all out of one formula (shaders/prim.wgsl: pileH). At `at` the floor, `high` how far it rises, `half` its half width and length, `deep` how far it reaches under the floor
/// `mud`: how much was washed in since, over it and through it (`since`)
fn pile(v: &mut Vec<Prim>, at: Vec3, yaw: f32, half: (f32, f32), high: f32, deep: f32, tag: (f32, f32), g: f32, mud: f32, law: Fracture) {
    let (code, source) = law.tag();
    let g = if g < 0.22 { g } else { law.spacing.y.clamp(0.67 * g, 1.15 * g) };
    let p = Prim::ellipsoid(at - Vec3::Y * deep, yawq(yaw), vec3(half.0, deep + high, half.1)).mat(RUBBLE).layer(L_FILL).blend(0.35).tag(tag.0, tag.1).loose((high * 0.16).clamp(0.05, 0.24), deep); let mud = if mud < 0.06 { 0.0 } else { mud.min(0.99) }; let p = { let mut q = p; q.round = mud; q.seed(g.to_bits()).fit() }; v.push(p);
    let id = at.x.to_bits() ^ at.z.to_bits().rotate_left(13); for (k, g) in [g, g * 0.42].into_iter().enumerate() { if g < 0.22 { break; } /* in the layer of the rubble: what is dug through the one is dug through the other, and nothing is left hanging */ v.push(p.mat(BLOCK).tag(code, source).blocks(g, id.wrapping_mul(2654435761).wrapping_add(k as u32 * 977))); if k > 0 { v.last_mut().unwrap().round += 1.0; } } }
/// What became of a pile since it fell: 0 bare blocks, 1 a mound of mud. Nobody chose it: how long ago it came down, how often floods stood there, how much mud they brought (causes of the place, caverns_grow.rs) and how damp it is, which lets dust and clay from the roof stick. Most are neither the one nor the other
fn since(why: Option<&[f32; NC]>, at: Vec3) -> f32 { let u = hash3_(at); let (f, c, q) = why.map_or((0.3, 0.4, -2.0), |w| (w[cause(b'f')].clamp(0.0, 1.0), w[cause(b'c')].clamp(0.0, 1.0), w[cause(b'q')])); let damp = ((q + 3.0) / 3.0).clamp(0.0, 1.0); let long = u.x.powf(0.62); (long * (0.40 + 0.46 * f.max(c) + 0.22 * f.min(c) + 0.14 * damp) + 0.10 * (u.y - 0.5)).clamp(0.0, 1.0) }
fn hash3_(p: Vec3) -> Vec3 { let h = |k: u32| (hash(&[p.x.to_bits(), p.z.to_bits(), k]) >> 8) as f32 / 16777216.0; vec3(h(0x5d1), h(0x5d2), h(0x5d3)) }
/// the floors on which floods left stones: `strewn` in prim.wgsl lays them on the finished ground, where the card asks for it (on the processor they are not known: no more than the relief of the rock are they in the way of a foot). `flow`: how strong the water ran, 0 to 1; `bed`: in the bed of a stream. Beside a laid path the ground was cleared
fn floods(p: &mut Prim, flow: f32, bed: bool) { if p.par.w != 0.0 || p.par.z < 0.0 || !matches!(p.mat, MUD | COBBLE | SAND) { return; } if bed || { let e = (p.hi - p.lo) * 0.4; let c = (p.lo + p.hi) * 0.5; [(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].iter().any(|(x, z)| { let q = c + vec3(x * e.x, 0.0, z * e.z); let y = q.y - table(q); let n = gn(vec3(q.x / 52.0, y / 45.0, q.z / 52.0) + 3.7); let u = ((8.0 - y) / 2.0).clamp(0.0, 1.0); let ts = 0.10 - 0.27 * u * u * (3.0 - 2.0 * u); (0.10 - n).min(n - ts) > -0.12 }) } { p.par.w = -10.0 - flow.clamp(0.0, 0.99) - if bed { 2.0 } else { 0.0 }; } }
/// a stream does not saw through a pile, it runs round its foot: where a pile of this size may lie instead
fn dodge(c: Vec3, r: f32, hall: &Hall, wet: &[(Vec3, Vec3, f32)]) -> Vec3 { let mut p = c; for _ in 0..6 { let mut push = Vec3::ZERO; for (a, b, w) in wet { let d = flat(*b - *a); let u = (flat(p - *a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); let v = flat(p - *a) - d * u; let need = r * 0.86 + w - v.length(); if need > 0.0 { let e = if v.length() > 0.05 { v.normalize() } else { d.normalize_or(Vec3::X).cross(Vec3::Y) }; if need > push.length() { push = e * need; } } } if push == Vec3::ZERO { break; } p += push; let o = flat(p - hall.p); let far = hall.r * 1.05; if o.length() > far { p = hall.p + o.normalize() * far + Vec3::Y * (p.y - hall.p.y); } } p }
/// where a roof or a wall broke away: not one square hole but bed after bed, each a little narrower and shifted, each with an outline of its own along the joints and ragged edges
fn scar(v: &mut Vec<Prim>, at: Vec3, e: Vec3, beds: i32, mat: u32) {
    if mat == ICE { return; }
    let mut r = Rng::new(&[at.x.to_bits(), at.y.to_bits(), at.z.to_bits(), 0x5ca]);
    let q = yawq(facing(J1));
    let mut c = at;
    let mut size = e * 1.15;
    for i in 0..beds {
        if i > 0 && r.chance(0.3) { break; }
        let law = breaking(c, mat, 0.0);
        let b = strata::bed(law.source);
        // Cut to the next bedding plane. Keep successive cuts connected.
        let centre = c + Vec3::Y * (0.5 * (b.lo + b.hi) - law.source);
        // A dipping fault may cross the interval between the roof point
        // and the middle of the bed. Never step into the other fault block.
        if strata::strata(centre).lo == b.lo { c = centre; }
        let law = breaking(c, mat, 0.0);
        size.y = law.bed * 0.5;
        let top = c.y + size.y;
        let (code, source) = law.tag();
        let mut p = Prim::block(c, q, size, 1 + r.u() % 2, r.u(), 0.004)
            .mat(mat).carve().blend(0.025).tag(code, source);
        p.par.z = chips(size);
        v.push(p.fit());
        let next = size * vec3(r.range(0.45, 0.85), 1.0, r.range(0.45, 0.85));
        c += q * ((size - next) * vec3(r.range(-0.8, 0.8), 0.0, r.range(-0.8, 0.8)));
        c.y = top + 0.10;
        size = next;
    }
}
/// Rock is a property of a column of country, independent of the cuts through it.
/// Sample on a fixed world grid. The low byte selects the family (the individual
/// limestone beds still come from strata), the next measures distance from a
/// contact, the high half is the glacier bed in signed millimetres.
fn column_rock(lands: &Lands, p: Vec3) -> u32 {
    let spot = lands.at(p);
    let edge = (spot.d * 16.0).round().min(255.0) as u32;
    let y = (bed_node(p) * 1000.0).round() as i32;
    walls(&spot.a) | (edge << 8) | ((y as u32) << 16)
}

/// The planed surface follows the valley, with broad swells and low bosses.
/// Its height is independent of the water, storey, width and direction of a way.
fn bed_node(p: Vec3) -> f32 {
    table(p) + 0.48 + 0.62 * wide(p, 29.0, 0x1ce) + 0.13 * wide(p, 5.5, 0x1cf)
}

/// Include one extra grid interval so both sides of a seam interpolate alike.
/// Keep the origin with the data so cropped plans and saved jobs read it alike.
fn geology(seed: u32, a: &Aabb) -> Vec<u32> {
    let lo = (a.lo * 0.5).floor().as_ivec3() - 1;
    let hi = (a.hi * 0.5).ceil().as_ivec3() + 1;
    let size = hi - lo + 1;
    let lands = Lands::near(seed, (a.lo + a.hi) * 0.5, size.x.max(size.z) as f32 + CG);
    let mut map = Vec::with_capacity(5 + (size.x * size.z) as usize);
    map.extend([lo.x as u32, lo.z as u32, size.x as u32, size.z as u32, seed]);
    for z in lo.z..=hi.z {
        for x in lo.x..=hi.x {
            map.push(column_rock(&lands, vec3(x as f32 * 2.0, 0.0, z as f32 * 2.0)));
        }
    }
    map
}

/// Interpolate the same four heights that the card reads from the plan.
fn glacier_bed(p: Vec3) -> f32 {
    let a = (p * 0.5).floor() * 2.0;
    let t = (p - a) * 0.5;
    let y = |q| (bed_node(q) * 1000.0).round() * 0.001;
    let row = |q| y(q) * (1.0 - t.x) + y(q + 2.0 * Vec3::X) * t.x;
    row(a) * (1.0 - t.z) + row(a + 2.0 * Vec3::Z) * t.z
}

/// A ribbon on the ground can carry till. The actual amount is decided
/// where its surface is exposed, with the slope and height there.
fn on_bed(p: Vec3) -> bool { p.y <= glacier_bed(p) + 0.35 }

/// Melt a recess along one bank of a low passage, where warm water can
/// reach the ice. The lens closes into the wall at both ends.
fn undercut(v: &mut Vec<Prim>, p: Vec3, across: Vec3, w: f32, len: f32) {
    let reach = wide(p, 6.0, 0x1d0);
    if reach.abs() < 0.22 || w < 0.55 { return; }
    let q = p + across * (w - 0.12) * reach.signum();
    let bed = glacier_bed(q);
    if (bed - p.y).abs() > 0.38 { return; }
    let h = (0.15 + 0.50 * (reach.abs() - 0.22)).min(0.38);
    // A bank of till in the lee of the lip. Leave the thread of the stream open.
    if w > 1.15 && p.y < bed + 0.12 {
        let side = across * reach.signum();
        let mid = p + side * (w * 0.76);
        let top = (bed - p.y + 0.09).clamp(0.12, 0.33);
        v.push(Prim::ellipsoid(mid - 0.24 * Vec3::Y, yawq(facing(across)),
            vec3((len * 0.56).clamp(0.63, 2.1), 0.24 + top, (w * 0.37).min(0.95)))
            .mat(COBBLE).tag(2.0, -12.12).layer(L_FILL).blend(0.12));
    }
    let at = vec3(q.x, bed + h * 0.55, q.z);
    v.push(Prim::ellipsoid(at, yawq(facing(across)), vec3((len * 0.62).clamp(0.65, 2.7), h, 0.48 + h))
        .mat(ICE).carve().layer(L_DUG).blend(0.12));
}
/// the mark of that ground: grey, sharp stones (`till` in shaders/caverns.src.wgsl)
fn till(p: &mut Prim) { *p = p.tag(2.0, 0.0); }
fn floor_of(c: &Country, p: Vec3) -> u32 { match c.kind { Prov::Lava => LAVA, Prov::Ice if c.rock() == Prov::Ice => if on_bed(p) { COBBLE } else { ICE }, Prov::Hypogene => if gn(vec3(p.x / 40.0, 3.3, p.z / 40.0)) > 0.0 { SAND } else { MUD }, _ => ground(p, 0) } }
/// the points at which the section or the line really changes; between two of them the way is dug in one piece. What lies on a wide way is as wide as the way: with a point at every metre twenty floors and banks lay in one another, and every look at the rock asked them all
fn knots(v: &[Pt]) -> Vec<usize> { let n = v.len(); let mut o = vec![0]; let mut a = 0; while a + 1 < n { let mut b = a + 1; let far = v[a].w * 0.8; while b + 1 < n && (b - a < 4 || v[a].p.distance(v[b + 1].p) < far) { let c = b + 1; let l = c - a; let ok = (a + 1..c).all(|k| { let f = (k - a) as f32 / l as f32; let q = v[a].p.lerp(v[c].p, f); let near = |x: f32, y: f32, z: f32| { let m = x + (y - x) * f; (m - z).abs() < 0.14 * z + 0.06 }; q.distance(v[k].p) < 0.18 + if v[k].w > 3.0 { 0.10 * v[k].w - 0.15 } else { 0.05 * v[k].w } && (q.y - v[k].p.y).abs() < 0.18 + 0.05 * v[k].w.min(3.0) && near(v[a].w, v[c].w, v[k].w) && near(v[a].h, v[c].h, v[k].h) && near(v[a].pile, v[c].pile, v[k].pile) }) && (v[c].w / v[a].w).max(v[a].w / v[c].w) < 1.25 && (v[c].h / v[a].h).max(v[a].h / v[c].h) < 1.25; if !ok { break; } b = c; } o.push(b); a = b; } o }
fn steep(a: Vec3, b: Vec3) -> f32 { (b.y - a.y) / flat(b - a).length().max(0.05) }
/// hollow out one stretch
fn dig(v: &mut Vec<Prim>, a: &Pt, b: &Pt, mat: u32, r: &mut Rng) {
    let d = b.p - a.p; let s = steep(a.p, b.p); let (w, h) = ((a.w + b.w) * 0.5, (a.h + b.h) * 0.5);
    if s.abs() > 1.1 { let k = w.clamp(0.8, 2.6); let up = Vec3::Y * (k * 0.9); v.push(Prim::rod(a.p + up, b.p + up, k, k * r.range(0.9, 1.15)).mat(if mat == LIME { SHAFT } else { mat }).carve().blend(0.3)); return; }
    let e = (0.3 * h).min(0.8); let hh = (h + e) * 0.5; let rot = yawq(facing(flat(d))) * Quat::from_rotation_x(-s.atan()); let broken = a.pile.max(b.pile) > 0.15; let round = w.min(hh) * if broken { 0.45 } else { 0.92 };
    v.push(Prim::cuboid((a.p + b.p) * 0.5 + Vec3::Y * ((h - e) * 0.5), rot, vec3(w, hh, d.length() * 0.5 + round * 0.8 + if broken { 0.3 } else { 0.0 }), round).mat(mat).carve().blend(if w < 0.8 { 0.14 } else { 0.32 }));
}
/// Hollow out one stretch of a cave of the sea. The waves gnaw at the height of the water, so it is widest there; over that a joint has opened: two faces that lean together, neither as high nor as wide as the other, wide apart at the foot and higher up only a slit. Where there is little room over the water it is a low arch instead. All stretches of one cave lean to the same side, for it is one joint
fn joint_cave(v: &mut Vec<Prim>, a: &Pt, b: &Pt, mat: u32, key: u32, r: &mut Rng) {
    let d = b.p - a.p; let l = d.length(); let (w, h, lake) = ((a.w + b.w) * 0.5, (a.h + b.h) * 0.5, (a.lake + b.lake) * 0.5); let up = h - lake; if w < 0.8 && up < 2.0 || steep(a.p, b.p).abs() > 1.1 { dig(v, a, b, mat, r); return; }
    let m = (a.p + b.p) * 0.5; let turn = yawq(facing(flat(d))); let notch = (lake + 0.5 + 0.16 * w).min(h * 0.8); let e = 0.3f32; let hh = (notch + e) * 0.5; let round = w.min(hh) * 0.6; let half = l * 0.5 + (0.3 * w).clamp(0.3, 1.6); let slope = Quat::from_rotation_x(-steep(a.p, b.p).atan());
    v.push(Prim::cuboid(m + Vec3::Y * (notch - e) * 0.5, turn * slope, vec3(w, hh, half + round * 0.3), round).mat(mat).carve().blend(0.32));
    let roof = turn * Quat::from_rotation_x(-((b.p.y + b.h - a.p.y - a.h) / flat(d).length().max(0.05)).atan().clamp(-0.6, 0.6)); let foot = notch - (0.25 * w).min(notch * 0.4);
    // A drowned joint opens below a resistant bed. Where its roof has
    // broken away, a narrower fracture continues above one shoulder.
    // Keep the run of the passage clear below the spring of the roof.
    if lake > 0.25 && w > 1.05 && up > 0.86 {
        let side = if hash(&[key, 0x3f6]) & 1 == 0 { -1.0 } else { 1.0 };
        let dir = flat(d).normalize_or(Vec3::Z);
        let lip = CoastRock::parting(m + Vec3::Y * h);
        let cap = (lip.y - m.y).clamp(h - 0.2 * up, h + 0.24);
        let bed = CoastRock::bed(lip, dir);
        let mut wear = Rng::new(&[key, a.p.x.to_bits(), a.p.z.to_bits(), 0x3f7]);
        let low = up < 1.9 * w;
        let seat = if low { (foot + 0.70 * (cap - foot)).max(lake + 0.75) }
                   else { foot + 0.39 * (cap - foot) };
        let shoulder = m + Vec3::Y * seat;
        let half_h = (seat - foot).max(0.24) * 0.5 + 0.12;
        let wide = w * wear.range(0.76, 0.94);
        v.push(Prim::cuboid(shoulder - bed * Vec3::Y * half_h, bed,
            vec3(wide, half_h, half), 0.14).mat(mat).carve().blend(0.16));
        let high = (cap - seat).max(0.25);
        let slit = if low { w * wear.range(0.19, 0.49) } else { 0.32 * w };
        let axis = roof * Quat::from_rotation_z(-side * (0.21 * w / up).min(0.21));
        let at = shoulder + turn * Vec3::X * (side * w * 0.17);
        let size = vec3(slit, high * 0.5 + 0.18, half);
        v.push(Prim::cuboid(at + axis * Vec3::Y * (high * 0.5 - 0.12), axis,
            size, 0.11).mat(mat).carve().blend(0.12));
        // Rock plucked from the upper wall leaves an angular recess.
        let chip = shoulder - turn * Vec3::X * (side * wide);
        let reach = (0.27 * w).min(0.95);
        v.push(Prim::block(chip, bed, vec3(reach, (up * 0.17).min(0.86), half * 0.69),
            4, wear.u(), 0.08).mat(mat).carve().blend(0.10));
        // The trough stays free. A rounded block roots into the floor
        // at the wall, even where the passage meets the deeper basin.
        if w > 1.85 && lake > 0.75 {
            let radius = (w * wear.range(0.12, 0.22)).min(0.87);
            let bank = m + turn * Vec3::X * (side * (w - radius * 0.64));
            let crown = (0.61 * lake + radius * 0.54).min(lake + 0.12);
            let depth = (MIDST + 0.7 - lake).max(0.9);
            let half_block = 0.5 * (depth + crown);
            v.push(Prim::cuboid(bank + Vec3::Y * (crown - half_block), turn,
                vec3(radius, half_block, radius * 1.27), radius * 0.86)
                .mat(mat).layer(L_SKIN).blend(0.12));
        }
        return;
    }
    if up < 1.9 * w { v.push(Prim::vault(m + Vec3::Y * foot, roof, w * 0.94, 0.05, h - foot, half).mat(mat).carve().blend(0.35)); return; }
    let tilt = ((hash(&[key, 0x3f5]) % 1000) as f32 / 1000.0 - 0.5) * 0.34; let lean = Quat::from_rotation_z(tilt); let across = roof * lean; for side in [0.0f32, std::f32::consts::PI] { let k = r.range(0.80, 1.0); let top = r.range(0.86, 1.0);
        /* the flare over the water, and the slit that goes on up from it: together the hollow curve of a cleft */ for (wide, from, to) in [(0.92 * k, foot, foot + (h - foot) * 0.46 * top), (0.46 * k, foot, foot + (h - foot) * top)] { let half_ = vec3(w * wide * 0.5 + 0.06, (to - from) * 0.5, half); /* its upright face lies in the middle, a hand over it, so that the two halves join */ let c = m + Vec3::Y * from + across * Vec3::Y * half_.y; v.push(Prim::prism(c + across * Quat::from_rotation_y(side) * Vec3::X * (half_.x - 0.12), across * Quat::from_rotation_y(side), half_, (0.03 * w).clamp(0.04, 0.16)).mat(mat).carve().blend(0.16)); } }
    /* a block that fell out of one of the faces, along the beds */ if r.chance(0.45) { let s = if r.chance(0.5) { 1.0 } else { -1.0 }; let t = r.range(0.12, 0.5); let e = vec3(w * r.range(0.15, 0.32), (up * r.range(0.05, 0.11)).min(0.9), l * r.range(0.15, 0.4)); scar(v, m + Vec3::Y * (foot + (h - foot) * t) + across * Vec3::X * s * w * 0.75 * (1.0 - t).powf(1.5), e, 2, mat); }
}
fn body_piece(seed: u32, pc: &Piece, discharge: &[(Vec3, i8)], rooms: &[&Hall], lands: &Lands, o: &mut Plan) {
    let mut r = Rng::new(&[seed, pc.key, 0x501]); let v = &mut o.prims; let c = lands.at(pc.pts[pc.pts.len() / 2].p).a; let rm = walls(&c); let ks = knots(&pc.pts); let ps: Vec<Pt> = ks.iter().map(|k| { let mut q = pc.pts[*k]; /* where a stream runs it has carried off all but the largest */ if q.water > 0.0 && q.lake > 0.03 { q.pile *= 0.35; } q }).collect(); let lava = c.kind == Prov::Lava;
    // a point that hangs in the air of a hall has no floor of its own there
    let air = |p: Vec3| rooms.iter().any(|h| p.y > h.p.y + 1.0 && p.y < h.p.y + h.h && flat(p - h.p).length() < h.r * 0.9);
    for q in ps.windows(2) { let (a, b) = (&q[0], &q[1]); if let Some(k) = pc.cave { joint_cave(v, a, b, rm, k, &mut r); continue; } dig(v, a, b, rm, &mut r); if steep(a.p, b.p).abs() > 1.1 { continue; }
        let m = (a.p + b.p) * 0.5; let (w, h) = ((a.w + b.w) * 0.5, (a.h + b.h) * 0.5); let d = flat(b.p - a.p).normalize_or(Vec3::X); let sd = d.cross(Vec3::Y); let l = a.p.distance(b.p);
        if rm == ICE && a.water.max(b.water) > 0.0 { undercut(v, m, sd, w, l); }
        // a stream that sawed down swings: what it left higher up lies aside of what is under it, and the oldest part, dug while the way was full of water, is the widest
        if h > 3.0 * w && h > 2.2 && !lava { let old = 0.5 + 0.9 * wide(m, 40.0, seed ^ 0x502); for (f, side) in [(0.52, 0.55), (0.84, 0.9)] { let sw = wide(m, 9.0, seed ^ (0x503 + (f * 100.0) as u32)) * 2.2; let k = w * (1.0 + 0.55 * f * old.clamp(0.0, 1.3)); let (hh, y) = ((h * 0.17).min(1.3), h * f); v.push(Prim::cuboid(m + Vec3::Y * y + sd * sw * w * side, yawq(facing(d)) * Quat::from_rotation_x(-steep(a.p, b.p).atan()), vec3(k.min(w + 1.2), hh, l * 0.5 + k * 0.6), k.min(hh) * 0.85).mat(rm).carve().blend(0.18)); } }
        // hollows in roof and walls, where the water stood a little longer or an eddy turned
        let acid = c.kind == Prov::Hypogene; let n = l / if acid { 1.8 } else if lava { 30.0 } else { 3.6 }; let n = n as i32 + r.chance(n.fract()) as i32; for _ in 0..n { let t = r.f(); let p = a.p.lerp(b.p, t); let z = r.range(0.3, 0.98); let e = sd * if r.chance(0.5) { 1.0 } else { -1.0 }; let k = (w.min(h * 0.6) * r.range(0.35, 0.85)).clamp(0.12, 2.6); v.push(Prim::ellipsoid(p + e * w * (1.0 - 0.5 * z * z) + Vec3::Y * h * z, yawq(r.f() * 6.0), vec3(k * r.range(0.8, 1.7), k * r.range(0.5, 1.1), k * r.range(0.8, 1.2))).mat(rm).carve().blend(if acid { 0.1 } else { 0.3 })); }
        // hard bands and corners the water left standing: shelves that stick out along the beds
        let j = (a.jag + b.jag) * 0.5; if j > 0.42 && rm == LIME { for _ in 0..((j - 0.3) * l * (1.5 + h) * 0.55) as i32 { let p = a.p.lerp(b.p, r.f()); let e = sd * if r.chance(0.5) { 1.0 } else { -1.0 }; let out = r.range(0.06, 0.30) * j * w.min(1.2); let k = vec3(r.range(0.14, 0.5), r.range(0.018, 0.07), r.range(0.10, 0.22) + out); let y = r.range(0.12, 0.95) * h; v.push(Prim::block(p + e * (w - out + k.z * 0.6) + Vec3::Y * y, yawq(facing(e) + r.about(0.0, 0.35)) * Quat::from_rotation_x(r.about(0.0, 0.08)), k, r.int(4, 7) as u32, r.u(), 0.006).mat(rm).layer(L_SKIN).blend(0.03)); } }
        // where the roof came down it broke along beds and joints
        if a.pile.max(b.pile) > 0.3 && !lava { for _ in 0..(l * 0.45 + r.f()) as i32 { let p = a.p.lerp(b.p, r.f()); let at = p + r.dir2() * w * r.range(0.1, 0.8) + Vec3::Y * h * r.range(0.86, 0.99); let e = vec3(w * r.range(0.25, 0.6), (h * r.range(0.05, 0.12)).max(0.12), w * r.range(0.3, 0.7)); scar(v, at, e, 2, walls(&lands.at(at).a)); } } }
    // the floor: one ribbon from bend to bend
    let st: Vec<St> = ps.iter().map(|q| St { p: q.p, w: q.w }).collect(); let wide_ = |w: f32| (w * 1.25 + 0.25).min(w + 0.9); let flat_ = |i: usize| steep(ps[i].p, ps[i + 1].p).abs() <= 1.1; let n = st.len();
    let mut heap_: Vec<(Vec3, f32, (f32, f32), f32, f32, f32, f32)> = vec![]; let mut lay = |a: Vec3, b: Vec3, c_: Vec3, w: f32, pa: f32, pb: f32, pc_: f32, f: &mut Vec<Prim>| { if air(b) || air(a) && air(c_) { return; } let bed = floor_of(&c, b); let k = wide_(w); let t = 0.5; let dn = Vec3::Y * t; f.push(Prim::bezier(a - dn, b - dn, c_ - dn, k, k, t / k).mat(bed).layer(L_FILL).blend(0.25).ledge(0.08)); if pa.max(pb).max(pc_) > 0.10 && rm != ICE { let hi = pa.max(pb).max(pc_) * if lava { 1.0 } else { 0.70 }; /* it reaches no deeper than 3 m under its floor: there may be a way below */ let t = (hi + 0.3).min((hi + 3.0) * 0.5).max(0.6); let k = wide_(w) + 0.3; let y = |p: f32| Vec3::Y * (p * if lava { 1.0 } else { 0.70 } - t); if lava { f.push(Prim::bezier(a + y(pa), b + y(pb), c_ + y(pc_), k, k, t / k).mat(LAVA).tag(1.0, 0.0).layer(L_FILL).blend(0.35)); } else { let l = c_ - a; heap_.push((b - Vec3::Y * 0.12, facing(flat(l).normalize_or(Vec3::Z)), (k * 1.45, (flat(l).length() * 0.62).max(k * 0.8)), hi + 0.12, (hi + 0.4).clamp(0.6, 1.6), ((pa + pb + pc_) / 3.0 * 2.2 - 0.12).clamp(0.0, 1.05), (hi * 0.9).clamp(0.55, 1.7))); } } };
    let mut f = vec![]; if !lava { /* what fell lies fall upon fall, never as one smooth back */ for q in ps.windows(2) { let l = q[0].p.distance(q[1].p); if q[0].pile.max(q[1].pile) < 0.18 || steep(q[0].p, q[1].p).abs() > 1.0 { continue; } let sd = flat(q[1].p - q[0].p).normalize_or(Vec3::X).cross(Vec3::Y); let many = ((l * (1.6 + 1.5 * q[0].w.min(5.0))) as i32).clamp(2, ((l * 6.5) as i32).max(26)); for i in 0..many { let u = r.f(); let (p, w, h) = (q[0].p.lerp(q[1].p, u), q[0].w + (q[1].w - q[0].w) * u, q[0].pile + (q[1].pile - q[0].pile) * u); if h < 0.15 || air(p) { continue; } let o = r.range(-0.97, 0.97); let big = i * 4 < many; let c = p + sd * o * w;
            let roof = c + Vec3::Y * (q[0].h + (q[1].h - q[0].h) * u);
            let age = since(pc.why.get(pc.why.len() / 2), p);
            let law = fall_source(v, c, roof, walls(&lands.at(roof).a), age);
            let s = fall_size(if big { r.range(0.80, 1.0) } else { r.range(0.0, 0.80) })
                * (0.45 + 0.45 * h.min(1.7));
            let k = wide_(w) + 0.3;
            let on = (h * 0.70 + 0.5) * (1.0 - (o * w / k).powi(2)).max(0.0).sqrt() - 0.5;
            let tilt = r.range(0.04, if big { 0.19 } else { 0.41 });
            let turn = Quat::from_axis_angle(r.dir2(), tilt) * yawq(facing(J1) + r.range(-0.055, 0.055));
            let mut stone = law.fragment(r.u(), c, turn, s);
            stone.pos.y += on.max(-0.1) + stone.size.y * r.range(0.0, 0.65);
            f.push(stone.fit());
        }
    } }
    if n == 2 { if flat_(0) { lay(st[0].p, (st[0].p + st[1].p) * 0.5, st[1].p, st[0].w.max(st[1].w), ps[0].pile, (ps[0].pile + ps[1].pile) * 0.5, ps[1].pile, &mut f); } } else { for i in 1..n - 1 { let q = curve(&st, i); let (l, m) = (flat_(i - 1), flat_(i)); let pl = |a: usize, b: usize| (ps[a].pile + ps[b].pile) * 0.5; let (pa, pc_) = (if i == 1 { ps[0].pile } else { pl(i - 1, i) }, if i == n - 2 { ps[n - 1].pile } else { pl(i, i + 1) }); let w = st[i].w.max(q.3).max(q.4); if l && m { lay(q.0, q.1, q.2, w, pa, ps[i].pile, pc_, &mut f); } else if l { lay(q.0, (q.0 + q.1) * 0.5, q.1, w, pa, ps[i].pile, ps[i].pile, &mut f); } else if m { lay(q.1, (q.1 + q.2) * 0.5, q.2, w, ps[i].pile, ps[i].pile, pc_, &mut f); } } }
    // a pile that lies in its neighbours with all but its top hand's breadth is left out: in a wide way there was one at every bend, each as wide as the way, and all in one another
    { heap_.sort_by(|a, b| a.2.1.total_cmp(&b.2.1).then(a.0.x.total_cmp(&b.0.x))); let top = |h: &(Vec3, f32, (f32, f32), f32, f32, f32, f32), p: Vec3| { let q = yawq(-h.1) * flat(p - h.0); let r = (q.x / h.2.0).powi(2) + (q.z / h.2.1).powi(2); if r >= 1.0 { -1e9 } else { h.0.y + (h.3 + h.4) * (1.0 - r).sqrt() - h.4 } }; let mut on: Vec<bool> = vec![true; heap_.len()]; for i in 0..heap_.len() { let h = &heap_[i]; let turn = yawq(h.1); let hid = [(0.0f32, 0.0f32), (0.55, 0.0), (-0.55, 0.0), (0.0, 0.55), (0.0, -0.55), (0.0, 0.75), (0.0, -0.75), (0.75, 0.0), (-0.75, 0.0), (0.5, 0.5), (-0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)].iter().all(|(x, z)| { let p = h.0 + turn * vec3(x * h.2.0, 0.0, z * h.2.1); let y = top(h, p); (0..heap_.len()).any(|j| j != i && on[j] && top(&heap_[j], p) > y - 0.12 - 0.07 * h.3) }); on[i] = !hid; } for i in (0..heap_.len()).filter(|i| on[*i]) { let h = heap_[i]; let age = since(pc.why.get(pc.why.len() / 2), h.0);
        let nearest = ps.iter().min_by(|a,b| a.p.distance_squared(h.0).total_cmp(&b.p.distance_squared(h.0))).unwrap();
        let roof = h.0 + Vec3::Y * nearest.h;
        let law = fall_source(v, h.0, roof, walls(&lands.at(roof).a), age);
        pile(&mut f, h.0, h.1, h.2, h.3, h.4, (1.0, h.5), h.6, age, law); } }
    // banks of what the floods laid down, uneven
    if !lava && rm != ICE { for q in ps.windows(2) { let (a, b) = (&q[0], &q[1]); let w = (a.w + b.w) * 0.5; if w < 0.9 || steep(a.p, b.p).abs() > 0.5 || !r.chance(0.6) || air(a.p) { continue; } let p = a.p.lerp(b.p, r.f()); let sd = flat(b.p - a.p).normalize_or(Vec3::X).cross(Vec3::Y) * if r.chance(0.5) { 1.0 } else { -1.0 }; let hy = r.range(0.8, 1.1); f.push(Prim::ellipsoid(p + sd * w * r.range(0.45, 0.9) - Vec3::Y * (hy - r.range(0.05, 0.10 + 0.12 * w.min(3.0))), yawq(facing(sd) + r.range(-0.5, 0.5)), vec3(w * r.range(0.35, 0.7), hy, w * r.range(0.7, 1.5))).mat(floor_of(&c, p)).layer(L_FILL).blend(0.35)); } }
    v.extend(f);
    // the bed a stream has cut into the floor, as wide as its water, with banks that feet can climb
    { for (k, q) in pc.pts.windows(2).enumerate() { let (a, b) = (&q[0], &q[1]); if !(pc.runs[k] || pc.runs[k + 1]) || a.lake <= 0.0 || b.lake <= 0.0 || a.water <= 0.0 || b.water <= 0.0 { continue; } /* down a steep place it runs over the steps as they are: the floors there stand over the line, and a bed would be a tunnel under them */ let fall = steep(a.p, b.p).abs(); if fall > RAPID { continue; } let bed = |q: &Pt| { let w = (q.water * 0.5).max(0.3); if w > q.w * 0.85 { q.w * 0.97 } else { w } }; let (wa, wb) = (bed(a), bed(b)); let deep = |q: &Pt, run: bool| if run { /* the sand rounds it off again, and a stream stands a hand under its banks: with less it ran dry wherever the ground was a little high */ (q.lake.clamp(0.08, 0.38) + 0.20) * /* shallow over the bars, deeper between them */ if q.lake > 0.05 { (1.05 + 1.1 * gn(q.p / 4.3 + 2.9)).clamp(0.55, 1.7) } else { 0.8 } } else { 0.18 }; let d = (deep(a, pc.runs[k]) + deep(b, pc.runs[k + 1])) * 0.5; let d = d.min((wa + wb) * 0.40); /* from wall to wall it must not climb the walls; a narrower one has slopes for banks */ let full = wa > a.w * 0.9 && wb > b.w * 0.9; let runs = pc.runs[k] && pc.runs[k + 1]; let rate = discharge[k].0.length().max(discharge[k + 1].0.length()); let (rise, half, k) = if full { (0.35, 1.35, 1.0) } else { (1.2, 2.2, 1.19) }; let up = Vec3::Y * rise * d; let dig = |up: Vec3| Prim::bezier(a.p + up, (a.p + b.p) * 0.5 + up, b.p + up, wa * k, wb * k, half * d / ((wa + wb) * 0.5 * k)).mat(if lava { LAVA } else if rm == ICE { ICE } else { COBBLE }).carve().layer(L_DUG).blend(0.12); let channel = dig(up);
    // Keep the lip rooted. At an opening in a hall or on a wall
    // there need not be ground under the line of the course.
    if runs && rm != ICE && rate > 0.0 && fall <= 0.5 &&
        !air(a.p) && !air(b.p) && !air(a.p.lerp(b.p, 0.5)) {
        riffle(v, a, b, wa.min(wb), d, rm, channel.mat, rate);
    }
    v.push(channel); /* a hollow the eddies ground out, now under the one bank, now under the other */ if fall < 0.25 && !lava && a.lake.min(b.lake) > 0.05 { let m = (a.p + b.p) * 0.5; let e = gn(m / 5.1 + 11.3); if e > 0.18 { let w = (wa + wb) * 0.5; let t = flat(b.p - a.p).normalize_or(Vec3::X); let side = t.cross(Vec3::Y) * w * 0.35 * if gn(m / 6.0 + 4.4) > 0.0 { 1.0 } else { -1.0 }; let h = (0.16 + 0.5 * e).min(0.38) * (w / 0.6).min(1.0); let y = d * 0.5; v.push(Prim::ellipsoid(m + side - Vec3::Y * (d - y), yawq(facing(t)), vec3(w * 0.62, y + h, w * (1.0 + e))).mat(if rm == ICE { ICE } else { COBBLE }).carve().layer(L_DUG).blend(0.14)); } } if fall > 0.08 { v.push(dig(up + Vec3::Y * (half * d * 0.9).min(a.h.min(b.h) * 0.4))); } } }
}
/// A resistant bedding plane leaves a sill. The jet scours the softer bed
/// below it. Both cuts overlap the main channel, the shoulders stay rooted
/// in its floor. Use a separate draw so that dry features keep their keys.
fn riffle(v: &mut Vec<Prim>, a: &Pt, b: &Pt, width: f32, depth: f32, rock: u32, bed: u32, rate: f32) {
    let (a, b) = if a.p.y > b.p.y { (a, b) } else { (b, a) };
    let run = flat(b.p - a.p);
    let len = run.length();
    let drop = a.p.y - b.p.y;
    if len < 0.75 || drop < 0.10 || drop < 0.085 * len || depth < 0.12 { return; }
    let mut r = Rng::new(&[a.p.x.to_bits(), a.p.z.to_bits(), a.p.y.to_bits(), a.stone as u32, 0xafd]);
    let dir = run / len;
    let side = dir.cross(Vec3::Y);
    let soluble = matches!(rock, MARB | LIME | SHAFT);
    let capacity = FAST / 1.3 * (2.0 * width) * a.lake.min(b.lake).max(0.05);
    let flow = (rate.min(capacity) * 5.0).sqrt().min(2.0);
    let layer = strata::strata(a.p.lerp(b.p, 0.5));
    let pitch = (0.18 + 0.10 * flow + 0.12 * (layer.hi - layer.lo).min(1.2)).max(0.2);
    let count = (drop / pitch).round().clamp(1.0, (len / 0.85).clamp(1.0, 4.0)) as usize;
    let spacing = len / count as f32;
    let fall = (drop / count as f32).min(depth * 0.85);
    for i in 0..count {
        let u = (i as f32 + r.range(0.22, 0.46)) / count as f32;
        let foot = a.p.lerp(b.p, u) - Vec3::Y * depth;
        let hand = if r.chance(0.5) { 1.0 } else { -1.0 };
        let yaw = yawq(facing(dir) + r.range(-0.32, 0.32));
        let h = (fall * r.range(0.45, 0.9) + layer.r * 0.45).clamp(0.03, (depth * 0.55).min(0.22));
        let w = width.min(1.2);
        let lip = foot + side * hand * w * 0.38;
        let sizes = vec3(w * r.range(0.42, 0.72), h + 0.19, (spacing * 0.19).min(0.34));
        let at = lip - Vec3::Y * 0.16;
        v.push(if soluble {
            Prim::ellipsoid(at, yaw, sizes).mat(bed).layer(L_GROWN).blend(0.065)
        } else {
            broken(hash(&[foot.x.to_bits(), foot.z.to_bits()]), at, yaw, sizes, rock).mat(bed)
        });
        let throat = foot - side * hand * w * 0.24;
        let end = a.p.lerp(b.p, u + 0.38 / count as f32) - Vec3::Y * depth;
        let scour = (h * (0.55 + 0.42 * flow)).min(0.24);
        let radius = (w * (0.4 + 0.12 * flow)).min(spacing * 0.39);
        v.push(Prim::ellipsoid(end + Vec3::Y * 0.09, yaw, vec3(radius, 0.11 + scour, radius * 1.18))
            .mat(bed).carve().layer(L_DUG).blend(0.08));
        if soluble {
            let y = Vec3::Y * 0.08;
            v.push(Prim::bezier(throat + y, throat.lerp(end, 0.55) + y - side * hand * w * 0.17,
                end + y, radius * 0.48, radius * 0.81, (0.12 + scour * 0.48) / radius)
                .mat(bed).carve().layer(L_DUG).blend(0.06));
        }
    }
}
/// one hollow of a room, and the ground in it, which reaches just under the foot of its walls and no further: a floor that ran on would hang in the air of the next way
fn hollow(o: &mut Vec<Prim>, p: Vec3, rx: f32, rz: f32, h: f32, yaw: f32, mat: u32, bed: u32) { let b = h * 0.62; o.push(Prim::ellipsoid(p + Vec3::Y * (h - b), yawq(yaw), vec3(rx, b, rz)).mat(mat).carve().blend(0.7)); let (l, s, ax) = if rx > rz { (rx, rz, yawq(yaw) * Vec3::X) } else { (rz, rx, yawq(yaw) * Vec3::Z) }; let t = 0.6 + (h * 0.08).min(0.8); let r = s * 0.85 + 0.35; let n = ((l - s) / (s * 0.8)).ceil().clamp(0.0, 4.0) as i32; for i in 0..=n { let u = if n == 0 { 0.0 } else { i as f32 / n as f32 * 2.0 - 1.0 }; let c = p + ax * (l - s) * 0.85 * u; let q = Quat::from_rotation_x(0.03 * gn(c * 0.31)) * Quat::from_rotation_z(0.03 * gn(c * 0.27 + 5.0)); o.push(Prim::cylinder(c - Vec3::Y * t, q, r, t, 0.0, 0.05).mat(bed).layer(L_FILL).blend(0.16).ledge(0.26)); } }
/// does the pool at this point go on level, or is it a running stream?
fn still(p: &Pt, v: &[Pt]) -> bool { let l = p.p.y + p.lake; v.iter().any(|q| q.p != p.p && q.lake > 0.03 && (q.p.y + q.lake - l).abs() < 0.02 && q.p.distance(p.p) < 5.0) }
// Rain enlarges the joint furthest where beds are soft. Keep the
// partings in step with the stratigraphic column through the shaft.
// Each step is one continuous cut, with a corner broken back at the lip.
fn daylight_joint(v: &mut Vec<Prim>, base: Vec3, high: f32, width: f32, yaw: f32, rock: u32, key: u32) {
    let mut r = Rng::new(&[key, 0x732c]);
    let q = yawq(yaw);
    let ax = q * Vec3::X;
    let az = q * Vec3::Z;
    let up = Vec3::Y;
    let side = if r.chance(0.5) { -1.0 } else { 1.0 };
    let mut y = 0.0;
    for i in 0..13 {
        let p = base + up * (y + 0.06);
        let z = strata::height(p);
        let bed = strata::bed(z);
        // Group the thinner beds together. Their smaller steps are in rock().
        let above = strata::bed(z + (high / 15.0).max(0.45));
        let next = y + above.hi - z + 0.06;
        let end = if i < 12 && next < high - 0.6 { next } else { high };
        let u = (end + y) * 0.5 / high;
        let lip = if end >= high { 1.0 } else { 0.0 };
        let bite = (0.09 - 1.4 * (above.r + bed.r)).clamp(-0.11, 0.28);
        let wide = width * (1.11 + 0.08 * (1.0 - u) - 0.13 * lip) + bite;
        let short = width * (0.83 - 0.19 * u - 0.06 * lip) + bite;
        let mid = base + up * (y + end) * 0.5
            + ax * (side * width * (0.10 * u + 0.10 * lip) + r.about(0.0, 0.11))
            + az * (0.12 * width * (u - 0.5) + r.about(0.0, 0.09));
        let half = vec3(wide, (end - y) * 0.5 + 0.12, short);
        let turn = yawq(yaw + 0.09 * (above.h - 0.5));
        v.push(Prim::cuboid(mid, turn, half, (0.15 * width).min(half.y * 0.83)).mat(rock).carve().blend(0.11));
        if end >= high { break; }
        y = end;
    }
    // Frost has taken one corner back as far as the sky.
    let notch = base + side * ax * width * 0.64 - az * width * 0.31;
    v.push(Prim::rod(notch + up * high * 0.71, notch + up * (high - width * 0.39),
        width * 0.35, width * 0.51).mat(rock).carve().blend(0.17));
    // One fracture crossing the main joint. It ends below the overhang.
    v.push(Prim::cuboid(base + up * high * 0.55 + ax * side * width * 0.37,
        yawq(yaw + side * 0.32), vec3(0.31 * width, high * 0.38, width * 1.06), 0.18)
        .mat(rock).carve().blend(0.16));
    for j in 0..(width * 3.5).clamp(6.0, 22.0) as i32 {
        let face = if j % 2 == 0 { az } else { -az };
        let radius = r.range(0.085, 0.31);
        let at = base + ax * width * r.range(-0.94, 0.97) + face * width * r.range(0.68, 0.84);
        let a = at + up * high * r.range(0.06, 0.36);
        let b = at + up * (high * r.range(0.72, 0.99) - radius);
        v.push(Prim::rod(a, b, radius, radius * 0.77).mat(rock).carve().blend(0.055));
    }
}
fn body_chamber(seed: u32, c: &Chamber, lands: &Lands, o: &mut Plan, heaps: &mut Vec<Heap>) {
    let h = &c.h; let mut r = Rng::new(&[seed, c.key, 0x510]); let k = lands.at(h.p).a; let rm = walls(&k); let v = &mut o.prims; let q = yawq(c.yaw); let ax = q * Vec3::X; let az = q * Vec3::Z; let day = h.mouth > NO_BODY;
    if matches!(h.why, Why::Shaft | Why::Sink) { // water fell here: plumb walls, one shaft cut into the next as the drip moved
        let n = if h.r > 2.0 { r.int(2, 4) } else { 1 }; for i in 0..n { let w = h.r * if i == 0 { 1.0 } else { r.range(0.4, 0.75) }; let p = h.p + if i == 0 { Vec3::ZERO } else { r.dir2() * h.r * r.range(0.5, 0.95) }; let top = if i == 0 { h.h } else { h.h * r.range(0.25, 0.9) }; let steps = ((top / 9.0) as i32).clamp(1, 7); let mut a = p + Vec3::Y * (w * 0.6); let mut wa = w * r.range(1.0, 1.25); for s in 1..=steps { let y = w * 0.6 + (top - w * 1.4).max(0.4) * s as f32 / steps as f32; let b = p + Vec3::Y * y + r.dir2() * w * r.range(0.0, 0.25) * (s < steps || !day) as i32 as f32; let wb = w * r.range(0.85, 1.15);
            // Keep the basal plunge pool wide enough for the incoming passages.
            if !day || i != 0 || (s == 1 && steps > 1) {
                v.push(Prim::rod(a, b, wa, wb).mat(if rm == LIME { SHAFT } else { rm }).carve().blend(0.3));
            } a = b; wa = wb; }
            let m = (w * r.range(3.0, 4.4)) as i32;
            if day && i == 0 {
                daylight_joint(v, p, top, w.min(9.0), c.yaw, if rm == LIME { SHAFT } else { rm }, seed ^ c.key);
                // The next hollow and the talus retain their own random sequence.
                for _ in 0..m { for _ in 0..5 { r.f(); } }
                continue;
            }
            for j in 0..m { let t = (j as f32 + r.range(-0.3, 0.3)) / m as f32 * 6.283; let d = vec3(t.cos(), 0.0, t.sin()); let e = r.range(0.2, 0.5); v.push(Prim::rod(p + d * w * 0.96 + Vec3::Y * r.range(0.2, 1.4), p + d * w * r.range(0.8, 1.0) + Vec3::Y * top.min(30.0) * r.range(0.5, 0.95), e, e * 0.6).mat(if rm == LIME { SHAFT } else { rm }).carve().blend(0.16)); } }
        let t = 0.5; let w = h.r * 1.5; v.push(Prim::ellipsoid(h.p - Vec3::Y * t, Q, vec3(w, t, w)).mat(if rm == LIME { COBBLE } else { c.bed }).layer(L_FILL).blend(0.3));
    } else { // a room is where several hollows met. Where they lie and how large each is follows no plan but the noise of the rock
        let (a, b) = (h.r * h.long.max(1.0), h.r); let big = h.r > 9.0; let n = (4.0 + (a * b).sqrt() * 0.55).min(13.0) as i32; hollow(v, h.p, a * 0.86, b * 0.86, h.h * 0.9, c.yaw - PI * 0.5 * 0.0, rm, c.bed);
        for i in 0..n { let t = (i as f32 + r.range(-0.4, 0.4)) / n as f32 * 6.283; let e = r.range(0.35, 0.85); let p = h.p + ax * t.cos() * a * e + az * t.sin() * b * e; let open = 0.75 + 0.9 * gn(p / (h.r * 0.9) + 7.7); let w = h.r * r.range(0.28, 0.62) * open.clamp(0.5, 1.5); let hh = h.h * (r.range(0.35, 1.0) * open.clamp(0.6, 1.2)).min(1.05); let y = gn(p / 7.0 + 3.1) * if big { 0.8 } else { 0.25 }; hollow(v, p + Vec3::Y * y, w, w * r.range(0.55, 0.95), hh, r.f() * 6.0, rm, c.bed); }
        if h.why == Why::Mixed || k.kind == Prov::Hypogene { for _ in 0..r.int(3, 8) { let w = r.range(0.4, 1.4) * (h.r / 5.0).clamp(0.7, 1.8); let p = h.p + ax * a * r.range(-0.7, 0.7) + az * b * r.range(-0.7, 0.7); v.push(Prim::ellipsoid(p + Vec3::Y * h.h * r.range(0.62, 0.95), yawq(r.f() * 6.0), vec3(w, w * r.range(0.9, 1.6), w * r.range(0.8, 1.0))).mat(rm).carve().blend(0.18)); } }
        if matches!(h.why, Why::Fell | Why::Giant | Why::Sky | Why::Through) && !matches!(rm, LAVA | ICE) { // flat planes, square bites, and what fell from them
            let s = (h.r / 5.0).clamp(0.5, 3.6); for _ in 0..if big { 11 } else { 6 } { let hi = r.chance(0.65); let d = r.dir2(); let d = ax * d.x * a + az * d.z * b; let p = h.p + d * if hi { r.range(0.0, 0.7) } else { r.range(0.65, 0.9) } + Vec3::Y * h.h * if hi { r.range(0.78, 0.97) } else { r.range(0.35, 0.7) }; let e = vec3(r.range(0.8, 2.0), r.range(0.25, 0.6), r.range(0.7, 1.7)) * s; scar(v, p, e, if hi { 3 } else { 1 }, walls(&lands.at(p).a)); }
            let away = { let s: Vec3 = c.ways.iter().map(|w| flat(*w)).sum(); if s.length() > 0.2 { -s.normalize() } else { ax } }; for i in 0..if big { 5 } else { 2 } { let d = if i == 0 { away * h.r * 0.35 } else { let d = r.dir2(); (ax * d.x * a + az * d.z * b) * r.range(0.2, 0.65) }; let w = h.r.min(26.0) * if i == 0 { 0.5 } else { r.range(0.2, 0.36) }; let p = h.p + d; let dn = (w * 0.42).min(3.0); let up = w * r.range(0.24, 0.38); let age = since(Some(&c.why), p);
            let roof = p + Vec3::Y * h.h;
            let law = fall_source(v, p, roof, walls(&lands.at(roof).a), age);
            pile(v, p, r.f() * 6.0, (w, w * r.range(0.62, 0.95)), up, dn, (0.0, h.p.y), (w * 0.22).clamp(0.9, 2.8), age, law); heaps.push(Heap { c: p - Vec3::Y * w * 0.12, w, h: w * 0.60 + 0.5, n: -(if i == 0 { 24 } else { 9 }) }); } }
        if day { let p = h.p + Vec3::Y * (h.h * 0.55).min(h.h - 6.0); let w = h.mouth; daylight_joint(v, p, h.p.y + h.h - p.y, w.min(9.0), c.yaw, if rm == LIME { SHAFT } else { rm }, seed ^ c.key); } }
    // A sink lacks the breakdown heaps of a wide hall. Reuse their rubble
    // profile, with the separate fallen blocks below instead of a block grid.
    if day && matches!(h.why, Why::Shaft | Why::Sink) && rm != ICE {
        let w = h.mouth.min(6.0);
        let up = (0.19 * w).min((h.h - NO_CLIMB - 2.0) * 0.6);
        if up > 0.18 {
            let at = h.p + r.dir2() * (0.13 * w);
            pile(v, at, c.yaw, (w * 0.90, w * 0.73), up, w * 0.30,
                (0.0, h.p.y), 0.20, 0.42 * since(Some(&c.why), at), breaking(at + Vec3::Y * h.h, rm, 0.0));
        }
    }
    // the day: one sees it, and it is out of reach
    if day { let t = h.p + Vec3::Y * h.h; let w = h.mouth.min(9.0); v.push(Prim::ellipsoid(t + Vec3::Y * 1.2, Q, vec3(w * 1.7, 2.0, w * 1.7)).mat(GLOW).layer(L_FILL)); o.lights.push(skylight(t, w, h.h));
        if h.h > NO_CLIMB + 4.0 {
            // Fractured beds protrude from the underside of the rim.
            let mut lip = Rng::new(&[seed, c.key, 0x718]);
            let count = (w * 3.8).ceil() as i32;
            for i in 0..count {
                let a = 2.0 * PI * (i as f32 + lip.about(0.0, 0.36)) / count as f32;
                let radial = vec3(a.sin(), 0.0, a.cos());
                let e = vec3(lip.range(0.07, 0.20) * w, lip.range(0.23, 0.64), lip.range(0.14, 0.29) * w);
                let edge_r = (0.75 / radial.dot(az).abs().max(0.68)).min(1.02);
                let at = t + radial * w * edge_r * lip.range(0.91, 1.13) - Vec3::Y * lip.range(0.56, 0.94);
                let rot = yawq(a + lip.about(0.0, 0.64)) * Quat::from_rotation_x(lip.about(0.0, 0.48));
                let mut edge = broken(lip.u(), at, rot, e, rm);
                edge.round = 0.064;
                v.push(edge.mat(rm).layer(L_SKIN).blend(0.14));
            }
        }
    }
}
/// everything the map says about one region, as solids
fn net_feats(seed: u32, i: i32, j: i32) -> Arc<Vec<Arc<Feat>>> {
    static C: Kept<(u32, i32, i32), Arc<Vec<Arc<Feat>>>> = OnceLock::new(); once(&C, (seed, i, j), 24, || {
    let n = net(seed, i, j); let lands = Lands::near(seed, vec3((i as f32 + 0.5) * REG, 0.0, (j as f32 + 0.5) * REG), REG * 0.5 + 230.0); let mut out = vec![];
    let mut put = |key: u32, what: What, mut body: Plan, heaps: Vec<Heap>| { for p in &mut body.prims { if p.mat == ICE && p.layer == L_DUG { /* smooth channel, stones only near the bed */ *p = p.tag(2.0, if on_bed((p.lo + p.hi) * 0.5) { -12.12 } else { -1.0 }); } else if matches!(p.mat, LAVA | ICE) && p.layer >= L_FILL { *p = p.tag(crate::covers::tag(if p.mat == LAVA { "Lava floor" } else { "Floor ice" }, 0.99), 0.0); } else if p.layer < L_FILL && matches!(p.mat, GYPR | MARB | LAVA | ICE) { p.par.w = ((lands.at((p.lo + p.hi) * 0.5).d - 1.0) / 14.0).clamp(0.0, 1.0); if matches!(p.mat, LAVA | ICE) { let t = ((p.par.w - 0.05) / 0.45).clamp(0.0, 1.0); let t = t * t * (3.0 - 2.0 * t); if t > 0.03 { p.par.y = crate::covers::tag(if p.mat == LAVA { "Lava lining" } else { "Scalloped glacier wall" }, 0.99 * t); } } } else if p.layer == L_DUG && p.op == Op::Carve as u32 && matches!(p.mat, GYPR | MARB) { /* what was cut into it for a path or a head is the same rock: else brown limestone looked out of the marble along the clean arc of the cut */ p.par.w = ((lands.at((p.lo + p.hi) * 0.5).d - 1.0) / 14.0).clamp(0.0, 1.0); } *p = roomy(*p); } /* what the water could carry: a brook sand and gravel, a river stones as large as a head; where none runs now, the old floods (cause f) */ let flow = match &what { What::P(q) => { let w = q.pts.iter().map(|p| p.water).fold(0.0f32, f32::max); let f = q.why.get(q.why.len() / 2).map_or(0.3, |w| w[cause(b'f')].clamp(0.0, 1.0)); (0.10 + 0.45 * f + 0.28 * w.min(2.0)).min(0.97) } What::C(c) => (0.08 + 0.50 * c.why[cause(b'f')].clamp(0.0, 1.0)).min(0.97), #[allow(unreachable_patterns)] _ => 0.3 }; let ice = matches!(&what, What::P(Piece { prov: Prov::Ice, .. }) | What::C(Chamber { h: Hall { prov: Prov::Ice, .. }, .. })) && in_ice(seed, &what); for p in &mut body.prims { /* the bed of the sea is no floor that floods ran over */ if matches!(what, What::S(_)) { break; } /* the glacier broke them and dropped them; no water has rolled them round */ if ice && p.mat == COBBLE { till(p); floods(p, 0.12, true); continue; } if p.op == Op::Add as u32 && p.layer == L_FILL { floods(p, flow, false); } else if p.op == Op::Carve as u32 && p.layer == L_DUG && p.mat == COBBLE { floods(p, flow, true); } } let (mut l, mut h) = (Vec3::splat(1e9), Vec3::splat(-1e9)); for p in &body.prims { l = l.min(p.lo); h = h.max(p.hi); } if l.x < h.x { out.push(Arc::new(Feat { key, what, body, heaps, lo: l - 2.0, hi: h + 2.0 })); } };
    /* the paths somebody laid (caverns_show.rs) */ let tours = tours(seed, &lands, &n); let paths: Vec<_> = tours.iter().flatten().collect(); let cleared = |b: &mut Plan| { if paths.is_empty() { return; } b.prims.retain(|p| p.mat != BLOCK || p.op != Op::Add as u32 || { let s = p.size.x.max(p.size.z) * 0.8; paths.iter().all(|t| t.pts.windows(2).all(|q| { let (a, b) = (q[0].0, q[1].0); let d = b - a; let u = ((p.pos - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); let c = a + d * u; (c.y + 0.8 - p.pos.y).abs() > 1.6 + p.size.y || flat(c - p.pos).length() > q[0].1 + s })) }); };
    // whose floors hang in whose air: where a way crosses under another closely, or beside it, its own space is cut free again once all floors lie
    let mut grid: HashMap<(i32, i32), Vec<(usize, usize)>> = HashMap::new(); let cg = |p: Vec3| ((p.x / 6.0).floor() as i32, (p.z / 6.0).floor() as i32); for (a, r) in n.runs.iter().enumerate() { for (b, q) in r.pts.iter().enumerate() { grid.entry(cg(q.p)).or_default().push((a, b)); } }
    let hung = |a: usize, b: usize| -> bool { let q = &n.runs[a].pts[b]; let c = cg(q.p); let over = |y: f32| y > q.p.y + 0.45 && y < q.p.y + q.h + 0.9; (-1..=1).any(|x| (-1..=1).any(|z| grid.get(&(c.0 + x, c.1 + z)).is_some_and(|v| v.iter().any(|&(d, e)| { if d == a && (e as i32 - b as i32).abs() < 6 { return false; } let o = &n.runs[d].pts[e]; over(o.p.y + o.pile) && flat(o.p - q.p).length() < o.w * 1.25 + 0.4 + q.w })))) || n.halls.iter().any(|h| over(h.p.y) && flat(h.p - q.p).length() < h.r * h.long.max(1.0) + q.w + 0.5) };
    for (ri, r) in n.runs.iter().enumerate() { let v: Vec<Pt> = r.pts.iter().map(|q| { let mut q = *q; /* nobody can turn sideways yet: where a caver would squeeze through, one may just walk (docs/LATER.md) */ if q.go() != Go::Shut { q.w = q.w.max(0.37); let free = q.h - q.pile; if free < 0.75 { q.h += 0.75 - free; } } q }).collect();
        // The floor at a bend is shared by the two stretches, even where we cut the way in pieces.
        let hangs: Vec<bool> = (0..v.len()).map(|x| hung(ri, x)).collect();
        let mut a = 0; let mut k = 0; while a + 1 < v.len() { let mut b = a + 1; let mut l = 0.0; while b < v.len() { l += v[b].p.distance(v[b - 1].p); if l > (v[a].w * 1.7).max(14.0) && v.len() - b > 3 { break; } b += 1; } let b = b.min(v.len() - 1); let pc = Piece { key: hash(&[r.key, k, 0x520]), cave: r.cave, stage: r.stage, prov: lands.at(v[(a + b) / 2].p).a.kind, pts: (a..=b).map(|k| { let mut q = v[k]; if n.stand[ri][k].is_none() && n.thin[ri][k] { q.lake = 0.0; } q }).collect(), has: r.has[a..=b].to_vec(), why: n.whys.get(ri).map(|w| w[a..=b].to_vec()).unwrap_or_default(), first: a == 0, last: b + 1 == v.len(), runs: (a..=b).map(|k| n.line[ri][k].is_some()).collect() }; let mid = v[(a + b) / 2].p; let near: Vec<&Hall> = n.halls.iter().filter(|h| flat(h.p - mid).length() < h.r * h.long.max(1.0) + 24.0).collect(); let mut body = Plan::default(); body_piece(seed, &pc, &n.go[ri][a..=b], &near, &lands, &mut body);
            for x in a..b { if !hangs[x] && !hangs[x + 1] || steep(v[x].p, v[x + 1].p).abs() > 1.1 { continue; } let (p, q) = (&v[x], &v[x + 1]); let w = (p.w + q.w) * 0.44; let lo = p.pile.max(q.pile) + 0.35; let hh = ((p.h + q.h) * 0.47 - lo) * 0.5; if hh < 0.2 { continue; } let d = q.p - p.p; let up = Vec3::Y * (lo + hh); /* one tube from bend to bend: a box for each left cusps where two of them met */ body.prims.push(Prim::bezier(p.p + up, (p.p + q.p) * 0.5 + up, q.p + up, w, w, hh / w)/* a wide fillet: what rock is left between it and the way beside it, thinner than some 15 cm, goes too. It would hang there as a splinter */ .mat(walls(&lands.at(p.p).a)).carve().layer(L_DUG).blend(0.34)); }
            cleared(&mut body); if !matches!(pc.prov, Prov::Ice | Prov::Lava) { for t in &tours[ri] { let k = lands.at(mid).a; lay_path(t, a, b, walls(&k), floor_of(&k, mid), &mut body); } } put(pc.key, What::P(pc), body, vec![]); a = b; k += 1; } }
    // Keep the stretches of running water in their old order. Only these can get in the way of a heap.
    let streams: Vec<_> = n.runs.iter().filter(|r| r.cave.is_none()).flat_map(|r| r.pts.windows(2)).filter(|q| q[0].water > 0.0 && q[0].lake > 0.03 && q[1].lake > 0.03).collect();
    for h in &n.halls { let key = hash(&[h.p.x.to_bits(), h.p.y.to_bits(), h.p.z.to_bits(), h.stage, 0x521]); let mut ways = vec![]; let mut cover = (0.0, 0.0); let mut live = false; for r in &n.runs { for q in r.pts.windows(2) { let (x, y) = (flat(q[0].p - h.p).length(), flat(q[1].p - h.p).length()); let w = h.r; if (q[0].p.y - h.p.y).abs() < 2.5 && (x < w) != (y < w) { let p = if x < w { q[1].p } else { q[0].p }; ways.push(flat(p - h.p).normalize_or(Vec3::X)); } if x < w * 1.1 && q[0].p.y > h.p.y - 3.0 && q[0].p.y < h.p.y + h.h { cover.0 += q[0].cover; cover.1 += 1.0; live |= q[0].grow > 1.0; } } }
        let d = strike(h.p, seed); let k = lands.at(h.p).a; let c = Chamber { h: *h, key, yaw: (-d.z).atan2(d.x), stone: form(seed, h.p + Vec3::Y * 1.5, k.rock()), cover: if cover.1 > 0.0 { cover.0 / cover.1 } else { 0.0 }, live, ways, bed: floor_of(&k, h.p), why: { let mut best = (f32::MAX, [0.0; NC]); for (r, w) in n.runs.iter().zip(&n.whys) { for (q, w) in r.pts.iter().zip(w) { let d = q.p.distance_squared(h.p); if d < best.0 { best = (d, *w); } } } best.1 } }; let (mut body, mut heaps) = (Plan::default(), vec![]); body_chamber(seed, &c, &lands, &mut body, &mut heaps);
        let bowl: Vec<&Bowl> = n.bowls.iter().filter(|b| n.halls[b.hall].p == h.p).collect(); let mut wet: Vec<(Vec3, Vec3, f32)> = streams.iter().filter(|q| (q[0].p.y - h.p.y).abs() < 3.0 && flat(q[0].p - h.p).length() < h.r * h.long.max(1.0) + 12.0).map(|q| (q[0].p, q[1].p, (q[0].water * 0.5).max(0.3))).collect(); wet.extend(bowl.iter().map(|b| (b.p, b.p, b.r * 1.1)));
        if !wet.is_empty() { for p in body.prims.iter_mut().filter(|p| p.kind == 1 && p.par.z < 0.0) { let to = dodge(p.pos, p.size.x.max(p.size.z), h, &wet); if to != p.pos { p.pos = to; *p = p.fit(); } } for q in &mut heaps { q.c = dodge(q.c, q.w, h, &wet); } } for b in &bowl { body_bowl(b, c.bed, &mut body.prims); } cleared(&mut body); put(key, What::C(c), body, heaps); }
    basin_feats(seed, i, j, &lands, &mut |k, w, b| put(k, w, b, vec![]));
    Arc::new(out) })
}
/// The regions whose pieces may reach into an area. Nearly all lie close by, within what the greatest hall takes up (BESIDE); a cave of the sea goes much farther than that from its region, so for these their own bounds are asked
const BESIDE: f32 = 135.0;
fn homes(seed: u32, lo: Vec3, hi: Vec3) -> Vec<(i32, i32)> { let f = |v: f32| (v / REG).floor() as i32; let mut o = vec![]; for z in f(lo.z - BESIDE)..=f(hi.z + BESIDE) { for x in f(lo.x - BESIDE)..=f(hi.x + BESIDE) { o.push((x, z)); } } for (q, _) in sea_caves(seed, lo, hi) { if !o.contains(&q.home) { o.push(q.home); } } o }
/// The very first feats lookup reads whole tiles. Make their maps together, including
/// those that only the far edge of a tile needs.
fn first_regions(seed: u32, a: &Aabb) -> Vec<(i32, i32)> {
    let b = a.grow(4.0);
    let corner = |p: Vec3| (p / TILE).floor() * TILE;
    let v = homes(seed, corner(b.lo), corner(b.hi) + TILE);
    many(v.len(), &|i| {
        let t = std::time::Instant::now();
        net_feats(seed, v[i].0, v[i].1);
        if std::env::var("PROF").is_ok() { eprintln!("PROF region {:?} {:.2?}", v[i], t.elapsed()); }
    });
    v
}
/// one tile of the new map: what of the regions round it reaches in
fn net_tile(seed: u32, i: i32, j: i32) -> Tile {
    let lo = vec3(i as f32 * TILE, 0.0, j as f32 * TILE);
    let hi = lo + vec3(TILE, 0.0, TILE);
    let mut o = vec![];
    for (x, z) in homes(seed, lo, hi) {
        for q in net_feats(seed, x, z).iter() {
            if q.lo.x <= hi.x && q.hi.x >= lo.x && q.lo.z <= hi.z && q.hi.z >= lo.z { o.push(q.clone()); }
        }
    }
    o
}

/// half the width of the piece of roof that a hanging body brings with it (forms/src: bells, fingers), at scale 1. `age` as in the causes
fn broad(name: &str, age: f32) -> f32 { match name { "Hells Bells" => (0.055 * (age / 25.0).powf(0.62) * 1.9).clamp(0.16, 0.95) * 0.38 * 1.42 + 0.105, "Pool fingers" => 0.20, "Gypsum chandelier" | "Hoarfrost plates" => 0.15, _ => 0.06 } }
/// where a form of the list holds on (wall, hanging, standing) and how often it comes among its neighbours; ' ' = the cracks and the drips see to it, None = not in the library
fn holds(name: &str) -> Option<(char, f32)> { Some(match name {
    "Evaporative popcorn" => ('W', 1.6), "Air-stalk coral" | "Tray" => ('W', 0.7), "Vermiform helictite" => ('W', 1.0), "Filiform helictite" => ('H', 0.6), "Beaded helictite" => ('W', 0.5), "Needle frostwork" => ('W', 1.0), "Frostwork tree, aragonite bush" => ('S', 0.7), "Quill anthodite" => ('H', 0.8),
    "Gypsum flower" => ('W', 1.4), "Gypsum blister" => ('W', 0.4), /* gypsum crust and moonmilk are coverings now, whole walls of them */ "Gypsum hair" | "Gypsum stalactite" => ('H', 0.5), "Mirabilite needles" | "Selenite soil needles" => ('S', 0.4), "Gypsum chandelier" => ('H', 0.25),
    "Ice stalactite" => ('H', 1.6), "Ice stalagmite" => ('S', 1.2), "Hoarfrost plates" | "Hoarfrost needles, prisms, hairs and feathers" => ('H', 1.0), "Floor ice" => ('S', 0.5),
    "Shark-tooth lava stalactite" | "Tubular lava stalactite" => ('H', 1.2), "Splash lava stalactite" => ('H', 0.4), "Driblet spire" => ('S', 0.5), "Lava coralloid and barnacle-like stretched lava" => ('W', 0.6), "Runners and runner channels" => ('W', 0.7),
    "Dogtooth spar" | "Nailhead spar" | "Pool spar" => ('W', 0.6), "Pool fingers" | "Hells Bells" => ('H', 0.4), "Underwater coral" | "Tower coral" | "Round pearls" | "Pearl nest" | "Candlestick" | "Raft cone" => ('S', 0.4), "Shield" | "Parachute" => ('W', 0.25), _ => return None }) }

impl Dress {
    /// the streams of a way: long pools with bars of cobbles between them, under which the water goes
    fn wet_piece(&mut self, e: &Piece) { let len = e.len(); let mut s = 1.0; while s < len - 1.0 { let (q, d) = e.at(s / len); let ahead = e.at(((s + 1.5) / len).min(1.0)).0; let fall = steep(q.p, ahead.p).abs(); if q.water <= 0.0 || q.w < 0.5 || fall > 0.4 || still(&q, &e.pts) || q.pile > 0.3 { s += 1.5; continue; } let l = self.r.range(1.6, 3.4); let big = q.w > 2.2; let off = if big { self.r.range(-0.35, 0.35) * q.w } else { 0.0 }; let sd = d.cross(Vec3::Y); let rx = (q.water * 0.6).max(0.4).min(q.w * 0.75); let c = q.p + sd * off; if let Some(f) = self.f.floor(c + Vec3::Y * 0.7) { let dp = (q.lake * self.r.range(0.9, 1.8)).clamp(0.16, 0.8); let bed = if self.ice && !on_bed(q.p) { ICE } else if self.ice || f.y > q.p.y + 0.3 { COBBLE } else { ground(q.p, 0) }; if self.pool(vec3(f.x, q.p.y.min(f.y), f.z), rx, l, dp, facing(d), bed, 0.45).is_some() { self.o.sounds.push(Sound { pos: c, kind: "stream", gain: (0.35 + 0.1 * q.q).min(0.9), seed: s as u32 }); } } s += l + self.r.range(1.6, 3.4); let n = self.r.int(4, 11); self.banks.push((e.at((s - 1.6) / len).0.p, q.w.min(2.6) * 0.8, n)); } }
    /// what the water left along a way, as the causes of each point say. `cover` decides how much: a few straws, a wall, or everything
    fn piece(&mut self, e: &Piece) {
        let g = &forms().1; let len = e.len(); if len < 0.5 { return; }
        if e.prov == Prov::Lava { self.lava_piece(e); let mut s = self.r.range(0.0, 1.2); while s < len { let (q, d) = e.at(s / len); let i = ((s / len) * (e.pts.len() - 1) as f32 + 0.5) as usize; if let Some(w) = e.why.get(i) { self.why = *w; } self.others(&q, d, &e.has[i.min(e.has.len() - 1)], 0.4); s += self.r.range(1.3, 2.6); } return; }
        // what fell from the roof lies on its own heap, the great blocks at its foot, and one climbs over it
        let mut s = self.r.range(0.2, 1.5); while s < len { let (q, _) = e.at(s / len); if q.pile > 0.15 { let n = (4.0 + 4.0 * q.w.min(5.0)) as i32; let big = (0.25 + 0.34 * q.pile.min(2.4)).min(q.w * 0.75); let c = q.p + Vec3::Y * q.pile; for _ in 0..n { let u = self.r.f(); let z = (0.13 * (big / 0.13).powf(u)).min((q.h - q.pile) * 0.42); let p = c + self.r.dir2() * q.w * self.r.f().sqrt() * 0.95; let Some(y) = self.under(p.x, p.z, p.y + 0.8) else { continue }; let at = vec3(p.x, y, p.z); let head = self.f.roof(at + Vec3::Y * 0.15).map(|r| r.y - y).unwrap_or(9.0); if head < z * 0.7 + 0.62 { continue; } if z < 0.15 { self.pebble(at, z); } else { self.rock(at, z, 0.25); } } self.stones(c, q.w * 0.8, 5); s += self.r.range(0.9, 1.7); } else { s += 1.5; } }
        // what the walls have shed lies along their feet
        for _ in 0..(len / 3.5) as i32 { let (q, d) = e.at(self.r.f()); if q.lake > 0.6 { continue; } let sd = d.cross(Vec3::Y) * if self.r.chance(0.5) { 1.0 } else { -1.0 }; let c = q.p + sd * q.w * self.r.range(0.45, 0.8) + Vec3::Y * q.pile; let k = self.r.int(3, 8); if self.r.chance(0.5) { self.fallen(c, 0.5, k, 0.2, 0.03, 0.32); } else { self.stones(c, 0.6, k); } }
        self.why = e.why.get(e.why.len() / 2).copied().unwrap_or([0.0; NC]);
        // the cracks over this way, each with the leak it has now and had long ago: what came through them is what stands here
        let line: Vec<(Vec3, f32)> = e.pts.iter().map(|p| (p.p, p.w)).collect(); let lo = line.iter().fold(Vec3::splat(1e9), |a, b| a.min(b.0)) - 4.0; let hi = line.iter().fold(Vec3::splat(-1e9), |a, b| a.max(b.0)) + 4.0;
        self.cracks(lo, hi, &|p| { let mut best: Option<(f32, usize, f32)> = None; for (i, w) in line.windows(2).enumerate() { let d = flat(w[1].0 - w[0].0); let u = (flat(p - w[0].0).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); let off = flat(p - w[0].0.lerp(w[1].0, u)).length() / (w[0].1 + (w[1].1 - w[0].1) * u); if best.is_none_or(|b| off < b.0) { best = Some((off, i, u)); } } let (off, i, u) = best?; if off > 1.12 { return None; } let k = if u < 0.5 { i } else { i + 1 }; let has = &e.has[k]; let grp = |a: u8| has.iter().any(|f| g[f.0 as usize].group == a); if !(grp(0) || grp(1) || grp(2)) { return None; } let (q, d) = e.at((i as f32 + u) / (line.len() - 1) as f32); Some((q, d, off, [grp(0), grp(1), grp(2)])) });
        // what covers whole walls, or was eaten out of them: the running water, the acid, the moist air and the dry
        if !self.ice && e.prov != Prov::Lava { const OVER: [(&str, &str, f32); 9] = [("Scallops", "Scallops", 0.95), ("Boxwork", "Boxwork", 0.8), ("Spongework", "Spongework", 0.9), ("Petromorph", "Petromorph", 0.75), ("Evaporative popcorn", "Evaporative popcorn", 0.62), ("Calcite moonmilk", "Calcite moonmilk", 0.75), ("Gypsum crust", "Gypsum crust", 0.8), ("Mammillary", "Mammillary", 0.95), ("Mud cracks", "Mud cracks", 0.95)]; let mut s = self.r.range(0.0, 0.8); while s < len { let (q, d) = e.at(s / len); let i = ((s / len) * (e.pts.len() - 1) as f32 + 0.5) as usize; let has = &e.has[i.min(e.has.len() - 1)]; let mut v: Vec<(f32, &str, bool)> = vec![]; for (n, (form, name, most)) in OVER.iter().enumerate() { let Some(f) = has.iter().filter(|f| g[f.0 as usize].name.starts_with(form)).map(|f| f.1).reduce(f32::max) else { continue }; /* in stretches as long as a room or two, not everywhere at once */ let m = 0.5 + 0.55 * bell(q.p, 13.0, self.seed ^ 0x530 ^ n as u32); let k = f * most * (m * 1.5 - 0.25).clamp(0.0, 1.0); if k > 0.2 { v.push((k, *name, n == 8)); } } v.sort_by(|a, b| b.0.total_cmp(&a.0)); let step = 2.7; let turn = yawq(facing(d)); let mut walls = 0; for (k, name, floor) in v { if floor { if q.lake < 0.02 && q.pile < 0.1 { self.o.named.push((name.into(), q.p, 1.0)); self.coat(name, q.p, turn, vec3(q.w * 1.3 + 0.3, 0.35, step * 1.25), k); } } else if walls < 2 { walls += 1; if k > 0.35 { let o = q.p + Vec3::Y * (q.h * 0.5).min(1.5); if let Some(h) = self.f.cast(o, d.cross(Vec3::Y), 9.0) { self.o.named.push((name.into(), h, 0.9)); } } self.coat(name, q.p + Vec3::Y * q.h * 0.5, turn, vec3(q.w * 1.45 + 0.4, q.h * 0.75 + 0.3, step * 1.35), k); } } s += step; } }
        // and what the pores let through, everywhere a little; what the air makes; pools and their dams
        if matches!(walls(&Country::clone(&Lands::near(self.seed, e.pts[0].p, 60.0).at(e.pts[0].p).a)), LIME | MARB) { self.shelves(e); }
        let mut s = self.r.range(0.0, 1.2); while s < len { let (q, d) = e.at(s / len); let i = ((s / len) * (e.pts.len() - 1) as f32 + 0.5) as usize; let has = &e.has[i.min(e.has.len() - 1)]; let grp = |k: &[u8]| has.iter().any(|f| k.contains(&g[f.0 as usize].group)); let c = q.cover; let (x, y) = (e.at((s - 0.7).max(0.0) / len).0.p, e.at(((s + 0.7) / len).min(1.0)).0.p); if steep(x, y).abs() > 1.2 { s += 1.0; continue; }
            if grp(&[0, 1, 2]) { self.stone_at(&q, d, c, grp(&[0]), grp(&[1]), grp(&[2])); } if grp(&[5]) && q.lake > 0.2 { self.clouds(q.p, q.p.y + q.lake + 0.1, 2); } self.why = e.why.get(i.min(e.why.len().max(1) - 1)).copied().unwrap_or(self.why); self.others(&q, d, has, c); if grp(&[8, 10, 11]) && self.r.f() < 0.12 + c { let n = 1 + (c * 4.0) as i32; self.white(q.p + Vec3::Y * q.pile, q.h, n); } if grp(&[3]) && q.w > 0.9 && (q.water > 0.0 || q.lake > 0.05 || c > 0.35) && self.r.chance(0.3) { /* dams stand across the way the water runs */ self.gours(q.p, if y.y > x.y { -d } else { d }); }
            s += self.r.range(1.3, 2.3) * if c > 0.55 { 0.75 } else { 1.2 }; }
        if e.pts[0].q > 0.0 && e.stage > 0 && hash(&[e.key, 82]) % 1000 < 25 { let (q, d) = e.at(0.5); if q.go() == Go::Walk { self.people(q.p, d, q.w); } }
    }
    /// where a pool stood full for long, calcite grew inward from its edge just at the level of the water: a shelf along the wall, scalloped, flat on top. The pool is lower now, or gone
    fn shelves(&mut self, e: &Piece) { let seed = self.seed; for q in e.pts.windows(2) { let (a, b) = (&q[0], &q[1]); let (la, lb) = (a.p.y + a.old, b.p.y + b.old); let m = (a.p + b.p) * 0.5; if a.old < 0.22 || b.old < 0.22 || (la - lb).abs() > 0.02 || a.old - a.lake < 0.22 || a.old > a.h * 0.75 || a.old > a.w * 1.8 || a.pile > 0.3 || wide(m, 60.0, seed ^ 0x504) < -0.05 { continue; } let d = flat(b.p - a.p).normalize_or(Vec3::X); let sd = d.cross(Vec3::Y); let l = flat(b.p - a.p).length(); let y = la - 0.045;
        for k in [-1.0f32, 1.0] { let mut s = 0.0; while s < l { let c = a.p.lerp(b.p, s / l); let c = vec3(c.x, y, c.z); let out = 0.16 + 0.75 * wide(c, 5.0, seed ^ 0x505).max(-0.15) + self.r.range(-0.05, 0.08); let r = (self.r.range(0.20, 0.36) + out * 0.35).max(0.12); s += r * 1.1; let d0 = self.f.d(c); if d0 < 0.15 { continue; } let Some(h) = self.f.cast_from(c, sd * k, a.w + 1.2, d0) else { continue }; let far = flat(h - c).length(); let out = out.min(far - 0.42); if out < 0.05 { continue; } let normal = self.f.n(h); if normal.y.abs() > 0.8 || self.full(h) { continue; } let n = flat(normal).normalize_or(-sd * k); /* thick where it grows out of the rock, thin at its edge, flat on top; it is part of the wall, so it begins well inside it */ let q = yawq(facing(n)); let deep = 0.22; if out > 0.18 { self.o.named.push(("Shelfstone".into(), vec3(h.x, y, h.z) + n * out * 0.5, 0.4)); } let mut put = |c: Vec3, s: Vec3, b: f32| { self.add(Prim::ellipsoid(c, q, s).mat(FLOW).seed(e.key).layer(L_DUG).blend(b)); }; let w = vec3(h.x, y, h.z); put(w - n * deep, vec3(r * 1.25, 0.032, out + deep), 0.03); put(w - n * deep - Vec3::Y * 0.055, vec3(r * 1.35, 0.085, out * 0.62 + deep), 0.05); put(w - n * deep - Vec3::Y * 0.13, vec3(r * 1.5, 0.16, out * 0.25 + deep), 0.08); } } } }
    /// walk along every crack that lies over this piece of ground. `inside` says whether a point of it is over open space, how the way runs there, how far it is to the wall (1 = at the wall) and which forms its water could build
    fn cracks(&mut self, lo: Vec3, hi: Vec3, inside: &dyn Fn(Vec3) -> Option<(Pt, Vec3, f32, [bool; 3])>) {
        /* no lime and no slow drip in a glacier */ if self.ice { return; }
        let lands = Lands::near(self.seed, (lo + hi) * 0.5, 60.0); let mut all = Cracks { seed: self.seed, at: HashMap::new() }; let f = |v: f32| (v / CK).floor() as i32; let mut v: Vec<Crack> = vec![]; for z in f(lo.z) - 1..=f(hi.z) + 1 { for x in f(lo.x) - 1..=f(hi.x) + 1 { v.extend(all.cell(x, z, &lands).iter().copied()); } }
        for k in v { /* power of ten to a share: a crack that leaks a hundredth of the best is damp and no more */ let live = k.leak > k.old - 0.4; let f = ((k.leak.max(k.old) + 2.9) / 1.9).clamp(0.0, 1.35); if f < 0.12 { continue; } let mut s = -k.half + self.r.range(0.0, 0.4); let mut poured = -9.0f32; let mut much = 0.0f32;
            while s < k.half { let p = k.c + k.d * s; s += self.r.range(0.10, 0.62) / (0.45 + f + much); if p.x < lo.x || p.x > hi.x || p.z < lo.z || p.z > hi.z { continue; } let Some((q, d, off, [roof, floor, wall])) = inside(p) else { continue }; much = q.cover * 1.6; let f = f * (1.0 - (s / k.half).abs().min(1.0).powi(4)) * (0.55 + 0.75 * q.cover); let free = q.h - q.pile; let mid = q.p + Vec3::Y * (q.pile + (free * 0.5).min(3.0)); let _ = live;
                if off > 0.72 { // here the crack goes into the wall: the water runs down it and leaves a sheet
                    if (wall || q.cover > 0.4) && (s - poured) > 0.9 && self.r.f() < f * (0.35 + q.cover) && free > 0.9 && q.w > 0.45 { poured = s; let to = flat(p - q.p); let to = (to - d * to.dot(d)).normalize_or(d.cross(Vec3::Y)); let hh = (free * self.r.range(0.55, 1.0)).min(7.0); let along = flat(p - q.p).dot(d); self.pour(vec3(q.p.x, q.p.y + q.pile + (hh * 0.7).max(0.6), q.p.z) + d * along, to, hh); } continue; }
                if !(roof || floor) { continue; } let o = self.onto(vec3(p.x, mid.y, p.z), k.d); let d0 = self.f.d(o); if d0 < 0.12 { continue; } self.drip(o, d0, f, q.cover, floor, &k); } } }
    /// the crack one sees in the rock nearest to where the water comes
    fn onto(&self, p: Vec3, along: Vec3) -> Vec3 { let Some(t) = self.f.roof(p) else { return p }; let k = if along.dot(J1).abs() > along.dot(J2).abs() { 0 } else { 1 }; let mut q = p; for _ in 0..2 { let (d, n) = joint_at(vec3(q.x, t.y, q.z), k); q -= flat(n) * d; } if flat(q - p).length() < 1.1 { q } else { p } }
    /// grow a body of the library here from the causes of the place, with `more` of them changed; what the old makers put down since `from` stands there until it is made
    fn grow(&mut self, name: &str, more: &[(u8, f32)], pos: Vec3, rot: Quat, scale: f32, from: usize) { /* nothing of lime in a glacier: what melts there brings none */ if self.ice && !forms().1.iter().any(|f| f.name == name && f.kind == Some("Ice")) { self.o.prims.truncate(from); return; } let until = self.o.prims.split_off(from); let mut w = self.why; /* the stain is the water's: it goes over from one seep to the next within some metres, so that neighbours are of one colour */ let i = cause(b'i'); w[i] = (0.42 + 0.5 * w[i] + 0.75 * bell(pos, 6.5, self.seed ^ 0x51a)).clamp(0.0, 1.0); w[i] = (w[i] * 16.0).round() / 16.0; for (c, v) in more { w[cause(*c)] = *v; } /* a body is the same for the same causes: a little is rounded off */ let seed = self.r.u(); let c = (pos * 0.5).floor(); *self.many.entry([c.x as i32, c.y as i32, c.z as i32]).or_default() += 1; if std::env::var("TOLD").is_ok() { eprintln!("grown {name} at {pos:.2} --seed {seed} --why \"{}\"", ::forms::base::CAUSES.chars().zip(w).map(|(c, v)| format!("{c}={v}")).collect::<Vec<_>>().join(" ")); } self.o.sets.push(crate::plan::Set { r: crate::casts::Recipe::form(name, &::forms::base::Why(w), seed), pos, rot, scale, mat: if name.contains("Drap") { CURTAIN } else { DRIP }, until }); /* the finder looks at its middle, not at its root */ let n = self.f.n(pos); let s = 0.35 * scale; self.o.named.push((name.into(), pos + n * s * 0.5, s)); }
    /// what else the causes of this place let grow, by the names of the list: what the drying air, the water that stood here, the frost or the melt leaves. These come in crowds, each crowd of one kind
    fn others(&mut self, q: &Pt, d: Vec3, has: &Grown, c: f32) { let g = &forms().1; let v: Vec<(&'static str, char, f32)> = has.iter().filter_map(|h| { let f = &g[h.0 as usize]; let (hold, size) = holds(f.name)?; if hold == ' ' { return None; } Some((f.name, hold, h.1 * size)) }).collect(); let sum: f32 = v.iter().map(|x| x.2).sum(); if sum <= 0.0 { return; } let free = q.h - q.pile; if free < 0.5 { return; }
        for _ in 0..1 + (self.r.f() < 0.4 + c) as i32 { if self.r.f() > 0.35 + 0.8 * c + 0.3 * sum.min(1.0) { continue; } let mut x = self.r.f() * sum; let Some((name, hold, _)) = v.iter().find(|y| { x -= y.2; x <= 0.0 }).copied() else { continue }; /* water that froze on the floor of a glacier is that floor: no puddle stands out of it */ if self.ice && name == "Floor ice" { continue; } let sd = d.cross(Vec3::Y); let o = q.p + Vec3::Y * (q.pile + free * self.r.range(0.3, 0.6).min(1.6 / free)) + d * self.r.range(-0.8, 0.8); let d0 = self.f.d(o); if d0 < 0.15 { continue; }
            let old = self.why[cause(b'a')]; /* a shield needs a joint of its own, just open enough: they stand singly, a good way apart */ let lone = matches!(name, "Shield" | "Parachute"); if lone && self.r.chance(0.6) { continue; } let many = if lone { 1 } else { self.r.int(2, 5) }; let from = match hold { 'W' => { let k = if self.r.chance(0.5) { 1.0 } else { -1.0 }; (sd * k + d * self.r.range(-0.5, 0.5) + Vec3::Y * self.r.range(-0.25, 0.9)).normalize() } 'H' => Vec3::Y, _ => Vec3::NEG_Y }; let Some(hit) = (if hold == 'W' { self.f.cast_from(o, from, 12.0, d0) } else { let o = o + sd * q.w * self.r.range(-0.75, 0.75); let d0 = self.f.d(o); if d0 < 0.12 { None } else if hold == 'H' { self.f.roof_from(o, d0) } else { self.f.floor_from(o, d0) } }) else { continue };
            if lone && self.o.named.iter().any(|n| matches!(n.0.as_str(), "Shield" | "Parachute") && n.1.distance(hit) < 3.5) { continue; }
            for i in 0..many { let spread = if i == 0 { 0.0 } else { self.r.range(0.18, 0.75) }; let a = self.r.f() * 6.283; let start = self.r.f() * 6.283; let here = self.o.prims.len(); let (hit, rot) = match hold { 'W' => { let n = self.f.n(hit); let x = n.cross(Vec3::Y).normalize_or(d); let y = x.cross(n); let from = hit + (x * a.cos() + y * a.sin()) * spread + n * 0.35; let d0 = self.f.d(from); if d0 < 0.05 { continue; } let Some(p) = self.f.cast_from(from, -n, 1.0, d0) else { continue }; let n = self.f.n(p); let up = if n.y.abs() > 0.8 { d } else { Vec3::Y }; let x = up.cross(n).normalize(); (p, Quat::from_mat3(&Mat3::from_cols(x, n.cross(x), n))) } _ => { let p = hit + vec3(a.cos(), 0.0, a.sin()) * spread; let p = p + if hold == 'H' { Vec3::NEG_Y } else { Vec3::Y } * 0.25; let d0 = self.f.d(p); if d0 < 0.05 { continue; } let Some(p) = (if hold == 'H' { self.f.roof_from(p, d0) } else { self.f.floor_from(p, d0) }) else { continue }; (p, yawq(start)) } };
                if (hit.y - q.p.y) < q.lake && !matches!(g.iter().find(|f| f.name == name).map(|f| f.group), Some(3..=5)) { continue; } /* what grows in a pool stands where the water stood, not on a boulder over it, and on a floor that is even */ let grp = g.iter().find(|f| f.name == name).map_or(99, |f| f.group); if matches!(grp, 3..=5) && hit.y - q.p.y > q.lake.max(q.old) - 0.03 { continue; } if hold == 'S' && !self.even(hit, 0.24, 0.07) { continue; } if !self.few(hit, 6) || hold == 'S' && !self.clear(hit, 0.45) { continue; } let s = self.r.range(0.75, 1.5) * (1.0 + 0.3 * (old / 200.0).min(1.0)); /* what hangs brings the piece of roof it grew on. On a roof that slopes, that piece stuck out into the air with its cut edge: it goes up to where the roof is highest over it, and where the roof falls away too much nothing of this kind hangs */ let hit = if hold == 'H' { let Some(t) = self.seat(hit, broad(name, old) * s, 0.05 + 0.5 * broad(name, old) * s) else { continue }; t } else { hit }; self.grow(name, &[(b'h', free)], hit, rot, s, here); /* what froze brought no lime */ if self.ice || g.iter().any(|f| f.name == name && f.kind == Some("Ice")) { continue; } if hold == 'S' { self.source(hit); self.skin(hit, rot, vec3(0.45, 0.22, 0.45) * s.max(0.8), 0.80); } } } }
    /// what stands under a drip has its drip: a few straws and a short tip right over it, where the roof is near enough to have fed it
    fn source(&mut self, g: Vec3) { let Some(t) = self.f.roof(g + Vec3::Y * 0.3) else { return }; let gap = t.y - g.y; if gap > 18.0 || gap < 0.6 { return; } if self.f.d(t - Vec3::Y * 0.10) < 0.03 { return; } let l = (gap * 0.10).clamp(0.05, 0.40); self.hang(t, l, l * self.r.range(0.10, 0.17)); for _ in 0..self.r.int(1, 4) { let q = t + self.r.dir2() * self.r.range(0.03, 0.14) - Vec3::Y * 0.10; let Some(t) = self.f.roof(q) else { continue }; let k = self.r.range(0.03, 0.16).min(gap * 0.2); self.add(Prim::rod(t + Vec3::Y * 0.05, t - Vec3::Y * k, self.r.range(0.012, 0.018), 0.0068).mat(DRIP).seed(77).tag(1.0, 0.0).layer(L_GROWN).blend(0.04)); } }
    /// is the floor even for r round here?
    fn even(&self, g: Vec3, r: f32, e: f32) -> bool { [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().all(|d| self.f.floor(g + *d * r + Vec3::Y * 0.30).is_some_and(|q| (q.y - g.y).abs() < e)) }
    /// room for one more grown body in this 2 m of space?
    fn few(&self, p: Vec3, n: u32) -> bool { let c = (p * 0.5).floor(); self.many.get(&[c.x as i32, c.y as i32, c.z as i32]).copied().unwrap_or(0) < n }
    /// where a body with a root as wide as r has to hang so that all of the root is in the rock: as high as the highest roof over it. None if the roof is `most` lower somewhere, or there is no roof
    fn seat(&self, t: Vec3, r: f32, most: f32) -> Option<Vec3> { let (mut hi, mut lo) = (t.y, t.y); for k in 0..12 { let a = k as f32 * 0.7854; let d = vec3(a.cos(), 0.0, a.sin()) * r * if k < 8 { 1.35 } else { 0.7 }; let p = t + d - Vec3::Y * (0.05 + most); let d0 = self.f.d(p); if d0 < 0.0 { return None; } let y = self.f.roof_from(p, d0)?.y; hi = hi.max(y); lo = lo.min(y); if hi - lo > most { return None; } } Some(vec3(t.x, hi, t.z)) }
    /// is the roof even for r round here, so that a broad root holds on all over?
    fn level(&self, t: Vec3, r: f32, e: f32) -> bool { [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().all(|d| self.f.roof(t + *d * r - Vec3::Y * (0.12 + e)).is_some_and(|q| (q.y - t.y).abs() < e)) }
    /// one place where water comes through the roof, f how much (1: a good drip for a hundred thousand years): what hangs there and what stands right under it
    fn drip(&mut self, o: Vec3, d0: f32, f: f32, c: f32, floor: bool, k: &Crack) { let Some(t) = self.f.roof_from(o, d0) else { return }; let Some(g) = self.f.floor_from(o, d0) else { return }; if !self.cold { if let Some(d) = leaks(t, k.leak, self.seed) { self.o.drips.push(d); } } if self.full(t) { return; } let gap = t.y - g.y; let u = self.r.f(); let v = self.r.f(); let along = yawq((-k.d.z).atan2(k.d.x)); let (q, now) = (k.old.max(k.leak) + self.r.about(0.0, 0.25), k.leak + self.r.about(0.0, 0.3)); let why = [(b'q', q), (b'N', now.min(q)), (b'h', gap), (b'j', 1.0)]; let off = self.clear(g, 0.62 + 0.05 * gap.min(6.0)); let from = self.o.prims.len(); let few = self.few(t, 5);
        // the way stays free: over the walked line nothing hangs lower than a head
        let hd = if off { gap } else { (gap - 1.80).max(0.0) }; let big = (gap / 3.2).clamp(0.35, 2.6) * (0.45 + 0.85 * f + 0.5 * c); let r0 = (0.009 + 0.052 * v * v * v) * big;
        if u < 0.30 || hd < 0.12 { /* little water, slow: straws */ for _ in 0..self.r.int(2, 6) { let q = o + self.r.dir2() * self.r.range(0.0, 0.16); let Some(t) = self.f.roof(q) else { continue }; let l = self.r.range(0.04, 0.36).min(gap * 0.3).min(hd.max(0.05)); self.add(Prim::rod(vec3(q.x, t.y + 0.05, q.z), vec3(q.x, t.y - l, q.z), self.r.range(0.012, 0.020), 0.0068).mat(DRIP).seed(77).tag(1.0, 0.0).layer(L_GROWN).blend(0.04)); }
            if few && hd > 0.40 && self.level(t, 0.13, 0.03) { self.grow("Soda straw", &why, t, along, 1.0, from); } return; }
        if off && gap < 3.6 && gap > 0.4 && u > 0.76 && f > 0.5 { self.column(t, g, r0 * self.r.range(1.3, 2.3)); if few && self.o.prims.len() > from { /* it has to end inside the rock all round, above and below */ let (mut hi, mut lo) = (t.y, g.y); let (mut top, mut low) = (t.y, g.y); for i in 0..8 { let a = i as f32 * 0.785; let w = if i % 2 == 0 { 0.30 } else { 0.55 }; let p = vec3(o.x + a.cos() * w, (t.y + g.y) * 0.5, o.z + a.sin() * w); let d0 = self.f.d(p); if d0 < 0.03 { continue; } if let Some(q) = self.f.roof_from(p, d0) { hi = hi.max(q.y); top = top.min(q.y); } if let Some(q) = self.f.floor_from(p, d0) { lo = lo.min(q.y); low = low.max(q.y); } } if hi - top < 0.7 && low - lo < 0.5 { let mut w = why; /* the shader's relief sets the roof back by up to a span of the hand */ w[2] = (b'h', hi - lo + 0.24); self.grow("Column", &w, vec3(g.x, lo, g.z), yawq(self.r.f() * 6.0), 1.0, from); } } return; }
        if few && hd > 0.45 && f > 0.35 && self.r.chance(0.20) { let name = match self.r.f() { x if x < 0.45 => "Drapery", x if x < 0.65 => "Bacon", x if x < 0.85 => "Furled drapery", _ => "Ribbed drapery" }; if self.level(t, 0.20, 0.10) { self.grow(name, &why, t + Vec3::Y * 0.035, along, (0.8 + 0.8 * v).min(hd / 0.4), from); return; } }
        // what hangs: slender where little came, a bundle of runs where much did, several together where cracks meet
        let l = (r0 * self.r.range(7.0, 15.0)).min(gap * 0.6).min(hd); self.hang(t, l, r0.min(l / 5.0)); let w = self.why[cause(b'w')]; let x = self.why[cause(b'x')]; let old = self.why[cause(b'a')];
        if few && r0 > 0.014 && hd > 0.3 { let (name, s) = if w > 0.25 && v < 0.5 { ("Deflected stalactite", 1.0) } else if f > 0.75 && v > 0.55 && self.level(t, 0.22, 0.07) { ("Thick-rooted stalactite", 0.7 + 0.9 * f * v) } else if (x > 0.3 || c > 0.5) && v > 0.4 && self.level(t, 0.16, 0.05) { ("Compound stalactite", 0.8 + 0.7 * v) } else if old > 60.0 && self.r.chance(0.10) { ("Broken and regrown stalactite", 0.8 + 0.8 * v) } else if self.r.chance(0.4) { ("Ribbed stalactite", 0.7 + v) } else { ("Carrot stalactite", 0.6 + v) }; let s = s * (0.7 + 0.3 * big).min(1.8); /* its length follows from the causes: no more than there is room for */ let s = s.min(hd / 0.62).max(0.3); /* in a cave as cold as this most of what comes now freezes; the lime is from warmer times */ let name = if self.cold && self.r.chance(0.65) { "Ice stalactite" } else { name }; self.grow(name, &why, t + Vec3::Y * 0.035, yawq(self.r.f() * 6.0), s, from); }
        // what the drop still carries it leaves where it lands; the further it falls the wider it splashes
        if floor && off && self.r.f() < 0.20 + 0.45 * f && gap < 18.0 { let from = self.o.prims.len(); let r = (r0 * self.r.range(1.5, 2.8) + 0.03) * (1.0 + gap * 0.03); let v = self.r.f(); let h = (r * (1.7 + 7.0 * v * v)).min((gap - l) * 0.6); let r = r.min(h * 0.5).min(0.6); self.stand(g, h, r); let paint = self.o.prims.len(); if self.few(g, 5) && paint > from { let name = if gap > 7.0 { "Flat-topped stalagmite" } else if v < 0.45 { "Conical stalagmite" } else if v < 0.9 { "Columnar stalagmite" } else { "Bent-axis stalagmite" }; let iced = self.cold && self.r.chance(0.70); let name = if !iced { name } else if gap < 5.0 && v > 0.5 { "Ice column bundle" } else { "Ice stalagmite" }; self.grow(name, &why, g, yawq(self.r.f() * 6.0), (0.7 + 0.9 * v * f).min(2.0), from); if iced { return; } } if r > 0.05 { self.skin(g, Q, vec3(0.5, 0.3, 0.6) * (1.0 + r * 3.0), 0.92); } } }
    /// dripstone at one place: c from 0 (a few straws) over 0.5 (it is what one sees here) to 1 (no rock left to see)
    fn stone_at(&mut self, q: &Pt, d: Vec3, c: f32, roof: bool, floor: bool, wall: bool) {
        let up = q.p + Vec3::Y * (q.pile + ((q.h - q.pile) * 0.5).min(3.0)); let free = q.h - q.pile; let sd = d.cross(Vec3::Y); let u = self.r.f(); let size = (free / 3.5).clamp(0.4, 2.2);
        // where much came for long the whole roof drips, not the cracks alone: thickest in patches as large as a room, for the water finds its ways
        if c > 0.42 && free > 0.9 && (roof || floor) { let n = (free.min(6.0) * 0.5 + q.w.min(4.0) * 2.2) * (c - 0.35) * 3.2; for _ in 0..(n + self.r.f()) as i32 { let o = up + sd * q.w * self.r.range(-0.95, 0.95) + d * self.r.range(-0.9, 0.9); let d0 = self.f.d(o); if d0 < 0.12 { continue; } let m = 0.5 + 0.5 * bell(o, 1.7, self.seed ^ 0x522); if self.r.f() > 0.25 + 0.75 * m { continue; } let a = self.r.about(0.0, 0.5) + if self.r.chance(0.5) { 0.0 } else { 1.57 }; let w = self.why; let k = Crack { c: o, d: vec3(d.x * a.cos() - d.z * a.sin(), 0.0, d.x * a.sin() + d.z * a.cos()), half: 1.0, leak: w[cause(b'N')], old: w[cause(b'q')].max(-1.9), set: true }; self.drip(o, d0, (0.35 + 0.75 * c) * (0.5 + 0.6 * m), c, floor, &k); } }
        // the rock itself is grown over first: a skin of calcite, thicker the more came
        if c > 0.30 { for k in [-1.0f32, 1.0] { if self.r.f() < (c - 0.15) * 1.5 { let y = self.r.range(0.15, 0.85); let p = q.p + sd * k * q.w + Vec3::Y * q.h * y; self.skin(p, yawq(facing(d)), vec3(0.9 + 0.3 * q.w, (q.h * (0.25 + 0.5 * c)).max(0.5), 1.0 + 2.2 * c), 0.55 + 0.42 * c); } } if self.r.f() < c { self.skin(q.p + Vec3::Y * q.h, yawq(facing(d)), vec3(q.w * (0.5 + 0.8 * c), 0.7, 0.9 + 1.6 * c), 0.5 + 0.45 * c); } if c > 0.55 && q.lake < 0.05 && q.pile < 0.1 { self.skin(q.p, yawq(facing(d)), vec3(q.w * 1.1, 0.30, 1.6), 0.95); } }
        if (roof || c > 0.4) && u < 0.9 * c - 0.12 && free > 0.8 { let l = self.r.range(0.9, 1.6) + 2.0 * c; let n = (4.0 + 20.0 * c * self.r.range(0.7, 1.3)) as i32; let b = self.r.range(0.6, 1.1) * size * (0.75 + 0.8 * c); let o = up + sd * q.w * self.r.range(-0.75, 0.75); let d0 = self.f.d(o); if d0 > 0.15 { self.dripline_from(o, d0, l, n, b); } }
        if (wall || c > 0.45) && self.r.f() < 0.95 * c - 0.22 && free > 1.0 && q.w > 0.6 { let k = if self.r.chance(0.5) { 1.0 } else { -1.0 }; let hh = (free * self.r.range(0.4, 0.6 + 0.4 * c)).min(6.0); let o = q.p + Vec3::Y * (q.pile + (hh * 0.7).max(0.6)); self.pour(o, (sd * k + d * self.r.range(-0.5, 0.5)).normalize(), hh); if c > 0.65 { self.pour(o, (-sd * k + d * self.r.range(-0.5, 0.5)).normalize(), hh); } }
        if (floor || c > 0.5) && self.r.f() < 0.9 * c - 0.25 && free > 1.3 && q.w > 0.8 && q.lake < 0.4 { for _ in 0..1 + (c * 4.0) as i32 { let p = up + sd * q.w * self.r.range(0.35, 0.95) * if self.r.chance(0.5) { 1.0 } else { -1.0 } + d * self.r.range(-1.2, 1.2); let d0 = self.f.d(p); if d0 < 0.15 { continue; } let Some(f) = self.f.floor_from(p, d0) else { continue }; let u = self.r.f(); let h = (free * (0.08 + 0.55 * u * u)).min(4.5); let r = (h * self.r.range(0.10, 0.20)).max(0.04); if self.clear(f, 0.55 + r) { if free < 4.5 && u > 0.7 && c > 0.4 { if let Some(t) = self.f.roof_from(p, d0) { self.column(t, f, r.min(0.35)); } } else { let from = self.o.prims.len(); self.stand(f, h, r); if self.few(f, 5) && self.o.prims.len() > from { let n = ["Columnar stalagmite", "Conical stalagmite", "Stalagmite row", "Bent-axis stalagmite"][(self.r.f() * 3.99) as usize]; self.grow(n, &[(b'h', free)], f, yawq(self.r.f() * 6.0), (h / 0.9).clamp(0.5, 2.2), from); } } if r > 0.08 { self.skin(f, Q, vec3(0.6, 0.3, 0.6) * (1.0 + r * 3.0), 0.92); } } } }
    }
    fn lava_piece(&mut self, e: &Piece) { let len = e.len(); for _ in 0..(len / 2.5) as i32 { let (q, d) = e.at(self.r.f()); let o = q.p + d.cross(Vec3::Y) * q.w * self.r.range(-0.7, 0.7) + Vec3::Y * (q.pile + (q.h - q.pile) * 0.5); for _ in 0..self.r.int(6, 16) { let p = o + self.r.dir2() * self.r.range(0.05, 0.7); let d0 = self.f.d(p); if d0 < 0.12 { continue; } let Some(c) = self.f.roof_from(p, d0) else { continue }; if self.full(c) { break; } let l = self.r.range(0.03, 0.13); let s = self.r.u(); self.add(Prim::rod(c + Vec3::Y * 0.05, c - Vec3::Y * l, 0.020 + l * 0.12, 0.006).mat(LAVA).seed(s).tag(1.0, 0.0).layer(L_GROWN).blend(0.05)); } } for _ in 0..(len / 9.0) as i32 + 1 { let (q, _) = e.at(self.r.f()); let n = self.r.int(3, 8) + (q.pile * 8.0) as i32; let c = q.p + self.r.dir2() * q.w * 0.6 + Vec3::Y * q.pile; self.fallen(c, 0.9 + q.pile, n, 0.4 + 0.3 * q.pile.min(1.5), 0.05, 0.4); } }
    fn chamber(&mut self, n: &Chamber) {
        let h = &n.h; let k = n.cover; let a = h.r * h.long.max(1.0); let (ax, az) = (yawq(n.yaw) * Vec3::X, yawq(n.yaw) * Vec3::Z);
        if matches!(h.why, Why::Shaft | Why::Sink) {
            if h.mouth <= NO_BODY {
                self.stones(h.p, h.r * 0.8, 16);
                return;
            }
            // A fall sorts by travel. Use the actual, possibly scoured floor,
            // and stop after eight settled slabs, including their split beds.
            let w = h.mouth.min(6.0);
            let first = self.o.prims.len();
            for _ in 0..32 {
                if self.o.prims.len() - first >= 8 { break; }
                let u = self.r.f();
                let s = (0.17 + 0.50 * u * u) * (w * 0.25).min(1.0);
                let p = h.p + self.r.dir2() * (w * (0.12 + 0.38 * self.r.f() + 0.42 * u));
                let Some(at) = self.f.floor(p + Vec3::Y * 2.6) else { continue };
                if at.y < h.p.y - 0.5 || at.y + 1.7 > h.p.y + h.h - NO_CLIMB { continue; }
                if s > 0.40 && !self.clear(at, s) { continue; }
                self.rock(at, s, 0.22);
            }
            for _ in 0..7 {
                let at = h.p + self.r.dir2() * (w * self.r.range(0.40, 1.10));
                self.stones(at, w * 0.14, 5);
            }
            return;
        }
        let lava = self.stone_is_lava(n); let fell = matches!(h.why, Why::Fell | Why::Giant | Why::Sky | Why::Through); let m = if fell { (2.0 + h.r * 0.5) as i32 } else { 1 }; for i in 0..m.min(11) { let d = self.r.dir2(); let c = h.p + (ax * d.x * a + az * d.z * h.r) * self.r.range(0.2, 0.8); let (q, b) = (self.r.int(7, 15), if i < 3 && fell { self.r.range(0.25, 0.42) * h.r.min(9.0) * 0.8 } else { self.r.range(0.4, 0.9) }); self.fallen(c, (h.r * 0.35).min(6.0), q, b.min(3.2), 0.10, 0.65); }
        if lava || k <= 0.03 { return; }
        self.why = n.why;
        // first the cracks over it, then what the pores let through
        let (hp, hr, hh) = (h.p, h.r, h.h); let st = n.stone; self.cracks(h.p - a - 2.0, h.p + a + 2.0, &|p| { let v = flat(p - hp); let (x, z) = (v.dot(ax) / a, v.dot(az) / hr); let off = (x * x + z * z).sqrt(); if off > 1.0 { return None; } let c = (k + 0.4 * gn(p * vec3(0.16, 0.1, 0.16) + 31.0)).clamp(0.0, 1.0); Some((Pt { p: vec3(p.x, hp.y, p.z), w: hr * 0.3, h: hh * (1.0 - 0.5 * off * off), q: 0.0, water: 0.0, lake: 0.0, grow: 1.0, stone: st, pile: 0.0, jag: 0.0, cover: c, old: 0.0 }, v.normalize_or(ax).cross(Vec3::Y), off * 0.85, [true; 3])) });
        let area = a * h.r * 3.1; let tries = (area / 7.0).clamp(6.0, 90.0) as i32; for _ in 0..tries { let d = self.r.dir2(); let e = self.r.f().sqrt(); let p = h.p + (ax * d.x * a + az * d.z * h.r) * e * 0.98 + Vec3::Y * 1.4; let d0 = self.f.d(p); if d0 < 0.25 { continue; } let Some(f) = self.f.floor_from(p, d0) else { continue }; let Some(t) = self.f.roof_from(p, d0) else { continue }; let c = (k + 0.55 * gn(p * vec3(0.16, 0.1, 0.16) + 31.0)).clamp(0.0, 1.0); if c < 0.08 { continue; } let q = Pt { p: f, w: if e > 0.6 { 1.6 } else { h.r * 0.3 }, h: t.y - f.y, q: 0.0, water: 0.0, lake: 0.0, grow: 1.0, stone: n.stone, pile: 0.0, jag: 0.0, cover: c, old: 0.0 }; let out = flat(p - h.p).normalize_or(ax); let dir = out.cross(Vec3::Y); self.stone_at(&q, dir, c, true, true, e > 0.6); }
        // the great ones: only where much came for long, and under a high roof
        if n.live && h.h > 5.0 && k > 0.3 { for _ in 0..(k * 6.0 * (h.r / 8.0).min(2.5)) as i32 { let d = self.r.dir2(); let p = h.p + (ax * d.x * a + az * d.z * h.r) * self.r.range(0.3, 0.9) + Vec3::Y * 2.5; let d0 = self.f.d(p); if d0 < 0.4 { continue; } let Some(f) = self.f.floor_from(p, d0) else { continue }; let u = self.r.f(); let hh = (h.h * (0.2 + 0.45 * u * u)).min(10.0); let r = hh * self.r.range(0.10, 0.17); if self.clear(f, 1.2 + r) { let from = self.o.prims.len(); self.stand(f, hh, r); if self.o.prims.len() > from { let big = self.why[cause(b'a')].max(150.0); self.grow(if h.h > 9.0 && self.r.chance(0.5) { "Palm trunk" } else { "Columnar stalagmite" }, &[(b'h', h.h), (b'q', -0.4), (b'a', big)], f, yawq(self.r.f() * 6.0), (hh / 2.4).clamp(0.8, 2.6), from); } self.skin(f, Q, vec3(1.0 + 3.0 * r, 0.8, 1.0 + 3.0 * r), 0.85); self.keep.push((f, r * 2.0)); } } }
    }
    fn stone_is_lava(&self, n: &Chamber) -> bool { n.bed == LAVA || n.bed == ICE }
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
/// everything in the new map near a place, with the distance to it
fn all_points(seed: u32, c: Vec3, half: f32) -> Vec<(Arc<Net>, usize, usize)> { let f = |v: f32| (v / REG).floor() as i32; let m = 120.0; let mut o = vec![]; let v: Vec<(i32, i32)> = (f(c.z - half - m)..=f(c.z + half + m)).flat_map(|j| (f(c.x - half - m)..=f(c.x + half + m)).map(move |i| (i, j))).collect(); let ns: Vec<Arc<Net>> = std::thread::scope(|s| { let h: Vec<_> = v.iter().map(|q| s.spawn(move || net(seed, q.0, q.1))).collect(); h.into_iter().filter_map(|h| h.join().ok()).collect() }); for n in ns { for (a, r) in n.runs.iter().enumerate() { for (b, p) in r.pts.iter().enumerate() { if (p.p.x - c.x).abs() < half && (p.p.z - c.z).abs() < half { o.push((n.clone(), a, b)); } } } } o }
/// a place to stand at a point of a way, with the longest look along it
fn stand_at(seed: u32, n: &Net, a: usize, b: usize) -> Option<(Vec3, f32, f32)> { let r = &n.runs[a]; let q = r.pts[b]; let lo = q.p - vec3(16.0, 6.0, 16.0); let hi = q.p + vec3(16.0, q.h + 4.0, 16.0); let fl = field(seed, lo, hi); let e = standing(&fl, q.p + Vec3::Y * q.pile)?; /* its floor may have been cut away by a lower way */ if e.y < q.p.y + q.pile + 0.4 { return None; } let d = flat(r.pts[(b + 1).min(r.pts.len() - 1)].p - r.pts[b.saturating_sub(1)].p).normalize_or(Vec3::X); let d0 = fl.d(e); let mut best = (0.0, 0.0); for k in [0.0f32, 0.35, -0.35] { for d in [d, -d] { let d = Quat::from_rotation_y(k) * d; let far = fl.cast_from(e, (d - Vec3::Y * 0.04).normalize(), 15.0, d0).map(|h| h.distance(e)).unwrap_or(15.0); if far > best.0 { best = (far, (-d.x).atan2(-d.z)); } } } if best.0 < 1.2 { return None; } Some((e, best.1, best.0)) }
/// the tour of the new cave: the nearest place that fits each wish
fn new_spots(seed: u32) -> Vec<(String, Vec3, f32, f32)> { static C: OnceLock<Mutex<HashMap<u32, Vec<(String, Vec3, f32, f32)>>>> = OnceLock::new(); let c = C.get_or_init(Default::default); if let Some(v) = c.lock().unwrap().get(&seed) { return v.clone(); }
    let near = all_points(seed, Vec3::ZERO, 330.0); type Want = fn(&Pt, &Run) -> f32; let wish: [(&str, Want); 8] = [("Grown over from wall to wall", |p, _| if p.cover > 0.85 && p.w > 1.3 && p.w < 4.5 && p.h > 2.4 && p.h < 7.0 && p.lake < 0.2 && p.pile < 0.15 { ((p.cover - 0.80) * 5.0).powi(4) } else { 0.0 }), ("Fallen roof: the way goes over it", |p, _| if p.go() == Go::Scramble && p.w > 1.5 && p.h - p.pile > 1.3 && p.pile > 0.8 { 1.0 } else { 0.0 }), ("Tight crack", |p, _| if p.room().0 < 0.75 && p.room().0 > 0.3 && p.h > 2.0 && p.go() != Go::Shut { 1.0 } else { 0.0 }), ("Crawl", |p, _| if p.go() == Go::Crawl && p.w > 0.8 { 1.0 } else { 0.0 }), ("Standing water", |p, _| if p.lake > 0.5 && p.lake < 1.3 && p.h > 2.4 && p.w > 1.3 { 1.0 } else { 0.0 }), ("Stream", |p, r| /* where it runs in its bed: neither still nor falling */ if p.water > 0.7 && p.lake > 0.1 && p.lake < 0.5 && p.h > 2.0 && p.q > 1.0 && r.pts.windows(3).any(|t| t[1].p == p.p && t.iter().all(|q| q.lake > 0.1 && q.lake < 0.5) && { let a = steep(t[0].p, t[2].p).abs(); a > 0.02 && a < 0.2 }) { 1.0 } else { 0.0 }), ("High canyon", |p, _| if p.h > 7.0 && p.w < 1.4 && p.w > 0.5 && p.lake < 0.4 { 1.0 } else { 0.0 }), ("Sharp rock", |p, _| if p.jag > 0.75 && p.h > 1.9 && p.w > 0.6 { 1.0 } else { 0.0 })];
    let find = |v: &[(Arc<Net>, usize, usize)], c: Vec3, want: &dyn Fn(&Pt, &Run) -> f32| -> Option<(Vec3, f32)> { let mut w: Vec<(f32, &(Arc<Net>, usize, usize))> = v.iter().filter_map(|q| { let r = &q.0.runs[q.1]; let k = want(&r.pts[q.2], r); /* a view of a passage is not taken in a hall */ let at = r.pts[q.2]; let k = if at.pile < 0.3 && q.0.halls.iter().any(|h| flat(h.p - at.p).length() < h.r * h.long.max(1.0) && (h.p.y - at.p.y).abs() < 6.0) { k * 0.02 } else { k }; (k > 0.0 && q.2 > 0 && q.2 + 1 < r.pts.len()).then(|| (flat(r.pts[q.2].p - c).length() / k, q)) }).collect(); w.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut best: Option<(f32, Vec3, f32)> = None; let mut last = Vec3::splat(1e6); let mut n = 0; for (_, q) in w { let p = q.0.runs[q.1].pts[q.2].p; if p.distance(last) < 5.0 { continue; } last = p; n += 1; if n > 7 { break; } if let Some((e, y, far)) = stand_at(seed, &q.0, q.1, q.2) { if best.is_none_or(|b| far > b.0) { best = Some((far, e, y)); } if far > 7.0 { break; } } } best.map(|b| (b.1, b.2)) };
    let kinds: [(Prov, &str); 10] = [(Prov::Plateau, "Old river cave (Mammoth Cave)"), (Prov::River, "River cave (Son Doong)"), (Prov::Maze, "Maze of cracks (Hamilton Cave)"), (Prov::Shafts, "Canyons and shafts (Mammoth Cave domes)"), (Prov::Bedding, "Low ways on one bed"), (Prov::Hypogene, "Eaten by acid from below (Lechuguilla)"), (Prov::Gypsum, "Gypsum maze (Optymistychna)"), (Prov::Marble, "Marble (Oregon Caves)"), (Prov::Lava, "Lava tube (Kazumura)"), (Prov::Ice, "Ice")]; let find = &find; let near = &near;
    let far = Lands::near(seed, Vec3::ZERO, 1700.0); let far = &far; let mut o: Vec<(String, Vec3, f32, f32)> = std::thread::scope(|s| { let mut h = vec![]; for (n, w) in wish { h.push(s.spawn(move || { find(near, Vec3::ZERO, &w).map(|q| (n.to_string(), q.0, q.1, 0.0)) })); } for (k, n) in kinds { h.push(s.spawn(move || { let mut v: Vec<&Country> = far.v.iter().filter(|c| c.kind == k).collect(); v.sort_by(|a, b| a.c.length().total_cmp(&b.c.length())); for c in v.iter().take(2) { let pts = all_points(seed, c.c, 95.0); let q = find(&pts, c.c, &|p, r| { let _ = r; if p.go() == Go::Walk && p.w > 0.45 && p.h > 1.9 && p.lake < 0.4 { (1.0 + p.w.min(4.0) + if p.cover > 0.3 { 1.0 } else { 0.0 }) * if far.at(p.p).a.kind == k { 1.0 } else { 0.01 } } else { 0.0 } }); if let Some(q) = q { return Some((n.to_string(), q.0, q.1, 0.0)); } } None })); } h.into_iter().map(|h| h.join().ok().flatten()).collect::<Vec<_>>() }).into_iter().flatten().chain(show_spot(seed, near)).collect(); let (p, y) = new_start(seed);
    o.insert(0, ("Where you wake".into(), p, y, 0.0)); c.lock().unwrap().insert(seed, o.clone()); o }
/// where one comes to oneself
// Sample the same block the walker asks for, here before a card has been given the place.
fn start_ground(f: &Field, b: &crate::play::Body) -> crate::engine::Feel {
    let need = b.need(); let lo = crate::ground::corner(need.mid()); let step = crate::ground::STEP;
    // Nothing beyond Need plus the interpolation rim can be touched by a standing body.
    let mut v = vec![-1.0;32768];
    let a = ((need.lo-lo)/step).floor().as_uvec3();
    let z = ((need.hi-lo)/step).ceil().as_uvec3();
    for k in a.z..=z.z { for j in a.y..=z.y { for i in a.x..=z.x {
        v[(i+32*(j+32*k)) as usize] = f.d(lo+vec3(i as f32,j as f32,k as f32)*step);
    } } }
    crate::engine::Feel { lo, step, v }
}
// The tour includes crawls and drowned ways. None can stand in for a missing first stop.
fn new_start(seed: u32) -> (Vec3, f32) {
    static STARTS: OnceLock<Mutex<HashMap<u32, (Vec3, f32)>>> = OnceLock::new();
    let starts = STARTS.get_or_init(Default::default);
    if let Some(&q) = starts.lock().unwrap().get(&seed) { return q; }
    let mut radius = 330.0;
    loop {
        let points = all_points(seed, Vec3::ZERO, radius);
        let mut choices = vec![];
        for (n, a, b) in &points {
            let r = &n.runs[*a]; let p = &r.pts[*b];
            if *b == 0 || *b + 1 == r.pts.len() || p.lake >= 0.05 || p.h < 2.1 || p.w < 0.7 { continue; }
            let preferred = p.go() == Go::Walk && p.cover > 0.5 && p.cover < 0.95 && p.w > 1.4 && p.h > 2.5 && p.h < 9.0 && p.lake < 0.05 && r.stage < 3;
            let hall = p.pile < 0.3 && n.halls.iter().any(|h| flat(h.p - p.p).length() < h.r * h.long.max(1.0) && (h.p.y - p.p.y).abs() < 6.0);
            choices.push((!preferred, flat(p.p).length() * if hall { 50.0 } else { 1.0 }, n, *a, *b));
        }
        choices.sort_by(|a,b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut last = Vec3::splat(1e6); let mut best = None;
        for (k, (_, _, n, a, b)) in choices.into_iter().enumerate() {
            if k >= 7 && best.is_some() { break; }
            let p = n.runs[a].pts[b].p;
            if p.distance(last) < 5.0 { continue; }
            last = p;
            let Some((eye, yaw, far)) = stand_at(seed, n, a, b) else { continue };
            if best.is_some_and(|(_,_,d)| d >= far) { continue; }
            let feet = eye - Vec3::Y * crate::play::STAND;
            let rock = field(seed, feet - 3.0, feet + 3.0);
            let body = crate::play::Body::new(feet, yaw);
            let ground = start_ground(&rock, &body);
            let turned = crate::play::Turned { f:&ground, q:Quat::IDENTITY };
            if body.clear(&turned) != Some(feet) { continue; }
            if rock.d(feet - Vec3::Y * 0.18) > 0.0 { continue; }
            let mut water = Plan::default();
            pools_in(seed, &Aabb::around(feet, Vec3::splat(2.0)), &mut water);
            if water.wet_at(feet + Vec3::Y * 0.25, 0.6).is_some() { continue; }
            best = Some((eye, yaw, far)); if far > 7.0 { break; }
        }
        if let Some((p, y, _)) = best { starts.lock().unwrap().insert(seed, (p,y)); return (p,y); }
        radius *= 2.0;
    }
}
#[cfg(test)] mod beginnings {
    use super::*;
    fn check(i: u32) {
        use crate::menu::title::number;
        let seed = match i { 0 => 0, 1 => 1, 2 => GAME-1, 3 => number("cave"), 4 => number("水"), _ => (i-4) * (GAME/36) };
        let (eye, _) = Caves.spawn(seed);
        let feet = eye - Vec3::Y * crate::play::STAND;
        let f = field(seed | GAME, feet - 4.0, feet + 4.0);
        let body = crate::play::Body::new(feet, 0.0);
        let ground = start_ground(&f,&body);
        let turned = crate::play::Turned { f:&ground, q:Quat::IDENTITY };
        assert_eq!(body.clear(&turned), Some(feet), "rock {seed} {eye}");
        assert!(crate::stay::safe(&body,&turned,&|_|None).is_some(), "unsupported {seed} {eye}");
        let floor = f.floor_from(eye, f.d(eye)).unwrap();
        assert!((feet.y - floor.y).abs() < 0.20, "drop {seed} {eye} {floor}");
        let mut plan = Plan::default(); pools_in(seed | GAME, &Aabb::around(feet, Vec3::splat(3.0)), &mut plan);
        assert!(plan.wet_at(feet, 0.6).is_none_or(|(_,l)| l-feet.y < 0.35), "deep {seed} {eye}");
    }
    #[test] fn start_00() { check(0); }
    #[test] fn start_01() { check(1); }
    #[test] fn start_02() { check(2); }
    #[test] fn start_03() { check(3); }
    #[test] fn start_04() { check(4); }
    #[test] fn start_05() { check(5); }
    #[test] fn start_06() { check(6); }
    #[test] fn start_07() { check(7); }
    #[test] fn start_08() { check(8); }
    #[test] fn start_09() { check(9); }
    #[test] fn start_10() { check(10); }
    #[test] fn start_11() { check(11); }
    #[test] fn start_12() { check(12); }
    #[test] fn start_13() { check(13); }
    #[test] fn start_14() { check(14); }
    #[test] fn start_15() { check(15); }
    #[test] fn start_16() { check(16); }
    #[test] fn start_17() { check(17); }
    #[test] fn start_18() { check(18); }
    #[test] fn start_19() { check(19); }
    #[test] fn start_20() { check(20); }
    #[test] fn start_21() { check(21); }
    #[test] fn start_22() { check(22); }
    #[test] fn start_23() { check(23); }
    #[test] fn start_24() { check(24); }
    #[test] fn start_25() { check(25); }
    #[test] fn start_26() { check(26); }
    #[test] fn start_27() { check(27); }
    #[test] fn start_28() { check(28); }
    #[test] fn start_29() { check(29); }
    #[test] fn start_30() { check(30); }
    #[test] fn start_31() { check(31); }
    #[test] fn start_32() { check(32); }
    #[test] fn start_33() { check(33); }
    #[test] fn start_34() { check(34); }
    #[test] fn start_35() { check(35); }
    #[test] fn start_36() { check(36); }
    #[test] fn start_37() { check(37); }
    #[test] fn start_38() { check(38); }
    #[test] fn start_39() { check(39); }
 }
/// The new cave. Same rock, same light, same shader as the Caverns; another map
pub struct Caves;
impl Scene for Caves {
    /// what is remembered of the rock costs little to keep (shade.wgsl, known): so in the halls too every pixel finds its own place on it, as far as the lamp shows anything
    fn near(&self) -> f32 { 30.0 }
    fn ground(&self, m: u32, p: Vec3) -> Ground { Caverns.ground(m, p) } fn id(&self) -> &'static str { "caves" } fn bodies(&self) -> bool { std::env::var("NOBODY").is_err() } fn title(&self) -> &'static str { "The Caves" } fn shader(&self) -> &'static str { "caverns.wgsl" } fn env(&self) -> Env { Caverns.env() }
    fn spawn(&self, seed: u32) -> (Vec3, f32) { new_start(seed | GAME) } fn called(&self, m: u32) -> String { Caverns.called(m) } fn spots(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { new_spots(seed | GAME) }
    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan) { Caverns.plan(seed | GAME, a, out); out.geology = geology(seed | GAME, a); } fn soon(&self, seed: u32, a: &Aabb) { Caverns.soon(seed | GAME, a) }
    fn pull(&self, seed: u32, eye: Vec3) -> Option<(Vec3, bool)> { pull(seed | GAME, eye) }
    fn goals(&self) -> Vec<(String, String)> { goals().iter().map(|g| (g.0.to_string(), g.1.clone())).collect() }
    fn seeker(&self, seed: u32, k: usize) -> Option<super::Seek> { let mut s = Seeker::new(seed | GAME, goals().get(k)?.2); Some(Box::new(move |go| s.next(go))) }
    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> { new_spots(seed | GAME).into_iter().map(|(n, p, y, t)| (n.split(|c: char| c == ':' || c == '(').next().unwrap().trim().to_lowercase().replace(' ', "-"), p, y, t)).collect() }
}

#[cfg(test)] mod looks { use super::*;
    // Exercise the assembled light shader, including the same half-float
    // round trip as the history buffer. No scene or render loop needed.
    #[test]
    fn glacier_optics() {
        let (gpu, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None);
        let mut src = crate::gpu::compose("shade", &Caves.source(),
            &["@", "field.wgsl", "wave.wgsl", "shade.wgsl"], true);
        let taa = crate::gpu::shader("taa.wgsl");
        src.push_str(&taa[taa.find("fn throughIce(").unwrap()..taa.find("@fragment fn taa(").unwrap()]);
        src.push_str(r#"
@group(0) @binding(31) var<storage, read_write> answers: array<f32>;
@compute @workgroup_size(1) fn optics_test() {
  let n = vec3f(0.0,1.0,0.0);
  let d = vec3f(0.6,-0.8,0.0);
  let face = crossing(vec3f(0.0),d,1.0,n,27u,1.0,1.31);
  let a = splitRay(face,d);
  let exit = crossing(face.p,a.through,0.1,-n,27u,1.31,1.0);
  let b = splitRay(exit,a.through);
  answers[0] = splitRay(face,-n).fresnel;
  answers[1] = a.through.x;
  answers[2] = distance(d,b.through);
  answers[3] = splitRay(exit,vec3f(0.8,-0.6,0.0)).fresnel;
  let dim = transmission(iceTakes(0.0),2.0);
  answers[4] = dim.x;
  answers[5] = dim.z;
  let s = Clast(vec3f(0.0),vec3f(0.1,0.08,0.05),vec2f(1.0,0.0),vec3f(0.15),0u,0.27,0.8);
  let cut = stoneCut(s,vec3f(0.0,0.0,0.3),vec3f(0.0,0.0,-1.0));
  answers[6] = cut.enter;
  answers[7] = cut.leave;
  for (var i = 0u; i < 8u; i++) {
    let dist_ = f32(i) + 0.117;
    let v = rememberedRay(dist_,i & 4u,(i & 2u) != 0u,select(n,-n,(i & 1u) == 0u));
    answers[8u+i] = historyDepth(unpack2x16float(pack2x16float(vec2f(v,0.0))).x);
  }
  answers[16] = historyDepth(-0.031);
}
"#);
        let shader = gpu.compute(&src, "optics_test").unwrap();
        let out = gpu.zeros(17 * 4, wgpu::BufferUsages::STORAGE);
        let group = gpu.dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None, layout: &shader.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 31, resource: out.as_entire_binding() }],
        });
        let mut enc = gpu.dev.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&shader);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        gpu.queue.submit([enc.finish()]);
        let bytes = gpu.read(&out);
        let x = bytemuck::cast_slice::<_, f32>(&bytes);
        // The second facet trims the near end of the 5 cm radius.
        let want = [0.01801, 0.6 / 1.31, 0.0, 1.0, (-0.424f32).exp(), (-0.032f32).exp(), 0.30 - 0.05 * 0.56 / 0.8f32.cos(), 0.35];
        for (i, v) in want.into_iter().enumerate() { assert!((x[i] - v).abs() < 0.0001, "{i}: {x:?}"); }
        for i in 0..8 { assert!((x[i+8] - (i as f32 + 0.117)).abs() < 0.006, "{x:?}"); }
        assert_eq!(x[16], 0.031);
    }

    // Repeatable wall survey. Each line of sight has room for both
    // camera distances, and a second eye ten centimetres to the right.
    #[test]
    fn glacier_sights() {
        let s = 7 | GAME;
        let lands = Lands::near(s, Vec3::ZERO, 2200.0);
        let c = lands.v.iter().filter(|c| c.rock() == Prov::Ice)
            .min_by_key(|c| c.c.length() as i32).unwrap();
        let mut pts: Vec<_> = all_points(s, c.c, 215.0).into_iter()
            .map(|(n, a, b)| n.runs[a].pts[b])
            .filter(|q| q.h > 2.1 && q.w > 0.95 && lands.at(q.p).a.rock() == Prov::Ice).collect();
        let mut rng = Rng::new(&[s, 0xc1ea]);
        for (i, low) in [true, false, true].into_iter().enumerate() {
            let mut got = false;
            for _ in 0..160 {
                let j = rng.u() as usize % pts.len();
                let q = pts.swap_remove(j);
                if (q.p.y < glacier_bed(q.p) + 0.7) != low { continue; }
                let p = q.p + Vec3::Y * if low { 1.06 } else { 1.52 };
                let f = field(s, p - Vec3::splat(13.0), p + Vec3::splat(13.0));
                if f.d(p) < 0.35 { continue; }
                for _ in 0..32 {
                    let d = (rng.dir2() - Vec3::Y * if low { 0.07 } else { -0.08 }).normalize();
                    let Some(wall) = f.cast(p,d,10.0) else { continue };
                    let high = wall.y - glacier_bed(wall);
                    if p.distance(wall) < 4.05 || high < 0.23 || low && high > 1.45 ||
                        -f.n(wall).dot(d) < 0.46 || lands.at(wall).a.rock() != Prov::Ice { continue; }
                    let side = d.cross(Vec3::Y).normalize();
                    if (1..=10).any(|j| f.d(wall - d * (0.4 * j as f32)) < 0.16) { continue; }
                    for (r, x) in [(0.8,0.0),(4.0,0.0),(0.8,0.1)] {
                        let eye = wall - d * r + side * x;
                        println!("SIGHT {i} {high:.2} {:.4},{:.4},{:.4} {:.5} {:.5}",eye.x,eye.y,eye.z,(-d.x).atan2(-d.z),d.y.asin());
                    }
                    pts.retain(|t| t.p.distance(p) > 16.0);
                    got = true;
                    break;
                }
                if got { break; }
            }
            assert!(got);
        }
    }
    /// Sample intersections with parallel lines. A patch da covers
    /// |nx| da on the yz plane and |nz| da on xy, so undo that bias.
    /// Use the actual shader on those hits, including cuts added by pools_in.
    #[test]
    fn glacier_walls() {
        let (gpu, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None);
        let src = Caves.source() + &crate::gpu::shader("field.wgsl") + r#"
@group(1) @binding(0) var<storage, read_write> found: array<u32>;
@compute @workgroup_size(64) fn measure(@builtin(global_invocation_id) id: vec3u) {
  let i = id.x;
  if (i >= arrayLength(&found)) { return; }
  let sample = cellv[i];
  var hit = hitOf(0.0, i32(sample.x));
  let up = bitcast<f32>(sample.y);
  let actual = exposed(prims[i].pos, up, hit).mat;
  // Also let an old cobble trench or limestone shaft win this same cut.
  // The test must still catch a missing lookup if all new cuts say ice.
  hit.mat = select(3u, 10u, (i & 1u) == 0u);
  hit.tag = vec2f(0.0);
  let other = exposed(prims[i].pos, up, hit).mat;
  found[i] = actual | (other << 16u);
}
"#;
        let shader = gpu.compute(&src, "measure").unwrap();
        let usage = wgpu::BufferUsages::STORAGE;
        for seed in [7, 18, 3] {
            let s = seed | GAME;
            let mut rng = Rng::new(&[s, 0x1ce]);
            let lands = Lands::near(s, Vec3::ZERO, 2200.0);
            let c = lands.v.iter().filter(|c| c.rock() == Prov::Ice)
                .min_by_key(|c| c.c.length() as i32).unwrap();
            let mut pts: Vec<_> = all_points(s, c.c, 185.0).into_iter()
                .map(|(n, a, b)| n.runs[a].pts[b])
                .filter(|q| q.h > 1.4 && q.w > 0.4 && lands.at(q.p).a.rock() == Prov::Ice)
                .collect();
            let mut places = vec![];
            let (mut wall, mut wrong, mut other) = (0.0, 0.0, 0.0);
            for wet in [true, false, true, false, true, false] {
                let choices: Vec<_> = pts.iter().filter(|q| !wet || q.water > 0.0).collect();
                if choices.is_empty() { continue; }
                let p = choices[rng.u() as usize % choices.len()].p;
                places.push(p);
                pts.retain(|q| p.distance(q.p) > 14.0);
                let a = Aabb::around(p + Vec3::Y * 1.5, vec3(5.0, 3.0, 5.0));
                let plan = crate::trace::plan(&Caves, seed, &a);
                let mut solids = plan.prims.clone();
                solids.retain(|q| q.op != Op::Paint as u32);
                let field = Field::over(solids, a.lo, a.hi);
                let mut samples = vec![];
                let mut weights = vec![];
                let mut hits = vec![];
                for d in [Vec3::X, Vec3::Z] {
                    for _ in 0..600 {
                        let mut q = a.lo + (a.hi - a.lo) * vec3(rng.f(), rng.f(), rng.f());
                        q -= d * (q - a.lo).dot(d);
                        let mut prev = field.d(q);
                        for _ in 0..50 {
                            let next = q + d * 0.2;
                            let now = field.d(next);
                            if (prev > 0.0) != (now > 0.0) {
                                let at = q.lerp(next, prev / (prev - now));
                                let n = field.n(at);
                                if n.y.abs() < 0.45 && at.y > glacier_bed(at) && lands.at(at).a.rock() == Prov::Ice {
                                    let hit = *field.who(at, &|_| false).1.unwrap();
                                    let da = 0.10 / (n.x.abs() + n.z.abs());
                                    hits.push(Prim { pos: at, ..hit });
                                    samples.push([(hits.len() - 1) as u32, n.y.to_bits()]);
                                    weights.push(da);
                                }
                            }
                            q = next;
                            prev = now;
                        }
                    }
                }
                if hits.is_empty() { continue; }
                let (idx, _) = crate::engine::wetted(&[0], &plan);
                let mut fld = [0u32; 20];
                fld[11] = plan.geology_offset(1);
                let u = gpu.buf(&fld, wgpu::BufferUsages::UNIFORM);
                let ps = gpu.buf(&hits, usage);
                let cells = gpu.buf(&samples, usage);
                let words = gpu.buf(&idx, usage);
                let out = gpu.zeros(hits.len() as u64 * 4, usage);
                let input = gpu.bind(&shader.get_bind_group_layout(0), &[&u, &ps, &cells, &words]);
                let output = gpu.bind(&shader.get_bind_group_layout(1), &[&out]);
                let mut enc = gpu.dev.create_command_encoder(&Default::default());
                {
                    let mut pass = enc.begin_compute_pass(&Default::default());
                    pass.set_pipeline(&shader);
                    pass.set_bind_group(0, &input, &[]);
                    pass.set_bind_group(1, &output, &[]);
                    pass.dispatch_workgroups(hits.len().div_ceil(64) as u32, 1, 1);
                }
                gpu.queue.submit([enc.finish()]);
                for (&mat, da) in bytemuck::cast_slice::<_, u32>(&gpu.read(&out)).iter().zip(weights) {
                    wall += da;
                    if mat & 0xffff != ICE { wrong += da; }
                    if mat >> 16 != ICE { other += da; }
                }
            }
            println!("seed {seed}: {} places, {wall:.2} m2 of wall, {wrong:.2} m2 non-ice, {other:.2} m2 with alternate cuts", places.len());
            assert!(places.len() >= 3 && wall > 10.0);
            assert!(wrong < 0.01 * wall, "seed {seed}: {wrong} / {wall}");
            assert!(other < 0.01 * wall, "seed {seed}, alternate cuts: {other} / {wall}");
        }
    }
    /// how much grows where, for looking: POS=x,y,z of a place, or the most grown over places
    #[test] fn covers() { let e = |k: &str| std::env::var(k).ok(); let seed = e("SEED").and_then(|v| v.parse().ok()).unwrap_or(7u32) | GAME; let v = all_points(seed, Vec3::ZERO, 330.0); let g = &forms().1; let mut w: Vec<(f32, &(Arc<Net>, usize, usize))> = if let Some(p) = e("POS") { let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let c = vec3(q[0], q[1], q[2]); v.iter().map(|q| (-q.0.runs[q.1].pts[q.2].p.distance(c), q)).collect() } else { v.iter().filter(|q| { let p = &q.0.runs[q.1].pts[q.2]; p.go() == Go::Walk && p.w > 1.0 && p.lake < 0.3 && !q.0.halls.iter().any(|h| flat(h.p - p.p).length() < h.r * h.long.max(1.0)) }).map(|q| (q.0.runs[q.1].pts[q.2].cover, q)).collect() }; w.sort_by(|a, b| b.0.total_cmp(&a.0)); let mut last = vec![]; let mut hist = [0; 10]; for q in &v { hist[(q.0.runs[q.1].pts[q.2].cover * 9.99) as usize] += 1; } println!("cover, tenths: {hist:?}");
        for (_, q) in w { let r = &q.0.runs[q.1]; let p = &r.pts[q.2]; if last.iter().any(|l: &Vec3| l.distance(p.p) < 6.0) { continue; } last.push(p.p); if last.len() > 14 { break; } let y = &q.0.whys[q.1][q.2]; println!("{:.1} cover {:.2} grow {:.2} w {:.1} h {:.1} pile {:.1} lake {:.1} old {:.1} stage {} {:?} q {:.2} now {:.2} a {:.0} d {:.2}: {}", p.p, p.cover, p.grow, p.w, p.h, p.pile, p.lake, p.old, r.stage, r.prov, y[cause(b'q')], y[cause(b'N')], y[cause(b'a')], y[cause(b'd')], r.has[q.2].iter().map(|h| format!("{} {:.1}", g[h.0 as usize].name.chars().take(18).collect::<String>(), h.1)).collect::<Vec<_>>().join(", ")); } }
}

// The existing shadow-casting spot doubles as the description of the opening.
// Keep its centre just below the lip, inside the air. The disc is at the lip.
fn skylight(top: Vec3, radius: f32, height: f32) -> Light {
    let mut l = Light::spot(top - Vec3::Y * 1.4, Vec3::NEG_Y, 91.0, radius * 0.6,
        vec3(7.8, 9.1, 10.5) * radius.min(7.0).powi(2));
    l.seed = Light::SKY;
    l.reach = height + 5.0;
    l
}

fn seep_water(p: Vec3, drip: f32) -> f32 {
    let seep = gn(p * vec3(1.7, 0.18, 1.7) + 7.0);
    (0.32 + 0.54 * drip + 0.65 * seep).clamp(0.0, 1.0)
}

fn ramp_day(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// Projected solid angle / pi. Exact on axis, foreshortened off axis.
// Looking obliquely up the throat clips the far rim. Mirror of discSky.
fn disc_sky(l: &Light, p: Vec3, n: Vec3) -> (f32, f32) {
    let v = l.pos + Vec3::Y * 1.4 - p;
    let r = l.radius / 0.6;
    let d = v.length().max(0.01);
    let side = flat(v).length();
    let down = v.y.max(0.0);
    let rim = (side - 0.65 * r) / (0.28 * down + 0.6 * r);
    let throat = 1.0 - ramp_day(0.12, 1.28, rim);
    let floor = 1.0 - ramp_day(l.reach - 4.0, l.reach, l.pos.distance(p));
    // A nearby disc subtends appreciable sky even at grazing incidence.
    let disc = r * r / (d * d + r * r) * ((down + r * 0.28) / d).min(1.0);
    let light = disc * throat * floor * ramp_day(0.0, 0.6, down) * (n.dot(v) / d + 0.12).clamp(0.0, 1.0);
    let drip = (side - r) / (0.22 + 0.025 * down);
    (light, 1.0 / (1.0 + drip * drip))
}

#[cfg(test)]
mod daylight_tests {
    use super::*;

    #[test]
    fn disc_projection() {
        let lamp = skylight(Vec3::Y * 30.0, 5.0, 30.0);
        let at = |p, n| disc_sky(&lamp, p, n).0;
        let axis = at(Vec3::ZERO, Vec3::Y);
        assert!((axis - 25.0 / 925.0).abs() < 1e-6);
        assert!(at(Vec3::Y * 15.0, Vec3::Y) > 3.0 * axis);
        assert_eq!(at(Vec3::ZERO, -Vec3::Y), 0.0);
        assert_eq!(at(-Vec3::Y * 7.0, Vec3::Y), 0.0);
        assert_eq!(at(Vec3::Y * 31.0, Vec3::NEG_Y), 0.0);
        let mut prev = axis;
        for i in 1..250 {
            let light = at(Vec3::X * (i as f32 * 0.1), Vec3::Y);
            assert!(light <= prev + 1e-6);
            prev = light;
        }
        assert_eq!(prev, 0.0);
        let p = Vec3::X * 5.0;
        assert!(at(p, -Vec3::X) > at(p, Vec3::X));
        assert!(disc_sky(&lamp, p, Vec3::Y).1 > disc_sky(&lamp, Vec3::ZERO, Vec3::Y).1);
        let other = Light::point(p, 1.0, Vec3::ONE);
        assert_eq!(Light::sky_span(&[other]), 0);
        assert_eq!(Light::sky_span(&[other, lamp, other, lamp]), (4 << 16) | 1);
    }

    #[test]
    fn daylight_shaders() {
        let own = Caverns.source();
        for (stage, parts) in [
            ("gen", vec!["@", "field.wgsl", "pack.wgsl", "gen.wgsl"]),
            ("shade", vec!["@", "field.wgsl", "wave.wgsl", "shade.wgsl"]),
            ("alive", vec!["@", "field.wgsl", "alive.wgsl"]),
            ("trace", vec!["@", "trace.wgsl"]),
            ("forms", vec!["@", "field.wgsl", "wave.wgsl", "shade.wgsl"]),
        ] {
            // The forms bench also assembles cover.wgsl.
            let src = match stage {
                "trace" => {
                    let trace = format!("var<private> FOOT_: f32 = 0.004;\n{own}");
                    crate::gpu::compose(stage, &trace, &parts, true).replace("fld.", "u.")
                }
                "forms" => {
                    let bench = crate::scenes::get("forms").unwrap().source();
                    crate::gpu::compose("shade", &bench, &parts, true)
                }
                _ => crate::gpu::compose(stage, &own, &parts, true),
            };
            use wgpu::naga::{front::wgsl, valid::*};
            let m = wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{stage}: {}", e.emit_to_string(&src)));
            Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&m)
                .unwrap_or_else(|e| panic!("{stage}: {}", e.emit_to_string(&src)));
        }
    }

    #[test]
    fn opening_budgets() {
        // Full-density blades before the paint was removed, without the 700 motes.
        let seed = 7 | GAME;
        for (at, old) in [(vec3(119.52, 26.26, 51.82), 35840),
                          (vec3(328.43, 39.47, 214.15), 4080),
                          (vec3(395.68, 22.46, 325.19), 3400)] {
            let f = feats(seed, &Aabb::around(at, Vec3::ONE)).into_iter().find(|f|
                matches!(&f.what, What::C(c) if c.h.p.distance(at) < 0.1)).unwrap();
            let lamps: Vec<_> = f.body.lights.iter().filter(|l| l.seed == Light::SKY).collect();
            assert_eq!(lamps.len(), 1);
            assert!(f.body.prims.iter().all(|p| p.mat != 29));
            let d = dressed(seed, &f);
            for q in d.tufts.iter().filter(|q| q.kind == 1) {
                assert!(matches!(q.count, 16 | 28));
                if std::env::var_os("FERNS").is_some() {
                    println!("litter {:.3} {:.3} {} {}", q.pos, q.par, q.count, q.seed);
                }
            }
            let blades: u32 = d.tufts.iter().map(|q| q.count).sum();
            let motes: u32 = d.alive.iter().filter(|q| q.kind == 1).map(|q| q.count).sum();
            let mut wall = [0; 2];
            for q in d.tufts.iter().filter(|q| matches!(q.kind, 2 | 3)) {
                let pairs = (q.count / q.par.y as u32 - 12) / 2;
                let (length, range) = if q.kind == 2 { (0.20..=0.50, 12..=18) }
                    else { (0.05..=0.11, 15..=30) };
                assert!(length.contains(&q.par.x) && range.contains(&pairs));
                wall[(q.kind - 2) as usize] += 1;
                if std::env::var_os("FERNS").is_some() {
                    println!("wall {} {:.3} {:.3} {:.3}", q.kind, q.pos, q.par.x, q.par.z);
                }
            }
            if old == 35840 { assert!(wall.iter().all(|&count| count > 0)); }
            let mut crowns = 0;
            for q in d.tufts.iter().filter(|q| q.kind == 0) {
                crowns += 1;
                if std::env::var_os("FERNS").is_some() {
                    println!("wood {:.3} {:.3} {}", q.pos, q.par.x, q.par.y);
                }
                assert!(q.par.z > 0.19);
                assert!((6.0..=14.0).contains(&q.par.y));
                assert!(disc_sky(lamps[0], q.pos + Vec3::Y * 0.018, Vec3::Y).0 > 0.005);
                assert!((42..=56).contains(&(q.count / q.par.y as u32)));
            }
            let cushions = d.tufts.iter().filter(|q| q.kind == 5 || q.kind == 6).count();
            if old == 35840 {
                assert!(cushions >= crowns);
                let eye = vec3(116.42, 28.31, 56.91);
                let foot = field(seed, eye - 4.0, eye + 4.0);
                assert!(foot.d(eye) > 0.20, "the lower shaft swallowed the approach");
                assert!(d.tufts.iter().any(|q| q.kind == 0 && q.par.x < 0.30));
            }
            for q in d.tufts.iter().filter(|q| q.kind == 6) {
                let u = (1.0 - q.par.y * q.par.y).max(0.0).sqrt();
                let n = vec3(q.par.z.sin() * u, q.par.y, q.par.z.cos() * u);
                let (light, _) = disc_sky(lamps[0], q.pos - n * 0.009, n);
                assert!(light > 0.00044 && q.count >= 22);
            }
            let slabs = d.prims.iter().filter(|p| p.mat == BLOCK).count();
            println!("{at:.2}: {slabs} loose stones, {crowns} crowns, {cushions} cushions or root clumps, {blades} quads incl litter and roots, wall {wall:?}, {motes} motes");
            assert!(crowns > 0 && blades <= old && motes <= 700);
        }
    }
}
