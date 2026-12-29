use super::*;

impl Build<'_> {
    pub(super) fn track(&mut self, f: Frame, g: f32, l: f32) {
        if g > 0.8 {
            self.bx(f, [0., -0.042, 0.], [g*0.5+0.47, 0.046, l], 27);
            for _ in 0..(l*6.) as i32 {
                let x = self.r.range(0.65, 1.04) * if self.r.chance(0.5) {-1.} else {1.};
                let z = self.r.range(-l, l);
                let r = self.r.range(0.014, 0.052);
                self.fragment(f, x, 0., z, r, 23);
            }
        }
        let n = (2.*l/0.73).round() as i32;
        for i in 0..n {
            let z = l*((2*i+1) as f32/n as f32-1.);
            let q = f.on(0., 0., z, self.r.range(-0.016, 0.016));
            let half = g*0.5+self.r.range(0.185, 0.24);
            self.bx(q, [0., -0.023, 0.], [half, 0.047, 0.089], WOOD);
            for k in [-1.,1.] {
                let x=k*(g*0.5+0.024);
                self.bx(f,[x,0.022,z],[0.102,0.009,0.078],5);
                self.bar(f,[x+k*0.079,0.021,z],[x+k*0.079,0.061,z],0.016,IRON);
            }
        }
        for side in [-1., 1.]{
            let x = side*(g*0.5+0.024);
            // Fishplates on standard rail lengths.
            let mut z = 6.-l;
            while z<l-0.25 {
                self.bx(f, [x+side*0.015, 0.064, z], [0.009, 0.024, 0.21], IRON);
                z+=6.;
            }
            for (y, b, t) in [(0.03, 0.053, 0.009), (0.066, 0.009, 0.031), (0.105, 0.024, 0.014)]{
                self.bx(f, [x, y, 0.], [b, t, l], if y>0.09 {GRIP}else{IRON});
            }
        }
    }

    pub(super) fn rock(&mut self, s: &Space, f: Frame, w: f32, h: f32, l: f32, timber: bool) {
        if timber || s.fittings.iter().any(|t|t.kind=="Timber frame") {
            for t in &s.fittings {
                if t.kind!="Timber frame"{continue}
                let z = (t.plan.centre-s.plan.centre).dot(s.plan.axis) as f32;
                let q = f.on(0., 0., z, 0.);
                for k in [-1., 1.]{
                    self.bx(q, [k*(w+0.078), h*0.5, 0.], [0.081, h*0.5+0.02, 0.09], WOOD);
                    self.bar(q, [k*(w+0.078), h-0.26, 0.], [k*(w-0.19), h+0.055, 0.], 0.057, WOOD);
                    self.bar(q, [k*(w+0.078), h-0.105, -0.117], [k*(w+0.078), h-0.105, 0.117], 0.022, IRON);
                    self.bx(q, [k*(w+0.078), h-0.105, 0.], [0.087, 0.034, 0.096], IRON);
                    self.bx(q, [k*(w+0.078), 0.055, 0.], [0.104, 0.062, 0.16], WOOD);
                }
                self.bx(q, [0., h+0.075, 0.], [w+0.19, 0.085, 0.098], WOOD);
                for k in [-1.,1.] {
                    self.bx(q,[k*(w+0.078),0.023,0.],[0.146,0.05,0.237],23);
                    self.bx(q,[k*w*0.71,h+0.24,0.],[0.23,0.069,0.179],WOOD);
                }
            }
            let length=if timber {(l-0.41).max(0.16)}else{l*0.26};
            let f=if timber{f}else{f.on(0.,0.,l-length-0.24,0.)};
            let n = (w/0.105).ceil() as i32;
            for i in 0..n {
                let x = w*((2*i+1) as f32/n as f32-1.);
                self.bx(f, [x, h+0.178, 0.], [w/n as f32-0.005, 0.022, length], WOOD);
            }
            for k in [-1., 1.]{
                for i in 0..(h/0.19) as i32 {
                    if self.r.chance(0.18) {continue}
                    let y = 0.11+i as f32*0.19;
                    let t = self.r.range(0.076, 0.094);
                    let lag = f.on(k*(w+0.173), y, 0., self.r.range(-0.005, 0.005));
                    self.bx(lag, [0.; 3], [0.023, t, length], WOOD)
                }
            }
        } else if self.key%5<2&&h>2. {
            for i in 1..(l as i32) {
                let z = i as f32*2.-l;
                let x = if i%2==0 {0.24} else {-0.24};
                self.bar(f, [x, h-0.095, z], [x, h+0.23, z], 0.023, IRON);
                self.bx(f, [x, h-0.058, z], [0.091, 0.012, 0.09], IRON)
            }
        }
        self.breakage(f, w, l, h, !timber, s.usage=="Squeeze");
    }

    pub(super) fn finish(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, h: f32, l: f32, rise: f32, water: f32) {
        if s.usage=="Drift" && s.lining=="Brick" && !s.drain {
            let side = 1.;
            let x = side*(w-0.161);
            self.out.add(f.block([x,-0.042,0.],[0.063,0.074,l]).carve().mat(GUTTER).seed(self.key).layer(7));
            for k in [-1.,1.] {
                self.out.add(f.block([k*(w-0.022),0.048,0.],[0.059,0.071,l]).mat(CONC).layer(6).seed(self.key));
            }
            // Broken lips at the ends of successive pours.
            let n = (l*0.92).ceil() as i32;
            let run = l/n as f32;
            for i in 0..n {
                let z = (2*i+1) as f32*run-l;
                let step = self.r.range(0.006,0.024);
                self.bx(f,[x-side*0.077,step-0.02,z],[0.026,0.02,run-0.006],CONC);
                if self.r.chance(water+0.28) {
                    self.out.add(Prim::block(f.at(x-side*0.09,0.,z+run),f.q,vec3(0.056,0.039,0.13),
                        6,self.r.u(),0.003).carve().mat(GUTTER).layer(9));
                }
            }
        }
        if s.drain {
            self.gutter(s,f,w,if matches!(s.usage,"Freight"|"Mine"|"Drift"){l-0.035}else{l+0.13});
        }
        if rise==0. && w>1.45 {
            let pitch = match s.usage {"Engines"=>2.08,"Mess"|"Kitchen"|"Ward"=>3.7,_=>2.65};
            let count = (l*2./pitch).ceil() as i32;
            for i in 0..count {
                let z = ((i*2+1) as f32/count as f32-1.)*l;
                self.bx(f, [0., h-0.115, z], [w+0.04, 0.125, 0.112], CONC);
                for k in [-1., 1.]{
                    self.bx(f, [k*(w-0.13), h-0.29, z], [0.15, 0.063, 0.15], CONC)
                }
            }
        }
        // Keep projecting work off the returns of the doors.
        let clear = |x: f32, z: f32, r: f32|p.openings.iter().filter(|o|o.pair.contains(&s.key)).all(|o|{
            let d = f.at(x, 0., z)-world(origin(p)+o.at, o.sill);
            let gap = r+o.width as f32*0.5+0.3;
            if o.pair.iter().any(|k|k.0!=p.owner) {d.dot(world(o.normal.perp(), 0.)).abs()>gap} else {d.length()>gap}
        });
        if w>0.8&&h>2.3 {
            let count = (l/1.48).ceil() as i32;
            let span = l/count as f32;
            for k in [-1., 1.]{
                for i in 0..count {
                    let z = (2*i+1) as f32*span-l;
                    let x = w*k;
                    if !clear(x, z, span) {continue}
                    let a = f.on(x, 0., z, 0.);
                    self.bx(a, [0., 0.083, 0.], [0.054, 0.092, span], CONC);
                    if k>0.&&s.shape==Shape::Run {
                        let y = (h-rise-0.15).min(2.02);
                        self.bx(a, [-0.094, y, 0.], [0.11, 0.016, 0.037], IRON);
                        self.bx(a, [-0.017, y-0.11, 0.], [0.021, 0.14, 0.031], IRON);
                        for j in 0..3 {
                            let x = -0.056-j as f32*0.048;
                            self.bar(a, [x, y+0.037, -span], [x, y+0.037, span], 0.02, 8);
                        }
                    } else if self.r.chance(0.26) {
                        self.out.add(a.block([0., 1.25, 0.], [0.116, 0.25, 0.32]).carve().layer(7).mat(CONC));
                        self.bx(a, [0., 1., 0.], [0.145, 0.028, 0.35], CONC);
                    } else {
                        for y in [0.62, 1.54]{
                            self.out.add(Prim::pipe(a.at(-k*0.02, y, 0.), a.at(k*0.094, y, 0.), 0.032, 0., 0.003).carve().layer(7).mat(IRON));
                        }
                        self.bar(a, [0., 1.54, 0.], [-k*0.11, 1.51, 0.], 0.01, IRON);
                        self.bar(a, [-k*0.11, 1.51, 0.], [-k*0.123, 1.56, 0.], 0.01, IRON);
                    }
                    if self.r.chance(water) {
                        if water>0.19 && hash(&[self.key,i as u32,59])%3==0 {
                            let tip=a.at(-k*0.271,1.58,0.);
                            self.bar(a,[0.,1.63,0.],[-k*0.271,1.61,0.],0.029,CAST);
                            self.seep(tip,a.p.y-if s.drain && k>0.{0.17}else{0.});
                        }
                        for _ in 0..6 {
                            let z = self.r.range(-0.16, 0.16);
                            let len = self.r.range(0.11, 0.66);
                            self.add(Prim::rod(a.at(0., 1.62, z), a.at(0., 1.62-len, z*0.97), 0.028, 0.006), 18)
                        }
                    }
                }
            }
        }
        if let Some(work) = p.work {
            if h>2.4&&self.r.chance(0.62) {
                let lit = work.state.power&&self.r.chance(work.state.upkeep*0.42);
                let a = f.on(0., h, 0., 0.);
                self.bar(a, [0., 0.04, 0.], [0., -0.32, 0.], 0.018, 8);
                self.add(Prim::cone(a.at(0., -0.32, 0.), a.q, 0.146, 0.054, 0.055, 0.004), 10);
                self.add(Prim::ellipsoid(a.at(0., -0.425, 0.), a.q, vec3(0.057, 0.089, 0.057)), if lit {9} else {16});
                if lit {
                    self.out.lights.push(Light::point(a.at(0., -0.55, 0.), 0.05, vec3(1.86, 1.19, 0.67)));
                    self.source(a.at(0.,-0.57,0.),"choke",0.42+0.32*(1.-work.state.upkeep),31);
                }
            }
        }
    }
}
