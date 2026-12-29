use super::*;

impl Build<'_> {
    pub(super) fn shaft(&mut self, s: &Space, f: Frame, w: f32, turns: u16, n: u16, well: f32, width: f32) {
        let high = (s.floor[1]-s.floor[0]) as f32;
        let rise = high/(4*turns*n) as f32;
        let g = well/n as f32;
        let a = well*0.5;
        let b = a+width;
        let mid = a+width*0.5;
        // The hoist is closed. Guides stand proud of its two long faces.
        self.bx(f, [0., high*0.5+2., 0.], [a, high*0.5+2., a], 5);
        for side in [-1., 1.]{
            self.bx(f, [side*a, high*0.5, 0.], [0.048, high*0.5, 0.069], IRON);
            self.bx(f, [side*(a+0.058), high*0.5, 0.], [0.017, high*0.5, 0.097], IRON);
        }
        // Shoe plates tie both guides to the casing at each turn.
        for level in 0..=turns {
            let y = level as f32*high/turns as f32;
            for k in [-1., 1.] {
                self.bx(f, [k*a, y+0.38, 0.], [0.051, 0.105, 0.23], IRON);
                self.bx(f, [0., y+0.12, k*a], [a, 0.042, 0.042], IRON);
            }
        }
        for i in 0..4*turns {
            let q = f.on(0., i as f32*rise*n as f32, 0., -((i%4) as f32)*FRAC_PI_2);
            let top = rise*n as f32;
            self.bx(q, [mid, -0.105, -mid], [width*0.5, 0.105, width*0.5], CONC);
            self.add(Prim::stairs(q.at(mid, 0., -a), q.q, width*0.5, n as u32, g, rise), CONC);
            // Rolled outer stringer and angle at the nose of each tread.
            let steel = Frame {p: q.at(b-0.049, top*0.5-0.08, 0.),
                q: q.q*Quat::from_rotation_x(-top.atan2(well))};
            self.bx(steel, [0.; 3], [0.044, 0.138, well.hypot(top)*0.5], IRON);
            for j in 0..n {
                let y = (j+1) as f32*rise;
                self.bx(q, [mid, y-0.009, j as f32*g-a+0.015], [width*0.48, 0.013, 0.023], IRON);
            }
            let x = b-0.05;
            for k in 0..=2 {
                let z = well*k as f32*0.5-a;
                let y = top*k as f32*0.5;
                self.bar(q, [x, y-0.06, z], [x, y+0.94, z], 0.021, IRON);
            }
            for y in [0.49, 0.94]{
                self.bar(q, [x, y, -a], [x, y+top, a], 0.024, IRON);
                if i%4!=0 || !s.landings.iter().chain([&s.floor[0]]).any(|v|(*v-s.floor[0]-i as f64*top as f64).abs()<0.001) {
                    self.bar(q, [x, y, -a], [x, y, -x], 0.024, IRON);
                    self.bar(q, [x, y, -x], [a, y, -x], 0.024, IRON);
                }
            }
            self.bar(q, [x, -0.05, -x], [x, 0.94, -x], 0.022, IRON);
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
