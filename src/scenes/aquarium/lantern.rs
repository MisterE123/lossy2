//! End of the wet main. Some buildings have room for a tall return
//! gallery here. The side passage, upper walk and cart lane all meet it.
use super::*;

impl Build<'_> {
    pub(super) fn lantern(&mut self, s:&Campus,w:&Wing,f:F,detail:Detail) {
        let side=if w.reverse {-1.}else{1.};
        let g=f.sub(side*w.width*0.5,0.,-s.depth*0.5,side*RIGHT);
        let r=s.depth*0.5+6.;
        let h=w.deck+6.4;
        if h>w.roof {self.b(g,[0.,(h+w.roof)*0.5,0.],[2.*r,h-w.roof,0.3],FRAME);}
        let mat=if w.old {BRONZE}else{WALL};
        for sign in [-1.,1.]{
            let wall=g.sub(sign*r,0.,7.,sign*RIGHT);
            self.b(wall,[0.,1.8,0.],[14.,3.6,0.29],mat);
            self.b(wall,[0.,h-0.52,0.],[14.,1.06,0.34],FRAME);
            if detail==Detail::Skyline {
                self.b(wall,[0.,(h+2.6)*0.5,0.],[14.,h-4.55,0.092],GUIDE);
            } else {
                self.pane(wall,[0.,(h+2.6)*0.5,0.],14.,h-4.55,0.043,0.36);
            }
            for j in -3..=3 {
                self.b(wall,[j as f32*2.24,h*0.5,0.2],[0.31,h,0.42],mat);
            }
        }
        let front=g.sub(0.,0.,14.,0.);
        self.wall(front,-r,r,3.64,&[(0.,3.6,3.12)],FRAME);
        self.b(front,[0.,h-0.5,0.],[2.*r,1.,0.38],mat);
        if detail==Detail::Skyline {
            self.b(front,[0.,(h+2.64)*0.5,0.],[2.*r,h-4.64,0.12],GUIDE);
        } else {
            self.pane(front,[0.,(h+2.64)*0.5,0.],2.*r,h-4.64,0.054,0.21);
        }
        self.b(g,[0.,h+0.09,7.],[2.*r+0.67,0.34,14.62],FRAME);
        // A raised ventilation lantern above the middle of the roof.
        self.pipe(g,[0.,h,7.],[0.,h+1.9,7.],4.4,FRAME);
        for j in 0..4{
            let y=h+0.43+j as f32*0.43;
            self.pipe(g,[0.,y,7.],[0.,y+0.13,7.],4.73,mat)
        }
        self.b(front,[0.,3.29,1.04],[5.83,0.19,2.49],STEEL);
        self.lamp(front,[0.,3.03,1.07],COLD*23.,13.);
        for j in -4..=4 {
            let x=r*j as f32/4.;
            self.b(front,[x,(h+3.61)*0.5,0.],[0.17,h-3.61,0.36],STEEL);
        }
        if detail!=Detail::Inside{return;}
        self.b(g,[0.,-0.086,7.],[2.*r,0.215,14.],if w.old {PINK}else{TILE});
        // The rim path is a return, with a gap in the balustrade into
        // the main building. Keep the doorway beneath it clear.
        self.b(g,[0.,w.deck-0.16,0.42],[2.65,0.32,4.12],GRATE);
        for sign in [-1.,1.]{
            self.rail(g,[1.29*sign,w.deck,-1.6],[1.29*sign,w.deck,1.97],STEEL);
            self.b(g,[sign*2.91,w.deck-0.16,2.97],[8.28,0.32,2.12],GRATE);
            self.rail(g,[sign*1.32,w.deck,1.96],[sign*6.98,w.deck,1.96],STEEL);
            self.rail(g,[sign*6.98,w.deck,1.96],[sign*6.98,w.deck,3.98],STEEL);
            for x in [2.72,6.62] {
                self.pipe(g,[sign*x,0.,2.16],[sign*x,h,2.16],0.126,mat);
                self.rod(g,[sign*x,2.77,2.16],[sign*x,w.deck-0.2,3.77],0.09,mat);
            }
            self.bench(g,sign*(r-3.35),8.6,2.86);
            self.strip(g,[sign*(r-2.71),h-0.35,7.],2.52,WHITE);
            self.lamp(g,[sign*5.,w.deck-0.57,3.12],WHITE*12.,8.);
        }
        self.rail(g,[-6.98,w.deck,3.98],[6.98,w.deck,3.98],STEEL);
        self.island(g.sub(0.,0.,7.,0.),w,h);
    }

    fn island(&mut self,g:F,w:&Wing,h:f32) {
        // Cut 45 degree corners off one column map. The four straight
        // windows face full cells. Masonry encloses the stepped wet edge.
        let level=w.deck-0.39;
        let tint=vec3(0.083,0.54,0.68);
        let start=self.o.marks.len();
        self.pool(g,6.,6.,0.32,level,tint,0.068,0.22);
        for i in 0..24i32 {for j in 0..24i32{
            if (2*i-23).abs()+(2*j-23).abs()>34 {
                let k=(i*24+j) as usize;
                self.o.marks[start+k]=0;
                self.o.marks[start+k+576]=0;
            }
        }}
        self.pipe(g,[0.,0.,0.],[0.,0.32,0.],3.54,SAND);
        for j in 0..8 {
            let panel=g.sub(0.,0.,0.,j as f32*PI/4.);
            let top=level+0.21;
            if j%2==0 {
                self.b(panel,[0.,0.31,3.16],[2.77,0.62,0.39],FRAME);
                self.pane(panel,[0.,(top+0.45)*0.5,3.085],2.56,top-0.68,0.17,0.26);
                self.b(panel,[0.,top-0.087,3.16],[2.77,0.22,0.39],STEEL);
                for x in [-1.19,1.19]{
                    self.b(panel,[x,top*0.5,3.13],[0.16,top,0.34],BRONZE);
                }
            }else{
                self.b(panel,[0.,top*0.5,3.09],[2.75,top,0.61],FRAME);
                self.pipe(panel,[0.,0.,3.45],[0.,h,3.45],0.103,ENAMEL);
            }
            self.b(panel,[0.,top+0.075,3.145],[2.68,0.17,0.51],FRAME);
            self.rod(panel,[0.,top+1.6,2.13],[0.,h,2.13],0.035,STEEL);
            self.b(panel,[0.,top+1.6,2.13],[1.82,0.17,0.54],FRAME);
            self.b(panel,[0.,top+1.49,2.13],[1.53,0.08,0.41],LIT);
        }
        let mut lamp=Light::spot(g.at(0.,level+2.,0.),Vec3::NEG_Y,59.,0.43,COLD*112.);
        lamp.seed=Light::CANOPY;lamp.reach=13.;self.o.lights.push(lamp);
        let mut rng=Rng::new(&[w.key,934]);
        for i in 0..15{
            let t=i as f32*2.39996;
            let radius=0.11*i as f32;
            let p=g.at(radius*t.cos(),0.37,radius*t.sin());
            let height=(1.87-radius)*rng.range(0.48,0.91);
            self.o.add(Prim::block(p+Vec3::Y*(height*0.59),g.q*Quat::from_rotation_y(t),vec3(0.59,height,0.61),8,rng.u(),0.06).mat(ROCK));
            let size=level-0.42-height*1.31;
            self.o.tufts.push(Alive{kind:2,pos:p+Vec3::Y*(height*1.31),size:vec3(1.5,size+0.6,1.5),color:vec3(0.44,0.36,0.052),seed:rng.u(),count:192,par:vec4(size,t,0.,18.)});
        }
    }
}
