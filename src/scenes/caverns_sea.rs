// The sea. Part of caverns.rs; so far only the trial map uses it.
// The player: "actual open-sea areas that the sea caves jut up onto ... the whole sea area is surrounded by sea caves". As the hongs of Phang Nga: water under the sky, shut in by cliffs, and caves beaten into the cliffs.
// The waves work where they strike and where the rock is broken: a cave follows a crack that runs into the cliff, is widest at its mouth, straight, and narrows and rises inland to a beach of boulders; where another crack crosses it opens out.
// Cracks that run along the cliff give no cave, so some faces of it stay bare.
#[derive(Clone, Debug)] struct SeaCave { pts: Vec<Pt>, /// leads on into the other caves
    on: bool, key: u32 }
#[derive(Clone, Debug)] struct Sea { c: Vec3, key: u32, /// height of the water
    y: f32, /// mean half width of the open water
    r: f32, caves: Vec<SeaCave>, /// rocks left standing in it: foot, half width, height over the water
    stacks: Vec<(Vec3, f32, f32)>, /// the stretches of the shore (`stretches`) where sand lies above the water
    beaches: Vec<u32> }
impl Sea {
    /// from the middle to the cliff in one direction
    fn shore(&self, d: Vec3) -> f32 { let s = (self.key % 991) as f32; self.r * (1.0 + 0.30 * gn(vec3(d.x * 1.1 + s, 0.4, d.z * 1.1)) + 0.16 * gn(vec3(d.x * 3.7, s, d.z * 3.7)) + 0.07 * gn(vec3(d.x * 11.0, s + 5.0, d.z * 11.0))) }
    /// metres to the cliff: under 0 out on the water
    fn off(&self, p: Vec3) -> f32 { let q = flat(p) - self.c; let l = q.length(); l - self.shore(q / l.max(0.01)) }
}
/// the sea of one country. Everything about it comes from the country alone, so all regions round it know the same sea
fn sea(seed: u32, c: &Country, near: f32) -> Arc<Sea> { static C: Kept<(u32, u32), Arc<Sea>> = OnceLock::new(); once(&C, (seed, c.key), 400, || Arc::new(make_sea(seed, c, near))) }
fn make_sea(seed: u32, c: &Country, near: f32) -> Sea {
    let mut r = Rng::new(&[seed, 0x3e0, c.key]); let y = table(c.c); let mut o = Sea { c: c.c, key: c.key, y, r: (92.0 + 40.0 * r.f()).min(near * 0.5 - 40.0).max(55.0), caves: vec![], stacks: vec![], beaches: vec![] };
    let st = strike(c.c, seed); let two = Quat::from_rotation_y(c.lay.twist.to_radians()) * st; let one_long = matches!(c.lay.ground, Lie::Crack); let cross = c.lay.rings > 0.5;
    let mut n = 0u32; /* round the shore; if the rock gave too little, once more, and the waves take the poorer cracks too */ for round in 0..4 { if o.caves.len() >= 12 { break; } let mut a = r.f() * 6.283; let end = a + 6.283; while a < end { let d = vec3(a.cos(), 0.0, a.sin()); let rim = o.shore(d); /* in groups, where the rock is broken */ let u = r.f(); let gap = 7.0 + (if one_long { 75.0 } else { 34.0 }) * u * u + 26.0 * wide(o.c + d * rim, 60.0, c.key).max(0.0); a += gap / rim; if a >= end { break; } let d = vec3(a.cos(), 0.0, a.sin()); let at = o.c + d * o.shore(d); n += 1; let key = hash(&[c.key, n, 0x3e1]);
        // the crack that leads best into the rock; one along the cliff gives nothing
        let sets = if cross { [st, -st, two, -two] } else { [st, -st, st, -st] }; let lean = (r.f() - 0.5) * 0.22; let Some(dir) = sets.into_iter().max_by(|p, q| p.dot(d).total_cmp(&q.dot(d))) else { continue }; let into = dir.dot(d); if into < 0.42 - 0.12 * round as f32 && !(into > 0.15 && r.chance(0.25)) { continue; } let dir = Quat::from_rotation_y(lean) * dir;
        let u = r.f(); let w0 = 0.7 + 7.5 * u * u * u + if one_long && n == 2 { 5.0 } else { 0.0 }; let long = (w0 * r.range(5.0, 13.0) * (0.6 + 0.8 * into)).clamp(6.0, 190.0); let k = ((long + 4.0) / 2.0).ceil() as usize; let side = dir.cross(Vec3::Y); let arch = r.range(1.5, 3.2); let deep = 1.2 + 0.45 * w0; let mut pts = vec![]; for i in 0..=k { let t = (i as f32 * 2.0 - 4.0) / long; let t1 = t.clamp(0.0, 1.0); let p = at + dir * (i as f32 * 2.0 - 4.0) + side * (2.2 * gn(vec3(i as f32 * 0.16, (key % 811) as f32, 0.2)) * t1.sqrt());
            // another crack crosses here and there
            let x = gn(vec3(i as f32 * 0.21, 3.0, (key % 607) as f32)); let bulge = 1.0 + if cross { 1.5 } else { 0.7 } * ((x - 0.28) * 3.0).clamp(0.0, 1.0); let w = (w0 * (1.0 - 0.78 * t1.powf(0.8)) * bulge * (1.0 + 0.35 * gn(vec3(i as f32 * 0.6, 8.0, (key % 503) as f32)))).max(0.28); let floor = -deep * (1.0 - t1.powf(1.6)) + 0.9 * t1 * t1; let h = (deep * (1.0 - t1.powf(1.6)) + w * arch).clamp(0.5, 19.0); pts.push(Pt { p: vec3(p.x, y + floor, p.z), w, h, pile: 0.0, jag: 0.35, old: 0.0, cover: 0.0, q: 1.0, water: if floor < -0.05 { w * 2.0 } else { 0.0 }, lake: (-floor).max(0.0), grow: -1.0, stone: form(seed, vec3(p.x, y + 2.0, p.z), c.rock()) }); }
        if pts.iter().skip(3).any(|q| o.off(q.p) < 1.0) { /* it would come out of the cliff again: a short notch */ pts.truncate(4); } o.caves.push(SeaCave { pts, on: false, key }); } }
    // the longest few reach what the rain water dug
    let mut by: Vec<usize> = (0..o.caves.len()).filter(|i| o.caves[*i].pts.len() > 8).collect(); by.sort_by_key(|i| std::cmp::Reverse(o.caves[*i].pts.len())); for (n, i) in by.into_iter().take(7).enumerate() { if n < 3 || r.chance(0.4) { o.caves[i].on = true; for q in o.caves[i].pts.iter_mut().rev().take(3) { q.w = q.w.max(0.45); q.h = q.h.max(1.0); } } }
    for _ in 0..r.int(2, 7) { let a = r.f() * 6.283; let d = vec3(a.cos(), 0.0, a.sin()); let u = r.f(); let p = o.c + d * o.shore(d) * (0.35 + 0.58 * u.sqrt()); let w = 1.5 + 8.0 * r.f().powi(3); if o.off(p) < -(w + 5.0) { let h = w * r.range(1.0, 3.5); o.stacks.push((p, w, h.min(26.0))); } }
    // sand gathers in coves, away from the mouths of the caves
    let co = o.coast(); let mut cove: Vec<(f32, u32)> = o.stretches(&co).into_iter().enumerate().filter_map(|(n, (a, b))| { let m = co[(a + b) / 2].0; let at = |k: usize| flat(co[k % co.len()].0 - o.c).length(); let k = (a + b) / 2 + co.len(); let bay = at(k) - 0.5 * (at(k - 16) + at(k + 16)); let clear = o.caves.iter().map(|c| flat(c.pts[2.min(c.pts.len() - 1)].p - m).length() - c.pts[0].w).fold(1e9, f32::min); (clear > 12.0).then_some((bay, n as u32)) }).collect(); cove.sort_by(|a, b| b.0.total_cmp(&a.0)); let many = 1 + r.int(0, 3) as usize; for (_, n) in cove { if o.beaches.len() < many && o.beaches.iter().all(|b| b.abs_diff(n) > 3) { o.beaches.push(n); } }
    o
}
#[cfg(test)] mod sea_tests { use super::*;
    /// many seas of many worlds: shut in on all sides by cliffs no one climbs, with caves in them, and room between the sea and the next country
    #[test] fn seas_are_shut_in() { let (mut n, mut low, mut few, mut many, mut on) = (0, 1e9f32, usize::MAX, 0, 0); for seed in 0..12u32 { for x in -8..8 { for z in -8..8 { let c = country(seed, x, z); if c.kind != Prov::Sea { continue; } let l = Lands::near(seed, c.c, 200.0); let q = l.seas.iter().find(|q| q.key == c.key).unwrap(); n += 1; few = few.min(q.caves.len()); many = many.max(q.caves.len()); on += q.caves.iter().any(|k| k.on) as i32; for k in 0..240 { let a = k as f32 / 240.0 * std::f32::consts::TAU; let d = vec3(a.cos(), 0.0, a.sin()); let r = q.shore(d); assert!(r > 25.0); low = low.min(top(seed, q.c + d * r, &l.at(q.c + d * r)) - q.y); } } } } println!("{n} seas: lowest cliff {low:.1} m, {few} to {many} caves, {on} with a way inland"); assert!(n > 50 && low >= NO_CLIMB && few >= 8 && on == n); }
}
