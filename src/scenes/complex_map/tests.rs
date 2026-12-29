use super::*;
use std::collections::{ HashMap, HashSet };

fn box_at(x: f64, z: f64, r: f64) -> Window { Window { centre: Point::metres(v(x, z)), half: V::splat(r), low: -65., high: 15. } }

fn check(parcels: &[Parcel], centre: Point) {
    let mut all = vec![];
    let mut owners = HashMap::new();
    let mut plots = vec![];
    let mut lookup = HashMap::new();
    for p in parcels {
        let d = p.origin.delta(centre);
        if let Some(a) = p.work { plots.push((d, a.plot)) }
        assert!(owners.insert(p.owner,p).is_none());
        let mut reached = HashSet::from([p.spaces[0].key]);
        for s in &p.spaces {
            assert!(lookup.insert(s.key, (d, s)).is_none());
            assert!(s.plan.half.y>=0.3&&s.height>=1.2);
            if let Shape::Stair { turns, steps_per_flight, .. } = s.shape {
                assert!((s.floor[1]-s.floor[0])/(4.*turns as f64*steps_per_flight as f64)<=0.2);
            } else { assert!((s.floor[1]-s.floor[0]).abs()<=s.plan.half.x*0.22) }
            if let Some(a) = p.work { for q in s.plan.corners() { let t = q-a.plot.centre;
                    assert!(v(t.dot(a.axis), t.dot(a.axis.perp())).abs().cmple(a.plot.half+1e-6).all(), "{:?} outside {:?}", s, a) } }
            let c=d+s.plan.centre;
            let dx=s.plan.extent(V::X);
            all.push((c.x-dx,c.x+dx,c.y,s.plan.extent(V::Y),d,s))
        }
        loop { let old = reached.len();
            for o in &p.openings {
                assert!(o.width>=0.6&&o.height>=1.2);

                if o.door!=Door::Bricked&&o.pair.iter().any(|k|reached.contains(k)) { reached.extend(o.pair) }
            }
            if reached.len()==p.spaces.len() && matches!(p.owner,Owner::Site(_)) || old==reached.len() { break }
        }
        assert!(p.spaces.iter().all(|s|reached.contains(&s.key)));
    }
    for p in parcels { for o in &p.openings { for k in o.pair {
                let Some(&(d, s)) = lookup.get(&k) else { assert_ne!(p.owner, k.0);
                    continue };
                let t = o.at+p.origin.delta(centre)-d-s.plan.centre;
                let x = t.dot(s.plan.axis); let z = t.dot(s.plan.axis.perp());
                assert!(x.abs()<=s.plan.half.x+1e-5&&z.abs()<=s.plan.half.y+1e-5, "{o:?} misses {s:?}");
                let [a, b] = s.floor;
                let level = if matches!(s.shape, Shape::Stair { .. }) {
                    s.landings.iter().fold((o.sill-a).abs().min((o.sill-b).abs()), |d,y|d.min((o.sill-y).abs()))
                } else { (o.sill-(a+(b-a)*(0.5+x/(2.*s.plan.half.x)))).abs() };
                assert!(level<=0.2&&o.height<=s.height, "{o:?} / {s:?}");
            } } }
    for (i, (d, a)) in plots.iter().enumerate() { for (e, b) in &plots[..i] { assert!(!a.overlaps(*b, *e-*d)) } }
    all.sort_by(|a, b|a.0.total_cmp(&b.0));
    for (i, &(_,right,ay,ar,d,a)) in all.iter().enumerate() { for &(l,_,by,br,e,b) in &all[i+1..] {
            if l>right { break }
            if (ay-by).abs()>ar+br{continue}
            if a.floor[0].max(a.floor[1])+a.height<=b.floor[0].min(b.floor[1])||b.floor[0].max(b.floor[1])+b.height<=a.floor[0].min(a.floor[1]) { continue }
            assert!(!a.plan.overlaps(b.plan, e-d)||[a.key.0,b.key.0].iter().any(|key|owners[key].openings.iter().any(|o|
                o.pair==[a.key,b.key]||o.pair==[b.key,a.key])), "unjoined {a:?} / {b:?}")
        } }
}
// Colour refinement on the access graph. No IDs, directions, dimensions,
// RNG state or insertion order. Equal signatures are potential duplicates.
fn signature(p: &Parcel) -> Vec<u32> {
    let mut labels: Vec<_>=p.spaces.iter().map(|s|hash(&s.usage.bytes().map(u32::from).collect::<Vec<_>>())).collect();
    let index: HashMap<_,_> = p.spaces.iter().enumerate().map(|(i,s)|(s.key,i)).collect();
    for _ in 0..8 {
        let mut next = vec![vec![]; labels.len()];
        for o in &p.openings { let [a, b] = o.pair.map(|k|index[&k]);
            for (i, j) in [(a, b), (b, a)] { next[i].push(hash(&[o.door as u32, labels[j]])) }
        }
        for (i, l) in next.iter_mut().enumerate() { l.sort();
            l.push(labels[i]);
            labels[i] = hash(l) }
    }
    labels.sort(); labels
}

#[test] fn survey() {
    let mut total = 0;
    let mut counts = [0; 3];
    let mut spaces = 0;
    let mut forms=[0usize;6];
    for seed in [7, 18, 3] {
        let mut seen = HashSet::new();
        for (x, z) in [(0., 0.), (-20000., -20000.), (400000., -700.)] {
            let big = box_at(x, z, 2550.);
            let small = box_at(x+31., z-21., 75.);
            let a = query(seed, small); let b = query(seed, big);
            assert_eq!(a, b.iter().filter(|p|p.hits(small)).cloned().collect::<Vec<_>>());
            assert_eq!(a, query(seed, small));
            check(&b, big.centre);
            network(&b, big.centre);
            let other = box_at(x-22., z+5., 75.);
            let reverse = query(seed, other);
            let common = |set: &[Parcel]|set.iter().filter(|p|p.hits(small)&&p.hits(other)).cloned().collect::<Vec<_>>();
            assert_eq!(common(&a), common(&reverse));
            assert_eq!(reverse, query(seed, other));
            for p in &b { spaces+=p.spaces.len();
                for s in &p.spaces {
                    for (i,usage) in ["Chord","Bypass","Siding","Timber frame","Telephone","Refuge"].iter().enumerate() {
                        if s.usage==*usage || s.fittings.iter().any(|f|f.kind==*usage){forms[i]+=1}
                    }
                    if !s.landings.is_empty(){
                        assert!(s.landings.windows(2).all(|ys|ys[1]-ys[0]>s.height));
                        assert!(s.landings.iter().all(|y|p.openings.iter().any(|o|o.pair.contains(&s.key)&&o.sill==*y)));
                    }
                }
                if let Some(w) = p.work {
                    counts[match w.purpose { "Outpost" => 0, "Fort" => 1, _ => 2 }]+=1;
                    assert!(seen.insert(signature(p)), "duplicate {:?} seed {seed}", p.owner); total+=1
                } }
        }
        println!("seed {seed}: {} different graphs", seen.len()); assert!(seen.len()>=500)
    }
    assert!(forms.iter().all(|&n|n>0));
    println!("chords, bypasses, sidings, shored cuts, telephone, refuges {forms:?}");
    println!("{total} works {counts:?}, {spaces} spaces");
}
// A cut window may lose outside paths. Require its central sites to
// communicate through the surrounding buffer and count independent loops.
fn network(data: &[Parcel], centre: Point) {
    let mut edges: HashMap<Cell, Vec<Cell>>=HashMap::new();
    let mut interior = vec![];
    for p in data { match p.owner {
            Owner::Site(k) => if p.origin.delta(centre).length()<1500. { interior.push(k) },
            Owner::Way(a, b) => {
                assert_eq!(p.openings.first().unwrap().pair[0], (Owner::Site(a), 0));
                assert_eq!(p.openings.last().unwrap().pair[1], (Owner::Site(b), 0));
                edges.entry(a).or_default().push(b);
                edges.entry(b).or_default().push(a);
            }
        } }
    let mut visited = HashSet::new();
    let mut todo = vec![interior[0]];
    let mut twice = 0;
    while let Some(k) = todo.pop() { if visited.insert(k) { twice+=edges[&k].len();
            todo.extend(&edges[&k]);
        } }
    assert!(interior.iter().all(|k|visited.contains(k)));
    let loops = twice/2+1-visited.len();
    assert!(loops>visited.len()/10);
    println!("{} connected sites, {} independent cycles", visited.len(), loops)
}

#[test] fn timing() {
    let mut samples = vec![];
    for i in 0..301 { let q = box_at((i%3) as f64*200000.-(i%17) as f64*28., (i%31) as f64*43., 75.);
        let start = std::time::Instant::now();
        std::hint::black_box(query([7, 18, 3][i%3], q));
        if i>0 { samples.push(start.elapsed().as_micros()) } }
    samples.sort();
    println!("300 warm queries, us median {} p95 {} max {}", samples[150], samples[285], samples[299])
}
