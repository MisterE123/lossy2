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
    for seed in [28,414,937]{
        let s=closest(seed);
        let centre=vec3(s.x as f32,0.,s.z as f32);
        let area=Aabb::around(centre,vec3(91.,24.,91.));
        let p=make(seed,area);
        let mut solids=p.prims.clone();
        for pane in &p.panes{
            let x=pane.x.normalize();let y=pane.y.normalize();
            let q=Quat::from_mat3(&Mat3::from_cols(x,y,x.cross(y)));
            solids.push(Prim::cuboid(pane.c,q,vec3(pane.x.length(),pane.y.length(),pane.glow*0.5),0.));
        }
        let step=0.4;
        let n=448usize;
        let low=centre-vec3(89.6,0.,89.6);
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
            while y<7.1{
                let d=dist(y);
                if d.abs()<0.029 && dist(y+0.08)>0.03 &&
                    (0..5).all(|k|dist(y+0.33+k as f32*0.311)>0.185) {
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
        for w in &s.wings{
            let g=frame(&s,w,[0,0]);
            let check=|x,y,z|{
                let q=g.at(x,y,z);let i=index(q);
                assert!([i,i-1,i+1,i-n,i+n].iter().any(|&j|levels[j].iter().any(|&(h,b)|b&&(h-y).abs()<0.26)),"seed {seed}, {x} {y} {z} at {q:?} {:?}",levels[i])
            };
            check(0.,0.,w.front-1.);
            check(w.width*0.25,0.,s.back()+1.);
            for a in water::habitats(&s,w){check(a.centre,0.,3.);check(a.centre,w.deck,-s.depth-2.);}
            for i in 0..5 {check(w.width*((i as f32+0.5)/5.-0.5),0.,-s.depth-8.4)}
            check(0.,w.deck,w.front-2.8);
            check(0.,w.deck,-s.depth*0.61);
            if s.lantern(w){
                let side=if w.reverse {-1.}else{1.};
                check(side*(w.width*0.5+12.),0.,-s.depth*0.5);
                check(side*(w.width*0.5+3.),w.deck,-s.depth*0.5);
            }
            if w.left==s.wings[0].left && s.way.is_some(){check(-w.width*0.5-14.,0.,s.way_at()+1.91); }
        }
    }
}
