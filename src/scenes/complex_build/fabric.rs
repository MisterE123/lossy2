use super::*;

impl Build<'_> {
    // Floor relief clips the thin edges of the deposit.
    pub(super) fn deposit(&mut self, f: Frame, x: f32, z: f32, m: u32) {
        self.out.add(f.block([0.,0.,0.],[x,0.022,z]).paint().layer(6).mat(m).seed(self.key));
    }

    // Fines occur much more frequently than whole pieces.
    pub(super) fn fragment(&mut self, f: Frame, x: f32, y: f32, z: f32, r: f32, m: u32) {
        let thin = if m == 29 {0.094} else {self.r.range(0.24, 0.64)};
        let half = vec3(r, (r*thin).max(0.004), r*self.r.range(0.37, 1.23));
        let q = f.q * Quat::from_rotation_y(self.r.range(-PI, PI))
            * Quat::from_rotation_z(self.r.range(-0.18, 0.18));
        let c = f.at(x, y+half.y*0.59, z);
        self.out.add(Prim::block(c, q, half, self.r.int(3, 8) as u32, self.r.u(), 0.002)
            .mat(m).layer(8));
    }

    // Split the side of the cut at joints and then along the bedding.
    // Only the tongue facing the opening shows. The back stays in the hill.
    fn scarp(&mut self, f: Frame, w: f32, l: f32, h: f32, k: f32) {
        let mut z = -l+0.09;
        while z<l-0.28 {
            let span = self.r.range(0.74,1.68).min(l-z);
            let at = z+span*0.5;
            let base = f.at(k*w,0.,at);
            let q = strata::height(base);
            let dip = (strata::height(base+f.q*Vec3::Z)-q).clamp(-0.15,0.15);
            let joint = self.r.range(-0.21,0.21);
            // Leave the tight beds intact between partings.
            let mut lo = 0.018;
            while lo<h-0.19 {
                let bed = strata::bed(q+lo+0.017);
                let hi = (bed.hi-q).min(lo+0.45+0.45*bed.h).min(h-0.035);
                let height = hi-lo;
                if height>0.17 && self.r.chance(0.62) {
                    let y = lo+0.5*height;
                    let batter = if y>h*0.72 {0.46} else {-0.08};
                    let pitch = batter+self.r.range(-0.25,0.25);
                    let rot = f.q*Quat::from_rotation_x(dip)
                        * Quat::from_rotation_y(k*joint)*Quat::from_rotation_z(k*pitch);
                    let split = self.r.chance((0.41-1.7*bed.r).clamp(0.14,0.75));
                    let bite = if split {0.114} else {0.042};
                    let x = w + 0.211 - bed.r*0.42 - (y-h*0.72).max(0.)*0.53;
                    let skin = vec3(0.204,height*0.49,span*0.49);
                    if split {
                        let c = f.at(k*(x-0.082),y,at);
                        let cut = Prim::cuboid(c,rot,skin,0.014).seed(self.r.u());
                        self.out.add(cut.carve().mat(FRACTURE).layer(4));
                    } else {
                        let c = f.at(k*x,y,at);
                        let rock = Prim::block(c,rot,skin,3,self.r.u(),0.009);
                        self.out.add(rock.mat(23).layer(4));
                    }
                    // Lumps fall below the parted bed. The small stuff
                    // reaches farther towards the worn centre than slabs.
                    let chips = (span*height*bite*48. + self.r.f()) as i32;
                    for _ in 0..chips {
                        let r = 0.008+bite*0.81*self.r.f().powi(3);
                        let dx = w+0.032-r-self.r.range(0.,0.35)*self.r.f();
                        let u = z+self.r.range(0.,span);
                        self.fragment(f,k*dx,-0.004,u,r,if split {FRACTURE} else {23});
                    }
                }
                lo=hi.max(lo+0.055)+0.003;
            }
            z+=span;
        }
    }

    pub(super) fn breakage(&mut self, f: Frame, w: f32, l: f32, h: f32, bare: bool, low: bool) {
        for k in [-1., 1.] {
            if bare && low {
                self.scarp(f,w,l,h,k);
                continue
            }
            let bed = strata::strata(f.at(k*w, h*0.42, 0.));
            let rate = if bare {3.4 - 8.*bed.r} else {1.4};
            for _ in 0..(l*rate) as i32 {
                let r = 0.009 + self.r.f().powi(3) * (0.084 + 0.044*bed.h);
                let x = k*(w-self.r.range(0.01, 0.28));
                let z = self.r.range(-l, l);
                self.fragment(f, x, -0.003, z, r, 23);
            }
        }
        if low && self.r.chance(0.55) {
            // Flat-topped wedge of fines carries the larger detached slabs.
            let centre = self.r.range(-0.4, 0.4);
            for i in -3i32..=3 {
                let y = 0.18-0.047*i.abs() as f32;
                let z = centre+i as f32*0.32;
                let lean = Quat::from_rotation_x(i.signum() as f32*0.143);
                self.add(Prim::cuboid(f.at(0., y*0.5-0.025, z), f.q*lean,
                    vec3(w, y*0.5+0.023, 0.176), 0.012), 27);
                for _ in 0..7 {
                    let x = self.r.range(-w, w);
                    let r = 0.014 + self.r.f().powi(3)*0.117;
                    let dz = self.r.range(-0.15, 0.15);
                    self.fragment(f, x, y-0.003, z+dz, r, 23);
                }
            }
        }
    }

    // Boots sweep the middle clear. Larger flakes stop at the join
    // between the skirting and slab, grit travels under the fittings.
    pub(super) fn sweepings(&mut self, f: Frame, w: f32, l: f32, damage: u32) {
        let mut r = Rng::new(&[self.key, 112]);
        for k in [-1.,1.] {
            let z = r.range(-l*0.33,l*0.79);
            let reach = (0.32+0.05*damage as f32).min(w*0.5);
            for i in 0..6+damage.min(4) {
                let dz = r.range(-0.9,0.9);
                let v = (z+dz).clamp(-l+0.14,l-0.14);
                let d = 0.12+reach*(0.36+r.f())+0.08*dz;
                let x = k*(w-d).max(0.42);
                let scale = r.range(0.019,0.068);
                let (thick,m) = if i%3==0 {(scale*0.33,CONC)} else {(0.006,29)};
                let q = f.q*Quat::from_rotation_y(r.range(-PI,PI))
                    *Quat::from_rotation_x(r.range(-0.21,0.21));
                let half = vec3(scale,thick,scale*r.range(0.39,0.91));
                let c = f.at(x,thick*0.8+0.004,v);
                self.out.add(Prim::block(c,q,half,3,r.u(),0.001).layer(6).mat(m));
            }
        }
    }

    // A missing patch, its lifted edge and its debris share a station.
    pub(super) fn fabric(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, l: f32, spring: f32, damage: u32) {
        let brick = s.lining == "Brick";
        if !brick && matches!(self.key & 15, 0|5|6|9) {return}
        if l < 0.8 || spring < 0.54 {return}
        if !brick && damage>0 && s.shape==Shape::Room && spring>=s.height as f32-0.01 {
            // Debonding along the soffit of a damp pour.
            let x = self.r.range(-0.61,0.61)*w;
            let z = self.r.range(-0.43,0.64)*l;
            let area = 0.16+damage as f32*0.015;
            let a = f.on(x,0.,z,0.19);
            self.out.add(Prim::block(a.at(0.,spring,0.),a.q,vec3(area,0.021,area*1.35),
                8,self.r.u(),0.003).carve().layer(7).mat(CONC));
            self.deposit(a,area*1.65,area*2.2,DUST);
            for _ in 0..(area*118.) as i32 {
                let r = 0.014+area*0.34*self.r.f().powi(2);
                let reach = area*2.6-r*4.;
                let u = self.r.range(-reach,reach);
                let v = self.r.range(-reach,reach);
                self.fragment(a,u,0.,v,r,29);
            }
        }
        for side in [-1., 1.] {
            for _ in 0..(l/4.2).ceil() as i32 {
                let base = if s.shape==Shape::Room {0.38} else if brick {0.53} else {0.13};
                if !self.r.chance(base + damage as f32*0.049) {continue}
                let z = self.r.range(0.45-l, l-0.45);
                let a = f.on(side*w, 0., z, -side*FRAC_PI_2);
                if p.openings.iter().filter(|o|o.pair.contains(&s.key)).any(|o|
                    (a.p-world(origin(p)+o.at, o.sill)).length()<0.59+o.width as f32*0.5) {continue}
                let y = if self.r.chance(0.65) {self.r.range(0.19, 0.5)} else {spring-0.18};
                let size = self.r.range(0.084, 0.173);
                let m = if brick {28} else {29};
                let q = a.q * Quat::from_rotation_z(self.r.range(-0.46, 0.46));
                let loss = if brick {0.039} else {0.019};
                self.out.add(Prim::block(a.at(0., y, 0.), q, vec3(size, size*0.73, loss),
                    5, self.r.u(), 0.002).carve().layer(7).mat(if brick {28} else {4}));
                if !brick {
                    for k in [-1., 1.] {
                        let at = a.at(size*k*0.93, y, 0.008);
                        let tilt = a.q*Quat::from_rotation_y(k*0.46);
                        self.out.add(Prim::block(at, tilt, vec3(0.035, size*0.54, 0.003),
                            4, self.r.u(), 0.001).layer(8).mat(29));
                    }
                }
                for _ in 0..(size*97.) as i32 {
                    let spread = (0.29+0.45*y).min(l-z.abs());
                    let x = self.r.range(-spread, spread);
                    let gutter = s.usage=="Drift" && (side>0.)==(self.key&256!=0);
                    let d = self.r.range(0.09, (0.48+0.37*y).min(w));
                    let r = 0.01 + 0.41*size*self.r.f().powi(2);
                    let bottom = if gutter && d<0.226 {-0.11} else {0.};
                    self.fragment(a, x, bottom, d, r, m);
                }
            }
        }
    }
}
