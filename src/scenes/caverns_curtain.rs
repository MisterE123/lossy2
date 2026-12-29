// One fissure feeds a family of rims. The planner measures the attachment
// only. The cast workers grow the individual folds from that polyline.
impl Field {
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

}

impl Dress {
    // Follow the entire run, allowing for folds to swing out over the path.
    // Reserve the deepest front, teeth, pendant and a coarse cell at the tip.
    fn curtain_depth(&self, path: &[Vec3], depth: f32, floor: f32) -> f32 {
        let end = path.last().unwrap().y;
        let mut bottom = floor + 0.10;
        for &p in path {
            let foot = vec3(p.x, floor, p.z);
            if self.clear(foot, 1.32) { continue; }
            let mut ground = floor;
            for &(q, _, _) in &self.others {
                if (q.y - floor).abs() < 2.6 && flat(q - p).length_squared() < 1.32 * 1.32 {
                    ground = ground.max(q.y);
                }
            }
            if let Some(g) = self.f.floor(p - Vec3::Y * 0.06) { ground = ground.max(g.y); }
            bottom = bottom.max(ground + 2.10);
        }
        depth.min((end - bottom - 0.055) / 1.34)
    }

    fn curtain(&mut self, root: Vec3, axis: Vec3, free: f32, fed: f32, water: [f32; 2], seed: u32) {
        if self.ice || free < 0.44 || !self.few(root, 5) { return; }
        let mut r = Rng::new(&[seed, 0xc17]);
        let head = fed.clamp(0.0, 1.35);
        let reach = (0.34 + r.range(0.38, 1.15) * head.sqrt()).min(free * 0.92);
        let mut n = self.f.n(root);
        let mut start = root;
        // A level parting can leak at its shoulder, never across the flat.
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
        let count = 1 + (r.f() < head * 0.93) as usize + (r.f() < head * 0.52) as usize;
        let depth = (0.12 + 0.63 * r.f().powf(2.15)) * self.deposition(head);
        for j in 0..count {
            let (a, m, share) = if j == 0 { (start, n, 1.0) } else {
                let offset = r.range(0.068, 0.205) * if j == 1 { 1.0 } else { -1.0 };
                let p = start + side * offset + n * 0.11;
                let Some(q) = self.f.cast(p, -n, 0.23) else { continue };
                let m = self.f.n(q);
                if m.dot(n) < 0.85 { continue; }
                (q, m, 0.24 + 0.66 * r.f().powi(2))
            };
            let limit = free + (a.y - root.y);
            let Some(path) = self.f.curtain_run(a, m, dip, reach * share.sqrt(), limit) else { continue };
            self.rim(&path, depth * share, root.y - free, water, seed, j as u32);
        }
    }

    fn deposition(&self, head: f32) -> f32 {
        let age = (self.why[cause(b'a')] / 120.0).clamp(0.0, 2.0).sqrt();
        (0.48 + age * head.sqrt()) * (0.56 + 0.50 * self.why[cause(b'l')])
    }

    // A tongue of the pour is an ellipsoid. Trace its lower shoulder
    // towards the keel in its own coordinates. Only use a tongue whose
    // centre is embedded in the wall, with air below the lip.
    fn lip_curtain(&mut self, tongue: Prim, floor: f32, water: [f32; 2]) {
        if self.f.d(tongue.pos) > -0.012 { return; }
        let rot = Quat::from_vec4(tongue.rot);
        let mut r = Rng::new(&[tongue.seed, 573]);
        let side = if r.chance(0.5) { 1.0 } else { -1.0 };
        let front = r.range(0.53, 0.82);
        let radius = (1.0 - front * front).sqrt();
        let mut path = Vec::new();
        for i in 0..9 {
            let angle = 1.04 - 0.094 * i as f32;
            let p = tongue.pos + rot * (tongue.size * vec3(side * radius * angle.sin(), -radius * angle.cos(), front));
            if self.f.d(p) < 0.018 || crate::sdf::prim(&tongue, p + Vec3::Y * 0.055) > -0.006 { break; }
            path.push(p);
        }
        if path.len() < 4 { return; }
        let depth = r.range(0.16, 0.48) * self.deposition(1.0);
        self.rim(&path, depth, floor, water, tongue.seed, 0);
    }

    fn rim(&mut self, path: &[Vec3], depth: f32, floor: f32, water: [f32; 2], seed: u32, row: u32) {
        let a = path[0];
        let end = *path.last().unwrap();
        let run = flat(end - a).length();
        if run < 0.13 || a.y - end.y < 0.22 * run || self.full(a) { return; }
        let deep = self.curtain_depth(path, depth.min(1.2 * run), floor);
        if deep < 0.055 { return; }
        let mut w = self.why;
        w[cause(b'q')] = water[0];
        w[cause(b'N')] = water[1];
        w[cause(b'h')] = a.y - floor;
        w[cause(b'i')] = self.calcite_stain(a);
        let seasonal = w[cause(b'V')];
        let mut r = Rng::new(&[seed, 64]);
        let name = if self.base != 2.0 && w[cause(b'i')] > 0.32 && r.chance(0.035 + 0.10 * seasonal) { "Bacon" }
            else if a.y - end.y > 0.84 * run && water[0] > -1.55 && deep > 0.19 { "Furled drapery" }
            else if seasonal > 0.45 && r.chance(0.10) { "Ribbed drapery" }
            else { "Drapery" };
        let dir = end - a;
        let rot = yawq((-dir.z).atan2(dir.x));
        let roof = path.iter().map(|p| rot.conjugate() * (*p - a)).collect();
        let mid = path[path.len()/2] - Vec3::Y * (deep * 0.43);
        if std::env::var_os("TOLD").is_some() {
            eprintln!("grown {name} at {a:.3} to {end:.3} middle {mid:.3} depth {deep:.3} tag {}", self.milk());
        }
        let recipe = crate::casts::Recipe::curtain(name, ::forms::base::Why(w), seed, row, roof, deep);
        if !self.cold {
            if let Some(drop) = leaks(a, water[1], self.seed) {
                if !self.o.drips.iter().any(|d| d.seed == drop.seed) { self.o.drips.push(drop); }
            }
        }
        self.o.sets.push(crate::plan::Set { tint: self.milk(), r: recipe,
            pos: a, rot, scale: 1.0, mat: CURTAIN, until: vec![] });
        self.o.named.push((name.into(), mid, 0.5 * run.max(deep)));
    }
}

#[test]
fn curtains_need_a_continuous_sloping_roof() {
    // A level ceiling, an open shaft and a sloping ceiling whose support
    // ends at a second excavation. Check the grown voxels, not Set.pos.
    let seed = 31;
    let mut d = Dress {
        f: Field::new(vec![]), seed, r: Dice(std::cell::RefCell::new(Rng::new(&[seed]))),
        o: Plan::default(), base: 0.0, ice: false, dry: false, cold: false, bank: false, family: LIME, skins: vec![],
        keep: vec![], banks: vec![], others: vec![], rooms: vec![], jets: vec![],
        seen: Default::default(), many: Default::default(), why: [0.0; NC],
    };
    d.why[cause(b'a')] = 120.0;
    d.why[cause(b'l')] = 1.0;
    let room = |angle: f32| {
        let rot = Quat::from_rotation_z(angle);
        Prim::cuboid(rot * Vec3::NEG_Y * 2.0, rot, vec3(3.0, 2.0, 3.0), 0.01).mat(COBBLE).carve()
    };
    d.f = Field::new(vec![room(0.0)]);
    d.curtain(Vec3::ZERO, Vec3::Z, 2.0, 1.0, [0.0, 0.0], 31);
    assert!(d.o.sets.is_empty(), "no dip");
    let shaft = Prim::cuboid(Vec3::X * 1.54, Q, vec3(1.0, 3.0, 2.0), 0.01).mat(COBBLE).carve();
    d.f = Field::new(vec![room(-0.55), shaft]);
    d.curtain(Vec3::X * 1.54, Vec3::Z, 2.0, 1.0, [0.0, 0.0], 31);
    assert!(d.o.sets.is_empty(), "no roof");
    d.curtain(Vec3::ZERO, Vec3::Z, 2.0, 1.0, [0.0, 0.0], 31);
    assert!(!d.o.sets.is_empty());
    // The crack itself is clear, but its low end swings over the walk.
    d.others.push((vec3(1.5, -2.8, 0.0), 1.0, true));
    let path = [Vec3::ZERO, vec3(0.72, -0.55, 0.0)];
    let depth = d.curtain_depth(&path, 0.60, -2.8);
    assert!(depth < 0.10 && depth > 0.0, "missed the low end: {depth}");
    d.others.clear();
    for set in &d.o.sets {
        assert_eq!(set.mat, CURTAIN);
        assert_eq!(set.tint, d.milk());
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
