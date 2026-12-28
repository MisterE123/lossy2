// The water of one fissure. Keep the same colour through changes of shape
// and level of detail. par.w is otherwise unused on these bodies. The integer
// fits exactly in an f32 (three sRGB sixes, wetness and age in the top six).
#[derive(Clone, Copy)]
struct Seep {
    tag: f32,
    stain: f32,
    live: bool,
    now: f32,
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
        else if family < 0.035 { 0.95 } else { r.f().powi(2) * 0.88 };
    let stain = (load + 0.10 * bell(p, 5.0, seed ^ 0x47b)).clamp(0.0, 1.0);
    let live = now >= old - 0.4 && now > -2.45;
    let age = ((old - now + 0.35) * 0.65).clamp(0.0, 1.0);
    let rgb = (milk.lerp(dye, stain) * (63.0 - 6.0 * age)).round().as_uvec3();
    let wet = if live { (1.0 + 6.0 * ((now + 2.5) * 0.58).clamp(0.0, 1.0)) as u32 } else { 0 };
    let tag = rgb.x | rgb.y << 6 | rgb.z << 12 | wet << 18 | ((age * 7.0) as u32) << 21;
    Seep { tag: tag as f32, stain, live, now, supply: ((old.max(now) + 2.9) / 1.9).clamp(0.0, 1.0) }
}

#[derive(Clone, Copy)]
struct Runlet {
    a: Vec3,
    b: Vec3,
    normal: Vec3,
    body: Prim,
}

impl Field {
    // Gravity projected on the tangent plane. Reattach in the local normal
    // direction only. Never bridge a recess by finding the next wall.
    fn downhill(&self, a: Vec3, n: Vec3, step: f32, spread: f32) -> Option<(Vec3, Vec3)> {
        if n.y < -0.86 || n.y > 0.975 { return None; }
        let down = (n * n.y - Vec3::Y).normalize_or_zero();
        let guess = a + (down + n.cross(down) * spread) * step;
        let reach = step * 0.38;
        let mut b = guess;
        for _ in 0..3 {
            let d = self.d(b);
            if d.abs() < 0.003 { break; }
            b -= n * d;
        }
        if b.y >= a.y - 0.012 || b.distance(guess) > reach ||
            b.cmplt(self.lo + 0.07).any() || b.cmpgt(self.hi - 0.07).any() ||
            self.d(b).abs() > 0.009 { return None; }
        let m = self.n(b);
        (m.dot(n) > 0.62 && m.y > -0.86).then_some((b, m))
    }

    fn runlet(&self, source: Vec3, a: Vec3, b: Vec3, n: Vec3, width: f32, depth: f32) -> Option<Runlet> {
        let axis = (b - a).normalize();
        let side = axis.cross(n).try_normalize()?;
        let out = side.cross(axis);
        let mid = (a + b) * 0.5;
        let back = self.d(mid);
        if back.abs() > depth * 0.58 || self.d(mid - out * depth * 0.65) >= -0.002 { return None; }
        // A broad tongue stays broad only where both shoulders have a back.
        let mut w = width;
        for _ in 0..3 {
            if [-0.72, 0.72].iter().all(|x| self.d(mid + side * (w * *x)) < depth * 0.58) { break; }
            w *= 0.6;
        }
        let rot = Quat::from_mat3(&Mat3::from_cols(side, axis, out));
        let radii = vec3(w, a.distance(b) * 0.74, depth);
        let rise = (vec3(side.y, axis.y, out.y) * radii).length();
        let mut c = mid - out * (back + depth * 0.12);
        c.y = c.y.min(source.y - rise - 0.002);
        if self.d(c).abs() > depth * 0.65 || self.d(c - out * depth * 0.65) >= -0.002 { return None; }
        let body = Prim::ellipsoid(c, rot, radii).mat(FLOW).layer(L_GROWN).blend(depth * 0.55);
        Some(Runlet { a, b, normal: out, body })
    }
}

impl Dress {
    fn water(&self, p: Vec3) -> Seep {
        self.feeder.unwrap_or_else(|| seep(self.seed, p, self.base == 2.0, self.why[cause(b'N')], self.why[cause(b'q')]))
    }

    fn pour(&mut self, o: Vec3, dir: Vec3, high: f32) -> Option<(Vec3, Vec3)> {
        if self.ice || self.lava { return None; }
        let hit = self.f.cast(o, dir, 9.0)?;
        // Where no mapped feeder crosses this wall, use a leaking joint of
        // the exposed rock. Snap along the wall, never through the passage.
        let n = self.f.n(hit);
        if n.y.abs() > 0.80 { return None; }
        let tangent = n.cross(Vec3::Y).normalize();
        let source = if self.feeder.is_some() { hit } else {
            let offset = |i| { let (d, v) = joint_at(hit, i); -d / tangent.dot(v) };
            let x = [offset(0), offset(1)].into_iter().filter(|t| t.abs() < 0.85)
                .min_by(|a,b| a.abs().total_cmp(&b.abs()))?;
            self.f.cast(hit + tangent * x + n * 0.32, -n, 0.62)?
        };
        if !self.takes(source, 18) || !self.clear(source, 0.55) { return None; }
        let water = self.water(source);
        let key = hash(&[self.seed, source.x.to_bits(), source.y.to_bits(), source.z.to_bits()]);
        let mut r = Rng::new(&[key, 913]);
        let rich = high > 2.0 && r.chance(water.supply.powi(2) * if self.base == 2.0 { 0.16 } else { 0.60 });
        let width = if rich { r.range(0.30, 0.56) } else { r.range(0.075, 0.23) };
        let depth = if rich { 0.155 } else { 0.034 + 0.044 * water.supply };
        let mut total = 0;
        let old = self.feeder.replace(water);
        for branch in 0..if rich { 3 } else { 1 } {
            let mut a = source;
            let mut normal = self.f.n(source);
            let steps = if rich { 8 } else { 5 };
            let stride = (high * r.range(0.58, 1.0) / steps as f32).clamp(0.13, 0.49);
            let fan = [0.0, -0.56, 0.56][branch];
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let spread = fan * (1.0 - t) + r.about(0.0, 0.07);
                let Some((b, m)) = self.f.downhill(a, normal, stride, spread) else { break };
                let w = width * (0.68 + 1.6 * t - 2.05 * t * t) * r.range(0.82, 1.13);
                let thick = depth * (1.0 - 0.63 * t);
                let Some(seg) = self.f.runlet(source, a, b, normal + m, w, thick) else { break };
                if total >= 18 || (i % 3 == 0 && !self.takes(b, 4)) { break; }
                self.add(seg.body.seed(key));
                total += 1;
                if seg.normal.y < -0.38 || m.y < -0.48 {
                    self.fringe(seg.a, seg.b, key);
                    self.hang(b, r.range(0.10, 0.39), 0.032);
                    if water.live && !self.cold {
                        if let Some(drop) = leaks(b, water.now, self.seed) { self.o.drips.push(drop); }
                    }
                    break;
                } else if !water.live && i > 0 && r.chance(0.23) && self.few(a, 3) {
                    let pos = seg.body.pos + seg.normal * (thick * 0.78);
                    self.grow("Evaporative popcorn", &[], pos, Quat::from_vec4(seg.body.rot), 0.42, self.o.prims.len());
                }
                a = b;
                normal = m;
                if normal.y > 0.80 {
                    if rich && branch == 0 && water.live && self.clear(a, 1.5) {
                        self.gours(a, flat(b - seg.a).normalize_or(dir));
                    }
                    break;
                }
            }
        }
        self.feeder = old;
        if total == 0 { return None; }
        self.o.named.push(("Flowstone sheet".into(), source, width));
        Some((source, n))
    }

    // A short folded curtain below the descending edge. Each fold starts
    // inside its own lip. The last one is the free drip.
    fn fringe(&mut self, a: Vec3, b: Vec3, key: u32) {
        let d = flat(b - a);
        if d.length() < 0.045 || !self.takes(a, 4) { return; }
        let turn = yawq(facing(d.normalize()));
        for i in 0..3 {
            let t = (i as f32 + 0.5) / 3.0;
            let root = a.lerp(b, t);
            let h = 0.06 + 0.10 * t + 0.035 * (key % 5) as f32;
            let q = turn * yawq(if i == 1 { -0.33 } else { 0.33 });
            self.add(Prim::ellipsoid(root - Vec3::Y * h * 0.65, q,
                vec3(0.011, h, d.length() * 0.25)).mat(CURTAIN).layer(L_GROWN).seed(key).blend(0.012));
        }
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
                    assert!(d.o.prims.iter().any(|v| v.mat == DRIP && v.par.w == p.par.w &&
                        v.pos.distance(p.pos) < 0.7), "seed {seed}: dry roof");
                }
            }
        }
        assert!(sheets > 20 && lips > 0, "seed {seed}: {sheets} sheets, {lips} lips");
    }
}
