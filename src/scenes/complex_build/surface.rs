use glam::dvec2 as v;
use super::*;
use crate::scenes::complex_map::{Surface,End};

impl Build<'_>{
    pub(super) fn head(&mut self,p:&Parcel,e:Surface){
        let f=Frame{p:world(origin(p)+e.at,e.top),q:Quat::from_rotation_y(yaw(e.axis))};
        let depth=(e.top-e.base) as f32;
        if matches!(e.kind,End::Door|End::Spoil) {return}
        match e.kind{
            End::Door|End::Spoil=>return,
            End::Lookout=>{
                // Splayed observation slit. A cantilevered brow shades
                // the glass and the instrument shelf under it.
                self.out.add(f.block([0.,1.53,0.],[1.45,0.231,0.88]).carve().mat(CONC).layer(7));
                self.bx(f,[0.,1.87,0.37],[1.89,0.114,0.72],CONC);
                self.bx(f,[0.,1.251,-0.26],[1.53,0.061,0.49],WOOD);
                for k in [-1.,1.] {
                    self.bx(f,[k*1.56,1.55,0.14],[0.11,0.282,0.47],CONC);
                    self.bar(f,[k*0.053,1.41,-0.59],[k*0.053,1.483,-0.173],0.048,8);
                }
                self.bar(f,[0.,1.28,-0.42],[0.,1.48,-0.42],0.032,5);
            }
            End::Outfall=>{
                // Standpipe, union, swan neck and an open settling trough.
                self.bar(f,[0.,-depth-0.26,0.],[0.,1.12,0.],0.086,5);
                self.bar(f,[0.,1.12,0.],[0.,1.12,1.04],0.086,5);
                self.bar(f,[0.,1.12,1.04],[0.,0.85,1.04],0.087,5);
                for y in [0.18,0.94] {self.bar(f,[0.,y,0.],[0.,y+0.064,0.],0.151,CAST)}
                let a=f.on(0.,0.,1.93,0.);
                for k in [-1.,1.] {
                    self.bx(a,[0.96*k,0.27,0.],[0.12,0.285,1.52],CONC);
                    self.bx(a,[0.,0.27,k*1.42],[0.87,0.285,0.12],CONC);
                }
                self.pool(a,0.82,1.25,0.34,0.34);
                self.seep(f.at(0.,0.74,1.04),f.p.y);
            }
            End::Mast=>{
                self.bar(f,[0.,-depth,0.],[0.,11.,0.],0.061,5);
                for j in 0..3 {
                    let a=f.on(0.,0.,0.,j as f32*2.*PI/3.);
                    self.bar(a,[0.,8.,0.],[4.,0.,0.],0.014,IRON);
                    self.bx(a,[4.,0.09,0.],[0.24,0.14,0.18],CONC);
                    self.bar(a,[-1.,10.6,0.],[1.,10.6,0.],0.02,ZINC);
                }
            }
            End::Exhaust|End::Intake=>{
                let h=if e.kind==End::Exhaust {3.7}else{1.55};
                self.out.add(Prim::pipe(f.at(0.,-depth-0.25,0.),f.at(0.,h,0.),0.49,0.,0.015).carve().layer(7).mat(CONC));
                self.add(Prim::pipe(f.at(0.,-depth,0.),f.at(0.,h,0.),0.51,0.39,0.014),5);
                for y in [0.14,h-0.1]{
                    self.add(Prim::pipe(f.at(0.,y,0.),f.at(0.,y+0.076,0.),0.595,0.39,0.008),IRON);
                }
                for j in 0..8 {
                    let a=f.on(0.,0.,0.,j as f32*PI*0.25);
                    self.bar(a,[0.46,h-0.02,0.],[0.46,h+0.44,0.],0.024,ZINC);
                    self.bar(a,[-0.42,h,0.],[0.42,h,0.],0.014,IRON);
                }
                self.add(Prim::cone(f.at(0.,h+0.48,0.),f.q,0.77,0.32,0.122,0.012),ZINC);
                self.air(p,f.at(0.,h+0.16,0.));
            }
        }
    }
    pub(super) fn light(&mut self,f:Frame,on:bool){
        self.bar(f,[0.,0.15,0.],[0.,-0.13,0.],0.018,8);
        self.add(Prim::cone(f.at(0.,-0.16,0.),f.q,0.19,0.067,0.063,0.006),5);
        self.add(Prim::ellipsoid(f.at(0.,-0.244,0.),f.q,vec3(0.076,0.09,0.076)),if on{9}else{16});
        if on {self.out.lights.push(Light::point(f.at(0.,-0.34,0.),0.076,vec3(3.7,2.46,1.46)))}
    }
}

use crate::far::Surface as _;
use crate::scenes::{desert::Desert,complex_map::{districts,threshold,basin::District}};
pub(super) fn outside(seed:u32,eye:Vec3)->bool{
    if eye.y< -68. {return false}
    let at=V::new(eye.x as f64,eye.z as f64);
    let land=Desert(seed);
    thread_local! {static LOCAL:std::cell::RefCell<Option<(u32,V,Vec<District>)>>=const{std::cell::RefCell::new(None)};}
    LOCAL.with(|slot|{
        let mut cache=slot.borrow_mut();
        if cache.as_ref().is_none_or(|(s,c,_)|*s!=seed||at.distance_squared(*c)>100.*100.){
            *cache=Some((seed,at,districts(seed,Window{centre:Point::metres(at),half:V::splat(142.),low:-310.,high:680.})));
        }
        for d in &cache.as_ref().unwrap().2{
            if !d.entrance {continue}
            let delta=at-d.lip();
            if delta.x.abs()>8. || delta.y>1. || delta.y< -44. {continue}
            let y=eye.y as f64-land.floor(d.lip());
            if y> -0.41{continue}
            if delta.x.abs()<1.87 && delta.y>= -17. && y> -4. {return true}
            if delta.y< -16. {return false}
        }
        eye.y as f64>land.floor(at)-0.65
    })
}
pub(super) fn landscape(seed:u32,at:V)->crate::far::Plan{
    let land=Desert(seed);
    let mut plan=crate::far::Plan::default();
    let mut ds=districts(seed,Window{centre:Point::metres(at),half:V::splat(2350.),low:-380.,high:680.});
    ds.sort_by(|a,b|a.at.distance_squared(at).total_cmp(&b.at.distance_squared(at)));
    let stone=vec3(0.31,0.255,0.19);
    let metal=vec3(0.16,0.092,0.043);
    for d in ds {
        let y=land.floor(d.lip());
        if d.entrance{
            plan.works.push(threshold(seed,d));
            let head=d.at+v(0.,13.);
            for x in [-1.92,1.92] {
                let p=head+v(x,0.);
                plan.place(&land,p,y-land.floor(p)-1.2,vec3(0.31,1.47,6.),0.,stone,2);
            }
            plan.place(&land,head,y-land.floor(head)+0.11,vec3(2.22,0.24,6.),0.,stone*0.76,2);
            let p=d.at+v(5.4,-5.71);
            plan.place(&land,p,-1.,vec3(0.112,7.5,0.112),0.,metal,2);
            for j in 0..3 {plan.place(&land,p,10.+j as f64,vec3(1.6,0.058,0.081),0.,metal,2)}
            let mut r=Rng::new(&[seed,d.key as u32,4201]);
            // Successive tips advance along a short winding spoil road.
            for j in 0..12 {
                let p=d.at+v(-36.-2.21*j as f64,23.+r.range(-4.,4.) as f64);
                let w=r.range(4.2,9.);
                plan.place(&land,p,-1.9,vec3(w,0.41*w,w*0.8),r.f()*3.1,stone*r.range(0.62,1.16),1);
            }
        }
        if d.entrance && d.at.distance_squared(at)<600.*600. {
            // Sand lies against whatever stands in the wind: deep in the
            // lee of the head walls, a skin over the curbs of the stair.
            let mut r=Rng::new(&[seed,d.key as u32,4207]);
            let head=d.at+v(0.,13.);
            for (side,deep) in [(-1.,0.45),(1.,1.0)] {
                for j in 0..7 {
                    let z=-6.+2.*j as f64+r.range(-0.6,0.6) as f64;
                    let w=r.range(0.45,1.05)*(0.6+0.6*deep);
                    let p=head+v(side*(2.16+0.55*w as f64),z);
                    heap(&mut plan,&land,p,vec3(w,r.range(0.14,0.62)*(0.3+deep),r.range(1.0,2.3)),r.range(-0.12,0.12));
                }
                let lip=d.lip();
                for j in 0..6 {
                    let w=r.range(0.28,0.62);
                    let p=lip+v(side*(1.78+0.72*w as f64),0.3-1.7*j as f64+r.range(-0.5,0.5) as f64);
                    heap(&mut plan,&land,p,vec3(w,r.range(0.035,0.11),r.range(0.6,1.4)),r.range(-0.2,0.2));
                }
            }
        }
        for (j,off) in [v(5.62,5.61),v(-5.56,5.57),v(-5.4,-5.71)].into_iter().enumerate(){
            if !d.entrance && j!=0{continue}
            let p=d.at+off;
            let h=if j==1 {4.8}else{2.2};
            plan.place(&land,p,-0.7,vec3(0.78,h*0.5,0.78),0.,stone,2);
            if d.at.distance_squared(at)<600.*600. {
                let mut r=Rng::new(&[seed,d.key as u32,4209,j as u32]);
                for k in 0..3 {
                    let off=v(0.55+0.45*k as f64,r.range(-0.55,0.55) as f64);
                    heap(&mut plan,&land,p+off,vec3(r.range(0.45,0.8),r.range(0.16,0.4)/(1.+k as f32*0.5),r.range(0.5,1.1)),r.range(-0.5,0.5));
                }
            }
            plan.place(&land,p,h as f64-0.7,vec3(0.63,0.34,0.63),0.,metal,2);
            plan.place(&land,p,h as f64-0.05,vec3(0.92,0.086,0.92),0.,stone,2);
        }
    }
    plan
}
fn heap(plan:&mut crate::far::Plan,land:&Desert,at:V,half:Vec3,yaw:f32){
    // Sunk deep, so that only the flat crown shows and the skirt fades
    // into the ground. It takes the colour of the sand it lies on.
    let c=land.sample(at,0.125).pigment;
    let c=vec3(c[0] as f32,c[1] as f32,c[2] as f32)/255.;
    let half=vec3(half.x*1.3,half.y*2.2,half.z*1.2);
    plan.place(land,at,-1.6*half.y as f64,half,yaw,c*c*1.04,6);
}
