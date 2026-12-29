//! CPU-only paired replay. ROUTES=1 cargo test --release route_matrix -- --nocapture
use super::*;
use crate::{being::{Around, Being, Hands}, engine::Feel, kit::Kit};

const SEED: u32 = 593250511;

fn recorded() -> Vec<Vec3> {
    // As written by play::Recorder. Floor probes at both stalls confirm
    // that the recorded positions are feet; column 7 is height above them.
    let mut track=vec![];
    let log=std::fs::read_to_string("ref/walk19.txt").expect("BM walk in ref/walk19.txt");
    for line in log.lines().skip(1) {
        let a:Vec<f32>=line.split_whitespace().map(|s|s.parse().unwrap()).collect();
        if a[0]<50. {continue}
        let p=vec3(a[1],a[2],a[3]);
        if track.last().is_none_or(|q:&Vec3| q.xz().distance(p.xz())>0.22) {track.push(p);}
    }
    track
}

fn course(k:usize) -> (Plan,F,Vec<Vec3>) {
    let tank=k>=30;
    let track=recorded();
    for retry in 0..500 {
        let j=k as u32+60*retry;
        let mut way=vec![];
        let start=if k<20 {
            let i=(track.len()-1)*k/19;
            let sign=if k%2==0 {1}else{-1};
            let mut length=0.;
            for n in 0..20 {
                let Some(&p)=track.get((i as i32+sign*n) as usize) else {break};
                if let Some(&q)=way.last() {length+=p.distance(q);}
                way.push(p);
                if length>=3.4 {break}
            }
            way[0]
        } else if tank { super::super::aquarium::draw_start(SEED,j) }
        else {track[(k*13+retry as usize)%track.len()]};
        let a=Aabb::around(start,vec3(12.,7.,12.));
        let mut plan=Plan::default();
        if tank {
            use super::super::aquarium::{landscape,Detail};
            landscape(SEED,[0,0],&a,Detail::Inside,&mut plan);
        } else {complex::build(SEED,&a,&mut plan,None);}
        plan.finish(&a);
        let mut ps=plan.prims.clone();
        for g in &plan.panes {
            let x=g.x.normalize(); let y=g.y.normalize();
            ps.push(crate::plan::Prim::cuboid(g.c,Quat::from_mat3(&Mat3::from_cols(x,y,x.cross(y))),
                vec3(g.x.length(),g.y.length(),0.02),0.));
        }
        let f=if tank { F::open(ps,&a) } else { F::complex(ps,&a) };
        if k<20 {
            eprintln!("walk {k} {start:.2} d {:.3} below {:.3} upper {:.3}", f.d(start), f.d(start-Vec3::Y*1.55), f.d(start+Vec3::Y));
        } else {
            let Some(s)=probe(&f,start) else {continue};
            if s.high<1.72 {continue}
            let b=Body::new(s.at,j as f32*1.63);
            let mut r=Rng::new(&[SEED,j,1]);
            let next=path(&f,&b,&[],&[],&mut r);
            if next.len()<8 {continue}
            way.push(b.feet);
            way.extend(next.into_iter().take(12));
        }
        return (plan,f,way)
    }
    panic!("no route {k}")
}

fn replay(way:&[Vec3], plan:&Plan, surface:&crate::surface::Surface, variant:usize, hz:usize)->(bool,f32,f32) {
    let dt=1./hz as f32;
    let axis=(way[1]-way[0]).xz().normalize_or_zero();
    let offset=(variant%4) as f32*0.04-0.06;
    let mut b=Body::new(way[0]+vec3(axis.y,0.,-axis.x)*offset,(-axis.x).atan2(-axis.y));
    let mut s=Being::new(&Kit::start());
    let mut doors=crate::moving::Mechanisms::default();
    let mut eye=None;
    let mut jump=0f32;
    let mut mark=b.feet;
    let mut still=0f32;
    let mut longest=0f32;
    let mut i=1;
    for _ in 0..(5*hz) {
        while i+1<way.len() && way[i].xz().distance(b.feet.xz())<0.36 {i+=1;}
        let d=way[i]-b.feet;
        if i+1==way.len() && d.xz().length()<0.32 && d.y.abs()<0.48 {return (true,longest,jump)}
        b.yaw=(-d.x).atan2(-d.z);
        doors.tick(plan,b.feet,b.high,dt);
        let around=Around {doors:Some(&doors), wide:surface.wide, fine:Some(surface),
            kind:&|_|crate::sound::Ground::Concrete,level:None,stream:Vec3::ZERO};
        s.step(&mut b,&around,&Hands {ahead:1.,hard:variant>=4,..Default::default()},dt);
        if let Some(y)=eye {let delta:f32=s.eye().y-y; jump=jump.max(delta.abs());}
        eye=Some(s.eye().y);
        if b.feet.xz().distance(mark.xz())>0.1 {mark=b.feet;still=0.;}
        else {still+=dt;longest=longest.max(still);}
    }
    eprintln!("miss from {:.2} at {:.2} aiming for {:.2}, {:?}",way[0],b.feet,way[i],s.fig.stance());
    (false,longest,jump)
}

#[test]
fn route_matrix() {
    if std::env::var_os("ROUTES").is_none() {return}
    let next=std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope|for _ in 0..3 {
        scope.spawn(|| loop {
            let k=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            if k>=60 {break}
            let (plan,_f,way)=course(k);
            let cache=crate::surface::Cache::default();
            let a=Aabb::around(way[0],vec3(12.,7.,12.));
            let grid=crate::grid::Grid::build(&plan.prims,&a);
            let wide=Feel {lo:way[0]-2.,step:0.125,v:vec![]};
            let surface=crate::surface::Surface { plan:&plan, grid:&grid, cache:&cache,
                solid:k<30, relief:false, fine:None,wide:&wide };
            eprintln!("way {k} {:.2?}",way);
            for hz in [10,30,60] {for v in 0..8 {
                let (ok,stall,jump)=replay(&way,&plan,&surface,v,hz);
                println!("run {k} {hz} {v} {} {stall:.3} {:.2}",ok as u8,jump*1000.);
            }}
        });
    });
}
