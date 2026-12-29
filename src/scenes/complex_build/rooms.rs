use super::*;

// All furniture is measured from the finished faces. The central aisle
// and each cross door have to be clear even after the fitters have left.
struct Bay {
    w: f32,
    l: f32,
    doors: Vec<(Vec3, f32)>,
}

impl Bay {
    fn clear(&self, x: f32, z: f32, dx: f32, dz: f32) -> bool {
        if x.abs()+dx > self.w || z.abs()+dz > self.l {return false}
        self.doors.iter().all(|&(d, r)| {
            if d.x.abs() > self.w-0.28 {
                // Take the return all the way to the aisle.
                x*d.x < 0. && x.abs()>dx+0.32 || (z-d.z).abs()>r+dz+0.12
            } else {
                (x-d.x).abs()>r+dx+0.14 || (z-d.z).abs()>dz+0.94
            }
        })
    }

    // Longest free interval on a side, including room for the jamb.
    fn side(&self, k: f32, depth: f32) -> (f32, f32) {
        let x = k*(self.w-depth*0.5-0.07);
        let n = (self.l*20.).floor() as i32;
        let (mut a, mut best) = (0, (0, 0));
        for i in 0..n {
            if !self.clear(x, (i as f32+0.5)*0.1-self.l, depth*0.5, 0.05) {
                a = i+1;
            } else if i+1-a > best.1-best.0 {
                best = (a, i+1);
            }
        }
        ((best.0+best.1) as f32*0.05-self.l, (best.1-best.0) as f32*0.1)
    }
}

impl Build<'_> {
    fn item(&mut self, name: &'static str) {
        if let Some(list) = &mut self.items { list.push(name); }
    }

    pub(super) fn room(&mut self, p: &Parcel, s: &Space, f: Frame, w: f32, l: f32,
                      h: f32, builder: u32, wear: f32, water: f32) {
        if w < 1.14 || l < 1.1 || h < 2.23 {return}
        let doors = p.openings.iter().filter(|o|o.pair.contains(&s.key) && o.door != Door::Bricked)
            .map(|o|(f.q.conjugate()*(world(origin(p)+o.at, o.sill)-f.p), o.width as f32*0.5)).collect();
        let bay = Bay {w, l, doors};
        // Free the side of the entrance nearest the cross passage.
        let feeder = if self.key & 256 == 0 {1.} else {-1.};
        let side = bay.doors.iter().filter(|(d,_)| d.x.abs()>w-0.28)
            .min_by(|a,b|a.0.z.total_cmp(&b.0.z)).map_or(feeder,|(d,_)|-d.x.signum());
        use crate::scenes::complex_map::Exit;
        let story=s.story;
        let loss = (wear*0.52 + 0.27*water+story.map_or(0.12,|q|{
            q.years as f32*0.0014+match q.exit{Exit::Orderly=>0.19,Exit::Abandoned=>0.07,Exit::InUse=>-0.2,Exit::Salvaged=>0.61}
        })).clamp(0.03,0.96);
        let power=p.work.is_some_and(|a|a.state.power);
        let mut people=story.map_or(12,|t|t.crew.max(1)) as i32;
        let use_ = s.usage;
        let mut fitted = false;
        if water>0.26 && !matches!(use_,"Water"|"Reservoir"|"Flood basin") {
            let r = (0.38+water*0.57).min(w*0.46);
            self.puddle(f.on(-side*(w-r-0.08),0.,l-r,0.29*side),r,h);
        }
        if let Some(t)=story {
            let (z,run)=bay.side(side,1.12);
            if run>1.39 && self.station(f.on(side*(w-0.039),0.,z,-side*FRAC_PI_2),run*0.5-0.09,h,t,power,loss) {
                self.item(t.last);
                if matches!(t.last,"Exchange"|"Command"|"Relay"|"Radio"|"Weather"|"Telephone"|"Lamp room"|"Chapel"|"Records"){
                    let (z,other)=bay.side(-side,0.63);
                    if other>1.64 {
                        let q=f.on(-side*(w-0.39),0.,z,side*FRAC_PI_2);
                        if t.last=="Chapel" || t.last=="Lamp room" {
                            let length=(other*0.44).min(1.5);
                            self.bx(q,[0.,0.433,0.],[length,0.036,0.192],WOOD);
                            for k in [-1.,1.] {self.bx(q,[k*(length-0.151),0.21,0.],[0.049,0.219,0.18],WOOD)}
                        }else if t.exit==Exit::Abandoned || t.last=="Records" {
                            self.shelving(q,(other-0.12).min(2.7),0.58,loss,false);
                        }else{
                            self.board(q.on(0.,0.,-0.31,0.),(other*0.4).min(1.48),false,loss);
                        }
                    }
                }
                return
            }
        }
        let room_end = f.on(0., 0., l, PI);
        if use_=="Pump recess" {
            // The bottom round is level. Both descending grades feed
            // this trapped gully and the transverse covered culvert.
            let pit=f.on(0.,0.,1.4,0.);
            let fed=p.arrivals(s).iter().any(|arm|p.spaces.iter().any(|source|
                source.key==arm.neighbour && source.fittings.iter().any(|t|t.kind=="Traction feeder")));
            let mut takeoff=f.on(0.,-0.061,-0.86,0.);
            takeoff.q*=Quat::from_rotation_x(0.009);
            self.ditch(takeoff,2.35,true);
            self.collector(pit,h,fed);
            self.motor(f.on(-1.68,0.,0.34,0.),0.64,2.46,h,loss,fed);
            self.bar(f,[-1.68,0.49,1.54],[0.,0.49,1.91],0.083,5);
            self.board(f.on(w-0.08,0.,0.23,-FRAC_PI_2),0.92,fed,loss);
            self.item("lift pump");
            return
        }
        if use_=="Passing place" {
            self.bench(f.on(0.,0.,l-0.58,PI),3.7,loss);
            for x in [-3.6,3.6] {self.case(f.on(x,0.,0.,0.),0.51,0.69,0.63)}
            return
        }
        if use_=="Side heading" {
            self.bx(room_end,[0.,1.17,0.39],[w,1.21,0.171],WOOD);
            for k in [-1.,1.]{self.bar(room_end,[k*w,0.,0.88],[0.,1.96,0.54],0.075,WOOD)}
            return
        }
        match use_ {
            "Bunks"|"Barracks"|"Rest"|"Ward"|"Infirmary"|"First aid"|"Aid"|"Shelter" => {
                let ward = matches!(use_, "Ward"|"Infirmary"|"First aid"|"Aid");
                let width = if ward {0.91} else {self.r.range(0.68, 0.826)};
                let length = self.r.range(1.87, 2.025);
                // A through door takes a whole bed out of a row. Turn its
                // place across the blind end and stop the row before it.
                let cross = bay.doors.iter().any(|(d,_)|d.x.abs()>w-0.28);
                let end_x = -side*(w-length*0.5-0.22).max(0.)*0.61;
                let turn = !ward && (cross || w>l) && l>1.74
                    && bay.clear(end_x,l-0.61,length*0.5+0.05,0.51);
                if turn {
                    let head = f.on(end_x,0.,l-0.61,side*FRAC_PI_2);
                    self.item("cot"); self.cot(head,width,length,h>2.54,loss,builder);
                    fitted=true;
                }
                for k in [side, -side] {
                    let (mut z,mut run) = bay.side(k, width);
                    if turn {
                        let cut = (z+run*0.5-(l-1.16)).max(0.);
                        run-=cut;
                        z-=cut*0.5;
                    }
                    // A narrow two-row dormitory cannot take an open door
                    // between its footboards. Reserve the entry for kit.
                    if !ward && !turn && w-width<0.96 && k!=side {
                        let len = (run-1.93).min(1.53);
                        if len>0.83 {
                            let rack = f.on(k*(w-0.265),0.,z+run*0.5-len*0.5-0.12,-k*FRAC_PI_2);
                            self.item("shelving"); self.shelving(rack,len,0.42,loss,true);
                        }
                        continue
                    }
                    let count = (((run-0.09)/(length+0.10)).floor() as i32).min(people.max(0));
                    for i in 0..count {
                        let spare = run - (length+0.10)*count as f32;
                        // A return row backs up to the transverse bed.
                        let shift = if turn {0.46} else {k*0.36};
                        let at = z + shift*spare + (i as f32-0.5*(count-1) as f32)*(length+0.10);
                        let bed = f.on(k*(w-width*0.5-0.085), 0., at, if k>0. {PI} else {0.});
                        // The more accessible row was stripped first.
                        let exposed = k!=side && i==0;
                        if people<=0 {break}
                        let second = !ward && people>1 && h>2.54 && (!exposed || loss<0.29);
                        people-=if second {2}else{1};
                        self.item("cot"); self.cot(bed, width, length, second, loss, builder);
                        if ward && self.r.chance(0.65) {
                            let pole=bed.on(-0.31,0.,0.78,0.);
                            self.bar(pole,[0.,0.,0.],[0.,1.84,0.],0.014,ZINC);
                            self.bar(pole,[-0.12,1.82,0.],[0.12,1.82,0.],0.01,5);
                            self.bar(pole,[0.089,1.57,0.],[0.089,1.76,0.],0.042,16);
                        }
                        fitted = true;
                    }
                }
                if !fitted && bay.clear(0., l-0.58, length*0.5, width*0.5) {
                    self.item("cot"); self.cot(f.on(0., 0., l-0.58, FRAC_PI_2), width, length, !ward, loss, builder);
                } else if !fitted {
                    // A later cross passage may have taken the last bed
                    // out of use. Fold its frame up against the blind wall.
                    self.item("folded cot");
                    let z=l-0.122;
                    let len=length.min(w*1.6);
                    for k in [-1.,1.] {
                        self.bar(f,[k*len*0.5,0.26,z],[k*len*0.5,1.19,z],0.024,5);
                        self.bx(f,[k*len*0.5,1.12,z+0.03],[0.053,0.071,0.11],IRON);
                    }
                    for y in [0.29,1.09] {self.bar(f,[-len*0.5,y,z],[len*0.5,y,z],0.021,5)}
                    for j in -4..=4 {self.bx(f,[j as f32*len*0.108,0.69,z],[0.039,0.39,0.016],WOOD)}
                } else if fitted && !turn && w>1.92 && bay.clear(0.,l-0.224,w-1.12,0.193) {
                    self.item("kit shelf");
                    // Kit shelf and a run of pegs between the heads of the beds.
                    let x = (w-1.12)*(0.67+0.14*(1.-loss));
                    let room_end = room_end.on(-side*(w-1.12-x),0.,0.,0.);
                    self.bx(room_end,[0.,1.492,0.145],[x,0.018,0.154],WOOD);
                    self.bx(room_end,[0.,1.364,0.027],[x,0.062,0.03],WOOD);
                    let count = (x*5.).ceil() as i32;
                    for j in 0..count {
                        let u = x*((2*j+1) as f32/count as f32-1.);
                        self.bar(room_end,[u,1.35,0.04],[u,1.396,0.122],0.011,IRON);
                    }
                    for k in [-0.81,0.81] {
                        self.bar(room_end,[k*x,1.219,0.],[k*x,1.485,0.252],0.015,IRON);
                    }
                }
            }
            "Mess" => {
                let len = (w*1.35).min(self.r.range(1.92, 2.75));
                let shift = side*((w-0.5*len-0.19)*0.68).clamp(0.06,0.46);
                // A long mess is served down one side. Keep the stove
                // and hatch on the open return, the tables end to end.
                let (mid, run) = bay.side(side, 1.85);
                let lengthwise = l>w*1.16 && w>1.97 && run>3.3;
                if lengthwise {
                    let count = if run>5.3 && people>5 {2} else {1};
                    let span = ((run-0.65)/count as f32).min(2.91);
                    for i in 0..count {
                        let z = mid+run*0.5-0.39-(i as f32+0.5)*span;
                        let a = f.on(side*(w-0.99),0.,z,-side*FRAC_PI_2);
                        self.item("refectory"); self.refectory(a,span-0.16,loss);
                    }
                    fitted = true;
                }
                let mut z = l-1.135;
                while !lengthwise && z > 1.45-l {
                    let skew = side*(0.018+0.075*loss);
                    if bay.clear(shift, z, len*0.5+0.08, 0.97) {
                        self.item("refectory"); self.refectory(f.on(shift, 0., z, skew), len, loss);
                        fitted = true;
                    }
                    z -= 2.44;
                }
                if !fitted {
                    let (z, run) = bay.side(side, 1.46);
                    if run>1.47 && w>2.07 {
                        self.item("refectory"); self.refectory(f.on(side*(w-0.97), 0., z, FRAC_PI_2), run.min(2.3)-0.08, loss)
                    } else {
                        // Wall table and narrow bench behind the crossing aisle.
                        let a = room_end;
                        self.bx(a,[0.,0.745,0.28],[len*0.49,0.029,0.279],WOOD);
                        self.bx(a,[0.,0.443,0.774],[len*0.48,0.023,0.109],WOOD);
                        for k in [-0.38,0.38] {
                            self.bar(a,[k*len,0.27,0.],[k*len,0.736,0.484],0.034,IRON);
                            self.bar(a,[k*len,0.,0.774],[k*len,0.44,0.774],0.035,IRON);
                        }
                    }
                }
                let x = w-0.449;
                if (lengthwise || x>len*0.5+0.389) && bay.clear(-side*x, l-0.484, 0.37,0.37) {
                    self.item("stove"); self.stove(f.on(-side*x, 0., l-0.484, side*FRAC_PI_2), h);
                } else if fitted {
                    // The brackets and shelf at the serving end.
                    let y = self.r.range(1.19,1.37);
                    self.bx(room_end,[0.,y,0.126],[len*0.47,0.025,0.131],WOOD);
                    for k in [-0.41,0.41] {
                        self.bar(room_end,[k*len,y-0.24,0.],[k*len,y-0.021,0.236],0.014,IRON);
                    }
                }
            }
            "Workshop"|"Tools"|"Tool store"|"Inspection"|"Scales"|"Repair" => {
                // Stock can be brought straight up to a transverse bench
                // in a broad shop. Keep a service gap behind the vice.
                let back = l-0.78;
                let span = (w*1.45).min(3.35);
                if w>l && bay.clear(0.,back,span*0.5,0.55) {
                    self.item("bench"); self.bench(f.on(0.,0.,back,PI),span,loss);
                    let run = (2.*l-2.01).min(2.27);
                    let z = back-0.69-run*0.5;
                    let x = side*(w-0.32);
                    if run>1.02 && bay.clear(x,z,0.29,run*0.5) {
                        self.item("shelving"); self.shelving(f.on(x,0.,z,-side*FRAC_PI_2),run,0.52,loss,false);
                    }
                    return
                }
                for k in [side, -side] {
                    let (z, run) = bay.side(k, 0.72);
                    if run < 1.35 {continue}
                    let a = f.on(k*(w-0.44), 0., z, -k*FRAC_PI_2);
                    if !fitted {
                        let len = (run-0.1).min(self.r.range(2.15, 3.24));
                        self.item("bench"); self.bench(a, len, loss);
                        fitted = true;
                    } else {
                        self.item("shelving"); self.shelving(a, (run-0.07).min(2.48), 0.49, loss, false);
                    }
                }
                if !fitted {self.item("bench"); self.bench(room_end.on(0.,0.,0.44,0.),w*1.18,loss)}
            }
            "Kitchen"|"Pantry"|"Wash" => {
                for k in [side, -side] {
                    let (z, run) = bay.side(k, 0.8);
                    if run<1.1 {continue}
                    let a = f.on(k*(w-0.48), 0., z, -k*FRAC_PI_2);
                    if !fitted {
                        self.item("sink"); self.sink(a, (run*0.42).min(0.86));
                        fitted=true;
                    } else if use_=="Kitchen" {self.item("stove"); self.stove(a, h)}
                    else if use_=="Wash" {
                        self.item("boot brush");
                        self.bx(a,[0.,0.071,0.],[0.54,0.07,0.3],5);
                        for j in -6..=6 {self.bx(a,[j as f32*0.069,0.163,0.],[0.022,0.044,0.197],8)}
                        self.bar(a,[-0.49,0.12,0.],[-0.49,1.08,0.],0.022,GRIP);
                        self.bar(a,[-0.49,1.08,0.],[0.48,1.08,0.],0.022,GRIP);
                        self.bar(a,[0.48,0.12,0.],[0.48,1.08,0.],0.022,GRIP);
                        self.ditch(a.on(0.,0.,0.36,FRAC_PI_2),0.58,true);
                    }
                    else {self.item("shelving"); self.shelving(a, (run-0.11).min(2.6), 0.55, loss, false)}
                }
                if !fitted {self.item("sink"); self.sink(room_end.on(0.,0.,0.45,0.), w.min(0.84))}
            }
            "Water"|"Reservoir"|"Flood basin" => {
                self.item("cistern"); self.cistern(f, w, l, h, water, side, &bay.doors);
            }
            "Engines"|"Pumps"|"Pump"|"Fuel"|"Cooling"|"Filter"|"Water gallery" => {
                if matches!(use_,"Pumps"|"Water gallery") {
                    let (z,run)=bay.side(-side,1.59);
                    if run>1.91 && w>1.69 {
                        self.collector(f.on(-side*(w-0.79),0.,z,0.),h,power);
                        self.item("pump well");
                    }
                }
                let tank = matches!(use_, "Fuel"|"Cooling"|"Filter");
                let original = (w*0.31).min(self.r.range(0.51, 0.77));
                for k in [side,-side] {
                    if k != side && matches!(use_,"Pumps"|"Water gallery") && w>1.69 {continue}
                    // Later auxiliaries were smaller and set back for access.
                    let reserve = fitted && use_=="Engines";
                    let radius = if reserve {original*self.r.range(0.63,0.84)} else {original};
                    let (z, run) = bay.side(k, 2.*radius);
                    if run<2.*radius+0.08 {continue}
                    let service = if use_=="Engines" {(w-2.*radius-0.89).clamp(0.13,0.71)} else {0.13};
                    let length = (run-0.16).min(if reserve {1.91} else {2.72});
                    let z = if use_=="Engines" {(z+if reserve {0.84} else {-0.23}).min(l-1.12-length*0.5).min(z+run*0.5-length*0.5).max(z-run*0.5+length*0.5)} else {z};
                    let a = f.on(k*(w-radius-service), 0., z, 0.);
                    if tank || (fitted && use_!="Engines") {
                        self.item("vessel"); self.vessel(a, radius, h, use_=="Filter");
                    } else {
                        self.item("motor"); self.motor(a, radius, length, h, loss, reserve);
                    }
                    fitted=true;
                }
                let radius = original;
                if use_=="Engines" && w>2.58 && l>3. && bay.clear(0.,l-0.68,w-0.32,0.66) {
                    self.item("gantry"); self.gantry(room_end,w,h,loss,side);
                } else if !fitted && bay.clear(0.,l-radius-0.17,radius,radius) {
                    self.item("vessel"); self.vessel(f.on(0.,0.,l-radius-0.17,0.),radius,h,true);
                }
            }
            "Guard"|"Observation"|"Post"|"Command"|"Sentry"|"Orderly"|"Dispatch"|"Radio"|"Telephone"|
            "Exchange"|"Signals"|"Relay"|"Switch room"|"Battery"|"Receiving" => {
                let width = (w-0.61).min(1.58);
                if bay.clear(0., l-0.43, width, 0.39) {
                    self.item("board"); self.board(room_end, width, matches!(use_, "Post"|"Sentry"|"Guard"|"Dispatch"|"Orderly"), loss);
                }
            }
            "Shells"|"Racks"|"Stores"|"Store"|"Spares"|"Cables"|"Cable"|"Food"|"Cloaks"|
            "Ready rack"|"Magazine"|"Fuse store"|"Powder store" => {
                for k in [side, -side] {
                    let (z, run) = bay.side(k, 0.74);
                    if run<0.96 {continue}
                    if matches!(use_,"Magazine"|"Shells"|"Fuse store") && run>1.54 {
                        let n=(run/1.06).floor() as i32;
                        for i in 0..n {
                            let q=f.on(k*(w-0.47),0.,z+(i as f32-(n-1) as f32*0.5)*1.06,0.);
                            self.case(q,0.357,0.435,0.41);
                            if self.r.chance(1.-loss) {self.case(q.on(0.,0.431,0.,0.),0.357,0.435,0.41)}
                        }
                        self.item("ammunition cases");
                    }else if matches!(use_, "Cable"|"Cables") || k<0. && use_=="Spares" {
                        self.item("drum"); self.drum(f.on(k*(w-0.58), 0., z, FRAC_PI_2), run.min(1.6)*0.36);
                    } else {
                        let depth = self.r.range(0.4, 0.67);
                        let a = f.on(k*(w-depth*0.5-0.08), 0., z, -k*FRAC_PI_2);
                        self.item("shelving"); self.shelving(a, (run-0.11).min(4.7), depth, loss, use_=="Cloaks");
                    }
                }
            }
            // When the earlier installation was stripped or the room
            // shortened by a new door, keep the small tools of the trade.
            "Fan room"|"Printer"|"Records"|"Orchard"|"Chapel"|"Lamp room"|"Timed vault" => {
                for k in [side,-side] {
                    let (z,span)=bay.side(k,0.57);
                    if span<0.94 {continue}
                    let q=f.on(k*(w-0.34),0.,z,-k*FRAC_PI_2);
                    self.shelving(q,(span-0.16).min(2.2),0.49,loss,true);
                    self.item("stores");
                    break
                }
            }
            _ => {}
        }
    }
}
