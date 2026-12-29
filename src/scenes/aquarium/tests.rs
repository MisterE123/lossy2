use super::*;

fn make(seed:u32,a:Aabb)->Plan{
    let mut out=Plan::default();
    Aquarium.plan(seed,&a,&mut out);
    out.finish(&a);
    out
}

#[test]
fn repeat_and_overlap(){
    for seed in [14,137,9071]{
        let s=closest(seed);
        let c=frame(&s,&s.wings[0],[0,0]).o;
        let area=Aabb::around(c,vec3(55.,28.,50.));
        let p=make(seed,area);
        let q=make(seed,area);
        let mut more=make(seed,area.grow(22.));
        more.finish(&area);
        let bytes=|p:&Plan|bytemuck::cast_slice::<Prim,u8>(&p.prims).to_vec();
        assert!(bytes(&p)==bytes(&q));
        assert!(bytes(&p)==bytes(&more));
    }
}

// Sample a walkable cross-section of the actual solids. One visit reaches
// all exits, tank fronts, service aisles and top walks. Every edge is
// reversible. Panes are obstacles even where the field is empty.
#[test]
fn there_and_back(){
    for seed in [28,414,937,617092]{
        let s=closest(seed);
        let mut lo=Aquarium.spawn(seed).0;
        let mut hi=lo;
        let mut high=7.1f32;
        for w in &s.wings{
            let g=frame(&s,w,[0,0]);
            for side in [-1.,1.] {
                for z in [w.back,w.front]{
                    let end=if w.trunk(){17.}else{0.};
                    let q=g.at(side*(w.width/2.+end),0.,z);
                    lo=lo.min(q);hi=hi.max(q);
                }
            }
            high=high.max(w.roof);
        }
        let centre=((lo+hi)*0.5).with_y(0.);
        let extent=(hi-lo).max_element()*0.5+5.;
        let area=Aabb::around(centre,vec3(extent+2.,high+2.,extent+2.));
        let p=make(seed,area);
        let mut solids=p.prims.clone();
        for pane in &p.panes{
            let x=pane.x.normalize();let y=pane.y.normalize();
            let q=Quat::from_mat3(&Mat3::from_cols(x,y,x.cross(y)));
            solids.push(Prim::cuboid(pane.c,q,vec3(pane.x.length(),pane.y.length(),pane.glow*0.5),0.));
        }
        // Smaller than the going. Check calf clearance above the next
        // riser, even when a sample lands very close to the nosing.
        let step=0.25;
        let n=(extent*2./step).ceil() as usize;
        let low=centre-vec3(extent,0.,extent);
        let index=|q:Vec3|(((q.x-low.x)/step).round() as usize).min(n-1)+n*(((q.z-low.z)/step).round() as usize).min(n-1);
        let mut buckets=vec![vec![];n*n];
        for (i,solid) in solids.iter().enumerate(){
            let a=index(solid.lo-0.36);let b=index(solid.hi+0.36);
            for z in a/n..=b/n{for x in a%n..=b%n{buckets[z*n+x].push(i)}}
        }
        let point=|i:usize,y:f32|low+vec3((i%n) as f32*step,y,(i/n) as f32*step);
        let mut levels=vec![Vec::<(f32,bool)>::new();n*n];
        for (i,bucket) in buckets.iter().enumerate(){
            let dist=|y:f32|bucket.iter().map(|&k|crate::sdf::prim(&solids[k],point(i,y))).fold(99f32,f32::min);
            assert!(dist(-0.24)<0.,"missing base at {:?}",point(i,0.));
            let mut y=-0.11;
            while y<high{
                let d=dist(y);
                if d.abs()<0.029 && dist(y+0.08)>0.03 &&
                    (0..5).all(|k|dist(y+0.415+k as f32*0.295)>0.185) {
                    levels[i].push((y,false));
                    y+=1.6;
                }else{y+=d.abs().clamp(0.045,0.56)}
            }
        }
        let start=index(Aquarium.spawn(seed).0);
        assert!(!levels[start].is_empty());
        let mut todo=vec![(start,0)];
        while let Some((i,k))=todo.pop(){
            if levels[i][k].1 {continue;}
            levels[i][k].1=true;
            let y=levels[i][k].0;
            for j in [i.wrapping_sub(n),i.wrapping_sub(1),i+1,i+n]{
                if j>=n*n || (j%n).abs_diff(i%n)>1 {continue;}
                for (k,&(h,seen)) in levels[j].iter().enumerate(){
                    if !seen && (h-y).abs()<0.37 {todo.push((j,k))}
                }
            }
        }
        for link in &s.joins{
            let (dx,dz)=s.turn(link.x,link.z);
            let origin=vec3(s.x as f32+dx,0.,s.z as f32+dz);
            let q=Quat::from_rotation_y((s.quarter+link.dir) as f32*RIGHT);
            for z in [0.,link.len/2.,link.len] {
                let at=origin+q*Vec3::Z*z;
                let k=index(at);
                assert!(levels[k].iter().any(|&(h,ok)|ok && h.abs()<0.26),"closed join {seed} {at:?}");
            }
        }
        for w in &s.wings{
            let g=frame(&s,w,[0,0]);
            let check=|x,y,z|{
                let q=g.at(x,y,z);let i=index(q);
                assert!([i,i-1,i+1,i-n,i+n].iter().any(|&j|levels[j].iter().any(|&(h,b)|b&&(h-y).abs()<0.26)),"seed {seed}, {x} {y} {z} at {q:?} {:?}",levels[i])
            };
            check(0.,0.,w.front-1.);
            if !w.trunk(){
                if w.radius>0. && w.levels>0{
                    let start=if w.old {0.125}else{0.024};
                    check(0.,start+w.deck*w.levels as f32,w.front-3.3);
                }else{
                    for k in 1..=w.levels {
                        let y=w.deck*k as f32+if w.old{0.125}else{0.024};
                        check(w.width/2.-3.,y,3.-w.front);
                        check(0.,y,0.);
                    }
                }
                continue
            }
            check(w.width*0.25,0.,s.back()+1.);
            for a in water::habitats(&s,w){check(a.centre,0.,3.);check(a.centre,w.deck,-s.depth-2.);}
            for i in 0..5 {check(w.width*((i as f32+0.5)/5.-0.5),0.,-s.depth-8.4)}
            check(0.,w.deck,w.front-2.8);
            check(0.,w.deck,-s.depth*0.61);
            if s.lantern(w){
                let side=1.;
                check(side*(w.width*0.5+12.),0.,-s.depth*0.5);
                check(side*(w.width*0.5+3.),w.deck,-s.depth*0.5);
            }
            if w.key==s.wings[0].key && s.way.is_some(){check(-w.width*0.5-14.,0.,s.way_at()+1.91); }
        }
    }
}
