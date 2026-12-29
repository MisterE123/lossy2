// What lies loose in the caves, and how it comes to lie. Part of caverns.rs.
// Nothing is put down by guess: a stone is a body with real faces; it is laid with one of them on the ground as it will really be (beds, relief and all that lies there already), and let down until the whole rim of that face is buried.

/// the true corners and faces of a broken block (Kind::Block and Kind::Box are boxes cut by planes; the same planes as in sdf.rs)
struct Shape { corners: Vec<Vec3>, faces: Vec<(Vec3, Vec<Vec3>, f32)>, mid: Vec3 }
fn shape(p: &Prim) -> Shape {
    let s = p.size;
    let out = if p.kind == 7 { p.round } else { 0.0 };
    let mut pl = vec![];
    let joint = p.par.z > 0.0 && p.par.y < 0.0;
    for (axis, mut a) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
        if joint && axis != 1 && (-p.par.y as u32 & 7) == 4 { continue; }
        if joint && axis == 2 { a = vec3(JOINT_ANGLE.cos(), 0.0, JOINT_ANGLE.sin()); }
        for k in [1.0, -1.0] { pl.push((a * k, s[axis] + out)); }
    }
    if p.kind == 7 { pl.extend(crate::sdf::cuts(p).map(|(n, h)| (n, h + out))); }
    let mut on: Vec<Vec<Vec3>> = vec![vec![]; pl.len()]; let mut corners: Vec<Vec3> = vec![]; for i in 0..pl.len() { for j in 0..i { for k in 0..j { let (a, b, c) = (pl[i], pl[j], pl[k]); let bc = b.0.cross(c.0); let det = a.0.dot(bc); if det.abs() < 1e-4 { continue; } let v = (bc * a.1 + c.0.cross(a.0) * b.1 + a.0.cross(b.0) * c.1) / det; if pl.iter().all(|q| q.0.dot(v) < q.1 + 1e-4) { for m in [i, j, k] { if !on[m].iter().any(|u| u.distance(v) < 1e-3) { on[m].push(v); } } if !corners.iter().any(|u| u.distance(v) < 1e-3) { corners.push(v); } } } } }
    let mid = corners.iter().copied().sum::<Vec3>() / corners.len().max(1) as f32; let mut faces = vec![]; for (q, mut v) in pl.iter().zip(on) { if v.len() < 3 { continue; } let c = v.iter().copied().sum::<Vec3>() / v.len() as f32; let u = (v[0] - c).normalize_or(Vec3::X); let w = q.0.cross(u); let ang = |p: &Vec3| (*p - c).dot(w).atan2((*p - c).dot(u)); v.sort_by(|a, b| ang(a).total_cmp(&ang(b))); let area = (0..v.len()).map(|i| (v[i] - c).cross(v[(i + 1) % v.len()] - c).length() * 0.5).sum(); faces.push((q.0, v, area)); }
    Shape { corners, faces, mid }
}
impl Shape {
    /// the face it would come to rest on: a large one, with the weight above it
    fn rest(&self, prefer: Option<Vec3>) -> Option<usize> { let mut best: Option<(f32, usize)> = None; for (i, (n, v, a)) in self.faces.iter().enumerate() { let foot = self.mid - *n * (self.mid - v[0]).dot(*n); let m = v.len(); let c = v.iter().copied().sum::<Vec3>() / m as f32; let stands = (0..m).all(|k| { let e = v[(k + 1) % m] - v[k]; let out = e.cross(*n); let out = if out.dot(c - v[k]) > 0.0 { -out } else { out }; (foot - v[k]).dot(out.normalize_or(Vec3::X)) < -0.02 * a.sqrt() }); if !stands { continue; } let w = *a * prefer.map(|d| 0.2 + n.dot(d).max(0.0)).unwrap_or(1.0); if best.map(|b| w > b.0).unwrap_or(true) { best = Some((w, i)); } } best.map(|b| b.1) }
    /// points round and across one face, no further than `step` apart along the rim
    fn sole(&self, f: usize, step: f32) -> Vec<Vec3> { let v = &self.faces[f].1; let m = v.len(); let c = v.iter().copied().sum::<Vec3>() / m as f32; let mut o = vec![c]; for i in 0..m { let (a, b) = (v[i], v[(i + 1) % m]); let k = ((a.distance(b) / step).ceil() as i32).clamp(1, 24); for j in 0..k { let p = a.lerp(b, j as f32 / k as f32); o.push(p); if j == 0 { o.push(p.lerp(c, 0.5)); } } } o }
}
fn jointed(n: u32) -> &'static Vec<u32> { static S: OnceLock<HashMap<u32, Vec<u32>>> = OnceLock::new(); &S.get_or_init(|| (2..=5).map(|n| { let mut v = vec![]; let mut s = 1u32; while v.len() < 90 { let z = |i: u32| ((hash(&[s, i * 3 + 1]) >> 8) as f32 / 16777216.0 * 2.0 - 1.0).abs(); if (0..n).all(|i| z(i) < 0.30) { v.push(s); } s += 1; } (n, v) }).collect())[&n.clamp(2, 5)] }
/// one heap of what fell from the roof: where, how wide, how high, how many large ones
#[derive(Clone, Copy, Debug)] struct Heap { c: Vec3, w: f32, h: f32, n: i32 }

/// how a stone lies: the widest gap under the rim of its lowest face, and how many points of it touch
fn stands(f: &Field, p: &Prim, not: &dyn Fn(usize) -> bool) -> (f32, i32) { let (g, t, _, _) = stands_at(f, p, not); (g, t) }
/// does it lie firmly? The first gap settles it
fn firm(f: &Field, p: &Prim, not: &dyn Fn(usize) -> bool) -> bool { let sh = shape(p); let q = Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w); let Some(down) = (0..sh.faces.len()).max_by(|x, y| { let k = |i: usize| -(q * sh.faces[i].0).y * sh.faces[i].2.powf(0.25); k(*x).total_cmp(&k(*y)) }) else { return false }; let mut touch = 0; for s in sh.sole(down, 0.08) { let d = f.but(p.pos + q * s, not); if d > 0.009 { return false; } if d <= 0.004 { touch += 1; } } touch >= 4 }
fn stands_at(f: &Field, p: &Prim, not: &dyn Fn(usize) -> bool) -> (f32, i32, Vec3, Vec3) { let sh = shape(p); let q = Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w); let Some(down) = (0..sh.faces.len()).max_by(|x, y| { let k = |i: usize| -(q * sh.faces[i].0).y * sh.faces[i].2.powf(0.25); k(*x).total_cmp(&k(*y)) }) else { return (9.0, 0, p.pos, Vec3::Y) }; let (mut gap, mut touch, mut at) = (0f32, 0, p.pos); for s in sh.sole(down, 0.08) { let w = p.pos + q * s; let d = f.but(w, not); if d <= 0.004 { touch += 1; } if d > gap { gap = d; at = w; } } (gap, touch, at, q * sh.faces[down].0) }

/// some point inside a solid (thin ones are hardly ever hit by chance)
fn within(p: &Prim, r: &mut Rng) -> Vec3 { if p.kind == 9 { return p.lo + (p.hi - p.lo) * vec3(r.f(), r.f(), r.f()); } let u = vec3(r.f(), r.f(), r.f()) * 2.0 - 1.0; let s = p.size; let l = match p.kind { 1 => u * s / u.length().max(1.0), 2 => { let t = u.y * 1.02; let w = (s.x + (p.par.x - s.x) * (t.clamp(-1.0, 1.0) * 0.5 + 0.5)) * 0.95; vec3(u.x * w, t.clamp(-1.0, 1.0) * s.y, u.z * w * (1.0 - u.x * u.x).sqrt()) } _ => u * s }; p.pos + Quat::from_xyzw(p.rot.x, p.rot.y, p.rot.z, p.rot.w) * l }

impl Dress {
    /// the ground right under a place, looked for from `up` above it; None if that is inside something
    fn under(&self, x: f32, z: f32, y: f32) -> Option<f32> { let o = vec3(x, y, z); let d0 = self.f.d(o); if d0 < 0.012 { return None; } self.f.floor_from(o, d0).map(|g| g.y) }
    /// Lay a body down at a place: which way round, turned by yaw, leaning by `lean` out of the lie of the ground (then it is that much deeper in it). `deep`: how much of its height may vanish. Gives its place and turn, or None if it cannot lie there without a gap.
    fn settle(&self, sh: &Shape, face: usize, at: Vec3, yaw: f32, lean: Vec3, deep: f32) -> Option<(Vec3, Quat)> {
        let n = sh.faces[face].0; let q0 = yawq(yaw) * Quat::from_rotation_arc(n, Vec3::NEG_Y); let ys: Vec<f32> = sh.corners.iter().map(|c| (q0 * *c).y).collect(); let (lo, hi) = (ys.iter().copied().fold(9e9, f32::min), ys.iter().copied().fold(-9e9, f32::max)); let tall = hi - lo; let size = sh.faces[face].2.sqrt(); let sole = sh.sole(face, (size * 0.2).clamp(0.02, 0.10)); let clear = tall * 0.6 + size * 0.35 + 0.08;
        let g0 = self.under(at.x, at.z, at.y + clear)?; let mut up = Vec3::Y; let mut y = g0; let mut q = q0; let mut g: Vec<(Vec3, f32)> = vec![];
        for round_ in 0..2 { g.clear(); /* to find the lie of the ground half of them will do */ for s in sole.iter().step_by(if round_ == 0 && sole.len() > 9 { 2 } else { 1 }) { let w = q * *s; let top = y + (-(up.x * w.x + up.z * w.z) / up.y).clamp(-size, size) + clear; g.push((w, self.under(at.x + w.x, at.z + w.z, top)?)); }
            if round_ == 1 { break; } // the plane that fits the ground there best
            let m = g.len() as f32; let (mut sx, mut sz, mut sy) = (0.0, 0.0, 0.0); for (w, h) in &g { sx += w.x; sz += w.z; sy += h; } let (cx, cz, cy) = (sx / m, sz / m, sy / m); let (mut xx, mut zz, mut xz, mut xy, mut zy) = (1e-6, 1e-6, 0.0, 0.0, 0.0); for (w, h) in &g { let (x, z, t) = (w.x - cx, w.z - cz, h - cy); xx += x * x; zz += z * z; xz += x * z; xy += x * t; zy += z * t; } let det = xx * zz - xz * xz; if det < 1e-9 { return None; } let (a, b) = ((xy * zz - zy * xz) / det, (zy * xx - xy * xz) / det); let fit = vec3(-a, 1.0, -b).normalize(); if fit.y < 0.78 { return None; } up = (fit + lean).normalize(); q = Quat::from_rotation_arc(Vec3::Y, up) * q0; y = cy - a * cx - b * cz; }
        // let it down until even the lowest ground under its rim is reached, and a little further
        let (mut low, mut high) = (9e9f32, -9e9f32); for (w, h) in &g { low = low.min(h - w.y); high = high.max(h - w.y); } let sink = if tall < 0.16 { (tall * 0.20).max(0.008) } else { (tall * 0.05).clamp(0.028, 0.07) }; let y = low - sink; if high - y > tall * deep + 0.012 { return None; }
        let pos = vec3(at.x, y, at.z); // no part of it may stand in another thing or in the wall
        for c in sh.corners.iter() { let w = pos + q * *c; let above = (w - pos - q * sh.faces[face].1[0]).dot(up); if above > tall * 0.35 && self.f.d(w) < -0.10 * size - 0.01 { return None; } }
        Some((pos, q))
    }
    /// The last word, when all is in its place: what grew must be joined to the rock, piece by piece, by more than a touch; a stone must have ground under the whole rim of its lowest face. What fails is taken away
    fn sure(&mut self) {
        let mut out = std::collections::HashSet::new(); let game = self.seed & GAME != 0; let mut last: Vec<Aabb> = vec![]; /* only what is this place's own can be taken away: the stones of the neighbours were looked at by them */ let name = |p: &Prim| (p.pos.to_array().map(f32::to_bits), p.seed); let own: std::collections::HashSet<_> = self.o.prims.iter().filter(|p| p.mat == BLOCK).map(name).collect(); let ours: Vec<usize> = (0..self.f.ps.len()).filter(|i| { let p = &self.f.ps[*i]; p.mat == BLOCK && p.layer == L_GROWN && p.op == 0 && (!game || own.contains(&name(p))) }).collect(); for round in 0..if game { 60 } else { 5 } { let mut more = vec![]; for &i in &ours { let p = &self.f.ps[i]; if game && round > 0 && !last.iter().any(|b| b.hits(p.lo, p.hi)) { continue; } if out.contains(&i) { continue; } if !firm(&self.f, p, &|k| k == i || out.contains(&k)) { more.push(i); } } if more.is_empty() { break; } last = more.iter().map(|i| Aabb { lo: self.f.ps[*i].lo, hi: self.f.ps[*i].hi }.grow(0.02)).collect(); out.extend(more); }
        let same = |a: &Prim, b: &Prim| a.pos == b.pos && a.size == b.size && a.seed == b.seed; let gone: Vec<Prim> = out.iter().map(|i| self.f.ps[*i]).collect(); self.o.prims.retain(|p| p.mat != BLOCK || !gone.iter().any(|g| same(g, p)));
        // A detailed cast and its stand-in leave together if the rock
        // under their anchor was just rejected. A set rooted in a flow
        // front can already be clear of the original wall.
        if !out.is_empty() && !self.ice && !self.lava {
            self.o.sets.retain(|s| {
                let p = s.pos;
                !gone.iter().any(|b| p.cmpge(b.lo).all() && p.cmple(b.hi).all()) ||
                    self.f.d(p) > 0.006 || self.f.but(p, &|k| out.contains(&k)) < 0.012
            });
        }
        let ps = &self.o.prims; let g: Vec<usize> = (0..ps.len()).filter(|i| ps[*i].op == 0 && ps[*i].mat != BLOCK && (matches!(ps[*i].mat, FLOW | DRIP | CURTAIN) || ps[*i].layer >= L_GROWN)).collect(); let own = Field::new(g.iter().map(|i| ps[*i]).collect()); let mut root: Vec<usize> = (0..g.len()).collect(); let mut held = vec![false; g.len()]; fn top(r: &[usize], mut i: usize) -> usize { while r[i] != i { i = r[i]; } i }
        for (i, p) in own.ps.iter().enumerate() {
            let mut dice = Rng::new(&[p.seed, i as u32, 88]);
            for _ in 0..40 {
                let w = within(p, &mut dice);
                if crate::sdf::prim(p, w) > 0.0 { continue; }
                if !held[i] && self.f.but(w, &|k| out.contains(&k) || self.f.ps[k].mat == FLOW && same(p, &self.f.ps[k])) < -0.001 { held[i] = true; }
                for &j in own.near(w) {
                    // A cell can hold a whole cascade. Only overlapping
                    // bounds need a distance test at this sample point.
                    let j = j as usize;
                    if i == j || held[i] && held[j] { continue; }
                    let other = &own.ps[j];
                    if w.cmplt(other.lo).any() || w.cmpgt(other.hi).any() { continue; }
                    if crate::sdf::prim(other, w) < 0.0 {
                        let (x, y) = (top(&root, i), top(&root, j));
                        root[x] = y;
                    }
                }
            }
        }
        let mut ok = vec![false; g.len()]; for i in 0..g.len() { if held[i] { ok[top(&root, i)] = true; } } let lost: std::collections::HashSet<usize> = (0..g.len()).filter(|i| !ok[top(&root, *i)]).map(|i| g[i]).collect(); let mut i = 0; self.o.prims.retain(|_| { i += 1; !lost.contains(&(i - 1)) });
    }
    /// is this bit of ground mine to furnish? Where a room and its ways overlap only one of them does it
    fn mine(&self, p: Vec3) -> bool { let mut own: Option<(u32, bool)> = None; for (c, r, h, key, me) in &self.rooms { if flat(*c - p).length() < *r && p.y > c.y - 4.0 && p.y < c.y + *h && own.map(|o| *key > o.0).unwrap_or(true) { own = Some((*key, *me)); } } if let Some(o) = own { return o.1; } if self.others.is_empty() { return true; } let mut best = (9e9f32, true); for (q, w, me) in &self.others { if (q.y - p.y).abs() > 3.0 { continue; } let d = flat(*q - p).length() - *w; if d < best.0 { best = (d, *me); } } best.1 }
    /// Settle the same clipped, joint-bounded hull the distance field uses.
    fn rock(&mut self, at: Vec3, s: f32, lean: f32) -> bool {
        if self.full(at) || !self.mine(at) { return false; }
        let roof = self.f.roof(at + Vec3::Y * 0.16).unwrap_or(at + Vec3::Y * 2.5);
        let family = if self.ice { ICE } else { self.family };
        let law = fall_source(&self.f.ps, at, roof, family, since(Some(&self.why), at));
        let mut p = law.fragment(self.r.u(), Vec3::ZERO, Q, s);
        let sh = shape(&p);
        let Some(face) = sh.rest(Some(Vec3::NEG_Y)) else { return false };
        for _ in 0..3 {
            let yaw = facing(J1) + self.r.about(0.0, if s < 0.14 { 0.58 } else { 0.035 });
            let l = self.r.dir2() * lean * self.r.f();
            let Some((pos, q)) = self.settle(&sh, face, at + self.r.dir2() * s * 0.4 * self.r.f(), yaw, l, 0.72) else { continue };
            p.pos = pos;
            p.rot = Vec4::from_array(q.to_array());
            self.both(p.fit());
            return true;
        }
        false
    }
    // On a bank without a roof fall the existing gravel is part of
    // the bed on which the seeps were planned. Preserve its actual
    // contact tests, including repeated attempts, on the shared dice.
    fn pebble(&mut self, at: Vec3, s: f32) -> bool {
        if !self.bank { return self.rock(at, s, 0.05); }
        if self.full(at) || !self.mine(at) { return false; }
        let h = vec3(s * self.r.range(0.9,1.4), s * self.r.range(0.4,0.75), s * self.r.range(0.7,1.05));
        let k = if self.r.chance(0.5) { 0.002 } else { h.y * 0.22 };
        let mut p = Prim::block(Vec3::ZERO, Q, h-k*0.7, self.r.int(4,7) as u32, self.r.u()%100_000, k);
        let sh = shape(&p);
        let Some(face) = sh.rest(None) else { return false };
        let Some((pos,q)) = self.settle(&sh, face, at, self.r.f()*6.28, Vec3::ZERO, 0.62) else { return false };
        p.pos = pos;
        p.rot = Vec4::from_array(q.to_array());
        self.both(p.mat(BLOCK).layer(L_GROWN).tag(if k>0.003 {1.0} else {0.0},s).fit());
        true
    }
    // A single leaf of wall litter, too small to have split into beds.
    fn bank_chip(&mut self, at: Vec3, s: f32, flat: f32) {
        if self.full(at) || !self.mine(at) { return; }
        let cuts = self.r.int(3,5) as u32;
        let v = jointed(cuts);
        let seed = v[self.r.u() as usize % v.len()];
        let half = vec3(s*self.r.range(0.85,1.35),s*flat,s*self.r.range(0.65,1.0));
        let round = (s*0.012).clamp(0.002,0.008);
        let sh = shape(&Prim::block(Vec3::ZERO,Q,half,cuts,seed,round));
        // The taper and offset of the next leaf precede the flip.
        self.r.range(0.78,0.95);
        self.r.dir2();
        let up = if self.r.chance(0.5) {Vec3::Y} else {Vec3::NEG_Y};
        let Some(face) = sh.rest(Some(up)) else {return};
        for _ in 0..3 {
            let yaw = self.r.f()*6.28;
            let lean = self.r.dir2()*0.10*self.r.f();
            let at = at+self.r.dir2()*s*0.4*self.r.f();
            let Some((pos,q)) = self.settle(&sh,face,at,yaw,lean,0.72) else {continue};
            let mut p = Prim::block(pos,q,half,cuts,seed,round).mat(BLOCK).layer(L_GROWN).blend(0.004);
            p.par.w = s;
            p.par.z = chips(half);
            self.both(p);
            break;
        }
    }
    /// what came down from the roof: the great slabs first, most of them at the foot; the smaller ones upon and between them; chips last, round the feet of the great
    fn heap(&mut self, h: Heap) { let game = self.seed & GAME != 0; /* n under 0: the pile brings its own blocks, only what rolled off and the small stuff is missing */ let own = h.n < 0; let h = Heap { n: h.n.abs(), ..h }; let many = if own { h.n + ((h.w * h.w * 0.6) as i32).min(60) } else if game { h.n + ((h.w * h.w * 1.7) as i32).min(190) } else { h.n }; let mut v: Vec<f32> = (0..many).map(|i| { let u = self.r.f(); if i >= h.n { return 0.20 * 7.0f32.powf(u * u) * (h.w / 6.0).clamp(0.6, 1.4); } (h.w * (0.05 + 0.20 * u * u * u)).clamp(0.16, if own { 0.8 } else { 2.3 }) }).collect(); v.sort_by(|a, b| b.total_cmp(a)); let mut feet = vec![]; for (i, s) in v.iter().enumerate() { let far = if i < v.len() / 4 { self.r.range(0.45, 1.05) } else { self.r.f().sqrt() * 1.1 }; let p = h.c + self.r.dir2() * h.w * far + Vec3::Y * (h.h + 0.4); if *s > if game { 0.5 } else { 0.3 } && !self.clear(p - Vec3::Y * h.h, if game { 0.3 } else { 0.55 } + s * 0.8) { continue; } let lean = if self.r.chance(0.3) { 0.28 } else { 0.08 }; let Some(g) = self.under(p.x, p.z, p.y) else { continue }; if self.rock(vec3(p.x, g, p.z), *s, lean) { feet.push((vec3(p.x, g, p.z), *s)); } } for (p, s) in feet { /* what splintered off when it struck lies round its foot, hundreds of plates and crumbs: a skirt of rubble */ if game && s > 0.40 && !self.ice { let o = self.r.dir2() * s * 0.25; let a = self.r.range(1.25, 1.75); let yaw = self.r.f() * 6.28; let thin = self.r.range(0.75, 1.0); let b = s * a * self.r.range(0.7, 0.95); /* it lies as the ground lies, and only where there is ground under all of it: laid level on the slope of a pile it stood out like a plate */ let c = p + o; let far = 0.78 * s * a; let hs: Vec<Option<f32>> = (0..8).map(|i| { let q = Vec2::from_angle(i as f32 * 0.7854) * far; self.under(c.x + q.x, c.z + q.y, c.y + 0.4 + 0.6 * s) }).collect(); let whole: Option<Vec<f32>> = hs.into_iter().collect(); let lies = whole.and_then(|h| { let sx = (h[0] - h[4]) / (2.0 * far); let sz = (h[2] - h[6]) / (2.0 * far); let m = h.iter().sum::<f32>() / 8.0; let off = (0..8).map(|i| { let q = Vec2::from_angle(i as f32 * 0.7854) * far; (h[i] - m - sx * q.x - sz * q.y).abs() }).fold(0.0f32, f32::max); (off < 0.07 + 0.05 * s && sx.hypot(sz) < 0.7 && (m - c.y).abs() < 0.35).then_some((m, vec3(-sx, 1.0, -sz).normalize())) }); if let Some((m, up)) = lies { self.both(Prim::ellipsoid(vec3(c.x, m - 0.05, c.z), Quat::from_rotation_arc(Vec3::Y, up) * yawq(yaw), vec3(s * a, 0.09 + 0.10 * s, b)).mat(RUBBLE).tag(1.0, thin).layer(L_GROWN).seed(s.to_bits()).blend(0.06)); } } for _ in 0..if game { (s * 3.0) as i32 + 2 } else { (s * 5.0) as i32 + 1 } { let q = p + self.r.dir2() * s * self.r.range(1.0, 1.7); let u = self.r.f(); if let Some(g) = self.under(q.x, q.z, q.y + s * 0.5 + 0.3) { self.pebble(vec3(q.x, g, q.z), 0.025 + 0.11 * u * u); } } } }
    fn fallen(&mut self, c: Vec3, spread: f32, n: i32, big: f32, small: f32, off: f32) { let mut v: Vec<f32> = (0..n).map(|_| { let u = self.r.f(); if self.bank { small * (big / small).powf(u * u) } else { small + (big - small) * (fall_size(u) - 0.12) / 0.88 } }).collect(); v.sort_by(|a, b| b.total_cmp(a)); for s in v { let p = c + self.r.dir2() * spread * self.r.f().sqrt(); if s > 0.17 && !self.clear(p, off + s * 1.25) { continue; } let Some(g) = self.under(p.x, p.z, p.y + 1.6) else { continue }; if (g - p.y).abs() > 3.5 { continue; } let at = vec3(p.x, g, p.z); let head = self.f.roof(at + Vec3::Y * 0.2).map(|r| r.y - g).unwrap_or(9.0); if head < s * 0.8 + 0.4 { continue; } if s < 0.13 { self.pebble(at, s); continue; } if self.bank && s <= 0.30 { self.bank_chip(at, s, self.r.range(0.16,0.5)); continue; } if self.rock(at, s, 0.10) && s > 0.35 { self.stones(at + self.r.dir2() * s * 1.2, 0.35, 4); } } }
    fn stones(&mut self, c: Vec3, spread: f32, n: i32) { for _ in 0..n { let p = c + self.r.dir2() * spread * self.r.f(); let u = self.r.f(); let s = 0.022 + 0.085 * u * u * u; let Some(g) = self.under(p.x, p.z, p.y + 0.7) else { continue }; if (g - c.y).abs() < 0.7 { self.pebble(vec3(p.x, g, p.z), s); } } }
}
