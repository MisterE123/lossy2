//! Bay pitch follows the machine, the crane and the working clearances.
//! Keep a through road down the middle and respect every actual side exit.
use super::*;
use crate::scenes::complex_map::SPOIL;
impl Build<'_>{
    pub(super) fn industry(&mut self,p:&Parcel,s:&Space,f:Frame,w:f32,l:f32,h:f32){
        let wet=s.usage=="Settling hall";
        let plant=s.usage=="Turbine hall";
        let factory=s.usage=="Assembly hall";
        let quarry=s.usage=="Quarry hall";
        let road=s.usage=="Haul road";
        let trunk=s.usage=="Freight"||s.usage=="Service";
        let powered=p.work.map_or_else(||s.fittings.iter().any(|t|t.kind=="Traction feeder"),|a|a.state.power);
        let openings=p.arrivals(s);
        let clear=|x:f32,z:f32,r:f32|openings.iter().all(|a|{
            let d=f.q.conjugate()*(world(origin(p)+a.at,a.sill)-f.p);
            d.x*x<0. || d.x.abs()<0.6 || (d.z-z).abs()>r+a.width as f32*0.5+0.54
        });
        if s.traffic.has(SPOIL) {
            // Fines accumulate beyond the swept wheel path and at loading stops.
            for _ in 0..(l*0.87) as usize{
                let x=w-self.r.range(0.14,0.54);
                let z=self.r.range(0.67-l,l-0.67);
                let size=self.r.range(0.035,0.147);
                if clear(-x,z,0.27) {self.fragment(f,-x,0.,z,size,23)}
            }
        }
        // The last truck is unloaded before the buffers, where the
        // perimeter of the hoist is still wide enough to sling a crate.
        for t in s.fittings.iter().filter(|a|a.kind=="Transfer apron") {
            let sign=t.plan.axis.dot(s.plan.axis).signum() as f32;
            let a=f.on(0.,0.,sign*(l-6.4),if sign>0.{0.}else{PI});
            let r=w-0.24;
            for side in [-1.,1.] {
                let x=r*side;
                self.bx(a,[x,3.34,0.],[0.107,0.154,5.63],5);
                for z in [-5.32,0.,5.32] {
                    self.bx(a,[x,1.65,z],[0.097,1.65,0.11],IRON);
                    self.bx(a,[x,0.11,z],[0.182,0.137,0.196],5);
                    self.bar(a,[x,2.59,z],[x-side*0.56,3.22,z],0.044,5);
                }
            }
            let x=(w+1.04)*0.5;
            self.bx(a,[x,0.167,0.],[w-x-0.07,0.174,5.47],CONC);
            self.bx(a,[1.16,0.347,0.],[0.064,0.012,5.39],29);
            for j in 0..4 {
                let z=-3.65+j as f32*2.14;
                if s.traffic.has(SPOIL) {
                    self.bar(a,[x,0.37,z],[x,1.13,z],0.364,BARREL);
                    for y in [0.42,0.81,1.1]{self.bar(a,[x,y,z],[x,y+0.038,z],0.386,5)}
                }else{self.case(a.on(x,0.35,z,0.),0.48,0.68,0.52)}
            }
            self.bx(a,[0.,3.62,0.],[r+0.13,0.14,0.223],5);
            self.bx(a,[x*0.54,3.39,0.],[0.426,0.14,0.336],IRON);
            for k in [-1.,1.] {self.bar(a,[x*0.54+0.13*k,3.31,0.],[x*0.54+0.13*k,2.62,0.],0.018,8)}
            self.add(Prim::torus(a.at(x*0.54,2.55,0.),a.q*Quat::from_rotation_x(FRAC_PI_2),0.142,0.025,PI),GRIP);
            self.light(a.on(-r*0.68,3.12,1.94,0.),powered);
        }
        if trunk || road {
            for side in [-1.,1.] {
                let x=side*(w-0.34);
                let n=(l*0.32).ceil() as i32;
                for i in 0..n{
                    let z=l*((2*i+1) as f32/n as f32-1.);
                    if !clear(x,z,l/n as f32){continue}
                    if road || w>3.1 {
                        self.bx(f,[x,0.048,z],[0.26,0.057,l/n as f32-0.012],CONC);
                        self.bx(f,[x-side*0.21,0.108,z],[0.046,0.005,0.92],29);
                    }
                }
            }
            if road && w>2.65 && clear(w,0.,3.) {
                let a=f.on(w-0.79,0.,0.,0.);
                for x in [-0.39,0.39]{for z in [-0.77,0.77]{
                    self.bar(a,[x-0.061,0.229,z],[x+0.061,0.229,z],0.232,8);
                    self.bar(a,[x-0.085,0.229,z],[x+0.085,0.229,z],0.11,IRON);
                }}
                self.bx(a,[0.,0.476,0.],[0.58,0.055,1.23],5);
                self.case(a.on(0.,0.531,0.,0.),0.49,0.87,0.76);
            }
        }
        if !(plant||factory||wet||quarry||road||trunk){return}
        let n=(2.*l/if plant{21.}else if factory{13.}else if trunk{24.}else{10.}).ceil() as i32;
        let pitch=2.*l/n as f32;
        if wet{
            // A dry central causeway crosses flooded intake galleries.
            for k in [-1.,1.]{
                let half=(w-2.9)*0.5;
                // Keep a cross-dyke opposite each door, even when a
                // younger occupation cut through the tank wall.
                let mut gaps=vec![];
                for door in &openings {
                    let d=f.q.conjugate()*(world(origin(p)+door.at,door.sill)-f.p);
                    if k*d.x>w-0.38 {
                        let r=door.width as f32*0.5+0.83;
                        gaps.push((d.z-r,d.z+r));
                    }
                }
                gaps.sort_by(|a,b|a.0.total_cmp(&b.0));
                gaps.push((l-3.4,l));
                let mut start=3.4-l;
                for (stop,after) in gaps {
                    let len=(stop-start)*0.5;
                    let a=f.on(k*(half+1.88),0.,start+len,0.);
                    start=start.max(after);
                    if len<1.5 {continue}
                    self.out.add(a.block([0.,-0.62,0.],[half,0.67,len]).carve().layer(7).mat(CONC));
                    self.pool(a,half,len,-0.17,1.06);
                    let posts=(len*0.74).ceil() as i32;
                    for x in [-half,half]{
                        self.bx(a,[x,0.079,0.],[0.085,0.11,len],CONC);
                        for y in [0.53,1.03] {
                            self.bar(a,[x,y,-len],[x,y,len],0.032,5);
                            let z=len*x.signum();
                            self.bar(a,[-half,y,z],[half,y,z],0.032,5);
                        }
                        for j in 0..=posts {
                            let z=len*(2.*j as f32/posts as f32-1.);
                            self.bar(a,[x,0.12,z],[x,1.05,z],0.029,IRON);
                        }
                    }
                }
            }
        }
        for j in 0..n {
            let z=(j as f32+0.5)*pitch-l;
            let a=f.on(0.,0.,z,0.);
            let live=powered && (j as u32+self.key%11)%7!=3;
            let lift=if plant||factory {h*0.64}else{(h-0.29).min(6.)};
            if !trunk || s.gauge.is_none() {
                if lift<h-0.38{self.bar(a,[0.,lift,0.],[0.,h,0.],0.021,IRON)}
                self.light(a.on(0.,lift,0.,0.),live);
                if live && w>5. {self.out.lights.push(Light::point(a.at(0.,lift-0.51,0.),0.36,vec3(44.,34.,21.)))}
            }
            if wet||quarry {
                let rows=((w-1.42)/5.5).ceil() as i32;
                for i in 0..rows {
                    let x=(w-1.62)*(i as f32+0.64)/rows as f32;
                    for k in [-1.,1.]{
                        if !clear(k*x,z,1.19){continue}
                        let c=a.on(k*x,0.,0.,0.);
                        if wet {
                            self.bar(c,[0.,-1.24,0.],[0.,h,0.],0.58,CONC);
                            self.add(Prim::cone(c.at(0.,h-0.81,0.),c.q,0.6,1.28,0.77,0.03),CONC);
                            self.bar(c,[0.,-0.29,0.],[0.,0.07,0.],0.81,CONC);
                        }else{
                            self.pillar(c,1.21,1.55,h);
                        }
                    }
                }
            }
            if !(plant||factory){continue}
            let rail=h*0.53;
            for k in [-1.,1.]{
                let x=k*(w-1.65);
                if clear(x,z,0.39) {
                    self.bx(a,[x,rail*0.5,0.],[0.22,rail*0.5,0.22],5);
                    self.bx(a,[x,0.25,0.],[0.48,0.26,0.47],CONC);
                    self.bar(a,[x,rail-1.67,0.],[x-k*1.36,rail,0.],0.132,5);
                }
                self.bx(a,[x,rail,0.],[0.154,0.39,pitch*0.5],5);
                self.bx(a,[x,rail+0.4,0.],[0.34,0.061,pitch*0.5],IRON);
                if !clear(x,z,3.1){continue}
                let q=a.on(k*w*0.49,0.,0.,-k*FRAC_PI_2);
                if plant{
                    let radius=(w*0.18).min(3.);
                    self.bx(q,[0.,0.21,0.],[radius+0.54,0.24,radius+0.52],CONC);
                    self.bar(q,[0.,0.42,0.],[0.,2.26,0.],radius,CAST);
                    for y in [0.58,2.18]{self.bar(q,[0.,y,0.],[0.,y+0.13,0.],radius+0.14,5)}
                    self.bar(q,[0.,2.28,0.],[0.,2.57,0.],radius*0.57,IRON);
                    for m in 0..16{
                        let t=m as f32*PI/8.;
                        let c=q.on(0.,0.,0.,t);
                        self.bx(c,[0.,1.37,radius],[0.068,0.67,0.104],5);
                        self.bar(c,[0.,2.31,radius],[0.,2.39,radius],0.07,IRON);
                    }
                    self.bar(q,[0.,1.21,-w*0.56],[0.,1.21,0.],0.61,5);
                    if live{self.source(q.at(0.,2.61,0.),"winding",0.39,j as u32)}
                }else{
                    self.bx(q,[0.,0.56,0.],[3.18,0.17,0.86],5);
                    for i in -6..=6{
                        self.bar(q,[i as f32*0.47,0.78,-0.82],[i as f32*0.47,0.78,0.82],0.117,IRON);
                    }
                    for side in [-1.,1.]{
                        self.bx(q,[side*2.28,0.24,0.],[0.18,0.29,0.76],CAST);
                        self.bx(q,[0.,1.75,side*0.953],[0.33,1.74,0.161],5);
                    }
                    self.bx(q,[0.,3.44,0.],[0.47,0.25,1.14],CAST);
                    self.bar(q,[0.,1.8,0.],[0.,3.56,0.],0.264,IRON);
                    if j%3!=1{self.case(q.on(-1.61,0.9,0.,0.),0.49,0.59,0.66)}
                }
            }
            if j==n/2 || j%9==1{
                for k in [-1.,1.] {self.bx(a,[0.,rail+0.87,k*0.65],[w-1.25,0.37,0.167],5)}
                self.bx(a,[0.,rail+0.97,0.],[0.83,0.46,0.84],CAST);
                for k in [-1.,1.] {self.bar(a,[k*0.21,rail+0.72,0.],[k*0.21,3.92,0.],0.032,IRON)}
                self.add(Prim::torus(a.at(0.,3.78,0.),a.q*Quat::from_rotation_x(FRAC_PI_2),0.258,0.059,PI),GRIP);
            }
        }
    }

    /// Rock left standing when the stone round it was taken. It runs whole
    /// from floor to roof; only the skins of its beds have come away, a
    /// hand or less deep, and the pieces lie at its foot.
    pub(super) fn pillar(&mut self,c:Frame,hx:f32,hz:f32,h:f32){
        self.out.add(Prim::cuboid(c.at(0.,h*0.5,0.),c.q,vec3(hx-0.09,h*0.5+0.03,hz-0.09),0.04).mat(23).layer(8));
        let mut y=0.;
        while y<h {
            let tall=self.r.range(0.22,0.66).min(h-y+0.03);
            let take=if self.r.chance(0.13) {0.07} else {self.r.range(0.,0.006)};
            let (dx,dz)=(self.r.range(-0.004,0.004),self.r.range(-0.004,0.004));
            self.out.add(Prim::cuboid(c.at(dx,y+tall*0.5,dz),c.q,vec3(hx-take,tall*0.5+0.004,hz-take),self.r.range(0.006,0.022)).mat(23).layer(8));
            y+=tall.max(0.05);
        }
        for _ in 0..self.r.int(5,11) {
            let side=if self.r.chance(0.5) {1.} else {-1.};
            let t=self.r.range(-1.,1.);
            let out=self.r.range(0.05,0.34);
            let (x,z)=if self.r.chance(0.5) {(side*(hx+out),t*hz)} else {(t*hx,side*(hz+out))};
            let s=self.r.range(0.035,0.14);
            self.out.add(Prim::block(c.at(x,s*0.3,z),c.q*Quat::from_rotation_y(self.r.f()*3.1),vec3(s*1.4,s*0.42,s),3,self.r.u(),0.012).mat(23).layer(8));
        }
        // The roof was left a little wider where it meets the pillar.
        self.out.add(Prim::cuboid(c.at(0.,h-0.06,0.),c.q,vec3(hx+0.14,0.12,hz+0.14),0.09).mat(23).layer(8));
    }

}
