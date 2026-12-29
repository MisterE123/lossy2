use super::*;

impl Build<'_> {
    pub(super) fn shaft(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, turns: u16, n: u16, well: f32, width: f32) {
        let high = (s.floor[1]-s.floor[0]) as f32;
        let rise = high/(4*turns*n) as f32;
        let g = well/n as f32;
        let a = well*0.5;
        let b = a+width;
        let mid = a+width*0.5;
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
                self.bx(f,[k*car,1.07,j*car],[0.042,1.07,0.042],5);
            }
            self.bx(f,[k*a,head*0.5,0.],[0.047,head*0.5,0.082],5);
            self.bx(f,[k*(a-0.086),head*0.5,0.],[0.062,head*0.5,0.024],IRON);
            for y in [0.05,1.07,2.12] {
                self.bx(f,[k*car,y,0.],[0.038,0.044,car],5);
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
        for k in [-1.,1.] {self.bx(f,[k*car,0.54,0.],[0.019,0.52,car],5)}
        for i in -2..=2 {
            for k in [-1.,1.] {
                self.bar(f,[k*car,1.07,i as f32*car*0.33],[k*car,2.14,i as f32*car*0.33],0.014,IRON);
            }
        }
        for stop in s.floor.iter().chain(&s.landings) {
            let y = (*stop-s.floor[0]) as f32;
            let gate = f.on(0.,y,-a,0.);
            for v in [0.07,2.04] {
                self.bx(gate,[0.,v,0.],[a,0.047,0.042],5);
            }
            for j in 0..4 {
                let x = (j as f32/2.-1.)*a;
                for k in [-1.,1.] {
                    self.bar(gate,[x,1.05+k*0.97,k*0.02],[x+a/2.,1.05-k*0.97,k*0.02],0.017,IRON);
                }
            }
        }
        for i in 0..4*turns {
            let q = f.on(0., i as f32*rise*n as f32, 0., -((i%4) as f32)*FRAC_PI_2);
            let top = rise*n as f32;
            self.bx(q, [mid, -0.105, -mid], [width*0.5, 0.105, width*0.5], CONC);
            // Steel channels and precast treads with open risers.
            let steel = Frame {p: q.at(b-0.049, top*0.5-0.08, 0.),
                q: q.q*Quat::from_rotation_x(-top.atan2(well))};
            self.bx(steel, [0.; 3], [0.044, 0.138, well.hypot(top)*0.5], IRON);
            self.bx(steel, [0.098-width, 0., 0.], [0.044, 0.138, well.hypot(top)*0.5], IRON);
            for j in 0..n {
                let y = (j+1) as f32*rise;
                self.bx(q, [mid, y-0.056, (j as f32+0.5)*g-a], [width*0.499, 0.056, g*0.5+0.016], CONC);
            }
            self.bar(q,[a,0.95,-a],[a,top+0.95,a],0.026,IRON);
            self.bar(q,[a,0.48,-a],[a,top+0.48,a],0.015,5);
            let x = b-0.05;
            for k in 0..=2 {
                let z = well*k as f32*0.5-a;
                let y = top*k as f32*0.5;
                self.bar(q, [x, y-0.06, z], [x, y+0.94, z], 0.021, IRON);
            }
            let railing = i%4!=0 || !s.landings.iter().chain([&s.floor[0]])
                .any(|v|(*v-s.floor[0]-i as f64*top as f64).abs()<0.001);
            for y in [0.49, 0.94]{
                self.bar(q, [x, y, -a], [x, y+top, a], 0.024, IRON);
                if railing {
                    self.bar(q, [x, y, -a], [x, y, -x], 0.024, IRON);
                    self.bar(q, [x, y, -x], [a, y, -x], 0.024, IRON);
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
                self.bx(q, [(w+b)*0.5, -0.14, 0.], [(w-b)*0.5, 0.14, if i%2==0 {w} else {b}], CONC);
                let lo = if i<=1 {-a} else {-b};
                let hi = b;
                for h in [0.5, 0.98]{
                    self.bar(q, [b+0.045, h, lo], [b+0.045, h, hi], 0.024, IRON)
                }
                for k in 0..=3 {
                    let z = lo+(hi-lo)*k as f32/3.;
                    self.bar(q, [b+0.045, 0., z], [b+0.045, 0.98, z], 0.021, IRON)
                }
            }
        }
    }
}
