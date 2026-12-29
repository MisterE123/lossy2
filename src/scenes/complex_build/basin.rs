use super::*;
use crate::plan::{Water, WET, wet_cell};

impl Build<'_> {
    // Cover the cell edges with the thickness of the coping.
    pub(super) fn pool(&mut self, f: Frame, x: f32, z: f32, level: f32, depth: f32) {
        let n = (2.*(x.hypot(z)+0.24)/WET).ceil() as usize;
        let r = n as f32*WET*0.5;
        let mut cells = Vec::with_capacity(n*n);
        for j in 0..n {
            for i in 0..n {
                let d = f.q.conjugate()*vec3((i as f32+0.5)*WET-r,0.,(j as f32+0.5)*WET-r);
                let wet = d.x.abs()<x+0.14 && d.z.abs()<z+0.14;
                cells.push(wet_cell(0.,depth,wet,0.54,wet));
            }
        }
        self.out.mark(Water {lo:f.at(0.,level-depth,0.)-vec3(r,0.,r),
            hi:f.at(0.,level+0.022,0.)+vec3(r,0.,r),level:f.p.y+level,murk:0.86,
            tint:vec3(0.26,0.36,0.29), flow:0.035,mask:[0;4]}, n,n,&cells);
    }

    pub(super) fn cistern(&mut self, f: Frame, w: f32, l: f32, h: f32, water: f32, side: f32, doors: &[(Vec3,f32)]) {
        // The inspection walk goes between the door and the near parapet.
        let mut front = 1.22-l;
        for &(p,r) in doors {
            if p.z>0. && p.x.abs()<w-0.35 {return}
            if p.x.abs()>w-0.32 {front=front.max(p.z+r+0.35)}
        }
        // Leave a wider service walk opposite the supply.
        let shift = (w*0.16).min(0.46);
        let x = w-0.44-shift;
        let z = (l-front)*0.5-0.385;
        if z<0.32 {
            // Shallow riveted header tank where a passage crosses the room.
            let d = ((l-front)*0.5-0.185).max(0.175);
            let a = f.on(shift*side,0.,l-d-0.18,0.);
            for k in [-1.,1.] {
                self.bx(a,[k*(x+0.082),0.48,0.],[0.084,0.48,d+0.17],5);
                self.bx(a,[0.,0.48,k*(d+0.082)],[x,0.48,0.084],5);
                self.bx(a,[0.,0.961,k*(d+0.082)],[x+0.17,0.017,0.094],IRON);
                if k==side {
                    self.bar(a,[k*x*0.73,0.06,0.],[k*x*0.73,h,0.],0.079,5);
                } else {
                    self.bar(a,[k*x*0.51,0.71,0.],[k*x*0.51,0.71,d+0.22],0.047,ZINC);
                }
            }
            self.pool(a,x,d,0.81,0.81);
            return
        }
        let a = f.on(shift*side,0.,l-z-0.4,0.);
        let top = self.r.range(0.42,0.64);
        let level = top-0.19+water.min(1.)*0.118;
        for k in [-1.,1.] {
            self.bx(a,[k*(x+0.18),top*0.5,0.],[0.183,top*0.5+0.004,z+0.36],CONC);
            self.bx(a,[0.,top*0.5,k*(z+0.18)],[x,top*0.5+0.004,0.18],CONC);
            self.bx(a,[0.,top,k*(z+0.18)],[x+0.37,0.034,0.197],CONC);
            self.bx(a,[k*(x+0.18),top,0.],[0.19,0.034,z-0.017],CONC);
        }
        let supply = side*(x-0.23);
        self.bar(a,[supply,0.093,z-0.24],[supply,h,z-0.24],0.101,5);
        for y in [top+0.32,h-0.62] {
            self.add(Prim::pipe(a.at(supply,y,z-0.24),a.at(supply,y+0.068,z-0.24),0.151,0.,0.005),CAST);
            self.bx(a,[supply,y+0.032,z+0.092],[0.051,0.02,0.34],IRON);
        }
        // Smaller return to the wall, with a union and immersed strainer.
        let ret = -x*side*0.63;
        let y = top+0.44;
        self.bar(a,[ret,y,z+0.46],[ret,y,z-0.32],0.055,ZINC);
        self.bar(a,[ret,y,z-0.32],[ret,0.11,z-0.32],0.055,ZINC);
        self.add(Prim::pipe(a.at(ret,y,z+0.34),a.at(ret,y,z+0.41),0.136,0.,0.004),CAST);
        self.add(Prim::pipe(a.at(ret,0.09,z-0.32),a.at(ret,top+0.067,z-0.32),0.09,0.,0.006),CAST);
        self.pool(a,x,z,level,level);
        if x*z>0.75 {
            self.source(a.at(0.,level+0.18,0.),"deep water",0.32,51);
        }
        if water>0.12 {
            self.seep(a.at(ret,y-0.05,z-0.17),a.p.y);
        }
        let u = x*0.54*side;
        for dx in [-0.206,0.206] {
            self.bar(a,[u+dx,0.061,0.145-z],[u+dx,top+0.57,0.145-z],0.021,GRIP);
            self.bar(a,[u+dx,top+0.57,0.145-z],[u+dx,top+0.57,-z-0.218],0.021,GRIP);
            self.bar(a,[u+dx,top+0.57,-z-0.218],[u+dx,top,-z-0.218],0.021,GRIP);
        }
        for i in 0..=2 {
            let y = top-0.236*i as f32;
            self.bar(a,[u-0.206,y,0.145-z],[u+0.206,y,0.145-z],0.017,ZINC);
        }
    }

    pub(super) fn puddle(&mut self, a: Frame, r: f32, h:f32) {
        // The low point is below the slab. The floor clips the water.
        self.out.add(Prim::ellipsoid(a.at(0.,0.036,0.),a.q,vec3(r,0.076,r*0.67))
            .carve().mat(4).layer(7).seed(self.key));
        self.pool(a,r,r*0.67,-0.013,0.032);
        self.bar(a,[0.,h+0.02,0.],[0.,h-0.22,0.],0.034,5);
        self.bar(a,[0.,h-0.18,0.],[0.,h-0.225,0.],0.061,CAST);
        self.seep(a.at(0.,h-0.26,0.),a.p.y-0.04);
    }
}

impl Build<'_>{
    pub(super) fn seep(&mut self,tip:Vec3,bed:f32){
        use crate::plan::{Drip,Lands};
        let floor=vec3(tip.x,bed,tip.z);
        self.out.drips.push(Drip{tip,floor,bare:Lands::Wet,land:floor,on:Lands::Wet,depth:0.,
            period:self.r.range(1.56,4.72),phase:self.r.f(),size:self.r.range(0.79,1.3),seed:self.r.u()});
    }

    // The track stays level at the bottom of a sag. The invert keeps
    // falling from both ends to the pump's transverse culvert.
    pub(super) fn gutter(&mut self,s:&Space,f:Frame,w:f32,l:f32) {
        let x=if s.usage=="Freight" {s.plan.half.y as f32-0.38}else{w-0.32};
        if matches!(s.usage,"Freight"|"Service") && (s.floor[1]-s.floor[0]).abs()<0.0001 {
            for side in [-1.,1.] {
                let mut leg=f.on(x,-0.021,side*l*0.5,0.);
                leg.q*=Quat::from_rotation_x(-side*(0.042/l).atan());
                self.ditch(leg,l*0.5,false);
            }
        } else {
            self.ditch(f.on(x,0.,0.,0.),l,false);
        }
    }

    // Rotate the *course* into the permanent water lattice. Each column
    // has its own rest level and current. The slab clips the bank cells.
    pub(super) fn ditch(&mut self,f:Frame,l:f32,covered:bool){
        use crate::plan::{current,slopes};
        let dir=f.q*Vec3::Z;
        let plan=vec3(dir.x,0.,dir.z).normalize();
        let cross=Vec3::Y.cross(plan);
        let fall=dir.y.abs()*2.*l;
        let high=f.p.y+fall*0.5-0.058;
        let d=plan.abs()*l+Vec3::splat(0.56);
        let nx=(2.*d.x/WET).ceil() as usize;
        let nz=(2.*d.z/WET).ceil() as usize;
        let mut cells=vec![0;nx*nz*3];
        let lo=vec3(f.p.x-WET*nx as f32*0.5,high-fall-0.18,f.p.z-WET*nz as f32*0.5);
        let hi=lo+vec3(nx as f32*WET,fall+0.22,nz as f32*WET);
        let speed=if fall>0.001{0.13+1.8*dir.y.abs()}else{0.};
        let flow= -dir.y.signum()*speed*glam::vec2(plan.x,plan.z);
        for j in 0..nz {for i in 0..nx {
            let delta=lo+vec3((i as f32+0.5)*WET,0.,(j as f32+0.5)*WET)-f.p;
            let t=delta.dot(plan)/dir.dot(plan);
            let wet=t.abs()<l+0.12 && delta.dot(cross).abs()<0.245;
            let up=t.clamp(-l,l)*dir.y-fall*0.5;
            let n=j*nx+i;
            cells[n]=wet_cell(up,0.097,wet,0.44,wet);
            if wet {cells[n+nx*nz]=current(flow,0.)}
        }}
        self.out.mark(Water{lo,hi,level:high,murk:0.5,tint:vec3(0.21,0.32,0.27),flow:speed,
            mask:[0,0,0,slopes(fall,dir.y.abs())]},nx,nz,&cells);
        self.out.add(f.block([0.,-0.031,0.],[0.155,0.139,l+0.03]).carve().layer(7).mat(GUTTER));
        for k in [-1.,1.]{
            self.bx(f,[k*0.166,-0.05,0.],[0.017,0.056,l],5);
        }
        let n=(l/0.65).ceil().max(1.) as usize;
        for i in 0..n {
            let z=(2.*i as f32+1.)*l/n as f32-l;
            if covered || i==0 || i+1==n {
                self.bx(f,[0.,-0.011,z],[0.157,0.018,l/n as f32-0.009],IRON);
            }
        }
    }

    pub(super) fn collector(&mut self,f:Frame,h:f32,running:bool){
        self.out.add(f.block([0.,-0.24,0.],[0.67,0.28,0.86]).carve().layer(7).mat(CONC));
        self.pool(f,0.65,0.84,if running {-0.17}else{-0.035},0.34);
        for i in -6..=6 {self.bx(f,[i as f32*0.105,0.,0.],[0.024,0.019,0.87],IRON)}
        for k in [-1.,1.] {self.bx(f,[0.,-0.035,0.71*k],[0.69,0.03,0.036],5)}
        let a=f.on(0.,0.,0.51,0.);
        self.bar(a,[0.,-0.43,0.],[0.,h,0.],0.082,5);
        for y in [0.33,0.44,h-0.37]{self.bar(a,[0.,y,0.],[0.,y+0.043,0.],0.136,CAST)}
        self.bx(a,[0.,0.24,0.],[0.23,0.17,0.19],CAST);
        for i in -3..=3 {self.bx(a,[i as f32*0.055,0.29,0.],[0.014,0.144,0.212],5)}
        self.bar(a,[0.,1.11,0.],[0.,1.11,-0.23],0.027,IRON);
        self.add(Prim::torus(a.at(0.,1.11,-0.24),a.q*Quat::from_rotation_x(FRAC_PI_2),0.135,0.012,PI),GRIP);
        if running {self.source(a.at(0.,0.35,-0.31),"winding",0.47,86)}
        self.bar(a,[0.,h-0.18,0.],[0.18,h-0.18,-0.51],0.029,5);
        self.seep(f.at(0.18,h-0.22,0.),f.p.y-0.51);
    }
}

impl Build<'_> {
    // Project each actual gutter lip through its own opening. A cast
    // culvert under the paving joins straight runs and takes off at a
    // bend. The return into the hoist ends at the riser, outside the stair.
    pub(super) fn channels(&mut self,p:&Parcel,s:&Space,f:Frame,_h:f32){
        if p.work.is_none() {return}
        let mut lips=vec![];
        for o in p.openings.iter().filter(|o|o.pair.contains(&s.key) && o.door!=Door::Bricked){
            let Some(line)=p.spaces.iter().find(|q|q.drain && o.pair.contains(&q.key)) else {continue};
            let inset=if matches!(line.lining,"Raw rock"|"Timber") || line.usage=="Mine"{0.}else{0.14};
            let x=line.plan.half.y-inset-0.32;
            let at=world(origin(p)+o.at-line.plan.axis.perp()*x,o.sill);
            let outward=if o.pair[0]==s.key{o.normal}else{-o.normal};
            lips.push((at,world(outward,0.)));
        }
        let join=|b:&mut Self,a:Vec3,c:Vec3| {
            let d=c-a;
            if d.length()<0.15{return}
            let q=Frame{p:(a+c)*0.5-Vec3::Y*0.006,q:Quat::from_rotation_y(d.x.atan2(d.z))};
            b.ditch(q,d.length()*0.5,true);
        };
        if let Some(&(a,dir))=lips.first(){
            if lips.len()>1 {
                for &(b,back) in &lips[1..] {
                    if dir.dot(back)< -0.99 {join(self,a,b)}else{
                        let corner=a+dir*(b-a).dot(dir);
                        join(self,a,corner);join(self,b,corner);
                    }
                }
            } else if matches!(s.shape,Shape::Stair{..}) {
                if let Some(end)=p.ends.iter().find(|q|q.kind==crate::scenes::complex_map::End::Outfall && q.room==s.key) {
                    let riser=world(origin(p)+end.at,a.y as f64);
                    let pit=Frame{p:riser-f.q*vec3(0.,0.,2.69),q:f.q};
                    join(self,a,a-dir*1.04);
                    join(self,a-dir*1.04,pit.p);
                    self.collector(pit,2.72,p.work.is_some_and(|u|u.state.power));
                    self.bar(pit,[0.,2.65,0.51],[0.,2.65,2.69],0.082,5);
                }
            } else {
                let drain=a-dir*0.91;
                join(self,a,drain);
                self.drain(Frame{p:drain,q:f.q});
            }
        }
    }
}
