use super::*;

impl Build<'_> {
    pub(super) fn plate(&mut self, a: Frame, x: f32, y: f32, word: u32, _builder: u32) {
        let f = a.on(x, y, 0.013, 0.);
        let label = word % 6;
        self.out.add(f.block([0.; 3], [0.234, 0.079, 0.006]).mat(26).seed(label).layer(8));
        for k in [-1., 1.] {
            self.bar(f, [0.212*k, 0., -0.018], [0.212*k, 0., 0.012], 0.009, IRON);
        }
        let x = self.r.range(-0.21, 0.19);
        self.out.add(Prim::block(f.at(x, -0.073, 0.), f.q, vec3(0.026, 0.016, 0.01),
            5, self.r.u(), 0.001).carve().layer(9).mat(IRON));
    }

    // A branch runs through the lintel to a tee in the passage main.
    // Both parts are measured from the surveyed passage axis.
    pub(super) fn branch(&mut self, p: &Parcel, s: &Space, f: Frame, h: f32, l: f32) {
        if !matches!(s.usage,"Passage"|"Branch"|"Block"|"Heading"|"Approach"|"Gallery"|"Cross passage"|"Bypass"|"Service"|"Mine"|"Drift"|"Freight"|"Chord"|"Water main"|"Assembly hall"|"Turbine hall"|"Quarry hall"|"Settling hall"|"Haul road") || h<2.47 {return}
        use crate::scenes::complex_map::{WATER,AIR,ORDERS,POWER,HEAT};
        // Keep mains out of the crane envelope. The two wall racks
        // carry supply and return, with short tap-offs on the door side.
        if matches!(s.usage,"Assembly hall"|"Turbine hall"|"Quarry hall"|"Settling hall") {
            let w=s.plan.half.y as f32-0.49;
            let level=(h*0.36).clamp(3.38,4.2);
            let n=(l/2.4).ceil() as i32;
            for k in [-1.,1.]{
                let x=k*w;
                for i in 0..=2 {
                    let y=level+0.32*i as f32;
                    let r=if i==2 {0.044}else if s.traffic.has(HEAT|WATER) {0.129}else{0.086};
                    self.bar(f,[x,y,-l],[x,y,l],r,if i==2 {8}else if i==1 {ZINC}else{5});
                    for j in 0..n {
                        let z=l*((2*j+1) as f32/n as f32-1.);
                        self.bar(f,[x,y,z-0.044],[x,y,z+0.044],r+0.028,IRON);
                        self.bar(f,[x,y,z],[x+k*0.58,y,z],0.031,IRON);
                    }
                }
                for o in p.arrivals(s) {
                    if o.door==Door::Bricked {continue}
                    let q=f.q.conjugate()*(world(origin(p)+o.at,o.sill)-f.p);
                    if q.x*k<w-0.29 {continue}
                    let r=if o.traffic.has(WATER){0.071}else{0.037};
                    let y=if o.traffic.has(POWER) && !o.traffic.has(WATER){level+0.64}else{level};
                    let tap=o.height as f32+0.23;
                    self.bar(f,[x,y,q.z],[x,tap,q.z],r,5);
                    self.bar(f,[x,tap,q.z],[q.x+k*0.44,tap,q.z],r,5);
                    self.bx(f,[x,tap,q.z],[r+0.051,r+0.051,r+0.051],CAST);
                }
            }
            return
        }
        let y = (h-0.194).min(2.82);
        let l=l+if matches!(s.usage,"Freight"|"Mine"){0.}else{0.13};
        let radius=if s.traffic.has(WATER){0.067}else if s.traffic.has(AIR){0.083}else{0.032};
        self.bar(f,[0.,y,-l],[0.,y,l],radius,if radius>0.07 {ZINC}else{5});
        if s.traffic.has(ORDERS|POWER) || s.gauge.is_some(){
            for x in [0.108,0.165,0.222] {self.bar(f,[x,y,-l],[x,y,l],0.021,8)}
        }
        for i in 0..(l*0.8).ceil() as i32 {
            let z = (i as f32+0.5)*2.*l/(l*0.8).ceil()-l;
            self.bar(f,[0.,y,z],[0.,h+0.09,z],0.015,IRON);
            self.bx(f,[0.096,y-0.031,z],[0.17,0.013,0.027],IRON);
            self.bar(f,[0.,y,z-0.026],[0.,y,z+0.026],radius+0.016,IRON);
        }
        for door in p.openings.iter().filter(|o|o.pair.contains(&s.key)) {
            let Some(room) = p.spaces.iter().find(|r|door.pair.contains(&r.key) && r.shape==Shape::Room) else {continue};
            if door.door==Door::Bricked {continue}
            let a = frame(p,room);
            let d = f.q.conjugate()*(world(origin(p)+door.at,door.sill)-f.p);
            if d.x.abs()<0.34 {continue}
            let exit = f.at(0.,y,d.z);
            let local = a.q.conjugate()*(exit-a.p);
            let z = 0.32-room.plan.half.x as f32;
            let top = room.height as f32-0.34;
            let turn = a.at(local.x,local.y,z);
            let load=door.faces[0].traffic;
            let (r,metal)=if load.has(WATER){(0.045,5)}else if load.has(AIR){(0.069,ZINC)}else{(0.022,8)};
            self.add(Prim::pipe(exit,turn,r,0.,0.002),metal);
            self.bar(a,[local.x,local.y,z],[local.x,top,z],r,metal);
            // Carry the branch to the room feed even for an off-centre door.
            self.bx(a,[local.x,top,z],[0.108,0.083,0.115],5);
            self.bar(a,[local.x,top,z],[0.,top,z],r,metal);
            if room.usage=="Refuge" {
                let back=room.plan.half.x as f32-0.17;
                self.bar(a,[0.,top,z],[0.,top,back],0.025,8);
                self.bar(a,[0.,top,back],[-0.43,top,back],0.025,8);
                self.bar(a,[-0.43,top,back],[-0.43,1.49,back],0.022,8);
                self.bx(a,[-0.43,1.47,back],[0.093,0.097,0.068],CAST);
            }
            self.bar(a,[local.x,local.y,z-0.29],[local.x,local.y,z-0.21],r+0.045,CAST);
            if load.has(POWER|ORDERS) {
                self.add(Prim::rod(exit+f.q*vec3(0.15,0.,0.),turn+a.q*vec3(0.13,0.,0.),0.019,0.019),8);
                self.bx(a,[local.x+0.14,local.y,z],[0.091,0.09,0.078],5);
            }
        }
    }

    fn grille(&mut self, a: Frame, width: f32, depth: f32) {
        self.bx(a, [0., 0., depth*0.5], [width, 0.188, depth*0.5], 8);
        for k in [-1., 1.] {
            self.bx(a, [k*width, 0., depth], [0.023, 0.218, 0.038], IRON);
            self.bx(a, [0., k*0.193, depth], [width, 0.025, 0.038], 5);
        }
        for i in -2..=2 {
            let at = a.at(0., i as f32*0.068, depth+0.015);
            self.add(Prim::cuboid(at, a.q*Quat::from_rotation_x(0.66),
                vec3(width, 0.008, 0.042), 0.002), 5);
        }
    }

    fn conduit(&mut self, a: Frame, x: f32, y: f32, top: f32, count: i32) {
        self.bx(a, [x, y, 0.059], [0.134, 0.173, 0.072], 5);
        self.bx(a, [x, y, 0.135], [0.148, 0.183, 0.012], IRON);
        self.bar(a, [x, y, 0.14], [x, y, 0.174], 0.049, 8);
        self.bx(a, [x, y+0.023, 0.191], [0.013, 0.052, 0.022], 8);
        for i in 0..count {
            let px = x+0.049*(i as f32-0.5*(count-1) as f32);
            self.bar(a, [px, y+0.17, 0.041], [px, top, 0.041], 0.016, 5);
        }
        let n = ((top-y)/0.85).ceil() as i32;
        for j in 0..n {
            let py = y+(top-y)*(j as f32+0.5)/n as f32;
            self.bx(a, [x, py, 0.032], [0.031*count as f32, 0.012, 0.036], IRON);
        }
    }

    pub(super) fn drain(&mut self, a: Frame) {
        self.out.add(a.block([0., -0.058, 0.], [0.24, 0.087, 0.178]).carve().layer(7).mat(8));
        for k in [-1., 1.] {
            self.bx(a, [0., -0.018, k*0.17], [0.26, 0.023, 0.02], IRON);
        }
        for i in -4..=4 {
            self.bx(a, [i as f32*0.055, -0.016, 0.], [0.017, 0.019, 0.17], IRON);
        }
    }

    pub(super) fn services(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, l: f32, h: f32, builder: u32) {
        if w < 0.81 || l < 0.93 || h < 2.08 {return}
        let plant = matches!(s.usage, "Engines"|"Fuel"|"Filter"|"Cooling"|"Workshop"|"Pumps"|"Pump recess"|"Fan room");
        let wet = matches!(s.usage, "Water"|"Reservoir"|"Flood basin"|"Cooling"|"Kitchen"|"Wash"|"Pumps"|"Pump recess"|"Water gallery");
        let electric = matches!(s.usage, "Command"|"Exchange"|"Receiving"|"Guard"|"Radio"|"Relay"|"Printer"|"Lamp room"|"Battery"|"Telephone"|"Cable");
        let stores = matches!(s.usage, "Stores"|"Racks"|"Powder store"|"Fuse store"|"Magazine");
        let beds = matches!(s.usage, "Bunks"|"Ward"|"Infirmary"|"Rest"|"Refuge"|"Shelter");
        let a = f.on(0., 0., l, PI);
        // Do not bridge a cross passage or put work in front of a landing.
        let clear = |x: f32, span: f32| p.openings.iter().filter(|o|o.pair.contains(&s.key)).all(|o| {
            let d = a.at(x, 0., 0.) - world(origin(p)+o.at, o.sill);
            d.length() > o.width as f32*0.5+span+0.58
        });
        let hand = if self.key & 256 == 0 {1.} else {-1.};
        let x = hand*(w*0.58).min(1.28);
        let crown = (h-0.51).min(2.55);
        let feed = if electric {0.} else if s.usage=="Reservoir" {-hand*(w-0.67)} else {x};
        let top = h-0.34;
        if plant || electric || wet || beds || s.usage=="Mess" {
            let r = if wet {0.046} else {0.021};
            let near = 2.*l-0.19;
            self.bar(a, [feed,top,0.045], [feed,top,near], r, 5);
            if feed!=0. {self.bar(a,[feed,top,near],[0.,top,near],r,5)}
            self.bar(a,[0.,top,near],[0.,h,near],r,5);
            for j in 0..=(l as i32) {
                let v = (j as f32+0.5)*2.*l/(1.+l.floor());
                self.bx(a,[feed,top+0.15,v],[0.018,0.211,0.018],IRON);
                self.bx(a,[feed,top,v],[r+0.014,r+0.01,0.021],IRON);
            }
            self.bar(a, [feed,top,0.045], [feed,if electric {1.91} else {h},0.045],r,5);
        }
        if electric || matches!(s.usage,"Mess"|"Engines") || matches!(s.usage,"Reservoir"|"Water"|"Flood basin") {return}
        if !beds && clear(x, 0.25) {
            self.conduit(a, x, 1.28, h+0.02, if electric {5} else if plant {3} else {1});
            if electric || plant || stores {
                self.plate(a, x-hand*0.48, 1.54, if stores {3} else {1}, builder);
            }
        }
        if clear(-x, 0.41) {
            if plant || wet {
                // Pair of flanged risers with wall shoes.
                for i in 0..2 {
                    let px = -x+hand*i as f32*0.245;
                    let r = if i==0 {0.082} else {0.052};
                    self.bar(a, [px, 0., 0.175], [px, h, 0.175], r, 5);
                    for y in [0.31, crown] {
                        self.add(Prim::pipe(a.at(px,y-0.027,0.175),a.at(px,y+0.027,0.175),r+0.029,0.,0.003),IRON);
                        self.bx(a, [px, y, 0.069], [0.037, 0.033, 0.094], IRON);
                    }
                }
                self.deposit(a.on(-x,0.,0.36,0.),0.34,0.36,LIME);
                let valve = a.on(-x, 1.14, 0.175, 0.);
                self.bar(valve, [0.; 3], [0., 0., 0.216], 0.026, IRON);
                self.add(Prim::torus(valve.at(0., 0., 0.206),
                    valve.q*Quat::from_rotation_x(FRAC_PI_2), 0.136, 0.012, PI), GRIP);
                for k in 0..3 {
                    let theta = k as f32*PI*2./3.;
                    self.bar(valve, [0., 0., 0.206],
                        [0.136*theta.cos(), 0.136*theta.sin(), 0.206], 0.009, IRON);
                }
                if wet {
                    self.drain(a.on(-x, 0., 0.68, 0.));
                    if p.work.is_some_and(|v|v.state.water>0.17) {
                        self.seep(a.at(-x,1.35,0.67),a.p.y);
                    }
                    self.plate(a, -x+hand*0.64, 1.12, 2, builder);
                }
            } else if stores {
                self.bx(a, [-x, 1.19, 0.038], [0.36, 0.435, 0.044], IRON);
                self.bx(a, [-x, 1.19, 0.082], [0.319, 0.398, 0.03], 5);
                for y in [0.93, 1.45] {
                    self.bar(a, [-x+0.31, y-0.072, 0.109], [-x+0.31, y+0.072, 0.109], 0.024, IRON);
                }
                self.bar(a, [-x-0.232, 1.19, 0.11], [-x-0.232, 1.19, 0.19], 0.027, IRON);
            } else {
                let span = if beds {0.285} else {0.225};
                self.air(p,a.at(-x,crown,0.21));
                self.grille(a.on(-x, crown, 0., 0.), span, 0.083);
                if !beds { self.plate(a, -x, crown-0.348, 0, builder); }
            }
        }
        if w>1.24 && clear(0., 0.76) {
            if plant {
                let duct = a.on(-x*0.57, crown, 0., 0.);
                self.bx(duct, [0., (h-crown)*0.5, 0.403], [0.31, (h-crown)*0.5, 0.172], 5);
                self.air(p,duct.at(0.,0.,0.72));
                self.grille(duct.on(0., 0., 0.239, 0.), 0.31, 0.349);
                self.bx(duct, [0., h-crown-0.386, 0.403], [0.326, 0.023, 0.19], IRON);
            } else if stores {
                // Discoloured rectangle and paired cleats left by removed work.
                let y = if electric {1.29} else {0.88};
                let half = if electric {0.46} else {0.235};
                self.out.add(a.block([0., y, 0.], [0.58, half, 0.013])
                    .paint().layer(6).mat(30).seed(self.key));
                for side in [-1., 1.] {
                    self.bx(a, [side*0.493, y-half, 0.046], [0.028, 0.018, 0.064], IRON);
                    self.bar(a, [side*0.493, y+half-0.062, 0.], [side*0.493, y+half-0.062, 0.036], 0.014, IRON);
                }
            }
        }
    }
}
