// The water of the caves, solved (docs/WATER.md). Part of caverns.rs.
/// how far beyond its way a water is followed; how deep a step in the floor makes a fall (m)
const LIM: f32 = 6.0; const STEP: f32 = 0.5;
/// roughness of a stony bed (Manning); how far a stream keeps to its line of the map (m); what the ground beside the way swallows at its far end (1/s)
const ROUGH: f32 = 0.05; const HOLD: f32 = 2.5; const DRINK: f32 = 4.0;
/// how far a course is worked out beyond its square (m)
const OVER: f32 = 3.5;
/// a point of the map's water, and the space round it
#[derive(Clone, Copy)] struct Dew { boundary: Option<Does>, s: Seat, t: Tarn, /// half the width of its channel
    half: f32, /// the end of a way: where it crosses into the next region both know it
    end: bool, /// how fast it goes there in the middle of the way, and whither
    go: Vec3 }
impl Dew { fn reach(&self) -> f32 { self.s.w * self.s.long }
    /// which point of the world says to what square a column of its water belongs: its own, but a room is wide, and there it is the column's. A room as a whole was one square's affair, and a corner of it, cut off from the rest by a way that belonged to the next, was nobody's
    fn seat(&self, c: Vec3) -> Vec3 { if self.s.room { c } else { self.s.p } }
    /// the squares in which columns of its water may lie
    fn squares(&self) -> Vec<(i32, i32)> { if !self.s.room { return vec![home(self.s.p)]; } let r = self.reach() + 0.5; let (a, b) = (home(self.s.p - r), home(self.s.p + r)); (a.1..=b.1).flat_map(|z| (a.0..=b.0).map(move |x| (x, z))).filter(|q| self.touches(*q, 0.0)).collect() }
    /// does its room reach into that square, or `m` metres beside it?
    fn touches(&self, (i, j): (i32, i32), m: f32) -> bool { let c = self.s.p; let near = |v: f32, i: i32| v.clamp(i as f32 * WT - m, (i + 1) as f32 * WT + m); let on = |p: Vec3| { let v = flat(p - c); let (x, z) = (v.dot(self.s.ax), v.dot(self.s.ax.cross(Vec3::Y))); (x / self.s.long).powi(2) + z * z < (self.s.w + 0.5) * (self.s.w + 0.5) }; on(vec3(near(c.x, i), 0.0, near(c.z, j))) || (0..81).any(|k| on(vec3((i as f32 + (k % 9) as f32 / 8.0) * WT, 0.0, (j as f32 + (k / 9) as f32 / 8.0) * WT))) } }
/// the water of a course: one cell of one sheet
#[derive(Clone, Copy)] struct Bead { x: i32, z: i32, t: Tarn, d: f32, open: bool, /// false: lies in the rock beside it, so that the surface reaches it
    own: bool, /// its current (m/s)
    go: Vec2, /// how far a flood must have risen before it is wet, and how much of the whole rise it makes here
    need: f32, share: f32, /// over which of its sides it goes down (x + 1, x - 1, z + 1, z - 1)
    lip: u8, /// where the water only runs over the rock as a film: how high the water lies there, in the rock, and its share of a flood's rise (0: it has no surface at any stand; else it is the surface of the pool below)
    under: Option<(f32, f32)>, bubbles: Vec2, sheet: u32 }
struct Laid { v: Vec<Bead>, mouths: Vec<Mouth> }
/// Where a flood goes over an edge that holds the everyday water, or over which none runs at other times: one strand for every step along it (`y`, `share`: how high it stands at its highest, and how much of the rise it makes)
fn spills(seed: u32, air: &[Air], y: &[f32], share: &[f32], wet: &[bool], lo: Vec3, n: usize, mine: &dyn Fn(usize) -> bool, fl: &Field) -> Vec<Mouth> {
    let mid = |k: usize, y: f32| vec3(lo.x + ((k % n) as f32 + 0.5) * WS, y, lo.z + ((k / n) as f32 + 0.5) * WS); let (ox, oz) = ((lo.x / WS).round() as i32, (lo.z / WS).round() as i32); let at = |a: usize, r: f32| y[a] - (SURGE - r) * share[a];
    /* all sides of cells over which it goes at one stand or another */ struct Side { p: Vec3, n: Vec3, a: usize, key: (i32, i32, i32) } let mut v: Vec<Side> = vec![]; for (a, c) in air.iter().enumerate() { if !wet[a] || !mine(a) { continue; } for &b in &c.nb { let b = b as usize; let o = &air[b]; if o.b > c.b - 0.30 { continue; } if !(0..=10).any(|k| { let r = k as f32 * SURGE / 10.0; at(a, r) > c.b + FILM && at(b, r).max(o.b) < c.b - 0.05 }) { continue; } let (x, z) = ((o.k % n) as i32 - (c.k % n) as i32, (o.k / n) as i32 - (c.k / n) as i32); let d = vec3(x as f32, 0.0, z as f32); v.push(Side { p: mid(c.k, c.b) + d * WS * 0.5, n: d, a, key: (ox + (c.k % n) as i32, oz + (c.k / n) as i32, x + 2 * z) }); } }
    v.sort_by_key(|s| s.key); let near = |p: Vec3, o: Vec3, r: f32| flat(o - p).length() < r && (o.y - p.y).abs() < 0.4; /* where the everyday stream goes over it does so in a flood too */ let calm: Vec<Mouth> = if v.is_empty() { vec![] } else { let (l, h) = v.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |c, s| (c.0.min(s.p), c.1.max(s.p))); squares_in(seed, l - 1.0, h + 1.0, false).into_iter().flat_map(|(i, j)| course(seed, i, j, false).mouths.iter().filter(|m| m.does == Does::Falls).cloned().collect::<Vec<_>>()).collect() };
    let mut o: Vec<Mouth> = vec![]; for s in &v { if calm.iter().any(|m| near(m.p, s.p, m.w + 0.30)) || o.iter().any(|m| near(m.p, s.p, 0.62)) { continue; } let dir = v.iter().filter(|q| near(q.p, s.p, 0.55)).map(|q| q.n).sum::<Vec3>().normalize_or(s.n); let c = &air[s.a]; let most = y[s.a] - c.b; let mut r = Rng::new(&[seed, s.key.0 as u32, s.key.1 as u32, 0x5b1]); let q = (1700.0 * 0.6 * most.min(0.5).powf(1.5)).clamp(0.8, 7.0) * r.range(0.7, 1.3); let foot = s.p + dir * 0.35 + Vec3::Y * 0.05; let land = if fl.d(foot) < 0.02 { s.p - Vec3::Y * 0.3 } else { fl.cast(foot, Vec3::NEG_Y, 30.0).unwrap_or(foot - Vec3::Y * 30.0) };
        o.push(Mouth { does: Does::Falls, p: s.p, dir, w: 0.13, h: s.p.y - land.y, q, wells: 0.0, land, into: false, pool: vec![], made: Arc::default(), jet: Some(Jet { p: s.p, dir, v: 0.45 + 0.25 * q.sqrt().min(2.0), q, w: r.range(0.10, 0.22), drops: false, seed: r.u(), under: s.p.y - 0.10 }), over: Some((mid(c.k, c.b + FILM), most)) }); } o
}
/// the map's water in a region, point by point
fn dews(seed: u32, i: i32, j: i32, high: bool) -> Arc<Vec<Dew>> { static C: Kept<(u32, i32, i32, bool), Arc<Vec<Dew>>> = OnceLock::new(); once(&C, (seed, i, j, high), 80, || Arc::new(make_dews(seed, i, j, high))) }
fn make_dews(seed: u32, i: i32, j: i32, high: bool) -> Vec<Dew> {
    let n = net(seed, i, j); let mut dew: Vec<Dew> = vec![];
    for (ri, (r, s)) in n.runs.iter().zip(if high { &n.surge } else { &n.stand }).enumerate() {
        /* what stands in the caves of the sea is the sea (sea_ponds, caverns_basin.rs), and no flood of the rivers moves it */ if r.cave.is_some() { continue; }
        let len = r.pts.len(); let melt = melt(seed, r.pts[len / 2].p, r);
        // running water too, but not where it falls
        let of = |k: usize| -> Option<Tarn> { let q = &r.pts[k]; if s[k].is_some() { return s[k]; } if high { return None; } let level = n.line[ri][k]?; let fall = (k > 0 && steep(r.pts[k - 1].p, q.p).abs() > RAPID) || (k + 1 < len && steep(q.p, r.pts[k + 1].p).abs() > RAPID); if fall { return None; } Some(Tarn { level, murk: melt.unwrap_or((0.16 + 0.10 * q.q.min(5.0)).min(0.6)), flow: 0.25, ice: r.prov == Prov::Ice }) };
        let half = |q: &Pt| if high { q.w } else { (q.water * 0.5).max(0.3) }; let seat = |p: Vec3, w: f32, h: f32| Seat { p, w: w.max(0.3), h, long: 1.0, ax: Vec3::X, wet: None, room: false };
        /* the same water goes faster where there is less room for it */ let speed = |go: Vec3, p: &Pt, t: &Tarn| { let d = (t.level - p.p.y).clamp(0.05, p.h.max(0.3)); let w = if t.flow < RUN { p.w * 2.0 } else { (p.water).max(0.6) }; go * (1.3 / (w * d)).min(FAST / go.length().max(1e-3)) };
        for k in 0..len { let (a, x) = (r.pts[k], of(k)); let went = n.go[ri][k]; if let Some(t) = x { dew.push(Dew { boundary: None, s: seat(a.p, a.w, a.h), t, half: half(&a), end: k == 0 || k + 1 == len, go: speed(went.0, &a, &t) }); } if k + 1 == len { continue; } let (b, y) = (r.pts[k + 1], of(k + 1)); let m = (a.p.distance(b.p) / 0.8) as i32;
            for q in 1..=m { let u = q as f32 / (m + 1) as f32; let g = |a: f32, b: f32| a + (b - a) * u; let p = a.p.lerp(b.p, u); /* the shore between a wet point and a dry one */ let t = match (x, y) { (Some(x), Some(y)) => Some(Tarn { level: g(x.level, y.level), murk: g(x.murk, y.murk), flow: g(x.flow, y.flow), ice: x.ice }), (x, y) => x.or(y).filter(|t| t.flow < RUN) }.filter(|t| t.level > p.y + 0.02 || t.flow > 0.21); if let Some(t) = t { dew.push(Dew { boundary: None, s: seat(p, g(a.w, b.w), g(a.h, b.h)), t, half: g(half(&a), half(&b)), end: false, go: { let q = Pt { p, w: g(a.w, b.w), h: g(a.h, b.h), water: g(a.water, b.water), ..a }; let on = n.go[ri][k + 1]; let v = if went.1 == 1 { went.0.length() } else if on.1 == -1 { -on.0.length() } else { 0.0 }; speed(flat(b.p - a.p).normalize_or_zero() * v, &q, &t) } }); } } } }
    for pipe in &n.conduits { pipe.water(high, &mut dew); }
    for b in &n.bowls { dew.push(Dew { boundary: None, s: Seat { p: b.p - Vec3::Y * b.deep, w: b.r * 1.25, h: 3.0, long: 1.0, ax: Vec3::X, wet: None, room: true }, t: if high { Tarn { level: b.p.y + SURGE, murk: 0.6, flow: 0.25, ice: false } } else { Tarn { level: b.p.y, murk: b.murk, flow: 0.12, ice: b.ice } }, half: b.r, end: false, go: Vec3::ZERO }); }
    for (h, s) in n.halls.iter().zip(if high { &n.swell } else { &n.pond }) { if let Some(t) = s { let d = strike(h.p, seed); let ax = yawq((-d.z).atan2(d.x)) * Vec3::X; dew.push(Dew { boundary: None, s: Seat { p: h.p, w: h.r, h: h.h, long: h.long.max(1.0), ax, wet: None, room: true }, t: *t, half: h.r * h.long.max(1.0), end: false, go: Vec3::ZERO }); } } dew
}
/// all points of the map's water that may matter in an area. Where a way crosses into the next region both know its end, and the lower height counts
fn dew_in(seed: u32, lo: Vec3, hi: Vec3, high: bool) -> Vec<Dew> {
    let f = |v: f32| (v / REG).floor() as i32; /* the ways of a region wander over its border by up to 70 m (caverns_net.rs) and are wide besides */ let m = 120.0; let (a, b, c, d) = (f(lo.x - m), f(hi.x + m), f(lo.z - m), f(hi.z + m)); let mut o: Vec<Dew> = vec![]; for z in c..=d { for x in a..=b { for q in dews(seed, x, z, high).iter() { let r = q.reach() + LIM + 1.0; if q.s.p.x + r < lo.x || q.s.p.x - r > hi.x || q.s.p.z + r < lo.z || q.s.p.z - r > hi.z { continue; } let mut q = *q; if q.end { let e = |v: f32| { let u = v.rem_euclid(REG); u < 20.0 || u > REG - 20.0 }; if e(q.s.p.x) || e(q.s.p.z) { let (i, j) = (f(q.s.p.x), f(q.s.p.z)); for w in -1..=1 { for u in -1..=1 { let g = |v: f32, d: i32| { let e = v.rem_euclid(REG); d == 0 || d < 0 && e < 20.0 || d > 0 && e > REG - 20.0 }; if !g(q.s.p.x, u) || !g(q.s.p.z, w) { continue; } for t in dews(seed, i + u, j + w, high).iter().filter(|t| t.end && t.s.p.distance(q.s.p) < 0.3) { q.t.level = q.t.level.min(t.t.level); } } } } } o.push(q); } } } o
}
/// a column of air over one cell: floor, roof, the nearest point of the map's water and how far beyond its way it lies
struct Air { k: usize, b: f32, r: f32, /// is there rock at r, or was it only looked at so far?
    roof: bool, near: u32, off: f32, nb: Vec<u32> }
/// where the ground drinks a film (for the test that follows every stream)
#[cfg(test)] static SEEPS: Mutex<std::collections::BTreeMap<(i32, i32), Vec<f32>>> = Mutex::new(std::collections::BTreeMap::new());
/// A course: all water of the map whose points lie in one square of the world. It is settled as a whole (`settle`) with OVER metres beyond the square; there two courses overlap, and the height is the mean of both, weighted by how far inside its square each has the place. So there are no seams: what one says fades into what the other says, and at the outer end, where a height has to be assumed, the weight is nothing
fn course(seed: u32, i: i32, j: i32, high: bool) -> Arc<Laid> { static C: Kept<(u32, i32, i32, bool), Arc<Laid>> = OnceLock::new(); once(&C, (seed, i, j, high), 1500, || Arc::new(solve(seed, i, j, high))) }
fn weigh(p: Vec3, i: i32, j: i32) -> f32 { let g = |v: f32, i: i32| { let u = v - i as f32 * WT; let s = |x: f32| { let x = (x / (2.0 * OVER) + 0.5).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; s(u) * s(WT - u) }; g(p.x, i) * g(p.z, j) }
/// a course as it settles by itself
struct Raw { lo: Vec3, hi: Vec3, n: usize, fl: Field, dew: Vec<(Dew, bool)>, air: Vec<Air>, col: Vec<Vec<u32>>, y: Vec<f32>, lost: Vec<bool>, /// how much of the whole rise of a flood each column makes, as far as this course knows (shares)
    share: Vec<f32>, /// what it has built where its ground breaks off
    dams: Vec<Dam> }
fn raw(seed: u32, i: i32, j: i32, high: bool) -> Arc<Option<Raw>> { static C: Kept<(u32, i32, i32, bool), Arc<Option<Raw>>> = OnceLock::new(); once(&C, (seed, i, j, high), 500, || Arc::new(settle(seed, i, j, high))) }
fn home(p: Vec3) -> (i32, i32) { ((p.x / WT).floor() as i32, (p.z / WT).floor() as i32) }
/// how high the water stands at the outer end of a course: as the map has it, and beside the way shelving down into the ground. Only the column and its nearest point of the map count
fn edge(d: &Dew, off: f32, b: f32) -> f32 { let o = (off - if d.t.flow < RUN { 1.5 } else { 0.3 }).max(0.0); if d.t.flow >= RUN && b < d.s.p.y - STEP { /* it falls down there, and what the map says of its height ends at the edge */ return b; } (d.t.level - 0.12 * o * o).max(b) }
/// the points of a course, and how far it can reach
fn own_dew(seed: u32, i: i32, j: i32, high: bool) -> (Vec<Dew>, Vec3, Vec3) { let (a, b) = (vec3(i as f32 * WT, 0.0, j as f32 * WT) - OVER, vec3((i + 1) as f32 * WT, 0.0, (j + 1) as f32 * WT) + OVER); let v: Vec<Dew> = dew_in(seed, a, b, high).into_iter().filter(|d| if d.s.room { d.touches((i, j), OVER) } else { weigh(d.s.p, i, j) > 0.0 }).collect(); if !v.iter().any(|d| d.squares().contains(&(i, j))) { return (vec![], a, b); } let (lo, hi) = v.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |c, d| { let r = d.reach() + LIM + 1.5; let (l, h) = (vec3(d.s.p.x - r, d.s.p.y - 7.0, d.s.p.z - r), vec3(d.s.p.x + r, d.t.level + 4.0, d.s.p.z + r)); /* of a room only what lies in the square */ let (l, h) = if d.s.room { (vec3(l.x.max(a.x - 1.5), l.y, l.z.max(a.z - 1.5)), vec3(h.x.min(b.x + 1.5), h.y, h.z.min(b.z + 1.5))) } else { (l, h) }; (c.0.min(l), c.1.max(h)) }); (v, lo, hi) }
/// The queue and the solver use the same points, including the decision that a neighbour has no course.
fn course_points(seed: u32, i: i32, j: i32, high: bool) -> Arc<(Vec<Dew>, Vec3, Vec3)> {
    static C: Kept<(u32, i32, i32, bool), Arc<(Vec<Dew>, Vec3, Vec3)>> = OnceLock::new();
    once(&C, (seed, i, j, high), 1500, || Arc::new(own_dew(seed, i, j, high)))
}
fn course_area(l: Vec3, h: Vec3) -> (Vec3, Vec3, usize) { let lo = vec3((l.x / WS).floor() * WS, l.y, (l.z / WS).floor() * WS); let n = ((h.x - lo.x).max(h.z - lo.z) / WS).ceil() as usize; let hi = vec3(lo.x + n as f32 * WS, h.y, lo.z + n as f32 * WS); (lo, hi, n) }
fn settle(seed: u32, i: i32, j: i32, high: bool) -> Option<Raw> { match settle_on(seed, i, j, high, None) { Ok(r) => r, /* the everyday water has found edges, and there built its dams: with these it stands otherwise */ Err(d) => settle_on(seed, i, j, high, Some(d)).unwrap_or(None) } }
/// What a first look has found: the dams, the air without them, from where to where a column of cells is rock, how high water may stand in each air and up to where its neighbours are known
struct Found { dams: Vec<Dam>, air: Vec<Air>, rock: Vec<Vec<(f32, f32)>>, may: Vec<f32>, upto: Vec<f32> }
/// `dams`: those that are known already, and the air as it was found without them. Err: they had to be built first
fn settle_on(seed: u32, i: i32, j: i32, high: bool, mut dams: Option<Found>) -> Result<Option<Raw>, Found> {
    let t0 = std::time::Instant::now(); let points = course_points(seed, i, j, high); let (own, l, h) = &*points; if own.is_empty() { return Ok(None); } let own_n = own.len(); let (lo, hi, n) = course_area(*l, *h); let mid = |k: usize, y: f32| vec3(lo.x + ((k % n) as f32 + 0.5) * WS, y, lo.z + ((k / n) as f32 + 0.5) * WS);
    let dew: Vec<(Dew, bool)> = dew_in(seed, lo, hi, high).into_iter().map(|d| (d, !d.s.room && weigh(d.s.p, i, j) > 0.0)).collect(); let fl = if high { rock_at(seed, lo, hi) } else { let mut v = undammed(seed, lo, hi); v.extend(dams.iter().flat_map(|d| &d.dams).flat_map(|d| d.prims.iter().copied())); Field::over(v, lo, hi) }; let t1 = t0.elapsed();
    let m = (n as f32 * WS) as usize + 1; let mut by: Vec<Vec<u32>> = vec![vec![]; m * m]; for (k, (d, _)) in dew.iter().enumerate() { let r = d.s.w * d.s.long + LIM + 1.0; let g = |v: f32| (v.floor().max(0.0) as usize).min(m); for z in g(d.s.p.z - r - lo.z)..g(d.s.p.z + r + 1.0 - lo.z) { for x in g(d.s.p.x - r - lo.x)..g(d.s.p.x + r + 1.0 - lo.x) { by[x + m * z].push(k as u32); } } }
    /* Whose ground it is: only the column and the map say so, so that every course says the same of it. The nearest water has it, but one counts as further off where its water could not lie on this ground: where the ground is higher than it (a pool over another storey ended in the middle of its floor, where the way below was nearer), or where it runs high above it, and comes down here only as a fall (two courses gave the same ground to two waters, and one of them stood beside it like a wall) */
    let nearest = |k: usize, b: f32| -> (u32, f32) { let p = mid(k, 0.0); let mut best = (u32::MAX, 1e9f32, 1e9f32); for &q in &by[(p.x - lo.x) as usize + m * (p.z - lo.z) as usize] { let d = &dew[q as usize].0; /* measured at the ground: a ledge's water does not own the bottom of the shaft beside it */ let o = d.s.off(vec3(p.x, (b + 0.05).min(d.t.level - 0.05), p.z)); let c = o + if o > LIM { 100.0 } else { (5.0 * (b - d.t.level - 0.02)).clamp(0.0, 8.0) + (2.0 * (d.t.level - b - (d.t.level - d.s.p.y + 0.5).max(1.0))).clamp(0.0, 12.0) }; if c < best.2 { best = (q, o, c); } } (best.0, best.1) };
    /* What was found the first time is still so, but for the columns in which a dam stands now: only these are looked at again. A dam only adds rock */ let mut air: Vec<Air> = vec![]; let mut col: Vec<Vec<u32>> = vec![vec![]; n * n]; let mut rock: Vec<Vec<(f32, f32)>> = vec![vec![]; n * n]; let mut may: Vec<f32> = vec![]; let mut upto: Vec<f32> = vec![]; let mut built = vec![false; if dams.is_some() { n * n } else { 0 }];
    if let Some(d) = &mut dams { for p in d.dams.iter().flat_map(|d| &d.prims) { let c = |v: f32, o: f32| (((v - o) / WS).floor().max(0.0) as usize).min(n - 1); for z in c(p.lo.z - 0.15, lo.z)..=c(p.hi.z + 0.15, lo.z) { for x in c(p.lo.x - 0.15, lo.x)..=c(p.hi.x + 0.15, lo.x) { built[x + n * z] = true; } } } rock = std::mem::take(&mut d.rock); let mut to = vec![u32::MAX; d.air.len()]; for (i, a) in std::mem::take(&mut d.air).into_iter().enumerate() { if built[a.k] { continue; } to[i] = air.len() as u32; col[a.k].push(to[i]); may.push(d.may[i]); upto.push(d.upto[i]); air.push(a); } for a in &mut air { a.nb.retain_mut(|b| { *b = to[*b as usize]; *b != u32::MAX }); } }
    // the columns of air, from the map's points outwards as far as water could come. In rounds: all that is asked of one column of cells in a round is found out together, and the columns side by side; what is found does not depend on who was first
    #[derive(Clone, Copy)] struct Bit { b: f32, r: f32, roof: bool, near: u32, off: f32 } struct Want { from: u32, k: u32, lo: f32, hi: f32, /// a first place in it: at one of these heights
        or: [f32; 3], /// the column that asks, looked at higher up
        more: bool }
    let mut asks = 0usize; let mut looks = 0;
    /* which piece of air a place lies in, or how deep in the rock it is */ let find = |bits: &mut Vec<Bit>, k: usize, y: f32| -> Result<u32, f32> { if let Some(a) = bits.iter().position(|a| y > a.b && y < a.r) { return Ok(a as u32); } let p = mid(k, y); let d = fl.d(p); if d < 0.015 { return Err(d); } let b = fl.floor_from(p, d).map_or(-1e6, |g| g.y); let had = bits.iter().position(|a| (a.b - b).abs() < 0.05); let (near, off) = match had { Some(a) => (bits[a].near, bits[a].off), None => nearest(k, b) }; if near == u32::MAX { return Err(d); }
        /* no higher than water could matter: in a hall it is thirty metres up to the roof */ let up = (dew[near as usize].0.t.level - y).max(0.0) + 1.2; /* mostly there is nothing but air: that is seen soonest from above, where the ground is far */ let (mut t, mut shut) = (up, false); while t > (d * 0.7).max(0.02) { let e = fl.d(p + Vec3::Y * t); if e < 0.02 { shut = true; break; } t -= e * 0.75; } let r = if shut { fl.cast_from(p, Vec3::Y, up, d) } else { None }; let (r, roof) = (r.map_or(y + up, |g| g.y), r.is_some()); match had { /* known, but not looked at as high up as this */ Some(a) => { if r > bits[a].r { bits[a].r = r; bits[a].roof = roof; } Ok(a as u32) } None => { bits.push(Bit { b, r, roof, near, off }); Ok(bits.len() as u32 - 1) } } };
    let cell = |p: Vec3| -> Option<usize> { let (x, z) = ((p.x - lo.x) / WS, (p.z - lo.z) / WS); (x >= 0.0 && z >= 0.0 && x < n as f32 && z < n as f32).then(|| x as usize + n * z as usize) };
    let mut wants: Vec<Want> = vec![]; for d in own { let many = if d.s.w > 3.0 { 25 } else { 1 }; for q in 0..many { let t = (q % 8) as f32 / 8.0 * 6.283; let r = ((q + 7) / 8) as f32 / 3.5; let p = d.s.p + (d.s.ax * t.cos() * d.s.long + d.s.ax.cross(Vec3::Y) * t.sin()) * d.s.w * r; let Some(k) = cell(p) else { continue }; wants.push(Want { from: u32::MAX, k: k as u32, lo: 0.0, hi: 0.0, or: [d.t.level - 0.05, d.s.p.y + (0.5 * d.s.h).min(0.3), d.t.level + 0.2], more: false }); } }
    let sea = sea_in(seed, lo, hi); let level = |a: &Air| dew[a.near as usize].0.t.level; let mine = |a: &Air| { let d = &dew[a.near as usize]; d.1 || d.0.s.room && weigh(mid(a.k, 0.0), i, j) > 0.0 };
    if dams.is_some() { for (a, c) in air.iter().enumerate() { let l = may[a]; if !mine(c) || c.off > LIM || c.b >= l || c.b < -1e5 { continue; } let (x, z) = (c.k % n, c.k / n); for (ok, q) in [(x > 0, c.k.wrapping_sub(1)), (x + 1 < n, c.k + 1), (z > 0, c.k.wrapping_sub(n)), (z + 1 < n, c.k + n)] { if ok && built[q] { wants.push(Want { from: a as u32, k: q as u32, lo: c.b + 0.03, hi: c.r.min(l + 0.05), or: [0.0; 3], more: false }); } } } }
    struct Columns {
        air: Vec<Air>, col: Vec<Vec<u32>>, rock: Vec<Vec<(f32, f32)>>, wants: Vec<Want>, groups: Vec<std::ops::Range<usize>>,
    }
    let look = |c: &Columns, index: usize| {
        let (air, col, rock) = (&c.air, &c.col, &c.rock); /* how far the rock reaches where it was found: of the neighbours of a column each asks the same of it */ let mut solid: Vec<(f32, f32)> = vec![];
        let g = &c.wants[c.groups[index].clone()];
        let k = g[0].k as usize; let mut bits: Vec<Bit> = col[k].iter().map(|a| { let a = &air[*a as usize]; Bit { b: a.b, r: a.r, roof: a.roof, near: a.near, off: a.off } }).collect(); let mut ties: Vec<(u32, u32)> = vec![]; for w in g { if w.more { let b = air[w.from as usize].b; let q = bits.iter_mut().find(|q| q.b == b).unwrap(); if !q.roof && q.r < w.hi { let p = mid(k, (q.r - 0.03).max(b + 0.03)); let up = w.hi - p.y; match fl.cast(p, Vec3::Y, up) { Some(g) => { q.r = g.y.max(b + 0.02); q.roof = true; } None => q.r = w.hi } } continue; } if w.from == u32::MAX { for y in w.or { if find(&mut bits, k, y).is_ok() { break; } } continue; } /* every piece of air that it opens into, from its floor up to the water */ let mut h = w.lo; while h < w.hi { if let Some(s) = rock[k].iter().chain(&solid).find(|s| h >= s.0 && h < s.1) { h = s.1; continue; } match find(&mut bits, k, h) { Ok(o) => { if !ties.contains(&(w.from, o)) { ties.push((w.from, o)); } h = bits[o as usize].r.max(h) + 0.04; } Err(d) => { if d < -0.04 { solid.push((h + d, h - d)); } h += (-d).max(0.04) } } } }
        (k, bits, ties, solid)
    };
    // from the highest water down: how high it may stand in a column is what the map says there or what comes over from the next one. What falls in from above stands no higher than a metre over the ground. And up to which height it was looked at what a column opens into
    let mut next: Vec<u32> = vec![]; let mut again = 0; let (air, col, y, lost) = std::thread::scope(|scope| -> Result<_, Found> {
    let mut each = rounds(scope, &look);
    let mut groups = vec![];
    loop { loop {
        wants.sort_by_key(|w| w.k); asks += wants.len(); looks += 1;
        groups.clear();
        let mut start = 0;
        for g in wants.chunk_by(|a, b| a.k == b.k) {
            groups.push(start..start + g.len());
            start += g.len();
        }
        let count = groups.len();
        let (c, found) = each(Columns { air, col, rock, wants, groups }, count);
        Columns { air, col, rock, wants, groups } = c;
        let raise = |from: usize, o: usize, air: &[Air], may: &mut [f32], next: &mut Vec<u32>| { let (l, above) = (may[from], air[from].b); let b = air[o].b; let l = if above - b > STEP { l.min(b + 1.0) } else { l }; if l > may[o] && l > b { may[o] = l; next.push(o as u32); } };
        for (k, bits, ties, solid) in found { rock[k].extend(solid); for (i, q) in bits.iter().enumerate() { if let Some(a) = col[k].get(i) { let o = &mut air[*a as usize]; if q.r != o.r || q.roof != o.roof { o.r = q.r; o.roof = q.roof; next.push(*a); } } else { let a = air.len() as u32; air.push(Air { k, b: q.b, r: q.r, roof: q.roof, near: q.near, off: q.off, nb: vec![] }); col[k].push(a); may.push(level(&air[a as usize])); upto.push(f32::MIN); next.push(a); } } for (from, o) in ties { let o = col[k][o as usize]; if !air[from as usize].nb.contains(&o) { air[from as usize].nb.push(o); air[o as usize].nb.push(from); } raise(from as usize, o as usize, &air, &mut may, &mut next); } }
        wants.clear(); /* who stands higher now tells his neighbours, and looks at what he opens into up there */ while !next.is_empty() { next.sort_unstable(); next.dedup(); let now = std::mem::take(&mut next); for a in now { let a = a as usize; let c = &air[a]; let l = may[a]; if !mine(c) || c.off > LIM || c.b >= l || c.b < -1e5 { continue; } let nb = c.nb.clone(); for o in nb { raise(a, o as usize, &mut air, &mut may, &mut next); } let c = &air[a]; /* it only opens into others as far up as it is known to be air itself */ if !c.roof && c.r < l + 0.05 { wants.push(Want { from: a as u32, k: c.k as u32, lo: c.r, hi: l + 1.2, or: [0.0; 3], more: true }); } let top = c.r.min(l + 0.05); if top <= upto[a] { continue; } let from = (c.b + 0.03).max(upto[a]); upto[a] = top; let (x, z) = (c.k % n, c.k / n); for (ok, q) in [(x > 0, c.k.wrapping_sub(1)), (x + 1 < n, c.k + 1), (z > 0, c.k.wrapping_sub(n)), (z + 1 < n, c.k + n)] { if ok { wants.push(Want { from: a as u32, k: q as u32, lo: from, hi: top, or: [0.0; 3], more: false }); } } } }
        if wants.is_empty() { break; } }
    let t3 = t0.elapsed();
    // the least height at which water could run away from a column: out of reach, over the seam, or down the channel of a stream
    let nn = air.len(); /* the sea stands as it stands, and is a way out for all that comes to it */ let sea: Vec<Option<f32>> = air.iter().map(|a| sea(mid(a.k, 0.0), a.b, a.r)).collect(); let still = |t: &Tarn| high || t.flow < RUN; let lost: Vec<bool> = air.iter().map(|a| a.off > LIM || a.b < -1e5).collect(); let seam: Vec<bool> = air.iter().map(|a| !mine(a) || a.nb.iter().any(|b| { let b = &air[*b as usize]; !mine(b) && (a.b - b.b).abs() < STEP })).collect(); /* does it lie in the bed of its way, and not on a ledge straight above it? */ let inbed = |a: &Air, r: f32| a.off < r && level(a) > a.b - 0.3; let brim = |a: &Air| edge(&dew[a.near as usize].0, a.off, a.b);
    let mut rise = vec![f32::INFINITY; nn]; { let key = |v: f32| std::cmp::Reverse((v as f64 * 1e5) as i64); let mut q = std::collections::BinaryHeap::new(); for (a, c) in air.iter().enumerate() { let v = if let Some(s) = sea[a] { s } else if lost[a] { c.b } else if seam[a] { brim(c) } else if if still(&dew[c.near as usize].0.t) { level(c) > c.b } else { inbed(c, 0.3) } { /* and to where water stands lower than it: that is as good as a way out */ c.b.max(level(c)) } else { continue }; rise[a] = v; q.push((key(v), a)); } while let Some((e, a)) = q.pop() { if e != key(rise[a]) { continue; } for &b in &air[a].nb { let v = rise[a].max(air[b as usize].b); if v < rise[b as usize] { rise[b as usize] = v; q.push((key(v), b as usize)); } } } }
    let t4 = t0.elapsed(); if !high && dams.is_none() && dammed() { let d = dam_up(seed, &fl, &air, &rise, &dew, lo, n, &mine); if std::env::var("PROF").is_ok() { eprintln!("PROF dams {i} {j}: {} pieces, {} solids in {:.2?}", d.len(), d.iter().map(|d| d.prims.len()).sum::<usize>(), t0.elapsed() - t4); } if !d.is_empty() { return Err(Found { dams: d, air, rock, may: std::mem::take(&mut may), upto: std::mem::take(&mut upto) }); } }
    // where the height is known, and what runs settles between
    let mut y: Vec<f32> = vec![0.0; nn]; let mut free: Vec<u32> = vec![]; let mut hold = vec![0.0f32; nn]; let mut drink = vec![0.0f32; nn]; for (a, c) in air.iter().enumerate() { let d = &dew[c.near as usize].0; let l = d.t.level; if let Some(s) = sea[a] { y[a] = s; continue; } if lost[a] { y[a] = c.b; continue; } if seam[a] { y[a] = brim(c); continue; } /* no water can come here */ if may[a] <= c.b { y[a] = c.b; continue; } y[a] = l.max(c.b); if still(&d.t) && rise[a] >= l - 0.005 { continue; } free.push(a as u32); let p = flat(mid(c.k, 0.0) - d.s.p).length(); if inbed(c, 0.35) && p < d.half + 0.15 { hold[a] = (0.2f32.powf(5.0 / 3.0) / (ROUGH * 0.1)) * (WS / HOLD).powi(2); } let u = ((c.off - 0.5) / (LIM - 0.5)).max(0.0); /* only where the ground lets it go: a hollow holds what it has up to its lowest rim, however far from the way that is */ drink[a] = if c.b < rise[a] - 0.03 { 0.0 } else { DRINK * WS * WS * u * u }; /* to begin with as high as it may come at all */ y[a] = may[a].max(c.b); }
    if std::env::var("PROF").is_ok() { let t = std::time::Instant::now(); let mut s = 0.0; let mut m = 0; let mut c = 0; for a in air.iter().step_by(17) { for o in [0.1, 0.6, 1.1] { let p = mid(a.k, a.b + o); s += fl.d(p); m += fl.near(p).len(); c += 1; } } eprintln!("PROF rock {i} {j}: {c} looks, {:.2} us each, {} near on the average, deepest {:.1} ({s:.0})", t.elapsed().as_secs_f32() * 1e6 / c as f32, m / c.max(1), air.iter().enumerate().map(|(k, a)| may[k] - a.b).fold(0.0, f32::max)); }
    let (rounds, last) = even_out(&air, &free, &hold, &drink, &dew, &mut y);
    if std::env::var("PROF").is_ok() { eprintln!("PROF course {i} {j}{}: {:.0} m square, {} points, {} solids, {nn} columns of which {} free, each set {rounds:.1} times, to {last:.4}; rock {t1:.2?}, spread {:.2?} ({asks} looks in {looks} rounds), rise {:.2?}, settled {:.2?}", if high { " in flood" } else { "" }, n as f32 * WS, own_n, fl.ps.len(), free.len(), t3 - t1, t4 - t3, t0.elapsed() - t4); }
    /* what a fall fills may come to stand higher than that metre: then what lies beside it up there is looked for too, and all is settled once more, until no water stands higher than it was looked at */ for &a in &free { let a = a as usize; if y[a] > may[a] + 0.02 && y[a] > air[a].b + 0.02 { may[a] = y[a] + 0.10; next.push(a as u32); } } if next.is_empty() || again == 6 { if again > 0 && std::env::var("PROF").is_ok() { eprintln!("PROF AGAIN {i} {j}: {again} times, {} left", next.len()); } break Ok((air, col, y, lost)); } again += 1; }
    })?;
    let share = if high { shares(seed, &air, &y, &lost, lo, n, &|a| y[a] < level(&air[a]) - 0.02) } else { vec![] }; Ok(Some(Raw { lo, hi, n, fl, dew, air, col, y, lost, share, dams: dams.map_or(vec![], |d| d.dams) }))
}
/// How much of the whole rise of a flood the water makes in each column. The flood rises out of the water that is there: where some stands every day it begins at that height, and what is left to its highest stand is its share: much where the water backs up, little where it runs off over an edge. The ground it goes over takes part as the water does that comes over it
fn shares(seed: u32, air: &[Air], y: &[f32], lost: &[bool], lo: Vec3, n: usize, runs: &dyn Fn(usize) -> bool) -> Vec<f32> {
    let mut low: HashMap<(i32, i32), Vec<f32>> = HashMap::new(); let (ox, oz) = ((lo.x / WS).round() as i32, (lo.z / WS).round() as i32); { for (u, w) in squares_in(seed, lo - 1.0, vec3(lo.x + n as f32 * WS, y.iter().fold(lo.y, |a, y| a.max(*y)), lo.z + n as f32 * WS) + 1.0, false) { let o = raw(seed, u, w, false); let Some(o) = o.as_ref() else { continue }; let (dx, dz) = ((o.lo.x / WS).round() as i32 - ox, (o.lo.z / WS).round() as i32 - oz); for (a, c) in o.air.iter().enumerate() { let (x, z) = ((c.k % o.n) as i32, (c.k / o.n) as i32); if o.lost[a] || o.y[a] < c.b + FILM || x + dx < 0 || z + dz < 0 || x + dx >= n as i32 || z + dz >= n as i32 || home(o.dew[c.near as usize].0.seat(vec3(o.lo.x + (x as f32 + 0.5) * WS, 0.0, o.lo.z + (z as f32 + 0.5) * WS))) != (u, w) { continue; } low.entry((x + dx, z + dz)).or_default().push(o.y[a]); } } }
    let nn = air.len(); let mut share = vec![1.0f32; nn]; let mut known = vec![false; nn]; let mut go = std::collections::VecDeque::new(); for (a, c) in air.iter().enumerate() { if lost[a] { continue; } if let Some(l) = calm_at(&low, c, n, y[a]) { share[a] = ((y[a].max(l) - l) / SURGE).min(1.98); known[a] = true; go.push_back(a); } } let mut order = vec![]; while let Some(a) = go.pop_front() { for &b in &air[a].nb { let b = b as usize; if known[b] || lost[b] || y[b] < air[b].b + FILM { continue; } known[b] = true; share[b] = share[a]; order.push(b); go.push_back(b); } } for _ in 0..8 { for &a in &order { let (mut s, mut w) = (share[a], 1.0); for &b in &air[a].nb { let b = b as usize; if known[b] { s += share[b]; w += 1.0; } } share[a] = s / w; } } /* where none runs or stands every day, and the flood runs, it swells from the bare ground everywhere at once: a stream is no pool, that would come up from its deepest place */ for a in 0..nn { if !known[a] && !lost[a] && runs(a) && y[a] > air[a].b + FILM { share[a] = ((y[a] - air[a].b) / SURGE).min(1.98); } } share }
/// how high the everyday water stands in a column, if there is any
fn calm_at(low: &HashMap<(i32, i32), Vec<f32>>, c: &Air, n: usize, y: f32) -> Option<f32> { low.get(&((c.k % n) as i32, (c.k / n) as i32)).and_then(|v| v.iter().copied().filter(|l| *l > c.b - 0.05 && *l < c.r + 0.05).min_by(|p, q| (p + SURGE - y).abs().total_cmp(&(q + SURGE - y).abs()))) }
/// a linear system of columns, and which column of the next smaller one each belongs to
struct Bond { diag: Vec<f64>, row: Vec<u32>, to: Vec<(u32, f64)>, up: Vec<u32> }
impl Bond { fn r(&self, i: usize) -> &[(u32, f64)] { &self.to[self.row[i] as usize..self.row[i + 1] as usize] } }
/// the same system for ever fewer: each time two that hang together most become one, twice over (Notay 2010)
fn nested(a: Bond) -> Vec<Bond> { let mut v = vec![a]; loop { let a = v.last().unwrap(); let n = a.diag.len(); if n < 12 { break; } let mut up = vec![u32::MAX; n]; let mut k = 0u32; for i in 0..n { if up[i] != u32::MAX { continue; } let mut best = (0.02 * a.diag[i], usize::MAX); for (j, q) in a.r(i) { if up[*j as usize] == u32::MAX && *j as usize != i && -q > best.0 { best = (-q, *j as usize); } } up[i] = k; if best.1 != usize::MAX { up[best.1] = k; } k += 1; } if k as usize * 10 > n * 9 { break; }
    let k = k as usize; let mut of: Vec<[u32; 2]> = vec![[u32::MAX; 2]; k]; for i in 0..n { let o = &mut of[up[i] as usize]; if o[0] == u32::MAX { o[0] = i as u32; } else { o[1] = i as u32; } } let (mut diag, mut row, mut to) = (vec![0.0; k], vec![0u32; k + 1], Vec::<(u32, f64)>::with_capacity(a.to.len())); for (c, o) in of.iter().enumerate() { let s = to.len(); for &i in o { if i == u32::MAX { continue; } diag[c] += a.diag[i as usize]; for (j, q) in a.r(i as usize) { let e = up[*j as usize]; if e as usize == c { diag[c] += q; } else if let Some(t) = to[s..].iter_mut().find(|t| t.0 == e) { t.1 += q; } else { to.push((e, *q)); } } } diag[c] = diag[c].max(1e-12); row[c + 1] = to.len() as u32; }
    v.last_mut().unwrap().up = up; v.push(Bond { diag, row, to, up: vec![] }); } v }
/// a first guess at the solution: swept over once down and once up, and between the two mended with the solution of the smaller one
fn cycle(v: &[Bond], b: &[f64]) -> Vec<f64> { let a = &v[0]; let n = b.len(); let mut x = vec![0.0; n]; for _ in 0..if v.len() == 1 { 20 } else { 1 } { for i in 0..n { let mut s = b[i]; for (j, q) in a.r(i) { s -= q * x[*j as usize]; } x[i] = s / a.diag[i]; } } if v.len() == 1 { return x; }
    let m = v[1].diag.len(); for _ in 0..1 { let mut c = vec![0.0; m]; for i in 0..n { let mut s = b[i] - a.diag[i] * x[i]; for (j, q) in a.r(i) { s -= q * x[*j as usize]; } c[a.up[i] as usize] += s; } let mut e = cycle(&v[1..], &c); if v.len() % 2 == 0 && v.len() > 2 { /* twice at every other level */ let w = &v[1]; let d: Vec<f64> = (0..m).map(|i| c[i] - w.diag[i] * e[i] - w.r(i).iter().map(|(j, q)| q * e[*j as usize]).sum::<f64>()).collect(); for (e, d) in e.iter_mut().zip(cycle(&v[1..], &d)) { *e += d; } } for i in 0..n { x[i] += e[a.up[i] as usize]; } }
    for i in (0..n).rev() { let mut s = b[i]; for (j, q) in a.r(i) { s -= q * x[*j as usize]; } x[i] = s / a.diag[i]; } x }
/// Discharge through the common face of two columns, in cubic metres per second.
fn course_flux(v: f32, w: f32, top: f32, room: f32, edge: bool) -> f32 { let h = v.max(w) - top; if h <= 1e-5 { return 0.0; } if edge { /* over an edge: the law of a weir, less what stands against it from below */ let g = |y: f32| { let h = (y - top).max(0.0); h * h.sqrt() }; 1.7 * WS * (g(v) - g(w)) } else { /* along the bed: Manning. Under a roof there is no more room than that */ let h = h.min(room); let c = h.cbrt(); let d = v - w; h * c * c * d / (ROUGH * (d.abs() / WS).max(0.002).sqrt()) } }

/// What runs finds its height. The higher one column stands and the lower the next, the more goes over between them; so there is just one state in which out of every column as much goes as comes in (Ortega and Rheinboldt: an M-function). Two things lead there in turns.
/// Column by column: each is set to the one height that fits what its neighbours have now, and only those are looked at again whose neighbours have moved. That finds where water comes and where not, but a wide water has next to no resistance in itself and hangs on the map by little: it would take tens of thousands of rounds to rise as a whole, and every step would look as if it were at rest.
/// All at once (Newton): how much more would go over everywhere if each stood a little higher is a linear system; its solution says how far every column still is from its height. That is also what tells when it is done. It gets there in a few rounds from above, from water that stands too high everywhere (`y` as given), and hardly at all from dry ground.
/// Gives how often a column was set on the average, and how far (m) the farthest still was
fn even_out(air: &[Air], free: &[u32], hold: &[f32], drink: &[f32], dew: &[(Dew, bool)], y: &mut [f32]) -> (f32, f32) {
    struct Face { to: u32, top: f32, room: f32, edge: bool } if free.is_empty() { return (0.0, 0.0); } let m = free.len();
    let mut at = vec![(0u32, 0u32); air.len()]; let mut faces: Vec<Face> = vec![]; for &a in free { let c = &air[a as usize]; let s = faces.len() as u32; for &b in &c.nb { let o = &air[b as usize]; let top = c.b.max(o.b); faces.push(Face { to: b, top, room: { let r = |a: &Air| if a.roof { a.r } else { 1e3 }; (r(c).min(r(o)) - top).max(0.02) }, edge: top - c.b.min(o.b) > STEP }); } at[a as usize] = (s, faces.len() as u32); }
    /* all ground swallows a little: a puddle that nothing feeds would else have no height of its own */ let eps = 1e-5f32; let level = |a: usize| dew[air[a].near as usize].0.t.level;
    // what goes out of a column that stands at v into one at w
    let over = |v: f32, w: f32, f: &Face| course_flux(v, w, f.top, f.room, f.edge);
    // and how much more, if v, and if w, stood a metre higher. What runs goes with the root of the slope: its true rise at a point, half as much as k, sends a step just as far beyond the goal as it was before it, for ever; the whole k only gets half the way. Three quarters leave a third of the fault each time, near the goal and far from it
    let more = |v: f32, w: f32, f: &Face| -> (f64, f64) { let h = v.max(w) - f.top; if h <= 1e-5 { return (0.0, 0.0); } if f.edge { let g = |y: f32| 1.5 * (y - f.top).max(0.0).sqrt(); return ((1.7 * WS * g(v)) as f64, (-1.7 * WS * g(w)) as f64); } let full = h >= f.room; let h = h.min(f.room); let c = h.cbrt(); let d = v - w; let s = (d.abs() / WS).max(0.002).sqrt(); let k = h * c * c / (ROUGH * s); let by = if d.abs() / WS > 0.002 { 0.75 * k } else { k }; let up = if full { 0.0 } else { 5.0 / 3.0 * c * c * d / (ROUGH * s) }; ((by + up.max(0.0)) as f64, (-by + up.min(0.0)) as f64) };
    let mut no = vec![u32::MAX; air.len()]; for (i, a) in free.iter().enumerate() { no[*a as usize] = i as u32; } let of = |a: usize| &faces[at[a].0 as usize..at[a].1 as usize];
    let out = |a: usize, v: f32, y: &[f32]| hold[a] * (v - level(a)) + (drink[a] + eps) * (v - air[a].b) + of(a).iter().map(|f| over(v, y[f.to as usize], f)).sum::<f32>();
    let mut go: Vec<u32> = free.to_vec(); go.sort_by(|a, b| y[*b as usize].total_cmp(&y[*a as usize]).then(a.cmp(b))); let mut go: std::collections::VecDeque<u32> = go.into(); let mut waits = vec![false; air.len()]; for a in free { waits[*a as usize] = true; } let mut sets = 0usize; let mut last = 1e9f32; let mut rounds = 0; let mut its = 0; let mut sharp = false;
    for round in 0..40 { rounds = round;
        let mut most = m * if round == 0 { 2 } else { 1 }; while let Some(a) = go.pop_front() { let a = a as usize; waits[a] = false; sets += 1; let c = &air[a]; let fs = of(a); let out = |v: f32| out(a, v, y);
            let mut p = (c.b, out(c.b)); let v = if p.1 >= 0.0 { c.b } else { let top = fs.iter().map(|f| y[f.to as usize]).fold(if hold[a] > 0.0 { level(a) } else { c.b }, f32::max); let mut q = (top, out(top).max(0.0)); /* from where it stands now, mostly it is near by */ let was = y[a]; if was > p.0 && was < q.0 { let e = out(was); if e < 0.0 { p = (was, e); } else { q = (was, e); } let near = if e < 0.0 { was + 2e-3 } else { was - 2e-3 }; if near > p.0 && near < q.0 { let e = out(near); if e < 0.0 { p = (near, e); } else { q = (near, e); } } }
                let mut side = 0; for _ in 0..24 { if q.0 - p.0 < 4e-5 || q.1 <= 0.0 { break; } let m = if q.1 - p.1 > 1e-12 { (p.0 * q.1 - q.0 * p.1) / (q.1 - p.1) } else { (p.0 + q.0) * 0.5 }.clamp(p.0 + (q.0 - p.0) * 0.02, q.0 - (q.0 - p.0) * 0.02); let e = out(m); if e < 0.0 { p = (m, e); if side == -1 { q.1 *= 0.5; } side = -1; } else { q = (m, e); if side == 1 { p.1 *= 0.5; } side = 1; } } if q.1 <= 0.0 { q.0 } else { (p.0 + q.0) * 0.5 } };
            let by = (v - y[a]).abs(); y[a] = v; if by > 1e-4 { for f in fs { let b = f.to as usize; if no[b] != u32::MAX && !waits[b] { waits[b] = true; go.push_back(f.to); } } } most -= 1; if most == 0 { break; } }
        // all at once. Rows: the columns with water, or into which it wants to come
        let mut at_row = vec![u32::MAX; m]; let mut wet: Vec<u32> = vec![]; for (i, a) in free.iter().enumerate() { let a = *a as usize; if y[a] > air[a].b || out(a, y[a], y) < 0.0 { at_row[i] = wet.len() as u32; wet.push(i as u32); } } let all = m; let m = wet.len(); let (mut diag, mut rhs) = (vec![1.0f64; m], vec![0.0f64; m]); let mut row = vec![0u32; m + 1]; let mut to: Vec<(u32, f64)> = vec![];
        for (i, r) in wet.iter().enumerate() { let a = free[*r as usize] as usize; { let mut d = (hold[a] + drink[a] + eps) as f64; for f in of(a) { let (p, q) = more(y[a], y[f.to as usize], f); d += p; let j = no[f.to as usize]; if j != u32::MAX && at_row[j as usize] != u32::MAX && q != 0.0 { to.push((at_row[j as usize], q)); } } diag[i] = d.max(1e-9); rhs[i] = -out(a, y[a], y) as f64; } row[i + 1] = to.len() as u32; }
        let nets = nested(Bond { diag, row, to, up: vec![] }); let a0 = &nets[0]; let guess = |b: &[f64]| cycle(&nets, b);
        let times = |x: &[f64]| -> Vec<f64> { (0..m).map(|i| a0.diag[i] * x[i] + a0.r(i).iter().map(|(j, q)| q * x[*j as usize]).sum::<f64>()).collect() }; let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let mut x = vec![0.0f64; m]; { let mut e = rhs.clone(); let e0 = e.clone(); let (mut rho, mut al, mut om) = (1.0f64, 1.0f64, 1.0f64); let (mut v, mut p) = (vec![0.0; m], vec![0.0; m]); let want = dot(&e, &e) * if sharp { 1e-10 } else { 1e-4 }; if want > 0.0 { for _ in 0..400 { its += 1; let n = dot(&e0, &e); if n.abs() < 1e-300 { break; } let be = n / rho * al / om; rho = n; for i in 0..m { p[i] = e[i] + be * (p[i] - om * v[i]); } let ph = guess(&p); v = times(&ph); al = rho / dot(&e0, &v); let s: Vec<f64> = (0..m).map(|i| e[i] - al * v[i]).collect(); let sh = guess(&s); let t = times(&sh); let tt = dot(&t, &t); om = if tt > 0.0 { dot(&t, &s) / tt } else { 0.0 }; for i in 0..m { x[i] += al * ph[i] + om * sh[i]; e[i] = s[i] - om * t[i]; } if dot(&e, &e) < want || om == 0.0 { break; } } } }
        let x = { let mut v = vec![0.0f64; all]; for (x, i) in x.iter().zip(&wet) { v[*i as usize] = *x; } v }; let far = x.iter().fold(0.0f64, |a, b| a.max(b.abs())); if !far.is_finite() { for a in free { if !waits[*a as usize] { waits[*a as usize] = true; go.push_back(*a); } } continue; }
        /* down as far as it says, up only by steps: where it was dry it knows little */ for (i, a) in free.iter().enumerate() { let a = *a as usize; let v = (y[a] + x[i].min(0.2) as f32).max(air[a].b); let by = (v - y[a]).abs(); y[a] = v; if by > 1e-4 && !waits[a] { waits[a] = true; go.push_back(a as u32); } }
        /* every column that carries or would carry water has to lie within 2 mm; films thinner than that settle nothing */ let mut wrong = 0usize; for (i, a) in free.iter().enumerate() { let a = *a as usize; let v = x[i]; if v.abs() > 2e-3 && y[a] - air[a].b > 0.003 { wrong += 1; } } last = far as f32; if wrong == 0 { if sharp { break; } sharp = true; } }
    if std::env::var("PROF").is_ok() && (last > 2e-3 || rounds > 25) { eprintln!("PROF NOT AT REST: {m} columns, {rounds} rounds, {its} steps, {last:.5} off"); }
    (sets as f32 / m as f32, last)
}
/// water no deeper than this is a wet floor (m)
const FILM: f32 = 0.012;
static HOLES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Gas volume per square metre in metres, submerged fine bubbles and
/// larger ones near the surface. Power is rho*g*Q*lost_head. At an even
/// grade gravity pays for friction. Only the excess at a change of grade
/// or the normal speed stopped by a sill can drive air below the surface.
fn entrain(q: f32, loss: f32, depth: f32) -> f32 {
    // Below a hydraulic jump most of the lost head heats the water.
    let excess = (loss - 0.018).max(0.0);
    let jet = (2.1 * excess * excess / (excess + 0.11)).min(0.65);
    q * jet * ((depth - 0.009) * 24.0).clamp(0.0, 1.0)
}

/// The same face transports both sizes. Convert carried depths back to
/// concentrations before sending them through a smaller opening.
fn aerate(air: &[Air], y: &[f32], go: &[Vec2], wet: &[bool], n: usize) -> Vec<Vec2> {
    let mut from = vec![Vec::new(); y.len()];
    let mut rate = vec![0.0f32; y.len()];
    let mut source = vec![0.0f32; y.len()];
    let depth = |i: usize| (y[i] - air[i].b).max(0.001);
    for (i, a) in air.iter().enumerate() {
        if !wet[i] || a.roof && a.r <= y[i] { continue; }
        for &j in &a.nb {
            let j = j as usize;
            let b = &air[j];
            if !wet[j] || y[j] > y[i] || b.roof && b.r <= y[j] { continue; }
            let axis = vec2((b.k % n) as f32 - (a.k % n) as f32, (b.k / n) as f32 - (a.k / n) as f32);
            let head = y[i] - y[j];
            let h = y[i] - a.b.max(b.b);
            if h <= FILM { continue; }
            let v = go[i].dot(axis).max(0.0);
            let room = (a.r.min(b.r) - a.b.max(b.b)).max(0.02);
            let flux = course_flux(y[i], y[j], a.b.max(b.b), room, (a.b - b.b).abs() > STEP);
            let q = flux.max(v * h * WS) / (WS * WS);
            if q < 1e-5 { continue; }
            rate[i] += q / depth(i);
            from[j].push((i, q / depth(i)));
            let next = b.nb.iter().map(|k| *k as usize).find(|&k|
                wet[k] && air[k].k + a.k == 2 * b.k);
            let run = next.map_or(head, |k| (y[j] - y[k]).max(0.0));
            let stop = (v - go[j].dot(axis).max(0.0)).max(0.0);
            let loss = (head - run).max(0.0) + stop * stop / 19.62;
            source[j] += entrain(q, loss, depth(j));
        }
    }
    let mut gas = vec![Vec2::ZERO; y.len()];
    if !source.iter().any(|s| *s > 0.0) { return gas; }
    let mut last = gas.clone();
    // Bounded by the overlap of the courses. Solve steady advection,
    // escape from the top layer and rise from below, in seconds.
    for _ in 0..8 {
        std::mem::swap(&mut last, &mut gas);
        for i in 0..y.len() {
            if !wet[i] { continue; }
            let mut supply = vec2(0.64, 0.36) * source[i];
            for &(j, f) in &from[i] { supply += last[j] * f; }
            let rise = 0.16 / depth(i).clamp(0.025, 0.22);
            let fine = supply.x / (rate[i] + rise + 0.85);
            let coarse = (supply.y + fine * rise) / (rate[i] + 3.6);
            let limit = (depth(i) * 0.38).min(0.085);
            gas[i] = vec2(fine, coarse) * (limit / (fine + coarse).max(1e-6)).min(1.0);
        }
    }
    gas
}

fn solve(seed: u32, i: i32, j: i32, high: bool) -> Laid {
    let t0 = std::time::Instant::now(); let me = raw(seed, i, j, high); let Some(me) = me.as_ref() else { return Laid { v: vec![], mouths: vec![] } }; let Raw { lo, hi, n, fl, dew, air, col, lost, .. } = me; let (lo, hi, n) = (*lo, *hi, *n); let nn = air.len(); let mid = |k: usize, y: f32| vec3(lo.x + ((k % n) as f32 + 0.5) * WS, y, lo.z + ((k / n) as f32 + 0.5) * WS); let level = |a: &Air| dew[a.near as usize].0.t.level; let mine = |a: &Air| { let d = &dew[a.near as usize]; d.1 || d.0.s.room && weigh(mid(a.k, 0.0), i, j) > 0.0 }; let seat = |a: &Air| dew[a.near as usize].0.seat(mid(a.k, 0.0)); let still = |t: &Tarn| high || t.flow < RUN;
    // what the neighbours say of the same columns
    /* in one order whoever asks, so that both come to the same number to the last bit */ let mut sum: Vec<(f32, f32)> = vec![(0.0, 0.0); nn]; let mut part = vec![0.0f32; nn]; let of = |r: &Raw, a: usize| r.share.get(a).copied().unwrap_or(1.0); for v in -1..=1 { for u in -1..=1 { let (u, v) = (i + u, j + v); if (u, v) == (i, j) { for (a, c) in air.iter().enumerate() { let w = weigh(seat(c), i, j); sum[a].0 += me.y[a] * w; sum[a].1 += w; part[a] += of(me, a) * w; } continue; }
        if !air.iter().any(|c| weigh(seat(c), u, v) > 0.0) { continue; } let o = raw(seed, u, v, high); let Some(o) = o.as_ref() else { continue }; let (dx, dz) = (((lo.x - o.lo.x) / WS).round() as i32, ((lo.z - o.lo.z) / WS).round() as i32); for (a, c) in air.iter().enumerate() { let w = weigh(seat(c), u, v); if w <= 0.0 { continue; } let (x, z) = ((c.k % n) as i32 + dx, (c.k / n) as i32 + dz); if x < 0 || z < 0 || x >= o.n as i32 || z >= o.n as i32 { continue; } if let Some(b) = o.col[x as usize + o.n * z as usize].iter().find(|b| (o.air[**b as usize].b - c.b).abs() < 0.03).filter(|b| { /* what it says of a column that is not its own is only what it took for granted at its seam */ let c = &o.air[**b as usize]; let d = &o.dew[c.near as usize]; d.1 || d.0.s.room && weigh(vec3(o.lo.x + ((c.k % o.n) as f32 + 0.5) * WS, 0.0, o.lo.z + ((c.k / o.n) as f32 + 0.5) * WS), u, v) > 0.0 }) { sum[a].0 += o.y[*b as usize] * w; sum[a].1 += w; part[a] += of(o, *b as usize) * w; } } } }
    let mut y: Vec<f32> = sum.iter().zip(air).zip(&me.y).map(|((s, c), y)| if s.1 > 0.0 { s.0 / s.1 } else { *y }.max(c.b)).collect(); let ours = |a: &Air| home(seat(a)) == (i, j);
    /* how much of the whole rise of a flood the water makes here: over the everyday water what is left from that */ let mut share: Vec<f32> = (0..nn).map(|a| if sum[a].1 > 0.0 { part[a] / sum[a].1 } else { of(me, a) }).collect(); if high { let mut low: HashMap<(i32, i32), Vec<f32>> = HashMap::new(); let (ox, oz) = ((lo.x / WS).round() as i32, (lo.z / WS).round() as i32); for w in -1..=1 { for u in -1..=1 { for b in course(seed, i + u, j + w, false).v.iter().filter(|b| b.own) { let (x, z) = (b.x - ox, b.z - oz); if x >= 0 && z >= 0 && x < n as i32 && z < n as i32 { low.entry((x, z)).or_default().push(b.t.level); } } } } for (a, c) in air.iter().enumerate() { if lost[a] { continue; } if let Some(l) = calm_at(&low, c, n, y[a]) { y[a] = y[a].max(l); share[a] = ((y[a] - l) / SURGE).min(1.98); } } }
    if let Ok(q) = std::env::var("NODE") { for q in q.split(';') { let q: Vec<f32> = q.split(',').map(|v| v.parse().unwrap()).collect(); for (a, c) in air.iter().enumerate() { let p = mid(c.k, y[a]); if (p.x - q[0]).abs() < 0.3 && (p.z - q[2]).abs() < 0.3 && c.b < q[1] + 2.0 && c.r > q[1] - 2.0 { let d = &dew[c.near as usize]; eprintln!("NODE {} share {:.2} course {i} {j} at {:.2} {:.2}: air {:.2} to {:.2}, water {:.2} (by itself {:.2}), {:.2} m beyond map {:.2} (floor {:.2} w {:.1} flow {:.2}){}{}{} way at {:.1} next to {:?}", if high { "high" } else { "calm" }, share[a], p.x, p.z, c.b, c.r, y[a], me.y[a], c.off, d.0.t.level, d.0.s.p.y, d.0.s.w, d.0.t.flow, if mine(c) { "" } else { " BEYOND" }, if ours(c) { "" } else { " OTHER" }, if lost[a] { " LOST" } else { "" }, d.0.s.p, c.nb.iter().map(|b| { let e = &air[*b as usize]; let p = mid(e.k, 0.0); (p.x, p.z, e.b, y[*b as usize], share[*b as usize]) }).collect::<Vec<_>>()); } } } }
    // sheets: one height at a place in each, and no more than TALL from its lowest to its highest
    /* has it a surface there: a flood has one until it stands at the roof, not only if there is air left when it is at its highest. (Where another way runs over that roof, and the flood fills it too, both are one water from there on: `sheets` takes the lower) */ let shows = |a: usize| { let c = &air[a]; !c.roof || y[a] < c.r || high && y[a] - SURGE * share[a] < c.r };
    let deep = |a: usize| y[a] - air[a].b; let wet: Vec<bool> = (0..nn).map(|a| !lost[a] && deep(a) > FILM).collect(); let mut seen = vec![false; nn]; let mut bodies: Vec<(Col, Vec<u8>)> = vec![]; /* which column of air each cell of a sheet is */ let mut who: Vec<Vec<u32>> = vec![]; for s in 0..nn { if seen[s] || !wet[s] { continue; } seen[s] = true; let mut v = vec![s]; let mut i = 0; while i < v.len() { for &b in &air[v[i]].nb { let b = b as usize; if wet[b] && !seen[b] { seen[b] = true; v.push(b); } } i += 1; } /* a few cells that hang together with nothing are no water */ if v.len() < 6 { continue; }
        let mut left: std::collections::BTreeSet<usize> = v.iter().copied().collect(); while let Some(&s) = left.iter().next() { let mut sheet: Col = vec![None; n * n]; let mut far = vec![9u8; n * n]; let mut own = vec![u32::MAX; n * n]; let (mut l, mut h) = (y[s], y[s]); let mut go = std::collections::VecDeque::from([s]); left.remove(&s); let mut later = vec![]; while let Some(a) = go.pop_front() { let c = &air[a]; if h.max(y[a]) - l.min(y[a]) > TALL { later.push(a); continue; } /* the same water twice over one cell, in a drowned hollow and in the open above it: the surface is the open one's. Whoever was found first had it, and where that was the hollow the pool had a hole */ if sheet[c.k].is_some_and(|q| q.2 || !shows(a)) { later.push(a); continue; } if sheet[c.k].is_some() { later.push(own[c.k] as usize); } l = l.min(y[a]); h = h.max(y[a]); let d = &dew[c.near as usize].0; sheet[c.k] = Some((Tarn { level: y[a], ..d.t }, deep(a).max(0.02), shows(a))); own[c.k] = a as u32; for &b in &c.nb { let b = b as usize; if air[b].b < c.b - STEP && y[b] < c.b { far[c.k] = 1; if far[air[b].k] == 9 { far[air[b].k] = 0; } } else if left.contains(&b) && (y[b] - y[a]).abs() < 0.42 { left.remove(&b); go.push_back(b); } } } left.extend(later); bodies.push((sheet, far)); who.push(own); } }
    // The current: as the map has it in the middle of the way, slower where it is shallow and beside the way, and evened out between neighbours
    let mut go: Vec<Vec2> = air.iter().enumerate().map(|(a, c)| { if !wet[a] { return Vec2::ZERO; } let d = &dew[c.near as usize].0; let v = d.go * ((y[a] - c.b) / (d.t.level - d.s.p.y).max(0.05)).clamp(0.0, 1.3).cbrt().powi(2) * (1.0 - ((c.off - 0.3) / 2.0).clamp(0.0, 1.0)); vec2(v.x, v.z) }).collect(); for _ in 0..6 { let was = go.clone(); for a in 0..nn { if !wet[a] || !mine(&air[a]) { continue; } let (mut s, mut n) = (was[a] * 2.0, 2.0); for &b in &air[a].nb { if wet[b as usize] { s += was[b as usize]; n += 1.0; } } go[a] = s / n; } }
    let bubbles = aerate(air, &y, &go, &wet, n);
    // where it comes from and where it goes
    let mut ends = if high { spills(seed, &air, &y, &share, &wet, lo, n, &|a| ours(&air[a]) && shows(a), fl) } else { vec![] }; if !high { /* water that has come into the next square is the next course's affair. The heights are the same there, so water that goes downhill over the border can never come round in a ring, and every lowest place belongs to one course only */ let mut away: std::collections::HashSet<(usize, usize)> = Default::default(); /* and a film that has spread this far from its way is drunk by the ground as it goes: that is an end too, and needs no hole */ let mut drunk = away.clone(); /* and what has come to the sea has arrived */ let sea = sea_in(seed, lo, hi); for (b, w) in who.iter().enumerate() { for (k, a) in w.iter().enumerate().filter(|q| *q.1 != u32::MAX) { let a = *a as usize; let c = &air[a]; if !ours(c) || sea(mid(k, 0.0), c.b, c.r).is_some() { away.insert((b, k)); } if c.off > HOLD && deep(a) < 0.06 { drunk.insert((b, k)); #[cfg(test)] { let p = mid(k, y[a]); SEEPS.lock().unwrap().entry(((p.x / WS).floor() as i32, (p.z / WS).floor() as i32)).or_default().push(p.y); } } } } // The enclosed reach exchanges water with the aquifer at its blind end.
        // Its room end is an ordinary interior point, including across a seam.
        let mut springs = away.clone();
        for (b, sheet) in who.iter().enumerate() {
            for (k, &a) in sheet.iter().enumerate().filter(|(_, a)| **a != u32::MAX) {
                let d = &dew[air[a as usize].near as usize].0;
                if let Some(end) = d.boundary {
                    if end == Does::Sinks { drunk.insert((b,k)); }
                    if end == Does::Springs { springs.insert((b,k)); }
                }
            }
        }
        drunk.extend(&away); let goal = [drunk, springs]; ends = mouths(seed, &mut bodies, fl, lo, n, &goal); milks(&mut bodies, n); }
    let with: Option<Field> = { let v: Vec<Prim> = ends.iter().filter(|m| m.does != Does::Falls).flat_map(|m| m.made.prims.iter().filter(|p| p.op != Op::Paint as u32).copied()).collect(); if v.is_empty() { None } else { let mut all = fl.ps.clone(); all.extend(v); Some(Field::of(all, lo, hi)) } }; let raw = fl; let fl = with.as_ref().unwrap_or(fl);
    /* where it goes over an edge at one stand or another, there its surface sinks to the lip (`pond`) */ let lips: Vec<u8> = (0..nn).map(|a| { let c = &air[a]; if !wet[a] { return 0; } let at = |a: usize, r: f32| y[a] - if high { (SURGE - r) * share[a] } else { 0.0 }; c.nb.iter().fold(0, |m, b| { let b = *b as usize; let o = &air[b]; if o.b > c.b - 0.30 || !(0..=10).any(|k| { let r = k as f32 * SURGE / 10.0; at(a, r) > c.b + FILM && at(b, r).max(o.b) < c.b - 0.05 }) { return m; } let (x, z) = ((o.k % n) as i32 - (c.k % n) as i32, (o.k / n) as i32 - (c.k / n) as i32); m | match (x, z) { (1, _) => 1, (-1, _) => 2, (_, 1) => 4, _ => 8 } }) }).collect();
    /* where it runs down steeper than one in two and is not deep, the rock carries it: a film has no surface of its own, and drawn as one over cells of 25 cm it stood out of the rock in flat shards. So it has none there, and the rock is drawn streaming wet (`filmed` in shade.wgsl). The foot of a steep run is the pool's below it, whose surface comes up out of the rock as a flood rises, level at every stand; till then the rock streams there too. Halfway between the two it stood on edge */
    let under: Vec<Option<(f32, f32)>> = { let slope = |h: &dyn Fn(usize) -> f32| -> Vec<f32> { let mut s: Vec<f32> = (0..nn).map(|a| { if !wet[a] { return 0.0; } let c = &air[a]; let (mut x, mut z) = ((h(a), h(a), 0), (h(a), h(a), 0)); for b in c.nb.iter().map(|b| *b as usize).filter(|b| wet[*b]) { let o = air[b].k; let v = if o / n == c.k / n { &mut x } else { &mut z }; if o > c.k { v.0 = h(b); } else { v.1 = h(b); } v.2 += 1; } let g = |v: (f32, f32, i32)| (v.0 - v.1) / (WS * v.2.max(1) as f32); g(x).hypot(g(z)) }).collect();
            for _ in 0..2 { let was = s.clone(); for a in 0..nn { if !wet[a] { continue; } let (mut t, mut m) = (was[a] * 2.0, 2.0); for b in air[a].nb.iter().map(|b| *b as usize).filter(|b| wet[*b]) { t += was[b]; m += 1.0; } s[a] = t / m; } } s };
        let top = slope(&|a| y[a]); let low = |a: usize, r: f32| y[a] - (SURGE - r) * share[a]; let mut backs = vec![false; nn]; if high { for r in [0.0, 0.4, 0.8, 1.2] { for (a, s) in slope(&|a| low(a, r)).into_iter().enumerate() { let d = low(a, r) - air[a].b; backs[a] |= wet[a] && share[a] < 0.95 && s > 0.5 && d > -0.3 && d < 1.0; } } } /* how thick it lies on the rock is measured square to the slope: at a brink with a drop of a metre 35 cm of water straight down are a skin of 8 cm */ let thin = if high { 1.0 } else { 0.3 }; let round = |a: usize| air[a].nb.iter().map(|b| *b as usize).filter(|b| wet[*b]); let mut film: Vec<bool> = (0..nn).map(|a| { /* water that goes down nowhere is a pool, however steep it comes to it: the slope is taken over a few cells, and at the foot of a fall it reached into the pool and left a hole there */ if !wet[a] || round(a).all(|b| y[a] - y[b] < 0.03) { return false; } let edge = round(a).map(|b| (y[a] - y[b]) / WS).fold(0.0, f32::max); let s = top[a].max(if edge > 0.8 { edge } else { 0.0 }); s > 0.5 && deep(a) / 1f32.hypot(s) < thin }).collect();
        /* what is left are pools, and ledges in the steep run: one smaller than a square metre and no deeper than the film is a part of it */ let mut pool = vec![0usize; nn]; for a in 0..nn { if !wet[a] || film[a] || pool[a] > 0 { continue; } pool[a] = 1; let mut v = vec![a]; let mut k = 0; while k < v.len() { for b in round(v[k]) { if !film[b] && pool[b] == 0 && (y[b] - y[v[k]]).abs() < 0.2 { pool[b] = 1; v.push(b); } } k += 1; } let n = if v.iter().any(|a| deep(*a) >= thin) { 99 } else { v.len() }; for a in v { pool[a] = n; } } for a in 0..nn { if wet[a] && !film[a] && pool[a] < 16 && round(a).any(|b| film[b] && y[b] > y[a]) && round(a).any(|b| film[b] && y[b] < y[a]) { film[a] = true; } }
        /* and a pool goes on over its edge till its surface can step down on the rock: where the film began while the rock still lay deep under it, it ended in a wall. There it rises and falls with the pool */ let mut with: Vec<Option<f32>> = vec![None; nn]; let mut go: Vec<usize> = (0..nn).filter(|a| wet[*a] && !film[*a]).collect(); while let Some(a) = go.pop() { let on: Vec<usize> = round(a).filter(|b| film[*b] && (y[*b] - y[a]).abs() < 0.42 && y[a] - air[*b].b > 0.35).collect(); for b in on { film[b] = false; with[b] = Some(with[a].unwrap_or(if backs[a] { 1.0 } else { share[a] })); go.push(b); } }
         (0..nn).map(|a| if film[a] { let pool = air[a].nb.iter().map(|b| *b as usize).filter(|b| wet[*b] && !film[*b] && !backs[*b] && y[*b] < y[a]).min_by(|a, b| y[*a].total_cmp(&y[*b])); Some(match pool { Some(b) => (y[b], share[b]), None => (air[a].b - 0.08, 0.0) }) } else if let Some(s) = with[a] { Some((y[a], s)) } else if backs[a] { Some((y[a], 1.0)) } else { None }).collect() };
    /* what lies in the next square is its own affair: of a cell of a sheet its column of air says so, of one that was added at the shore the air next to that height, if there is any */ let other = |a: u32, k: usize, l: f32| if a != u32::MAX { !ours(&air[a as usize]) } else { let mut v = col[k].iter().map(|b| &air[*b as usize]).filter(|b| (b.b - l).abs() < 3.0).peekable(); v.peek().is_some() && v.all(|b| !ours(b)) };
    let round = |k: usize| RING.iter().filter_map(move |(dx, dz)| { let (a, b) = ((k % n) as i32 + dx, (k / n) as i32 + dz); (a >= 0 && b >= 0 && a < n as i32 && b < n as i32).then(|| a as usize + n * b as usize) }); let mut out: Vec<Bead> = vec![]; let (ox, oz) = ((lo.x / WS).round() as i32, (lo.z / WS).round() as i32);
    for (s, (mut col, _)) in bodies.into_iter().enumerate() { let who = &who[s]; let mut part: Vec<f32> = who.iter().map(|a| if *a == u32::MAX { 1.0 } else { share[*a as usize] }).collect(); let mut film: Vec<Option<(f32, f32)>> = who.iter().map(|a| if *a == u32::MAX { None } else { under[*a as usize] }).collect(); let was: Vec<bool> = col.iter().map(|c| c.is_some()).collect(); /* only what is wet and what lies beside it is looked at: a sheet is mostly far smaller than the square */ let mut act: Vec<usize> = (0..n * n).filter(|k| was[*k]).collect();
        // The slope above was measured before digging the spring bowls.
        // A column lowered by the cut now holds standing water, even
        // where the old bank carried only a film. Keep its discharge.
        if with.is_some() {
            for &k in &act {
                if film[k].is_none() { continue; }
                let Some((t, depth, true)) = &mut col[k] else { continue };
                let p = mid(k, t.level - FILM - 0.008);
                if !ends.iter().any(|m| m.does == Does::Springs &&
                    (m.p.y - t.level).abs() < 0.12 &&
                    m.pool.iter().any(|(c, r)| flat(p - *c).length() < *r)) { continue; }
                let Some(g) = fl.cast(p, Vec3::NEG_Y, 1.5) else { continue };
                if t.level - g.y > 0.10 && raw.d(g) < -0.025 {
                    *depth = t.level - g.y;
                    film[k] = None;
                }
            }
        }
        // how far the flood must have risen: up over the lowest ground on its way
        let mut need = vec![if high { f32::INFINITY } else { 0.0 }; n * n]; if high { let dry = |k: usize| col[k].filter(|q| q.2).map(|q| (SURGE - (q.1 + WS * 0.5) / part[k].max(0.05)).max(0.0)); let mut go = std::collections::BinaryHeap::new(); let key = |v: f32| std::cmp::Reverse((v * 1e4) as i32); for &k in &act { if dry(k).is_some_and(|d| d < 0.05) { need[k] = 0.0; go.push((key(0.0), k)); } } while let Some((c, k)) = go.pop() { if c != key(need[k]) { continue; } for q in [k.wrapping_sub(1), k + 1, k.wrapping_sub(n), k + n] { if q >= n * n { continue; } let Some(d) = dry(q) else { continue }; let v = d.max(need[k]); if v < need[q] - 1e-3 { need[q] = v; go.push((key(v), q)); } } } let low = need.clone(); let mut v: Vec<usize> = act.iter().flat_map(|k| round(*k)).chain(act.iter().copied()).collect(); v.sort_unstable(); v.dedup(); for k in v { for q in round(k) { need[k] = need[k].min(low[q]); } } }
        // The water was led over the rock as it was before its springs and holes were dug. What the digging has opened right beside a surface fills as high as that: else the surface ended in a straight line along the cells, and beyond it lay a dry floor lower than the water
        if with.is_some() { loop { let mut rim: Vec<usize> = act.iter().filter(|k| col[**k].is_some_and(|c| c.2)).flat_map(|k| round(*k)).filter(|k| col[*k].is_none()).collect(); rim.sort_unstable(); rim.dedup(); let more: Vec<(usize, Tarn, f32)> = rim.into_iter().filter_map(|k| { let t = round(k).filter_map(|q| col[q].filter(|c| c.2)).max_by(|a, b| a.0.level.total_cmp(&b.0.level))?.0; let p = mid(k, t.level - FILM - 0.008); if raw.d(p) > 0.0 || fl.d(p) <= 0.0 { return None; } let g = fl.cast(p, Vec3::NEG_Y, 1.5)?; Some((k, t, t.level - g.y)) }).collect(); if more.is_empty() { break; } for (k, t, d) in more { col[k] = Some((t, d, true)); act.push(k); } } }
        // three cells into the ground, that the surface reaches it everywhere: the fine shape of sand and rock is not known here. The first cell always; the others only where there is ground on all sides, or water would show behind a thin wall
        // Whether a column is wet was decided by its own height. The next cell may stand a few millimetres higher, and by that height the same skin
        // of water counted as neither water nor shore: a square hole in the middle of a pool. So the shore asks by the column's own height too.
        let skin = |k: usize, l: f32| me.col[k].iter().any(|a| { let a = *a as usize; !lost[a] && !wet[a] && l - y[a] < 0.03 && y[a] - l < FILM });
        // And a gap too narrow for the search that finds the columns of air (it asks for 15 mm all round, and looks every 40 mm) is rock for it: here too.
        let open = |k: usize, l: f32| { let h = l - FILM - 0.008; let d = fl.d(mid(k, h)); if HOLES.load(std::sync::atomic::Ordering::Relaxed) { return d > 0.0; } let known = me.col[k].iter().any(|a| { let a = &air[*a as usize]; h > a.b && h < a.r }); d > if known { 0.0 } else { 0.02 } && !skin(k, l) };
        for ring in 0..3 { let mut rim: Vec<usize> = act.iter().flat_map(|k| round(*k)).filter(|k| col[*k].is_none()).collect(); rim.sort_unstable(); rim.dedup(); let shore: Vec<(usize, Tarn, f32, f32, Option<(f32, f32)>)> = rim.into_iter().filter_map(|k| { let (v, p, f) = round(k).filter_map(|q| col[q].filter(|c| c.2).map(|c| (c, part[q], film[q]))).max_by(|a, b| a.0.0.level.total_cmp(&b.0.0.level))?; /* what is too thin to be counted as water is its shore */ if open(k, v.0.level) { return None; } if ring > 0 && round(k).any(|q| col[q].is_none() && open(q, v.0.level)) { return None; } /* beside a film as low as the lowest of it */ let f = f.and_then(|_| round(k).filter_map(|q| film[q]).min_by(|a, b| a.0.total_cmp(&b.0))); Some((k, v.0, if high { v.1 } else { 0.1 }, p, f)) }).collect(); for (k, t, d, p, f) in shore { col[k] = Some((t, d, true)); part[k] = p; film[k] = f; if high { need[k] = round(k).map(|q| need[q]).fold(f32::INFINITY, f32::min); } act.push(k); } }
        act.sort_unstable(); let drift = |k: usize| (who[k] != u32::MAX).then(|| go[who[k] as usize]);
        out.extend(act.iter().filter_map(|k| col[*k].map(|q| (*k, q)))/* where a spring or a hole has filled its pool over the border the cells are this course's own: the other does not know of them */ .filter(|(k, q)| who[*k] == u32::MAX && was[*k] || !other(who[*k], *k, q.0.level)).map(|(k, (t, d, open))| Bead { x: ox + (k % n) as i32, z: oz + (k / n) as i32, t, d, open, own: was[k], go: drift(k).or_else(|| round(k).find_map(drift)).unwrap_or_default(), need: need[k], share: part[k], lip: if who[k] != u32::MAX { lips[who[k] as usize] } else { 0 }, under: film[k], bubbles: if who[k] == u32::MAX { Vec2::ZERO } else { bubbles[who[k] as usize] }, sheet: s as u32 })); }
    /* every mouth in `ends` is this course's: it has been made from its own cells */ if std::env::var("LOST").is_ok() { for m in &ends { eprintln!("MOUTH course {i} {j}: {:?} {:.2}", m.does, m.p); } } if std::env::var("PROF").is_ok() { eprintln!("PROF course {i} {j} laid in {:.2?}", t0.elapsed()); } Laid { v: out, mouths: ends }
}
/// the squares whose water may touch an area
fn squares_in(seed: u32, lo: Vec3, hi: Vec3, high: bool) -> Vec<(i32, i32)> { let mut v: Vec<(i32, i32)> = vec![]; for d in dew_in(seed, lo, hi, high).iter() { if d.s.room { /* of a room only those near the area */ let m = LIM + 1.0; let (a, b) = (home(lo - m), home(hi + m)); v.extend(d.squares().into_iter().filter(|q| q.0 >= a.0 && q.0 <= b.0 && q.1 >= a.1 && q.1 <= b.1)); } else { v.push(home(d.s.p)); } } v.sort(); v.dedup(); v }
/// all courses whose water may touch an area
fn laid_in(seed: u32, lo: Vec3, hi: Vec3, high: bool) -> Vec<Arc<Laid>> { squares_in(seed, lo, hi, high).into_iter().map(|(i, j)| course(seed, i, j, high)).collect() }
#[cfg(test)] mod course_tests { use super::*;
    #[test]
    fn no_square_holes_in_a_pool() {
        HOLES.store(std::env::var("WAS").is_ok(), std::sync::atomic::Ordering::Relaxed);
        for seed in [7 | GAME, 18 | GAME] {
            let (mut holes, mut cells, mut first) = (0, 0, vec![]);
            // the water of one course can end where that of the next one lies: only what all of them leave out is a hole
            let mut all: HashMap<(i32, i32), Vec<f32>> = HashMap::new();
            for (i, j) in (-4..=4).flat_map(|i| (-4..=4).map(move |j| (i, j))) { for b in &course(seed, i, j, false).v { all.entry((b.x, b.z)).or_default().push(b.t.level); } }
            for (i, j) in (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))) {
                let l = course(seed, i, j, false);
                let at: HashMap<(i32, i32, u32), &Bead> = l.v.iter().map(|b| ((b.x, b.z, b.sheet), b)).collect();
                cells += at.len();
                let mut ask: std::collections::BTreeSet<(i32, i32, u32)> = Default::default();
                for b in l.v.iter().filter(|b| b.open) { if !at.contains_key(&(b.x + 1, b.z, b.sheet)) { ask.insert((b.x + 1, b.z, b.sheet)); } }
                for (x, z, s) in ask {
                    let side: Vec<f32> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|(u, v)| at.get(&(x + u, z + v, s)).filter(|b| b.open).map(|b| b.t.level)).collect();
                    if side.len() < 4 { continue; }
                    let (lo, hi) = side.iter().fold((9e9f32, -9e9f32), |m, v| (m.0.min(*v), m.1.max(*v)));
                    if hi - lo > 0.05 { continue; }
                    if all.get(&(x, z)).is_some_and(|v| v.iter().any(|l| (l - lo).abs() < 0.10)) { continue; }
                    let c = vec3((x as f32 + 0.5) * WS, lo - 0.005, (z as f32 + 0.5) * WS);
                    let f = rock_at(seed, c - 1.0, c + 1.0);
                    if f.d(c) > 0.0 { holes += 1; if first.len() < 9 { first.push((c, f.d(c))); } }
                }
            }
            println!("HOLES seed {}: {holes} in {cells} cells {first:.2?}", seed & !GAME);
            if !HOLES.load(std::sync::atomic::Ordering::Relaxed) { assert_eq!(holes, 0); }
        }
    }
    #[test]
    fn steep_courses_carry_air_and_keep_water() {
        for seed in [7u32, 18, 3] {
            let s = seed | GAME;
            let mut lots = vec![];
            for (net, r, k) in all_points(s, Vec3::ZERO, 310.0) {
                let run = &net.runs[r];
                if k == 0 || run.cave.is_some() || net.line[r][k].is_none() { continue; }
                let (a, b) = (run.pts[k - 1], run.pts[k]);
                let slope = steep(a.p, b.p).abs();
                if !(0.12..0.8).contains(&slope) || a.water.min(b.water) < 0.5 { continue; }
                lots.push((hash(&[seed, run.key, k as u32]), b.p, slope));
            }
            lots.sort_by_key(|v| v.0);
            let mut checked = 0;
            for (_, p, slope) in lots.into_iter().take(12) {
                let (x, z) = home(p);
                let water = course(s, x, z, false);
                let Some(b) = water.v.iter().filter(|b| b.own && b.open && b.bubbles.element_sum() > 0.0)
                    .min_by_key(|b| ((b.x as f32 * WS - p.x).hypot(b.z as f32 * WS - p.z) * 100.0) as i32) else { continue };
                let mut patch = vec![(0.5, 0.5, 0.0, 0.0); 81];
                for q in water.v.iter().filter(|q| q.own && q.sheet == b.sheet) {
                    let (i, j) = (q.x - b.x + 4, q.z - b.z + 4);
                    if (0..9).contains(&i) && (0..9).contains(&j) {
                        assert!(q.bubbles.is_finite() && q.bubbles.min_element() >= 0.0);
                        let top = q.t.level - b.t.level;
                        patch[(i + 9*j) as usize] = (top - q.d, top, q.go.x, q.go.y);
                    }
                }
                crate::flow::check_rapid_volume(&patch);
                // At this same grade and discharge an even chute stays
                // clear. Add a step. Only its foot and downstream can fizz.
                let mut y: Vec<_> = (0..14).map(|k| -(k as f32) * slope * WS).collect();
                let go = vec![vec2(b.go.length().max(0.4), 0.0); 14];
                let profile = |y: &[f32]| {
                    let a: Vec<_> = (0..14).map(|k| Air { k, b: y[k] - 0.09, r: 20.0, roof: false,
                        near: 0, off: 0.0, nb: [k as i32 - 1, k as i32 + 1].into_iter()
                            .filter(|i| (0..14).contains(i)).map(|i| i as u32).collect() }).collect();
                    aerate(&a, y, &go, &[true; 14], 14)
                };
                assert!(profile(&y).iter().all(|v| *v == Vec2::ZERO));
                for v in &mut y[5..] { *v -= 0.18; }
                let g = profile(&y);
                assert!(g[..5].iter().all(|v| *v == Vec2::ZERO));
                assert!(g[5].x > 0.0 && g[6].y > 0.0 && g[12].element_sum() < g[5].element_sum());
                assert_eq!(entrain(0.0, 0.3, 0.12), 0.0);
                assert_eq!(entrain(1.0, 0.3, 0.005), 0.0);
                println!("seed {seed}, slope {slope:.2}, air {:.1} mm at {:.2},{:.2},{:.2}",
                    b.bubbles.element_sum()*1000.0, b.x as f32 * WS, b.t.level, b.z as f32 * WS);
                checked += 1;
                if checked == 2 { break; }
            }
            assert!(checked > 0, "no steep course sampled for {seed}");
        }
    }

    /// A current only turns round where water joins it, leaves it or begins: along every way of the map, and between neighbouring cells of water. Over a region
    fn turns_of(seed: u32) { let s = seed | GAME; let (mut ways, mut bad) = (0, vec![]); for (i, j) in [(0, 0), (-1, 0), (-2, 1)] { let n = net(s, i, j); let mut inn: HashMap<(usize, usize), i32> = HashMap::new(); for (r, v) in n.runs.iter().enumerate() { ways += 1; for k in 0..v.pts.len() { let g = n.go[r][k]; if g.0.length() > 0.01 && g.1 == 0 { *inn.entry((r, k)).or_default() += 1; } }
            /* two streams of one way that run apart: each must have begun there */ for k in 1..v.pts.len() { let (a, b) = (n.go[r][k - 1], n.go[r][k]); if a.1 == -1 && b.1 == 1 && a.0.length() > 0.01 && b.0.length() > 0.01 && (n.stand[r][k].is_some() || n.stand[r][k - 1].is_some()) { bad.push(v.pts[k].p); } } } }
        println!("TURNS seed {seed}: {ways} ways, {} places in standing water where a current parts without a spring {:.0?}", bad.len(), &bad[..bad.len().min(8)]);
        let list: Vec<(i32, i32)> = (-6..6).flat_map(|z| (-6..6).map(move |x| (x, z))).collect(); let all: Mutex<HashMap<(i32, i32), Vec<(f32, Vec2, Vec3)>>> = Default::default(); let ends: Mutex<Vec<Vec3>> = Default::default(); many(list.len(), &|k| { let c = course(s, list[k].0, list[k].1, false); ends.lock().unwrap().extend(c.mouths.iter().map(|m| m.p)); let mut a = all.lock().unwrap(); for b in c.v.iter().filter(|b| b.own) { a.entry((b.x, b.z)).or_default().push((b.t.level, b.go, vec3(b.x as f32 * WS, b.t.level, b.z as f32 * WS))); } });
        let (all, ends) = (all.into_inner().unwrap(), ends.into_inner().unwrap()); let _ = ends; let (mut n, mut moving, mut turn, mut fast) = (0, 0, vec![], vec![]); for (k, v) in &all { for q in v { n += 1; if q.1.length() < 0.05 { continue; } moving += 1; fast.push(q.1.length()); for e in [(1, 0), (0, 1)] { for o in all.get(&(k.0 + e.0, k.1 + e.1)).into_iter().flatten() { if (o.0 - q.0).abs() < 0.3 && o.1.length() > 0.05 && o.1.dot(q.1) < 0.0 { turn.push(q.2); } } } } } fast.sort_by(f32::total_cmp); let f = |x: f32| fast.get((fast.len() as f32 * x) as usize).copied().unwrap_or(0.0); println!("  {n} cells, {moving} with a current (m/s: middle {:.2}, a tenth over {:.2}, most {:.2}), {} beside one that runs the other way {:.0?}", f(0.5), f(0.9), f(0.999), turn.len(), &turn[..turn.len().min(6)]); assert!(bad.is_empty()); assert!(turn.len() * 200 <= moving); }
    #[test] fn turns_7() { turns_of(7); } #[test] fn turns_18() { turns_of(18); } #[test] fn turns_3() { turns_of(3); }
    /// a row of columns over flat ground, held at one end only: all of it stands at the height of that end, though next to nothing goes over between them. And over rough ground, a stream held along its middle with ground that drinks: the balance of every column
    fn wide(n: usize, m: usize, floor: impl Fn(usize, usize) -> f32, held: impl Fn(usize, usize) -> f32, drinks: impl Fn(usize, usize) -> f32, y0: f32) -> (Vec<Air>, Vec<f32>, f32) { let r = Tarn { level: 1.0, murk: 0.0, flow: 1.0, ice: false }; let d = Dew { boundary: None, s: Seat { p: Vec3::ZERO, w: 1.0, h: 3.0, long: 1.0, ax: Vec3::X, wet: Some(r), room: false }, t: r, half: 0.5, end: false, go: Vec3::ZERO }; let dew = vec![(d, true)]; let air: Vec<Air> = (0..n * m).map(|i| { let (x, z) = (i % n, i / n); let mut nb = vec![]; if x > 0 { nb.push(i as u32 - 1); } if x + 1 < n { nb.push(i as u32 + 1); } if z > 0 { nb.push((i - n) as u32); } if z + 1 < m { nb.push((i + n) as u32); } Air { k: i, b: floor(x, z), r: 9.0, roof: false, near: 0, off: 0.0, nb } }).collect(); let hold: Vec<f32> = (0..n * m).map(|i| held(i % n, i / n) * (0.2f32.powf(5.0 / 3.0) / (ROUGH * 0.1)) * (WS / HOLD).powi(2)).collect(); let drink: Vec<f32> = (0..n * m).map(|i| drinks(i % n, i / n) * DRINK * WS * WS).collect(); let free: Vec<u32> = (0..(n * m) as u32).collect(); let mut y: Vec<f32> = air.iter().map(|a| a.b.max(y0)).collect(); if held(0, 0) > 0.0 { y[0] = 1.0; } let t = std::time::Instant::now(); let (sets, last) = even_out(&air, &free, &hold, &drink, &dew, &mut y); println!("{n} x {m}: each set {sets:.1} times, to {last:.5}, {:.1?}", t.elapsed()); (air, y, last) }
    #[test] fn wide_water_is_at_rest() { for (n, m) in [(2, 1), (6, 1), (60, 1), (40, 40)] { for y0 in [1.0, 1.4, 3.0] { let (_, y, last) = wide(n, m, |_, _| 0.0, |x, _| (x == 0) as u32 as f32, |_, _| 0.0, y0); let far = y.iter().map(|v| (v - 1.0).abs()).fold(0.0, f32::max); println!("  from {y0}: {far:.4} m off"); assert!(far < 0.01 && last < 2e-3); } }
        /* wherever it begins it comes to the same */ let g = |x: usize, z: usize| 0.35 * ((x as f32 * 0.7).sin() + (z as f32 * 0.45).cos()) + 0.02 * ((x as f32 - 30.0).abs()); let run = |y0: f32| wide(61, 90, g, |x, _| (x.abs_diff(30) < 2) as u32 as f32, |x, _| (((x as f32 - 30.0).abs() * WS - 0.5) / (LIM - 0.5)).clamp(0.0, 1.0).powi(2), y0); let (_, a, la) = run(3.0); let (_, b, lb) = run(1.6); let far = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max); println!("  rough ground from 3 m and from 1.6 m: {far:.4} m apart"); let mut w: Vec<usize> = (0..a.len()).collect(); w.sort_by(|i, j| (a[*j] - b[*j]).abs().total_cmp(&(a[*i] - b[*i]).abs())); for i in w.iter().take(12) { println!("    {} {}: floor {:.3}, {:.3} and {:.3}", i % 61, i / 61, g(i % 61, i / 61), a[*i], b[*i]); } assert!(far < 0.01 && la.max(lb) < 2e-3); }
    /// a deep hole under a brook, without a way out, and five hundred dry columns that have nothing to do with it: it fills to the brook's own height, however low one begins, and no number of dry ones hides that it is not full yet (found by Codex: it stopped 1.1 m too low)
    #[test] fn a_hole_fills_among_dry_ones() { for y0 in [-1.0, 3.0] { let (_, y, _) = wide(500, 1, |x, _| match x { 0 => 0.0, 1 | 2 => -2.0, _ => 5.0 + (x % 7) as f32 * 0.1 }, |x, _| (x == 0) as u32 as f32, |_, _| 0.0, y0); println!("  from {y0}: {:.3} {:.3} {:.3}", y[0], y[1], y[2]); assert!((y[0] - 1.0).abs() < 0.01 && (y[1] - y[0]).abs() < 0.01 && (y[2] - y[0]).abs() < 0.01); } }
    /// AT=x,z;.. SEED=n: the courses round these places, and how long each takes
    #[test] fn one() { let Ok(t) = std::env::var("AT") else { return }; let s = std::env::var("SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7u32) | GAME; for t in t.split(';') { let q: Vec<f32> = t.split(',').map(|x| x.parse().unwrap()).collect(); let c = vec3(q[0], 0.0, q[1]); let f = |v: f32| (v / REG).floor() as i32; for d in [-1.0f32, 1.0] { net_feats(s, f(c.x + d * 40.0), f(c.z)); net(s, f(c.x), f(c.z + d * 40.0)); }
        let t0 = std::time::Instant::now(); for l in laid_in(s, c - 24.0, c + 24.0, std::env::var("HIGH").is_ok()) { let (a, b) = l.v.iter().fold((1e9f32, -1e9f32), |a, b| (a.0.min(b.t.level), a.1.max(b.t.level))); println!("course: {} cells ({} open), {} sheets, {a:.2} to {b:.2}, mouths {:?}", l.v.len(), l.v.iter().filter(|b| b.open && b.own).count(), l.v.iter().map(|b| b.sheet + 1).max().unwrap_or(0), l.mouths.iter().map(|m| (m.does, m.p.round())).collect::<Vec<_>>()); } println!("{t}: {:.2?}", t0.elapsed()); } }
}
