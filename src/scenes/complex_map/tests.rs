use super::*;
use std::collections::{HashMap,HashSet};

// The survey owns the border crossings. An isolated site may be small,
// but a shipping district must have a path to the main interchange.
#[test]
fn connected_charters() {
    for (seed,k) in [(7,Cell::ZERO),(91,Cell::new(-3,5)),(18,Cell::new(108,-711))] {
        let c=basin::survey(seed,k);
        let mut stations=HashSet::from([0]);
        loop {
            let n=stations.len();
            for &(a,b,_) in &c.links {
                if stations.contains(&a)||stations.contains(&b){stations.extend([a,b]);}
            }
            if stations.len()==n {break}
        }
        for (j,d) in c.nodes.iter().enumerate().filter(|(_,d)|d.levels!=0){
            assert!(stations.contains(&j));
            for i in (-6..=4).filter(|&i|i!=0 && d.active(i)){
                let g=basin::deck(*d,i);
                let mut reached=HashSet::from([0]);
                loop {
                    let n=reached.len();
                    for e in &g.edges {
                        if reached.contains(&e.a)||reached.contains(&e.b){reached.extend([e.a,e.b]);}
                    }
                    if n==reached.len(){break}
                }
                assert_eq!(reached.len(),g.pts.len());
            }
        }
    }
}

// Follow the real doors and cross-parcel shaft references in both directions.
// A clipped trunk may legitimately end at a station outside the query.
#[test]
fn survey(){
    for seed in [7,18,91] {
        let at=Point::metres(first_entry(seed).at);
        let q=Window{centre:at,half:V::splat(36.),low:-310.,high:650.};
        let parcels=query(seed,q);
        assert_eq!(parcels,query(seed,q));
        let mut nodes=HashMap::new();
        let mut graph=HashMap::<Key,Vec<Key>>::new();
        for p in &parcels {
            for s in &p.spaces {
                assert!(nodes.insert(s.key,(p,s)).is_none());
            }
            for o in &p.openings {
                if o.door==Door::Bricked {continue}
                let [a,b]=o.pair;
                graph.entry(a).or_default().push(b);
                graph.entry(b).or_default().push(a);
            }
        }
        let mut stack=vec![nodes.iter().find(|(_,(_,s))|s.usage=="Hoist").unwrap().0.to_owned()];
        let mut seen=HashSet::new();
        while let Some(k)=stack.pop(){
            if seen.insert(k){stack.extend(graph[&k].iter().copied())}
        }
        for (k,(p,s)) in &nodes{
            assert!(seen.contains(k),"disconnected {:?} {}",p.owner,s.usage);
            assert!(s.height>=1.2 && s.plan.half.min_element()>0.3);
            if let Shape::Stair{turns,steps_per_flight,..}=s.shape {
                assert!((s.floor[1]-s.floor[0])/(4.*turns as f64*steps_per_flight as f64)<=0.2);
            }
        }
        for p in &parcels {for o in &p.openings {for k in o.pair {
            let Some(&(other,s))=nodes.get(&k) else{assert_ne!(p.owner,k.0);continue};
            let t=o.at+p.origin.delta(other.origin)-s.plan.centre;
            let x=t.dot(s.plan.axis);
            assert!(x.abs()<=s.plan.half.x+1e-5 && t.dot(s.plan.axis.perp()).abs()<=s.plan.half.y+1e-5,"{} {:?}",s.usage,o);
            let [a,b]=s.floor;
            let error=if matches!(s.shape,Shape::Stair{..}) {
                s.landings.iter().fold((o.sill-a).abs().min((o.sill-b).abs()),|e,y|e.min((o.sill-y).abs()))
            }else{(o.sill-(a+(b-a)*(0.5+x/(2.*s.plan.half.x)))).abs()};
            assert!(error<0.2,"{} {:?} {}",s.usage,o,error);
        }}}
    }
}
