use super::*;

impl Build<'_> {
    pub(super) fn space(&mut self, p: &Parcel, s: &Space, f: Frame, h: f32, contract: u32) {
        let (builder, year, wear, water) = if let Some(a) = p.work {
            (a.builder, a.year, (1.-a.state.upkeep)*a.state.years as f32/98., a.state.water)
        } else {
            let age = 1890 + (contract % 51) as u16;
            let wear = (1960 - age) as f32 / 98. + 0.16;
            let flood = s.fittings.iter().any(|i| matches!(i.kind, "Water"|"Failed drain"));
            (contract, age, wear, if flood {0.9} else {0.12 + 0.29 * wear})
        };
        let start = self.out.prims.len();
        let damage = ((wear*10.+water*5.+self.r.range(0., 3.)).min(15.)) as u32;
        let style = match s.usage {
            "Bunks"|"Barracks"|"Rest" => 2, "Mess"|"Pantry" => 12,
            "Stores"|"Racks"|"Store"|"Spares" => 11, "Workshop"|"Tools" => 3,
            "Kitchen"|"Wash" => 5, "Ward"|"Infirmary"|"First aid" => 4, "Engines"|"Fuel" => 8,
            "Reservoir"|"Water" => 6, "Freight" => 9, "Hoist"|"Magazine"|"Gallery" => 0,
            _ if p.work.is_some() => 1+builder%3, _ => 0};
        self.key = (self.key<<8)|damage<<4|style;
        if s.lining == "Brick" {
            self.key = (self.key & !0x0100_0000) | (u32::from(year < 1927) << 24);
        }
        let raw = matches!(s.lining, "Raw rock"|"Timber");
        let timber = s.lining=="Timber";
        let brick = s.lining=="Brick";
        let way = matches!(s.usage, "Drift"|"Squeeze"|"Freight"|"Mine");
        let inset = if way||raw {0.} else if s.plan.half.y<0.8 {0.07} else {0.14};
        let w = s.plan.half.y as f32-inset;
        let l = (s.plan.half.x as f32).hypot(if s.shape==Shape::Run {(s.floor[1]-s.floor[0]) as f32*0.5} else {0.});
        let end = if way {l+0.035} else {l-0.13};
        let rise = if raw {
            (0.64*w).min(h*0.38)
        } else if brick {
            w.min(h*0.52)
        } else if s.shape == Shape::Room && matches!(s.usage,"Bunks"|"Reservoir"|"Racks"|"Store"|"Magazine"|"Barracks"|"Water"|"Pantry") {
            (w*if year<1934 {0.45} else {0.27}).min((h-2.24).max(0.))
        } else if s.vaulted {
            let ratio = if year < 1933 || builder%3 == 0 {0.88} else {0.48};
            (w*ratio).min(h*0.44)
        } else {
            0.
        };
        let section = |pad: f32| {
            if rise > 0. {
                Prim::vault(f.at(0., -pad, 0.), f.q, w+pad, h-rise+pad, rise+pad, end+pad)
            } else {
                f.block([0., h*0.5, 0.], [w+pad, h*0.5+pad, end+pad])
            }
        };
        if s.usage=="Squeeze" && s.lining=="Raw rock" {
            self.adit(f,l,w,h);
        } else if raw {
            let extra = if timber {0.23} else {0.015};
            if s.shape==Shape::Run && h>1.9 {self.rounds(f,l,w,h)}
            self.out.add(Prim::vault(f.p, f.q, w+extra, h-rise, rise+extra, end+0.16).carve().mat(3).seed(self.key & 0x7fff_ffff));
            // Keep the surveyed core clear where concrete overlaps an unlined heading.
            self.out.add(Prim::vault(f.at(0., 0.012, 0.), f.q, w.min(0.335), h-rise-0.012, rise-0.065, end).carve().layer(5).mat(23).seed(self.key));
            if !timber && s.fittings.iter().any(|t|t.kind=="Timber frame") {
                self.out.add(f.block([0.,h*0.5+0.1,l*0.73],[w+0.22,h*0.5+0.1,l*0.272])
                    .carve().mat(3).seed(self.key));
            }
            if timber {
                self.out.add(f.block([0., h*0.5+0.1, 0.], [w+0.205, h*0.5+0.1, (l-0.36).max(0.21)])
                    .carve().mat(3).seed(self.key | 0x8000_0000));
            }
            let first = self.out.prims.len();
            self.rock(s, f, w, h, l, timber);
            for part in &mut self.out.prims[first..] {
                // Broken rock is cut by every adjacent clear section.
                if part.layer == 8 {part.layer = 6}
            }
        } else {
            let thick = if brick {0.24} else if s.usage=="Magazine"{0.62} else {0.32+0.04*(builder%4) as f32};
            let outer = section(thick);
            self.out.add(outer.carve().mat(3).seed(self.key & 0x7fff_ffff));
            self.out.add(outer.layer(4).mat(CONC).seed(self.key));
            let stone = s.lining=="Stone";
            let lining = if brick || (rise>0. && matches!(s.usage,"Racks"|"Store"|"Magazine") && year<1943) {24} else if rise == 0. {1} else if stone {25} else {2};
            self.out.add(section(0.).carve().layer(5).mat(lining).seed(self.key).tag(0., water));
            // The haunch of a horseshoe is wider than its foot.
            if brick && !matches!(s.usage, "Freight"|"Drift") && w > 0.7 && builder%3 == 1 {
                let foot = (h-rise)*0.58;
                for side in [-1., 1.] {
                    let q = f.q*Quat::from_rotation_z(-side*0.12);
                    let c = f.at(side*(w+0.032), foot*0.5, 0.);
                    self.out.add(Prim::cuboid(c, q, vec3(0.076, foot*0.51, end), 0.012)
                        .mat(17).seed(self.key).layer(6));
                }
            }
            if let Shape::Stair {turns, steps_per_flight, well, flight_width} = s.shape {
                self.shaft(p, s, f, w, turns, steps_per_flight, well as f32, flight_width as f32);
                for stop in s.floor.iter().chain(&s.landings) {
                    let y = (*stop-s.floor[0]) as f32+2.54;
                    let a = f.on(w, y, -w+0.71, -FRAC_PI_2);
                    // Through tracks can open into the perimeter wall.
                    self.plate(a, 0., -0.38, 5, builder);
                    let lit = p.work.is_some_and(|a|a.state.power&&self.r.chance(a.state.upkeep*0.58));
                    self.add(Prim::pipe(a.p, a.at(0., 0., 0.065), 0.124, 0., 0.005), IRON);
                    self.add(Prim::ellipsoid(a.at(0., 0., 0.065), a.q, vec3(0.081, 0.094, 0.103)), if lit {9} else {16});
                    for k in [-1., 1.]{
                        self.bar(a, [k*0.043, -0.108, 0.058], [k*0.043, 0., 0.175], 0.006, IRON);
                        self.bar(a, [k*0.043, 0., 0.175], [k*0.043, 0.108, 0.058], 0.006, IRON);
                    }
                    if lit {
                        self.out.lights.push(Light::point(a.at(0., 0., 0.26), 0.06, vec3(2.2, 1.41, 0.82)));
                        self.source(a.at(0.,0.,0.255),"choke",0.48,stop.to_bits() as u32 ^ (stop.to_bits()>>32) as u32);
                    }
                }
            } else {
                if s.usage=="Refuge" {
                    let seat=f.on(0.,0.,end-0.24,PI);
                    self.bx(seat,[0.,0.49,0.],[0.82,0.052,0.205],WOOD);
                    for k in [-1.,1.] {self.bar(seat,[0.69*k,0.19,-0.26],[0.69*k,0.441,0.17],0.037,IRON)}
                    self.telephone(seat.on(0.43,0.,-0.21,0.));
                }
                if w<5. {
                    self.finish(p, s, f, w, h, end, rise, water);
                }
                if w<5. {self.fabric(p, s, f, w, end, h-rise, damage);}
                if s.shape == Shape::Room && !(s.key.1==0 && p.work.is_none()) {
                    self.services(p, s, f, w, end, h, builder);
                    self.room(p, s, f, w, end, h, builder, wear, water);
                    if matches!(s.usage,"Bunks"|"Barracks"|"Workshop"|"Mess"|"Kitchen"|"Engines") && end>1. {
                        self.sweepings(f,w,end,damage);
                    }
                }
            }
        }
        if s.shape==Shape::Run {self.branch(p,s,f,h,end)}
        if s.shape==Shape::Run && l>9. {self.industry(p,s,f,w,l,h)}
        if s.usage=="Freight" {
            let live=s.fittings.iter().any(|i|i.kind=="Traction feeder");
            // A lamp at the hand-off and the side refuges, long unlit
            // cuts between them on a line fed from a distant substation.
            let siding=p.openings.iter().any(|o|o.pair[0]==s.key && o.pair[1].1>=256);
            let burn=live && siding && (self.key>>8)%3!=0;
            if siding {
                let lamp=f.on(0.,2.81,0.,0.);
                self.light(lamp,burn);
                if burn {self.source(lamp.at(0.,-0.34,0.),"choke",0.36,146)}
            }
        }
        if s.shape!=Shape::Run {self.channels(p,s,f,h)}
        if raw && s.drain {self.gutter(s,f,w,l)}
        if let Some(g) = s.gauge {
            if s.usage=="Transhipment"{
                self.track(f.on(0.,0.,-0.49,0.),g as f32,l-0.49);
            }else{
                self.track(f, g as f32, l)
            }
        }
        for t in &s.fittings {
            let c = world(origin(p)+t.plan.centre, t.base);
            match t.kind {
                "Port"=>{
                    let port=Frame{p:c,q:Quat::from_rotation_y(yaw(t.plan.axis))};
                    self.out.add(port.block([0.,0.,0.],[0.48,0.207,0.56]).carve().mat(CONC).layer(7));
                    self.bx(port,[0.,-0.236,0.],[0.61,0.039,0.49],IRON);
                    for k in [-1.,1.] {self.bar(port,[k*0.31,-0.21,0.],[k*0.31,0.21,0.],0.017,5)}
                    self.bx(port,[0.,0.51,0.12],[0.51,0.283,0.036],5);
                }
                "Water" => self.pool(f,3.9,3.45,0.15,0.15),
                "Failed drain" => {
                    let mut basin=f;
                    basin.q=Quat::from_rotation_y(yaw(s.plan.axis));
                    basin.p.y=c.y+0.1;
                    self.pool(basin,w,l,0.42,0.42);
                    self.seep(basin.at(0.,h-0.15,0.),basin.p.y);
                },
                "Pillar" => self.bx(Frame {p: c, q: f.q}, [0., h*0.5, 0.], [0.8, h*0.5, 0.8], 23),
                "Platform" => self.bx(Frame {p: c, q: f.q}, [0., 0.065, 0.], [0.85, 0.075, 3.5], CONC),
                "Grated sump" => self.bx(Frame {p: c, q: f.q}, [0., t.height as f32, 0.], [1.5, 0.014, 2.], IRON),
                _ => {}
            }
        }
        if matches!(s.shape,Shape::Stair{..}) || s.shape==Shape::Room &&
            (s.key.1==0 || matches!(s.usage,"Siding"|"Transhipment"|"Junction"|"Halt"|"Issue"|"Triage"|"Landing"|"Pit stop"|"Cross passage"|"Transfer")) {
            self.crossing(p,s,f,w,l,h);
        }
        self.way_fittings(p,s,f,w,l,h);
        self.machinery(p,s,f,start);
        // Foot traffic cuts through the dust to each working doorway.
        if matches!(s.usage,"Passage"|"Block") {
            for o in p.openings.iter().filter(|o|o.pair[0]==s.key && o.door!=Door::Bricked) {
                let d = f.q.conjugate()*(world(origin(p)+o.at,o.sill)-f.p);
                if d.x.abs()>w-0.28 {
                    let reach = w*0.49;
                    self.deposit(f.on(d.x.signum()*w*0.5,0.,d.z,0.),reach,o.width as f32*0.52,SWEEP);
                }
            }
        }
        // The slab and its deposits share the route from the threshold.
        // Two three-bit stations give the cross doors along the aisle.
        let mut routes = 0;
        if s.shape==Shape::Room && end>0. {
            routes = 1<<31;
            for o in p.openings.iter().filter(|o|o.pair.contains(&s.key)) {
                let d = f.q.conjugate()*(world(origin(p)+o.at,o.sill)-f.p);
                if d.x.abs()>w-0.28 && o.door!=Door::Bricked {
                    let station = (4.+3.*d.z/end).round().clamp(1.,7.) as u32;
                    let shift = if d.x<0. {24} else {27};
                    routes = (routes & !(7<<shift)) | (station<<shift);
                } else if d.z<0. && o.door==Door::Bricked {routes |= 1<<30}
            }
        }
        // Height above standing water is independent of the part's rotation.
        // Negative tags are reserved for stone piles.
        for part in &mut self.out.prims[start..] {
            if matches!(part.mat,LIME|TRACE|DUST|SWEEP) {
                // Paint volumes replace the hit frame. Retain the slab frame
                // so joints, grain and floor height continue right through.
                let local = f.q.conjugate() * (part.pos-f.p);
                let axis = f.q.conjugate() * (Quat::from_array(part.rot.to_array()) * Vec3::X);
                let mut size = part.size;
                if axis.z.abs()>axis.x.abs() {size = vec3(size.z,size.y,size.x)}
                size.y = 0.024 + water.clamp(0.,1.)*0.012;
                // Each tag holds a signed millimetre offset and a span in 5 cm units.
                let pack = |x: f32, span: f32| {
                    (x*1000.+16384.).round().clamp(0.,32767.)
                        + (span*20.).round().min(511.)*32768.
                };
                *part = Prim::cuboid(part.pos,f.q,size,0.002).paint().layer(6)
                    .tag(pack(local.x,w),pack(local.z,end)).mat(part.mat).seed(self.key);
            }
            if matches!(part.mat,1|2|LIME|TRACE|DUST|SWEEP) {
                part.seed = (part.seed & 0x00ff_ffff) | routes;
            }
        }
        self.age_metal(start,f,water);
    }

    fn age_metal(&mut self, start: usize, f: Frame, water: f32) {
        let damp = (water.clamp(0.,1.)*15.).round() as u32;
        for (i,part) in self.out.prims[start..].iter_mut().enumerate() {
            if matches!(part.mat,5|IRON|SHEET|CAST|STOVE|ZINC|GRIP|BARREL) {
                part.par.w = f.p.y.abs();
                part.seed = (hash(&[self.key,i as u32]) & 0xffff_e000)
                    | (u32::from(f.p.y<0.)<<12) | damp<<8 | (self.key & 255);
            }
        }
    }

    pub(super) fn opening(&mut self, p: &Parcel, o: &Opening, f: Frame) {
        let start = self.out.prims.len();
        if self.splice(p,o,f) || self.underpin(p,o,f){return}
        self.joint(p,o,f);
        // An adjoining opening can cut a return but must never cut track
        // paving. The bedding of the arch precedes the final through bore.
        for q in &mut self.out.prims[start..] {
            if q.layer==8 && q.pos.y>f.p.y+0.14 {q.layer=6}
        }
        self.leaf(p,o,f);
        let water = p.work.map_or(0.22,|w|w.state.water);
        let wear = p.work.map_or(0.45,|w|(1.-w.state.upkeep)*w.state.years as f32/98.);
        self.key = self.key<<8 | (((wear*10.+water*5.).min(15.) as u32)<<4);
        self.age_metal(start,f,water);
    }

    fn leaf(&mut self, p: &Parcel, o: &Opening, f: Frame) {
        let w = o.width as f32*0.5;
        let h = o.height as f32;
        let through = matches!(p.owner, Owner::Way(..)) && o.pair.iter().all(|k|k.1<256);
        if o.door==Door::Bricked {
            self.bx(f, [0., h*0.5, 0.], [w, h*0.5, 0.153], 17);return
        }
        if through && o.door == Door::Sealed {
            // The seal needs a solid diaphragm out to the larger of the two bores.
            let mut span = w;
            let mut crown = h;
            for s in p.spaces.iter().filter(|s|o.pair.contains(&s.key)) {
                span = span.max(s.plan.half.y as f32);
                crown = crown.max(s.height as f32);
            }
            self.out.add(f.block([0., crown*0.5, 0.], [span+0.3, crown*0.5+0.28, 0.135])
                .layer(6).mat(CONC).seed(self.key));
        }
        let d = if through {0.84} else if o.door == Door::Open {0.76} else {0.52};
        // Allow for the skew of the two returns at an unfitted mouth.
        let throat = if o.door == Door::Open {w+0.055} else {w};
        let small_branch=o.door==Door::Open && p.spaces.iter().any(|s|o.pair.contains(&s.key) &&
            s.usage=="Drift" && s.plan.axis.dot(o.normal).abs()<0.73);
        let head=if small_branch {h-0.21}else{h};
        self.out.add(f.block([0., head*0.5, 0.], [throat, head*0.5, d]).carve().layer(7).mat(CONC).seed(self.key));
        if o.door==Door::Open && (through || p.spaces.iter().filter(|s|o.pair.contains(&s.key)).all(|s|s.shape==Shape::Run)) {return}
        let metal = matches!(o.door, Door::Sealed|Door::Steel);
        let m = if metal {5} else if o.door==Door::Ordinary {WOOD} else {CONC};
        let depth = if through {0.09} else {0.16};
        for side in [-1., 1.]{
            self.bx(f, [side*(w+0.024), h*0.5, 0.], [0.048, h*0.5, depth], m);
            if metal {
                self.bx(f, [side*w, h*0.5, -depth], [0.05, h*0.5, 0.018], IRON)
            }
        }
        // No square head across the springing of a through arch.
        if o.door==Door::Open {return}
        self.bx(f, [0., h+0.054, 0.], [w+0.14, 0.072, depth], m);
        self.bx(f, [0., 0.017, 0.], [w, 0.024, depth], IRON);
        // A leaf needs a full swing clear of the through route.
        let room = p.spaces.iter().find(|s|s.key==o.pair[1]);
        let sealed = o.door == Door::Sealed;
        let swing = room.is_some_and(|s|s.shape==Shape::Room && s.plan.half.x>o.width && s.plan.axis.dot(o.normal)>0.98);
        if sealed {
            for side in [-1., 1.] {
                self.bx(f, [side*(w-0.023), h*0.5, depth], [0.014, h*0.5, 0.013], 8);
                for y in [0.33, h*0.5, h-0.33] {
                    self.bx(f, [side*(w+0.048), y, depth], [0.067, 0.048, 0.034], IRON);
                }
            }
            self.bx(f, [0., h-0.022, depth], [w, 0.015, 0.013], 8);
            if w < 0.57 || w > 1.05 {return}
            // A junction has no free swing on either face. Only the seat remains.
            if room.is_some_and(|s|s.plan.axis.dot(o.normal).abs() < 0.8) {return}
        } else if w<0.465 || !swing || self.r.chance(0.23) {
            return
        }
        // Swing back into the feeder, clear of the transverse way and stair apron.
        let f = if sealed && room.is_some_and(|s|matches!(s.shape, Shape::Stair {..})) {
            f.on(0., 0., 0., PI)
        } else {f};
        // Keep the inside return clear for a cross door beside the entry.
        // Hinges are on the left return, opening into the reserved aisle.
        // Keys precede the material and damage hashes. No static leaf is
        // left in the field at either limit of the swing.
        if swing && w>=0.61 && w<1.0 && h>=2. && room.is_some_and(|s|s.plan.half.y>w as f64+0.4)
            && !p.openings.iter().any(|r| r.pair.contains(&o.pair[1]) && r.at!=o.at && (r.at-o.at).length()<2.15) {
            let pivot=f.at(-w+0.058,0.046,depth+0.052);
            let axis=f.q*Vec3::Z;
            let key=((self.key as u64)<<32) | hash(&[self.key,117]) as u64;
            self.out.things.push(crate::moving::Hinge{key,pivot,yaw:axis.x.atan2(axis.z),width:2.*w-0.107,height:h-0.061,metal});
            for y in [0.34,h-0.31] {
                self.bar(f,[-w+0.058,y-0.117,depth+0.052],[-w+0.058,y+0.117,depth+0.052],0.036,IRON);
            }
            return
        }
        let mut k = if self.r.chance(0.5) {1.} else {-1.};
        if swing {
            for other in p.openings.iter().filter(|r|r.pair.contains(&o.pair[1]) && r.door!=Door::Bricked) {
                let d = f.q.conjugate()*world(other.at-o.at,0.);
                if d.x.abs()>w && d.z<2.*w+0.67 {k = -d.x.signum()}
            }
        }
        let a = f.on(k*(w-0.045), 0., depth+0.048, k*self.r.range(1.546, 1.57));
        if hash(&[self.key,27])%9==0 {
            self.source(a.at(-k*0.21,1.19,0.16),if metal {"hinge"} else {"creak"},0.32,27);
        }
        let t = if metal {0.045} else {0.019};
        let x = -k*(w-0.044);
        self.bx(a, [x, h*0.5+0.025, 0.], [w-0.044, h*0.5-0.032, t], m);
        for y in [0.31, h-0.29]{
            self.bx(a, [x, y, t], [w-0.09, 0.043, 0.015], m);
            self.bar(a, [0., y-0.11, 0.], [0., y+0.11, 0.], 0.03, IRON);
        }
        self.bar(a, [1.8*x, 0.98, -t-0.05], [1.8*x, 0.98, t+0.05], 0.018, IRON);
        self.bar(a, [1.8*x, 0.98, t+0.05], [1.8*x+k*0.15, 0.96, t+0.05], 0.016, GRIP);
        if sealed {
            for edge in [0.15, 1.85] {
                self.bx(a, [x*edge, h*0.5, -t], [0.038, h*0.5-0.12, 0.022], IRON);
            }
            for y in [0.25, h-0.25] {
                self.bar(a, [x, 1., -t-0.045], [x, y, -t-0.045], 0.013, IRON);
                self.bx(a, [x, y, -t], [0.088, 0.034, 0.062], IRON);
            }
            self.add(Prim::torus(a.at(x, 1., -t-0.083), a.q*Quat::from_rotation_x(FRAC_PI_2), 0.16, 0.014, PI), GRIP);
            self.bar(a, [x-0.16, 1., -t-0.083], [x+0.16, 1., -t-0.083], 0.012, IRON);
            self.bar(a, [x, 1., -t-0.083], [x, 1., 0.], 0.025, IRON);
        }
        if metal {
            self.add(Prim::torus(a.at(x, 1., t+0.08), a.q*Quat::from_rotation_x(FRAC_PI_2), 0.145, 0.012, PI), GRIP);
            self.bar(a, [x, 1., t], [x, 1., t+0.08], 0.024, IRON);
            self.bar(a, [x-0.145, 1., t+0.08], [x+0.145, 1., t+0.08], 0.01, IRON)
        }
    }
}
