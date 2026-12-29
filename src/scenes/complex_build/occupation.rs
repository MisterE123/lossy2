use super::*;
use crate::scenes::complex_map::{Exit,Story};

impl Build<'_>{
    // A side-wall bay that the door survey has already cleared. All
    // equipment is measured inwards from the wall. Leave the aisle intact.
    pub(super) fn station(&mut self, a:Frame, l:f32, h:f32, story:Story, power:bool, loss:f32)->bool {
        let name=story.last;
        let stripped=story.exit==Exit::Salvaged;
        let occupied=story.exit==Exit::InUse;
        let hurry=story.exit==Exit::Abandoned;
        let count=(story.crew as i32).min((l*6.).floor() as i32).max(1);
        if story.dug!=name {
            // Saw marks, anchor bolts and the blanked connection remain at
            // the pitch of the original bench or rack.
            for i in 0..=(l*1.3) as i32 {
                let x= -l+0.15+i as f32*1.28;
                self.bx(a,[x,0.21,0.021],[0.069,0.082,0.026],5);
                self.bar(a,[x,0.21,0.],[x,0.21,0.07],0.017,IRON);
            }
            self.bx(a,[0.,h-0.46,0.043],[l*0.82,0.061,0.056],CONC);
        }
        match name {
            "Printer"=>{
                self.bx(a,[0.,0.78,0.48],[l*0.88,0.04,0.45],WOOD);
                for k in [-1.,1.] {self.bx(a,[k*(l*0.88-0.097),0.39,0.47],[0.053,0.39,0.426],WOOD)}
                self.bx(a,[0.,0.968,0.45],[0.49,0.16,0.32],CAST);
                self.bar(a,[-0.41,1.28,0.27],[0.41,1.28,0.27],0.12,8);
                self.bar(a,[-0.27,1.28,0.27],[0.27,1.28,0.27],0.126,29);
                for i in -5..=5 {
                    for j in 0..3 {
                        self.bx(a,[i as f32*0.065,1.137,0.51+j as f32*0.069],[0.024,0.025,0.024],8);
                    }
                }
                self.telephone(a.on(0.31-l,0.,0.08,0.));
            }
            "Lamp room"=>{
                let n=(count+2).max(3).min((l*8.) as i32);
                self.bx(a,[0.,1.58,0.06],[l,0.081,0.054],WOOD);
                self.bx(a,[0.,0.85,0.21],[l,0.043,0.226],5);
                for k in [-1.,1.]{
                    self.bar(a,[k*l*0.86,0.,0.33],[k*l*0.86,0.84,0.33],0.029,IRON);
                }
                for i in 0..n {
                    let x=l*((2*i+1) as f32/n as f32-1.);
                    self.bar(a,[x,1.58,0.09],[x,1.53,0.23],0.011,IRON);
                    self.bar(a,[x,1.53,0.23],[x,1.58,0.23],0.011,IRON);
                    if self.r.chance(if stripped {0.87}else{0.26}){continue}
                    self.add(Prim::torus(a.at(x,1.47,0.19),a.q*Quat::from_rotation_x(FRAC_PI_2),0.067,0.008,PI),5);
                    self.bar(a,[x,1.21,0.19],[x,1.41,0.19],0.062,5);
                    self.bar(a,[x,1.27,0.19],[x,1.37,0.19],0.067,16);
                    self.bx(a,[x,0.98,0.22],[0.073,0.09,0.092],8);
                }
            }
            "Exchange"|"Telephone"|"Relay"|"Switch room"=>{
                let n=(l*3.).ceil() as i32;
                self.bx(a,[0.,1.37,0.13],[l,0.61,0.14],WOOD);
                self.bx(a,[0.,0.79,0.43],[l,0.039,0.41],WOOD);
                for i in 0..n{
                    let x=l*((2*i+1) as f32/n as f32-1.);
                    self.bx(a,[x,1.39,0.28],[l/n as f32-0.012,0.47,0.014],8);
                    for j in 0..6 {
                        let y=1.08+j as f32*0.116;
                        self.bar(a,[x,y,0.286],[x,y,0.324],0.029,GRIP);
                        self.bx(a,[x+0.074,y,0.301],[0.034,0.015,0.008],29);
                    }
                    if !stripped && i%2==0 {
                        let mut last=a.at(x,1.08,0.32);
                        for t in 1..=8 {
                            let u=t as f32/8.;
                            let next=a.at(x+u*0.114,1.08+u*0.35-(PI*u).sin()*0.31,0.32+0.21*(PI*u).sin());
                            self.add(Prim::rod(last,next,0.009,0.009),8);last=next;
                        }
                    }
                    if i%2==1 {self.bar(a,[x,1.97,0.1],[x,h,0.1],0.028,8)}
                }
                for k in [-1.,1.] {self.bx(a,[k*(l-0.086),0.39,0.42],[0.059,0.39,0.38],WOOD)}
                self.telephone(a.on(0.26-l,0.,0.31,0.));
            }
            "Command"|"Weather"|"Radio"|"Dispatch"|"Triage"=>{
                let radio=name=="Radio";
                if radio{self.board(a,l*0.9,true,loss)}else{
                    self.bx(a,[0.,1.57,0.06],[l*0.91,0.629,0.053],WOOD);
                    self.bx(a,[0.,1.57,0.12],[l*0.88,0.598,0.014],if name=="Weather"{29}else{8});
                    for i in -5..=5 {
                        self.bx(a,[i as f32*l*0.15,1.57,0.136],[0.004,0.59,0.004],ZINC);
                        self.bx(a,[0.,1.57+i as f32*0.101,0.136],[l*0.87,0.004,0.004],ZINC);
                    }
                    for _ in 0..count+3{
                        let x=self.r.range(-0.69,0.69)*l;
                        let y=self.r.range(1.12,2.06);
                        self.bx(a,[x,y,0.145],[0.043,0.019,0.01],if hurry{33}else{29});
                    }
                    self.bx(a,[0.,0.779,0.53],[l*0.86,0.038,0.443],WOOD);
                    for k in [-1.,1.]{
                        self.bx(a,[k*l*0.77,0.38,0.53],[0.048,0.38,0.38],WOOD);
                    }
                    if !stripped{
                        for i in 0..count.min(5) {
                            let x=self.r.range(-0.5,0.5)*l;
                            let angle=self.r.range(-0.45,0.45);
                            self.bx(a.on(x,0.826+i as f32*0.009,0.58,angle),[0.;3],[0.144,0.006,0.19],29);
                        }
                    }
                }
                self.telephone(a.on(l-0.19,0.,0.22,0.));
            }
            "Filter"|"Fan room"=>{
                // Dirty plenum, pleated media, clean plenum, then the
                // circular duct. A missing cassette leaves a dark socket.
                let n=(l*1.9).round().max(2.) as i32;
                let half=l/n as f32;
                let y=(h-0.52).min(2.38);
                for j in 0..n{
                    let q=a.on(half*(2*j+1) as f32-l,0.,0.,0.);
                    self.bx(q,[0.,y*0.5,0.19],[half-0.022,y*0.5,0.205],8);
                    for k in [-1.,1.]{
                        self.bx(q,[k*(half-0.034),y*0.5,0.46],[0.035,y*0.5,0.104],ZINC);
                        self.bx(q,[0.,y*0.5+k*(y*0.5-0.064),0.46],[half,0.066,0.11],SHEET);
                    }
                    if stripped && j==n-1 {continue}
                    for i in 0..13{
                        let x=(i as f32-6.)*(half-0.096)/6.;
                        self.bx(q,[x,y*0.5,0.458],[0.018,y*0.5-0.123,0.067],13);
                    }
                }
                self.bar(a,[0.,y-0.17,0.28],[0.,h+0.14,0.28],0.231,ZINC);
                self.air_outlet(a,y,occupied && power);
            }
            "Chapel"=>{
                self.bx(a,[0.,0.82,0.43],[l.min(0.92),0.046,0.371],WOOD);
                for k in [-1.,1.]{
                    self.bx(a,[k*l.min(0.83)*0.78,0.406,0.43],[0.052,0.406,0.313],WOOD);
                    self.bar(a,[k*0.34,0.855,0.43],[k*0.34,1.01,0.43],0.035,29);
                }
                self.bx(a,[0.,1.394,0.12],[0.037,0.526,0.034],WOOD);
                self.bx(a,[0.,1.62,0.12],[0.32,0.039,0.033],WOOD);
                self.bx(a,[0.,0.19,0.97],[l.min(0.77),0.084,0.12],13);
            }
            "Orchard"=>{
                let n=(l*1.21).floor().max(1.) as i32;
                let alive=power && !stripped;
                for j in 0..n{
                    let x=l*((2*j+1) as f32/n as f32-1.);
                    let q=a.on(x,0.,0.73,0.);
                    self.add(Prim::cone(q.at(0.,0.24,0.),q.q,0.34,0.44,0.24,0.02),CONC);
                    self.bar(q,[0.,0.46,0.],[0.,0.5,0.],0.39,23);
                    self.bar(q,[0.,0.47,0.],[0.08,1.64,0.],0.052,WOOD);
                    for i in 0..7 {
                        let t=i as f32*2.4;
                        let pt=vec3(0.4*t.cos(),1.37+0.135*i as f32,0.38*t.sin());
                        self.add(Prim::rod(q.at(0.06,1.08+0.083*i as f32,0.),q.p+q.q*pt,0.028,0.009),WOOD);
                        if alive {
                            for k in 0..5{
                                let r=t+k as f32*1.26;
                                let c=pt+vec3(r.cos()*0.115,0.046*k as f32,r.sin()*0.12);
                                self.add(Prim::ellipsoid(q.p+q.q*c,q.q*Quat::from_rotation_y(r),vec3(0.15,0.036,0.073)),44);
                            }
                            if i%3==0 {self.add(Prim::ellipsoid(q.p+q.q*(pt-Vec3::Y*0.054),q.q,Vec3::splat(0.067)),45)}
                        }
                    }
                    self.bx(q,[0.,2.92,0.],[0.51,0.061,0.18],if alive{9}else{5});
                    self.bar(q,[0.,2.95,0.],[0.,h,0.],0.015,5);
                    if alive {self.out.lights.push(Light::point(q.at(0.,2.77,0.),0.17,vec3(3.4,3.2,2.8)))}
                }
                self.bar(a,[-l,0.55,0.36],[l,0.55,0.36],0.031,5);
                self.ditch(a.on(0.,0.,1.31,FRAC_PI_2),l,false);
            }
            "Battery"=>{
                for y in [0.21,0.88]{
                    self.bx(a,[0.,y,0.31],[l,0.046,0.31],5);
                    for j in 0..(l*4.) as i32 {
                        let x=0.21-l+j as f32*0.49;
                        self.bx(a,[x,y+0.25,0.31],[0.193,0.202,0.24],8);
                        for k in [-1.,1.]{self.bar(a,[x+0.12*k,y+0.41,0.31],[x+0.12*k,y+0.52,0.31],0.024,GRIP)}
                        self.bar(a,[x-0.12,y+0.51,0.31],[x+0.12,y+0.51,0.31],0.014,5);
                    }
                }
                for k in [-1.,1.] {self.bx(a,[k*(l-0.04),0.69,0.26],[0.034,0.69,0.233],5)}
            }
            "Records"|"Timed vault"=>{
                for j in 0..(l*2.7).floor() as i32{
                    let q=a.on(0.36-l+j as f32*0.733,0.,0.,0.);
                    self.bx(q,[0.,0.98,0.32],[0.341,0.98,0.32],5);
                    for k in 0..5{
                        let y=0.234+k as f32*0.374;
                        let z=if hurry && j==0 && k==2 {0.89}else{0.65};
                        self.bx(q,[0.,y,z-0.26],[0.317,0.176,0.28],SHEET);
                        self.bx(q,[0.,y+0.04,z+0.034],[0.092,0.034,0.012],29);
                        self.bar(q,[-0.074,y-0.04,z+0.049],[0.074,y-0.04,z+0.049],0.014,GRIP);
                    }
                }
            }
            "Repair"=>self.bench(a.on(0.,0.,0.52,0.),l*1.8,loss),
            _=>return false
        }
        true
    }
    pub(super) fn air_outlet(&mut self,a:Frame,y:f32,on:bool){
        let q=a.on(0.,y-0.47,0.6,0.);
        self.add(Prim::pipe(q.p,q.at(0.,0.,0.24),0.412,0.35,0.011),ZINC);
        for j in 0..7{
            let r=q.q*Quat::from_rotation_z(2.*PI*j as f32/7.);
            self.add(Prim::cuboid(q.p+r*vec3(0.185,0.,0.112),r*Quat::from_rotation_x(0.27),vec3(0.154,0.069,0.014),0.009),5);
        }
        self.bar(q,[0.,0.,0.],[0.,0.,0.21],0.089,CAST);
        if on {self.source(q.at(0.,0.,0.32),"duct",0.66,71)}
    }
}
