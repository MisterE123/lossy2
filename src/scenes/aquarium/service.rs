use super::*;
use super::water::Habitat;

impl Build<'_>{
    // Wet line, dry line and cable tray run the full length of the delivery
    // lane. Take-offs cross above the trolley clearance.
    pub(super) fn plumb(&mut self,f:F,a:Habitat,h:f32){
        if a.dry{return;}
        let x=a.span*0.5-0.61;
        let z=-a.depth;
        for (i,y) in [3.52,3.91].into_iter().enumerate(){
            let u=if i==0 {-x}else{x};
            // Rise against the trunk, then cross the stair above head height.
            let high=h+2.4+i as f32*0.34;
            let elbow=z-0.3;
            self.pipe(f,[u,y,z-2.41],[u,high,z-2.41],0.105,PIPE);
            self.pipe(f,[u,high,z-2.41],[u,high,elbow],0.105,PIPE);
            self.pipe(f,[u,high-0.23,elbow],[u,high-0.14,elbow],0.149,BRONZE);
            let inlet=if i==0 {a.bottom+0.32}else{a.level-0.19};
            
            self.pipe(f,[u,high,elbow],[u,inlet,elbow],0.099,PIPE);
            self.pipe(f,[u,inlet,z-0.25],[u,inlet,z+0.79],0.107,PIPE);
            self.pipe(f,[u,inlet,z+0.7],[u,inlet,z+0.83],0.15,STEEL);
            for k in -2..=2 {self.rod(f,[u+k as f32*0.046,inlet-0.12,z+0.84],[u+k as f32*0.046,inlet+0.12,z+0.84],0.011,FRAME)}
        }
        if a.span>9.{
            // The ladder rises beside the rear inspection walk.
            for k in [-0.31,0.31]{
                self.rod(f,[k,0.25,z+0.87],[k,h+0.92,z+0.87],0.04,STEEL);
                self.rod(f,[k,h+0.92,z+0.87],[k,h+0.92,z-0.8],0.04,STEEL)
            }
            for i in 1..(h/0.28) as i32 {let y=i as f32*0.28;
                self.rod(f,[-0.31,y,z+0.87],[0.31,y,z+0.87],0.028,STEEL)}
        }
    }
    fn pump_fittings(&mut self,a:F,side:f32){
        // Motor fins parallel to the spindle, bolted end covers and a
        // junction box. Leave room for the coupling to be withdrawn.
        for k in 0..16{
            let theta=k as f32*PI/8.;
            let x=theta.cos()*0.416;
            let y=0.78+theta.sin()*0.416;
            self.rod(a,[x,y,-4.04],[x,y,-2.63],0.027,ENAMEL);
        }
        for z in [-4.21,-2.56]{
            self.pipe(a,[0.,0.78,z-0.05],[0.,0.78,z+0.05],0.446,FRAME);
        }
        self.b(a,[0.,1.24,-3.24],[0.43,0.26,0.55],ENAMEL);
        self.b(a,[0.,1.391,-3.24],[0.47,0.065,0.59],STEEL);
        self.b(a,[0.,1.24,-2.95],[0.28,0.099,0.021],PAPER);
        self.pipe(a,[0.,1.23,-3.24],[-side*1.24,1.23,-3.24],0.044,RUBBER);
        self.pipe(a,[-side*1.24,1.23,-3.24],[-side*1.24,4.63,-3.24],0.044,RUBBER);
        // A differential gauge and a sight glass on the filter face.
        let q=a.sub(0.,0.,-6.3,side*0.72);
        self.pipe(q,[0.,1.85,0.86],[0.,1.85,1.13],0.063,BRONZE);
        self.pipe(q,[0.,1.85,1.09],[0.,1.85,1.25],0.205,FRAME);
        self.pipe(q,[0.,1.85,1.24],[0.,1.85,1.26],0.168,WALL);
        self.rod(q,[0.,1.85,1.27],[0.092,1.94,1.27],0.012,RED);
        self.b(q,[0.,1.46,0.962],[0.37,0.16,0.056],PAPER);
        for y in [0.86,2.72]{
            self.pipe(q,[-0.48,y,0.76],[-0.48,y,1.09],0.077,BRONZE);
        }
        self.pipe(q,[-0.48,0.86,1.04],[-0.48,2.72,1.04],0.048,STEEL);
        for k in 0..11{
            let y=0.96+k as f32*0.162;
            self.b(q,[-0.48,y,1.094],[if k%5==0{0.15}else{0.083},0.022,0.02],FRAME);
        }
    }
    pub(super) fn works(&mut self,w:&Wing,f:F){
        let z=0.;
        let u=w.width*0.5;
        for (y,m,r) in [(3.52,PIPE,0.14),(3.91,ENAMEL,0.16),(4.31,STEEL,0.055)] {
            self.pipe(f,[-u+0.2,y,z-2.41],[u-0.2,y,z-2.41],r,m);
            for j in -3..=3{
                let x=u*j as f32/3.4;
                self.pipe(f,[x-0.04,y,z-2.41],[x+0.04,y,z-2.41],r+0.043,BRONZE)
            }
        }
        self.b(f,[0.,4.83,z-6.4],[w.width-0.4,0.51,0.83],STEEL);
        // The dock receives goods at the right. Dry stores occupy its far
        // edge and preparation is directly across its internal threshold.
        let extra=w.trains();
        let count=5+2*extra;
        let bay=w.width/count as f32;
        for k in 0..count{
            let j=if k<extra{0}else{(k-extra).min(4)};
            self.key=hash(&[w.key,k,0x47]);
            let x=-u+(k as f32+0.5)*bay;
            let g=f.sub(x,0.,z-7.25,0.);
            // Jamb guards and a painted cart lane carry through the doors.
            for side in [-1.,1.]{
                let edge=if j==3 {2.21}else{1.18};
                self.b(g,[side*edge,0.56,0.15],[0.16,1.12,0.14],FRAME);
                self.b(g,[side*edge,0.93,0.232],[0.166,0.14,0.03],STRIPE);
                self.b(g,[side*(edge-0.21),0.01,-0.54],[0.076,0.025,3.42],STRIPE);
            }
            if k!=0{self.b(g,[-bay*0.5,2.9,-5.31],[0.19,5.8,10.62],CONCRETE)}
            self.b(g,[0.,5.88,-5.32],[bay,0.2,10.65],CONCRETE);
            self.wall(g,-bay*0.5,bay*0.5,5.8,&[(0.,if j==3 {4.3}else{2.25},3.4)],WALL);
            self.strip(g,[0.,5.73,-4.65],2.6,COLD);
            self.strip(g,[0.,3.14,0.58],1.61,COLD);
            self.b(g,[0.,3.28,0.58],[1.66,0.21,1.16],STEEL);
            self.b(g,[0.,4.47,-3.2],[0.59,0.52,7.76],STEEL);
            self.b(g,[0.,4.16,-6.91],[0.75,0.14,0.89],GRATE);
            let left=-bay*0.5+1.53;
            let mut r=Rng::new(&[self.key]);
            match j {
                0=>{
                    // Two filter trains in parallel. The discharge lifts to
                    // the header before entering the smaller return main.
                    self.note(g,[1.36,1.44,0.16],"Filtration","Screen   /   pressure filters   /   header");
                    for side in [-1.,1.]{
                        let a=g.sub(side*left,0.,0.,0.);
                        self.b(a,[0.,0.14,-4.7],[2.41,0.29,6.7],CONCRETE);
                        self.pipe(a,[0.,0.24,-6.3],[0.,3.32,-6.3],0.96,BLUE);
                        self.pipe(a,[0.,3.28,-6.3],[0.,3.46,-6.3],1.,STEEL);
                        for y in [0.61,2.93]{self.pipe(a,[0.,y,-6.3],[0.,y+0.1,-6.3],0.99,BRONZE)}
                        self.pipe(a,[0.,0.78,-4.2],[0.,0.78,-2.24],0.41,ENAMEL);
                        self.b(a,[0.,0.44,-3.2],[1.,0.27,1.83],FRAME);
                        self.pipe(a,[0.,0.78,-4.1],[0.,0.78,-6.3],0.18,PIPE);
                        self.pipe(a,[0.,0.78,-2.23],[0.,3.52,-2.23],0.162,PIPE);
                        self.pipe(a,[0.,3.52,-2.23],[0.,3.52,0.93],0.16,PIPE);
                        self.pipe(a,[0.,3.34,-6.3],[0.,4.12,-6.3],0.144,PIPE);
                        self.pipe(a,[0.,4.12,-6.3],[0.,4.12,-9.08],0.14,PIPE);
                        for y in [1.25,1.57,2.17]{
                            self.pipe(a,[0.,y,-2.23],[0.,y+0.075,-2.23],0.252,STEEL);
                            for k in 0..6{let angle=k as f32*PI/3.;
                                self.pipe(a,[angle.cos()*0.21,y-0.025,-2.23+angle.sin()*0.21],[angle.cos()*0.21,y+0.1,-2.23+angle.sin()*0.21],0.026,BRONZE)}
                        }
                        self.pipe(a,[0.,1.87,-2.23],[0.,1.87,-1.83],0.042,STEEL);
                        self.add(Prim::torus(a.at(0.,1.87,-1.83),a.q*Quat::from_rotation_x(RIGHT),0.224,0.024,PI),RED);
                        for k in [-1.,1.] {self.rod(a,[-0.15,1.87+k*0.15,-1.83],[0.15,1.87-k*0.15,-1.83],0.017,RED)}
                        self.b(a,[side*1.135,0.302,-4.66],[0.13,0.03,6.62],STRIPE);
                        self.b(a,[side*1.18,0.16,-4.66],[0.09,0.12,6.62],STRIPE);
                        self.pump_fittings(a,side);
                        // A blowdown branch leads to the common waste line.
                        self.pipe(a,[0.,1.06,-6.83],[0.,1.06,-10.12],0.106,PIPE);
                        self.pipe(a,[0.,1.06,-10.12],[0.,0.41,-10.12],0.106,PIPE);
                        self.pipe(a,[0.,3.83,-8.53],[0.,2.41,-8.53],0.085,ENAMEL);
                        self.pipe(a,[0.,2.41,-8.53],[0.,2.41,-7.12],0.085,ENAMEL);
                    }
                    self.pipe(g,[left,0.41,-10.12],[-left,0.41,-10.12],0.155,PIPE);
                    self.pipe(g,[0.,0.41,-10.12],[0.,0.02,-10.12],0.155,PIPE);
                    // Header controls are reached from the dry end of the aisle.
                    self.b(g,[0.,1.56,-10.27],[1.79,1.53,0.46],STEEL);
                    for x in [-0.44,0.44] {
                        self.b(g,[x,1.56,-10.011],[0.84,1.46,0.083],FRAME);
                        self.b(g,[x,1.82,-9.96],[0.53,0.29,0.047],GRATE);
                        for j in -1..=1 {self.pipe(g,[x+j as f32*0.17,1.41,-10.],[x+j as f32*0.17,1.41,-9.91],0.042,if j==0{AMBER}else{RED})}
                        self.pipe(g,[x,2.26,-10.26],[x,3.92,-10.26],0.073,STEEL);
                    }
                    self.strip(g,[0.,3.61,-8.7],1.6,COLD*2.);
                    self.b(g,[0.,0.013,-5.],[0.58,0.045,8.1],GRATE);
                    self.b(g,[0.,3.84,-9.08],[bay-0.7,0.27,2.44],FRAME);
                    self.b(g,[0.,3.69,-9.08],[bay-0.64,0.07,2.49],STEEL);
                    for a in [-1.,1.] {
                        self.b(g,[a*(bay*0.5-0.32),4.56,-9.08],[0.24,1.57,2.46],BLUE);
                        self.b(g,[0.,4.56,-9.08+a*1.14],[bay-0.59,1.57,0.22],BLUE);
                        self.pipe(g,[a*(bay*0.5-0.63),0.,-9.08],[a*(bay*0.5-0.63),3.8,-9.08],0.11,STEEL);
                    }
                    self.pool(g.sub(0.,0.,-9.08,0.),bay-0.8,2.,4.,5.1,COLD*0.72,0.12,0.11);
                    self.pipe(g,[0.64,3.91,-9.08],[0.64,3.91,0.93],0.12,ENAMEL);
                    self.sound(g,[0.,1.,-4.],"pump hum",0.73);
                },
                1=>{
                    self.note(g,[1.33,1.47,0.17],"Quarantine","Isolated water. Keep the equipment in this room.");
                    for side in [-1.,1.]{
                        // Each rack has its own header and drain. No common
                        // return to the galleries across the clean threshold.
                        self.pipe(g,[side*left,2.61,-9.65],[side*left,2.61,-0.69],0.073,BLUE);
                        self.pipe(g,[side*left,2.61,-9.65],[side*left,0.37,-9.65],0.073,BLUE);
                        let x=side*(left+1.35);
                        self.b(g,[x,0.014,-5.21],[0.24,0.034,9.5],GRATE);
                        self.b(g,[side*left,1.51,-9.83],[1.73,2.91,1.15],STEEL);
                        for k in 0..3{
                        let a=g.sub(side*left,0.,-2.15-3.05*k as f32,0.);
                        self.b(a,[0.,0.23,0.],[2.34,0.46,2.34],BLUE);
                        for i in 0..4{
                            self.b(a.sub(0.,0.,0.,i as f32*RIGHT),[0.,0.74,1.096],[2.37,0.75,0.2],BLUE);
                        }
                        self.pool(a,2.,2.,0.46,0.99,vec3(0.23,0.52,0.55),0.14,0.089);
                        self.b(a,[0.,1.15,-0.69],[2.41,0.11,0.96],GRATE);
                        self.pipe(a,[0.,0.68,-1.18],[0.,2.61,-1.18],0.047,PIPE);
                        self.pipe(a,[0.,2.61,-1.18],[0.,2.61,0.],0.042,PIPE);
                        let x=1.16*side;
                        self.pipe(a,[x,0.53,-0.69],[x+side*0.18,0.53,-0.69],0.061,ENAMEL);
                        self.pipe(a,[x+side*0.18,0.53,-0.69],[x+side*0.18,0.11,-0.69],0.061,ENAMEL);
                        self.b(a,[0.,0.85,1.204],[0.48,0.22,0.022],PAPER);
                        self.pipe(a,[0.,2.36,0.],[0.,2.62,0.],0.059,ENAMEL);
                        self.pipe(a,[-0.15,2.43,0.],[0.15,2.43,0.],0.031,RED);
                        self.drip(a.at(0.,2.36,0.),0.46,1.7+r.f(),r.u());
                    }}
                },
                2=>{
                    // A sample bench, and a cold prep counter across the aisle.
                    self.note(g,[1.3,1.42,0.17],"Water laboratory","Salinity and clarity. Rinse each bottle with its sample before filling.");
                    self.wall(g.sub(0.,0.,-5.12,0.),-bay*0.5,bay*0.5,5.8,&[(0.,1.98,2.6)],TILE);
                    for k in 0..2{
                        let a=g.sub(0.,0.,-2.55-k as f32*5.32,0.);
                        self.b(a,[left,0.46,0.],[1.5,0.91,4.12],WALL);
                        self.b(a,[left,0.96,0.],[1.63,0.12,4.32],STEEL);
                        self.b(a,[-left,1.23,-0.77],[1.31,2.46,1.75],if k==0 {FRAME}else{STEEL});
                        self.b(a,[-left-0.69,1.24,-0.18],[0.07,0.72,0.08],BRONZE);
                        self.strip(a,[left,2.3,0.],1.1,WHITE);
                        self.b(a,[left-0.55,2.46,0.],[2.,0.26,2.9],WALL);
                        let bench=a.sub(left,1.02,0.,0.);
                        self.b(bench,[-0.72,0.22,0.],[0.09,0.46,4.19],TILE);
                        for i in 0..4{
                            let z=(i as f32-1.5)*1.02;
                            self.b(bench,[0.76,-0.53,z],[0.06,0.81,0.968],ENAMEL);
                            self.rod(bench,[0.82,-0.23,z-0.22],[0.82,-0.23,z+0.22],0.024,STEEL);
                        }
                        if k==0{
                            self.sample_station(bench);
                            for j in 0..12 {
                                let z=0.38+j as f32*0.144;let h=r.range(1.15,1.35);
                                self.pipe(a,[left,1.,z],[left,h,z],0.069,if j%4==0{BRONZE}else{CERAMIC});
                                self.pipe(a,[left,h,z],[left,h+0.07,z],0.042,BLUE)
                            }
                        }else{
                            self.sink(a.sub(left,1.03,0.,0.));
                            self.portions(bench);
                            self.drip(bench.at(0.,0.73,0.),1.08,2.36,r.u());
                            self.b(a,[left,1.1,1.4],[0.59,0.18,0.64],FRAME);
                            self.b(a,[left,1.23,1.4],[0.46,0.08,0.51],STEEL);
                            self.note(a,[left+0.6,1.25,0.],"Food preparation","Cold storage. Weigh portions here before taking them upstairs.")
                        }
                    }
                },
                _=>{
                    let store=j==4;
                    if !store {
                        self.note(g,[2.68,1.54,0.16],"Returns","Take rinsed crates to the rack. Keep waste under cover.");
                        self.hopper(g.sub(bay*0.5-1.18,0.,-2.62,0.));
                        let skid=g.sub(bay*0.5-1.12,0.,-5.22,0.);
                        for x in [-0.52,0.,0.52]{self.b(skid,[x,0.08,0.],[0.14,0.16,1.62],WOOD)}
                        for i in -3..=3{self.b(skid,[0.,0.18,0.23*i as f32],[1.36,0.065,0.19],WOOD)}
                        for z in [-0.38,0.38]{
                            for x in [-0.31,0.31]{
                                self.pipe(skid,[x,0.21,z],[x,1.12,z],0.283,ENAMEL);
                                for y in [0.29,0.97,1.14]{self.pipe(skid,[x,y,z],[x,y+0.048,z],0.294,STEEL)}
                                self.pipe(skid,[x,1.19,z+0.18],[x,1.22,z+0.18],0.056,RUBBER);
                            }
                        }
                    }else{
                        self.note(g,[1.64,1.49,0.17],"Dry store","Salt  /  Carbon  /  Filter cloth");
                        for sign in [-1.,1.]{
                            for y in [0.2,1.31,2.43]{
                                self.b(g,[sign*(bay*0.5-1.64),y,-5.24],[0.067,0.087,7.43],STRIPE);
                            }
                        }
                    }
                    for side in [-1.,1.]{
                        let x=side*(bay*0.5-1.);
                        if !store && side>0. {continue;}
                        for z in [-1.8,-5.2,-8.6]{
                            for edge in [-1.,1.] {self.pipe(g,[x+edge*0.54,0.,z],[x+edge*0.54,3.62,z],0.051,STEEL)}
                        }
                        for y in [0.21,1.32,2.44] {
                            self.b(g,[x,y,-5.24],[1.26,0.11,7.4],if store{BRONZE}else{STEEL});
                            for k in 0..6 {if r.chance(if store {0.82}else{0.35}){
                                let h=r.range(0.23,0.83);
                                self.b(g,[x,y+0.05+h*0.5,-2.35-k as f32*1.18],[0.92,h,0.98],if r.chance(0.6){WOOD}else{ENAMEL})
                            }}
                        }
                    }
                    if !store {
                        for side in [-1.,1.]{
                            self.b(g,[bay*0.25+side*1.91,0.035,-9.4],[0.12,0.032,2.8],STRIPE);
                            self.pipe(g,[bay*0.25+side*2.05,0.,-10.18],[bay*0.25+side*2.05,1.21,-10.18],0.13,STRIPE)
                        }
                    }
                }
            }
        }
        self.key=w.key;
    }
    fn sample_station(&mut self,f:F){
        // Cuvette rack and a probe on a sliding stand over the mixing plate.
        self.b(f,[0.,0.057,-1.34],[0.81,0.115,0.97],FRAME);
        self.b(f,[0.43,0.086,-1.34],[0.07,0.092,0.46],GUIDE);
        self.pipe(f,[0.,0.11,-1.34],[0.,0.16,-1.34],0.29,STEEL);
        self.pipe(f,[0.,0.16,-1.34],[0.,0.45,-1.34],0.171,CERAMIC);
        self.pipe(f,[-0.34,0.,-1.34],[-0.34,0.91,-1.34],0.022,STEEL);
        self.rod(f,[-0.34,0.68,-1.34],[0.,0.68,-1.34],0.029,FRAME);
        self.rod(f,[0.,0.41,-1.34],[0.,0.78,-1.34],0.029,BLUE);
        self.add(Prim::bezier(f.at(0.,0.78,-1.34),f.at(-0.64,1.06,-1.24),f.at(-0.51,0.09,-1.62),0.012,0.012,1.),RUBBER);
        for y in [0.025,0.156]{self.b(f,[0.,y,-0.27],[0.52,0.048,0.7],BLUE)}
        for i in -1..=1{for j in -2..=2{
            let z=-0.27+j as f32*0.13;let x=i as f32*0.146;
            self.pipe(f,[x,0.,z],[x,0.262,z],0.04,CERAMIC);
            self.pipe(f,[x,0.262,z],[x,0.3,z],0.044,if j<0{RED}else{ENAMEL});
        }}
    }
    fn portions(&mut self,f:F){
        self.b(f,[0.,0.044,-1.22],[0.92,0.08,1.16],TILE);
        self.b(f,[0.21,0.101,-1.23],[0.12,0.037,0.43],STEEL);
        self.b(f,[0.21,0.11,-1.56],[0.078,0.067,0.25],FRAME);
        for i in -2..=2{
            self.add(Prim::ellipsoid(f.at(-0.19,0.132,-1.2+0.1*i as f32),f.q,vec3(0.128,0.057,0.061)),ENAMEL);
        }
        self.b(f,[0.,0.278,1.4],[0.63,0.068,0.61],STEEL);
        self.pipe(f,[0.32,0.1,1.4],[0.36,0.1,1.4],0.099,PAPER);
        self.rod(f,[0.362,0.096,1.4],[0.362,0.161,1.37],0.011,RED);
        for z in [-0.19,0.19]{self.b(f,[0.,0.34,1.4+z],[0.46,0.099,0.052],WALL)}
    }
    fn hopper(&mut self,f:F){
        for z in [-0.56,0.56]{for x in [-0.41,0.41]{
            self.pipe(f,[x-0.06,0.14,z],[x+0.06,0.14,z],0.14,RUBBER)
        }}
        self.b(f,[0.,0.68,0.],[1.05,0.94,1.52],ENAMEL);
        self.b(f,[0.,1.168,0.],[1.14,0.135,1.63],FRAME);
        self.b(f,[0.,0.71,0.77],[0.54,0.31,0.045],PAPER);
        self.pipe(f,[-0.58,1.23,-0.76],[0.58,1.23,-0.76],0.045,STEEL);
    }
    pub(super) fn sink(&mut self,f:F){
        self.b(f,[0.,0.,0.],[1.14,0.09,0.86],STEEL);
        for k in [-1.,1.] {
            self.b(f,[0.,0.12,0.39*k],[1.14,0.23,0.07],STEEL);
            self.b(f,[0.54*k,0.12,0.],[0.07,0.23,0.82],STEEL);
        }
        self.pipe(f,[0.,0.,-0.38],[0.,0.74,-0.38],0.03,BRONZE);
        self.rod(f,[0.,0.74,-0.38],[0.,0.74,0.],0.03,BRONZE);
    }
}
