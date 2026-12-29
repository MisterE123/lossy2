use super::*;

impl Build<'_>{
    // A way's frame points out of the building. The outer partition and
    // dogleg leave a dry landing with no sight line back into the wing.
    pub(super) fn way(&mut self,s:&Campus,w:&Wing,f:F,kind:Way) {
        let g=f.sub(-w.width*0.5,0.,s.way_at(),-RIGHT);
        let m=match kind {Way::Limestone=>LIME,Way::Baths=>TILE,Way::Dock=>PIPE,Way::Stage=>CLOTH,_=>CONCRETE};
        self.key=mix(w.key^0x55ee);
        self.b(g,[0.,-0.08,8.],[8.,0.2,16.],if kind==Way::Wash{WOOD}else{m});
        self.b(g,[0.,4.68,8.],[8.23,0.27,16.3],m);
        for side in [-1.,1.]{self.b(g,[side*3.92,2.31,8.],[0.21,4.66,16.],m)}
        self.wall(g.sub(0.,0.,8.34,0.),-4.,4.,4.6,&[(-1.72,1.82,2.52)],m);
        self.wall(g.sub(0.,0.,12.1,0.),-4.,4.,4.6,&[(1.91,2.12,2.52)],m);
        self.wall(g.sub(0.,0.,15.91,0.),-4.,4.,4.6,&[(1.91,1.65,2.51)],m);
        // Park the inner leaf against the return. Bolt the outer leaf.
        self.b(g,[-2.61,1.24,9.27],[0.12,2.46,1.78],FRAME);
        self.b(g,[1.91,1.25,15.91],[1.67,2.5,0.16],if kind==Way::Stage{WOOD}else{STEEL});
        self.pipe(g,[1.31,1.04,15.76],[2.56,1.04,15.76],0.037,FRAME);
        for x in [1.35,2.54]{self.b(g,[x,1.04,15.79],[0.096,0.18,0.16],BRONZE)}
        self.b(g,[0.,4.37,10.37],[0.53,0.35,0.53],FRAME);
        self.b(g,[0.,4.14,10.37],[0.26,0.12,0.26],if kind==Way::Limestone{RED}else{AMBER});
        self.lamp(g,[0.,4.,10.37],if kind==Way::Limestone{vec3(5.,0.18,0.09)}else{WHITE*11.},7.);
        self.lamp(g,[1.8,3.6,14.],WHITE*7.,5.);
        self.o.named.push((format!("{kind:?}"),g.at(0.,1.62,1.4),g.yaw()+PI));
        let mut r=Rng::new(&[self.key,7]);
        match kind {
            Way::Limestone=>{
                for i in 0..12{
                    let z=i as f32*0.67;
                    for side in [-1.,1.]{
                        let y=if side>0.{r.range(3.65,4.62)}else{r.range(0.31,3.7)};
                        self.o.add(Prim::block(g.at(3.76*side,y,z),g.q*Quat::from_rotation_z(r.about(0.,0.22)),vec3(r.range(0.54,1.22),0.87,1.32),6,r.u(),0.13).mat(LIME).blend(0.14));
                        self.add(Prim::cone(g.at(2.7*side,4.32,z),g.q,0.05,r.range(0.23,0.59),r.range(0.35,0.91),0.03),LIME)
                    }
                }
                let tank=g.sub(2.69,0.,4.31,0.);
                self.b(tank,[0.,0.31,0.],[2.29,0.62,5.53],LIME);
                for side in [-1.,1.] {self.b(tank,[0.,1.47,side*2.68],[2.31,1.75,0.24],LIME)}
                self.pool(tank,2.,5.,0.62,2.06,vec3(0.25,0.52,0.48),0.24,0.21);
                self.pane(tank.sub(-1.06,0.,0.,-RIGHT),[0.,1.42,0.],5.22,1.65,0.12,0.69);
                self.b(tank,[-1.08,2.26,0.],[0.22,0.16,5.44],FRAME);
                for _ in 0..9{
                    self.o.add(Prim::block(tank.at(r.about(0.31,0.24),0.72,r.range(-2.,2.)),g.q,vec3(0.52,0.41,0.72),6,r.u(),0.07).mat(LIME));
                }
                self.pipe(tank,[0.,1.,0.],[0.,3.2,0.],0.093,PIPE);
                self.pipe(tank,[0.,3.2,0.],[0.,3.2,4.13],0.093,PIPE);
                self.drip(g.at(-2.7,3.91,4.),0.03,2.3,self.key);
                self.rail(g,[-1.91,0.,0.2],[-1.91,0.,6.8],BRONZE);
                self.lamp(tank,[0.,2.72,0.],COLD*6.,6.);
                self.sound(g,[1.,1.,6.],"stream",0.17);
            },
            Way::Tube=>{
                // Side columns and the water over the crown form one
                // continuous exhibit. The dry belt fits between the piers.
                let t=g.sub(0.,0.,4.25,0.);
                for side in [-1.,1.]{
                    self.pane(t.sub(side*1.38,0.,0.,-side*RIGHT),[0.,1.36,0.],6.5,2.74,0.24,0.23);
                    for end in [-3.35,3.35] {self.b(t,[side*2.59,2.,end],[2.58,4.,0.23],FRAME)}
                    for end in [-3.25,0.,3.25] {self.pipe(t,[side*1.29,0.,end],[side*1.29,2.72,end],0.073,STEEL)}
                    self.rail(t,[side*1.12,0.,-3.2],[side*1.12,0.,3.2],STEEL);
                }
                self.pane(F{o:t.at(0.,2.64,0.),q:t.q*Quat::from_rotation_x(RIGHT)},[0.,0.,0.],3.,6.5,0.22,0.15);
                for end in [-3.35,3.35] {self.b(t,[0.,3.36,end],[2.8,1.37,0.23],FRAME)}
                let a=t.at(-3.75,0.,-3.25);let b=t.at(3.75,3.94,3.25);
                let lo=a.min(b);let hi=a.max(b);
                let nx=((hi.x-lo.x)*4.).round() as usize;
                let nz=((hi.z-lo.z)*4.).round() as usize;
                let mut cells=vec![];
                for j in 0..nz{for i in 0..nx{
                    let q=t.q.inverse()*(lo+vec3(i as f32+0.5,0.,j as f32+0.5)*0.25-t.o);
                    cells.push(wet_cell(0.,if q.x.abs()<1.5{1.1}else{3.85},true,0.17,true));
                }}
                self.o.mark(Water{lo,hi,level:3.85,murk:0.17,tint:vec3(0.09,0.51,0.68),flow:0.12,mask:[0;4]},nx,nz,&cells);
                self.b(t,[0.,0.034,0.],[2.,0.093,6.68],RUBBER);
                self.lamp(t,[0.,4.17,0.],COLD*43.,8.);
                for i in 0..7{self.add(Prim::ellipsoid(t.at(2.78,0.33,i as f32-3.),t.q,vec3(0.71,0.87,0.62)),ROCK)}
                for i in 0..6{self.add(Prim::ellipsoid(g.at(3.16,0.17,10.+i as f32*0.34),g.q,Vec3::splat(0.15)),if i%2==0{RED}else{BLUE})}
            },
            Way::Wash=>{
                self.b(g,[2.52,0.46,4.],[1.61,0.92,1.13],TILE);self.sink(g.sub(2.52,0.93,4.,0.));
                for i in 0..9{self.b(g,[-2.9,0.71,i as f32*0.88],[0.1,1.44,0.12],WOOD)}
                self.rod(g,[-2.9,1.16,0.],[-2.9,1.16,7.1],0.035,WOOD);
                self.add(Prim::ellipsoid(g.at(-3.1,0.,6.),g.q,vec3(0.98,0.32,2.14)),SAND);
                self.strip(g,[0.,4.46,4.],1.63,WHITE);
            },
            Way::Garage=>{
                self.pane(g.sub(1.,0.,4.,-RIGHT),[0.,1.7,0.],7.9,3.4,0.037,0.5);
                for z in [0.2,3.94,7.8]{
                    self.b(g,[1.,1.75,z],[0.12,3.53,0.13],FRAME);
                    self.b(g,[2.42,0.024,z],[2.91,0.03,0.11],ROAD)
                }
                self.b(g,[2.91,0.08,2.1],[0.23,0.18,1.86],CONCRETE);
                self.b(g,[0.,3.26,8.17],[2.31,0.96,0.18],GRATE);
                self.strip(g,[0.,4.46,3.],2.21,COLD);
                self.sound(g,[0.,3.,8.],"hum",0.27);
            },
            Way::Baths|Way::Dock=>{
                for side in [-1.,1.]{
                    self.pipe(g,[side*3.,0.,5.],[side*3.,3.9,5.],if kind==Way::Baths{0.71}else{0.24},if kind==Way::Baths{BLUE}else{BRONZE});
                    self.pipe(g,[side*3.,3.9,-3.],[side*3.,3.9,5.],0.18,PIPE);
                    self.rail(g,[side*1.63,0.,0.],[side*1.63,0.,7.91],STRIPE);
                    if kind==Way::Dock{
                        for i in 0..4 {self.add(Prim::torus(g.at(side*2.7,0.24+i as f32*0.093,2.),g.q,0.53,0.049,PI),WOOD)}
                        self.b(g,[side*1.55,0.036,4.],[0.14,0.045,7.91],STRIPE)
                    }
                }
                self.b(g,[0.,0.039,4.],[2.94,0.068,7.91],if kind==Way::Dock{GRATE}else{TILE});
                self.strip(g,[0.,4.46,3.],2.11,COLD);
                self.sound(g,[3.,2.,5.],"pump hum",0.37);
            },
            Way::Stage=>{
                self.b(g,[2.81,0.23,4.],[1.88,0.45,7.68],WOOD);
                for i in 0..9{self.pipe(g,[3.39,0.41,1.+i as f32*0.74],[3.39,4.3,1.+i as f32*0.74],0.42,RED)}
                self.b(g,[2.8,0.94,4.],[0.68,0.98,1.31],WOOD);
                for i in 0..6{self.b(g,[2.86,1.45+i as f32*0.012,4.],[0.26,0.012,0.32],PAPER)}
                self.strip(g,[0.,4.46,4.],1.42,WHITE)
            }
        }
    }
}
