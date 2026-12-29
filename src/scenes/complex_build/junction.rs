//! The cut belongs to the newcomer. Resolve section, joint, load path and
//! clearance at the same station, whichever side the player arrives from.
use super::*;
use crate::scenes::complex_map::{Traffic,AIR,WATER,ORDERS,POWER,GOODS};

impl Build<'_>{
    // The splice of two brick bores replaces the square cutting tool.
    // Put the short barrel on the bisector, bed its two ends beyond the
    // skew, and turn the inner ring with it. No rectangular cut above
    // the springing and no feather of the first bore left in the second.
    pub(super) fn splice(&mut self,p:&Parcel,o:&Opening,f:Frame)->bool {
        if o.door!=Door::Open || !o.faces.iter().all(|side|side.lining=="Brick"){return false}
        let [Some(a),Some(b)]=o.pair.map(|key|p.spaces.iter().find(|s|s.key==key)) else{return false};
        if [a,b].iter().any(|s|s.shape!=Shape::Run || s.usage!="Drift"){return false}
        let u=(a.plan.axis+b.plan.axis).normalize_or_zero();
        if u.dot(o.normal)<0.88{return false}
        let width=a.plan.half.y.min(b.plan.half.y) as f32;
        let height=a.height.min(b.height) as f32;
        let rise=width.min(height*0.52);
        let spring=height-rise;
        let angle=(a.plan.axis.perp_dot(b.plan.axis) as f32).abs();
        let half=0.46+angle*0.56;
        let grade=(o.faces[1].slope-o.faces[0].slope) as f32*0.5;
        let neck=Frame{p:f.p,q:Quat::from_rotation_y(yaw(u))*Quat::from_rotation_x(-grade.atan())};
        let seed=self.key&0x7fff_ffff;
        self.out.add(Prim::vault(neck.at(0.,-0.12,0.),neck.q,width+0.18,spring+0.12,rise+0.17,half)
            .layer(6).mat(17).seed(seed));
        self.out.add(Prim::vault(neck.p,neck.q,width,spring,rise,half+0.23)
            .carve().layer(7).mat(24).seed(seed));
        for k in [-1.,1.] {
            self.bx(neck,[k*(width-0.019),0.062,0.],[0.055,0.067,half],17);
        }
        if angle>0.06 || (a.plan.half.y-b.plan.half.y).abs()>0.18 {
            // One toothed ring at the change of bearing.
            for i in 0..15 {
                let t=PI*(i as f32+0.5)/15.;
                let (y,x)=t.sin_cos();
                let q=Frame{p:neck.at(x*(width+0.043),spring+y*(rise+0.043),-0.11),
                    q:neck.q*Quat::from_rotation_z(t-FRAC_PI_2)};
                self.bx(q,[0.;3],[(width+0.043)*PI/30.-0.002,0.067,if i%2==0{0.136}else{0.083}],17);
            }
        }
        true
    }

    // A broad shallow bay takes out several sets on the loaded side of
    // the heading. Pick their caps up on a continuous scarfed bearer.
    // Even a narrow later insertion is bedded *behind* the old wall line.
    pub(super) fn underpin(&mut self,p:&Parcel,o:&Opening,f:Frame)->bool {
        let [Some(run),Some(room)]=o.pair.map(|k|p.spaces.iter().find(|s|s.key==k)) else{return false};
        if run.shape!=Shape::Run || room.shape!=Shape::Room || !matches!(run.lining,"Timber"|"Raw rock")
            || run.plan.axis.dot(o.normal).abs()>0.1 || room.plan.axis.dot(o.normal)<0.99 {return false}
        let span=room.plan.half.y as f32;
        let height=run.height as f32;
        let pier=if run.lining=="Timber"{WOOD}else{5};
        let face=if pier==WOOD {0.067}else{0.014};
        let extent=span+0.47;
        // Remove the oversailing edge of the concrete jacket only. Leave
        // the floor and the lagging on the undisturbed sets either side.
        self.out.add(f.block([0.,height*0.5+0.05,face-0.29],[extent,height*0.5+0.05,0.29])
            .carve().layer(5).mat(23).seed(self.key));
        if run.gauge.is_none() || span<3. || o.door!=Door::Open {return false}
        let open=room.plan.half.x<room.plan.half.y*0.48;
        let edge=span-0.27;
        let top=(room.height as f32-0.12).min(height-0.23);
        if open {
            self.out.add(f.block([0.,top*0.5,0.],[edge,top*0.5,0.67]).carve().layer(7).mat(CONC).seed(self.key));
            self.bx(f,[0.,-0.03,0.],[edge,0.052,0.48],CONC);
        }
        let cap=top+0.139;
        self.bx(f,[0.,cap,-0.065],[span+0.31,0.133,0.149],pier);
        // The upright tails follow the pitch of the existing sets above
        // the cut. A lagged spandrel closes the void behind the bearer.
        if height>cap+0.29 {
            let rows=((height-cap-0.13)/0.197).ceil() as usize;
            let step=(height-cap-0.13)/rows as f32;
            for row in 0..rows {
                self.bx(f,[0.,cap+0.13+step*(row as f32+0.5),0.039],
                    [span+0.2,step*0.5-0.005,0.047],WOOD);
            }
        }
        let bays=if open {((edge/3.9).ceil() as usize)*2-1}else{1};
        for i in 0..=bays {
            let x=(2.*i as f32/bays as f32-1.)*edge;
            let a=f.on(x,0.,-0.084,0.);
            self.bx(a,[0.,height*0.5,0.],[0.108,height*0.5+0.09,0.124],pier);
            self.bx(a,[0.,0.065,0.],[0.174,0.072,0.173],CONC);
            for k in [-1.,1.] {
                if (i>0 && k<0.) || (i<bays && k>0.) {
                    self.bar(a,[0.,top-0.37,0.],[k*0.445,top+0.029,0.],0.069,pier);
                }
            }
            self.bx(a,[0.,cap,-0.148],[0.09,0.278,0.019],IRON);
            for y in [cap-0.183,cap,cap+0.182] {
                self.bar(a,[0.,y,-0.14],[0.,y,-0.197],0.026,IRON);
            }
        }
        if open {
            // A hand rope separates the waiting load from the running
            // line. Leave the middle bay clear for the porter.
            for k in [-1.,1.] {
                let x=k*edge;
                for y in [0.49,0.98] {self.bar(f,[x,y,-0.098],[x/bays as f32,y,-0.098],0.028,GRIP)}
            }
        }
        open
    }

    pub(super) fn joint(&mut self,p:&Parcel,o:&Opening,f:Frame){
        let find=|key|p.spaces.iter().find(|s|s.key==key);
        let [a,b]=o.pair.map(find);
        let old=o.faces[o.first];
        let new=o.faces[1-o.first];
        let f=if o.first==0 {f}else{f.on(0.,0.,0.,PI)};
        let raw=[old,new].into_iter().any(|q|matches!(q.lining,"Raw rock"|"Timber"));
        let brick=old.lining=="Brick";
        let w=o.width as f32*0.5;
        let h=o.height as f32;
        let rail=|s:Option<&Space>|s.and_then(|q|q.gauge.filter(|_|q.plan.axis.dot(o.normal).abs()>0.99));
        let gauge=rail(a).or_else(||rail(b));
        let flank=[a,b].into_iter().flatten().any(|s|s.plan.axis.dot(o.normal).abs()<0.73);
        let transition=old.year!=new.year || old.lining!=new.lining || matches!(o.door,Door::Later|Door::Bricked) || flank;
        let high=[a,b].into_iter().flatten().map(|s|s.height as f32).fold(h,f32::max);
        let equal=!transition && o.door==Door::Open && a.zip(b).is_some_and(|(a,b)|a.shape==Shape::Run && b.shape==Shape::Run && (a.height-b.height).abs()<0.14);
        if equal {return}
        let narrow=[a,b].into_iter().flatten().any(|q|q.shape==Shape::Run && q.plan.half.y<1.08);
        let thick=if h<1.7 || narrow {0.129}else if raw {0.34}else if high>h+1. {0.29}else{0.165};
        let m=if brick {24}else if raw {23}else{CONC};
        // Cast a breast wall into a widened excavation. The arch's
        // springing stands beyond the clear rectangle and the jambs.
        if !raw && !brick && old.lining=="Concrete" && new.lining=="Concrete" {
            // Cast headers bear on rebated jambs. The joints are shutter
            // marks and embedded steel, without a ring of masonry.
            let cast=if o.door==Door::Steel || o.door==Door::Sealed {5}else{CONC};
            self.bx(f,[0.,h+0.115,0.],[w+0.31,0.102,thick],cast);
            for side in [-1.,1.] {
                self.bx(f,[side*(w+0.102),h*0.5,0.],[0.076,h*0.5,thick],cast);
            }
        } else if raw || high>h+0.7 || brick || flank {
            let rise=(0.48*w).min(if narrow && flank {0.32}else{0.57});
            let spring=if narrow && flank && o.door==Door::Open {h-0.24}else{h-0.12};
            if narrow && flank {
                // The new breast wall takes the severed courses of a
                // narrow vault. It stops short of the walkway.
                self.out.add(f.block([0.,h*0.52,0.],[w+0.39,h*0.52+0.19,thick-0.022])
                    .mat(if brick{17}else{CONC}).layer(6).seed(self.key));
            }
            if raw && o.door!=Door::Bricked {
                self.out.add(Prim::vault(f.p,f.q,w+0.47,spring,rise+0.42,thick+0.39)
                    .carve().mat(23).layer(5).seed(self.key));
            }
            for side in [-1.,1.] {
                self.bx(f,[side*(w+0.18),spring*0.5,0.],[0.138,spring*0.5,thick],m);
                self.bx(f,[side*(w+0.19),spring-0.055,0.],[0.168,0.069,thick+0.045],CONC);
                if raw {
                    for j in 0..5 {
                        let z=self.r.range(-thick-0.22,-thick);
                        let r=self.r.range(0.045,0.17);
                        self.fragment(f,side*(w+0.23),0.,z,r,23);
                        let at=f.at(side*(w+0.39),0.21+j as f32*0.41,0.);
                        self.out.add(Prim::block(at,f.q,vec3(0.13,0.234,thick),5,self.r.u(),0.009).layer(6).mat(23));
                    }
                }
            }
            let radius=w+0.172;
            let n=(radius*8.).ceil() as i32+5;
            for i in 0..n{
                let t=PI*(i as f32+0.5)/n as f32;
                let (sn,cs)=t.sin_cos();
                let arc=vec3(radius*sn,rise*cs,0.);
                let q=Frame{p:f.at(radius*cs,spring+rise*sn,0.),
                    q:f.q*Quat::from_rotation_z((-rise*cs).atan2(radius*sn))};
                self.bx(q,[0.;3],[arc.length()*PI/(2.*n as f32)-0.003,0.105,thick+0.018],m);
            }
            if o.door==Door::Open && !raw {
                self.out.add(Prim::vault(f.p,f.q,w,spring,rise-0.07,thick+0.29).carve().layer(7).mat(m).seed(self.key));
            }
        }
        if transition && (brick || raw || old.year.abs_diff(new.year)>14) {
            // Saw-cut settlement joint on the old face. Toothed repairs
            // follow the surviving courses instead of covering the arch.
            for k in [-1.,1.]{
                let q=f.on(k*(w+0.12),0.,-thick,0.);
                let pitch=if brick {0.075}else{0.24};
                for j in 0..(h/pitch) as i32 {
                    let width=self.r.range(0.067,0.155);
                    self.bx(q,[k*width,pitch*(0.5+j as f32),0.],[width,0.5*pitch-0.004,0.038],if brick && j%3!=0{17}else{CONC});
                }
                for y in [0.28,h-0.24] {
                    self.bx(q,[0.,y,0.],[0.063,0.083,0.046],5);
                    self.bar(q,[0.,y,0.],[0.,y,-0.074],0.023,IRON);
                }
            }
            if gauge.is_none() {
                self.bx(f,[0.,-0.026,-0.23],[w+0.06,0.037,0.41],CONC);
            }
        }
        if let Some(g)=gauge {
            let half=g as f32*0.5;
            // Paving bears on the sleeper tops. Leave the flange clear
            // on the inside of each running rail, including the jamb.
            self.bx(f,[0.,0.061,0.],[half-0.068,0.047,0.64],WOOD);
            for k in [-1.,1.] {
                let width=((w-half-0.124)*0.5).max(0.025);
                self.bx(f,[k*(half+0.09+width),0.057,0.],[width,0.049,0.64],CONC);
                self.bar(f,[k*(half-0.065),0.092,-0.64],[k*(half-0.065),0.092,0.64],0.012,IRON);
            }
        } else if flank && [a,b].into_iter().flatten().any(|s|s.gauge.is_some()){
            self.bx(f,[0.,-0.045,0.],[w+0.073,0.083,0.77],CONC);
            self.bx(f,[0.,h+0.097,0.],[w+0.47,0.104,0.29],5);
        }
    }

    // A ring main just below the crown. Branches meet the services in
    // the entering drive, including the older runs carried past a stop.
    pub(super) fn crossing(&mut self,p:&Parcel,s:&Space,f:Frame,w:f32,l:f32,h:f32){
        let arrivals=p.arrivals(s);
        if arrivals.is_empty(){return}
        let powered=p.work.is_some_and(|a|a.state.power);
        let mut load=Traffic(0);
        let mut tracks=0;
        for arm in &arrivals {
            if arm.door==Door::Bricked {continue}
            load.0|=arm.traffic.0;
            let dir=world(arm.out,0.);
            let at=world(origin(p)+arm.at,arm.sill);
            let height=(arm.height as f32+0.20).max(2.34).min(2.82).min(h-0.34);
            let end=Frame{p:at,q:Quat::from_rotation_y(yaw(arm.out))};
            let centre=vec3(f.p.x,at.y+(h-0.34).min(2.82),f.p.z);
            let reach=at.distance(vec3(f.p.x,at.y,f.p.z));
            let tip=end.at(0.,height,0.22);
            if reach>1.2 && !matches!(s.shape,Shape::Stair{..}) {
                let q=Frame{p:tip,q:end.q};
                let wet=arm.traffic.has(WATER);
                let air=arm.traffic.has(AIR);
                let r=if wet {0.067}else if air{0.11}else{0.029};
                let leg=tip-dir*0.41;
                // The entering pipe may be lower than the header. Use
                // the pitch of the drive to find the end of its pipe.
                if let Some(run)=p.spaces.iter().find(|r|r.key==arm.neighbour && r.shape==Shape::Run &&
                    r.height>=2.47 && r.plan.axis.dot(arm.out).abs()>0.98) {
                    let frame=frame(p,run);
                    let t=frame.q.conjugate()*(at-frame.p);
                    let crown=frame.at(0.,(run.height as f32-0.194).min(2.82),t.z);
                    let elbow=crown+dir*0.12;
                    let up=vec3(elbow.x,tip.y,elbow.z);
                    if up.distance(elbow)>0.012 {
                        self.add(Prim::rod(up,elbow,r,r),5);
                        self.add(Prim::rod(crown,elbow,r,r),5);
                    }
                    if arm.traffic.has(POWER|ORDERS) {
                        let box_at=q.at(0.19,-0.06,-0.42);
                        for x in [0.108,0.165,0.222] {
                            self.add(Prim::rod(box_at,crown+frame.q*Vec3::X*x,0.019,0.019),8);
                        }
                    }
                }
                self.add(Prim::pipe(centre,leg,r,0.,0.003),if air{ZINC}else{5});
                self.bar(q,[0.,0.,-0.45],[0.,0.,0.31],r,5);
                self.bar(q,[0.,0.,-0.62],[0.,0.,-0.56],r+0.033,CAST);
                self.bar(q,[0.,0.,-0.59],[0.,h-height+0.11,-0.59],0.021,IRON);
                if wet {
                    self.bar(q,[0.,0.,-0.88],[0.,-0.19,-0.88],0.024,5);
                    self.add(Prim::torus(q.at(0.,-0.19,-0.88),q.q,0.102,0.011,PI),GRIP);
                }
                if arm.traffic.has(POWER|ORDERS) {
                    let box_at=q.at(0.19,-0.06,-0.42);
                    self.bx(q,[0.19,-0.06,-0.42],[0.11,0.11,0.095],5);
                    for i in 0..3 {
                        self.add(Prim::rod(centre+Vec3::Y*(0.032*i as f32),box_at+Vec3::Y*(0.032*i as f32),0.014,0.014),8);
                    }
                }
                if arm.lining!=s.lining || arm.slope.abs()>0.01 {
                    self.bx(q,[0.,0.,-0.35],[0.34,0.158,0.045],CONC);
                }
            }
            if arm.gauge==Some(0.6) && matches!(s.shape,Shape::Stair{..}) {
                let shoulder=end.on(0.,0.,-1.14,0.);
                self.track(shoulder,0.6,1.14);
                self.buffer(end.on(0.,0.,-1.69,PI),0.6);
                self.bx(shoulder,[1.07,0.067,0.],[0.44,0.079,1.21],CONC);
                self.bx(shoulder,[1.07,0.157,0.],[0.44,0.018,1.21],WOOD);
            }
            if arm.gauge==Some(1.) && arm.width>3.5 && arm.sill< -48. && s.key.1==0 {
                tracks+=1;
                if s.usage!="Transfer" {
                    let len=if s.usage=="Receiving" {7.4}else{1.86};
                    self.track(end.on(0.,0.,-len*0.5,0.),1.,len*0.5);
                    self.buffer(end.on(0.,0.,0.55-len,PI),1.);
                    if len>4. {
                        self.wagon(end.on(0.,0.,-4.3,0.),1.);
                        let a=end.on(0.,0.,-4.3,PI);
                        self.bx(a,[0.,3.07,0.],[3.96,0.11,0.134],5);
                        for k in [-1.,1.] {
                            self.bx(a,[3.81*k,1.53,0.],[0.089,1.53,0.12],5);
                            self.bx(a,[2.22*k,0.134,0.],[1.14,0.157,2.38],CONC);
                            self.case(a.on(2.23*k,0.291,0.63,0.),0.63,0.57,0.68);
                            self.bar(a,[0.11*k,3.02,0.],[0.11*k,2.11,0.],0.016,8);
                        }
                        self.add(Prim::torus(a.at(0.,2.04,0.),a.q*Quat::from_rotation_x(FRAC_PI_2),0.13,0.023,PI),5);
                    }
                }
            }
            if matches!(s.shape,Shape::Stair{..}) && arm.sill > s.floor[0]+0.1 && arm.height>=2.1 {
                // Leave the stairs open. Feed the lintel from the riser
                // along the peripheral landing, with a return at the corner.
                let spine=f.at(w-0.43,(arm.sill-s.floor[0]) as f32+2.69,w-0.46);
                let elbow=end.at(0.,2.69,-0.53);
                let local=f.q.conjugate()*(elbow-spine);
                let corner=spine+f.q*if local.x.abs()>local.z.abs() {Vec3::X*local.x}else{Vec3::Z*local.z};
                for (start,finish) in [(spine,corner),(corner,elbow),(elbow,tip)] {
                    if start.distance(finish)>0.02 { self.add(Prim::pipe(start,finish,0.037,0.,0.002),5); }
                }
                self.bx(end,[0.,2.69,-0.53],[0.095,0.092,0.091],CAST);
            }
            if arm.width>1.15 && !matches!(s.shape,Shape::Stair{..}){
                let hand=if arm.traffic.has(GOODS){1.}else{-1.};
                let place=end.on(hand*(arm.width as f32*0.5+0.23),1.6,-0.38,PI);
                self.plate(place,0.,0.,if arm.traffic.has(WATER){3}else if arm.traffic.has(ORDERS){1}else{5},self.key);
            }
        }
        if matches!(s.shape,Shape::Stair{..}){
            for &y in &s.landings {
                let q=f.on(0.,(y-s.floor[0]) as f32,0.,0.);
                // The same striped corner is visible through the well on
                // the way back. Short return rails protect the apron gap.
                self.bx(q,[-3.05,0.07,-3.05],[0.38,0.065,0.47],WOOD);
                self.light(q.on(-2.96,2.94,-3.,0.),powered);
            }
            return
        }
        if s.gauge.is_some() && s.usage=="Siding" {self.turnout(f,l)}
        if s.usage=="Halt" {
            // A halt uses the side without a branch. A removable oak
            // walkway spans the cable trough at wagon-floor level.
            let side=if self.key & 256 == 0 {1.}else{-1.};
            let q=f.on(side*(w-0.56),0.,0.,-side*FRAC_PI_2);
            let span=l-0.32;
            for z in [-0.39,0.42] {
                self.bx(q,[0.,0.36,z],[span,0.099,0.063],5);
                for x in [-span*0.89,0.,span*0.89] {
                    self.bx(q,[x,0.187,z],[0.062,0.22,0.063],5);
                }
            }
            for i in -2..=2 {
                self.bx(q,[0.,0.49,0.202*i as f32],[span,0.037,0.097],WOOD);
            }
            for i in 0..2 {
                self.bx(q,[span-0.23-i as f32*0.37,0.59+(1-i) as f32*0.11,0.], [0.18,0.064,0.42],CONC);
            }
            if self.key%3==0 {
                self.case(q.on(-0.36,0.53,0.,0.),0.49,0.42,0.67);
                self.case(q.on(-1.37,0.53,0.,0.12),0.351,0.32,0.41);
            } else {
                self.bx(q,[-0.47,0.99,-0.19],[0.93,0.041,0.19],WOOD);
                for x in [-1.16,0.22] {
                    self.bar(q,[x,0.53,-0.19],[x,0.97,-0.19],0.034,5);
                }
                self.plate(q,-0.47,1.98,1,self.key);
            }
        }
        if s.usage=="Transhipment" {
            self.buffer(f.on(0.,0.,l-1.45,0.),0.6);
            self.loading(f,w,l,h);
        }
        if s.usage=="Transfer" {
            self.turntable(p,s,f,1.);
        }
        if tracks>0 {
            // Keep the middle of the apron free for hand trucks.
            self.bx(f,[0.,-0.046,0.],[1.65,0.067,1.7],CONC);
        }
        let light=powered && (load.has(WATER|POWER|ORDERS)||tracks>0);
        self.light(f.on(0.,h-0.13,0.,0.),light);
        // Find a real return. A crossing with no free wall gets neither a
        // projecting cabinet nor a seat across its fourth exit.
        for k in [-1.,1.] {
            if s.usage=="Halt" && (k>0.)==(self.key & 256 == 0) {continue}
            let q=f.on(k*(w-0.094),0.,-l+1.39,-k*FRAC_PI_2);
            if arrivals.iter().any(|a| {
                let d=q.p-world(origin(p)+a.at,a.sill);
                d.length()<a.width as f32*0.5+1.55 || (a.sill< -48. && d.dot(world(a.out.perp(),0.)).abs()<a.width as f32*0.5+1.03)
            }){continue}
            if s.usage=="Pumps" {
                self.motor(q.on(0.,0.,0.89,FRAC_PI_2),0.55,2.19,h,0.3,false);
                self.collector(q.on(2.01,0.,1.36,0.),h,false);
            } else if s.usage=="Shelter" {
                self.cot(q.on(0.,0.,0.55,FRAC_PI_2),0.87,2.02,true,0.28,self.key);
            } else if s.usage=="Tool store" || s.usage=="Transfer" {
                self.shelving(q.on(0.,0.,0.44,0.),2.48,0.64,0.38,false);
                self.case(q.on(0.2,0.,1.45,0.),0.59,0.47,0.58);
            } else if s.story.is_some_and(|story|self.station(q,1.22,h,story,powered,0.24)) {
                self.plate(q,0.72,2.21,1,self.key);
            } else if load.has(ORDERS|POWER) {
                self.board(q,0.75,false,0.23);
                self.telephone(q.on(0.63,0.,0.27,0.));
            } else {
                self.bx(q,[0.,0.465,0.21],[0.85,0.039,0.186],WOOD);
                for x in [-0.66,0.66] {self.bx(q,[x,0.23,0.21],[0.037,0.23,0.162],5)}
            }
            break
        }
    }
    pub(super) fn telephone(&mut self,q:Frame){
        self.bx(q,[0.,1.4,0.055],[0.136,0.204,0.075],5);
        self.bar(q,[0.,1.39,0.124],[0.,1.39,0.154],0.084,8);
        for j in 0..9{
            let (v,u)=(j as f32*0.62).sin_cos();
            self.bar(q,[u*0.061,1.39+v*0.061,0.152],[u*0.061,1.39+v*0.061,0.161],0.011,GRIP);
        }
        self.bar(q,[-0.167,1.28,0.126],[-0.167,1.59,0.126],0.023,8);
        for y in [1.28,1.59] {self.bar(q,[-0.17,y,0.088],[-0.17,y,0.169],0.046,8)}
        self.bar(q,[-0.17,1.28,0.12],[-0.115,0.96,0.091],0.009,8);
        self.bar(q,[-0.115,0.96,0.091],[0.,1.2,0.06],0.009,8);
    }
}
