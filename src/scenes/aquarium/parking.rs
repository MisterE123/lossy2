use super::*;
use campus::{Lot,lots};

fn forecourt(l:Lot,origin:[i64;2])->F{
    F{o:vec3((l.x-origin[0]) as f32,0.,(l.z-origin[1]) as f32),q:Quat::IDENTITY}
}
fn free(sites:&[Campus],l:Lot,x:f32,z:f32,pad:f32)->bool{
    sites.iter().filter(|s|s.lot.key==l.key).all(|s|{
        let (u,v)=s.local(l.x+x.round() as i64,l.z+z.round() as i64);
        !s.occupied(u,v,pad) && !(u.abs()<pad+3.7 && v>=0. && v<32.+pad)
    })
}
// Identity, address, height and lamp state are also used by the distant pass.
pub(super) fn standards(l:Lot,sites:&[Campus],mut emit:impl FnMut(f32,f32,f32,u32,bool)){
    for i in -5i32..=5 {for j in -5i32..=5{
        let key=hash(&[l.key,i as u32,j as u32,481]);
        let inside=((i*41).abs() as f32) < l.rx && ((j*41).abs() as f32)<l.rz;
        if (!inside && key%5>1) || key%9==0 {continue}
        let x=i as f32*41.+(mix(key)%9) as f32-4.;
        let z=j as f32*41.+(mix(key^83)%9) as f32-4.;
        let u=l.rx-x.abs();let v=l.rz-z.abs();
        if (u.min(v)>2. && u.min(v)<20.) || !free(sites,l,x,z,5.){continue}
        emit(x,z,7.6+(mix(key^471)%38) as f32*0.1,key,mix(key^39)%10!=0)
    }}
}
impl Build<'_>{
    pub(super) fn loading(&mut self,g:F,len:f32){
        if len<3.{return}
        self.b(g,[0.,-0.096,len/2.],[9.6,0.141,len],CONCRETE);
        self.b(g,[0.,-0.018,1.92],[9.53,0.048,0.31],GRATE);
        self.b(g,[0.,-0.018,len-0.27],[9.54,0.048,0.28],PATCH);
        for side in [-1.,1.]{
            self.b(g,[side*2.32,-0.017,len*0.5],[0.127,0.037,len],ROAD);
            self.b(g,[side*2.23,0.54,0.21],[0.27,1.08,0.35],RUBBER);
            for j in 0..(len/1.32) as i32{
                let angle=g.q*Quat::from_rotation_y(side*0.51);
                let p=g.at(3.55*side,-0.019,j as f32*1.32+0.64);
                self.add(Prim::cuboid(p,angle,vec3(1.03,0.018,0.087),0.008),STRIPE)
            }
            if len>=12.{
                self.b(g,[side*4.66,0.028,len*0.5],[0.24,0.23,len-1.2],CONCRETE);
                self.pipe(g,[side*4.55,-0.04,len-1.12],[side*4.55,0.98,len-1.12],0.119,STRIPE);
                self.pipe(g,[side*4.55,0.66,len-1.12],[side*4.55,0.82,len-1.12],0.126,RUBBER);
            }
        }
    }
    pub(super) fn arcade(&mut self,s:&Campus,g:F,detail:Detail){
        self.key=s.key;
        let len=21.6;
        self.b(g,[0.,4.16,len/2.],[5.65,0.32,len],if s.wings[0].old {BRONZE}else{WALL});
        for side in [-1.,1.]{
            self.b(g,[side*2.56,3.99,len/2.],[0.14,0.49,len],FRAME);
            for k in 0..4{
                let z=4.2+k as f32*5.53;
                self.pipe(g,[side*2.49,-0.11,z],[side*2.49,4.1,z],0.116,STEEL);
                if detail==Detail::Inside{
                    self.pipe(g,[side*2.49,-0.11,z],[side*2.49,0.47,z],0.21,CONCRETE);
                    self.rod(g,[side*2.49,2.83,z],[side*0.6,4.1,z],0.069,STEEL);
                }
            }
        }
        if detail==Detail::Inside{
            for i in 0..3{self.strip(g,[0.,3.93,5.6+6.8*i as f32],1.52,COLD)}
            self.b(g,[0.,-0.085,len/2.],[4.62,0.105,len],CONCRETE);
        }
    }
    pub(super) fn parking(&mut self,seed:u32,origin:[i64;2],a:&Aabb,detail:Detail,sites:&[Campus]){
        let lo=[origin[0]+a.lo.x.floor() as i64,origin[1]+a.lo.z.floor() as i64];
        let hi=[origin[0]+a.hi.x.ceil() as i64,origin[1]+a.hi.z.ceil() as i64];
        let mid=(a.lo+a.hi)*0.5;
        for x in (lo[0]-2).div_euclid(64)..=(hi[0]+2).div_euclid(64){
            for z in (lo[1]-2).div_euclid(64)..=(hi[1]+2).div_euclid(64){
                self.key=hash(&[seed,x as u32,z as u32]);
                let f=F{o:vec3((x*64+32-origin[0]) as f32,0.,(z*64+32-origin[1]) as f32),q:Quat::IDENTITY};
                self.b(f,[0.,-1.1,0.],[65.,2.,65.],ASPHALT)
            }
        }
        let reach=(a.hi-mid).max_element().ceil() as i64;
        for l in lots(seed,origin[0]+mid.x.round() as i64,origin[1]+mid.z.round() as i64,reach+35){
            let f=forecourt(l,origin);
            if !a.grow(243.).has(f.o){continue}
            self.key=l.key;
            // One inbound boulevard forks into two one-way arcs. The
            // empty band beside each curb is a pedestrian apron.
            for q in 0..4{
                let (x,z)=if q%2==0{(l.rx,l.rz)}else{(l.rz,l.rx)};
                let g=f.sub(0.,0.,0.,q as f32*RIGHT);
                self.b(g,[0.,-0.102,z-11.5],[2.*x-14.,0.054,9.1],PATCH);
                for side in [-1.,1.]{
                    self.b(g,[side*(x-13.)/2.,-0.083,z-16.],[x-23.,0.022,0.16],ROAD);
                    if q!=l.entry{
                        self.b(g,[side*(x-13.)/2.,-0.083,z-7.16],[x-23.,0.022,0.15],ROAD);
                    }
                }
                if detail!=Detail::Inside{continue}
                for j in -12i32..=12{
                    let u=j as f32*8.;
                    if u.abs()<x-19. && !(q==l.entry && j==0){self.b(g,[u,-0.077,z-11.5],[3.7,0.022,0.11],ROAD)}
                }
                if q==l.entry{
                    // Keep the entry leg only as far as the first later annex.
                    for k in 0..20{
                        let y=z-4.+k as f32*8.;
                        let (a,b)=campus::rotate(q,0.,y);
                        if y>227. || !free(sites,l,a,b,6.){break}
                        self.b(g,[0.,-0.107,y],[10.,0.063,8.08],PATCH);
                        for u in [-4.8,0.,4.8]{self.b(g,[u,-0.073,y],[0.116,0.023,if u==0.{4.}else{8.}],ROAD)}
                    }
                }
            }
            let mut islands=Vec::new();
            standards(l,sites,|x,z,h,key,on|{
                islands.push((x,z));
                let g=f.sub(x,0.,z,0.);
                if !a.grow(35.).has(g.o){return}
                self.key=key;
                if detail==Detail::Skyline{
                    if on{
                        self.lamp(g,[0.,h-0.34,0.],vec3(412.,214.,90.),31.);
                        for x in [-1.32,1.32]{self.b(g,[x,h-0.125,0.],[0.68,0.078,0.38],AMBER)}
                    }
                    return
                }
                self.b(g,[0.,-0.046,0.],[2.27,0.29,8.42],CONCRETE);
                self.pipe(g,[0.,0.,0.],[0.,0.63,0.],0.31,FRAME);
                self.pipe(g,[0.,0.56,0.],[0.,h,0.],0.091,BRONZE);
                self.pipe(g,[-1.33,h,0.],[1.33,h,0.],0.074,STEEL);
                for side in [-1.,1.]{
                    self.b(g,[side*1.32,h,0.],[0.77,0.24,0.49],FRAME);
                    self.b(g,[side*1.32,h-0.125,0.],[0.68,0.078,0.38],if on{AMBER}else{STEEL});
                }
                if on{self.lamp(g,[0.,h-0.34,0.],vec3(412.,214.,90.),31.)}
                if detail==Detail::Inside{
                    for k in -2..=2{
                        self.b(g,[0.,0.116,k as f32*1.58],[1.83,0.083,1.53],PATCH);
                        self.grass(g,[0.66,0.147,k as f32*1.58+0.67],mix(key^k as u32))
                    }
                }
            });
            if detail!=Detail::Inside{continue}
            // Each half takes its direction from the nearest developed
            // frontage. The aisle between them leads back to the ring.
            for i in -5i32..=5 {for j in -5i32..=5{
                let x=i as f32*39.;let z=j as f32*39.;
                let block=f.sub(x,0.,z,0.);
                if !a.grow(33.).has(block.o){continue}
                let key=hash(&[l.key,i as u32,j as u32,77]);
                let inner=x.abs()<l.rx-27. && z.abs()<l.rz-27.;
                let outer=x.abs()>l.rx+24. || z.abs()>l.rz+24.;
                if (!inner && !outer) || (outer && key%5>1){continue}
                let nearest=sites.iter().filter(|s|s.lot.key==l.key).min_by_key(|s|{
                    let a=s.x-l.x-x as i64;let b=s.z-l.z-z as i64;a*a+b*b
                });
                let q=nearest.map_or(l.entry,|s|s.quarter);
                let g=block.sub(0.,0.,0.,q as f32*RIGHT);
                self.key=key;
                let clear=|u:f32,v:f32,r:f32|{
                    let (a,b)=campus::rotate(q,u,v);
                    let (a,b)=(a+x,b+z);
                    let ring=(l.rx-a.abs()).min(l.rz-b.abs());
                    let (dx,dz)=campus::rotate(4-l.entry,a,b);
                    let entry=if l.entry%2==0{l.rz}else{l.rx};
                    !(dz>entry-18. && dx.abs()<6.+r) && (ring>16.5+r || ring<6.-r) &&
                    free(sites,l,a,b,r) && islands.iter().all(|&(x,z)|(x-a).abs()>1.17+r || (z-b).abs()>4.25+r)
                };
                for side in [-1f32,1.]{
                    let v=side*8.85;
                    let mut r=Rng::new(&[key,side.to_bits()]);
                    // Paired slopes lead to a common trench along the wheel stops.
                    for col in -6..=6{
                        let u=col as f32*2.64;
                        if !clear(u,v,5.7){continue}
                        for sign in [-1.,1.]{
                            let a=g.sub(u,0.,v,0.);
                            let slope=a.q*Quat::from_rotation_x(-sign*0.015);
                            self.add(Prim::cuboid(a.at(0.,-0.104,sign*2.79),slope,vec3(1.33,0.055,2.7),0.008),ASPHALT);
                            if r.chance(0.92){
                                self.add(Prim::cuboid(a.at(-1.29,-0.042,sign*2.79),slope,vec3(0.052,0.014,2.61),0.005),ROAD);
                            }
                            if r.chance(0.58){
                                self.b(a.sub(0.,0.,sign*0.91,r.about(0.,0.047)),[0.,0.004,0.],[1.79,0.177,0.25],CONCRETE);
                            }
                        }
                        self.b(g,[u,-0.085,v],[2.65,0.039,0.27],GRATE);
                        if r.chance(0.23){self.grass(g,[u+0.81,-0.05,v+0.44],r.u())}
                    }
                }
                if clear(0.,0.,4.) && key%3==0{self.b(g.sub(0.,0.,0.,0.076),[0.,-0.096,0.],[6.1,0.037,2.71],PATCH)}
            }}
        }
    }
    fn grass(&mut self,f:F,c:[f32;3],seed:u32){
        self.o.tufts.push(Alive{kind:0,pos:f.p(c),size:Vec3::splat(0.55),color:vec3(0.13,0.15,0.039),seed,count:52,par:vec4(0.12+(seed%23) as f32*0.01,0.,0.,11.)})
    }
}
