use super::*;

impl Build<'_> {
    pub(super) fn shaft(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, turns: u16, n: u16, well: f32, width: f32) {
        let high = (s.floor[1]-s.floor[0]) as f32;
        // The service decks are true multiples of a complete turn. Only
        // the head flight system takes up the difference to local grade.
        let split=s.landings.last().map_or(0.,|v|(*v-s.floor[0]) as f32);
        let regular=(split/5.).round() as u16*4;
        let station=|i:u16|if i<regular {1.25*i as f32}
            else {split+(high-split)*(i-regular) as f32/(4*turns-regular).max(1) as f32};
        let g = well/n as f32;
        let a = well*0.5;
        let b = a+width;
        let mid = a+width*0.5;
        // The protected riser and tap-offs share the same corner on
        // every storey. The narrow return carries the telephone pairs.
        let rack=f.on(w-0.43,0.,w-0.46,PI);
        for (x,r,m) in [(-0.18,0.092,5),(0.04,0.056,IRON),(0.17,0.032,8)] {
            self.bar(rack,[x,0.,0.],[x,high+3.61,0.],r,m);
            for i in 0..=turns {
                let y=high*i as f32/turns as f32+0.52;
                self.bar(rack,[x,y,0.],[x,y+0.063,0.],r+0.032,CAST);
            }
        }
        for &stop in s.floor.iter().chain(&s.landings) {
            let y=(stop-s.floor[0]) as f32;
            self.bx(rack,[0.,y+1.39,0.097],[0.224,0.271,0.105],5);
            self.bar(rack,[0.,y+1.39,0.19],[0.,y+1.39,0.28],0.041,CAST);
            self.add(Prim::torus(rack.at(0.,y+1.39,0.283),rack.q*Quat::from_rotation_x(FRAC_PI_2),0.146,0.017,PI),GRIP);
            self.bar(rack,[-0.149,y+1.39,0.284],[0.149,y+1.39,0.284],0.013,5);
        }
        // A riveted tower, with room behind the guides for the counterweight.
        let head = high+3.02;
        let car = a-0.184;
        // A wall chase carries the return ropes past the outer landing.
        let chase = w-b>1.16 && p.openings.iter().filter(|o|o.pair.contains(&s.key)).all(|o|{
            (world(origin(p)+o.at,0.)-f.at(-w,-f.p.y,0.)).length()>o.width as f32*0.5+0.83
        });
        if chase {
            let x = 0.209-w;
            for z in [-0.476,0.476] {
                self.bx(f,[x,head*0.5,z],[0.056,head*0.5,0.037],5);
                for i in 0..=turns {
                    let y = (i as f32+0.18)*high/turns as f32;
                    self.bx(f,[x-0.109,y,z],[0.134,0.052,0.079],IRON);
                }
            }
            // Tension sheave at the foot of the return line.
            let wheel = f.on(x,0.53,0.,FRAC_PI_2);
            self.add(Prim::torus(wheel.p,wheel.q*Quat::from_rotation_x(FRAC_PI_2),0.347,0.039,PI),5);
            self.bar(wheel,[0.,0.,-0.23],[0.,0.,0.089],0.063,IRON);
            for i in 0..3 {
                let (u,v) = (i as f32*PI/3.).sin_cos();
                self.bar(wheel,[-u*0.35,-v*0.35,0.],[u*0.35,v*0.35,0.],0.023,5);
            }
            for k in [-1.,1.] {
                self.bar(f,[x,0.53,k*0.347],[x,head+0.28,k*0.347],0.021,8);
            }
            self.bx(f,[x,head-1.51,0.],[0.087,0.67,0.442],IRON);
            for y in [1.32,2.18] {
                self.bx(f,[x+0.082,y,0.],[0.019,0.041,0.536],5);
            }
        }
        for k in [-1.,1.] {
            for j in [-1.,1.] {
                self.bx(f,[k*a,head*0.5,j*a],[0.058,head*0.5,0.058],5);
            }
            // Solid guide shoes and folded sheet sides with a lookout slot.
            self.bx(f,[k*(a-0.044),head*0.5,0.],[0.094,head*0.5,0.062],IRON);
            self.bx(f,[k*car,0.695,0.],[0.037,0.67,car],SHEET);
            self.bx(f,[k*car,2.,0.],[0.037,0.148,car],SHEET);
            for j in [-1.,1.] {
                self.bx(f,[k*car,1.61,j*(car-0.148)],[0.037,0.252,0.148],5);
            }
            self.bx(f,[0.,head,k*0.57],[a,0.112,0.064],IRON);
            self.bx(f,[k*0.26,head,0.],[0.048,0.083,a],IRON);
            self.bar(f,[0.,2.18,k*0.104],[0.,head+0.48,k*0.104],0.023,8);
            self.bar(f,[0.,head+0.48,k*0.104],[0.,head+0.48,k*0.79],0.023,8);
            self.bar(f,[0.,head+0.48,k*0.79],[0.,head-2.4,k*0.79],0.023,8);
            let wheel = f.on(0.,head+0.135,k*0.447,FRAC_PI_2);
            self.add(Prim::torus(wheel.p,wheel.q*Quat::from_rotation_x(FRAC_PI_2),0.343,0.036,PI),5);
            self.bar(wheel,[0.,0.,-0.34],[0.,0.,0.34],0.059,IRON);
            for i in 0..3 {
                let (u,v) = (i as f32*PI/3.).sin_cos();
                self.bar(wheel,[-u*0.34,-v*0.34,0.],[u*0.34,v*0.34,0.],0.024,5);
            }
            self.bx(f,[0.,head-2.12,k*0.79],[0.36,0.48,0.109],5);
        }
        for y in [0.025,2.16] {self.bx(f,[0.,y,0.],[car,0.047,car],5)}
        // Sheet kick panels keep loose cargo out of the shaft.
        self.bx(f,[0.,1.09,car],[car,1.05,0.029],WOOD);
        for stop in s.floor.iter().chain(&s.landings) {
            let y = (*stop-s.floor[0]) as f32;
            let gate = f.on(0.,y,-a,0.);
            for v in [0.07,2.04] {
                self.bx(gate,[0.,v,0.],[a,0.047,0.042],5);
            }
            for j in 0..3 {
                let x = (j as f32*2./3.-1.)*a;
                for k in [-1.,1.] {
                    self.bar(gate,[x,1.05+k*0.97,k*0.02],[x+2.*a/3.,1.05-k*0.97,k*0.02],0.017,IRON);
                }
            }
        }
        for i in 0..4*turns {
            let base=station(i);
            let q = f.on(0.,base,0., -((i%4) as f32)*FRAC_PI_2);
            let top=station(i+1)-base;
            let rise=top/n as f32;
            self.bx(q, [mid, -0.105, -mid], [width*0.5, 0.105, width*0.5], CONC);
            // Closed concrete flight. One raked waist carries all the treads.
            // Its upper face meets the noses without crossing the walking line.
            let length = well.hypot(top);
            let waist = Frame {p: q.at(mid,top*0.5-0.095*length/well,0.),
                q: q.q*Quat::from_rotation_x(-top.atan2(well))};
            self.bx(waist,[0.;3],[width*0.5,0.095,length*0.5],CONC);
            for j in 0..n {
                let y = (j+1) as f32*rise;
                self.bx(q,[mid,y-rise*0.5,(j as f32+0.5)*g-a],
                    [width*0.499,rise*0.5,g*0.5],CONC);
            }
            for height in [0.16,0.52,0.95] {
                self.bar(q,[a,height,-a],[a,top+height,a],0.026,GRIP);
            }
            self.bar(q,[a,top*0.5,0.],[a,top*0.5+0.95,0.],0.021,IRON);

            let x = b-0.05;
            for k in [0.,1.] {
                let z = well*k-a;
                let y = top*k;
                self.bar(q, [x, y-0.06, z], [x, y+0.94, z], 0.021, IRON);
            }
            let railing = i%4!=0 || !s.landings.iter().chain([&s.floor[0]])
                .any(|v|(*v-s.floor[0]-base as f64).abs()<0.001);
            for y in [0.49, 0.94]{
                self.bar(q, [x, y, -a], [x, y+top, a], 0.024, GRIP);
                if railing {
                    self.bar(q, [x, y, -a], [x, y, -x], 0.024, GRIP);
                    self.bar(q, [x, y, -x], [a, y, -x], 0.024, GRIP);
                }
            }
            if railing {self.bar(q, [x, -0.05, -x], [x, 0.94, -x], 0.022, IRON)}
        }
        self.bx(f, [mid, high-0.105, -mid], [width*0.5, 0.105, width*0.5], CONC);
        // A square annulus at each stop, open to the corner landing.
        for level in s.landings.iter().chain([&s.floor[1]]) {
            let y = (*level-s.floor[0]) as f32;
            // Brackets tie the landing to the wall at each corner.
            for k in [-1., 1.]{
                for j in [-1., 1.]{
                    self.bar(f, [k*w, y-0.92, j*(w-0.64)], [k*(w-0.98), y-0.125, j*(w-0.64)], 0.055, IRON);
                }
            }
            for i in 0..4 {
                let q = f.on(0., y, 0., i as f32*FRAC_PI_2);
                let edge=if i%2==0 {w} else {b};
                // Bridge the service trench on open bearing bars at
                // intermediate levels. Seen through the grilles the same
                // risers and track aprons continue down to the haulage.
                if w-b>2.9 && y<high-0.15 {
                    let span=1.53;
                    let inner=b+0.59;
                    let outer=w-0.84;
                    for k in [-1.,1.] {
                        self.bx(q,[(w+b)*0.5,-0.14,k*(edge+span)*0.5],
                            [(w-b)*0.5,0.14,(edge-span)*0.5],CONC);
                        self.bx(q,[(w+b)*0.5,-0.17,k*(span-0.036)],
                            [(w-b)*0.5,0.127,0.046],5);
                    }
                    for (x0,x1) in [(b,inner),(outer,w)] {
                        self.bx(q,[(x0+x1)*0.5,-0.14,0.],[(x1-x0)*0.5,0.14,span],CONC);
                    }
                    for j in -9..=9 {
                        self.bx(q,[(inner+outer)*0.5,-0.045,j as f32*0.161],
                            [(outer-inner)*0.5+0.034,0.048,0.019],IRON);
                    }
                    for x in [inner,(inner+outer)*0.5,outer] {
                        self.bx(q,[x,-0.098,0.],[0.031,0.052,span],5);
                    }
                } else {
                    self.bx(q,[(w+b)*0.5,-0.14,0.],[(w-b)*0.5,0.14,edge],CONC);
                }
                let lo = if i<=1 {-a} else {-b};
                let hi = b;
                // Solid apron at the stops catches tools dropped on the walk.
                self.bx(q,[b+0.045,0.103,(lo+hi)*0.5],[0.035,0.109,(hi-lo)*0.5],5);
                for h in [0.53,0.95] {self.bar(q,[b+0.045,h,lo],[b+0.045,h,hi],0.026,GRIP)}
                for j in 0..=4 {
                    let z=lo+(hi-lo)*j as f32*0.25;
                    self.bar(q,[b+0.045,0.16,z],[b+0.045,0.95,z],0.026,IRON);
                }
            }
        }
    }
}
