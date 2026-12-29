use super::*;
use std::time::Instant;

#[test]
fn survey() {
    let mut times = vec![];
    for (name, p, y, t) in Complex.views(7) {
        let mut plan = Plan::default();
        let a = Aabb::around(p, Complex.span());
        let start = Instant::now();
        Complex.plan(7, &a, &mut plan);
        times.push(start.elapsed());
        plan.finish(&a);
        println!("{name} {},{},{} {y} {t} {} solids", p.x, p.y, p.z, plan.prims.len());
    }
    times.sort();
    println!("median {:?}", times[times.len()/2]);
}
// Sweep a vertical capsule above the sole. Allow one riser at the toe.
fn check(plan: &Field, f: Frame, from: f32, to: f32, height: f32, what: &str) {
    let n = ((to-from)/0.12).ceil() as i32;
    for i in 0..=n {
        let base = f.at(0., 0., from+(to-from)*i as f32/n as f32);
        let a = Aabb::around(base+Vec3::Y*(height*0.5), vec3(0.4, height*0.5+0.42, 0.4));
        let local: Vec<_>=plan.near(base).filter(|p|a.hits(p.lo, p.hi)).copied().collect();
        let d = |h: f32|crate::sdf::map(&local, true, base+Vec3::Y*h).0;
        assert!(d(-0.22)<0. || d(-0.39)<0., "no floor {what} {base:?}");
        // The maximum of two overlapping cuts underestimates the distance
        // at a doorway. Check the body itself there.
        let mut y = 0.25;
        loop {
            let dist = d(y);
            assert!(dist>0., "centre blocked {what} {base:?}");
            if dist<0.251 {
                for k in 0..12 {
                    let angle = k as f32*PI/6.;
                    for r in [0.125, 0.25]{
                        let at = base+vec3(r*angle.cos(), y, r*angle.sin());
                        let (gap, m) = crate::sdf::map(&local, true, at);
                        if gap<=0. {
                            for part in local.iter().filter(|p|p.mat==m && p.lo.cmple(at).all() && p.hi.cmpge(at).all()) {
                                println!("contact layer {} kind {} at {:?} size {:?}", part.layer, part.kind, part.pos, part.size);
                            }
                        }
                        assert!(gap>0., "blocked {what} {base:?} at {at:?} mat = {m} d = {gap}");
                    }
                }
            }
            if y>=height-0.25 {break}
            y = (y+(dist-0.24).clamp(0.085, 0.32)).min(height-0.25);
        }
    }
}

fn walk(seed: u32) {
    let d = super::super::complex_map::first_entry(seed);
    let mut counts = [0;3];
    let start = Instant::now();
    for elevation in [-184., -164.] {
        let centre = world(d.at,elevation);
        let a = Aabb::around(centre, vec3(43., 9., 43.));
        let mut plan = Plan::default();
        Complex.plan(seed, &a, &mut plan);
        plan.finish(&a);
        let plan = Field::new(plan);
        for p in parcels(seed, &a) {
            for o in &p.openings {
                let f = Frame {p: world(origin(&p)+o.at, o.sill), q: Quat::from_rotation_y(yaw(o.normal))};
                if o.door==Door::Bricked||!a.grow(-2.).has(f.p) {continue}
                let mut raised = f;raised.p.y+=0.15;
                check(&plan, raised, -0.37, 0.37, if o.height<1.75 {0.85} else {1.75}, &format!("{seed} {:?}", o.door));
                counts[0]+=1;
            }
            for s in &p.spaces {
                let f = frame(&p, s);
                if let Shape::Stair {turns, steps_per_flight: n, well, flight_width} = s.shape {
                    let high = (s.floor[1]-s.floor[0]) as f32;
                    let split = s.landings.last().map_or(0.,|v|(*v-s.floor[0]) as f32);
                    let regular = (split/5.).round() as u16*4;
                    let station = |i:u16| if i<regular {1.25*i as f32}
                        else {split+(high-split)*(i-regular) as f32/(4*turns-regular).max(1) as f32};
                    for i in 0..turns*4 {
                        let q = f.on(0.,station(i),0.,-((i%4) as f32)*FRAC_PI_2);
                        if !a.grow(-4.).has(q.p) {continue}
                        let rise = (station(i+1)-station(i))/n as f32;
                        let mid = (well+flight_width) as f32*0.5;
                        check(&plan, q.on(mid, 0.14, -mid, 0.), -0.32, 0.32, 1.75, "landing");
                        for j in 0..n {
                            let z = well as f32*((j as f32+0.5)/n as f32-0.5);
                            let t = q.on((well+flight_width) as f32*0.5, (j+1) as f32*rise+0.14, z, 0.);
                            check(&plan, t, -0.04, 0.04, 1.75, "stair");
                        }
                    }
                    counts[2]+=1;
                } else if s.shape==Shape::Run {
                    let l = s.plan.half.x as f32-0.48;
                    if ![-l, l].iter().all(|&z|a.grow(-1.).has(f.at(0., 0., z))) {continue}
                    let crawl = s.usage=="Squeeze";
                    let q = f.on(0., if crawl {0.33} else {0.14}, 0., 0.);
                    check(&plan, q, -l, l, if crawl {0.85} else {1.75}, s.usage);
                    counts[1]+=1;
                }
            }
        }
    }
    println!("{seed} doors, runs, stairs {counts:?} in {:?}", start.elapsed());
    assert!(counts.iter().all(|&n|n>0));
}

#[test] fn walk_7() {walk(7)
}

#[test] fn walk_18() {walk(18)
}

#[test] fn walk_91() {walk(91)
}

struct Field {
    plan: Plan,
    cells: std::collections::HashMap<glam::IVec2, Vec<usize>>
}

fn cell(p: Vec3) -> glam::IVec2 {
    (vec2(p.x, p.z)/3.).floor().as_ivec2()
}

impl Field {
    fn new(plan: Plan) -> Self {
        let mut field = Self {plan, cells: Default::default()};
        for (i, p) in field.plan.prims.iter().enumerate() {
            let a = cell(p.lo-0.41);
            let b = cell(p.hi+0.41);
            for x in a.x..=b.x {
                for y in a.y..=b.y {
                    field.cells.entry(glam::ivec2(x, y)).or_default().push(i);
                }
            }
        }
        field
    }

    fn near(&self, p: Vec3) -> impl Iterator<Item = &Prim> {
        self.cells.get(&cell(p)).into_iter().flatten().map(|&i|&self.plan.prims[i])
    }
}

#[test]
fn overlapping_plans_agree() {
    for seed in [7, 18, 91] {
        let p = world(super::super::complex_map::first_entry(seed).at,-182.);
        let shared = Aabb::around(p, vec3(25., 12., 25.));
        let build = |offset| {
            let mut plan = Plan::default();
            Complex.plan(seed, &Aabb::around(p + offset, Complex.span()), &mut plan);
            plan.finish(&shared);
            assert!(!plan.prims.is_empty());
            plan.prims
        };
        let a = build(Vec3::X * 22.);
        let b = build(Vec3::NEG_X * 22.);
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(bytemuck::bytes_of(x), bytemuck::bytes_of(y));
        }
    }
}

#[test]
fn inspection_views() {
    let mut seen = std::collections::HashSet::new();
    let mut shot = |name: &str, eye: Vec3, y: f32, pitch: f32| {
        if seen.insert(name.to_owned()) {
            println!("CAM {name} {},{},{} {y} {pitch}", eye.x, eye.y, eye.z);
        }
    };
    for p in parcels(7, &Aabb::around(vec3(0.,-184.,0.), vec3(875., 125., 875.))) {
        for s in &p.spaces {
            let f = frame(&p, s);
            let a = yaw(-s.plan.axis);
            if s.lining=="Timber" {
                shot("Timber", f.at(0., 1.46, -2.8), a, -0.08);
            }
            if let Shape::Stair {well, flight_width, ..} = s.shape {
                let mid = (well+flight_width) as f32*0.5;
                shot("Stairs", f.at(mid, 1.55, -mid-0.45), a, 0.03);
                shot("Hoist", f.at(3.1, 1.55, -3.1), a-0.58, 0.39);
                shot("Upper", f.at(3.1, (s.floor[1]-s.floor[0]) as f32+1.57, -3.1), a-0.66, -0.68);
            }
        }
        for o in &p.openings {
            if o.door==Door::Sealed {
                let name = if p.work.is_some() {"Seal"} else {"Bulkhead"};
                shot(name, world(origin(&p)+o.at+o.normal*2.25, o.sill+1.56), yaw(o.normal), -0.14);
            }
        }
    }
}

#[test]
fn surface_shader() {
    use wgpu::naga::{front::wgsl, valid::*};
    let scene = format!("var<private> FOOT_: f32 = 0.004;\n{}", Complex.source());
    let src = crate::gpu::compose("trace", &scene, &["@", "trace.wgsl"], true)
        .replace("fld.", "u.");
    let module = wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&module)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
}

// Check the isolated room as well as the assembled field. An adjoining
// excavation must not be able to hide a blocked door or a leaking tank.
#[test]
fn fittings_and_water() {
    let mut sampled = [0; 6];
    for seed in [7, 18, 91] {
        for p in parcels(seed, &Aabb::around(vec3(0.,-184.,0.), vec3(1060., 125., 1060.))) {
            for s in &p.spaces {
                if s.shape != Shape::Room {continue}
                let kind = match s.usage {
                    "Bunks"|"Barracks"=>0, "Mess"=>1, "Workshop"=>2,
                    "Reservoir"|"Water"=>3, "Engines"=>4, "Kitchen"=>5, _=>continue
                };
                let mut plan = Plan::default();
                let f = frame(&p,s);
                let key = address(seed, p.owner, s.key.1);
                let mut b = Build {items:None,out:&mut plan, key, r:Rng::new(&[key,12])};
                let w = s.plan.half.y as f32-0.14;
                let l = s.plan.half.x as f32-0.13;
                b.room(&p,s,f,w,l,s.height as f32,key,0.48,0.24);
                sampled[kind]+=1;
                assert!(!plan.prims.is_empty(), "empty {} seed {seed} {:?} {w} {l}", s.usage, f.p);
                if kind==3 {
                    let pool = plan.waters.first().expect("missing cistern");
                    let c = (pool.hi+pool.lo)*0.5;
                    assert!(plan.wet_at(c,0.).is_some());
                    assert!(plan.wet_at(f.at(0.,0.08,-l+0.35),0.).is_none());
                }
                for door in p.openings.iter().filter(|o|o.pair.contains(&s.key) && o.door!=Door::Bricked) {
                    let d = f.q.conjugate()*(world(origin(&p)+door.at,door.sill)-f.p);
                    let side = d.x.abs()>w-0.28;
                    for i in 0..=8 {
                        let t = i as f32/8.;
                        let v = if side {vec3(d.x*(1.-t),0.,d.z)} else {vec3(d.x,0.,d.z+0.82*t)};
                        for y in [0.24,0.48,0.86,1.28,1.51] {
                            let at = f.at(v.x,y,v.z);
                            let (gap, m) = crate::sdf::map(&plan.prims,false,at);
                            assert!(gap>0.23, "{} seed {seed} at {:?} door {d:?} {v:?} {y} mat {m} dist {gap}",s.usage,f.p);
                        }
                    }
                }
            }
        }
    }
    println!("rooms {sampled:?}");
    assert!(sampled.iter().all(|&n|n>0));
}

// Each wing is one flood, starting on the feeder. A room whose first
// entrance was bricked up must still be reached through its neighbours.
#[test]
fn wing_graph() {
    use crate::scenes::walk::round_trip;
    for seed in [7,18,91] {
        let mut wings = 0;
        let mut rooms = 0;
        let mut doors = 0;
        let mut linked = 0;
        let start = Instant::now();
        let bounds = Aabb::around(vec3(0.,-184.,0.),vec3(850.,95.,850.));
        let parcels = parcels(seed,&bounds);
        let mut candidates = vec![];
        for p in &parcels {
            for hall in p.spaces.iter().filter(|s|matches!(s.usage,"Passage"|"Block")) {
                let wing: Vec<_> = p.openings.iter().filter(|o|o.pair[0]==hall.key &&
                    p.spaces.iter().any(|s|s.key==o.pair[1] && s.shape==Shape::Room)).collect();
                if wing.len()<2 {continue}
                let detour = wing.iter().any(|o|o.door==Door::Bricked);
                candidates.push((!detour,address(seed,p.owner,hall.key.1),p,hall,wing));
            }
        }
        candidates.sort_by_key(|v|(v.0,v.1));
        for (_,_,p,hall,wing) in candidates.into_iter().take(3) {
            let start = frame(p,hall);
            let half = hall.plan.half.x as f32+7.;
            let spots = round_trip(&Complex,seed,start.p+Vec3::Y*1.5,half);
            let near = |goal: Vec3|spots.iter().any(|v| {
                let delta = *v-goal;
                delta.y.abs()<0.29 && delta.x*delta.x+delta.z*delta.z<0.32*0.32
            });
            assert!(near(start.p),"no start {seed} {:?}",start.p);
            for entry in &wing {
                let room = p.spaces.iter().find(|s|s.key==entry.pair[1]).unwrap();
                let f = frame(p,room);
                let inside = spots.iter().any(|v| {
                    let d = f.q.conjugate()*(*v-f.p);
                    d.x.abs()<room.plan.half.y as f32-0.48 && d.y.abs()<0.26 &&
                        d.z.abs()<room.plan.half.x as f32-0.87
                });
                assert!(inside,"unreachable {} seed {seed} {:?} from {:?}",room.usage,f.p,start.p);
                rooms+=1;
                linked+=usize::from(entry.door==Door::Bricked);
                for o in p.openings.iter().filter(|o|o.pair[1]==room.key && o.door!=Door::Bricked) {
                    let mid = world(origin(p)+o.at,o.sill);
                    let across = world(o.normal,0.);
                    for t in [-0.54,0.,0.54] {
                        assert!(near(mid+across*t),"unreachable door {} {seed} {mid:?} t {t}",room.usage);
                    }
                    doors+=1;
                }
            }
            wings+=1;
        }
        println!("graph {seed}: {wings} wings, {rooms} rooms, {doors} doors, {linked} detours in {:?}",start.elapsed());
        assert!(wings>=2 && rooms>=4 && doors>=rooms && linked>0);
    }
}

#[test]
fn installed_sources() {
    use std::collections::BTreeSet;
    let mut kinds = BTreeSet::new();
    for seed in [7,18,91] {
        let window = Aabb::around(vec3(0.,-184.,0.),vec3(780.,80.,780.));
        for p in parcels(seed,&window) {
            for s in &p.spaces {
                let mut plan = Plan::default();
                let f = frame(&p,s);
                let key = address(seed,p.owner,s.key.1);
                let mut b = Build {items:None,out:&mut plan,key,r:Rng::new(&[key,12])};
                b.space(&p,s,f,s.height as f32+(s.floor[1]-s.floor[0]).max(0.) as f32,address(seed,p.owner,0));
                if !plan.drips.is_empty(){kinds.insert("drip");}
                for q in &plan.sounds {
                    assert!(q.pos.is_finite() && q.gain>0. && q.gain<=1.);
                    if matches!(q.kind,"choke"|"duct"|"motor"|"winding") {
                        // a pump recess is fed from the traction line of the tunnel it opens on
                        let feeder=|v:&super::super::complex_map::Space|v.fittings.iter().any(|i|i.kind=="Traction feeder");
                        let fed=p.arrivals(s).iter().any(|arm|p.spaces.iter().any(|v|v.key==arm.neighbour && feeder(v)));
                        assert!(p.work.is_some_and(|v|v.state.power) || feeder(s) || fed,
                            "{} sounds without power in {} ({:?})",q.kind,s.usage,s.shape);
                    }
                    if q.kind=="choke" {assert!(plan.lights.iter().any(|l|l.pos.distance(q.pos)<0.1))}
                    if q.kind=="motor" {assert!(plan.prims.iter().any(|v|v.mat==BARREL))}
                    if q.kind=="deep water" {assert!(!plan.waters.is_empty())}
                    kinds.insert(q.kind);
                }
            }
        }
    }
    println!("sounds {kinds:?}");
    for k in ["choke","duct","drip","deep water"] {assert!(kinds.contains(k))}
}

// Include both mouths. A flood can find a way round a blockage elsewhere
// in the network, so also sweep the actual crawl through every station.
#[test]
fn squeeze() {
    let mut total = 0;
    let mut length = 0.;
    let mut peak = 0f32;
    for seed in [7,18,91] {
        let region = Aabb::around(vec3(0.,-214.,0.),vec3(1200.,94.,1200.));
        let mut runs = vec![];
        for p in parcels(seed,&region) {
            for s in &p.spaces {
                if s.usage=="Squeeze" && s.lining=="Raw rock" {
                    let f = frame(&p,s);
                    let l = (s.plan.half.x as f32).hypot((s.floor[1]-s.floor[0]) as f32*0.5);
                    let mut one = Plan::default();
                    let key = address(seed,p.owner,s.key.1);
                    Build {items:None,out:&mut one,key,r:Rng::new(&[key,12])}
                        .space(&p,s,f,s.height as f32,address(seed,p.owner,0));
                    let cuts = one.prims.iter().filter(|p|p.mat==FRACTURE).count();
                    assert!(one.prims.iter().all(|p|p.kind!=crate::plan::Kind::Vault as u32));
                    runs.push((f,l,yaw(-s.plan.axis),cuts));
                }
            }
        }
        runs.sort_by(|a,b|a.0.p.length_squared().total_cmp(&b.0.p.length_squared()));
        assert!(runs.len()>=6);
        for (i,(f,l,yaw,parts)) in runs.into_iter().take(16).enumerate() {
            let area = Aabb::around(f.p,vec3(l+2.,3.,l+2.));
            let mut plan = Plan::default();
            Complex.plan(seed,&area,&mut plan);
            plan.finish(&area);
            let field = Field::new(plan);
            assert!(parts>0);
            total+=parts;
            length+=2.*l;
            peak=peak.max(parts as f32/(2.*l));
            if i==0 {
                let mut x = 0.;
                while x<2. && crate::sdf::map(&field.plan.prims,true,f.at(x,0.8,-1.)).0>0. {x+=0.002}
                let e = f.at(x-0.131,0.8,-1.);
                assert!((0.25..1.6).contains(&x));
                println!("close {seed} {},{},{} {} 0.12",e.x,e.y,e.z,yaw+1.14);
            }
            check(&field,f.on(0.,0.22,0.,0.),-l,l,0.85,"hewn crawl");
            if i==0 {
                for k in [-1.,1.] {
                    let start=f.at(0.,1.5,k*(l-0.6));
                    let target=f.at(0.,0.,-k*(l-0.6));
                    let points=crate::scenes::walk::crawl_points(&Complex,seed,start,2.*l+0.4);
                    assert!(points.iter().any(|p|p.distance(target)<0.36),
                        "crawl {seed} from {start:?} cannot reach {target:?}");
                }
            }
        }
    }
    println!("cuts {total} over {length:.1} m, {:.2}/m, peak {peak:.2}/m",total as f32/length);
}

// The hand release is reached from both faces of a real doorway. The
// closer cannot take the shortest way through somebody standing there.
#[test]
fn return_through_a_leaf() {
    let seed=18;
    let a=Aabb::around(world(super::super::complex_map::first_entry(seed).at,-184.),vec3(110.,25.,110.));
    let mut plan=Plan::default();
    Complex.plan(seed,&a,&mut plan);
    plan.finish(&a);
    for &door in &plan.things {
        let mut moving=crate::moving::Mechanisms::default();
        let f=Frame{p:door.pivot,q:Quat::from_rotation_y(door.yaw)};
        let mid=f.at(door.side()*door.width*0.5,0.,0.);
        let inside=f.at(door.side()*door.width*0.52,1.53,0.93);
        let outside=f.at(door.side()*door.width*0.52,1.53,-0.87);
        if moving.use_handle(&plan,inside,f.q*Vec3::NEG_X).is_none(){continue}
        let steps=|m:&mut crate::moving::Mechanisms,p|for _ in 0..100 {m.tick(&plan,p,1.69,1./60.)};
        steps(&mut moving,mid);
        assert!(moving.distance(mid+Vec3::Y)>0.27);
        steps(&mut moving,outside-1.53*Vec3::Y);
        if moving.distance(mid+Vec3::Y)>0. {continue}
        assert!(moving.use_handle(&plan,outside,f.q*Vec3::Z).is_some());
        steps(&mut moving,outside-1.53*Vec3::Y);
        assert!(moving.distance(mid+Vec3::Y)>0.29);
        return
    }
    panic!("no working return door");
}
