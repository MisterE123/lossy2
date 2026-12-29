// Drops from the roof. Where a crack still leaks, water gathers at the lowest point of what hangs there and lets go in its own time (plan.rs, Drip): one law for the picture (dropw in caverns.wgsl), the sound (sound.rs) and the rings on the water (flow.rs).
use crate::plan::{Drip, Lands as Fell};

/// A crack that leaks this much (power of ten, as in Crack) lets a drop go every so many seconds. None: it is damp and no more
fn beat(leak: f32) -> Option<f32> { (leak > -1.5).then(|| (3.5 * 10f32.powf(-0.7 * leak)).clamp(1.6, 40.0)) }
/// Noted while the place is dressed: water comes through at `root`. What hangs there has not grown yet, so tip and landing are only found in the finished plan (`drops_in`). It takes nothing from the dice of the place, so that nothing else changes by it
fn leaks(root: Vec3, leak: f32, seed: u32) -> Option<Drip> { let id = hash(&[seed, 0xd409, root.x.to_bits(), root.z.to_bits()]); let mut r = Rng::new(&[id]); if r.f() > 0.30 { return None; } let period = beat(leak + r.about(0.0, 0.3))?; Some(Drip { tip: root, floor: root, bare: Fell::Rock, land: root, on: Fell::Rock, depth: 0.0, period, phase: r.f(), size: r.range(0.75, 1.25), seed: id }) }
/// the lowest point of what hangs round a root
fn tip_of(f: &Field, root: Vec3) -> Option<Vec3> {
    let up = |x: f32, z: f32, from: f32| -> Option<f32> { let mut y = from; for _ in 0..5 { let p = vec3(x, y, z); if f.d(p) > 0.03 { return f.roof(p).map(|q| q.y); } y -= 0.35; } None }; let y0 = root.y - 0.5; let mut best = vec3(root.x, up(root.x, root.z, y0)?, root.z); if best.y > root.y + 0.4 { return None; }
    for i in -2..=2 { for k in -2..=2 { let (x, z) = (root.x + i as f32 * 0.09, root.z + k as f32 * 0.09); if let Some(y) = up(x, z, best.y - 0.3) { if y < best.y { best = vec3(x, y, z); } } } }
    let mut e = 0.05; while e > 0.004 { let mut went = false; for (a, b) in RING { let (x, z) = (best.x + a as f32 * e, best.z + b as f32 * e); if let Some(y) = up(x, z, best.y - 0.12) { if y < best.y - 0.0005 { best = vec3(x, y, z); went = true; } } } if !went { e *= 0.45; } } Some(best)
}
/// tip, and the ground below it: what of a drip is rock, and never changes. Where the drops land follows from that and the water (`Plan::settle`)
fn drops_in(raw: Vec<Drip>, a: &Aabb, out: &mut Plan) {
    let mid = (a.lo + a.hi) * 0.5; let near = Aabb::around(mid, Vec3::splat(34.0)); let b = a.grow(-0.5); let raw: Vec<Drip> = raw.into_iter().filter(|d| near.has(d.tip) && b.has(d.tip)).collect(); if raw.is_empty() { return; }
    let (mut lo, mut hi) = (Vec3::splat(1e9), Vec3::splat(-1e9)); for d in &raw { lo = lo.min(d.tip - vec3(1.5, 32.0, 1.5)); hi = hi.max(d.tip + 1.5); } let (lo, hi) = (lo.max(a.lo), hi.min(a.hi)); let f = Field::over(out.prims.iter().filter(|p| p.op != Op::Paint as u32 && p.hi.cmpge(lo - 1.5).all() && p.lo.cmple(hi + 1.5).all()).copied().collect(), lo, hi);
    // A drapery carries water along its rim, often well outside the
    // ordinary search around a vertical drip. Follow only that inlet,
    // then check the actual surface at the current level of detail.
    let mut rims = HashMap::new();
    for p in &out.prims {
        if p.mat != CURTAIN || p.kind != crate::plan::Kind::Cast as u32 { continue; }
        let Some(body) = crate::casts::get(p.seed) else { continue };
        if let Some(&(v, _)) = body.drops.first() {
            let lip = p.pos + Quat::from_vec4(p.rot) * v * p.round;
            rims.insert(p.pos.to_array().map(f32::to_bits), lip);
        }
    }
    let found: Vec<Mutex<Option<Drip>>> = raw.iter().map(|_| Mutex::new(None)).collect();
    many(raw.len(), &|i| {
        let mut d = raw[i];
        let tip = if let Some(&lip) = rims.get(&d.tip.to_array().map(f32::to_bits)) {
            let Some(tip) = f.cast(lip - Vec3::Y * 0.05, Vec3::Y, 0.085) else { return };
            tip
        } else {
            let Some(tip) = tip_of(&f, d.tip) else { return };
            tip
        };
        let Some(g) = f.floor(tip - Vec3::Y * 0.03) else { return }; if tip.y - g.y < 0.25 { return; } d.tip = tip; /* one drop in the air at a time: the picture knows only the last that let go */ d.period = d.period.max(((tip.y - g.y) * 2.0 / 9.81).sqrt() * 1.08 + 0.3);
        d.floor = g; d.land = g; let m = f.who(g + Vec3::Y * 0.01, &|_| false).1.map_or(LIME, |p| p.mat); d.bare = match m { SAND | MUD => Fell::Soft, DRIP | FLOW | FALL | CURTAIN => Fell::Wet, _ => Fell::Rock }; d.on = d.bare;
        *found[i].lock().unwrap() = Some(d); });
    /* what hangs together has one lowest point, and two leaks beside each other share it */ let mut o: Vec<Drip> = vec![]; for d in found.into_iter().filter_map(|d| d.into_inner().unwrap()) { if let Some(e) = o.iter_mut().find(|e| e.tip.distance(d.tip) < 0.06) { if d.period < e.period { *e = d; } } else { o.push(d); } }
    out.drips = o; out.settle(None); /* what everyday water covers never drips */ out.drips.retain(|d| d.on != Fell::Drowned); for d in &out.drips { out.alive.push(falling_drop(d)); }
}
fn falling_drop(d: &Drip) -> Alive {
    let mut a = Alive { pos: d.tip, kind: 3, size: Vec3::splat(0.4), count: 9, color: Vec3::ZERO, seed: d.seed % 4096, par: vec4(d.period, d.phase, 0.0, d.size) }; d.shows(&mut a);
    a
}
#[cfg(test)] mod drop_tests { use super::*;
    /// Drops fall from the rock and land on something, at a pace one can hear. AT=x,y,z SEED=n
    #[test] fn drops_fall() { let s = std::env::var("SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7) | GAME; let c = std::env::var("AT").ok().map(|v| { let q: Vec<f32> = v.split(',').map(|x| x.trim().parse().unwrap()).collect(); vec3(q[0], q[1], q[2]) }); let mut all = 0;
        for c in c.map_or(vec![vec3(9.2, 9.3, -2.2), vec3(-58.0, 31.5, -364.0), vec3(-742.8, -1.4, 454.5)], |c| vec![c]) { let mut p = Plan::default(); let a = Aabb::around(c, Vec3::splat(40.0)); let scene = crate::scenes::get("caves").unwrap(); /* the plan of a rainy day knows the waters of a flood, too */ crate::scenes::RAIN.store(true, std::sync::atomic::Ordering::Relaxed); let t = std::time::Instant::now(); scene.plan(s, &a, &mut p); let t = t.elapsed(); let mut on = [0; 5]; for d in &p.drips { on[d.on as usize] += 1; assert!(d.fall() > 0.1 && d.period >= 1.5 && d.land.y < d.tip.y, "{d:?}"); if d.tip.distance(c) < 8.0 || (matches!(d.on, Fell::Shallow | Fell::Deep) && c.distance(d.land) < 24.0) { println!("  {:.2} falls {:.2} m on {:?} {:.2} deep, every {:.1} s", d.tip, d.tip.y - d.land.y, d.on, d.depth, d.period); } } all += p.drips.len(); /* those that water in a passage above had silenced, and what a flood of a metre changes, and in what time */ let above = p.drips.iter().filter(|d| p.waters.iter().any(|w| w.over(&p.marks, d.tip.x, d.tip.z).is_some_and(|o| o.0 > d.tip.y - 0.05))).count(); for w in &mut p.waters { w.surge(1.0, 0.3); } let t2 = std::time::Instant::now(); let (new, _) = p.settle(None); let t2 = t2.elapsed(); println!("  {above} drip under other water; a flood of a metre: {} land elsewhere, {} tips drowned; {} waters, worked out in {t2:.2?}", new.len(), p.drips.iter().filter(|d| d.on == Fell::Drowned).count(), p.waters.len()); println!("{c:.1}: {} drips, on rock, wet, shallow, deep, soft {on:?}, plan {t:.2?}", p.drips.len()); } assert!(all > 0); }
}
