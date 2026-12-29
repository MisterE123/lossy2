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

    pub(super) fn breakage(&mut self, f: Frame, w: f32, l: f32, h: f32, bare: bool, low: bool) {
        let strata = strata::strata(f.p);
        let step = (strata.hi-strata.lo).clamp(0.3, 0.85);
        let dip = 0.25 + strata.h*0.35;
        for k in [-1., 1.] {
            if bare {
                let mut z = -l+0.8;
                while z < l-0.6 {
                    // Hew back to two oblique joint sets. The exposed
                    // arris is an intersection of planes across the bed.
                    let dz = self.r.range(0.29, 0.71);
                    let depth = self.r.range(0.13, 0.28);
                    let y = self.r.range(0.18, h*0.76);
                    let lean = if self.r.chance(0.61) {dip} else {dip-1.01};
                    let q = f.q * Quat::from_rotation_z(lean*k)
                        * Quat::from_rotation_y(k*self.r.range(-0.38, 0.4))
                        * Quat::from_rotation_x(-0.13 + 0.11*strata.h);
                    let c = f.at(k*(w+depth+0.035), y, z);
                    let rock = Prim::block(c, q, vec3(depth, step*0.62, dz),
                        self.r.int(5, 9) as u32, self.r.u(), 0.003);
                    self.out.add(rock.mat(23).layer(4));
                    let cut = f.at(k*(w+0.032), y+step*0.55, z+dz*0.61);
                    self.out.add(Prim::block(cut, q, vec3(depth, 0.19, dz*0.74),
                        7, self.r.u(), 0.005).carve().mat(23).layer(6));
                    if self.r.chance(0.34) {
                        let x = k*(w+0.074);
                        self.out.add(Prim::pipe(f.at(x, y, z-dz), f.at(x, y+0.033, z+dz),
                            0.027, 0., 0.003).carve().mat(23).layer(6));
                    }
                    z += 2.*dz + self.r.range(0., 0.43);
                }
            }
            for _ in 0..(l*2.6) as i32 {
                let r = 0.015 + self.r.f().powi(3) * 0.113;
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
