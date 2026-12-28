use super::*;

impl Build<'_> {
    pub(super) fn space(&mut self, p: &Parcel, s: &Space, f: Frame, h: f32) {
        let (builder, year, wear, water) = if let Some(a) = p.work {
            (a.builder, a.year, (1.-a.state.upkeep)*a.state.years as f32/98., a.state.water)
        } else {(address(0, p.owner, 0), 1910, 0.56, if s.fittings.iter().any(|i|matches!(i.kind, "Water"|"Failed drain")) {0.9} else {0.18})};
        let damage = ((wear*10.+water*5.+self.r.range(0., 3.)).min(15.)) as u32;
        let style = match s.usage {
            "Kitchen"|"Wash" => 5, "Ward"|"Infirmary"|"First aid" => 4, "Engines"|"Fuel" => 8,
            "Reservoir"|"Water" => 6, "Hoist"|"Magazine"|"Freight"|"Gallery" => 0,
            _ if p.work.is_some() => 1+builder%3, _ => 0};
        self.key = (self.key<<8)|damage<<4|style;
        let raw = matches!(s.lining, "Raw rock"|"Timber");
        let timber = s.lining=="Timber";
        let brick = s.lining=="Brick";
        let way = matches!(s.usage, "Drift"|"Squeeze"|"Freight");
        let inset = if way||raw {0.} else if s.plan.half.y<0.8 {0.07} else {0.14};
        let w = s.plan.half.y as f32-inset;
        let l = (s.plan.half.x as f32).hypot(if s.shape==Shape::Run {(s.floor[1]-s.floor[0]) as f32*0.5} else {0.});
        let end = if way {l+0.035} else {l-0.13};
        let rise = if raw {
            (0.64*w).min(h*0.38)
        } else if brick {
            w.min(h*0.52)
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
        if raw {
            let extra = if timber {0.23} else {0.09};
            self.out.add(Prim::vault(f.p, f.q, w+extra, h-rise, rise+extra, end+0.16).carve().mat(3).seed(self.key & 0x7fff_ffff));
            // Keep the surveyed core clear where concrete overlaps an unlined heading.
            self.out.add(Prim::vault(f.at(0., 0.012, 0.), f.q, w.min(0.56), h-rise-0.012, rise-0.065, end).carve().layer(5).mat(23).seed(self.key));
            let first = self.out.prims.len();
            self.rock(s, f, w, h, l, timber);
            for part in &mut self.out.prims[first..] {
                part.layer = 6;
            }
        } else {
            let thick = if brick {0.24} else if s.usage=="Magazine"{0.62} else {0.32+0.04*(builder%4) as f32};
            let outer = section(thick);
            self.out.add(outer.carve().mat(3).seed(self.key & 0x7fff_ffff));
            self.out.add(outer.layer(4).mat(CONC).seed(self.key));
            let stone = year < 1933 && matches!(s.usage, "Passage"|"Heading"|"Approach");
            let lining = if brick {24} else if rise == 0. {1} else if stone {25} else {2};
            self.out.add(section(0.).carve().layer(5).mat(lining).seed(self.key).tag(0., water));
            // The haunch of a horseshoe is wider than its foot.
            if brick && w > 0.7 && builder%3 == 1 {
                let foot = (h-rise)*0.58;
                for side in [-1., 1.] {
                    let q = f.q*Quat::from_rotation_z(-side*0.12);
                    let c = f.at(side*(w+0.032), foot*0.5, 0.);
                    self.out.add(Prim::cuboid(c, q, vec3(0.076, foot*0.51, end), 0.012)
                        .mat(17).seed(self.key).layer(6));
                }
            }
            if let Shape::Stair {turns, steps_per_flight, well, flight_width} = s.shape {
                self.shaft(s, f, w, turns, steps_per_flight, well as f32, flight_width as f32);
                for stop in s.floor.iter().chain(&s.landings) {
                    let y = (*stop-s.floor[0]) as f32+2.54;
                    let a = f.on(w, y, -w+0.71, -FRAC_PI_2);
                    let lit = p.work.is_some_and(|a|a.state.power&&self.r.chance(a.state.upkeep*0.58));
                    self.add(Prim::pipe(a.p, a.at(0., 0., 0.065), 0.124, 0., 0.005), IRON);
                    self.add(Prim::ellipsoid(a.at(0., 0., 0.065), a.q, vec3(0.081, 0.094, 0.103)), if lit {9} else {16});
                    for k in [-1., 1.]{
                        self.bar(a, [k*0.043, -0.108, 0.058], [k*0.043, 0., 0.175], 0.006, IRON);
                        self.bar(a, [k*0.043, 0., 0.175], [k*0.043, 0.108, 0.058], 0.006, IRON);
                    }
                    if lit {
                        self.out.lights.push(Light::point(a.at(0., 0., 0.26), 0.06, vec3(6., 3.8, 2.1)))
                    }
                }
            } else {
                self.finish(p, s, f, w, h, end, rise, water)
            }
        }
        if let Some(g) = s.gauge {
            self.track(f, g as f32, l)
        }
        for t in &s.fittings {
            let c = world(origin(p)+t.plan.centre, t.base);
            match t.kind {
                "Water"|"Failed drain" => self.level(c.y+t.height as f32, c),
                "Pillar" => self.bx(Frame {p: c, q: f.q}, [0., h*0.5, 0.], [0.8, h*0.5, 0.8], 23),
                "Platform" => self.bx(Frame {p: c, q: f.q}, [0., 0.065, 0.], [0.85, 0.075, 3.5], CONC),
                "Grated sump" => self.bx(Frame {p: c, q: f.q}, [0., t.height as f32, 0.], [1.5, 0.014, 2.], IRON),
                _ => {}
            }
        }
        if water>0.27&&p.work.is_some()&&s.shape!=Shape::Run {
            self.level(f.p.y+0.025*water, f.p)
        }
    }

    fn level(&mut self, y: f32, mut pos: Vec3) {
        pos.y = y;
        self.out.notes.push(Note {pos, title:"Standing water".into(), text: format!("Level {y:.3} m")})
    }

    pub(super) fn opening(&mut self, p: &Parcel, o: &Opening, f: Frame) {
        let w = o.width as f32*0.5;
        let h = o.height as f32;
        let through = matches!(p.owner, Owner::Way(..)) && o.pair.iter().all(|k|k.1<256);
        if o.door==Door::Bricked {
            self.bx(f, [0., h*0.5, 0.], [w, h*0.5, 0.153], 17);return
        }
        if through && o.door == Door::Gas {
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
        let d = if through {0.84} else {0.52};
        self.out.add(f.block([0., h*0.5, 0.], [w, h*0.5, d]).carve().layer(7).mat(CONC).seed(self.key));
        if o.door==Door::Open && (through || p.spaces.iter().filter(|s|o.pair.contains(&s.key)).all(|s|s.shape==Shape::Run)) {return}
        let metal = matches!(o.door, Door::Gas|Door::Steel);
        let m = if metal {5} else if o.door==Door::Ordinary {WOOD} else {CONC};
        let depth = if through {0.09} else {0.16};
        for side in [-1., 1.]{
            self.bx(f, [side*(w+0.024), h*0.5, 0.], [0.048, h*0.5, depth], m);
            if metal {
                self.bx(f, [side*w, h*0.5, -depth], [0.05, h*0.5, 0.018], IRON)
            }
        }
        self.bx(f, [0., h+0.054, 0.], [w+0.14, 0.072, depth], m);
        if o.door==Door::Open {return}
        self.bx(f, [0., 0.017, 0.], [w, 0.024, depth], IRON);
        // A leaf needs a full swing clear of the through route.
        let room = p.spaces.iter().find(|s|s.key==o.pair[1]);
        if w<0.56 || !room.is_some_and(|s|s.shape==Shape::Room && s.plan.half.x>o.width && s.plan.axis.dot(o.normal)>0.98) || self.r.chance(0.23) {return}
        let k = if self.r.chance(0.5) {1.} else {-1.};
        let a = f.on(k*(w-0.07), 0., depth+0.04, k*self.r.range(1.48, 1.57));
        let t = if metal {0.045} else {0.019};
        let x = -k*(w-0.044);
        self.bx(a, [x, h*0.5+0.025, 0.], [w-0.044, h*0.5-0.032, t], m);
        for y in [0.31, h-0.29]{
            self.bx(a, [x, y, t], [w-0.09, 0.043, 0.015], m);
            self.bar(a, [0., y-0.11, 0.], [0., y+0.11, 0.], 0.03, IRON);
        }
        self.bar(a, [1.8*x, 0.98, -t-0.05], [1.8*x, 0.98, t+0.05], 0.018, IRON);
        self.bar(a, [1.8*x, 0.98, t+0.05], [1.8*x+k*0.15, 0.96, t+0.05], 0.016, IRON);
        if metal {
            self.add(Prim::torus(a.at(x, 1., t+0.08), a.q*Quat::from_rotation_x(FRAC_PI_2), 0.145, 0.012, PI), IRON);
            self.bar(a, [x, 1., t], [x, 1., t+0.08], 0.024, IRON);
            self.bar(a, [x-0.145, 1., t+0.08], [x+0.145, 1., t+0.08], 0.01, IRON)
        }
    }
}
