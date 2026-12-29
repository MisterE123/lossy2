use super::*;

impl Build<'_>{
    fn flight(&mut self,f:F,a:f32,b:f32,y0:f32,y1:f32,m:u32){
        let slope=(y1-y0).atan2(b-a);
        self.add(Prim::cuboid(f.at((a+b)/2.,(y0+y1)/2.-0.126,0.),
            f.q*Quat::from_rotation_z(slope),vec3((b-a).hypot(y1-y0)*0.5+0.035,0.13,1.28),0.014),m);
        for z in [-1.21,1.21]{
            self.rail(f,[a,y0,z],[b,y1,z],STEEL);
            self.rod(f,[a,y0-0.22,z],[b,y1-0.22,z],0.095,FRAME);
        }
    }
    pub(super) fn loop_ramp(&mut self,f:F,w:&Wing){
        let (u,v)=(w.width/2.-3.3,w.front-3.3);
        let m=if w.old{GLAZE}else{TILE};
        let start=if w.old{0.125}else{0.024};
        let flights=w.levels*4;
        for i in 0..=flights{
            let (a,b)=if i%2==0{(u,v)}else{(v,u)};
            let side=f.sub(0.,0.,0.,(i%4) as f32*RIGHT).sub(0.,0.,b,0.);
            let y=start+w.deck*i as f32/4.;
            self.b(side,[-a,y-0.132,0.],[2.58,0.27,2.58],m);
            if i==0{self.rail(side,[-a-1.22,y,-1.22],[-a-1.22,y,1.22],STEEL)}
            if i>0{
                self.rail(side,[-a-1.22,y,1.22],[-a+1.22,y,1.22],STEEL);
                self.rail(side,[-a-1.22,y,-1.22],[-a-1.22,y,1.22],STEEL);
                self.strip(side,[-a,y-0.35,0.],1.27,if w.old{WHITE}else{COLD});
            }
            if i<4{
                self.pipe(side,[-a-1.22,0.,1.22],[-a-1.22,w.roof,1.22],0.14,if w.old{BRONZE}else{WALL});
                self.rod(side,[0.,y+0.26,1.2],[0.,w.roof,1.2],0.058,STEEL);
            }
            // The first turns are over a closed plinth. End the infill
            // only where a person can pass beneath both edge girders.
            if i>0 && y<2.62{
                self.b(side,[-a,y*0.5-0.1,0.],[2.54,y+0.12,2.54],if w.old{GLAZE}else{WALL});
            }
            if i<flights && y<2.62{
                let span=2.*a-2.52;
                let run=span*((2.62-y)*4./w.deck).min(1.);
                let n=(run/1.28).ceil() as i32;
                let pitch=run/n as f32;
                for j in 0..n{
                    let s=j as f32*pitch;
                    let head=y+s*w.deck/(4.*span);
                    if head>0.17{
                        self.b(side,[-a+1.26+s+pitch/2.,head/2.-0.065,0.],
                            [pitch+0.04,head-0.035,2.54],if w.old{GLAZE}else{WALL});
                    }
                }
            }
            if i<flights{self.flight(side,-a+1.26,a-1.26,y,y+w.deck/4.,m)}
            else{
                // The upper landing runs out over the last turn.
                self.flight(side,-a+1.26,a-1.26,y,y,m);
                self.rail(side,[a-1.26,y,-1.21],[a-1.26,y,1.21],STEEL);
                self.rod(side,[a-1.33,y-0.2,1.21],[a-1.33,w.roof,1.21],0.05,FRAME);
            }
        }
    }
    pub(super) fn stacked(&mut self,f:F,w:&Wing){
        let (x,z)=(w.width*0.5-3.,w.front-3.);
        let m=if w.old{BRONZE}else{STEEL};
        let n=(w.deck/0.161).ceil() as u32;
        let run=n as f32*0.31;
        let floor=if w.old{0.125}else{0.024};
        for level in 1..=w.levels{
            let high=floor+level as f32*w.deck;
            let low=high-w.deck;
            let at=f.sub(0.,0.,-z,0.);
            // Prim::stairs is solid down to its foot. A second flight
            // above this one must leave the first flight clear underneath.
            let rise=w.deck/n as f32;
            for k in 0..n{
                let x=-run/2.+(k as f32+0.5)*0.31;
                let y=low+(k+1) as f32*rise;
                self.b(at,[x,y-rise*0.5-0.027,0.],[0.319,rise+0.054,2.48],TILE);
                self.b(at,[x-0.124,y-0.007,0.],[0.062,0.026,2.47],BRONZE);
            }
            for edge in [-0.97,0.97]{
                self.rod(at,[-run/2.,low-0.12,edge],[run/2.,high-0.12,edge],0.128,STEEL);
            }
            for side in [-1.,1.]{
                self.rail(at,[-run/2.,low,side*1.17],[run/2.,high,side*1.17],m);
                let end=x+1.29;
                let centre=side*(end+run/2.)/2.;
                self.b(at,[centre,high-0.14,0.],[end-run/2.+0.08,0.28,2.64],WALL);
                self.rail(at,[side*run/2.,high,-1.25],[side*end,high,-1.25],m);
                self.rail(at,[side*run/2.,high,1.25],[side*(x-1.25),high,1.25],m);
                self.b(f,[side*x,high-0.14,0.],[2.63,0.28,2.*z-2.56],WALL);
                // Deep cases on alternate balconies. The outside rail stays
                // behind the case, leaving the inner two metres as a walk.
                let count=(z/8.) as i32;
                for j in 0..count {
                    let centre=(j as f32+0.5)*2.*z/count as f32-z;
                    if centre.abs()<3. {continue}
                    let bay=f.sub(side*(x+0.98),high,centre,-side*RIGHT);
                    let board=if w.old{BRONZE}else{FRAME};
                    self.b(bay,[0.,0.83,0.],[3.45,1.68,0.45],board);
                    self.b(bay,[0.,1.28,0.239],[3.33,0.74,0.06],MURAL);
                    self.b(bay,[0.,0.87,0.22],[3.62,0.083,0.56],board);
                    self.b(bay,[0.,1.76,0.13],[3.71,0.15,0.64],board);
                    self.b(bay,[0.,1.68,0.35],[2.99,0.063,0.13],LIT);
                    self.lamp(bay,[0.,1.55,0.53],WHITE*1.3,3.);
                    for k in -3..=3{
                        let h=0.061+(mix(w.key^level^k as u32)%83) as f32*0.001;
                        self.add(Prim::ellipsoid(bay.at(k as f32*0.43,0.93,0.389),bay.q,vec3(0.14,h,0.106)),if k%2==0{LIME}else{ROCK});
                    }
                    self.note(bay,[0.,1.24,0.41],"Shore samples","Pale limestone and dark shore rock, sorted by depth.");
                }
                self.rail(f,[side*(x+1.24),high,-z-1.24],[side*(x+1.24),high,z+1.24],m);
                for k in [-1.,1.]{
                    self.rail(f,[side*(x-1.24),high,k*1.32],[side*(x-1.24),high,k*(z-1.26)],m);
                    if level==1{self.pipe(f,[side*(x+1.23),0.,k*(z-1.41)],[side*(x+1.23),w.roof,k*(z-1.41)],0.21,WALL)}
                }
            }
            // The bottom of the next stair is reached from the left
            // gallery. Guard that edge only on the last floor.
            if level==w.levels{self.rail(at,[-run/2.,high,-1.2],[-run/2.,high,1.2],m)}
            for cross in [0.,z]{
                let half=if cross==0.{x-1.28}else{x+1.28};
                self.b(f,[0.,high-0.146,cross],[2.*half,0.3,2.66],if w.old{GLAZE}else{TILE});
                for side in [-1.,1.]{
                    let r=if cross==z && side>0.{half}else{x-1.26};
                    self.rail(f,[-r,high,cross+1.26*side],[r,high,cross+1.26*side],m);
                }
                self.strip(f,[0.,high-0.41,cross],2.17,WHITE*3.);
            }
        }
    }

    pub(super) fn mall(&mut self,f:F,w:&Wing){
        let bays=((w.front-4.)/8.).floor().max(1.) as i32;
        for side in [-1.,1.]{
            for i in -bays..=bays{
                if i==0{continue}
                let z=(w.front-4.)*i as f32/(bays as f32+0.27);
                let g=f.sub(side*(w.width*0.5-3.73),0.,z,-side*RIGHT);
                if mix(w.key^i as u32^(if side<0.{0x98}else{0x40}))%5==0{
                    self.b(g,[0.,1.72,-2.71],[5.14,3.43,0.29],MURAL);
                    self.bench(g,0.,-0.38,3.34);
                    self.strip(g,[0.,3.88,-2.67],2.27,WHITE);
                }else{self.wallbay(g,w,i)}
            }
        }
        for x in [-1.,1.]{
            let m=if w.old {GLAZE}else{WALL};
            for z in [-w.front+2.38,w.front-2.38]{
                self.b(f,[x*(w.width*0.5-2.56),1.19,z],[0.56,2.4,1.42],m);
            }
        }
        for i in -bays..=bays{
            let z=i as f32*7.28;
            self.b(f,[0.,w.roof-0.19,z],[w.width,0.38,0.22],if w.old{BRONZE}else{WALL});
            self.strip(f,[0.,w.roof-0.44,z],2.4,WHITE*6.);
        }
    }
}
