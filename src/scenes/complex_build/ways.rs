//! The foreign end remains shut. All measurements here are local to the
//! chamber so a later crossing can keep the same interior in both worlds.
use super::*;

impl Build<'_> {
    pub(super) fn way_fittings(&mut self,p:&Parcel,s:&Space,f:Frame,w:f32,l:f32,h:f32){
        if p.ways.is_empty(){return}
        let powered=p.work.is_some_and(|a|a.state.power);
        match s.usage {
            "Tiled descent"|"Locker room"|"Shower"|"Overflow"=>{
                self.bx(f,[0.,-0.031,0.],[w,0.044,l],10);
                for k in [-1.,1.] {
                    if s.usage=="Shower" {continue}
                    if s.usage=="Locker room" {continue}
                    self.bx(f,[k*w,0.63,0.],[0.035,0.63,l-0.18],10);
                    self.bar(f,[k*(w-0.121),0.92,0.23-l],[k*(w-0.121),0.92,l-0.23],0.024,ZINC);
                    for j in [-1.,1.] {
                        self.bar(f,[k*w,0.92,j*(l-0.42)],[k*(w-0.121),0.92,j*(l-0.42)],0.02,5);
                    }
                }
            }
            "Pit stop"=>{
                self.turntable(p,s,f,0.6);
                return
            }
            "Ore bins"=>{
                // Hopper discharges over a tub on the weighbridge. Leave
                // the axis between the shaft and the bins for barrows.
                let mouth=p.arrivals(s).into_iter().find(|a|a.gauge.is_some());
                if let Some(a)=mouth {
                    let q=Frame{p:world(origin(p)+a.at,a.sill),q:Quat::from_rotation_y(yaw(-a.out))};
                    self.track(q.on(0.,0.,2.43,0.),0.6,2.43);
                    self.buffer(q.on(0.,0.,4.19,0.),0.6);
                    self.wagon(q.on(0.,0.,2.59,0.),0.6);
                    self.add(Prim::cone(q.at(0.,2.53,2.62),q.q,0.29,1.33,0.68,0.017),5);
                    for k in [-1.,1.] {
                        self.bx(q,[1.21*k,1.63,2.62],[0.092,1.67,0.128],IRON);
                        self.bar(q,[1.21*k,2.,2.62],[0.71*k,2.91,2.62],0.066,5);
                    }
                    self.bx(q,[0.,1.86,2.62],[0.38,0.049,0.38],CAST);
                }
            }
            "Loading bay"=>{
                for k in [-1.,1.] {
                    self.bx(f,[k*1.44,0.006,0.],[0.043,0.009,l-0.25],29);
                    self.bx(f,[k*1.17,0.096,l-0.86],[0.41,0.098,0.135],CONC);
                }
                for j in 0..3 {self.case(f.on(-1.8,0.,j as f32*1.36-1.4,0.),0.55,0.72,0.51)}
            }
            _=>{}
        }
        if s.usage=="Shower" {
            let q=f.on(0.,0.,l-0.06,PI);
            self.bar(q,[-1.5,1.15,0.06],[1.5,1.15,0.06],0.033,ZINC);
            for x in [-1.13,0.,1.13] {
                self.bar(q,[x,1.09,0.06],[x,2.24,0.06],0.022,ZINC);
                self.bar(q,[x,2.24,0.06],[x,2.24,0.43],0.022,ZINC);
                self.bar(q,[x,2.24,0.43],[x,2.16,0.43],0.088,ZINC);
                self.bar(q,[x,1.15,0.06],[x,1.15,0.15],0.059,GRIP);
                for j in -3..=3 {self.bx(q,[x+0.026*j as f32,0.016,0.62],[0.009,0.004,0.1],IRON)}
            }
        }
        if s.usage=="Locker room" {
            // The lockers stand against the blank returns, clear of either side exit.
            for k in [-1.,1.] {
                let q=f.on(k*(w-0.25),0.,-1.63,-k*FRAC_PI_2);
                for i in -3..=3 {
                    let x=i as f32*0.412;
                    self.bx(q,[x,0.97,0.],[0.204,0.9,0.247],IRON);
                    self.bx(q,[x,0.98,0.25],[0.189,0.87,0.015],5);
                    for j in 0..4 {self.bx(q,[x,1.58+j as f32*0.04,0.268],[0.106,0.008,0.009],IRON)}
                    self.bar(q,[x-0.118,0.94,0.28],[x-0.118,1.08,0.28],0.017,GRIP);
                }
            }
            self.light(f.on(0.,h-0.23,0.,0.),powered);
            for x in [-1.31,1.31] {self.ditch(f.on(x,0.,0.,0.),l-0.23,true)}
            let q=f.on(0.,0.,l-0.17,PI);
            for i in -2..=2 {
                let x=i as f32*0.9;
                for j in 0..4 {
                    self.add(Prim::torus(q.at(x,1.31,0.043*j as f32),q.q*Quat::from_rotation_x(FRAC_PI_2),0.28,0.019,PI),8);
                }
                self.bar(q,[x,1.59,-0.17],[x,1.59,0.21],0.027,5);
                self.bar(q,[x+0.28,1.29,0.16],[x+0.28,0.28,0.19],0.018,8);
                self.bx(q,[x,0.076,0.59],[0.31,0.072,0.22],WOOD);
                for j in -4..=4 {self.bx(q,[x+j as f32*0.066,0.18,0.59],[0.021,0.051,0.202],8)}
            }
        }
        let Some(lock)=p.ways.iter().find(|way|way.chamber==s.key) else{return};
        let q=f.on(0.,0.,l-0.19,PI);
        let lift=lock.to=="Lot";
        let narrow=lock.to=="Aquarium";
        let width=if lift {1.37}else{1.04};
        let metal=if narrow {ZINC}else{5};
        for k in [-1.,1.]{
            self.bx(q,[k*(width+0.09),1.23,0.],[0.089,1.23,0.166],CONC);
            self.bx(q,[k*(width-0.026),1.18,0.11],[0.036,1.18,0.068],IRON);
            self.bx(q,[k*width*0.5,1.146,0.],[width*0.5-0.008,1.14,0.074],metal);
            for y in [0.29,1.94]{
                self.bx(q,[k*width*0.54,y,0.1],[width*0.46,0.058,0.025],IRON);
                self.bar(q,[k*(width-0.09),y-0.149,0.142],[k*(width-0.09),y+0.149,0.142],0.037,GRIP);
            }
            self.bar(q,[k*0.131,0.94,0.15],[k*0.131,1.28,0.15],0.029,GRIP);
        }
        self.bx(q,[0.,2.38,0.],[width+0.19,0.11,0.18],CONC);
        match lock.to {
            "Caves"|"Forest"=>{
                // Belt driven exhaust impeller in a riveted cowling.
                let a=f.on(w-0.21,1.69,0.,-FRAC_PI_2);
                self.bar(a,[0.,0.,-0.38],[0.,0.,0.16],0.69,8);
                self.add(Prim::pipe(a.at(0.,0.,-0.08),a.at(0.,0.,0.39),0.72,0.675,0.012),5);
                for i in 0..8 {
                    let t=i as f32*PI/4.;
                    let v=Frame{q:a.q*Quat::from_rotation_z(t),p:a.p};
                    self.add(Prim::cuboid(v.at(0.,0.37,0.25),v.q*Quat::from_rotation_y(0.57),vec3(0.13,0.26,0.019),0.016),ZINC);
                    self.bar(v,[0.,0.,0.406],[0.,0.685,0.406],0.009,IRON);
                }
                for i in 1..=4 {self.add(Prim::torus(a.at(0.,0.,0.409),a.q*Quat::from_rotation_x(FRAC_PI_2),0.161*i as f32,0.008,PI),IRON)}
                self.bar(a,[0.,0.,0.17],[0.,0.,0.37],0.137,CAST);
                if powered {self.source(a.at(0.,0.,0.49),"duct",0.49,77)}
                let meter=f.on(-w+0.09,1.43,0.,FRAC_PI_2);
                self.bx(meter,[0.,0.,0.],[0.345,0.48,0.098],5);
                self.dial(meter.on(0.,0.,0.16,0.));
                self.bar(meter,[0.,0.36,0.],[0.,h-1.43,0.],0.037,CAST);
                self.bar(meter,[0.,h-1.62,0.],[0.,h-1.62,2.*w-0.31],0.037,5);
                self.bar(meter,[0.,h-1.62,2.*w-0.31],[0.,0.9,2.*w-0.31],0.036,CAST);
                self.plate(meter,0.,-0.321,4,self.key);
                for y in [0.18,0.23] {self.bar(a,[0.,0.,y],[0.,0.,y+0.041],0.137,5)}
                if lock.to=="Forest" {
                    for _ in 0..41 {
                        let x=self.r.range(-1.14,1.14);
                        let z=self.r.range(0.31,1.78);
                        let angle=self.r.f()*PI;
                        self.add(Prim::ellipsoid(q.at(x,0.012,z),q.q*Quat::from_rotation_y(angle),vec3(0.034,0.009,0.081)),WOOD);
                    }
                    for k in [-1.,1.] {self.bar(q,[k*0.29,0.11,0.29],[k*0.29,h,0.29],0.033,5)}
                    for i in 1..10 {let y=i as f32*0.31;self.bar(q,[-0.29,y,0.29],[0.29,y,0.29],0.022,IRON)}
                }
            }
            "School"=>{
                let a=f.on(-w+0.13,0.,0.,FRAC_PI_2);
                for k in [-1.,1.] {self.bx(a,[0.87*k,1.29,0.097],[0.047,1.29,0.089],WOOD)}
                for i in 1..11 {let y=i as f32*0.235;self.bar(a,[-0.88,y,0.15],[0.88,y,0.15],0.023,WOOD)}
                for x in [-0.87,0.87] {self.bx(f,[x,0.008,0.],[0.035,0.008,l-0.18],29)}
                self.add(Prim::ellipsoid(f.at(1.08,0.138,-0.43),f.q,Vec3::splat(0.137)),8);
            }
            "Library"=>{
                self.dial(q.on(0.62,1.54,0.18,0.));
                self.add(Prim::torus(q.at(-0.49,1.,0.22),q.q*Quat::from_rotation_x(FRAC_PI_2),0.29,0.026,PI),GRIP);
                self.bar(q,[-0.78,1.,0.22],[-0.2,1.,0.22],0.03,5);
                self.bar(q,[-0.49,1.,0.07],[-0.49,1.,0.23],0.051,5);
            }
            "Rig"=>{
                for i in 0..5 {
                    let y=0.76+i as f32*0.24;
                    self.bar(f,[w-0.17,y,-l],[w-0.17,y,l],0.086,8);
                    for j in -2..=2 {self.bar(f,[w+0.02,y-0.12,j as f32],[w-0.29,y-0.12,j as f32],0.028,ZINC)}
                }
                let a=f.on(0.69,0.,0.,0.);
                self.track(a,0.6,l-0.16);
                self.wagon(a,0.6);
                self.buffer(a.on(0.,0.,l-0.89,0.),0.6);
            }
            "Lot"=>{
                for i in -6..=6 {
                    let x=i as f32*0.196;
                    self.bx(q,[x,1.17,0.1],[0.016,1.12,0.047],IRON);
                }
                self.bx(q,[1.48,1.21,0.23],[0.11,0.26,0.061],5);
                for y in [1.1,1.32] {self.bar(q,[1.48,y,0.28],[1.48,y,0.314],0.053,GRIP)}
            }
            "Aquarium"=>{
                for x in [-0.51,0.51] {
                    self.bar(q,[x,1.54,0.06],[x,1.54,0.124],0.232,IRON);
                    self.bar(q,[x,1.54,0.123],[x,1.54,0.131],0.187,ZINC);
                    self.add(Prim::torus(q.at(x,1.54,0.13),q.q*Quat::from_rotation_x(FRAC_PI_2),0.211,0.021,PI),GRIP);
                }
                self.bar(q,[1.42,0.,0.28],[1.42,2.99,0.28],0.088,5);
                self.dial(q.on(1.42,1.23,0.4,0.));
            }
            _=>{}
        }
    }

    fn dial(&mut self,f:Frame){
        self.bar(f,[0.,0.,-0.07],[0.,0.,0.048],0.17,5);
        self.bar(f,[0.,0.,0.041],[0.,0.,0.058],0.149,29);
        for i in 0..13 {
            let (x,y)=(i as f32*0.39-2.34).sin_cos();
            self.bar(f,[x*0.112,y*0.112,0.061],[x*0.137,y*0.137,0.061],0.006,8);
        }
        self.bar(f,[0.,0.,0.068],[-0.065,0.089,0.068],0.009,5);
    }

    pub(super) fn turntable(&mut self,p:&Parcel,s:&Space,f:Frame,g:f32){
        let radius=g+0.49;
        self.bar(f,[0.,0.005,0.],[0.,0.072,0.],radius,5);
        self.add(Prim::torus(f.at(0.,0.079,0.),f.q,radius-0.026,0.024,PI),IRON);
        self.track(f,g,radius-0.04);
        for a in p.arrivals(s).into_iter().filter(|a|a.gauge.is_some_and(|x|(x-g as f64).abs()<0.01)) {
            let d=world(origin(p)+a.at,a.sill)-f.p;
            let len=(d.length()-radius)*0.5;
            if len>0.01 {
                let q=Frame{p:f.p+d.normalize()*(len+radius),q:Quat::from_rotation_y(yaw(a.out))};
                self.track(q,g,len);
            }
        }
    }
}
