use super::*;

impl Build<'_> {
    pub(super) fn plate(&mut self, a: Frame, x: f32, y: f32, word: u32, builder: u32) {
        let f = a.on(x, y, 0.013, 0.);
        let label = word + 6*(builder & 1);
        self.out.add(f.block([0.; 3], [0.234, 0.079, 0.006]).mat(26).seed(label).layer(8));
        for k in [-1., 1.] {
            self.bar(f, [0.212*k, 0., -0.018], [0.212*k, 0., 0.012], 0.009, IRON);
        }
        let x = self.r.range(-0.21, 0.19);
        self.out.add(Prim::block(f.at(x, -0.073, 0.), f.q, vec3(0.026, 0.016, 0.01),
            5, self.r.u(), 0.001).carve().layer(9).mat(IRON));
    }

    fn grille(&mut self, a: Frame, width: f32, depth: f32) {
        self.bx(a, [0., 0., depth*0.5], [width, 0.188, depth*0.5], 8);
        for k in [-1., 1.] {
            self.bx(a, [k*width, 0., depth], [0.023, 0.218, 0.038], IRON);
            self.bx(a, [0., k*0.193, depth], [width, 0.025, 0.038], 5);
        }
        for i in -3..=3 {
            let at = a.at(0., i as f32*0.046, depth+0.015);
            self.add(Prim::cuboid(at, a.q*Quat::from_rotation_x(0.66),
                vec3(width, 0.005, 0.032), 0.002), 5);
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

    fn drain(&mut self, a: Frame) {
        self.out.add(a.block([0., -0.058, 0.], [0.24, 0.087, 0.178]).carve().layer(7).mat(8));
        for k in [-1., 1.] {
            self.bx(a, [0., -0.018, k*0.17], [0.26, 0.023, 0.02], IRON);
        }
        for i in -6..=6 {
            self.bx(a, [i as f32*0.038, -0.016, 0.], [0.011, 0.019, 0.17], IRON);
        }
    }

    pub(super) fn services(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, l: f32, h: f32, builder: u32) {
        if w < 0.81 || l < 0.93 || h < 2.08 {return}
        let plant = matches!(s.usage, "Engines"|"Fuel"|"Filter"|"Cooling"|"Workshop"|"Pump room");
        let wet = matches!(s.usage, "Water"|"Reservoir"|"Flood basin"|"Cooling"|"Kitchen"|"Wash");
        let electric = matches!(s.usage, "Command"|"Exchange"|"Receiving"|"Guard");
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
        if clear(x, 0.25) {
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
                        self.bar(a, [px, y-0.027, 0.175], [px, y+0.027, 0.175], r+0.029, IRON);
                        self.bx(a, [px, y, 0.069], [0.037, 0.033, 0.094], IRON);
                    }
                }
                let valve = a.on(-x, 1.14, 0.175, 0.);
                self.bar(valve, [0.; 3], [0., 0., 0.216], 0.026, IRON);
                self.add(Prim::torus(valve.at(0., 0., 0.206),
                    valve.q*Quat::from_rotation_x(FRAC_PI_2), 0.136, 0.012, PI), 5);
                for k in 0..3 {
                    let theta = k as f32*PI*2./3.;
                    self.bar(valve, [0., 0., 0.206],
                        [0.136*theta.cos(), 0.136*theta.sin(), 0.206], 0.009, IRON);
                }
                if wet {
                    self.drain(a.on(-x, 0., 0.68, 0.));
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
                self.grille(a.on(-x, crown, 0., 0.), span, 0.083);
                if !beds { self.plate(a, -x, crown-0.348, 0, builder); }
            }
        }
        if w>1.24 && clear(0., 0.76) {
            if plant {
                self.bx(a, [0., 0.095, 0.91], [0.59, 0.108, 0.43], CONC);
                for k in [-1., 1.] {
                    self.bx(a, [0.432*k, 0.21, 0.91], [0.07, 0.014, 0.362], IRON);
                    for z in [0.61, 1.21] {
                        self.bar(a, [0.432*k, 0.2, z], [0.432*k, 0.273, z], 0.018, IRON);
                    }
                }
                let duct = a.on(-x*0.57, crown, 0., 0.);
                self.bx(duct, [0., (h-crown)*0.5, 0.403], [0.31, (h-crown)*0.5, 0.172], 5);
                self.grille(duct.on(0., 0., 0.239, 0.), 0.31, 0.349);
                self.bx(duct, [0., h-crown-0.386, 0.403], [0.326, 0.023, 0.19], IRON);
            } else if beds || electric || stores {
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
