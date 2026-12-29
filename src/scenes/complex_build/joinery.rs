use super::*;

impl Build<'_> {
    pub(super) fn cot(&mut self, a: Frame, width: f32, length: f32, double: bool, loss: f32, builder: u32) {
        let x = width*0.5;
        let z = length*0.5;
        // Ward beds are high enough to transfer a patient by stretcher.
        // Raised side guards keep feet out of the gaps between slats.
        let ward = width>=0.90 && !double;
        let low = self.r.range(0.32, 0.44) + if ward {0.274}else{0.};
        if ward {
            for side in [-x,x] {
                for end in [-z*0.69,z*0.69] {
                    self.bar(a,[side,low,end],[side,low+0.32,end],0.022,ZINC);
                }
                for y in [low+0.18,low+0.32] {
                    self.bar(a,[side,y,-z*0.69],[side,y,z*0.69],0.021,ZINC);
                }
            }
        }
        let high = low+self.r.range(0.85, 1.03);
        // Keep personal effects independent of the builder's order for
        // the frames. Moving a bed does not change the adjacent beds.
        let mut kit=Rng::new(&[self.key,low.to_bits(),high.to_bits(),87]);
        let post = if builder&2==0 {IRON} else {5};
        for end in [-z,z] {
            let top = if double {high} else {low} + if end>0. {0.49} else {0.34};
            for side in [-x,x] {
                self.bar(a, [side,0.,end], [side,top,end], 0.024, post);
            }
            self.bar(a, [-x,top,end], [x,top,end], 0.024, post);
            self.bar(a, [-x,top-0.175,end], [x,top-0.175,end], 0.012, post);
        }
        if kit.chance(0.79-loss*0.56) {
            let locker=a.on(0.,0.,0.39-z,kit.range(-0.08,0.08));
            let half=x-0.079;
            self.bx(locker,[0.,0.112,0.],[half,0.109,0.267],WOOD);
            self.bx(locker,[0.,0.222,0.],[half+0.006,0.018,0.271],5);
            for k in [-1.,1.] {
                self.bx(locker,[k*(half-0.053),0.122,-0.266],[0.018,0.12,0.007],IRON);
                self.bx(locker,[k*(half-0.053),0.239,0.],[0.018,0.006,0.268],IRON);
            }
            self.bx(locker,[0.,0.191,-0.274],[0.029,0.049,0.012],GRIP);
        }
        for y in [low,high].into_iter().take(if double {2} else {1}) {
            for side in [-x,x] {
                self.bx(a, [side,y,0.], [0.016,0.035,z], post);
            }
            let tick = self.r.chance(0.62-loss*0.52);
            let pitch = length/7.;
            for j in -3..=3 {
                if tick && j%3!=0 {continue}
                if !tick && self.r.chance(loss*0.54) {continue}
                self.bx(a, [0.,y+0.018,pitch*j as f32], [x,0.014,pitch*0.41], WOOD);
            }
            if tick {
                let shift = self.r.range(-0.027,0.027);
                self.add(Prim::cuboid(a.at(shift,y+0.095,0.), a.q, vec3(x-0.012,0.072,z-0.023), 0.048),13);
                if kit.chance(0.9-loss*0.51) {
                    let pillow=a.on(0.,y+0.212,z-0.246,kit.range(-0.12,0.12));
                    self.add(Prim::cuboid(pillow.p,pillow.q,vec3(x*0.76,0.056,0.167),0.052),13);
                }
                if kit.chance(0.73-loss*0.52) {
                    let b=a.on(0.,y+0.268,0.31-z,kit.range(-0.082,0.082));
                    self.bar(b,[0.074-x,0.,0.],[x-0.074,0.,0.],0.106,13);
                    for k in [-1.,1.] {
                        let u=k*x*0.52;
                        self.bar(b,[u-0.017,0.,0.],[u+0.017,0.,0.],0.111,8);
                        self.bx(b,[u,0.109,0.],[0.023,0.008,0.03],GRIP);
                    }
                }
            }
        }
        if double {
            let ladder = x*0.78;
            self.bar(a, [-ladder,low,-z], [-ladder,high,-z], 0.016, post);
            for j in 0..=3 {
                let y = low+(high-low)*j as f32/3.;
                self.bar(a, [-ladder,y,-z], [x,y,-z], 0.014, GRIP);
            }
            self.bar(a, [-x,high+0.23,-z], [-x,high+0.23,z], 0.017, GRIP);
        }
    }

    pub(super) fn refectory(&mut self, a: Frame, length: f32, loss: f32) {
        let x = length*0.5;
        let h = self.r.range(0.733,0.799);
        let seat = self.r.range(0.425,0.471);
        let reach = self.r.range(0.623,0.676);
        // The loose bench slides towards the table to clear the aisle.
        let loose = self.r.range(0.045,0.16)*loss;
        let bench = a.on(-loose*1.56,0.,-reach+loose*0.47,-loose);
        self.deposit(a.on(x-0.21,0.,reach,0.29),0.23,0.33,DUST);
        self.deposit(bench.on(-x+0.21,0.,-0.098,0.),0.123,0.29,TRACE);
        for k in [-1.,1.] {
            let u = k*(x-0.23);
            self.bx(a,[u,h-0.083,0.],[0.046,0.042,0.355],5);
            self.bx(a,[u,seat-0.082,0.19],[0.046,0.043,reach-0.076],5);
            for b in [-1.,1.] {
                let foot = if b<0. {bench.on(0.,0.,reach,0.)} else {a};
                self.bx(foot,[u,0.017,b*reach],[0.091,0.017,0.091],IRON);
                self.bar(foot,[u,0.,b*reach],[u,seat-0.032,b*reach],0.034,5);
                self.bar(a,[u,0.,b*0.37],[u,h-0.072,b*0.185],0.036,5);
            }
            if k<0. || !self.r.chance(loss*0.27) {
                let edge = self.r.range(0.108,0.138);
                let plank = if k<0. {bench} else {a.on(0.,0.,reach,0.)};
                self.bx(plank,[0.,seat-0.022,0.],[x,0.027,edge],WOOD);
            }
        }
        self.bx(a,[0.,seat-0.082,0.],[x-0.21,0.035,0.043],IRON);
        let mut crockery=Rng::new(&[self.key,h.to_bits(),85]);
        let places=(length/0.61).floor().max(1.) as i32;
        for j in -2..=2 {
            if j!=0 && self.r.chance(loss*0.19) {continue}
            self.bx(a,[0.,h-0.022,j as f32*0.146],[x,0.023,0.071],WOOD);
            if j!=1 && j!= -1 {continue}
            for i in 0..places {
                if crockery.chance(0.19+loss*0.78) {continue}
                let u=(2.*i as f32+1.)*x/places as f32-x;
                let q=a.on(u,h+0.002,j as f32*0.15,crockery.range(-0.18,0.18));
                if crockery.chance(0.61) {
                    self.bar(q,[0.,0.,0.],[0.,0.009,0.],0.112,10);
                    self.add(Prim::pipe(q.at(0.,0.006,0.),q.at(0.,0.062,0.),0.113,0.105,0.003),10);
                    self.add(Prim::torus(q.at(0.,0.061,0.),q.q,0.111,0.006,PI),5);
                }
                let cup=q.on(0.182,0.,-0.028,0.);
                self.add(Prim::pipe(cup.p,cup.at(0.,0.102,0.),0.046,0.04,0.002),ZINC);
                self.bar(cup,[0.,0.,0.],[0.,0.007,0.],0.043,ZINC);
                self.add(Prim::torus(cup.at(0.049,0.052,0.),cup.q*Quat::from_rotation_x(FRAC_PI_2),0.032,0.005,PI),ZINC);
            }
        }
    }

    pub(super) fn bench(&mut self, a: Frame, length: f32, loss: f32) {
        let x = length*0.5;
        let h = self.r.range(0.81,0.93);
        for k in [-1.,1.] {
            for z in [-0.256,0.256] {
                self.bx(a,[k*(x-0.122),h*0.5,z],[0.047,h*0.5,0.051],WOOD);
                if z>0. {self.bx(a,[k*(x-0.122),0.057,z],[0.056,0.059,0.058],IRON)}
            }
            self.bx(a,[0.,h-0.156,k*0.277],[x-0.085,0.073,0.024],WOOD);
        }
        self.bx(a,[0.,h-0.039,0.],[x,0.04,0.358],WOOD);
        self.bx(a,[0.,0.21,0.],[x-0.08,0.025,0.264],WOOD);
        self.bx(a,[0.,h+0.08,-0.335],[x,0.087,0.023],WOOD);
        let v = a.on(self.r.range(0.29,0.68)*x,h,0.279,0.);
        self.bx(v,[0.,0.012,0.],[0.098,0.015,0.093],IRON);
        // A vise is secured through its sole. When salvaged, the bolts
        // leave the pattern of the missing feet in the plate.
        let present=self.r.chance(1.-loss*0.6);
        for k in [-1.,1.] {for m in [-1.,1.] {
            let q=v.on(k*0.074,0.,m*0.067,0.);
            if present {
                self.bar(q,[0.,0.024,0.],[0.,0.045,0.],0.014,GRIP)
            }else{
                self.out.add(Prim::pipe(q.at(0.,-0.049,0.),q.at(0.,0.049,0.),0.013,0.,0.002)
                    .carve().mat(8).seed(self.key).layer(9));
            }
        }}
        // The rack is through-bolted to the backboard, clear of wall
        // vents and cross doors. Missing tools leave paired pegs.
        let mut tools=Rng::new(&[self.key,h.to_bits(),86]);
        let rack=a.on(-x*0.46,h,-0.306,0.);
        let width=(x*0.48).min(0.62);
        for k in [-1.,1.] {
            self.bx(rack,[k*(width-0.046),0.36,0.],[0.026,0.36,0.024],5);
            self.bx(rack,[k*(width-0.046),0.126,0.024],[0.053,0.091,0.022],IRON);
        }
        for j in 0..3 {
            self.bx(rack,[0.,0.329+j as f32*0.146,0.031],[width,0.071,0.014],WOOD);
        }
        let n=(width*12.).floor() as i32;
        for i in 0..n {
            let u=width*((2*i+1) as f32/n as f32-1.);
            let y=0.596;
            let q=rack.on(u,y,0.049,0.);
            for k in [-1.,1.] {
                self.bar(q,[k*0.022,0.,-0.012],[k*0.022,0.009,0.072],0.007,GRIP);
            }
            if tools.chance(loss*0.77) {continue}
            let reach=tools.range(0.21,0.36);
            if (i as u32+self.key%3)%3==0 {
                self.bar(q,[0.,-reach,0.031],[0.,0.046,0.031],0.014,WOOD);
                self.bx(q,[0.,0.027,0.031],[0.063,0.023,0.022],IRON);
            }else{
                self.add(Prim::torus(q.at(0.,0.012,0.031),q.q*Quat::from_rotation_x(FRAC_PI_2),0.029,0.009,PI),IRON);
                self.bx(q,[0.,-reach*0.5,0.031],[0.014,reach*0.5-0.013,0.007],GRIP);
                self.add(Prim::torus(q.at(0.,-reach,0.031),q.q*Quat::from_rotation_x(FRAC_PI_2),0.031,0.012,2.48),IRON);
            }
        }
        for j in 0..tools.int(2,6) {
            let q=a.on(tools.range(-0.7,-0.16)*x,h+0.012,tools.range(-0.12,0.21),j as f32*2.4);
            self.bar(q,[0.,0.,0.],[0.,0.,0.067],0.009,IRON);
            self.bar(q,[0.,0.,0.],[0.,0.,0.013],0.015,GRIP);
        }
        if present {
            let gap = self.r.range(0.014,0.094);
            for z in [0.,gap+0.053] {
                self.bx(v,[0.,0.084,z],[0.057,0.071,0.026],5);
                self.bx(v,[0.,0.145,z],[0.088,0.022,0.026],IRON);
            }
            self.bar(v,[0.,0.07,-0.117],[0.,0.07,gap+0.132],0.028,IRON);
            self.bar(v,[-0.043,-0.087,gap+0.126],[0.026,0.158,gap+0.126],0.008,GRIP);
        }
    }

    pub(super) fn shelving(&mut self, a: Frame, length: f32, depth: f32, loss: f32, locker: bool) {
        let h = self.r.range(1.69,2.01);
        let z = depth*0.5;
        let n = (length/1.59).ceil() as i32;
        let span = length/n as f32;
        // Continuous shelf boards bear on the uprights of both bays.
        let mut planks = [true;4];
        for j in 1..3 {planks[j] = !locker && !self.r.chance(loss*0.37)}
        for (j,present) in planks.iter().enumerate() {
            if !*present {continue}
            let mut shelf = a.on(0.,0.16+(h-0.16)*j as f32/3.,0.,0.);
            if j==1 && self.r.chance(loss*0.83) {
                let drop = (h-0.16)/3.-0.057;
                shelf.p.y-=drop*0.5;
                shelf.q *= Quat::from_rotation_z(-drop.atan2(length));
            }
            self.bx(shelf,[0.;3],[length*0.5,0.021,z],WOOD);
        }
        for i in 0..=n {
            let x = i as f32*span-length*0.5;
            for j in [-z,z] {self.bx(a,[x,h*0.5,j],[0.022,h*0.5,0.023],5)}
            if i==0 {continue}
            let b = a.on(x-span*0.5,0.,0.,0.);
            self.bar(b,[-span*0.5,0.15,-z],[span*0.5,h,-z],0.011,IRON);
            if locker {self.bar(b,[-span*0.5,h-0.22,0.],[span*0.5,h-0.22,0.],0.014,IRON)}
            for j in 0..=3 {
                if !planks[j] {continue}
                let y = 0.16+(h-0.16)*j as f32/3.;
                if locker || j==1 || j==3 || self.r.chance(0.49+0.48*loss) {continue}
                let w = span*self.r.range(0.17,0.32);
                let t = self.r.range(0.072,0.15);
                let c = b.on(self.r.range(-0.13,0.13)*span,y+0.02+t,0.,self.r.range(-0.1,0.1));
                self.bx(c,[0.;3],[w,t,z*0.86],WOOD);
                for k in [-0.82,0.82] {self.bx(c,[k*w,0.,0.],[0.027,t+0.004,z*0.91],WOOD)}
                self.bx(c,[0.,0.02,z*0.863],[0.065,0.013,0.004],8);
            }
        }
    }

    pub(super) fn board(&mut self, a: Frame, width: f32, desk: bool, loss: f32) {
        if desk {
            self.bx(a,[0.,0.794,0.39],[width,0.039,0.375],WOOD);
            for k in [-1.,1.] {
                self.bx(a,[k*(width-0.1),0.383,0.4],[0.037,0.383,0.308],WOOD);
            }
        }
        if !desk {
            self.bx(a,[0.,0.041,0.11],[width-0.026,0.042,0.095],IRON);
        }
        let n = (width/0.31).ceil() as i32;
        let x = width/n as f32;
        // One folded carcass. Door returns are shallow pressed seams.
        let base = if desk {1.12} else {0.08};
        self.add(a.block([0.,1.+base*0.5,0.113],[width,1.-base*0.5,0.117])
            .tag(n as f32,0.),SHEET);
        for j in 0..n {
            let f = a.on((2*j+1) as f32*x-width,0.,0.113,0.);
            if j>0 && self.r.chance(loss*0.73) {
                self.bx(f,[0.,1.62,0.119],[x*0.66,0.14,0.006],8);
                continue
            }
            self.bx(f,[0.,1.63,0.138],[x*0.56,0.105,0.025],21);
            for k in [-0.53,0.53] {
                self.bar(f,[k*x,1.29,0.1],[k*x,1.29,0.183],0.044,8);
                self.bx(f,[k*x,1.317,0.19],[0.012,0.049,0.014],IRON);
            }
        }
    }
}
