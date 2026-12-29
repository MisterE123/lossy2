//! The depth of the exhibit decides how far the walk has to climb.
//! The oldest frontage is still there when the next wall goes round it.
use super::*;
use campus::Join;

// Repeat the material of a destination at the end of the corridor
// leading to it. These are directions to places that actually exist.
impl Wing {
    fn destination(&self)->(&'static str,u32){
        if self.plant{("Water treatment and laboratories",ENAMEL)}
        else if self.theatre{("Theatre",RED)}
        else if self.trunk(){("Main windows and foyer",BRONZE)}
        else if self.radius>0. && self.levels>0{("Tower walk",BLUE)}
        else if self.radius>0.{("Water garden",GLAZE)}
        else if self.levels>0{("Bridge court",PINK)}
        else{("Long gallery",PAINT)}
    }
}
impl Build<'_>{
    pub(super) fn directory(&mut self,f:F,w:&Wing){
        let (name,m)=w.destination();
        self.b(f,[0.,0.,0.],[1.05,0.57,0.16],FRAME);
        self.b(f,[0.,0.,0.09],[0.98,0.49,0.05],m);
        self.b(f,[0.,0.193,0.12],[0.95,0.047,0.029],GUIDE);
        let levels=if w.trunk(){2}else{1+w.levels};
        for k in 0..levels{
            self.b(f,[-0.32+0.152*k as f32,-0.03,0.135],[0.074,0.213,0.031],PAPER)
        }
        let detail=if w.plant{"Receiving and stores open off the clean passage."}
            else if w.theatre{"The central aisle leads to the screen."}
            else if w.trunk(){"The upper walk runs above the viewing gallery."}
            else if w.radius>0. && w.levels>0{"Follow the rising walk to the surface of the tank."}
            else if w.levels>0{"The stairs at the end lead to the bridges."}
            else{"Exhibits on the ground floor."};
        self.note(f,[0.,0.,0.163],name,detail);
    }
    pub(super) fn connection(&mut self,s:&Campus,j:&Join,f:F,detail:Detail){
        let from=&s.wings[j.parent];
        let to=&s.wings[j.child];
        self.key=to.key;
        let l=j.len;
        let weathered=from.old && !to.old;
        let h=if weathered{3.97}else{4.48};
        self.b(f,[0.,h,l/2.],[5.86,0.36,l+0.44],FRAME);
        for side in [-1.,1.]{
            let wall=f.sub(2.7*side,0.,l/2.,side*RIGHT);
            self.b(wall,[0.,0.53,0.],[l,1.22,0.24],if weathered{BRICK}else{WALL});
            self.b(wall,[0.,h-0.32,0.],[l,0.66,0.23],STEEL);
            if detail==Detail::Skyline{
                self.b(wall,[0.,h*0.5,0.],[l,h-1.,0.11],GUIDE);
            }else{
                self.pane(wall,[0.,h*0.5+0.23,0.],l,h-1.7,0.036,0.48);
                for j in 0..=4{self.b(wall,[l*(j as f32/4.-0.5),h/2.,0.],[0.123,h,0.33],STEEL)}
            }
        }
        if detail!=Detail::Inside{return}
        self.b(f,[0.,-0.042,l/2.],[5.55,0.17,l+0.26],if from.old{GLAZE}else{TILE});
        // Old plinth, cuts through the original coping, and an expansion
        // joint where the floor changes. Service branches enter up high.
        for z in [0.32,l-0.32] {
            for side in [-1.,1.] {
                self.b(f,[side*1.74,1.64,z],[0.27,3.28,0.41],if z<1. && weathered{BRICK}else{STEEL});
                if z<1.{self.pipe(f,[side*2.36,3.38,0.],[side*2.36,3.38,l],0.109,ENAMEL);}
            }
            self.b(f,[0.,3.35,z],[4.2,0.29,0.45],if from.old{BRONZE}else{WALL});
            self.b(f,[0.,0.063,z],[3.49,0.052,0.17],BRONZE);
        }
        // Hang a board in each approach and carry its colour to the door.
        for (a,w) in [(f.sub(0.,0.,l-0.82,0.),from),(f.sub(0.,0.,0.82,PI),to)]{
            self.directory(a.sub(0.,2.702,0.,0.),w);
            for x in [-0.38,0.38]{self.rod(a,[x,2.88,0.],[x,h,0.],0.017,STEEL)}
            for x in [-1.61,1.61]{
                self.b(a,[x,0.061,-1.07],[0.104,0.031,3.19],w.destination().1);
            }
        }
        if weathered{
            for n in 0..4{
                let z=0.68+n as f32*0.46;
                self.b(f,[0.,0.051,z],[5.23,0.043,0.43],BRICK);
            }
            self.b(f,[0.,0.081,2.32],[5.28,0.09,0.12],STEEL);
        }
        self.strip(f,[0.,h-0.26,l/2.],1.27,if to.old {WHITE}else{COLD});
    }

    pub(super) fn addition(&mut self,s:&Campus,w:&Wing,f:F,detail:Detail){
        let (u,v,h)=(w.width/2.,w.front,w.roof);
        let skin=if w.old {BRICK}else if w.plant{CONCRETE}else if w.theatre{FRAME}else{WALL};
        let band=if w.old {BRONZE}else{STEEL};
        let floor=if w.old {0.125}else{0.024};
        self.b(f,[0.,h+0.17,0.],[w.width+0.84,0.4,2.*v+0.84],FRAME);
        // Roof monitors follow the long axis. The tower lantern rises
        // above the surface, the plant has a bank of squat exhausts.
        if w.radius>0. && w.levels>=2{
            self.pipe(f,[0.,h,0.],[0.,h+2.36,0.],w.radius+1.,band);
            for y in [0.49,1.42,2.32]{
                self.pipe(f,[0.,h+y,0.],[0.,h+y+0.17,0.],w.radius+1.41,FRAME)
            }
        }else if w.plant{
            for k in -2..=2{
                self.b(f,[k as f32*6.,h+0.94,0.],[3.28,1.4,2.8],STEEL);
                self.b(f,[k as f32*6.,h+1.23,1.42],[2.9,0.44,0.08],GRATE)
            }
        }else if w.old || w.inset{
            for side in [-1.,1.]{
                self.add(Prim::cuboid(f.at(side*u*0.47,h+1.39,0.),f.q*Quat::from_rotation_z(-side*0.17),
                    vec3(u*0.52,0.14,v+0.43),0.025),BRONZE);
            }
            self.b(f,[0.,h+0.96,0.],[u*1.51,1.83,2.*v],BRICK);
        }else if w.theatre {self.b(f,[0.,h+1.15,-v*0.56],[u*1.72,2.46,v*0.78],FRAME)}
        for i in 0..4{
            let side=i%2==1;
            let span=if side {v}else{u};
            let depth=if side {u}else{v};
            let wall=f.sub(0.,0.,0.,i as f32*RIGHT).sub(0.,0.,depth,0.);
            let door=w.doors[i] || (i==0 && !w.plant) || (i==2 && !w.theatre && !w.plant && w.width>17.);
            let low=if w.plant || w.theatre && i!=0 {h}else{3.59};
            let mut holes=Vec::new();
            if door{holes.push((0.,3.36,3.04))}
            if i==2 && w.plant{holes.push((-w.width*0.25,3.74,3.7))}
            self.wall(wall,-span,span,low,&holes,skin);
            if door{
                self.lamp(wall,[0.,2.78,-1.14],WHITE*24.,10.);
                self.b(wall,[0.,3.214,0.47],[4.26,0.17,1.32],band);
                self.b(wall,[0.,3.12,0.72],[1.64,0.07,0.33],LIT);
            }
            if low>=h{continue}
            let top=h-0.81;
            let n=(2.*span/w.pitch(2.*span)).round() as i32;
            self.b(wall,[0.,h-0.4,0.],[2.*span,0.84,0.48],skin);
            let height=top-low;
            if detail==Detail::Skyline || (w.key%3==1 && i%2==1){
                self.b(wall,[0.,low+height/2.,0.],[2.*span,height,0.22],if i%2==1{skin}else{GUIDE});
            }else{
                self.pane(wall,[0.,low+height/2.,0.],2.*span,height,0.045,if w.old{0.58}else{0.19});
            }
            for k in 0..=n{
                let x=span*(2.*k as f32/n as f32-1.);
                self.b(wall,[x,low+height/2.,0.],[if w.old{0.12}else{0.26},height,0.36],band);
                if x.abs()>2.4{self.b(wall,[x,low/2.,0.18],[0.33,low,0.41],skin)}
            }
            for k in 1..=w.levels{
                self.b(wall,[0.,w.deck*k as f32,0.],[2.*span+0.18,0.32,0.52],band);
            }
        }
        if detail!=Detail::Inside{return}
        self.b(f,[0.,(floor-0.18)/2.,0.],[2.*u,floor+0.18,2.*v],if w.old{GLAZE}else if w.theatre{CLOTH}else{TILE});
        self.directory(f.sub(2.42,1.58,v+0.21,0.),w);
        if w.plant {
            self.works(s,w,f.sub(0.,0.,s.depth+9.,0.));
            return
        }
        if w.theatre {
            self.auditorium(f,w);
            return
        }
        if w.inset {
            // The former garden wall, piers and roof trusses now stand
            // inside the larger envelope. Retain a through door in each side.
            for side in [-1.,1.]{
                let bay=f.sub(side*(u-0.94),0.,0.,side*RIGHT);
                for sign in [-1.,1.]{
                    self.b(bay,[sign*(v+1.4)/2.,0.71,0.],[v-3.,1.4,0.39],GLAZE);
                    self.b(bay,[sign*(v+1.4)/2.,1.45,0.],[v-3.,0.09,0.52],BRONZE);
                }
                let n=(v/2.75).ceil() as i32;
                for i in -n..=n {
                    if i==0{continue}
                    let z=(v-0.8)*i as f32/n as f32;
                    let x=side*(u-0.94);
                    self.pipe(f,[x,0.,z],[x,h,z],0.145,BRONZE);
                    self.pipe(f,[x,0.,z],[x,0.67,z],0.29,GLAZE);
                    self.rod(f,[x,h-2.2,z],[0.,h-0.17,z],0.087,BRONZE);
                }
                self.b(f,[side*(u-0.94),h-2.2,0.],[0.34,0.34,2.*v],BRONZE);
            }
        }
        if w.radius>0.{
            self.column(f,w);
            if w.levels>0{self.loop_ramp(f,w)}
        }else{
            self.mall(f,w);
            if w.levels>0{self.stacked(f,w)}
        }
        if w.width>17.{
            for side in [-1.,1.]{
                self.bench(f,side*(u-4.7),v-1.52,2.25);
            }
        }
        for side in [-1.,1.] {
            self.strip(f,[side*(u-2.5),h-0.28,0.],1.46,if w.old {WHITE}else{COLD});
        }
    }

    fn auditorium(&mut self,f:F,w:&Wing){
        let (u,v)=(w.width/2.,w.front);
        self.b(f,[0.,0.37,2.-v],[w.width-3.,0.71,3.9],WOOD);
        self.b(f,[0.,4.22,1.-v],[w.width-4.,6.4,0.37],SCREEN);
        for side in [-1.,1.]{
            for k in 0..7{self.pipe(f,[side*(u-0.46-k as f32*0.32),0.,1.42-v],[side*(u-0.46-k as f32*0.32),w.roof,1.42-v],0.25,PAINT)}
            let rows=((2.*v-9.)/1.35) as i32;
            for k in 0..rows{
                let z=5.86-v+k as f32*1.35;
                if z.abs()<2.1{continue}
                let y=0.13*(k%5) as f32;
                self.b(f,[side*(u-1.32)/2.,y/2.+0.034,z],[u-4.32,y+0.08,1.32],CLOTH);
                for j in 0..((u-4.5)/0.76) as i32{
                    let x=side*(1.98+j as f32*0.76);
                    self.b(f,[x,y+0.38,z],[0.63,0.59,0.52],CLOTH);
                    self.b(f,[x,y+0.77,z+0.2],[0.67,0.77,0.18],PAINT);
                }
                self.b(f,[side*1.49,y+0.14,z],[0.05,0.08,0.32],AMBER)
            }
            self.lamp(f,[side*5.,4.21,4.88-v],WHITE*38.,12.);
        }
    }
}
