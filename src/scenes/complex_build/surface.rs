use super::*;
use crate::scenes::complex_map::{ground,Surface,End};

// Overlap the air cuts, so there is no vertical seam on a tile boundary.
// Their addresses and coverage are independent of the streaming window.
pub(super) fn open_air(seed:u32,a:&Aabb,out:&mut Plan){
    if a.hi.y < -1. {return}
    // Only the open ground receives daylight. A sun in the common light
    // list also illuminates the lower passages beyond its shadow range.
    let cell=|x:f32|(x/64.).floor() as i64;
    for i in cell(a.lo.x-3.)..=cell(a.hi.x+3.) {
        for j in cell(a.lo.z-3.)..=cell(a.hi.z+3.) {
            let at=Point::metres(V::new(i as f64+0.5,j as f64+0.5)*64.);
            let land=ground(at);
            let key=hash(&[seed,i as u32,j as u32,228]);
            let c=world(at.delta(Point::metres(V::ZERO)),land.height);
            out.add(Prim::cuboid(c+Vec3::Y*384.,Quat::IDENTITY,vec3(34.,384.,34.),0.)
                .carve().mat(if land.sand>0.13 {46}else{23}).seed(key));
            let mut r=Rng::new(&[key]);
            for _ in 0..36 {
                let p=c+vec3(r.range(-32.,32.),-0.03,r.range(-32.,32.));
                let radius=r.range(0.09,0.32);
                out.add(Prim::block(p,Quat::from_rotation_y(r.f()*PI),vec3(radius,0.34*radius,radius*0.71),5,r.u(),0.007)
                    .mat(23).layer(3));
            }
        }
    }
}

impl Build<'_>{
    pub(super) fn head(&mut self,p:&Parcel,e:Surface){
        let f=Frame{p:world(origin(p)+e.at,e.top),q:Quat::from_rotation_y(yaw(e.axis))};
        let depth=(e.top-e.base) as f32;
        match e.kind{
            End::Door=>{
                self.out.add(f.block([0.,1.19,0.],[1.06,1.21,0.93]).carve().layer(7).mat(CONC));
                self.bx(f,[0.,-0.093,1.29],[1.65,0.103,2.04],CONC);
                for k in [-1.,1.]{
                    self.bx(f,[k*1.27,1.29,0.21],[0.23,1.33,0.48],CONC);
                    self.bx(f,[k*1.46,0.29,1.64],[0.13,0.33,1.73],CONC);
                    self.bar(f,[k*1.22,2.01,0.67],[k*1.22,2.56,1.63],0.038,IRON);
                    for z in [1.,2.,3.] {self.bar(f,[k*1.46,0.6,z],[k*1.46,0.94,z],0.03,5)}
                    self.bar(f,[k*1.46,0.94,0.12],[k*1.46,0.94,3.],0.036,GRIP);
                }
                self.bx(f,[0.,2.63,0.79],[1.78,0.097,1.14],CONC);
                self.plate(f,1.26,1.63,5,self.key);
                self.light(f.on(0.,2.52,0.68,0.),p.work.unwrap().state.power);
                // The hoist enclosure carries the load of a removable roof.
                let tower=Frame{p:world(origin(p),e.top),q:f.q};
                for side in [-1.,1.] {
                    self.bx(tower,[side*7.25,2.08,0.],[0.16,2.12,7.4],CONC);
                    for j in -3..=3 {
                        self.bx(tower,[side*7.39,1.96,j as f32*2.1],[0.19,2.,0.14],CONC);
                    }
                }
                self.bx(tower,[0.,4.38,0.],[7.65,0.17,7.63],CONC);
                let work=p.work.unwrap();
                // The only tall structure on the plain is the winding
                // head. Light installations lift the sheave through a
                // removable panel. Depots retain their heavy lifting trestle.
                let freight=matches!(work.purpose,"Fort"|"Depot"|"District");
                let rise=if freight {3.4}else{1.47};
                let beam=4.54+rise;
                for k in [-1.,1.] {
                    self.bx(tower,[k*2.28,4.61,0.],[0.21,0.107,2.77],CONC);
                    for m in [-1.,1.] {
                        self.bar(tower,[k*2.28,4.68,m*2.41],[k*2.28,beam,0.],0.093,5);
                        self.bx(tower,[k*2.28,4.73,m*2.41],[0.141,0.076,0.21],IRON);
                    }
                    // Rain head, downpipe and apron stain on the return.
                    let x=k*6.61;
                    self.bar(tower,[x,4.29,7.51],[x,0.33,7.51],0.091,5);
                    self.bar(tower,[x,0.33,7.51],[x,0.14,7.87],0.095,CAST);
                    for y in [0.5,1.8,3.1,4.24]{
                        self.bar(tower,[x,y,7.51],[x,y+0.054,7.51],0.121,IRON);
                        self.bx(tower,[x,y,7.38],[0.132,0.023,0.12],5);
                    }
                    self.add(Prim::cone(tower.at(x,4.26,7.51),tower.q,0.095,0.217,0.154,0.013),ZINC);
                    self.bx(tower,[k*4.11,4.54,7.54],[3.26,0.083,0.09],5);
                    for j in 0..5 {
                        self.bx(tower,[k*8.17,0.29,-6.4+j as f32*3.12],[0.21,0.31,0.26],CONC);
                    }
                }
                self.bx(tower,[0.,beam,0.],[2.67,0.13,0.108],5);
                for y in [-0.129,0.129] {self.bx(tower,[0.,beam+y,0.],[2.7,0.027,0.174],IRON)}
                self.bx(tower,[0.,beam-0.22,0.],[0.38,0.17,0.22],CAST);
                for k in [-1.,1.] {self.bar(tower,[k*0.13,beam-0.31,0.],[k*0.13,4.61,0.],0.018,8)}
                // Lay a straight public path past the protected service yard.
                for j in 0..5 {
                    self.bx(f,[0.,-0.086,4.24+1.84*j as f32],[1.44,0.092,0.914],CONC);
                }
                if freight {
                    for j in 0..3 {
                        let a=f.on(3.49,0.,1.43+j as f32*1.26,0.);
                        self.case(a,0.84,0.55,0.83);
                        if j==0 {self.case(a.on(0.,0.831,0.,0.07),0.58,0.48,0.61)}
                    }
                }
                for i in -2..=2 {
                    self.bx(tower,[i as f32*0.82,4.61,0.],[0.395,0.086,2.1],5);
                }
            }
            End::Spoil=>{
                let r=e.radius as f32;
                // Overlapping tips, with the last larger clasts rolled down
                // the toes. Volume scales with the survey's excavated volume.
                for j in -2..=2 {
                    let x=r*j as f32*0.32;
                    let z=self.r.range(-0.14,0.14)*r;
                    let h=r*self.r.range(0.19,0.30);
                    self.add(Prim::cone(f.at(x,h-0.21,z),f.q,r*0.78,r*0.19,h,0.16),27);
                    for _ in 0..22 {
                        let t=self.r.f()*PI*2.;
                        let radius=self.r.range(0.12,0.54);
                        self.fragment(f,x+t.cos()*r*0.78,0.,z+t.sin()*r*0.78,radius,23);
                    }
                }
            }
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
