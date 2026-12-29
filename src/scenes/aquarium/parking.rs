use super::*;

// Rows follow a single piece of paving. An infill building suppresses
// both the standard and the bays in its apron.
pub(super) fn standards(s:&Campus,mut emit:impl FnMut(P,f32,u32,bool)){
    for (i,r) in s.yard.iter().enumerate(){
        let key=mix(s.key^i as u32);
        let m=(r.u/19.).round().max(1.) as u32;
        let n=(r.v/21.).round().max(1.) as u32;
        for x in 0..m{for z in 0..n{
            let k=mix(key^x^(z<<16));
            let p=r.c.add(pt(r.u*((2*x+1) as f32/m as f32-1.),r.v*((2*z+1) as f32/n as f32-1.)));
            if s.inside(p) || s.terrace(i).is_some_and(|(r,_,_)|r.has(p,1.)) || s.garage.is_some_and(|a|a.site.has(p,2.)) || s.island.is_some_and(|a|a.has(p,4.)) || r.u.min(r.v)<5.{continue}
            emit(p,7.6+(key%42) as f32*0.081,k,(k%101) as f32>18.*s.history.wear)
        }}
    }
}
impl Build<'_>{
    pub(super) fn parking(&mut self,s:&Campus,g:F,a:&Aabb,detail:Detail){
        let near=a.grow(17.);
        let h=s.history.roof;
        let old=s.history.age>0.54;
        let metal=if old{BRONZE}else{STEEL};
        let m=if old{BRICK}else{WALL};
        if let Some(r)=s.island{
            let f=g.sub(r.c.x,0.,r.c.z,0.);
            self.b(f,[0.,h,0.],[2.*r.u+1.,0.46,2.*r.v+1.],metal);
            if detail==Detail::Inside{
                self.b(f,[0.,0.06,0.],[r.u*2.,0.088,r.v*2.],PINK);
                self.b(f,[0.,0.51,0.],[5.1,1.,1.13],GLAZE);self.strip(f,[0.,3.08,0.],3.79,WHITE*4.);
                self.bench(f,0.,4.5,4.);
            }
        }
        for (a,b) in s.fronts(){
            let (at,len)=g.line(a,b);
            let n=(len/27.).ceil() as usize;
            let pitch=len/n as f32;
            for j in 0..n{
                let f=at.sub((j as f32+0.5)*pitch-len/2.,0.,0.,0.);
                if detail==Detail::Skyline || pitch<6.9{
                    self.b(f,[0.,h/2.,0.],[pitch+0.065,h+0.36,0.42],m);
                    continue
                }
                let u=pitch/2.;
                let top=(h*0.76).clamp(3.45,6.1);
                self.b(f,[0.,(h+top)/2.,0.],[pitch+0.074,h-top+0.45,0.49],m);
                self.b(f,[0.,h+0.29,0.],[pitch+0.075,0.26,0.73],metal);
                let door=(pitch*0.14).clamp(1.53,2.45);
                self.b(f,[0.,(top+3.02)/2.,0.],[2.*door+0.27,top-2.94,0.44],FRAME);
                self.b(f,[0.,3.04,1.24],[door*2.+1.33,0.22,3.22],metal);
                for side in [-1.,1.]{
                    let span=u-door;
                    let x=side*(u+door)/2.;
                    self.b(f,[x,0.31,0.],[span+0.051,0.66,0.52],CONCRETE);
                    self.pane(f,[x,(top+0.61)/2.,0.],span,top-0.58,0.062,s.history.wear);
                    let count=(span/(s.history.grid*0.45)).ceil() as u32;
                    for k in 0..=count{
                        let end=k==0 || k==count;
                        let a=side*(door+k as f32*span/count as f32);
                        self.b(f,[a,top/2.,0.],[if end{0.31}else{0.093},top+0.11,if end{0.59}else{0.19}],metal);
                    }
                    self.b(f,[x,2.81,0.],[span,0.102,0.14],metal);
                    self.rod(f,[side*door,top-0.11,0.14],[side*door,3.12,2.74],0.042,metal);
                    if detail==Detail::Inside && near.has(f.o){
                        self.b(f,[side*(door-0.14),1.45,-0.35],[0.16,2.91,0.77],FRAME);
                        self.strip(f,[x,top-0.4,-1.34],span*0.56,if old{WHITE*3.}else{COLD*2.6});
                    }
                }
                self.strip(f,[0.,2.87,1.27],door,WHITE*5.);
                if detail==Detail::Inside && near.has(f.o){
                    self.lamp(f,[0.,2.61,1.33],WHITE*27.,10.);
                    self.b(f,[0.,0.045,0.31],[door*2.,0.06,2.18],RUBBER);
                    self.b(f,[0.,3.64,0.34],[2.8,0.62,0.27],GUIDE);
                    self.note(f,[0.,3.64,0.5],"Aquarium","Main concourse. Beyond the inner doors follow the brass rails to the upper walks.");
                }
            }
        }
        for (i,r) in s.yard.iter().enumerate(){
            let e=g.sub(r.c.x,0.,r.c.z,0.);
            for slice in buildings::subtract(&s.paving[i],s.garage.filter(|j|j.down>0).map(|j|j.site.corners()).into_iter()){
                self.slab(g,&slice,-0.038,0.114,ASPHALT)
            }
            let raised=s.terrace(i);
            if let Some((site,axis,y))=raised{
                let t=g.sub(site.c.x,0.,site.c.z,axis as f32*RIGHT);
                let (u,v)=if axis%2==0{(site.u,site.v)}else{(site.v,site.u)};
                let run=(10.*y).min(0.76*v);
                let start=run-v;
                let length=v-start;
                let angle=y.atan2(run);
                self.b(t,[0.,y*0.5,run*0.5],[2.*u,y,length],CONCRETE);
                self.b(t,[0.,y+0.025,run*0.5],[2.*u,0.054,length],ASPHALT);
                self.add(Prim::cuboid(t.at(0.,y*0.5-0.081,run*0.5-v),t.q*Quat::from_rotation_x(-angle),
                    vec3(u,0.124,0.5*run.hypot(y)+0.04),0.01),ASPHALT);
                for side in [-1.,1.]{
                    self.b(t,[side*(u-0.15),0.5*y+0.11,0.5*run],[0.29,y+0.3,length],CONCRETE);
                    if detail==Detail::Inside{
                        self.pipe(t,[side*(u-0.15),0.14,-v],[side*(u-0.15),y+0.15,start],0.136,CONCRETE);
                        self.rail(t,[side*(u-0.15),y,start],[side*(u-0.15),y,v-0.15],STEEL);
                    }
                }
                if detail==Detail::Inside{
                    self.rail(t,[-u,y,v-0.16],[u,y,v-0.16],STEEL);
                    self.b(t,[0.,0.046,-v-0.31],[2.*u,0.027,0.42],GRATE);
                    for j in 0..((length-2.)/2.64) as i32{
                        self.b(t,[2.97-u,y+0.06,start+1.4+j as f32*2.64],[4.87,0.018,0.105],STRIPE)
                    }
                }
            }
            if detail!=Detail::Inside{continue}
            let mut rng=Rng::new(&[s.key,i as u32,356]);
            let (a,b,f)=if r.u>r.v{(r.u,r.v,e)}else{(r.v,r.u,e.sub(0.,0.,0.,RIGHT))};
            let yaw=rng.range(-0.27,0.27);
            let spacing=rng.range(2.51,3.04);
            let long=rng.range(7.63,9.2);
            let pitch=rng.range(-0.38,0.38);
            let off=rng.range(-2.7,2.7);
            let rows=((b+1.8)/long).ceil() as i32;
            let clear=|p:Vec3,radius:f32|{
                let p=pt(p.x,p.z);
                !raised.is_some_and(|(site,_,_)|site.has(p,radius)) &&
                !s.garage.is_some_and(|r|r.site.has(p,radius)) &&
                !s.island.is_some_and(|r|r.has(p,radius)) &&
                campus::edges(&s.paving[i]).all(|(a,b)|b.sub(a).cross(p.sub(a))>radius*b.sub(a).len())
            };
            let bays=(a/spacing).ceil() as i32;
            for row in -rows..rows{
                let z=(row as f32+0.5)*long+off;
                let t=row as f32*0.56+pitch;
                let rowf=f.sub(t.sin()*1.4,0.,z,yaw+0.12*t.sin());
                let stop=(mix(s.key^row as u32)%7) as i32;
                if rng.u()%9==0{continue}
                for j in -bays..=bays{
                    let x=j as f32*spacing;
                    let bay=rowf.sub(x,0.,0.81*(t+x*0.085).sin(),pitch);
                    let p=bay.o-g.o;
                    if !near.has(bay.o) || !clear(p,2.94) || j==stop && row%2==1{continue}
                    if j.abs()%14==1{continue}
                    let edge=if row%2==0{2.35}else{-2.35};
                    self.b(bay,[0.,0.043,0.],[0.106,0.015,4.8],STRIPE);
                    if s.history.conversion>0.35 && (j+row)%3!=0{
                        self.b(bay.sub(0.46,0.,0.,-pitch*0.7+0.08),[0.,0.043,0.21],[0.12,0.011,4.04],ROAD)
                    }
                    if j.abs()%14==0{
                        self.b(bay,[0.,0.13,0.],[1.07,0.22,5.66],CONCRETE);
                        self.b(bay,[0.,0.245,edge],[0.61,0.03,0.65],GRATE);
                        self.grass(bay,[0.,0.24,-edge],mix(s.key^j as u32))
                    }
                }
            }
            for _ in 0..((a*b/147.) as u32){
                let x=rng.range(-a+1.,a-1.);let z=rng.range(-b+1.,b-1.);
                let len=rng.range(0.6,3.6);
                let p=f.at(x,0.,z)-g.o;
                if !near.has(g.o+p) || !clear(p,2.2){continue}
                self.b(f,[x,0.04,z],[len,0.006,len*0.61],PATCH);
                self.b(f,[x,0.046,z],[0.34,0.012,0.54],GRATE);
            }
        }
        standards(s,|p,h,k,on|{
            let f=g.sub(p.x,0.,p.z,0.);
            if !near.has(f.o) && detail==Detail::Inside{return}
            self.pipe(f,[0.,0.,0.],[0.,h,0.],0.093,STEEL);
            self.pipe(f,[0.,0.,0.],[0.,0.89,0.],0.28,CONCRETE);
            for sign in [-1.,1.]{
                self.b(f,[sign*0.69,h,0.],[1.48,0.16,0.35],FRAME);
                self.b(f,[sign*1.08,h-0.113,0.],[0.68,0.08,0.32],if on{AMBER}else{STEEL})
            }
            if on{self.lamp(f,[0.,h-0.34,0.],vec3(608.,286.,89.),25.)}
            if detail==Detail::Inside{self.grass(f,[0.28,0.044,0.],k)}
        })
    }
    fn grass(&mut self,f:F,c:[f32;3],seed:u32){
        self.o.tufts.push(Alive{kind:0,pos:f.p(c),size:Vec3::splat(0.55),color:vec3(0.13,0.15,0.039),seed,count:52,par:vec4(0.12+(seed%23) as f32*0.01,0.,0.,11.)})
    }
}
