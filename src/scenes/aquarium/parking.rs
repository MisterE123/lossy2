use super::*;

fn clear(sites:&[Campus],x:i64,z:i64,r:f32)->bool{
    sites.iter().all(|s| {
        let (x,z)=s.local(x,z);
        s.wings.iter().enumerate().all(|(i,w)|{
            let v=if w.reverse {-s.depth-z} else {z};
            let u=(x-w.centre()).abs();
            let clear=u>w.width*0.5+r || v<s.back()-r-3. || v>w.front+r+3.;
            let annex=s.lantern(w) && (x-w.left-w.width-7.).abs()<7.55+r && (z+s.depth*0.5).abs()<s.depth*0.5+6.75+r;
            clear && !annex && !(u<3.+r && v>w.front && v<w.front+28.+r) && !(i==0 && s.way.is_some() && (x-w.left+8.).abs()<8.+r && (z-s.way_at()).abs()<5.+r)
        })
    })
}

impl Build<'_>{
    pub(super) fn parking(&mut self,seed:u32,origin:[i64;2],a:&Aabb,detail:Detail,sites:&[Campus]){
        let lo=[origin[0]+a.lo.x.floor() as i64,origin[1]+a.lo.z.floor() as i64];
        let hi=[origin[0]+a.hi.x.ceil() as i64,origin[1]+a.hi.z.ceil() as i64];
        let frame=|x:i64,z:i64| F{o:vec3((x-origin[0]) as f32,0.,(z-origin[1]) as f32),q:Quat::IDENTITY};
        // The base course continues beneath every building. Plates overlap
        // horizontally so the distance never comes up to zero at a joint.
        for x in (lo[0]-2).div_euclid(64)..=(hi[0]+2).div_euclid(64){
            for z in (lo[1]-2).div_euclid(64)..=(hi[1]+2).div_euclid(64){
                self.key=hash(&[seed,x as u32,z as u32]);
                self.b(frame(x*64+32,z*64+32),[0.,-1.1,0.],[65.,2.,65.],ASPHALT)
            }
        }
        for j in (lo[1]-42).div_euclid(18)..=(hi[1]+42).div_euclid(18){
            let row=hash(&[seed,j as u32,114]);
            let shift=(row%13) as i64;
            for i in (lo[0]-48).div_euclid(26)..=(hi[0]+48).div_euclid(26){
                let x=i*26+shift;
                let z=j*18;
                let f=frame(x,z);
                self.key=hash(&[row,i as u32]);
                let mut r=Rng::new(&[self.key]);
                if clear(sites,x,z,5.) && self.key%4==0{
                    let h=r.range(7.6,10.7);
                    self.b(f,[0.,-0.02,0.],[2.1,0.26,8.6],CONCRETE);
                    self.pipe(f,[0.,0.,0.],[0.,0.65,0.],0.32,FRAME);
                    self.pipe(f,[0.,0.5,0.],[0.,h,0.],0.084,BRONZE);
                    self.pipe(f,[-1.35,h,0.],[1.35,h,0.],0.06,STEEL);
                    for side in [-1.,1.]{
                        self.b(f,[1.32*side,h,0.],[0.79,0.22,0.44],FRAME);
                        self.b(f,[1.32*side,h-0.13,0.],[0.66,0.075,0.38],AMBER);
                    }
                    self.lamp(f,[0.,h-0.34,0.],vec3(490.,232.,83.),31.);
                    if detail==Detail::Inside{
                        for k in -2..=2{
                            self.b(f,[0.,0.114,k as f32*1.58],[1.69,0.09,1.54],PATCH);
                            self.grass(f,[r.range(-0.7,0.7),0.15,k as f32*1.58+0.76],r.u());
                        }
                    }
                }
                if detail!=Detail::Inside{continue;}
                if clear(sites,x,z,2.) && self.key%3==1{
                    self.b(f,[0.,-0.097,0.],[0.68,0.026,1.15],FRAME);
                    for k in -5..=5 {self.b(f,[0.,-0.074,k as f32*0.091],[0.58,0.027,0.036],STEEL)}
                    self.grass(f,[0.34,-0.1,0.38],r.u());
                }
                if clear(sites,x+9,z+9,5.) && r.chance(0.6) {
                    let a=f.sub(9.,0.,9.,r.about(0.,0.13));
                    self.b(a,[0.,-0.106,0.],[r.range(1.5,7.),0.035,r.range(0.8,3.7)],PATCH);
                }
                for line in 1..=9{
                    let u=line as f32*2.6;
                    for side in [-1.,1.]{
                        if !clear(sites,x+u.round() as i64,z+3*side as i64,3.2){continue;}
                        if r.chance(0.94){self.b(f,[u,-0.10,3.*side],[0.105,0.028,r.range(4.2,5.1)],ROAD)}
                        if line<9 && r.chance(0.46){
                            let stop=f.sub(u+1.3,0.,side*1.24+r.about(0.,0.07),r.about(0.,0.04));
                            self.b(stop,[0.,-0.04,0.],[1.74,0.18,0.24],CONCRETE);
                            if r.chance(0.32){self.grass(stop,[-0.78,-0.10,0.12],r.u())}
                        }
                    }
                }
            }
        }
    }
    fn grass(&mut self,f:F,c:[f32;3],seed:u32){
        self.o.tufts.push(Alive{kind:0,pos:f.p(c),size:Vec3::splat(0.55),color:vec3(0.13,0.15,0.039),seed,count:52,par:vec4(0.12+(seed%23) as f32*0.01,0.,0.,11.)})
    }
}
