// The water of one fissure. Keep the same colour through changes of shape
// and level of detail. par.w is otherwise unused on these bodies. The integer
// fits exactly in an f32 (three sRGB sixes, wetness and age in the top six).
#[derive(Clone, Copy)]
struct Seep {
    tag: f32,
    stain: f32,
    live: bool,
    now: f32,
    past: f32,
    supply: f32,
}

fn seep(seed: u32, at: Vec3, marble: bool, now: f32, old: f32) -> Seep {
    // Two aquifers per neighbourhood, with local dilution along their edges.
    let p = flat(at);
    let k = (bell(p, 13.0, seed ^ 0x951) > 0.32) as u32;
    let basin = (p / 62.0).floor().as_ivec3();
    let mut r = Rng::new(&[seed, basin.x as u32, basin.z as u32, k, 0x93d]);
    let family = r.f();
    let milk = vec3(0.83, 0.81, 0.765);
    let dye = if family < 0.035 { vec3(0.16, 0.155, 0.15) }
        else if family < 0.22 { vec3(0.54, 0.31, 0.235) }
        else { vec3(0.62, 0.445, 0.25) };
    let load = if marble && family > 0.05 { r.range(0.0, 0.18) }
        else if family < 0.035 { 0.95 } else { 0.22 + r.f().powi(2) * 0.73 };
    let stain = (load + 0.10 * bell(p, 5.0, seed ^ 0x47b)).clamp(0.0, 1.0);
    let live = now >= old - 0.4 && now > -2.45;
    let age = ((old - now + 0.35) * 0.65).clamp(0.0, 1.0);
    let rgb = (milk.lerp(dye, stain) * (63.0 - 6.0 * age)).round().as_uvec3();
    let wet = if live { (1.0 + 6.0 * ((now + 2.5) * 0.58).clamp(0.0, 1.0)) as u32 } else { 0 };
    let tag = rgb.x | rgb.y << 6 | rgb.z << 12 | wet << 18 | ((age * 7.0) as u32) << 21;
    Seep { tag: tag as f32, stain, live, now, past: old.max(now), supply: ((old.max(now) + 2.9) / 1.9).clamp(0.0, 1.0) }
}

#[derive(Clone, Copy)]
struct Runlet {
    a: Vec3,
    b: Vec3,
    normal: Vec3,
    body: Prim,
}

impl Field {
    // Follow gravity in the tangent plane. Correct only along the last
    // normal. A sharp turn calls for a shorter step, never a new wall.
    fn downhill(&self, a: Vec3, n: Vec3, step: f32, spread: f32) -> Option<(Vec3, Vec3)> {
        if n.y < -0.92 || n.y > 0.97 { return None; }
        let down = (n * n.y - Vec3::Y).normalize_or_zero();
        let guess = a + (down + n.cross(down) * spread) * step;
        let mut b = guess;
        for _ in 0..4 {
            let d = self.d(b);
            if d.abs() < 0.004 { break; }
            if d.abs() > step * 0.61 { return None; }
            b -= n * d;
        }
        if b.y >= a.y - 0.012 || b.distance(guess) > step * 0.61 ||
            b.cmplt(self.lo + 0.07).any() || b.cmpgt(self.hi - 0.07).any() ||
            self.d(b).abs() > 0.016 { return None; }
        let m = self.n(b);
        (m.dot(n) > 0.44 && m.y > -0.93).then_some((b, m))
    }

    // Each sample is on the same overhang, with solid rock above
    // the embedded root and air below it. Stop at a saddle, a gap or
    // a bend that would send one fold back through an earlier one.
    fn curtain_run(&self, start: Vec3, mut n: Vec3, dip: Vec3, reach: f32, free: f32) -> Option<Vec<Vec3>> {
        let mut a = start;
        let mut path = Vec::with_capacity(16);
        let mut left = reach;
        for _ in 0..18 {
            if !(-0.973..-0.32).contains(&n.y) || self.d(a).abs() > 0.012 ||
                self.d(a + Vec3::Y * 0.060) > -0.009 || self.d(a - Vec3::Y * 0.046) < 0.006 { break; }
            path.push(a);
            if left < 0.065 { break; }
            let step = left.min(0.135);
            let down = (n * n.y - Vec3::Y).normalize();
            let mut b = a + down * step;
            for _ in 0..3 {
                let d = self.d(b);
                if d.abs() < 0.003 { break; }
                b -= n * d.clamp(-0.04, 0.04);
            }
            let delta = b - a;
            let run = flat(delta).length();
            if delta.dot(dip) < 0.58 * run || run < 0.026 || -delta.y < 0.22 * run ||
                -delta.y > 3.0 * run || start.y - b.y > 0.72 * free ||
                delta.length() > 1.18 * step || self.d(a.lerp(b, 0.5)).abs() > 0.014 ||
                b.cmplt(self.lo + 0.07).any() || b.cmpgt(self.hi - 0.07).any() { break; }
            left -= delta.length();
            a = b;
            n = self.n(a);
        }
        if path.len() < 3 || flat(*path.last()? - start).length() < 0.13 { return None; }
        Some(path)
    }

    fn runlet(&self, source: Vec3, a: Vec3, b: Vec3, n: Vec3, width: f32, depth: f32) -> Option<Runlet> {
        let axis = (b - a).normalize();
        let side = axis.cross(n).try_normalize()?;
        let out = side.cross(axis);
        let mid = (a + b) * 0.5;
        let back = self.d(mid);
        if back.abs() > depth * 0.86 { return None; }
        let mut w = width;
        // The whole rim lies on the rock, or the lobe stands out from a
        // curved wall like a plate. Narrower ones fit where wide ones do not.
        let long = a.distance(b) * 0.90;
        let fits = |w: f32| (0..10).all(|i| {
            let (x, y) = (i as f32 * std::f32::consts::TAU / 10.0).sin_cos();
            self.d(mid - out * back + side * (w * x) + axis * (long * y)) < depth * (0.10 + 0.24 * y.abs())
        });
        for _ in 0..7 {
            if fits(w) { break; }
            w *= 0.72;
        }
        if !fits(w) { return None; }
        let rot = Quat::from_mat3(&Mat3::from_cols(side, axis, out));
        let radii = vec3(w, a.distance(b) * 0.90, depth);
        let rise = (vec3(side.y, axis.y, out.y) * radii).length();
        // Keep the front proud of the wall. Shift the first lobe down
        // its tangent, so even its uppermost point lies below the inlet.
        let mut c = mid - out * (back + depth * 0.055);
        c += axis * ((c.y + rise + 0.003 - source.y).max(0.0) / (-axis.y).max(0.01));
        if c.y + rise > source.y || c.distance(mid) > depth + 0.55 * a.distance(b) ||
            self.d(c).abs() > depth * 0.69 || self.d(c - out * depth * 0.65) >= -0.002 { return None; }
        let body = Prim::ellipsoid(c, rot, radii).mat(FLOW).layer(L_GROWN).blend(depth * 0.49);
        Some(Runlet { a, b, normal: out, body })
    }
}

impl Dress {
    fn water(&self, p: Vec3) -> Seep {
        self.feeder.unwrap_or_else(|| seep(self.seed, p, self.base == 2.0, self.why[cause(b'N')], self.why[cause(b'q')]))
    }

    // A stream cut is carried into every overlapping feature's field.
    // Include the flooded bank above the ordinary low-water channel.
    fn scoured(&self, p: Vec3, radius: f32) -> bool {
        self.f.near(p).iter().any(|&i| {
            let bed = &self.f.ps[i as usize];
            bed.mat == COBBLE && bed.op == Op::Carve as u32 && bed.par.w <= -12.0 &&
                crate::sdf::prim(bed, p) < radius + 0.38
        })
    }

    // A drip leaves a seam in the roof. Each end must meet the local
    // surface. The thick end feeds the main pendant, the thin end a straw.
    fn seam(&mut self, t: Vec3, dir: Vec3, size: f32, free: f32) {
        if self.ice || self.lava || free < 0.18 { return; }
        let key = hash(&[self.seed, t.x.to_bits(), t.z.to_bits(), 0x519]);
        let mut r = Rng::new(&[key]);
        let wide = size.clamp(0.045, 0.19);
        for side in [-1.0, 1.0] {
            let p = t + dir * (side * r.range(1.7, 3.6) * wide) - Vec3::Y * 0.38;
            let Some(end) = self.f.cast(p, Vec3::Y, 0.74) else { continue };
            if self.f.d(t.lerp(end, 0.5)) > wide * 0.52 { continue; }
            let root = t + Vec3::Y * (wide * 0.18);
            self.add(Prim::rod(root, end, wide * 0.96, wide * 0.21)
                .mat(DRIP).layer(L_GROWN).seed(key).blend(wide * 0.68));
            if r.chance(0.56) {
                let h = r.range(0.07, 0.22) + wide * r.range(0.2, 1.4);
                self.add(Prim::rod(end + Vec3::Y * 0.04, end - Vec3::Y * h.min(free), wide * 0.31, 0.005)
                    .mat(DRIP).layer(L_GROWN).seed(key).blend(wide * 0.23));
            }
        }
    }

    fn curtain(&mut self, root: Vec3, axis: Vec3, free: f32, fed: f32) {
        if self.ice || self.lava || free < 0.44 || !self.few(root, 4) { return; }
        // Keep the room's stream independent of how many rivulets survive.
        let extent = self.r.f();
        let seed = self.r.u();
        let water = self.water(root);
        let mut r = Rng::new(&[seed, 0xc17]);
        let age = (self.why[cause(b'a')] / 120.0).clamp(0.0, 2.0).sqrt();
        let head = (fed * (0.45 + 0.55 * water.supply)).clamp(0.0, 1.35);
        let reach = (0.38 + (0.46 + 0.90 * extent) * head.sqrt()).min(free * 0.92);
        let mut w = self.why;
        for (c, value) in [(b'q', water.past), (b'N', water.now), (b'i', water.stain), (b'h', free)] {
            w[cause(c)] = value;
        }
        let why = ::forms::base::Why(w);
        let mut n = self.f.n(root);
        let mut start = root;
        // A level parting may leak at its shoulder. Search only along
        // that parting and never carry a sheet across its level span.
        if n.y < -0.97 {
            for sign in [1.0, -1.0] {
                let p = root + axis * (sign * 0.43) - Vec3::Y * 0.33;
                let Some(q) = self.f.cast(p, Vec3::Y, 0.62) else { continue };
                let m = self.f.n(q);
                if (-0.97..-0.34).contains(&m.y) { start = q; n = m; break; }
            }
        }
        if !(-0.97..-0.32).contains(&n.y) { return; }
        let dip = flat(-n).normalize();
        let side = dip.cross(Vec3::Y);
        let seasonal = w[cause(b'V')];
        let striped = water.stain > 0.32 && r.chance(0.035 + 0.10 * seasonal);
        let count = 1 + (r.f() < head * 0.93) as usize + (r.f() < head * 0.52) as usize;
        let depth = (0.10 + 0.58 * r.f().powf(1.85)) * (0.48 + age * head.sqrt())
            * (0.56 + 0.50 * w[cause(b'l')]);
        for j in 0..count {
            if !self.few(start, 4) { break; }
            let (a, m, share) = if j == 0 { (start, n, 1.0) } else {
                let offset = r.range(0.068, 0.205) * if j == 1 { 1.0 } else { -1.0 };
                let p = start + side * offset + n * 0.11;
                let Some(q) = self.f.cast(p, -n, 0.23) else { continue };
                let m = self.f.n(q);
                if m.dot(n) < 0.85 { continue; }
                (q, m, 0.22 + 0.65 * r.f().powi(2))
            };
            if !self.few(a, 4) { continue; }
            let limit = free + (a.y - root.y);
            let Some(path) = self.f.curtain_run(a, m, dip, reach * share.sqrt(), limit) else { continue };
            let end = *path.last().unwrap();
            let run = flat(end - a).length();
            let room = limit - (a.y - end.y);
            let deep = (depth * share).min(1.2 * run).min(0.72 * room);
            if deep < 0.046 { continue; }
            let name = if striped { "Bacon" }
                else if m.y > -0.76 && head > 0.67 && deep > 0.19 { "Furled drapery" }
                else if seasonal > 0.45 && r.chance(0.10) { "Ribbed drapery" }
                else { "Drapery" };
            let dir = flat(end - a).normalize();
            let rot = yawq((-dir.z).atan2(dir.x));
            let roof = path.iter().map(|p| rot.conjugate() * (*p - a)).collect();
            let mid = path[path.len() / 2] - Vec3::Y * (deep * 0.43);
            if std::env::var_os("TOLD").is_some() {
                eprintln!("grown {name} at {a:.3} to {end:.3} middle {mid:.3} depth {deep:.3} tag {}", water.tag);
            }
            let recipe = crate::casts::Recipe::curtain(name, why, seed, j as u32, roof, deep);
            // Keep the fissure's clock. Once grown, drops_in follows
            // this inlet to the tip on the finished cast.
            if !self.cold && water.live {
                if let Some(drop) = leaks(a, water.now, self.seed) {
                    if !self.o.drips.iter().any(|d| d.seed == drop.seed) { self.o.drips.push(drop); }
                }
            }
            let cell = (a * 0.5).floor().as_ivec3();
            *self.many.entry(cell.to_array()).or_default() += 1;
            self.o.sets.push(crate::plan::Set { tint: water.tag, r: recipe,
                pos: a, rot, scale: 1.0, mat: CURTAIN, until: vec![] });
            self.o.named.push((name.into(), mid, 0.5 * run.max(deep)));
        }
    }

    // Water emerging in the shoulder of a passage follows one parting.
    // Thread it through measured roof contacts, keeping each tooth plumb.
    fn drip_edge(&mut self, o: Vec3, dir: Vec3, head: f32, age: f32, free: f32, r: &mut Rng) {
        let Some(top) = self.f.roof(o) else { return };
        let (d0, d1) = (joint_at(top, 0), joint_at(top, 1));
        let ((d, n), axis) = if d0.0.abs() < d1.0.abs() { (d0, J1) } else { (d1, J2) };
        let start = o - flat(n) * d;
        let Some(t) = self.f.roof(start) else { return };
        if t.y - o.y > free || !self.mine(t) || !self.few(t, 3) { return; }
        let Some(g) = self.f.floor(start) else { return };
        let gap = t.y - g.y;
        let room = if self.clear(g, 0.90) { gap * 0.64 } else { gap - 2.02 };
        if room < 0.38 { return; }
        let size = head * (0.42 + age * 0.66);
        let key = r.u();
        let mut prev = t;
        let mut reach = 0.0;
        let count = 3 + (size * 3.0) as usize;
        for i in 0..count {
            let x = if i == 0 { t } else {
                reach += r.range(0.10, 0.34);
                let p = t + axis * reach * dir.dot(axis).signum() - Vec3::Y * 0.66;
                let Some(hit) = self.f.cast(p, Vec3::Y, 1.32) else { break };
                if hit.distance(prev) > 0.52 || self.f.d(prev.lerp(hit, 0.5)) > 0.025 { break; }
                self.add(Prim::rod(prev, hit, 0.052, 0.036).mat(DRIP).seed(key).layer(L_GROWN).blend(0.04));
                hit
            };
            let h = (r.range(0.10, 0.28) + size * r.f().powi(2) * 1.02).min(room + x.y - t.y);
            if h < 0.06 { break; }
            let radius = (h * r.range(0.06, 0.15)).clamp(0.019, 0.13);
            self.add(Prim::rod(x + Vec3::Y * 0.08, x - Vec3::Y * h, radius, 0.006)
                .mat(DRIP).layer(L_GROWN).seed(key).blend(radius * 0.69));
            prev = x;
        }
        if size > 0.40 && room > 0.60 {
            self.curtain(t, axis, room, size);
        }
    }

    // Follow a permeable bed along a passage. Adjacent outlets open
    // together where the past head and residence time were both large.
    // Test the banks before spending the local solid budget on roof drips.
    fn seep_beds(&mut self, e: &Piece) {
        if self.ice || self.lava || e.why.is_empty() { return; }
        let mut r = Rng::new(&[self.seed, e.key, 0x55d]);
        let len = e.len();
        let mut at = r.range(0.1, 1.5);
        let mut last_drip = -4.0;
        while at < len {
            let u = at / len;
            let (q, dir) = e.at(u);
            let i = (u * (e.why.len() - 1) as f32).round() as usize;
            let why = e.why[i];
            let water = seep(self.seed, q.p, self.base == 2.0, why[cause(b'N')], why[cause(b'q')]);
            let head = water.supply;
            let age = (why[cause(b'a')] / 120.0).clamp(0.0, 1.0).sqrt();
            let rich = (q.cover * 0.70 + head * (0.42 + 0.42 * age)).min(1.0);
            at += r.range(1.2, 2.4) * (1.55 - 0.65 * rich);
            let h = q.h - q.pile;
            if h < 0.95 || q.w < 0.64 || q.lake > h * 0.75 || head < 0.06 ||
                !e.has[i].iter().any(|f| forms().1[f.0 as usize].group <= 2) { continue; }
            let side = dir.cross(Vec3::Y);
            let old = std::mem::replace(&mut self.why, why);
            // An abandoned high stand leaves hangings along both margins
            // of the former way, even after the stream has cut down.
            if age > 0.84 && head > 0.75 && !water.live && q.cover > 0.12 && h > 2.2 {
                let prev = self.feeder.replace(water);
                let mut line = Rng::new(&[self.seed, e.key, u.to_bits(), 0x4cd]);
                for bank in [side, -side] {
                    let level = q.p + Vec3::Y * (q.pile + 0.43 * h);
                    self.drip_edge(level + bank * q.w * 0.48, dir, head, age, h, &mut line);
                    self.pour(level, bank, 0.55 * h);
                }
                self.feeder = prev;
            }
            if at - last_drip > 2.8 && h > 1.8 && r.chance(0.25 + 0.70 * rich) {
                let bank = if r.chance(0.5) { side } else { -side };
                let p = q.p + bank * q.w * r.range(0.36, 0.77) + Vec3::Y * (q.pile + 0.39 * h);
                let prev = self.feeder.replace(water);
                self.drip_edge(p, dir, head, age, h, &mut r);
                self.feeder = prev;
                last_drip = at;
            }
            for sign in [-1.0, 1.0] {
                let bank = side * sign;
                let band = bell(q.p + bank * q.w, 6.5, self.seed ^ 0x4c2);
                let wet = rich * (0.78 + 0.72 * band) * if self.base == 2.0 { 0.68 } else { 1.0 };
                if !r.chance(wet) { continue; }
                let high = h * (0.72 + 0.15 * band).clamp(0.52, 0.87);
                let o = q.p + Vec3::Y * (q.pile + high);
                let prev = self.feeder.replace(water);
                self.pour(o, bank, high);
                self.feeder = prev;
            }
            self.why = old;
        }
    }

    fn pour(&mut self, o: Vec3, dir: Vec3, high: f32) -> Option<(Vec3, Vec3)> {
        if self.ice || self.lava { return None; }
        let hit = self.f.cast(o, dir, 15.0)?;
        // Where no mapped feeder crosses this wall, use a leaking joint of
        // the exposed rock. Snap along the wall, never through the passage.
        let n = self.f.n(hit);
        if n.y.abs() > 0.88 { return None; }
        let tangent = n.cross(Vec3::Y).normalize();
        let source = if self.feeder.is_some() { hit } else {
            let offset = |i| { let (d, v) = joint_at(hit, i); -d / tangent.dot(v) };
            let x = [offset(0), offset(1)].into_iter().filter(|t| t.abs() < 1.4)
                .min_by(|a,b| a.abs().total_cmp(&b.abs()))?;
            self.f.cast(hit + tangent * x + n * 0.32, -n, 0.62)?
        };
        if !self.takes(source, 4) { return None; }
        if !self.clear(source, 0.36) { return None; }
        if self.o.named.iter().rev().take(30).any(|(name, p, _)| name == "Flowstone sheet" && source.distance_squared(*p) < 0.65) { return None; }
        let water = self.water(source);
        let key = hash(&[self.seed, source.x.to_bits(), source.y.to_bits(), source.z.to_bits()]);
        let mut r = Rng::new(&[key, 913]);
        let age = (self.why[cause(b'a')] / 125.0).clamp(0.0, 1.0).sqrt();
        let fed = (0.30 + 0.70 * water.supply) * (0.54 + 0.46 * age);
        let rich = high > 1.4 && r.chance(fed * if self.base == 2.0 { 0.47 } else { 1.28 });
        let width = if rich { r.range(0.69, 1.02) } else { r.range(0.20, 0.43) };
        let depth = if rich { 0.125 + 0.175 * fed } else { 0.050 + 0.083 * fed };
        let mut total = 0;
        let old = self.feeder.replace(water);
        let start = if source == hit { n } else { self.f.n(source) };
        let branches = if rich { 3 } else { 1 };
        for branch in 0..branches {
            let mut a = source;
            let mut normal = start;
            let fan = [0.0, -0.69, 0.69][branch];
            let length = (high * if rich { r.range(1.09, 1.55) } else { r.range(0.65, 1.28) }).min(11.0);
            let mut left = length;
            for i in 0..14 {
                let t = 1.0 - left / length;
                let spread = fan * (1.0 - t).powi(2) + r.about(0.0, 0.07);
                let w = width * (0.34 + 2.74 * t - 2.85 * t * t) * r.range(0.87, 1.13);
                let thick = depth * (0.92 - 0.49 * t) * if branch == 0 { 1.0 } else { 0.78 };
                let stride = left.min(if rich { 0.96 } else { 0.66 })
                    .min(if normal.y < -0.24 { 0.38 } else if i == 0 { 0.56 } else { 1.0 });
                if total >= 26 || (i > 0 && i % 4 == 0 && !self.takes(a, 3)) { break; }
                let next = [stride, stride * 0.45, stride * 0.20].into_iter().find_map(|step| {
                    let (b, m) = self.f.downhill(a, normal, step, spread)?;
                    // A short contact can carry a film or a lip, never
                    // a round mass wider than the ledge that fed it.
                    let run = a.distance(b);
                    let depth = thick.min(run * 0.42).min(w * 0.62);
                    let seg = self.f.runlet(source, a, b, normal + m, w.min(1.48 * run), depth)?;
                    Some((seg, m))
                });
                let Some((seg, m)) = next else { break };
                let b = seg.b;
                if self.scoured(b, seg.body.size.z) { break; }
                let lip = seg.normal.y < -0.38 || m.y < -0.50;
                if lip && !self.takes(b, 5) { break; }
                // Local +Y goes downstream and +Z faces the air. The
                // negative marker distinguishes runnels from pool deposits.
                self.add(seg.body.seed(key).tag(-10.0 - t, water.tag));
                total += 1;
                if lip {
                    let length = r.range(0.17, 0.38) + 0.48 * fed;
                    let root = seg.body.pos;
                    self.add(Prim::rod(root, root - Vec3::Y * length, 0.048 + 0.05 * fed, 0.008)
                        .mat(DRIP).layer(L_GROWN).seed(key).blend(0.04));
                    if branch == 0 && high > 1.2 && fed > 0.45 {
                        self.curtain(a, flat(b - a).normalize_or(tangent), high, fed);
                    }
                    if water.live && !self.cold {
                        if let Some(drop) = leaks(b, water.now, self.seed) { self.o.drips.push(drop); }
                    }
                    break;
                } else if !water.live && i > 0 && r.chance(0.14) && self.few(a, 3) {
                    let pos = seg.body.pos + seg.normal * (seg.body.size.z * 0.83);
                    self.grow("Evaporative popcorn", &[], pos, Quat::from_vec4(seg.body.rot), 0.46, self.o.prims.len());
                }
                left -= a.distance(b);
                a = b;
                normal = m;
                if normal.y > 0.78 {
                    if rich && branch == 0 && water.live && i >= 2 && fed > 0.55 && self.clear(a, 1.3) && !self.scoured(a, 1.3) {
                        self.gours(a, flat(b - seg.a).normalize_or(dir));
                    }
                    break;
                }
                if left < 0.11 { break; }
            }
        }
        self.feeder = old;
        if total == 0 { return None; }
        self.o.named.push(("Flowstone sheet".into(), source, width));
        Some((source, n))
    }
}

#[test]
fn sheets_follow_their_sources() {
    // Vary the wall, the dip and the height of the fissure independently.
    // Check the actual surviving solids, including their upper extremity.
    for seed in [7, 31, 109] {
        let mut r = Rng::new(&[seed, 0x831]);
        let (mut sheets, mut lips) = (0, 0);
        for _ in 0..80 {
            let c = r.dir2() * r.range(4.0, 30.0);
            let size = vec3(r.range(2.5, 5.0), r.range(3.5, 6.0), r.range(2.5, 5.0));
            let wall = Prim::ellipsoid(c, Q, size).mat(LIME).carve();
            let mut d = Dress {
                f: Field::new(vec![wall]), seed, r: Dice(std::cell::RefCell::new(Rng::new(&[seed, r.u()]))),
                o: Plan::default(), base: 0.0, ice: false, dry: false, cold: false, lava: false,
                keep: vec![], banks: vec![], others: vec![], rooms: vec![], jets: vec![],
                seen: Default::default(), many: Default::default(), why: [0.0; NC],
                feeder: Some(seep(seed, c, false, -1.7, -0.8)),
            };
            let y = r.range(-0.10, 0.92) * size.y;
            let Some((source, _)) = d.pour(c + Vec3::Y * y, r.dir2(), r.range(0.9, 4.0)) else { continue };
            // A detached lower-layer lobe cannot support itself or survive
            // simply because it would have been drawn before the pendants.
            d.o.prims.push(Prim::ellipsoid(c, Q, vec3(0.35, 0.42, 0.11))
                .mat(FLOW).layer(L_DUG));
            d.sure();
            assert!(!d.o.prims.iter().any(|p| p.pos == c && p.layer == L_DUG));
            for p in d.o.prims.iter().filter(|p| p.mat == FLOW) {
                let q = Quat::from_vec4(p.rot);
                let rise = ((q.conjugate() * Vec3::Y) * p.size).length();
                assert!(p.pos.y + rise <= source.y, "seed {seed}: sheet above fissure");
                assert!(d.f.d(p.pos - q * Vec3::Z * p.size.z * 0.65) < 0.0);
                sheets += 1;
                if (q * Vec3::Z).y < -0.38 {
                    lips += 1;
                    assert!(d.o.prims.iter().any(|v| v.mat == DRIP && v.seed == p.seed && v.par.w == p.par.w &&
                        v.pos.distance(p.pos) < 0.7), "seed {seed}: dry roof");
                }
            }
        }
        assert!(sheets > 20 && lips > 0, "seed {seed}: {sheets} sheets, {lips} lips");
    }
}

#[test]
fn curtains_need_a_continuous_sloping_roof() {
    // A level ceiling, an open shaft and a sloping ceiling whose support
    // ends at a second excavation. Check the grown voxels, not Set.pos.
    let seed = 31;
    let mut d = Dress {
        f: Field::new(vec![]), seed, r: Dice(std::cell::RefCell::new(Rng::new(&[seed]))),
        o: Plan::default(), base: 0.0, ice: false, dry: false, cold: false, lava: false,
        keep: vec![], banks: vec![], others: vec![], rooms: vec![], jets: vec![],
        seen: Default::default(), many: Default::default(), why: [0.0; NC],
        feeder: Some(seep(seed, Vec3::ZERO, false, -0.7, -0.7)),
    };
    d.why[cause(b'a')] = 120.0;
    d.why[cause(b'l')] = 1.0;
    let room = |angle: f32| {
        let rot = Quat::from_rotation_z(angle);
        Prim::cuboid(rot * Vec3::NEG_Y * 2.0, rot, vec3(3.0, 2.0, 3.0), 0.01).mat(COBBLE).carve()
    };
    d.f = Field::new(vec![room(0.0)]);
    d.curtain(Vec3::ZERO, Vec3::Z, 2.0, 1.0);
    assert!(d.o.sets.is_empty(), "no dip");
    let shaft = Prim::cuboid(Vec3::X * 1.54, Q, vec3(1.0, 3.0, 2.0), 0.01).mat(COBBLE).carve();
    d.f = Field::new(vec![room(-0.55), shaft]);
    d.curtain(Vec3::X * 1.54, Vec3::Z, 2.0, 1.0);
    assert!(d.o.sets.is_empty(), "no roof");
    d.curtain(Vec3::ZERO, Vec3::Z, 2.0, 1.0);
    assert!(!d.o.sets.is_empty());
    for set in &d.o.sets {
        assert_eq!(set.mat, CURTAIN);
        assert_eq!(set.tint, d.feeder.unwrap().tag);
        for level in [0, 2, 3] {
            let (cast, _) = (set.r.make)(level).expect("lost root");
            let [nx, ny, nz] = cast.n;
            let mut solid: Vec<_> = cast.d.iter().map(|v| *v < 0.0).collect();
            let mut stack = vec![];
            let mut contacts = 0;
            let mut exposed = 0;
            for x in 0..nx {
                let mut held = false;
                for z in 0..nz {
                    let Some(y) = (0..ny).rev().find(|&y| solid[cast.at(x,y,z)]) else { continue };
                    let p = set.pos + set.rot * cast.place(x,y,z);
                    assert!(p.x < 0.55, "crossed a roof break at {p}");
                    if d.f.d(p) < -0.008 {
                        held = true;
                        stack.push(cast.at(x,y,z));
                    }
                    if !held { continue; }
                    if (0..y).any(|j| solid[cast.at(x,j,z)] && d.f.d(set.pos + set.rot * cast.place(x,j,z)) > 0.02) {
                        exposed += 1;
                    }
                }
                contacts += held as usize;
            }
            assert!(contacts > nx / 2 && exposed > 0, "contacts {contacts}/{nx}, exposed {exposed}");
            while let Some(i) = stack.pop() {
                if !solid[i] { continue; }
                solid[i] = false;
                let (x, y, z) = (i % nx, i / nx % ny, i / (nx * ny));
                for (v, size, stride) in [(x,nx,1), (y,ny,nx), (z,nz,nx*ny)] {
                    if v > 0 && solid[i-stride] { stack.push(i-stride); }
                    if v+1 < size && solid[i+stride] { stack.push(i+stride); }
                }
            }
            assert!(!solid.contains(&true), "detached calcite at level {level}");
        }
    }
}
