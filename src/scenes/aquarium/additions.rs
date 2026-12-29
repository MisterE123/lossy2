use super::*;
impl Build<'_>{
    pub(super) fn auditorium(&mut self,f:F,w:&Wing){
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

impl Build<'_>{
    // Treads are thin on the inspection walk so the works can pass underneath.
    pub(super) fn climb(&mut self,f:F,x:f32,run:f32,y:f32,h:f32,width:f32){
        let n=(h/0.168).ceil() as i32;
        let step=run/n as f32;
        let rise=h/n as f32;
        for i in 0..n{
            let y=y+(i+1) as f32*rise;
            let a=x+(i as f32+0.5)*step;
            self.b(f,[a,y-rise/2.-0.033,0.],[step+0.019,rise+0.066,width],TILE);
            self.b(f,[a-step/2.+0.036,y,0.],[0.068,0.017,width],STRIPE)
        }
        for d in [-1.,1.]{
            let z=d*(width/2.-0.06);
            self.rail(f,[x,y,z],[x+run,y+h,z],STEEL);
            self.rod(f,[x,y-0.094,z],[x+run,y+h-0.094,z],0.106,STEEL);
        }
    }
    pub(super) fn programme(&mut self,s:&Campus,w:&Wing,f:F){
        let (u,v)=(w.width/2.,w.front);
        let g=f.sub(0.,-w.cut,0.,0.);
        if w.cut>0.{
            self.b(g,[0.,-0.14,0.],[w.width,0.32,2.*v],GLAZE);
            for yaw in [0.,PI]{
                let at=f.sub(0.,0.,0.,yaw).sub(0.,0.,v-1.57,0.);
                self.b(at,[-4.52,-0.129,0.],[2.98,0.3,3.22],PINK);
                self.rail(at,[-5.94,0.,-1.51],[-3.04,0.,-1.51],BRONZE);
                self.rail(at,[-5.94,0.,-1.51],[-5.94,0.,1.51],BRONZE);
                self.climb(at.sub(0.,0.,0.,PI),-3.55,6.62,0.02-w.cut,w.cut,2.82);
                self.strip(at,[-4.5,2.85,0.],2.11,COLD*4.);
                self.lamp(at,[1.,0.86,0.],WHITE*32.,10.);
            }
        }
        if let Some(kind)=w.way{
            self.way(w.key,g.sub(0.,0.,-8.,0.),kind);
            for side in [-1.,1.]{
                let at=g.sub(side*(u-3.64),0.,0.,-side*RIGHT);
                self.wallbay(at,w,0);
            }
        }else if w.works(){
            self.works(w,g.sub(0.,0.,18.-v,0.));
            self.sink(g.sub(2.-u,0.,v-3.,RIGHT));
        }else if w.stage(){
            self.auditorium(g,w)
        }else if w.radius>0.{
            self.column(g,w);
            if w.levels>0{self.loop_ramp(g,w)}
        }else if w.bank(){
            let d=w.depth/2.;
            self.tanks(s,w,g.sub(0.,0.,d,0.));
            let y=w.deck;
            let rear=-d-1.34;
            self.b(g,[0.,y-0.11,rear],[w.width-3.,0.22,2.35],GRATE);
            self.rail(g,[1.53-u,y,rear-1.1],[u-1.53,y,rear-1.1],STEEL);
            self.rail(g,[1.53-u,y,rear+1.1],[u-4.53,y,rear+1.1],STEEL);
            for side in [-1.,1.]{
                let x=side*(u-1.55);
                self.rail(g,[x,y,rear-1.12],[x,y,rear+1.12],STEEL);
                self.pipe(g,[x,0.,rear],[x,y,rear],0.127,STEEL);
            }
            let run=(w.depth+1.4).min(8.);
            self.climb(g.sub(u-3.,0.,rear+1.15,RIGHT),-run,run,0.02,y-0.02,2.46);
            self.strip(g,[0.,y-0.27,rear],3.21,WHITE*3.);
            self.bench(g,-u+3.1,d-1.3,3.6);
            for (a,b,height) in w.returns(){
                let (at,l)=g.line(a,b);
                self.b(at,[0.,height/2.,0.],[l+0.043,height,0.21],if w.old{GLAZE}else{FRAME});
                self.b(at,[0.,height,0.],[l+0.051,0.087,0.255],if w.old{BRONZE}else{ENAMEL});
                for sign in [-1.,1.]{
                    self.b(at,[0.,0.16,0.121*sign],[l+0.044,0.19,0.045],RUBBER);
                    if height>1.38{
                        self.rod(at,[-l/2.,0.91,0.175*sign],[l/2.,0.91,0.175*sign],0.028,STEEL);
                        self.rod(at,[0.,0.91,0.07*sign],[0.,0.91,0.175*sign],0.019,STEEL)
                    }
                }
            }
            if w.slide{self.chute(g,w)}
        }else{
            if w.lagoon(){self.bath(g,w)}
            else if v>10. && u>8.{self.mall(g,w)}
            else{
                let desk=g.sub(2.95-u,0.,0.,RIGHT);
                self.b(desk,[0.,0.49,0.],[4.81,0.95,0.8],if w.old{WOOD}else{GLAZE});
                self.b(desk,[0.,1.,0.],[4.97,0.08,0.97],ENAMEL);
                for k in 0..5{
                    self.b(desk,[1.7-k as f32*0.38,1.07,0.21],[0.24,0.041,0.31],PAPER)
                }
                self.strip(desk,[0.,3.2,0.],2.8,WHITE*5.);
                self.bench(g.sub(u-2.47,0.,0.,-RIGHT),0.,0.,4.);
            }
            if w.levels>0{self.stacked(g,w)}
        }
    }
    // The last pitch of the tiled slide. Its lip clears the same open tank
    // that the inspection walk and the public window look into.
    fn chute(&mut self,g:F,w:&Wing){
        let (d,h)=(w.depth/2.,w.deck);
        let a=g.sub(-w.width*0.19,h,-d,0.);
        self.o.named.push(("Complex slide".into(),g.at(0.,1.62,d+2.12),g.yaw()));
        let y=(w.roof-h-0.68).min(3.67);
        self.b(a,[0.,y-0.63,-2.29],[3.11,1.67,0.34],FRAME);
        self.b(a,[0.,y-0.57,-2.09],[2.33,1.35,0.09],RUBBER);
        self.note(a,[0.,y-0.64,-2.02],"Flume inlet","Isolate the upper landing before opening the gate.");
        for i in 0..12{
            let at=|i:i32|{let t=i as f32/12.;((y-1.06)*(1.-t).powi(2)-0.13*t,6.*t-2.07)};
            let (y0,z)=at(i);let(y1,z1)=at(i+1);
            let q=a.q*Quat::from_rotation_x((y0-y1).atan2(z1-z));
            let t=F{o:a.at(0.,(y0+y1)/2.,(z+z1)/2.),q};
            let l=(y1-y0).hypot(z1-z)+0.032;
            self.b(t,[0.,-0.08,0.],[2.45,0.16,l],if i%4==0{GLAZE}else{PINK});
            for x in [-1.16,1.16]{self.b(t,[x,0.22,0.],[0.17,0.59,l+0.13],GLAZE)}
        }
    }
}
