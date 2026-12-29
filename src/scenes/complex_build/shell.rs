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
                "Pillar" => self.pillar(Frame {p: c, q: f.q}, 0.8, 0.8, h),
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
        if o.door==Door::Open {
            let m = CONC;
            for side in [-1., 1.]{self.bx(f, [side*(w+0.024), h*0.5, 0.], [0.048, h*0.5, if through {0.09} else {0.16}], m)}
            return
        }
        use crate::doors::{self,PLANK,PANEL,RIVET,FLUSH,BLAST};
        let depth: f32 = if through {0.09} else {0.16};
        let room = p.spaces.iter().find(|s|s.key==o.pair[1]);
        // What the builder's joiners and fitters had at that date, for
        // that use. One paint stock served a whole contract.
        let year = p.work.map_or(1938, |a| a.year);
        let stock = hash(&[year as u32, p.work.map_or(0, |a| a.purpose.len() as u32), 61]);
        let neat = room.is_some_and(|s| ["Office","Exchange","Ward","Chapel","Library"].iter().any(|u| s.usage.contains(u)));
        let style = match o.door {
            Door::Sealed => BLAST,
            Door::Steel => if year < 1946 {RIVET} else {FLUSH},
            _ => if neat {PANEL} else if year >= 1962 {FLUSH} else {PLANK},
        };
        let t = doors::thickness(style);
        let paint = match style {
            PANEL => [3, 2, 0][(stock % 3) as usize],
            RIVET | BLAST => [4, 5, 0][(stock % 3) as usize],
            FLUSH => [1, 5, 0][(stock % 3) as usize],
            _ => [0, 1, 2][(stock % 3) as usize],
        };
        let (m, jamb, stop) = match style {
            PLANK | PANEL => (WOOD, 0.072, 0.030),
            BLAST => (5, 0.135, 0.050),
            _ => (5, 0.062, 0.030),
        };
        // Frame: a rebate the leaf closes into, its stop behind it, a
        // sill, and the grouted gap between frame and masonry.
        let zr = depth - t - 0.005;
        for side in [-1., 1.] {
            self.bx(f, [side*(w+(jamb-stop)*0.5), h*0.5, (zr-depth)*0.5], [(jamb+stop)*0.5, h*0.5, (zr+depth)*0.5], m);
            self.bx(f, [side*(w+(jamb-0.010)*0.5), h*0.5, (zr+depth+0.002)*0.5], [(jamb+0.010)*0.5, h*0.5, (depth+0.002-zr)*0.5], m);
            self.bx(f, [side*(w+jamb+0.012), (h+jamb)*0.5, 0.], [0.013, (h+jamb)*0.5, depth-0.007], CONC);
        }
        self.bx(f, [0., h+(jamb-stop)*0.5, (zr-depth)*0.5], [w+jamb, (jamb+stop)*0.5, (zr+depth)*0.5], m);
        self.bx(f, [0., h+(jamb-0.010)*0.5, (zr+depth+0.002)*0.5], [w+jamb, (jamb+0.010)*0.5, (depth+0.002-zr)*0.5], m);
        self.bx(f, [0., h+jamb+0.012, 0.], [w+jamb+0.025, 0.013, depth-0.007], CONC);
        self.bx(f, [0., 0.012, 0.], [w, 0.012, depth+0.004], if m==WOOD {WOOD} else {IRON});
        if m != WOOD {
            // Fixing bolts into the lugs built in behind.
            for side in [-1., 1.] {
                for y in [0.22, h*0.5+0.13, h-0.2] {
                    self.bx(f, [side*(w+jamb*0.5), y, depth+0.006], [0.011, 0.011, 0.005], IRON);
                }
            }
        }
        if style == BLAST {
            // The frame is cast into a collar thicker than the wall face.
            for side in [-1., 1.] {
                self.bx(f, [side*(w+jamb+0.11), (h+jamb)*0.5, depth-0.04], [0.09, (h+jamb)*0.5, 0.055], CONC);
            }
            self.bx(f, [0., h+jamb+0.09, depth-0.04], [w+jamb+0.20, 0.07, 0.055], CONC);
        }
        // A leaf needs a full swing clear of the through route.
        let sealed = style == BLAST;
        let swing = room.is_some_and(|s|s.shape==Shape::Room && s.plan.half.x>o.width && s.plan.axis.dot(o.normal)>0.98);
        if sealed {
            if w < 0.57 || w > 1.05 {return}
            // A junction has no free swing on either face. Only the seat remains.
            if room.is_some_and(|s|s.plan.axis.dot(o.normal).abs() < 0.8) {return}
        } else if w<0.465 || !swing || self.r.chance(0.23) {
            return
        }
        // Swing back into the feeder, clear of the transverse way and stair apron.
        let turned = sealed && room.is_some_and(|s|matches!(s.shape, Shape::Stair {..}));
        let f = if turned {f.on(0., 0., 0., PI)} else {f};
        // Hinge away from a cross door close beside the entry.
        let mut right = false;
        if swing {
            for other in p.openings.iter().filter(|r|r.pair.contains(&o.pair[1]) && r.at!=o.at && r.door!=Door::Bricked) {
                let d = f.q.conjugate()*world(other.at-o.at,0.);
                if d.x < -w && d.z<2.*w+0.67 {right = true}
            }
        }
        let k: f32 = if right {1.} else {-1.};
        let pivot = f.at(k*(w-0.014), 0.029, depth+crate::moving::PROUD);
        let axis = f.q*Vec3::Z;
        let key = ((self.key as u64)<<32) | hash(&[self.key,117]) as u64;
        let (width, height) = (2.*w-0.028, h-0.043);
        self.out.things.push(crate::moving::Hinge{key,pivot,yaw:axis.x.atan2(axis.z),width,height,style,paint,right});
        // The half of each hinge that is fixed to the frame, and the
        // keep that the latch or the dogs drop behind.
        for y in doors::hinges(style, height) {
            let y = y + 0.029;
            let fat = if sealed {0.028} else {0.011};
            self.bar(f, [k*(w-0.010), y-0.12, depth+0.012], [k*(w-0.010), y-0.052, depth+0.012], fat, IRON);
            self.bx(f, [k*(w+0.022), y-0.085, depth+0.006], [0.034, 0.034, 0.005], IRON);
        }
        if sealed {
            for y in [0.34, height*0.5, height-0.34] {
                self.bx(f, [-k*(w+0.035), y+0.029, depth+0.040], [0.022, 0.050, 0.040], IRON);
            }
        } else {
            let y = if style==PLANK {1.09} else {1.02};
            self.bx(f, [-k*(w+0.006), y, depth+0.006], [0.016, 0.048, 0.006], IRON);
            self.bx(f, [-k*(w+0.012), y, depth+0.020], [0.006, 0.030, 0.012], IRON);
        }
        if hash(&[self.key,27])%9==0 {
            self.source(f.at(k*(w-0.2),1.19,depth+0.3),if style>=RIVET {"hinge"} else {"creak"},0.32,27);
        }
    }
}
