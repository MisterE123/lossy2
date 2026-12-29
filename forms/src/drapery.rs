//! A rivulet on a measured overhang. Distances in metres. See
//! refs/forms/sheet.md and refs/speleothems/1_drip_and_flow.md.
use super::*;

struct Thread {
    root: Vec3,
    side: Vec2,
    swing: f32,
    drift: f32,
    feed: f32,
    edge: f32,
    tooth: f32,
    fracture: f32,
}

impl Thread {
    // A fold turns as it descends. Both components are bounded, so a long
    // fall cannot shear neighbouring threads through one another.
    fn at(&self, depth: f32) -> Vec2 {
        let d = depth.clamp(0.0, self.edge);
        let g = d / (0.19 + d);
        self.root.xz() + self.side * (g * (self.swing + (g - 0.55) * self.drift))
    }
    fn bottom(&self) -> f32 { self.fracture.min(self.edge + self.tooth) }
}

// The history is common to all threads on the same fissure. Integrate
// discharge into distance deposited. Invert it once, outside the voxel loop.
fn history(w: &Why, seed: u32) -> Times {
    let t = times(320, w, &mut Rng::new(&[seed, 537]));
    let mut sum = 0.0;
    let mass: Vec<_> = t.wet.iter().map(|v| { sum += v.clamp(0.15, 3.0); sum }).collect();
    let mut out = Times { wet: vec![], fine: vec![], iron: vec![] };
    let mut i = 0;
    for j in 0..512 {
        let u = sum * j as f32 / 511.0;
        while i < mass.len() - 1 && mass[i] < u { i += 1; }
        out.iron.push(t.iron[i]);
        out.fine.push(t.fine[i]);
        out.wet.push(t.wet[i]);
    }
    // The suspended load of a flood outlasts the short fluctuations in
    // discharge. Keep the larger iron pulses, with a softer trailing edge.
    out.wet = blur(&out.wet, 8.0);
    let load = blur(&out.iron, 7.0);
    out.iron = blur(&out.iron, 24.0);
    // Follow the strongest distinct floods in the deposited mass. A
    // pulse has a quick onset and a tail proportional to its discharge.
    let mut peaks = load.clone();
    for _ in 0..3 {
        let (i, &peak) = peaks.iter().enumerate().max_by(|a,b| a.1.total_cmp(b.1)).unwrap();
        if peak < 0.38 { break; }
        let width = 5.0 + 22.0 * out.wet[i];
        for (j, amount) in out.iron.iter_mut().enumerate() {
            let ds = j as f32 - i as f32;
            let front = step(-width, 0.0, ds) * step(2.4 * width, 0.0, ds);
            *amount = amount.max(peak * front);
            if ds.abs() < 78.0 { peaks[j] = 0.0; }
        }
    }
    out.fine = blur(&out.fine, 4.0);
    out
}

pub fn on_roof(name: &str, w: &Why, seed: u32, row: u32, roof: &[Vec3], depth: f32) -> Option<Cast> {
    if roof.len() < 2 || depth <= 0.0 { return None; }
    let sd = hash(&[seed, row, 311]) & 0xffffff;
    let mut r = Rng::new(&[sd]);
    let mut length = vec![0.0];
    for pair in roof.windows(2) {
        let ds = pair[0].xz().distance(pair[1].xz());
        if ds < 0.0001 || pair[1].y >= pair[0].y { return None; }
        length.push(length.last()? + ds);
    }
    let run = *length.last()?;
    let furled = name == "Furled drapery";
    // The neighbouring stalactite uses this same surviving share of flow.
    let live = step(-1.3, -0.35, w.get('N') - w.get('q'));
    let wet = live > 0.16;
    let film_share = live.sqrt();
    let stain = w.get('i').clamp(0.0, 1.0);
    let t = history(w, seed);
    // At a crest the radius is wavelength squared / (4 piÃ‚Â² amplitude).
    // Set it before the fold develops and let younger bends open wider.
    let wave = r.range(0.205, 0.354);
    let bend = if furled { 0.032 } else { r.range(0.036, 0.068) };
    let amplitude = (wave / std::f32::consts::TAU).powi(2) / bend;
    let radius = r.range(0.0021, 0.0033);
    let start = r.range(0.25, 0.62);
    let tip = r.range(0.06, 0.23);
    let break_at = if r.chance(if w.get('N') > -2.45 && w.get('N') >= w.get('q') - 0.4 { 0.075 } else { 0.26 }) { r.range(0.36, 0.94) } else { 2.0 };
    let phase = r.f() * 6.28;
    // The tighter of the smooth bends still spans nine samples per
    // radius. Keep the finer sampling for the water film in the grid.
    let n = (run / 0.0034).ceil() as usize;
    let mut line = Vec::with_capacity(n + 1);
    let mut k = 1;
    let mut lo = Vec3::splat(1e5);
    let mut hi = -lo;
    let mut low = 0;
    let mut flux = 1.0f32;
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let x = f * run;
        while k + 1 < roof.len() && x > length[k] { k += 1; }
        let root = roof[k-1].lerp(roof[k], (x - length[k-1]) / (length[k] - length[k-1]));
        let a = x * std::f32::consts::TAU / wave + phase;
        let (turn, cross) = a.sin_cos();
        let swing = amplitude * (turn + 0.42 * (a * 0.46 + phase).sin());
        // The faster a drop moves, the less time it has to leave lime.
        // Loss along the path depends on residence and wetted perimeter.
        let slope = (roof[k-1].y - roof[k].y) / (length[k] - length[k-1]);
        let residence = (1.0 + 1.0 / (slope * slope)).sqrt().sqrt();
        flux *= (-0.28 * residence * run / n as f32).exp();
        let feed = ((0.53 + 0.44 * step(0.0, start, f)) * residence * flux.sqrt()
            + 0.21 * n1(x * 4.7, sd + 3) + 0.065 * n1(x * 26.0, sd + 4)).clamp(0.25, 1.05);
        // The last drops collect at the low end. Behind it the film
        // dwindles quickly, leaving a short rounded return to the roof.
        let edge = depth * feed * step(0.0, start, f).sqrt() * step(0.0, tip, 1.0 - f).sqrt();
        let catch = n1(x * 24.0, sd + 6);
        let tooth = (0.003 + 0.022 * catch.max(0.0).powi(2) + 0.004 * n1(x * 61.0, sd + 7))
            .max(0.0) * step(0.0, 0.026, edge);
        // A fracture cuts across the old growth fronts. Do not rescale
        // their ages to fit the new edge or paint it as a living margin.
        let fracture = if f > break_at {
            (depth * (0.48 - 0.31 * (f - break_at)) + 0.024 * n1(x * 32.0, sd + 8)
                + 0.009 * n1(x * 115.0, sd + 9)).max(0.016)
        } else { f32::INFINITY };
        let s = Thread { root, side: Vec2::Y, swing, drift: amplitude * cross * 1.32,
            feed, edge, tooth, fracture };
        let y = root.y - s.bottom();
        let p = s.at(s.bottom());
        lo = lo.min(root).min(vec3(p.x, y, p.y));
        hi = hi.max(root).max(vec3(p.x, y, p.y));
        line.push(s);
    }
    // A sharp change of slope spreads the film before it runs on.
    // Preserve the steep downstream return and the later fracture.
    let fronts = blur(&line.iter().map(|s| s.edge).collect::<Vec<_>>(), 0.011 * n as f32 / run);
    let mut bottom = f32::INFINITY;
    let soft = |axis: usize| blur(&line.iter().map(|s| s.root[axis]).collect::<Vec<_>>(), 0.030 * n as f32 / run);
    let (along, across) = (soft(0), soft(2));
    // Turn the folds with the run, smoothing bends between roof samples.
    for i in 0..=n {
        line[i].edge = fronts[i].min(line[i].edge * 1.12);
        let y = line[i].root.y - line[i].bottom();
        if y < bottom { low = i; bottom = y; }
        let (a, b) = (i.saturating_sub(7), (i+7).min(n));
        let v = vec2(along[b] - along[a], across[b] - across[a]).normalize_or(Vec2::X);
        line[i].side = vec2(-v.y, v.x);
        for j in 1..=4 {
            let p = line[i].at(line[i].bottom() * j as f32 * 0.25);
            let q = vec3(p.x, line[i].root.y, p.y);
            lo = lo.min(q);
            hi = hi.max(q);
        }
    }
    let end = &line[low];
    let point = end.at(end.bottom());
    let lip = vec3(point.x, bottom, point.y);
    let pendant = if end.fracture.is_infinite() && end.edge > 0.035 && r.chance(0.44) {
        (depth * r.range(0.10, 0.28)).min(0.16)
    } else { 0.0 };
    lo.y = bottom - pendant;
    // The upper 8 cm are keyed into the measured roof. Keep the root
    // broad on both sides of the contact, tapering into the thin blade.
    let pad = vec3(0.028, 0.019, 0.028);
    let mut c = grid(Hold::Hang, lo - pad, hi + pad + Vec3::Y * 0.080, 3.55e6, 0.0014);
    let h = c.cell;
    let mut cuts = vec![NONE; n + 1];
    let strength = if name == "Bacon" { 1.0 } else { 0.38 + 0.36 * stain };
    let lime = mix([213.0, 212.0, 208.0], tone(0.64 * stain), 0.18 + 0.62 * stain);
    let bead = wet && end.fracture.is_infinite();
    for j in 0..c.n[1] {
        let y = c.lo.y + j as f32 * h;
        for (i, s) in line.iter().enumerate() {
            cuts[i] = NONE;
            let d = s.root.y - y;
            if d < -0.080 || d > s.bottom() + (M + 2.0) * h { continue; }
            let x = run * i as f32 / n as f32;
            // Successive rims are closer together at the inlet. The
            // youngest bands follow the tooth a little way down its sides.
            let age_depth = s.edge + s.tooth * step(0.75 * s.edge, s.edge.max(0.001), d);
            let f = (d / age_depth.max(0.001)).clamp(0.0, 1.0);
            let streak = n2(x * 37.0, d * 5.0, sd + 12);
            let grain = n2(x * 68.0 + d * 19.0 + 0.55 * streak, d * 58.0 - x * 21.0, sd + 13);
            let root = (-d.max(0.0) / 0.047).exp();
            let rim = if s.fracture > s.edge { step(0.016, 0.003, s.bottom() - d) } else { 0.0 };
            let flow = step(-0.16, 0.21, streak + 0.22 * (s.feed - 0.65) + 0.10 * grain);
            let water = (film_share * (0.51 + 0.71 * flow + 0.42 * rim) * (1.0 - 0.66 * root)).min(1.0);
            // Old margins wander with the runs. Small changes in water
            // soften together, leaving iron concentrated in a few rims.
            let age = f + f * (1.0 - f) * 0.076 * streak;
            let iron = strength * step(0.35, 0.68, at(&t.iron, age));
            let film = at(&t.wet, age);
            let fine = at(&t.fine, age);
            // A few crystal heads rise out of each run. On the margin
            // the film gathers into a rounded, heavier bead of calcite.
            let bud = step(0.31, 0.55, grain) * step(0.02, 0.36, streak);
            let rib = if name == "Ribbed drapery" { 0.0022 } else { 0.0008 };
            let blade = radius + rib * film + 0.0015 * flow + 0.0038 * bud
                + (0.0025 * (1.0 - f) + 0.013 * root) * (1.0 + 0.61 * streak);
            let lip = (radius + 0.0018 + 0.0014 * streak + 0.0009 * grain).clamp(0.003, 0.006);
            let half = (blade + (lip - blade) * rim).max(h * 1.09);
            let gap = (d - s.bottom() + half).max(0.0);
            let dirt = (0.22 - 0.15 * live) * (0.28 + 0.58 * (1.0 - f) + 0.56 * root);
            let tint = (0.12 * stain + iron + dirt + 0.15 * streak).clamp(0.0, 1.0);
            let col = mix(lime, tone(tint), 0.28 + 0.65 * tint);
            let clear = (1.0 - root) * (1.0 - iron) * (0.19 + 0.40 * f + 0.18 * rim)
                * (1.0 - 0.67 * bud);
            let look = paint(mix(col, MILK, 0.39 * bud), 0.90 - dirt + 0.13 * streak + 0.08 * fine
                + 0.09 * grain + 0.06 * bud - 0.29 * iron, (255.0 * clear) as u8);
            cuts[i] = Cut { p: s.at(d) + s.side * (grain * 0.0016 + streak * 0.0025), half, gap, look, wet: (255.0 * water) as u8 };
        }
        strip(&mut c, j, &cuts);
        // The same film feeds the plumb tip. Carry its neck back up
        // the folded face and let its radius diminish towards the drop.
        let below = bottom - y;
        let collar = 0.023 + 0.34 * pendant;
        if pendant > 0.0 && below > -collar && below < pendant + M * h {
            let u = (below / pendant).clamp(0.0, 1.0);
            let r = 0.0024 + (0.005 + 0.043 * pendant) * (1.0 - u).powf(1.6);
            let half = (r * (1.0 + 0.12 * n1(below * 95.0, sd + 17))).max(1.12 * h);
            let gap = (below - pendant + half).max(0.0);
            let p = end.at(end.bottom() + below);
            let f = ((end.edge + below) / (end.edge + pendant)).clamp(0.0, 1.0);
            let iron = strength * at(&t.iron, f);
            let col = mix(lime, tone(iron), 0.15 + iron);
            let look = paint(col, 0.87 + 0.06 * at(&t.fine, f) - 0.20 * iron, 0);
            let neck = Cut { p, half, gap, look, wet: if wet { 238 } else { 0 } };
            let width = 0.012 * step(0.0, -collar, below);
            strip(&mut c, j, &[Cut { p: p - Vec2::X * width, ..neck }, Cut { p: p + Vec2::X * width, ..neck }]);
        }
        // The drop is part of the same distance field, seated in the
        // stone even on a coarse grid. Its lower pole is the drip point.
        if bead {
            let r = 0.0038f32.max(1.17 * h);
            let gap = (below - pendant - 0.001).abs();
            if gap < r + M * h {
                let drop = Cut { p: point, half: r, gap, look: [165, 161, 148, 224], wet: 255 };
                strip(&mut c, j, &[drop, drop]);
            }
        }
    }
    if bead {
        // Nominal interval for the isolated study. In the game the
        // original fissure keeps its own phase and discharge.
        c.drops.push((lip - Vec3::Y * (pendant + 0.0048), (3.5 * 10f32.powf(-0.7 * w.get('N'))).clamp(1.6, 40.0)));
    }
    c.glow = 0.024 - 0.008 * stain;
    // A coarse voxel can miss the neck of a tooth. Retain only the
    // component reached from a point buried in the centre of the run.
    let anchor = line[n/2].root + Vec3::Y * 0.044;
    connected(&mut c, anchor)?;
    settle(&mut c);
    Some(c)
}

fn connected(c: &mut Cast, anchor: Vec3) -> Option<()> {
    let [nx, ny, nz] = c.n;
    let plane = nx * ny;
    let [x, y, z] = ((anchor - c.lo) / c.cell).round().as_uvec3().to_array();
    let start = c.at(x as usize, y as usize, z as usize);
    if c.d[start] >= 0.0 { return None; }
    let mut seen = vec![false; c.d.len()];
    seen[start] = true;
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        let (x, y, z) = (i % nx, i / nx % ny, i / plane);
        for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x+1 < nx, i+1),
            (y > 0, i.wrapping_sub(nx)), (y+1 < ny, i+nx),
            (z > 0, i.wrapping_sub(plane)), (z+1 < nz, i+plane)] {
            if ok && !seen[j] && c.d[j] < 0.0 { seen[j] = true; stack.push(j); }
        }
    }
    for (v, keep) in c.d.iter_mut().zip(seen) {
        if *v < 0.0 && !keep { *v = 4.0 * c.cell; }
    }
    Some(())
}
