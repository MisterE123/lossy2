// A weathered heap has a rock core. Its second, smoother profile is
// the accumulated organic horizon. Water fills the low spots first.
// Elsewhere make shallow lenses on the actual shelves, buried well into
// their supports. Both go through the ordinary field, splats and feet.
fn sediment(plan:&Plan, f:&Field, c:Vec3, w:f32, key:u32)->Vec<Prim> {
    let mut bed=Vec::new();
    for q in &f.ps {
        if q.mat==RUBBLE && q.kind==1 && q.par.z<0. && q.par.z> -9. &&
           q.par.y==0. && (q.pos+Vec3::Y*q.par.x).distance(c)<0.35*w {
            let mut cap=*q;
            cap.pos.y+=0.022;
            cap.size.y+=0.112;
            cap.par.z*=0.64;
            bed.push(cap.mat(MUD).layer(L_DUG).tag(7.,0.134).blend(0.08));
        }
    }
    let core=!bed.is_empty();
    let mut r=Rng::new(&[key,0xbed]);
    let step=(w*0.255).clamp(0.74,1.46);
    let range=(w*1.32/step).ceil() as i32;
    for j in -range..=range {
        for i in -range..=range {
            let offset=(vec3(i as f32+0.5*(j&1) as f32,0.,j as f32*0.89)+r.dir2()*0.16)*step;
            let radial=offset.length()/w;
            if radial>1.24 || core && radial<0.76 {continue}
            let from=c+offset+Vec3::Y*3.4;
            let d=f.d(from);
            let Some(p)=(if d<0. { f.floor(from+Vec3::Y*3.6) } else { f.floor_from(from,d) }) else {continue};
            if p.y<c.y-1.35 || plan.wet_at(p-Vec3::Y*0.04,0.32).is_some() {continue}
            let n=f.n(p);
            if n.y<0.71 {continue}
            let mat=f.who(p,&|_|false).1.map_or(0,|q|q.mat);
            if !matches!(mat,LIME|SHAFT|RUBBLE|MUD|COBBLE|SAND) {continue}
            let sx=n.any_orthonormal_vector()*0.46;
            let sz=n.cross(sx);
            let hollow=(0.2-f.d(p+sx)-f.d(p-sx)-f.d(p+sz)-f.d(p-sz)).clamp(0.,0.42);
            let depth=(0.124+0.25*hollow)*(1.-ramp_day(0.63,1.34,radial))*ramp_day(0.65,0.94,n.y);
            if depth<0.012 {continue}
            // A single contact cannot carry the rim over a drop. Shorten
            // the deposit until the rock buries its whole underside. Leave
            // only the film of fines on a shelf too narrow for this.
            let rot=Quat::from_rotation_arc(Vec3::Y,n)*yawq(r.f()*6.28);
            let mut span=step*r.range(0.8,1.07);
            let supported=|span:f32| {
                let centre=p-n*(0.27*span-depth.min(0.15*span));
                [0.52,0.94].into_iter().all(|radius| (0..12).all(|j| {
                    let a=j as f32*std::f32::consts::TAU/12.;
                    let edge=centre+rot*vec3(a.cos(),0.,0.86*a.sin())*(span*radius);
                    f.d(edge)< -0.046*span && plan.wet_at(edge,0.12).is_none()
                }))
            };
            while span>0.36 && !supported(span) {span*=0.68;}
            if span<=0.36 {continue}
            let depth=depth.min(0.15*span);
            let half=0.27*span;
            // Water sees a mud bed. The top carries the local substrate
            // number so the same silt and exposed rock continue across
            // the rim. A fractional tag is reserved for deep humus.
            bed.push(Prim::ellipsoid(p-n*(half-depth),rot,vec3(span,half,span*0.86))
                .mat(MUD).layer(L_DUG).tag(7.,mat as f32).blend(0.105));
        }
    }
    bed
}

// The plan worker already has the final water masks and the settled
// rock, including loose blocks. Use a local index for the many short
// contact probes. No plant enters the collision or walkable fields.
fn under_sky(seed: u32, a: &Aabb, plan: &mut Plan) {
    use crate::lvt::growth::{self, Grove, Site};
    static CACHE: Kept<(u32,[u32;3]),(Arc<Grove>,Arc<Vec<Prim>>)> = OnceLock::new();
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
        let (grove,bed)=once(&CACHE,(seed,id),3,|| {
            let now=std::time::Instant::now();
            let key=hash(&[seed,id[0],id[1],id[2]]);
            let mut rock=Plan::default();
            rock.prims.extend(plan.prims.iter().filter(|p|area.hits(p.lo,p.hi) && p.op!=Op::Paint as u32).copied());
            rock.finish(&area);
            let stone=Field::over(rock.prims,area.lo,area.hi);
            let bed=Arc::new(sediment(plan,&stone,c,w,key));
            let mut solids=Plan::default();
            solids.prims=stone.ps.clone();
            solids.prims.extend_from_slice(&bed);
            solids.finish(&area);
            let f=Field::over(solids.prims,area.lo,area.hi);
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
                // A wet wall alone need not carry a shelf. Require a
                // pocket, a lip or a wet path feeding it from above.
                let feed=if wall {wet.min(seep_water(p+x*2.5,drip))} else {0.};
                let support=trap.max(ledge).max(ramp_day(0.55,0.91,feed));
                let niche=wall && wet>=0.35 && support>0.22 &&
                    r.chance(support*wet*ramp_day(0.001,0.003,light));
                let off=flat(p-c).length();
                let fall=if wall {0.} else {
                    (1.-ramp_day(0.69*w,w*1.37+0.64,off))*ramp_day(0.42,0.76,n.y)
                };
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
            (result,bed)
        });
        plan.prims.extend_from_slice(&bed);
        if grove.len()>0 {plan.groves.push(grove);}
    }
}
