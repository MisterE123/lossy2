use super::*;
impl Build<'_>{
    pub(super) fn bath(&mut self,g:F,w:&Wing){
        let h=0.48+w.load*0.34;
        let reach=w.reach();
        let width=w.width-7.;
        let rim=|t:f32,side:f32|{let (c,r)=w.rim(t);pt(c+side*r,(2.*t-1.)*reach)};
        let n=(reach*2.4).ceil() as usize;
        let mut edge=|a:P,b:P|{
            let (at,len)=g.line(a,b);
            self.b(at,[0.,h/2.,0.],[len+0.13,h+0.16,0.31],GLAZE);
            self.b(at,[0.,h+0.117,0.],[len+0.12,0.079,0.4],CERAMIC);
        };
        for sign in [-1.,1.]{
            for k in 0..n{edge(rim(k as f32/n as f32,sign),rim((k+1) as f32/n as f32,sign))}
        }
        for t in [0.,1.]{edge(rim(t,-1.),rim(t,1.))}
        self.pool(g.sub(0.,w.cut,0.,0.),width,reach*2.,0.026-w.cut,h-w.cut,vec3(0.13,0.67,0.69),0.24,0.18);
        let water=self.o.waters.last().unwrap();
        let [base,nx,nz,_]=water.mask;
        let rot=g.q.conjugate();
        for z in 0..nz{
            for x in 0..nx{
                let p=rot*(water.lo+vec3(x as f32+0.5,0.,z as f32+0.5)*0.25-g.o);
                let t=0.5+p.z/(2.*reach);
                let (c,r)=w.rim(t);
                let i=(base-1+x+z*nx) as usize;
                if (p.x-c).abs()>r-0.06{
                    self.o.marks[i]=0;
                    self.o.marks[i+(nx*nz) as usize]=0;
                }else{
                    let slope=(w.rim(t+0.01).0-w.rim(t-0.01).0)/(0.04*reach);
                    let v=g.q*vec3(slope,0.,1.)*((p.x-c)*0.23/r);
                    self.o.marks[i+(nx*nz) as usize]=current(vec2(v.x,v.z),0.);
                }
            }
        }
        let mut rng=Rng::new(&[w.key,921]);
        for i in 0..n{
            let t=rng.range(0.05,0.95);
            let (c,r)=w.rim(t);
            let x=c+r*rng.range(-0.74,0.74);
            let z=(t*2.-1.)*reach;
            self.growth(g.at(x,0.06,z),h-0.13,&mut rng,i%4==0,w.old);
        }
        // Cross at a narrow neck. Leave the ends free for the lower circuit.
        let (c,r)=w.rim(0.5);
        let l=r+0.51;
        let y=h+0.43;
        let at=g.sub(c,0.,0.,0.);
        self.b(at,[0.,y-0.102,0.],[2.*l,0.21,2.46],if w.old{WOOD}else{PINK});
        for z in [-1.16,1.16]{self.rail(at,[-l,y,z],[l,y,z],BRONZE)}
        for yaw in [0.,PI]{
            self.climb(at.sub(0.,0.,0.,yaw),-l-2.3,2.31,0.02,y-0.02,2.42);
            self.strip(at,[0.,0.79,if yaw==0.{1.21}else{-1.21}],l,COLD*1.7)
        }
        for t in [0.12,0.88]{
            let z=(2.*t-1.)*reach;
            let x=w.rim(t).0;
            self.strip(g,[x,w.roof-0.81,z],2.6,COLD*6.);
            self.lamp(g,[x,3.53,z],vec3(13.,49.,56.),11.);
        }
    }
}
