use super::*;

impl Build<'_> {
    // Wall with a list of clear intervals. Finish each return with a jamb
    // instead of cutting through the fittings of a neighbouring room.
    pub(super) fn wall(&mut self,f:F,start:f32,end:f32,h:f32,holes:&[(f32,f32,f32)],m:u32){
        let mut x=start;
        for &(c,w,top) in holes{
            let a=c-w*0.5;let b=c+w*0.5;
            self.b(f,[(a+x)*0.5,h*0.5,0.],[a-x,h,0.23],m);
            self.b(f,[c,(top+h)*0.5,0.],[w,h-top,0.23],m);
            if top<h-0.1 {self.b(f,[c,top,0.],[w+0.17,0.13,0.32],FRAME);}
            for side in [a,b] {self.b(f,[side,top*0.5,0.],[0.12,top,0.32],FRAME)}
            x=b;
        }
        self.b(f,[(end+x)*0.5,h*0.5,0.],[end-x,h,0.23],m)
    }
    pub(super) fn shell(&mut self,s:&Campus,w:&Wing,i:usize,f:F,detail:Detail) {
        let (u,h,t,d)=(w.width*0.5,w.roof,w.front,s.depth);
        let back=s.back();
        let facade=f.sub(0.,0.,t,0.);
        let skin=if w.old {CONCRETE} else {FRAME};
        self.b(f,[0.,h+0.21,(t+back)*0.5],[w.width+0.54,0.46,t-back+0.74],skin);
        self.b(f,[0.,h+0.3,t+0.74],[w.width+0.67,0.44,1.78],STEEL);
        self.b(f,[0.,3.52,t+1.9],[11.,0.38,4.3],skin);
        let bays=(w.width/5.).round() as i32;
        let pitch=w.width/bays as f32;
        let rise=2.+(w.key%5) as f32;
        for k in 0..=bays {
            let x=-u+pitch*k as f32;
            let m=if w.old {BRONZE}else{STEEL};
            if k%2==0 || !w.old{
                let top=h+1.1+rise*(0.48+0.52*(x/u*PI).cos());
                if w.key%3==0 {
                    self.b(f,[x,(h+top)*0.5,t-2.],[1.25,top-h,4.],skin);
                } else {
                    self.pipe(f,[x,h,t-2.],[x,top,t-2.],0.092,m);
                    self.rod(f,[x,top,t-2.],[x,h+0.3,t-9.],0.035,STEEL);
                    self.rod(f,[x,top,t-2.],[x,h+0.31,t+1.35],0.035,STEEL);
                    self.b(f,[x,top,t-2.],[0.2,0.21,0.2],BEACON);
                }
            }
            if detail!=Detail::Skyline {
                if x.abs()>2.65 {self.b(facade,[x,h*0.5,0.],[0.16,h,0.35],m)}
                else {self.b(facade,[x,(h+3.3)*0.5,0.],[0.16,h-3.3,0.35],m)}
            }
        }
        for side in [-1.,1.]{
            let x=side*(u+2.45)*0.5;
            self.b(facade,[x,0.31,0.],[u-2.45,0.67,0.42],skin);
            self.b(facade,[side*2.45,1.62,0.],[0.22,3.3,0.36],STEEL);
            self.b(facade,[side*4.9,1.8,3.54],[0.24,3.6,0.24],STEEL);
            if detail==Detail::Skyline {
                self.b(facade,[x,1.9,0.],[u-2.45,2.55,0.13],if w.theatre{FRAME}else{GUIDE});
            } else if w.theatre{
                self.b(facade,[x,1.91,0.],[u-2.45,2.64,0.23],WALL);
            }else{
                self.pane(facade,[x,1.91,0.],u-2.45,2.64,0.034,0.21);
            }
            let end=s.lantern(w) && side>0.;
            let mut openings=vec![(-d*0.5,3.45,if end{w.deck+2.73}else{3.3})];
            if end {openings.extend([(-d-4.,2.45,2.7),(4.,2.91,3.1)]);openings.sort_by(|a,b|a.0.total_cmp(&b.0));}
            if i==0 && side<0. && s.way.is_some(){
                openings.push((s.way_at(),2.5,2.8));
                openings.sort_by(|a,b|a.0.total_cmp(&b.0));
            }
            self.wall(f.sub(side*(u-0.115),0.,0.,-RIGHT),back,t,h,&openings,skin);
        }
        self.b(facade,[0.,3.28,0.],[w.width,0.28,0.44],FRAME);
        self.b(facade,[0.,h-0.54,0.],[w.width,1.1,0.41],skin);
        let gh=h-4.49;
        if detail==Detail::Skyline {
            self.b(facade,[0.,3.4+gh*0.5,0.],[w.width,gh,0.2],if w.theatre{FRAME}else{GUIDE});
        }else{
            self.pane(facade,[0.,3.4+gh*0.5,0.],w.width,gh,0.04,0.14);
            self.b(facade,[0.,w.deck,0.],[w.width,0.22,0.32],STEEL);
        }
        self.wall(f.sub(0.,0.,back,0.),-u,u,h,&[(w.width*0.25,3.8,3.7)],skin);
        self.b(f,[w.width*0.25,4.,back-1.38],[7.,0.24,3.2],STEEL);
        self.lamp(facade,[0.,3.08,1.66],WHITE*47.,16.);
        self.lamp(f,[w.width*0.25,3.68,back-1.53],COLD*38.,13.);
        if detail!=Detail::Inside{return;}
        self.directory(facade.sub(2.97,1.61,0.32,0.),w);
        for j in -4..=4 {self.b(facade,[0.,-0.098,10.+j as f32*1.21],[3.9,0.028,0.58],ROAD)}
        self.b(f,[0.,-0.093,(t+back)*0.5],[w.width,0.18,t-back],CONCRETE);
        self.b(f,[0.,0.,5.],[w.width-0.33,0.044,10.],if w.old {TILE}else{CLOTH});
        self.b(f,[0.,0.,(t+10.)*0.5],[w.width-0.33,0.045,t-10.],if w.theatre {CLOTH}else if w.old {PINK}else{TILE});
        let v=u-3.;
        self.wall(f.sub(0.,0.,10.,0.),-u,u,h,&[(-v,3.5,h),(v,3.5,h)],if w.old {PAINT}else{WALL});
        for side in [-1.,1.]{
            self.strip(f,[side*v,3.64,9.93],1.84,WHITE);
            self.b(f,[side*v,3.79,9.93],[2.4,0.24,0.7],FRAME);
        }
        self.bridges(f,w,d,s.lantern(w));
        // Where the wet corridor turns into the public circuit the cart
        // wheels run across a trench. A wash station occupies the inside
        // corner while the opening through the end wall stays clear.
        for side in [-1.,1.]{
            let g=f.sub(side*(u-6.),0.,-d*0.5,side*RIGHT);
            let paint=if w.old {BRONZE} else {BLUE};
            self.b(g,[0.,1.43,0.082],[3.46,2.86,0.16],paint);
            self.b(g,[0.,0.91,0.46],[1.39,0.21,0.68],STEEL);
            self.b(g,[0.,1.027,0.46],[1.22,0.04,0.5],FRAME);
            self.pipe(g,[0.,0.,0.46],[0.,0.88,0.46],0.08,PIPE);
            self.pipe(g,[0.,1.31,0.12],[0.,1.31,0.45],0.036,STEEL);
            self.pipe(g,[0.,1.31,0.45],[0.,1.23,0.45],0.036,STEEL);
            self.b(g,[-0.89,1.45,0.28],[0.32,0.68,0.26],WALL);
            self.b(g,[0.,0.01,1.37],[2.86,0.032,0.55],GRATE);
            self.b(g,[0.,2.16,0.18],[1.45,0.43,0.067],PAPER);
            self.note(g,[0.,1.95,0.27],"Wet passage","Wash hands here. Leave the middle of the passage clear for carts.");
            for k in [-1.,1.] {
                self.b(g,[k*1.74,1.16,5.62],[0.27,2.32,0.33],paint);
                self.b(g,[k*1.74,0.53,5.61],[0.31,0.17,0.38],STRIPE);
            }
            self.b(g,[0.,2.88,5.62],[3.7,0.22,0.34],paint);
            self.b(g,[0.,2.79,5.54],[1.76,0.067,0.24],LIT);
        }
    }

    fn bridges(&mut self,f:F,w:&Wing,d:f32,lantern:bool) {
        let (v,h,t)=(w.width*0.5-3.,w.deck,w.front-2.8);
        // The ramp climbs across the back of the viewing aisle. Both the
        // public bridge and the grated inspection walk run between landings.
        let a=-v+1.4;
        let b=v-1.4;
        let rot=Quat::from_rotation_z(h.atan2(b-a));
        self.add(Prim::cuboid(f.at(0.,h*0.5-0.115,7.65),f.q*rot,vec3((b-a).hypot(h)*0.5+0.08,0.12,1.19),0.018),if w.old {PINK}else{TILE});
        for z in [6.51,8.79] {self.rail(f,[a,0.,z],[b,h,z],STEEL)}
        let rear=-d-2.;
        let crossing= -d*0.61;
        // A removable grated span sits on the rim and on hangers for the
        // long tanks. Its two ends interrupt the guard rails on the returns.
        self.b(f,[0.,h-0.085,crossing],[2.*v-2.86,0.17,1.89],GRATE);
        for sign in [-1.,1.] {
            let z=crossing+sign*0.91;
            self.rail(f,[-v+1.405,h,z],[v-1.405,h,z],STEEL);
            self.b(f,[0.,h-0.16,z],[2.*v-2.85,0.29,0.092],FRAME);
            for x in [-v*0.56,0.,v*0.56] {
                self.rod(f,[x,h-0.16,z],[x,w.roof,z],0.035,STEEL);
                self.pipe(f,[x,h+1.14,z],[x,h+1.53,z],0.062,BRONZE);
            }
        }
        for side in [-1.,1.]{
            let x=v*side;
            self.b(f,[x,h-0.16,(t+rear)*0.5],[2.92,0.32,t-rear+2.94],WALL);
            let outer=x+side*1.405;
            if lantern && side>0. {
                self.rail(f,[outer,h,rear-1.4],[outer,h,-d*0.5-1.31],STEEL);
                self.rail(f,[outer,h,-d*0.5+1.31],[outer,h,t+1.4],STEEL);
            } else { self.rail(f,[outer,h,rear-1.4],[outer,h,t+1.4],STEEL); }
            let edge=x-side*1.405;
            self.rail(f,[edge,h,rear+1.38],[edge,h,crossing-0.94],STEEL);
            self.rail(f,[edge,h,crossing+0.94],[edge,h,if side<0. {8.87}else{6.43}],STEEL);
            self.rail(f,[edge,h,8.87],[edge,h,t-1.36],STEEL);
            for z in [1.,t-1.]{
                self.pipe(f,[x-1.28,0.,z],[x-1.28,h,z],0.21,CONCRETE);
                self.pipe(f,[x-1.28,0.,z],[x-1.28,0.24,z],0.23,STEEL);
            }
        }
        for z in [rear,t] {
            self.b(f,[0.,h-0.15,z],[2.*v-2.89,0.3,2.73],if z==t{WALL}else{GRATE});
            for side in [-1.,1.]{
                let y=z+side*1.315;
                if z==rear && side<0. {
                    self.rail(f,[-v-1.4,h,y],[-v+3.,h,y],STEEL);
                    self.rail(f,[-v+5.3,h,y],[v+1.4,h,y],STEEL);
                }else{
                    if z==t && side<0. && !w.theatre{
                        for (a,b) in [(-v+1.4,-9.67),(-6.93,6.93),(9.67,v-1.4)] {
                            self.rail(f,[a,h,y],[b,h,y],STEEL);
                        }
                        continue;
                    }
                    let r=if (z==rear)==(side<0.) {v+1.4}else{v-1.4};
                    self.rail(f,[-r,h,y],[r,h,y],STEEL)
                }
                self.b(f,[0.,h-0.26,y],[2.*v,0.39,0.12],STEEL);
            }
        }
        // Beside the intake main, down to the trolley lane.
        let n=(h/0.162).ceil() as u32;
        let run=n as f32*0.31;
        let x=-v+5.36;
        let z=rear-2.38;
        self.b(f,[x-1.21,h-0.15,z],[2.48,0.3,2.17],GRATE);
        self.add(Prim::stairs(f.at(x+run,0.,z),f.q*Quat::from_rotation_y(-RIGHT),1.02,n,0.31,h/n as f32),CONCRETE);
        self.rail(f,[x-2.4,h,z-1.],[x,h,z-1.],STEEL);
        self.rail(f,[x-2.4,h,z-1.],[x-2.4,h,z+1.],STEEL);
        for dz in [-1.,1.] {self.rail(f,[x,h,z+dz],[x+run,0.,z+dz],STEEL)}
    }

    pub(super) fn court(&mut self,_s:&Campus,w:&Wing,f:F){
        let (u,t,h)=(w.width*0.5,w.front,w.roof);
        if w.theatre{
            let width=w.width*0.49;
            self.b(f,[0.,4.23,10.31],[width,6.25,0.3],FRAME);
            self.b(f,[0.,4.23,10.5],[width-0.34,5.91,0.12],SCREEN);
            let rows=((t-18.)/1.28) as i32;
            for r in 0..rows {
                let y=r as f32*0.12;
                let z=15.7+r as f32*1.28;
                for k in [-1.,1.]{
                    self.b(f,[k*6.,y*0.5,z],[9.,y+0.09,1.26],CLOTH);
                    for j in 0..11{
                        let x=k*(1.98+j as f32*0.79);
                        self.b(f,[x,y+0.27,z],[0.53,0.5,0.45],FRAME);
                        self.b(f,[x,y+0.49,z],[0.65,0.12,0.54],CLOTH);
                        self.b(f,[x,y+0.75,z+0.28],[0.65,0.68,0.12],PAINT)
                    }
                    self.b(f,[k*1.51,y+0.07,z],[0.05,0.065,0.28],AMBER);
                }
            }
            for x in [-u+3.,u-3.,0.] {self.lamp(f,[x,4.4,13.],WHITE*13.,13.)}
        }else{
            let mid=10.+(t-10.)*0.43;
            let desk=f.sub(0.,0.,mid,0.);
            self.b(desk,[0.,0.51,0.],[5.7,1.,1.1],if w.old{WOOD}else{BLUE});
            self.b(desk,[0.,1.075,0.],[6.,0.11,1.33],WALL);
            for x in [-1.65,1.65]{
                self.pipe(desk,[x,1.1,0.],[x,1.52,0.],0.05,FRAME);
                self.b(desk,[x,1.51,0.],[0.66,0.39,0.085],FRAME);
                for j in 0..4 {self.b(desk,[x+0.55,1.15+j as f32*0.014,0.21],[0.21,0.014,0.29],PAPER)}
            }
            self.b(desk,[0.,0.58,0.57],[0.52,0.71,0.05],GUIDE);
            self.b(desk,[0.,0.51,0.61],[0.104,0.32,0.04],LIT);
            self.b(desk,[0.,0.78,0.61],[0.11,0.09,0.04],LIT);
            self.note(desk,[0.,1.15,0.51],"Information","The ramps lead to the upper walk. The stairs beside the pipes return to the lower floor.");
            self.b(f,[0.,3.18,10.15],[w.width-10.,5.98,0.065],MURAL);
            for side in [-1.,1.]{
                self.b(f,[side*8.3,h*0.5,11.62],[3.86,h,3.],CONCRETE);
                self.b(f,[side*8.3,3.1,13.14],[2.94,0.31,0.18],FRAME);
                self.b(f,[side*8.3,3.12,13.24],[0.13,0.07,0.04],AMBER);
                for k in [-1.,1.] {self.b(f,[side*8.3+k*0.67,1.43,13.16],[1.31,2.86,0.12],STEEL)}
                self.b(f,[side*8.3+1.6,1.18,13.18],[0.13,0.34,0.06],BRONZE);
                let x=side*8.3;
                for k in [-1.,1.] {
                    self.b(f,[x+k*0.67,w.deck+1.43,13.16],[1.31,2.86,0.12],STEEL);
                }
                let end=t-4.11;
                if end>13.13 {
                    self.b(f,[x,w.deck-0.15,(13.+end)*0.5],[2.78,0.3,end-12.91],WALL);
                    for k in [-1.,1.] {self.rail(f,[x+k*1.35,w.deck,13.13],[x+k*1.35,w.deck,end],STEEL)}
                }
                self.bench(f,side*(u-6.),t-2.25,2.9);
            }
            for x in [-u+5.,0.,u-5.]{
                self.lamp(f,[x,h-1.12,mid],WHITE*185.,25.);
                self.b(f,[x,h-0.33,mid],[3.1,0.64,0.72],WALL);
                self.b(f,[x,h-0.69,mid],[2.8,0.14,0.57],LIT);
            }
            self.lamp(f,[0.,3.8,t-2.7],WHITE*52.,16.);
        }
        // A trussed clerestory makes the white bridge visible from outside.
        let z=t-3.;
        for j in 0..=8{
            let x=-u+2.*u*j as f32/8.;
            self.pipe(f,[x,h-0.24,10.],[x,h-0.24,t],0.17,WALL);
            if j<8 {
                for k in [0.,1.]{self.rod(f,[x+k*u/4.,h-0.16,z],[x+u/8.,h-1.86,z],0.14,WALL)}
            }
        }
        self.b(f,[0.,h-1.9,z],[w.width,0.32,0.51],WALL);
        // Tie rods carry the upper public bridge. The soffit lights mark
        // the path back to the doors after the ticket desk has closed.
        for j in -3..=3{
            let x=j as f32*u*0.25;
            for k in [-1.31,1.31]{
                self.rod(f,[x,w.deck-0.29,t-2.8+k],[x,h-0.18,t-2.8+k],0.055,WALL);
            }
            self.b(f,[x,w.deck-0.33,t-2.8],[0.22,0.26,2.83],WALL);
            self.pipe(f,[x,w.deck-0.47,t-2.8],[x,w.deck-0.52,t-2.8],0.096,LIT);
        }
    }
}
