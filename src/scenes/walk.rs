//! Can one get everywhere that looks open, and out again? A flood over the ground: steps of 0.38 m, jumps of 0.8 m, crawls under 0.6 m. Run: cargo test --release walk_all -- --nocapture (SCENE, SEED, POS=x,y,z, SIZE)
use super::*;
const H: f32 = 0.12;
pub(super) struct F { ps: Vec<Prim>, g: crate::grid::Grid, solid: bool, thin: f32, relief: Option<fn(&Prim, Vec3, f32) -> f32> }
impl F { pub(super) fn d(&self, w: Vec3) -> f32 { let c = (w / 2.0).floor(); let i = [c.x as i32 - self.g.org[0], c.y as i32 - self.g.org[1], c.z as i32 - self.g.org[2]]; if (0..3).any(|k| i[k] < 0 || i[k] >= self.g.dim[k] as i32) { return if self.solid { -1.0 } else { 1.0 }; } let cell = self.g.cells[(i[0] as u32 + self.g.dim[0] * (i[1] as u32 + self.g.dim[1] * i[2] as u32)) as usize]; let mut d = if self.solid { -1.4f32 } else { 1.4 }; let mut m: Option<&Prim> = None; let mut based = false; let mut amp = 1.0f32; let mut mac: Option<f32> = None; let mut grown = false;
    for k in cell[0]..cell[0] + cell[1] { let p = &self.ps[self.g.idx[k as usize] as usize]; if p.layer >= 4 && !grown { grown = true; if let (Some(r), Some(q)) = (self.relief, m) { if d.abs() < 0.5 { let v = r(q, w, amp); d += v; mac = Some(v); based = true; } } } if p.op == 2 || w.cmplt(p.lo - 1.5).any() || w.cmpgt(p.hi + 1.5).any() { continue; } let mut e = crate::sdf::prim(p, w); let mut keep = false; if self.relief.is_some() { amp = caverns::mixed(amp, p, d, e); if let Some(v) = mac { if caverns::shaped(p) { keep = true; e += if p.op == 0 { v } else { -v }; } } } match p.op { 0 => { if e < d { m = Some(p); based = keep; } d = crate::sdf::smin(d, e, p.blend) } 1 => { if -e > d { m = Some(p); based = keep; } d = -crate::sdf::smin(-d, e, p.blend) } _ => d = d.max(e) } } if let (Some(r), Some(q), true, false) = (self.relief, m, d.abs() < 0.5, based) { d += r(q, w, amp); } d + self.thin } }
#[derive(Clone, Copy)]
pub(super) struct Spot { pub at: Vec3, pub high: f32 }
impl F {
    pub(super) fn open(ps: Vec<Prim>, area: &Aabb) -> Self {
        let g = crate::grid::Grid::build(&ps, area);
        Self { ps, g, solid: false, thin: 0., relief: None }
    }
    pub(super) fn complex(ps: Vec<Prim>, area: &Aabb) -> Self {
        let g = crate::grid::Grid::build(&ps, area);
        Self { ps, g, solid: super::complex::Complex.env().solid, thin: 0., relief: None }
    }
}

pub(super) fn connected(a: &Spot, b: &Spot, standing: bool, jump: bool) -> bool {
    let up = b.at.y - a.at.y;
    (up <= 0.38 || (jump && up <= 0.80 && a.high > 0.95 + up))
        && (a.at.y + a.high).min(b.at.y + b.high) - a.at.y.max(b.at.y)
            > if standing { 1.75 } else { 0.52 }
}

// Breadth first, so a walker can also follow the predecessors back to the source.
pub(super) fn flood_from<T: Copy>(from: T, mut visit: impl FnMut(T, &mut std::collections::VecDeque<T>)) {
    let mut queue = std::collections::VecDeque::from([from]);
    while let Some(i) = queue.pop_front() { visit(i, &mut queue); }
}

#[cfg(test)]
mod checks {
use super::*;
thread_local! { static FAR: std::cell::RefCell<Vec<Vec3>> = const { std::cell::RefCell::new(vec![]) }; }

/// (places one can fall into and not leave, rooms one cannot enter), each with its size in square metres
pub fn flood(s: &dyn Scene, seed: u32, start: Vec3, half: f32) -> (Vec<(Vec3, f32)>, Vec<(Vec3, f32)>, usize) {
    survey(s, seed, start, half, None)
}

/// Reached floor samples over a metre high, including crawls.
pub(crate) fn crawl_points(s: &dyn Scene, seed: u32, eye: Vec3, half: f32) -> Vec<Vec3> {
    flood(s, seed, eye, half);
    FAR.with(|v| v.borrow().clone())
}

/// Floor samples one can reach and leave again, from the same collision flood.
pub(crate) fn round_trip(s: &dyn Scene, seed: u32, eye: Vec3, half: f32) -> Vec<Vec3> {
    let mut both = vec![];
    survey(s, seed, eye, half, Some(&mut both));
    both
}

fn survey(s: &dyn Scene, seed: u32, start: Vec3, half: f32, both: Option<&mut Vec<Vec3>>)
    -> (Vec<(Vec3, f32)>, Vec<(Vec3, f32)>, usize) {
    let a = Aabb::around(start, vec3(half, if both.is_some() { 2.7 } else if matches!(s.id(), "sewers" | "caverns" | "caves") { 14.0 } else { 9.0 }, half)); let ps = crate::trace::plan(s, seed, &a.grow(2.0)).prims; let g = crate::grid::Grid::build(&ps, &a.grow(2.0)); let f = F { ps, g, solid: s.env().solid, thin: 0.0, relief: if matches!(s.id(), "caverns" | "caves") { Some(caverns::relief) } else { None } }; let n = (half * 2.0 / H) as usize; let mut cols: Vec<Vec<u32>> = vec![vec![]; n * n]; let mut v: Vec<Spot> = vec![];
    for z in 0..n { for x in 0..n { let (px, pz) = (a.lo.x + x as f32 * H, a.lo.z + z as f32 * H); let mut y = a.lo.y; let mut floor: Option<f32> = None; while y < a.hi.y { let d = f.d(vec3(px, y, pz)); if d < 0.012 { if let Some(b) = floor.take() { let fits = if both.is_some() {
                    // The foot can lift onto a sill before the torso crosses it.
                    y-b>1.75 && [0.36,0.64,0.92,1.20,1.49].iter().all(|dy|f.d(vec3(px,b+dy,pz))>=0.25)
                } else { y - b > 0.55 && (f.d(vec3(px, b + 0.27, pz)) > 0.17 || (y - b > 1.5 && f.d(vec3(px, b + 0.63, pz)) > 0.21 && f.d(vec3(px, b + 1.04, pz)) > 0.21)) }; if fits { cols[z * n + x].push(v.len() as u32); v.push(Spot { at: vec3(px, b, pz), high: y - b }); } } y += (-d).max(0.03).min(0.4) * 0.9; } else { if floor.is_none() { floor = Some(y); } y += (d * 0.95).max(0.03); } } if let Some(b) = floor { if !f.solid { cols[z * n + x].push(v.len() as u32); v.push(Spot { at: vec3(px, b, pz), high: 9.0 }); } } } }
    let pos = |i: u32| { let p = v[i as usize].at; (((p.x - a.lo.x) / H + 0.5) as i32, ((p.z - a.lo.z) / H + 0.5) as i32) }; let near = |i: u32| -> Vec<(u32, f32)> { let (x, z) = pos(i); let mut o = vec![]; for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, 2), (0, -2)] { let (q, r) = (x + dx, z + dz); if q < 0 || r < 0 || q >= n as i32 || r >= n as i32 { continue; } for &j in &cols[r as usize * n + q as usize] { o.push((j, v[j as usize].at.y - v[i as usize].at.y)); } } o };
    // On a room survey the whole route has to work standing up.
    let standing = both.is_some();
    let run = |back: bool, seen: &mut Vec<bool>, from: u32| {
        seen[from as usize] = true;
        flood_from(from, |i, queue| {
            for (j, _) in near(i) {
                if seen[j as usize] { continue; }
                let (a,b) = if back { (j,i) } else { (i,j) };
                if connected(&v[a as usize], &v[b as usize], standing, !standing) {
                    seen[j as usize] = true;
                    queue.push_back(j);
                }
            }
        });
    };
    let Some(from) = (0..v.len() as u32).min_by(|i, j| { let q = |i: u32| (v[i as usize].at - (start - Vec3::Y * 1.5)).length(); q(*i).total_cmp(&q(*j)) }) else { return (vec![], vec![], 0) };
    let (mut out, mut home) = (vec![false; v.len()], vec![false; v.len()]); run(false, &mut out, from); run(true, &mut home, from);
    if let Ok(q) = std::env::var("NEAR") { let q: Vec<f32> = q.split(',').map(|x| x.parse().unwrap()).collect(); let c = vec3(q[0], q[1], q[2]); // a little plan: heights in decimetres over c, * = reached
        for z in -16..=16 { let mut t = String::new(); for x in -22..=22 { let (px, pz) = (((c.x - a.lo.x) / H) as i32 + x, ((c.z - a.lo.z) / H) as i32 + z); if px < 0 || pz < 0 || px >= n as i32 || pz >= n as i32 { continue; } let k = cols[pz as usize * n + px as usize].iter().filter(|i| { let y = v[**i as usize].at.y - c.y; y > -0.3 && y < q.get(3).copied().unwrap_or(3.6) }).max_by(|i, j| v[**i as usize].at.y.total_cmp(&v[**j as usize].at.y)); t += &match k { Some(&i) => format!("{:3}{}", ((v[i as usize].at.y - c.y) * 10.0).round() as i32, if out[i as usize] { '*' } else { ' ' }), None => "  . ".into() }; } println!("{t}"); } }
    let groups = |want: &dyn Fn(usize) -> bool| { let mut seen = vec![false; v.len()]; let mut o = vec![]; for i in 0..v.len() { if seen[i] || !want(i) { continue; } let mut st = vec![i as u32]; seen[i] = true; let mut m = 0; let mut c = Vec3::ZERO; let mut edge = false; while let Some(k) = st.pop() { m += 1; let p = v[k as usize].at; c += p; if (p - start).abs().max_element() > half - 1.0 { edge = true; } for (j, up) in near(k) { if !seen[j as usize] && want(j as usize) && up.abs() < 0.8 { seen[j as usize] = true; st.push(j); } } } let area = m as f32 * H * H; if !edge { o.push((c / m as f32, area)); } } o.sort_by(|a, b| b.1.total_cmp(&a.1)); o };
    if let Some(points) = both {
        for (i, spot) in v.iter().enumerate() {
            if out[i] && home[i] && spot.high > 1.75 {
                points.push(spot.at);
            }
        }
    }
    let traps = groups(&|i| out[i] && !home[i]); let shut = groups(&|i| !out[i] && v[i].high > 1.2); FAR.with(|w| *w.borrow_mut() = v.iter().zip(&out).filter(|(q, o)| **o && q.high > 1.0).map(|(q, _)| q.at).collect()); (traps.into_iter().filter(|q| q.1 > 0.12).collect(), shut.into_iter().filter(|q| q.1 > 0.9).collect(), out.iter().filter(|q| **q).count())
}
#[test] fn walk_all() { let e = |k: &str| std::env::var(k).ok(); let half = e("SIZE").and_then(|v| v.parse().ok()).unwrap_or(24.0f32); let only = e("SCENE"); for id in ["bunker", "sewers", "dark", "aquarium", "caverns", "caves", "lot", "trailer"] { if only.as_deref().map(|o| o != id).unwrap_or(false) { continue; } let s = get(id).unwrap(); let seeds: Vec<u32> = e("SEED").map(|v| vec![v.parse().unwrap()]).unwrap_or(vec![7, 18, 3]);
    for seed in seeds { let at: Vec<Vec3> = if let Some(p) = e("POS") { let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); vec![vec3(q[0], q[1], q[2])] } else { let v = s.views(seed); let mut o = vec![s.spawn(seed).0]; /* the new cave: every kind of place, PART=k,n for one share of them */ if id == "caves" { let q: Vec<usize> = e("PART").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![0, 1]); o = v.iter().enumerate().filter(|(i, _)| i % q[1] == q[0]).map(|(_, q)| q.1).collect(); } o.extend(v.iter().rev().filter(|q| q.0.starts_with("far")).take(1).map(|q| q.1)); if let Some(q) = v.iter().find(|q| ["ossuary", "command", "stair", "hall"].contains(&q.0.as_str())) { o.push(q.1); } o };
        for p in at { let t = std::time::Instant::now(); let (tr, sh, n) = flood(&*s, seed, p, half); println!("{id} seed {seed} at {:.1},{:.1},{:.1}: {:.0} m2 walked in {:.0?}", p.x, p.y, p.z, n as f32 * H * H, t.elapsed()); for (c, a) in tr.iter().take(8) { println!("   TRAP {:.1} m2 at {:.1},{:.1},{:.1}", a, c.x, c.y, c.z); } for (c, a) in sh.iter().take(8) { println!("   shut {:.1} m2 at {:.1},{:.1},{:.1}", a, c.x, c.y, c.z); } } } } }

/// looks at a spot: which way is up, and what is solid. POS=x,y,z SCENE=castle DIR=x,z
#[test] fn spot() { let e = |k: &str| std::env::var(k).ok(); let Some(p) = e("POS") else { return }; let q: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let c = vec3(q[0], q[1], q[2]); let s = get(&e("SCENE").unwrap()).unwrap(); let seed = e("SEED").and_then(|v| v.parse().ok()).unwrap_or(7);
    let a = Aabb::around(c, vec3(8.0, 4.0, 8.0)); let pl = crate::trace::plan(&*s, seed, &a); let g = crate::grid::Grid::build(&pl.prims, &a); for p in &pl.prims { if (p.lo.cmple(c + 0.3) & p.hi.cmpge(c - 0.3)).all() && (p.layer > 5 || p.kind == crate::plan::Kind::Cast as u32) { println!("prim kind {} mat {} op {} layer {} seed {} pos {:.2} size {:.2}", p.kind, p.mat, p.op, p.layer, p.seed, p.pos, p.size); } } println!("panes near: {}", pl.panes.iter().filter(|q| (q.c - c).length() < 3.0).map(|q| format!("{:?} ", q)).collect::<String>()); let f = F { ps: pl.prims, g, solid: s.env().solid, thin: 0.0, relief: if matches!(s.id(), "caverns" | "caves") { Some(caverns::relief) } else { None } };
    let d: Vec<f32> = e("DIR").unwrap().split(',').map(|x| x.parse().unwrap()).collect(); let d = vec3(d[0], 0.0, d[1]).normalize();
    for i in -8..=16 { let mut l = format!("{:5.2} ", i as f32 * 0.25); for y in [-1.5, -1.3, -1.1, -0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 1.0] { let w = c + d * i as f32 * 0.25 + Vec3::Y * y; let u = s.up(seed, w); l += &format!("{:5.2}{} ", f.d(w), if u == Vec3::Y { ' ' } else { '!' }); } println!("{l}"); }
    let r = vec3(-d.z, 0.0, d.x); println!("across, at eye -0.6"); for i in -4..=6 { let mut l = format!("{:5.2} ", i as f32 * 0.25); for k in -12..=12 { l += &format!("{:5.2} ", f.d(c + d * i as f32 * 0.25 + r * k as f32 * 0.1 - Vec3::Y * 0.6)); } println!("{l}"); } }

/// does every place go on for ever? From the start as far as feet can go, four ways: always on from the place that lies furthest that way, and if that is a dead end from the next best. Until GOAL metres (300) or TRIES (30) looks round. Run: cargo test --release endless -- --nocapture --test-threads 1 (GOAL, SCENE, SEED, TRIES)
#[test] fn endless() { let e = |k: &str| std::env::var(k).ok(); let Some(goal) = e("GOAL").and_then(|v| v.parse::<f32>().ok()) else { return }; let tries: usize = e("TRIES").and_then(|v| v.parse().ok()).unwrap_or(30); let seed = e("SEED").and_then(|v| v.parse().ok()).unwrap_or(7);
    for s in all() { if e("SCENE").map(|o| !o.split(',').any(|x| x == s.id())).unwrap_or(BENCHES.contains(&s.id())) { continue; } let t = std::time::Instant::now(); let mut l = String::new();
        for d in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] { let start = s.spawn(seed).0; let mut open = vec![start]; let mut been: Vec<Vec3> = vec![]; let mut best = (0.0f32, start); let mut n = 0;
            while n < tries && best.0 < goal { let Some(k) = (0..open.len()).max_by(|a, b| (open[*a] - start).dot(d).total_cmp(&(open[*b] - start).dot(d))) else { break }; let at = open.swap_remove(k); if been.iter().any(|b| b.distance(at) < 9.0) { continue; } been.push(at); n += 1; flood(&*s, seed, at, 20.0);
                FAR.with(|f| { let f = f.borrow(); let mut rim: Vec<Vec3> = vec![]; for p in f.iter().filter(|p| { let m = (**p - at).abs(); let m = m.x.max(m.z); m > 16.0 && m < 19.0 }) { if rim.iter().all(|r| r.distance(*p) > 7.0) { rim.push(*p); } } for p in rim { let p = p + Vec3::Y * 1.6; let g = (p - start).dot(d); if g > best.0 { best = (g, p); } open.push(p); } }); }
            l += &format!("  {}{:.0} m in {n}{}", if d.x + d.z > 0.0 { "+" } else { "-" }, best.0, if best.0 < goal { format!(" STOPPED near {:.0},{:.0},{:.0}, {} ways still open", best.1.x, best.1.y, best.1.z, open.len()) } else { "".into() }); }
        println!("{:<11}{l}   {:.0?}", s.id(), t.elapsed()); } }

/// Where a walker can walk there must be room for a walker: the test that lands, saves and wakes (Body::clear) against the walk itself, in the true rock of a place. Bodies go about at random, stoop, turn where they are held; for each picture it is asked whether there is room where they are. The rock comes to them as in the game, LATE=4 pictures after it was asked for, and it is told how long they had to wait for it (that must be never). Run: ROAM=60 (seconds for each of eight) cargo test --release bodies_fit -- --nocapture (SCENE, SEED)
#[test] fn bodies_fit() { use crate::{engine::Feel, play::{Body, Turned, CRAWL, STAND, STOOP}}; let e = |k: &str| std::env::var(k).ok(); let Some(secs) = e("ROAM").and_then(|v| v.parse::<f32>().ok()) else { return }; let seed = e("SEED").and_then(|v| v.parse().ok()).unwrap_or(7); let s = get(e("SCENE").as_deref().unwrap_or("caves")).unwrap(); let mut at: Vec<Vec3> = vec![s.spawn(seed).0]; at.extend(s.views(seed).iter().map(|v| v.1)); let n = at.len(); let at: Vec<Vec3> = (0..8.min(n)).map(|k| at[k * n / 8.min(n)]).collect();
    let sums: Vec<_> = std::thread::scope(|t| { let hs: Vec<_> = at.iter().enumerate().map(|(k, p)| { let (s, p) = (&s, *p); t.spawn(move || { let a = Aabb::around(p, vec3(30.0, 10.0, 30.0)); let ps = crate::trace::plan(&**s, seed, &a).prims; let g = crate::grid::Grid::build(&ps, &a); let f = F { ps, g, solid: s.env().solid, thin: 0.0, relief: if matches!(s.id(), "caverns" | "caves") { Some(caverns::relief) } else { None } };
        let at_corner = |lo: Vec3| Feel { lo, step: 0.125, v: (0..32768).map(|i| f.d(lo + vec3((i % 32) as f32, (i / 32 % 32) as f32, (i / 1024) as f32) * 0.125)).collect() }; let block = |b: &Body| at_corner(crate::ground::corner(b.need().mid()));
        let mut b = Body::new(p - Vec3::Y * STAND, 0.0); let mut c = block(&b); let q = b.turn; let landed = b.alight(&Turned { f: &c, q }, &|_| true); let mut g = crate::ground::Ground::default(); let mut on: std::collections::VecDeque<(i32, Vec3, Vec<f32>)> = Default::default(); let (mut held, mut left) = (0.0, 0.0); let late: i32 = std::env::var("LATE").ok().and_then(|v| v.parse().ok()).unwrap_or(4); let (mut all, mut old, mut fit, mut run, mut worst) = (0, 0, 0, 0, (0, Vec3::ZERO, 0.0)); let mut r = seed.wrapping_mul(31) + k as u32; let mut dice = move || { r = r.wrapping_mul(1664525).wrapping_add(1013904223); (r >> 8) as f32 / 16777216.0 }; let (mut low, mut was) = (STAND, b.feet);
        for i in 0..(secs * 60.0) as i32 { while on.front().is_some_and(|o| o.0 <= i) { g.came(on.pop_front().map(|o| o.2)); } g.pass(&b.need(), 1.0 / 60.0 - left, 1.0 / 60.0); for lo in g.due() { g.asked(lo); on.push_back((i + late, lo, at_corner(lo).v)); } if i % 60 == 0 { if was.distance(b.feet) < 0.5 { b.yaw += 0.9 + dice() * 4.0; } was = b.feet; low = [STAND, STAND, STOOP, CRAWL + 0.05][(dice() * 4.0) as usize % 4]; } b.yaw += (dice() - 0.5) * 0.1; let m = (b.feet - p).abs(); if m.x.max(m.z) > 26.0 || m.y > 7.0 { b.yaw = (b.feet.x - p.x).atan2(b.feet.z - p.z); if m.x.max(m.z) > 27.5 || m.y > 8.0 { break; } }
            let wish = vec3(-b.yaw.sin(), 0.0, -b.yaw.cos()) * if i % 600 < 380 { 3.0 } else if i % 600 < 480 { 4.6 } else { 0.0 }; left = b.goes(&g, wish, low, 1.0 / 60.0); if i > 9 { held += left; } if let Some((f, _)) = g.known(&b.need(), Vec3::ZERO) { c = Feel { lo: f.lo, step: f.step, v: f.v.clone() }; } let t = Turned { f: &c, q }; if b.fall || b.climb { run = 0; continue; } all += 1; old += (t.at(b.feet + Vec3::Y * 0.32) > 0.05 && t.at(b.feet + Vec3::Y * b.high) > 0.03) as i32; if b.clear(&t).is_some() { fit += 1; run = 0; } else { run += 1; if run > worst.0 { worst = (run, b.feet, b.high); } } }
        (landed, all, old, fit, worst, b.feet.distance(p), held) }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    let (mut a, mut n, mut lost) = (0, 0, 0.0f32); for (p, (landed, all, old, fit, w, far, held)) in at.iter().zip(&sums) { println!("{} {p:.1}: landed {landed}, {all} pictures on the ground, the old two points {:.2} %, room {:.2} %, at worst {:.1} s without at {:.2} as tall as {:.2}; ended {far:.0} m off, waited {held:.2} s for the rock", s.id(), *old as f32 * 100.0 / (*all).max(1) as f32, *fit as f32 * 100.0 / (*all).max(1) as f32, w.0 as f32 / 60.0, w.1, w.2); a += all; n += fit; lost += held; } println!("room in {:.2} % of all", n as f32 * 100.0 / a as f32); assert!(n as f32 > a as f32 * 0.97 && lost < 0.05, "waited {lost} s for the rock"); }

}
#[cfg(test)] pub(super) use checks::{crawl_points, round_trip, flood};
