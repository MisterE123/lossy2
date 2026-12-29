// The plan worker already has the final water masks and the settled
// rock, including loose blocks. Use a local index for the many short
// contact probes. No plant enters the collision or walkable fields.
fn under_sky(seed: u32, a: &Aabb, plan: &mut Plan) {
    use crate::lvt::growth::{self, Grove, Site};
    static CACHE: Kept<(u32,[u32;3]),Arc<Grove>> = OnceLock::new();
    let mid = (a.lo+a.hi)*0.5;
    for lamp in plan.lights.iter().filter(|l| l.seed==Light::SKY) {
        let top=lamp.pos+Vec3::Y*1.4;
        let high=lamp.reach-5.;
        let c=top-Vec3::Y*high;
        let w=lamp.radius/0.6;
        let radius=1.45*w+1.75;
        let near=mid.clamp(c,top);
        if near.distance(mid)>radius+37. || !a.has(near) { continue }
        // The small arrival plan clips primitives at its edge. Leave a
        // partial catchment for the next, wider plan instead of caching
        // an incomplete bed for every subsequent visit.
        let area=Aabb{lo:c-vec3(radius,3.,radius),hi:top+vec3(radius,1.,radius)};
        if !a.has(area.lo.with_y(mid.y)) || !a.has(area.hi.with_y(mid.y)) {continue}
        let id=lamp.pos.to_array().map(f32::to_bits);
        let grove=once(&CACHE,(seed,id),3,|| {
            let now=std::time::Instant::now();
            let key=hash(&[seed,id[0],id[1],id[2]]);
            let mut rock=Plan::default();
            rock.prims.extend(plan.prims.iter().filter(|p|area.hits(p.lo,p.hi) && p.op!=Op::Paint as u32).copied());
            rock.finish(&area);
            let f=Field::over(rock.prims,area.lo,area.hi);
            let contact=|p:Vec3,n:Vec3| {
                let d=f.d(p);
                if d.abs()>0.065 {return None}
                let mut q=p-n*d;
                if d.abs()>0.004 {q-=n*f.d(q);}
                if plan.wet_at(q-Vec3::Y*0.018,0.25).is_some() {return None}
                Some(q)
            };
            // The aperture and the motes falling through it share the
            // feature seed. Sample its ledges independently of the floor.
            let feature=plan.alive.iter().find(|q|q.kind==1 && q.pos==top).map_or(key,|q|q.seed);
            let count=((w+1.3).powi(2)*58.).clamp(220.,2400.) as u32;
            let total=count+(high*w*4.).clamp(70.,520.) as u32;
            let probe=|i:u32| {
                let wall=i>=count;
                let seed=if wall {hash(&[seed,feature,0xc157,i-count])} else {hash(&[key,i])};
                let mut r=Rng::new(&[seed]);
                let dir=r.dir2();
                let hit=if wall {
                    let p=top-Vec3::Y*r.range(1.2,high.max(2.5)-0.8);
                    f.cast(p,dir,radius)
                } else {
                    // Loose blocks can rise several metres above the bed.
                    let at=c+dir*((w*1.42+1.)*r.f().sqrt());
                    let from=at+Vec3::Y*3.4;
                    let d=f.d(from);
                    if d<0. {
                        f.floor(at+Vec3::Y*high.min(7.))
                    } else {
                        f.floor_from(from,d)
                    }
                };
                let p=hit?;
                if p.y<c.y-1.4 {return None}
                let n=f.n(p);
                if n.y< -0.48 || (!wall && n.y<0.31) || (wall && n.dot(dir)> -0.48) {return None}
                let p=contact(p,n)?;
                let (light,drip)=disc_sky(lamp,p,n);
                if light<0.00015 {return None}
                let mat=f.who(p,&|_|false).1.map_or(0,|q|q.mat);
                if matches!(mat,ICE|CONC|WOOD|PIPE|ENAM|LENS) {return None}
                let x=if wall { Vec3::Y.reject_from_normalized(n).normalize_or(n.any_orthonormal_vector())*0.12 } else { n.any_orthonormal_vector()*0.15 };
                let y=n.cross(x);
                let at=p+n*if wall {0.065} else {0.04};
                let across=|v:Vec3| 0.13-f.d(at+v)-f.d(at-v);
                let hollow=if wall {across(x).max(across(y))} else {0.};
                let trap=if wall {ramp_day(0.,0.025,hollow)} else {ramp_day(-0.022,0.061,0.16-f.d(at+x)-f.d(at-x)-f.d(at+y)-f.d(at-y))};
                let wet=seep_water(p,drip);
                let ledge=ramp_day(-0.03,0.32,n.y);
                let niche=wall && wet>=0.35 && r.chance((0.12+0.88*trap.max(ledge))*wet*ramp_day(0.001,0.003,light));
                let off=flat(p-c).length();
                let fall=if wall {0.} else {1.-ramp_day(0.65*w,w*1.35+1.1,off)};
                let age=(0.51+gn(p*1.8+13.)*0.6+r.range(-0.21,0.21)).clamp(0.,1.);
                let sun=(top-p).normalize_or(Vec3::Y);
                Some(Site{p,n,sun,seed,light,water:wet,wall,niche,drip,trap,fall,age,stone:mat==BLOCK || wall})
            };
            // Collect in sample order. In particular, thread scheduling
            // must never decide which fern occupies a contested crack.
            let sites:Vec<Site>=std::thread::scope(|scope| {
                let probe=&probe;
                let width=total.div_ceil(6);
                let jobs:Vec<_>=(0..total).step_by(width as usize).map(|first|
                    scope.spawn(move ||(first..total.min(first+width)).filter_map(probe).collect::<Vec<_>>())
                ).collect();
                jobs.into_iter().flat_map(|j|j.join().unwrap()).collect()
            });
            let sampled=now.elapsed();
            let result=growth::grow(key,&sites,contact);
            if std::env::var_os("PROF").is_some() {
                eprintln!("ground {c:.2}: {} sites, {} knots in {:.1?} (probes {sampled:.1?})",sites.len(),result.len(),now.elapsed());
            }
            result
        });
        if grove.len()>0 {plan.groves.push(grove);}
    }
}
