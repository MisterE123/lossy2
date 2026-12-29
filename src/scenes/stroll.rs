//! CPU-only route recording. Only the draw and the retrospective log see
//! the map. Navigation gets a collision field and a history of footsteps.
use super::{complex::{ self, Inventory }, complex_map::*, walk::{ self, Spot, F }};
use crate::{ground::Need, plan::{ Aabb, Plan, Rng }, play::{ Body, Field, Turned, STAND }, way::Step};
use glam::*;
use std::{cell::Cell, collections::{ HashMap, HashSet }, fmt::Write, f32::consts::PI};

const DT: f32 = 0.05;
const GRID: f32 = 0.30;
const R: i32 = 30;

fn centre(p: &Parcel, s: &Space) -> DVec2 { p.origin.delta(Point::metres(DVec2::ZERO))+s.plan.centre }
fn floor(s: &Space, x: f64) -> f64 { s.floor[0]+(s.floor[1]-s.floor[0])*(0.5+x/(2.*s.plan.half.x)) }
fn area(s: &Space) -> f64 {
    let a = 4.*s.plan.half.x*s.plan.half.y;
    if let Shape::Stair { turns, well, flight_width: w, .. } = s.shape {
        let apron = a-(well+2.*w).powi(2);
        apron*(2+s.landings.len()) as f64+4.*turns as f64*w*(well+w)
    } else { a }
}
// Invert the cumulative area, including repeated floors in a stair tower.
fn draw(map: &[Parcel], seed: u32, k: u32) -> Vec3 {
    let mut r = Rng::new(&[seed, k]);
    let mut ticket = map.iter().flat_map(|p|&p.spaces).map(area).sum::<f64>()*r.f() as f64;
    let mut unit = || r.f() as f64;
    for p in map {
        for s in &p.spaces {
            if ticket >= area(s) { ticket -= area(s);continue }
            let (offset, y) = if let Shape::Stair { turns, well, flight_width: w, steps_per_flight: n } = s.shape {
                let b = well/2.+w;
                let run = well+w;
                let flights = 4.*turns as f64;
                if ticket<flights*run*w {
                    let i = (ticket/(run*w)).floor();
                    let along = unit()*run;
                    let step = ((along-w)/well*n as f64).ceil().max(0.);
                    let v = dvec2(along-b, -b+unit()*w);
                    (DVec2::from_angle(i*std::f64::consts::FRAC_PI_2).rotate(v),
                    s.floor[0]+(s.floor[1]-s.floor[0])*(i+step/n as f64)/flights)
                } else {
                    let a = 4.*(s.plan.half.x.powi(2)-b*b);
                    let level = ((ticket-flights*run*w)/a).floor() as usize;
                    let v = loop {
                        let v = (dvec2(unit(), unit())*2.-1.)*s.plan.half;
                        if v.abs().max_element() >= b { break v }
                    };
                    (v, if level<2 { s.floor[level] } else { s.landings[level-2] })
                }
            } else {
                let v = (dvec2(unit(), unit())*2.-1.)*s.plan.half;
                (v, floor(s, v.x))
            };
            let v = centre(p, s)+s.plan.axis.rotate(offset);
            return vec3(v.x as f32, y as f32, v.y as f32)
            }
    }
    unreachable!()
}

// Same 125 mm lattice and trilinear interpolation as Feel. Only evaluate
// corners actually touched by the body. Refresh the plan well before its edge.
struct Patch { f: F, mid: Vec3, samples: Vec<Cell<f32>> }
const DIM: IVec3 = ivec3(224, 112, 224);
impl Patch {
    fn new(seed: u32, at: Vec3, log: &mut Inventory) -> Self {
        Self::for_scene(seed, at, log, false)
    }
    fn for_scene(seed: u32, at: Vec3, log: &mut Inventory, aquarium: bool) -> Self {
        let mid = (at*8.).round()/8.;
        let bounds = Aabb::around(mid, DIM.as_vec3()/16.+2.);
        let mut plan = Plan::default();
        if aquarium {
            use super::aquarium::{landscape, Detail};
            landscape(seed, [0,0], &bounds, Detail::Inside, &mut plan);
            for g in &plan.panes {
                let x = g.x.normalize();
                let y = g.y.normalize();
                let q = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
                plan.prims.push(crate::plan::Prim::cuboid(g.c, q, vec3(g.x.length(), g.y.length(), (g.glow*0.5).max(0.064)), 0.));
            }
        } else {
            complex::build(seed, &bounds, &mut plan, Some(log));
        }
        plan.finish(&bounds);
        let f = if aquarium { F::open(plan.prims, &bounds) } else { F::complex(plan.prims, &bounds) };
        Self { f, mid, samples: vec![Cell::new(f32::NAN);DIM.element_product() as usize] }
    }

    fn turned(&self) -> Turned<'_>{Turned { f: self, q: Quat::IDENTITY }}
    fn sample(&self, i: IVec3) -> f32 {
        let j = i+DIM/2;
        if j.cmplt(IVec3::ZERO).any() || j.cmpge(DIM).any() { return 0. }
        let v = &self.samples[(j.x+DIM.x*(j.y+DIM.y*j.z)) as usize];
        if v.get().is_nan() { v.set(self.f.d(self.mid+i.as_vec3()/8.)) }
        v.get()
    }
}
impl Field for Patch {
    fn holds(&self, n: &Need) -> bool { [n.lo, n.hi].iter().all(|p|(*p-self.mid).abs().cmplt(DIM.as_vec3()/16.-0.125).all()) }
    fn tell(&self, p: Vec3) -> Option<f32>{self.holds(&Need { lo: p, hi: p }).then(|| self.at(p))}
    fn at(&self, p: Vec3) -> f32 {
        let q = (p-self.mid)*8.;
        let i = q.floor().as_ivec3();
        let t = q-i.as_vec3();
        let x = |o|self.sample(i+o).lerp(self.sample(i+o+IVec3::X), t.x);
        let y = |o|x(o).lerp(x(o+IVec3::Y), t.y);
        y(IVec3::ZERO).lerp(y(IVec3::Z), t.z)
    }

    fn grad(&self, p: Vec3) -> Vec3 { let d = |a: Vec3|self.at(p+a*0.06)-self.at(p-a*0.06);vec3(d(Vec3::X), d(Vec3::Y), d(Vec3::Z)).normalize_or(Vec3::Y) }
}

// Follow a floor locally instead of surveying every storey in the column.
fn probe(f: &F, p: Vec3) -> Option<Spot> {
    let d = |h|f.d(p+Vec3::Y*h);
    let mut y = 0.45;
    for _ in 0..16 {
        let gap = d(y);
        if gap<0.012 { break }
        y -= gap;
        if y< -0.38 { return None }
    }
    if y>0.38 || d(y)>0.03 { return None }
    let mut h = 0.32;
    for _ in 0..12 {
        let gap = d(y+h);
        if gap<0.03 { break }
        if gap<0.215 && h<1.55 { break }
        h += gap.min(0.43);
        if h >= 1.85 { break }
    }
    (h>0.65).then_some(Spot { at: p+Vec3::Y*y, high: h })
}

struct Node { spot: Spot, parent: usize, dist: f32 }
// A local, eight-neighbour version of the walk flood. Keep the predecessor
// of every reachable floor sample. No jumps or one-way drops.
fn path(f: &F, b: &Body, trail: &[Vec3], blocked: &[Vec3], r: &mut Rng) -> Vec<Vec3> {
    let mut nodes = vec![Node {spot: Spot { at: b.feet, high: b.high+0.15 }, parent: 0, dist: 0.}];
    let mut seen = HashSet::from([IVec3::ZERO]);
    let mut best = (f32::NEG_INFINITY, 0);
    let near: Vec<_> = trail.iter().copied().filter(|p|p.distance(b.feet)<14.).collect();
    let approach = r.chance(0.24);
    let turn = if r.chance(0.5) { 1. } else { -1. };
    walk::flood_from(0, |i, queue| {
        let Node { spot, dist, .. } = nodes[i];
        let prev = spot.at;
        for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
            let p = prev+vec3(dx as f32, 0., dz as f32)*GRID;
            let delta = p-b.feet;
            if delta.xz().length()>R as f32*GRID || delta.y.abs()>3.8 { continue }
            let key = (delta*vec3(1./GRID, 1.5, 1./GRID)).round().as_ivec3();
            if !seen.insert(key) || blocked.iter().any(|q|q.distance_squared(p)<0.24) { continue }
            let Some(next) = probe(f, p) else { continue };
            if !walk::connected(&spot, &next, false, false) || !walk::connected(&next, &spot, false, false) { continue }
            let length = dist+prev.distance(next.at);
            let j = nodes.len();
            nodes.push(Node { spot: next, parent: i, dist: length });
            queue.push_back(j);
            if length<1.8 { continue }
            let fresh = near.iter().map(|q|q.distance_squared(next.at)).fold(16., f32::min).sqrt();
            if fresh<1.45 { continue }
            let d = delta.xz().normalize_or_zero();
            let side = d.dot(vec2(b.yaw.cos(), -b.yaw.sin()))*turn;
            // Sometimes walk up to an obstruction. Otherwise keep a little
            // elbow room and prefer to continue in the direction of travel.
            let clearance = f.d(next.at+Vec3::Y*0.65).min(0.68);
            let forward = d.dot(vec2(-b.yaw.sin(), -b.yaw.cos()));
            let score = fresh-0.19*length+0.62*side+0.52*forward+0.12*r.f()
            +if approach { -clearance } else { 0.65*clearance };
            if score>best.0 { best = (score, j) }
        }
    });
    let mut i = best.1;
    let mut points = vec![];
    while i != 0 { points.push(nodes[i].spot.at);i = nodes[i].parent }
    points.reverse();
    points
}

fn atlas(seed: u32) -> Vec<Parcel> {
    let mut all = query(seed, Window { centre: Point::metres(DVec2::ZERO), half: DVec2::splat(2000.), low: f64::NEG_INFINITY, high: f64::INFINITY });
    for p in &mut all {
        let origin = p.origin.delta(Point::metres(DVec2::ZERO));
        p.spaces.retain(|s|(origin+s.plan.centre).abs().max_element() <= 2000.);
    }
    all.retain(|p|!p.spaces.is_empty());
    all
}

fn angle(x: f32) -> f32 { (x+PI).rem_euclid(2.*PI)-PI }
fn record(steps: &mut Vec<Step>, b: &Body) {
    let p = b.feet;
    let v = b.vel;
    steps.push([steps.len() as f32*DT, p.x, p.y, p.z, b.yaw, b.pitch, b.high, v.x, v.y, v.z, 1., 0.]);
}

fn feet(s: &Step) -> Vec3 { vec3(s[1], s[2], s[3]) }

struct Walk {
    #[cfg(test)]
    controls: Vec<(Vec3, bool, Vec3)>,
    steps: Vec<Step>, log: Inventory, head: String, stop: &'static str, start: u32,
}
// Commit a step only after the body has taken it safely. A failed step
// closes that approach for the next flood, never the starting draw.
fn go(seed: u32, k: u32, metres: f32) -> Result<Walk, String> {
    travel(seed, k, metres, None)
}

fn travel(seed: u32, mut k: u32, metres: f32, seconds: Option<f32>) -> Result<Walk, String> {
    let aquarium = seconds.is_some();
    let map = if aquarium { vec![] } else { atlas(seed) };
    let mut head = match seconds {
        Some(t) => format!("# aquarium seed {seed} requested {k} seconds {t}\n"),
        None => format!("# complex seed {seed} requested {k} metres {metres}\n"),
    };
    let mut log = Inventory::new();
    let (mut b, mut patch) = loop {
        let p = if aquarium { super::aquarium::draw_start(seed,k) } else { draw(&map, seed, k) };
        let f = Patch::for_scene(seed, p, &mut log, aquarium);
        let mut b = Body::new(p, 0.);
        if b.alight(&f.turned(), &|q|q.feet.xz() == p.xz() && (q.feet.y-p.y).abs()<0.32) {
            break (b, f)
        }
        writeln!(head, "# skipped {k} at {p:.3} no body on drawn floor").unwrap();
        k = k.checked_add(1).ok_or("start overflow")?;
    };
    writeln!(head, "# start {k}").unwrap();
    drop(map);
    let mut r = Rng::new(&[seed, k, 1]);
    b.yaw = r.range(-PI, PI);
    let mut steps = vec![];
    #[cfg(test)]
    let mut controls = vec![];
    record(&mut steps, &b);
    let mut trail = vec![b.feet];
    let mut blocked = vec![];
    let mut crumbs = vec![b.feet];
    let mut distance = 0.;
    let mut look = 0.;
    let mut misses = 0;
    let mut stop = "complete";
    'walk: while distance<metres {
        if (b.feet-patch.mid).abs().cmpgt(vec3(4., 2., 4.)).any() { patch = Patch::for_scene(seed, b.feet, &mut log, aquarium) }
        let mut route = path(&patch.f, &b, &trail, &blocked, &mut r);
        // Retrace the actual way out of a blind branch, testing for new
        // reachable ground after each short leg. Never move to a crumb.
        let returning = route.is_empty();
        if returning {
            while route.len()<10 && !crumbs.is_empty() {
                let p = crumbs.pop().unwrap();
                if p.distance(b.feet)>0.4 { route.push(p) }
            }
        }
        if route.is_empty() {stop = if misses>0 { "blocked approach" } else { "no fresh floor or return" };break}
        let mut i = 0;
        let scan = if distance >= look {
            look = distance+r.range(6., 14.);
            let sign = if r.chance(0.5) { 1. } else { -1. };
            let pitch = if r.chance(0.5) { 0.96 } else { -1.04 };
            Some((b.yaw, sign, pitch))
        } else { None };
        let mut last = b.feet;
        let mut idle = 0;
        for tick in 0..600 {
            let delta = route[i]-b.feet;
            let dir = delta.xz().normalize_or_zero();
            let ahead = (-dir.x).atan2(-dir.y);
            let mut yaw = ahead;
            let mut pitch = -0.11;
            let mut pause = false;
            if let Some((base, sign, elev)) = scan {
                let t = tick as f32*DT;
                if t<5. {
                    let wave = (t*PI/5.).sin();
                    yaw = base+sign*1.55*(t*2.*PI/5.).sin();
                    pitch = elev*wave*wave;
                    pause = true;
                }
            }
            let diff = angle(yaw-b.yaw);
            b.yaw = angle(b.yaw+diff.clamp(-0.065, 0.065));
            b.pitch += (pitch-b.pitch).clamp(-0.038, 0.038);
            pause |=  diff.abs()>0.68;
            let wish = if pause { Vec3::ZERO } else { vec3(dir.x, 0., dir.y)*1.36 };
            let mut next = b.clone();
            next.grip = idle>8 && delta.y>0.05;
            next.step(&patch.turned(), wish, STAND, DT);
            let d = next.feet-b.feet;
            if (next.fall && !next.climb) || d.xz().length()>0.12 || d.y.abs()>0.38 || next.clear(&patch.turned()).is_none() {
                blocked.push(route[i]);misses += 1;
                if returning || misses >= 5 {stop = if next.fall { "drop" } else { "body clearance" };break 'walk}
                break
            }
            #[cfg(test)]
            controls.push((wish, next.grip, patch.mid));
            b = next;
            record(&mut steps, &b);
            distance += d.xz().length();
            if distance >= metres || seconds.is_some_and(|t| (steps.len()-1) as f32 * DT >= t) { break 'walk }
            if b.feet.distance(*trail.last().unwrap())>0.4 {
                trail.push(b.feet);
                if !returning { crumbs.push(b.feet) }
                misses = 0
            }
            if !pause { idle += 1 }
            if b.feet.distance(last)>0.18 { idle = 0;last = b.feet }
            if idle>25 || tick == 599 {
                blocked.push(route[i]);misses += 1;
                if returning || misses >= 5 { stop = "no headway";break 'walk }
                break
            }
            while i<route.len() && b.feet.xz().distance(route[i].xz())<if i+1 == route.len() { 0.18 } else { 0.47 }{ i += 1 }
            if i == route.len() { break }
        }
    }
    if steps.len() == 1 { record(&mut steps, &b) }
    writeln!(head, "# end {stop} at {:.3}", b.feet).unwrap();
    Ok(Walk {
        #[cfg(test)]
        controls,
        steps, log, head, stop, start: k})
}

// At a threshold use the nearest floor, including sloped runs. Do not
// charge the same footstep to both sides of an overlapping doorway.
fn locate<'a>(map: &'a [Parcel], at: Vec3) -> Option<(&'a Parcel, &'a Space)> {
    let mut best = None;
    let mut cost = 0.65;
    for p in map {
        let local = at.xz().as_dvec2()-p.origin.delta(Point::metres(DVec2::ZERO));
        for s in &p.spaces {
            let d = local-s.plan.centre;
            let x = d.dot(s.plan.axis);
            let out = (dvec2(x, d.perp_dot(s.plan.axis)).abs()-s.plan.half).max(DVec2::ZERO).length();
            if out>cost { continue }
            let y = at.y as f64;
            let dy = if s.shape == Shape::Run { (y-floor(s, x)).abs() } else { (y-y.clamp(s.floor[0], s.floor[1])).abs() };
            let score = out+dy*0.55;
            if score<cost { cost = score;best = Some((p, s)) }
            }
    }
    best
}

impl Walk {
    fn report(&mut self, seed: u32) -> (String, String) {
        let first = feet(&self.steps[0]);
        let (mut lo, mut hi) = (first, first);
        for p in self.steps.iter().map(feet) { lo = lo.min(p);hi = hi.max(p) }
        let map = query(seed, Window { centre: Point::metres(((lo+hi)*0.5).xz().as_dvec2()), half: ((hi-lo)*0.5).xz().as_dvec2()+2., low: lo.y as f64-2., high: hi.y as f64+2. });
        let mut text = self.head.clone();
        text += "# second\tx y z\tparcel\tspace\tuse\tm2\tcount\tthings\n";
        let mut rooms = HashSet::new();
        let mut uses = HashSet::new();
        let mut lists = HashMap::new();
        let (mut walked, mut bare, mut gap, mut longest, mut pairs) = (0., 0., 0., 0f32, 0usize);
        let mut prev = first;
        let mut place = String::new();
        for (i, line) in self.steps.iter().enumerate() {
            let at = feet(line);
            let d = at.xz().distance(prev.xz());
            prev = at;
            walked += d;
            let mut purpose = false;
            let due = i%20 == 0 || i+1 == self.steps.len();
            if let Some((p, s)) = locate(&map, at) {
                let items = self.log.get_mut(&s.key).expect("planned space");
                items.sort_unstable();
                purpose = !items.is_empty() || s.gauge.is_some() || matches!(s.shape, Shape::Stair { .. });
                if s.shape == Shape::Run && items.is_empty() { bare += d }
                if s.shape == Shape::Room && rooms.insert(s.key) {
                    uses.insert(s.usage);
                    let n = lists.entry(items.clone()).or_insert(0usize);
                    pairs += *n;
                    *n += 1;
                }
                if due {
                    place = format!("{} {:?}/{}", s.usage, p.owner, s.key.1);
                    writeln!(text, "{:.2}\t{at:.3}\t{} {:?}\t{}\t{}\t{:.2}\t{}\t{}", line[0], p.work.map_or(if matches!(p.owner, Owner::Way(..)) { "Way" } else { "Junction" }, |w|w.purpose), p.owner, s.key.1, s.usage, area(s), items.len(), items.join(",")).unwrap();
                }
            } else if due { place = "unmapped".into();writeln!(text, "{:.2}\t{at:.3}\tunmapped\t-\t-\t-\t-\t-", line[0]).unwrap() }
            gap = if purpose { 0. } else { gap+d };longest = longest.max(gap);
        }
        let end = if self.stop == "complete"{ "-".into() } else { format!("{} at {prev:.1} {place}", self.stop) };
        let bare_share = if walked == 0. { "n/a".into() } else { format!("{:.1}%", 100.*bare/walked) };
        let row = format!("| {seed} | {} | {walked:.1} | {end} | {} | {bare_share} | {longest:.1} | {} | {pairs} |", self.start, rooms.len(), uses.len());
        writeln!(text, "# {row}").unwrap();
        (text, row)
    }

    fn way(&self) -> String {
        let mut way = self.head.clone();
        for step in &self.steps {
            for x in step { write!(way, "{x} ").unwrap() }
            way.push('\n');
        }
        way
    }
}

pub fn command(seed: u32, get: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    if get("scene").as_deref() == Some("aquarium") {
        let k = get("start").and_then(|s|s.parse().ok()).ok_or("expected --start K")?;
        let seconds = get("seconds").and_then(|s|s.parse::<f32>().ok()).filter(|n|n.is_finite() && *n>0.).ok_or("expected positive --seconds")?;
        let out = get("out").ok_or("expected --out FILE")?;
        let walk = travel(seed,k,f32::INFINITY,Some(seconds))?;
        std::fs::write(&out,walk.way()).map_err(|e|e.to_string())?;
        print!("{}",walk.head);
        if walk.stop!="complete" {return Err(format!("{} at {} seconds",walk.stop,walk.steps.last().unwrap()[0]))}
        return Ok(());
    }
    if get("scene").as_deref() != Some("complex") { return Err("expected --scene complex or aquarium".into()) }
    let k = get("start").and_then(|v|v.parse().ok()).ok_or("expected --start K")?;
    let metres = get("metres").and_then(|v|v.parse::<f32>().ok()).filter(|m|m.is_finite() && *m>0.).ok_or("expected positive --metres")?;
    let out = get("out").ok_or("expected --out FILE")?;
    let mut walk = go(seed, k, metres)?;
    let (text, row) = walk.report(seed);
    std::fs::write(&out, walk.way()).map_err(|e|e.to_string())?;
    std::fs::write(format!("{out}.txt"), text).map_err(|e|e.to_string())?;
    print!("{}{row}\n", walk.head);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_follows_the_written_way() {
        let walk = go(7, 0, 12.).unwrap();
        let way = crate::way::read(&walk.way());
        assert_eq!(way, walk.steps);
        assert_eq!(way.len(), walk.controls.len() + 1);
        assert_eq!(walk.stop, "complete");
        let mut log = Inventory::new();
        let mut patch = Patch::new(7, walk.controls[0].2, &mut log);
        let mut b = Body::new(feet(&way[0]), way[0][4]);
        b.high = way[0][6];
        for (pair, &(wish, grip, mid)) in way.windows(2).zip(&walk.controls) {
            if patch.mid != mid {
                patch = Patch::new(7, mid, &mut log);
            }
            let field = patch.turned();
            let s = pair[1];
            assert!(s[0] > pair[0][0]);
            assert!(angle(s[4] - pair[0][4]).abs() <= 0.066);
            b.yaw = s[4];
            b.pitch = s[5];
            b.grip = grip;
            b.step(&field, wish, STAND, DT);
            assert_eq!(b.feet, feet(&s));
            assert_eq!(b.high, s[6]);
            assert!(!b.fall && b.clear(&field).is_some());
            // ROUTE interpolates between samples.
            let mut between = b.clone();
            between.feet = feet(&pair[0]).lerp(b.feet, 0.5);
            between.high = (pair[0][6] + b.high) * 0.5;
            assert!(between.clear(&field).is_some());
        }
        assert!(patch.at(b.feet - Vec3::Y * 0.15) < 0.03);
    }
}

#[cfg(test)]
#[path="routes.rs"] mod routes;
