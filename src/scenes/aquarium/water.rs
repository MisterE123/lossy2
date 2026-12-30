use super::*;

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Bed { Kelp, Roots, Shoal, Limestone, Outcrop }
#[derive(Clone,Copy,Debug)]
pub struct Habitat {
    pub key:u32, pub bed:Bed, pub centre:f32, pub span:f32,
    pub bottom:f32, pub level:f32, pub depth:f32, pub dry:bool, pub leaking:bool,
}
pub fn habitats(s:&Campus,w:&Wing)->Vec<Habitat>{
    let mut left=-w.width*0.5+6.;
    w.panes.iter().enumerate().map(|(i,&span)|{
        let key=hash(&[w.key,i as u32,0xf397]);
        let centre=left+span*0.5;left+=span;
        let cave=w.way==Some(Way::Limestone) && i==0;
        let dry=!w.slide && !cave && span>=6. && key%17==0;
        let leaking=w.front>w.depth/2.+6.35 && !w.slide && !dry && !cave && mix(key)%11==0;
        let bed=if cave {Bed::Limestone} else if span>9. && (key%3!=0 || s.history.tide>0.6) {Bed::Kelp}
            else if span<6. {Bed::Roots} else if key%2==0 {Bed::Shoal}else{Bed::Outcrop};
        let bottom=if span<5. {0.73} else {0.12};
        let level=if dry {bottom}else if leaking {1.64} else if span<5. {2.16} else {w.deck-0.27};
        Habitat{key,bed,centre,span,bottom,level,depth:w.depth,dry,leaking}
    }).collect()
}
fn thickness(head:f32,span:f32)->f32{
    (span*(0.75*9810.*head.max(0.1)/7_000_000.).sqrt()*100.).ceil().max(3.)*0.01
}
impl Build<'_> {
    // One quarter-metre column map. A recirculating streamfunction keeps
    // the flow parallel to the walls, fastest in the two long runs.
    pub(super) fn pool(&mut self,f:F,w:f32,d:f32,floor:f32,top:f32,tint:Vec3,murk:f32,speed:f32) {
        let a=f.at(-w*0.5,floor,-d*0.5);
        let b=f.at(w*0.5,top+0.02,d*0.5);
        let lo=a.min(b);let hi=a.max(b);
        // wetCell floors the address and then checks the exact footprint.
        // Even a partial final column must exist or the inner face of the
        // acrylic can open onto a dry strip almost 125 mm deep.
        let nx=((hi.x-lo.x)*4.).ceil() as usize;
        let nz=((hi.z-lo.z)*4.).ceil() as usize;
        let mut cells=vec![wet_cell(0.,top-floor,true,murk,true);nx*nz];
        if speed>0. {for z in 0..nz {for x in 0..nx{
            let u=(x as f32+0.5)*PI/nx as f32;
            let v=(z as f32+0.5)*PI/nz as f32;
            let e=vec2(u.sin()*v.cos()*nx as f32,-u.cos()*v.sin()*nz as f32);
            cells.push(current(e*(speed/nx.max(nz) as f32),0.))
        }}}
        self.o.mark(Water{lo,hi,level:top,murk,tint,flow:speed,mask:[0;4]},nx,nz,&cells);
    }
    pub(super) fn drip(&mut self,tip:Vec3,floor:f32,period:f32,seed:u32){
        let p=vec3(tip.x,floor,tip.z);
        let d=Drip{tip,floor:p,bare:Lands::Wet,land:p,on:Lands::Wet,period,phase:(seed%8191) as f32/8191.,size:1.1,seed,depth:0.};
        self.o.drips.push(d);
        self.o.alive.push(Alive{kind:3,pos:tip,seed,count:12,color:Vec3::X,size:vec3(0.12,tip.y-floor+0.4,0.12),par:vec4(period,d.phase,tip.y-floor,d.size)})
    }
    pub(super) fn tanks(&mut self,s:&Campus,w:&Wing,f:F){
        let d=w.depth;
        let h=w.deck;
        let mut sources=Vec::new();
        let mut area=0.;
        for a in habitats(s,w){
            self.key=a.key;
            let mut r=Rng::new(&[a.key,871]);
            let g=f.sub(a.centre,0.,0.,0.);
            let width=a.span;
            let half=width*0.5;
            let water=width-0.5;
            let bottom=a.bottom;
            let level=a.level;
            let height=if width<5. {2.46}else{h};
            let mut tint=match a.bed{Bed::Kelp=>vec3(0.066,0.58,0.75),Bed::Limestone=>vec3(0.42,0.68,0.66),
                Bed::Roots=>vec3(0.27,0.57,0.43),Bed::Shoal=>vec3(0.14,0.69,0.76),Bed::Outcrop=>vec3(0.08,0.39,0.69)};
            tint=tint.lerp(vec3(0.24,0.44,0.29),0.34*(1.-s.history.tide));
            let centre=g.sub(0.,0.,-d*0.5,0.);
            if !a.dry {
                let murk=r.range(0.043,0.093);
                let duty=r.range(0.09,0.27);
                self.pool(centre,water,d-1.,bottom,level,tint,murk,0.);
                // Return along one side from the rear service chase.
                let x=-water*0.24;
                let y=level+0.19;
                let z=1.56-d;
                let low=bottom+0.42*(level-bottom);
                let width=(0.07*water).clamp(0.18,0.42);
                let intake=g.at(-x,low,-1.12);
                self.o.pumps.push(Pump{intake,reach:0.24,mouth:g.at(x,y,z),
                    dir:g.q*vec3(0.08,0.,1.),width,flow:(duty*water*0.022).clamp(0.006,0.060)});
                self.pipe(g,[x,height+0.24,0.22-d],[x,y,0.22-d],0.066,ENAMEL);
                self.pipe(g,[x,y,0.22-d],[x,y,z-0.34],0.066,ENAMEL);
                self.b(g,[x,y-0.033,z-0.17],[width,0.05,0.34],STEEL);
                for side in [-0.5,0.5] {
                    self.b(g,[x+side*width,y+0.05,z-0.17],[0.024,0.15,0.34],STEEL);
                }
                self.pipe(g,[-x,low,-0.38],[-x,low,-0.96],0.087,FRAME);
                self.b(g,[-x,low,-0.96],[0.36,0.30,0.08],RUBBER);
                for j in -3..=3 {self.b(g,[-x+j as f32*0.046,low,-1.01],[0.016,0.30,0.025],STEEL);}
            }
            self.b(centre,[0.,bottom*0.5,0.],[width,bottom,d],SAND);
            for side in [-1.,1.]{
                self.b(centre,[side*(half-0.125),height*0.5,0.],[0.25,height,d],TANK);
            }
            // The dry end has the frame out on both sides. The rear hatch
            // and the visitor window look into the same excavation.
            for front in [true,false]{
                let panel=if front {g}else{g.sub(0.,0.,-d,PI)};
                let clear=if a.dry{2.5}else if !front {(width*0.42).clamp(0.62,4.7)}
                    else if width<=3. && a.key%2==0 {0.23}else{width-1.12};
                let sill=if a.dry{bottom}else if front {bottom+0.18}else{1.1};
                let top=if a.dry {2.9}else if front {height-0.14}else{(sill+1.25).min(height-0.11)};
                let thick=thickness(height-sill,clear.min(top-sill));
                let t=thick.max(0.5);
                let z=t*0.5-0.5;
                self.b(panel,[0.,sill*0.5,z],[width,sill,t],WALL);
                self.b(panel,[0.,(height+top)*0.5,z],[width,height-top,t],TANK);
                for side in [-1.,1.] {
                    let x=side*(width+clear)*0.25;
                    self.b(panel,[x,(sill+top)*0.5,z],[(width-clear)*0.5,top-sill,t],if front{TANK}else{CONCRETE});
                    let edge=side*(clear*0.5+0.01);
                    self.b(panel,[edge,(top+sill)*0.5,t-0.5],[0.096,top-sill+0.14,0.12],FRAME);
                    for y in [sill+0.11,top-0.11]{self.pipe(panel,[edge,y,t-0.44],[edge,y,t-0.409],0.022,STEEL)}
                }
                for y in [sill,top]{
                    self.b(panel,[0.,y,t-0.5],[clear+0.08,0.105,0.14],FRAME);
                    self.b(panel,[0.,y,thick-0.52],[clear+0.04,0.069,0.083],RUBBER);
                }
                if !a.dry{
                    self.pane(panel,[0.,(top+sill)*0.5,thick*0.5-0.5],clear+0.04,top-sill+0.04,thick,if w.old {0.68}else{0.21});
                }
                if front && a.leaking{
                    let x=clear*0.5+0.035;
                    self.pipe(panel,[x,1.33,0.],[x,1.33,0.37],0.041,BRONZE);
                    self.drip(panel.at(x,1.29,0.37),0.025,0.62,a.key);
                    let source=self.o.waters.last().unwrap();
                    area+=water*(d-1.);
                    sources.push((source.mask[0],level,0.));
                }
            }
            // Cap the wall and protect the lifting edge of the glazing.
            for z in [-0.21,0.21-d] {
                self.b(g,[0.,height+0.04,z],[width,0.095,0.52],STEEL);
                self.b(g,[0.,height+0.09,z],[width-0.12,0.023,0.31],RUBBER);
                for side in [-1.,1.]{
                    let x=side*(half-0.22);
                    self.pipe(g,[x,height+0.08,z],[x,height+0.14,z],0.081,BRONZE);
                }
            }
            // A second chase on the service end carries the sampling points.
            self.pipe(g,[0.42-half,height+0.24,0.22-d],[half-0.42,height+0.24,0.22-d],0.082,ENAMEL);
            for x in [0.42-half,half-0.42]{
                self.pipe(g,[x,height+0.24,0.22-d],[x,height+0.24,1.21-d],0.078,ENAMEL);
                self.pipe(g,[x,height+0.24,1.21-d],[x,a.level.max(bottom+0.4)-0.23,1.21-d],0.074,ENAMEL);
                self.b(g,[x,height+0.16,0.22-d],[0.23,0.18,0.2],STEEL);
            }
            let n=(water/6.6).ceil() as i32;
            for i in 0..n{
                let x=((i as f32+0.5)/n as f32-0.5)*water;
                let y=height+1.81;
                self.b(g,[x,y,-d*0.34],[1.18,0.19,0.7],FRAME);
                self.b(g,[x,y-0.12,-d*0.34],[1.,0.06,0.54],if a.dry {AMBER}else{LIT});
                for side in [-0.43,0.43]{self.rod(g,[x+side,y,-d*0.34],[x+side,w.roof,-d*0.34],0.02,STEEL)}
                let mut l=Light::spot(g.at(x,y-0.23,-d*0.34),vec3(0.,-0.96,-0.28),39.,0.37,
                    if a.dry {WHITE*22.}else{(tint*0.58+0.49)*if width<5.{31.}else{172.}});
                l.reach=15.;
                if !a.dry {l.seed=Light::CANOPY;}
                self.o.lights.push(l);
            }
            let label=if a.dry{("Dry bed","The frame has been removed for resealing. The sand marks the bottom of the basin.")}
                else {match a.bed{
                    Bed::Kelp=>("Kelp forest","Trace a stem down from the canopy to the holdfast that grips the rock."),
                    Bed::Limestone=>("Limestone water","Follow the pale bedding from the window into the dark passage."),
                    Bed::Shoal=>("Sand bank","Watch how the light gathers on the shallow sand."),
                    Bed::Roots=>("Flooded roots","Look beneath the submerged branches, where the current slows."),
                    Bed::Outcrop=>("Rock shelf","Compare the colour of the near ledge with the rock at the back.")}};
            self.b(g,[-half+0.39,1.26,0.043],[0.51,0.38,0.089],BRONZE);
            self.b(g,[-half+0.39,1.26,0.1],[0.46,0.32,0.051],PAPER);
            self.note(g,[-half+0.39,1.26,0.16],label.0,label.1);
            self.reef(g,a,&mut r);
            self.plumb(g,a,h);
            if width>9. {self.bench(g,0.,5.36,r.range(2.2,4.9))}
        }
        self.key=w.key;
        if !sources.is_empty(){
            let width=w.width-11.;
            let floor_area=width*6.;
            let low=0.072;
            let capacity=(0.091*floor_area).min(0.23*area);
            // Reserve depth to the upper switch. The shared columns clamp
            // to lo.y, keeping the floor fixed even at the highest stand.
            self.pool(f.sub(0.,0.,3.,0.),width,6.,0.022,low+capacity/floor_area,vec3(0.31,0.54,0.51),0.24,0.);
            let sheet=self.o.waters.last_mut().unwrap();
            sheet.level=low;
            sheet.hi.y=low+0.02;
            for source in &mut sources {source.2= -1./area;}
            sources.push((self.o.waters.last().unwrap().mask[0],low,1./floor_area));
            // Limit the drawdown even in the smallest nursery. The failed
            // return empties under the grating and the gland above drips.
            self.o.sumps.push(Sump{phase:(w.key%8192) as f32/8192.,
                capacity,
                inflow:0.012,pump:0.057,sheets:sources});
            let drain=width*0.5-0.68;
            self.b(f,[drain,0.038,0.91],[0.82,0.056,1.41],GRATE);
            self.pipe(f,[drain,0.045,0.53],[drain,0.65,0.53],0.085,ENAMEL);
            self.pipe(f,[drain,0.65,0.53],[drain,0.65,-0.41],0.085,ENAMEL);
            self.sound(f,[drain,0.12,0.76],"stream",0.19);
            for side in [-1.,1.]{
                self.b(f,[side*width*0.5,0.08,3.],[0.32,0.21,6.2],CONCRETE)
            }
            self.b(f,[0.,0.08,6.],[width,0.21,0.31],CONCRETE);
        }
        for x in [-w.width*0.5+3.,w.width*0.5-3.]{
            self.strip(f,[x,h-0.36,-d*0.5],1.1,COLD);
        }
    }
    fn reef(&mut self,f:F,a:Habitat,r:&mut Rng){
        let h=a.level-a.bottom;
        let n=(a.span*0.97).ceil() as i32;
        let strike=r.range(-0.6,0.6);
        for j in 0..n{
            let u=((j as f32+r.range(0.18,0.82))/n as f32-0.5)*(a.span-1.4);
            if a.dry && u.abs()<2. {continue;}
            // Leave a central channel, with a broken, high bank on the return.
            let near=j%3==0 && u.abs()>a.span*0.16;
            let z=if near {-r.range(1.62,2.79)} else {-r.range(3.4,a.depth-1.65)};
            let root=f.at(u,a.bottom,z);
            // One outcrop with a buried core. Bedding splinters away
            // downslope, leaving a fan of chips on the sand.
            let reach=(a.span*0.5-u.abs()-0.29).max(0.11)
                .min(-z-0.69).min(a.depth+z-0.71);
            let size=r.range(0.31,1.53).min(reach);
            let bank=!near && z< -a.depth*0.56 && a.bed!=Bed::Shoal;
            let rise=size*if bank{r.range(0.63,1.69)}else{r.range(0.24,0.72)};
            let rise=if a.dry{rise}else{rise.min(h*0.46)};
            let material=if a.bed==Bed::Limestone{LIME}else{ROCK};
            let bearing=f.q*Quat::from_rotation_y(strike+r.about(0.,0.62));
            let q=bearing*Quat::from_rotation_z(r.about(0.,0.23));
            let centre=root+Vec3::Y*(rise*0.22);
            let radius=vec3(size*0.76,rise,size*r.range(0.49,0.91));
            self.o.add(Prim::ellipsoid(centre,q,radius).mat(material).blend(0.062));
            let chips=if bank{5}else{3};
            for k in 0..chips{
                let a=r.range(-2.3,2.3);
                let ratio=(k as f32+0.5)/chips as f32;
                let off=vec3(a.sin(),0.,a.cos())*size*(0.25+0.58*ratio);
                let tilt=Quat::from_rotation_z(r.range(-0.66,0.39));
                let scale=size*(0.71-0.57*ratio);
                let t=rise*(1.-ratio)*r.range(0.41,0.93);
                let c=root+bearing*off+Vec3::Y*t*0.49;
                let radii=vec3(scale,t.max(0.048),scale*r.range(0.46,0.78));
                let rot=bearing*Quat::from_rotation_y(a*0.72)*tilt;
                // Water has rounded what broke off; the older pieces have
                // sunk into the heap.
                let worn=r.range(0.,1.);
                self.o.add(Prim::ellipsoid(c-Vec3::Y*worn*t*0.2,rot,radii).mat(material).blend(0.036+0.07*worn));
            }
            if a.dry{continue;}
            if a.bed==Bed::Roots || (j==0 && a.span>6.){
                let end=root+f.q*vec3(-u*0.45,h*0.74,0.72);
                self.add(Prim::bezier(root,root+Vec3::Y*(h*0.62),end,0.11,0.032,1.),WOOD);
                for i in 0..6 {let t=(i as f32+1.)/7.;
                    let p=root.lerp(root+Vec3::Y*(h*0.62),t).lerp((root+Vec3::Y*(h*0.62)).lerp(end,t),t);
                    self.add(Prim::rod(p,p+f.q*vec3(r.about(0.,0.42),-h*t*0.84,r.about(0.,0.62)),0.042,0.008),WOOD)}
            }
            if a.bed!=Bed::Limestone{
                let tall=a.bed==Bed::Kelp && j%3!=1 && h>2.;
                let anchor=centre+q*Vec3::Y*(rise*0.94);
                self.growth(anchor,a.level-anchor.y,r,tall,false);
                // Young plants and turf come up round an older one.
                for k in 0..if a.bed==Bed::Kelp{3}else{1} {
                    let side=r.range(0.,std::f32::consts::TAU);
                    let at=anchor+q*vec3(side.cos()*size*0.5,-rise*r.range(0.2,0.45),side.sin()*size*0.35);
                    self.growth(at,(a.level-at.y)*r.range(0.2,0.75),r,false,false);
                }
            }
        }
    }
}

impl Build<'_> {
    pub(super) fn column(&mut self,f:F,w:&Wing){
        let r=w.radius;
        let level=if w.levels>0{w.deck*w.levels as f32-0.26}else{(r+0.8).min(w.roof-2.23)};
        let bottom=0.34;
        let top=level+0.18;
        let start=self.o.marks.len();
        let tint=if w.old{vec3(0.14,0.61,0.51)}else{vec3(0.063,0.56,0.78)};
        self.pool(f,2.*r,2.*r,bottom,level,tint,0.059,0.112);
        // The diagonal piers bury the last stepped row of columns. The
        // four flat windows meet full cells at their inner faces.
        let tank=self.o.waters.last().unwrap();
        let (nx,nz)=(tank.mask[1] as usize,tank.mask[2] as usize);
        for i in 0..nx {for j in 0..nz{
            let x=(i as f32+0.5)*0.25+tank.lo.x-f.o.x;
            let z=(j as f32+0.5)*0.25+tank.lo.z-f.o.z;
            let at=j*nx+i;
            if x.abs()+z.abs()>r*2f32.sqrt()+0.015{
                self.o.marks[start+at]=0;
                self.o.marks[start+nx*nz+at]=0;
            }else{
                self.o.marks[start+nx*nz+at]=current(vec2(z,-x)*0.112/r,0.);
            }
        }}
        self.pipe(f,[0.,0.,0.],[0.,bottom,0.],r*1.083+0.46,SAND);
        let half=r*(2f32.sqrt()-1.);
        let gauge=thickness(level-bottom,2.*half).max(0.076);
        let case=gauge+0.23;
        for j in 0..8{
            let g=f.sub(0.,0.,0.,j as f32*PI/4.);
            let mat=if w.old{GLAZE}else{FRAME};
            if j%2==0{
                let sill=0.57;
                let stop=top-0.14;
                self.b(g,[0.,sill/2.,r+case/2.],[half*2.+0.49,sill,case],mat);
                self.pane(g,[0.,(sill+stop)/2.,r+gauge*0.5],2.*half+0.075,stop-sill+0.08,gauge,if w.old{0.61}else{0.22});
                for side in [-1.,1.]{
                    self.b(g,[side*half,top/2.,r+case/2.],[0.23,top,case+0.13],if w.old{BRONZE}else{STEEL});
                }
                self.b(g,[0.,top-0.06,r+case/2.],[half*2.+0.63,0.17,case],FRAME);
            }else{
                self.b(g,[0.,top/2.,r+case*0.34],[2.*half+case*1.3,top,case+0.37],mat);
                // Hollow tiled setback on the blind face. The return and
                // its support shoes are visible around each turn.
                let face=r+case*0.84+0.19;
                self.b(g,[0.,top*0.5,face],[half*1.71,top-0.14,0.071],if w.old{GLAZE}else{PAINT});
                for x in [-half*0.86,half*0.86]{
                    self.b(g,[x,top/2.,face+0.068],[0.13,top,0.184],if w.old{BRONZE}else{STEEL});
                }
                for i in 0..=(top/2.) as u32{
                    let y=0.39+i as f32*2.;
                    if y<top{self.pipe(g,[0.,y,0.31+r+case],[0.,y+0.093,0.31+r+case],0.158,BRONZE);}
                }
                if top>2.7{
                    self.b(g,[0.,2.46,face+0.19],[half*1.37,0.144,0.36],FRAME);
                    self.b(g,[0.,2.38,face+0.26],[half*1.28,0.055,0.14],LIT);
                    self.lamp(g,[0.,2.22,face+0.52],WHITE*2.7,4.);
                }
                self.pipe(g,[0.,0.,r+case+0.31],[0.,top+0.37,r+case+0.31],0.092,ENAMEL);
                self.pipe(g,[0.,top+0.37,r+case+0.31],[0.,top+0.37,r-0.36],0.093,ENAMEL);
                self.pipe(g,[0.,top+0.37,r-0.36],[0.,level-0.3,r-0.36],0.085,PIPE);
                for k in 1..=w.levels{
                    self.b(g,[0.,k as f32*w.deck-0.45,r+case+0.15],[half*2.+case,0.19,0.24],BRONZE)
                }
            }
            self.b(g,[0.,top+0.05,r+case*0.5],[half*2.+case,0.16,case+0.21],STEEL);
            if j%2==0 {
                let y=level+1.47;
                self.rod(g,[0.,y,r*0.57],[0.,w.roof,r*0.57],0.052,STEEL);
                self.b(g,[0.,y,r*0.57],[1.49,0.18,0.63],FRAME);
                self.b(g,[0.,y-0.11,r*0.57],[1.29,0.064,0.49],LIT);
                let mut light=Light::spot(g.at(0.,y-0.19,r*0.57),Vec3::NEG_Y,54.,0.44,(tint+0.34)*(level*level*2.4+18.));
                light.seed=Light::CANOPY;light.reach=level+5.;self.o.lights.push(light);
            }
        }
        let mut rng=Rng::new(&[w.key,16]);
        for i in 0..((r*3.3) as i32){
            let a=i as f32*2.39996;
            let d=r*rng.range(0.14,0.69);
            let pos=f.at(d*a.cos(),bottom,d*a.sin());
            let k=(r*0.34).clamp(0.35,1.18);
            let h=rng.range(0.23,0.59)*k;
            self.add(Prim::ellipsoid(pos+Vec3::Y*h*0.41,f.q*Quat::from_rotation_y(a),vec3(k,h,k*0.75)),ROCK);
            self.growth(pos+Vec3::Y*h*1.29,level-bottom-1.33*h,&mut rng,i%3!=0,w.old);
        }
    }
    pub(super) fn wallbay(&mut self,f:F,w:&Wing,i:i32){
        let m=if w.old{GLAZE}else{FRAME};
        let wide=4.5;
        let key=mix(w.key^i as u32);
        let level=2.56;
        self.pool(f.sub(0.,0.,-1.39,0.),wide,2.5,0.57,level,vec3(0.14,0.59,0.53),0.086,0.083);
        self.b(f,[0.,0.31,-1.31],[5.,0.62,2.98],m);
        self.b(f,[0.,1.62,-2.77],[5.,2.26,0.26],m);
        for side in [-1.,1.]{
            self.b(f,[side*2.37,1.65,-1.31],[0.25,2.38,2.98],m);
            self.b(f,[side*2.22,1.64,0.03],[0.11,2.1,0.32],BRONZE);
        }
        self.b(f,[0.,2.78,-1.32],[5.,0.21,2.98],m);
        self.pane(f,[0.,1.62,-0.07],4.52,2.2,0.14,if w.old{0.71}else{0.16});
        self.b(f,[0.,2.67,-1.41],[2.5,0.048,0.2],LIT);
        let mut lamp=Light::spot(f.at(0.,2.637,-1.41),Vec3::NEG_Y,61.,0.29,COLD*23.);
        lamp.seed=Light::CANOPY;lamp.reach=5.;self.o.lights.push(lamp);
        for x in [-2.39,2.39]{
            self.b(f,[x,1.63,0.041],[0.113,2.28,0.088],BRONZE);
        }
        self.note(f,[0.97,0.336,0.041],if w.old{"Stone and shade"}else{"Shallow water"},
            if w.old{"Lime gathers in the joints where light reaches the wet stone."}else{"The return current carries the long blades towards the light."});
        let mut rng=Rng::new(&[key,21]);
        for j in -2..=2{
            let a=f.at(0.69*j as f32,0.67,rng.range(-1.85,-0.88));
            self.add(Prim::ellipsoid(a,f.q,vec3(0.54,0.34,0.4)),ROCK);
            self.growth(a+Vec3::Y*0.26,1.54,&mut rng,j%2==0,w.old);
        }
    }
    pub(super) fn growth(&mut self,p:Vec3,head:f32,r:&mut Rng,tall:bool,old:bool){
        let h=if tall{head*r.range(0.68,0.98)}else{head.min(1.2)*r.range(0.34,0.8)};
        let seed=r.u();
        // The same marked cell that carries a floating object past this root.
        let Some(w)=self.o.waters.last() else{return};
        let [at,nx,nz,_]=w.mask;
        let ix=(((p.x-w.lo.x)*4.) as u32).min(nx-1);
        let iz=(((p.z-w.lo.z)*4.) as u32).min(nz-1);
        let flow=self.o.marks[(at-1+nx*nz+ix+nx*iz) as usize];
        // age: young growth is small and bright, old growth dark and brown
        let age=(seed%4093) as f32*0.6180339%1.;
        let shade=|young:Vec3,aged:Vec3|young.lerp(aged,age);
        let component=|n:u32|((n<<20) as i32>>20) as f32*0.004;
        if tall{
            for j in 0..4 {
                let a=j as f32*2.399+r.range(-0.17,0.17);
                let out=vec3(a.cos(),0.,a.sin())*r.range(0.09,0.26);
                self.add(Prim::bezier(p+Vec3::Y*0.13,p+out*0.75+Vec3::Y*0.05,p+out-Vec3::Y*0.096,0.027,0.008,1.),WOOD);
            }
        }
        self.o.tufts.push(Alive{kind:if tall{2}else{1},pos:p,size:vec3(2.1,h+1.,2.1),
            color:if old{shade(vec3(0.24,0.44,0.07),vec3(0.14,0.21,0.05))}else if tall{shade(vec3(0.50,0.47,0.06),vec3(0.24,0.15,0.035))}else{shade(vec3(0.27,0.46,0.09),vec3(0.20,0.14,0.06))},
            seed,count:if tall{if h>3. {414}else{276}}else{80+(age*64.) as u32/8*8},par:vec4(h,component(flow),component(flow>>12),32.)});
    }
}
