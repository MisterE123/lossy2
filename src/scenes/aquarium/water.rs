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
        let cave=s.way==Some(Way::Limestone) && w.left==s.wings[0].left && i==0;
        let dry=!cave && span>=6. && key%17==0;
        let leaking=!dry && !cave && mix(key)%11==0;
        let bed=if cave {Bed::Limestone} else if span>9. && key%3!=0 {Bed::Kelp}
            else if span<6. {Bed::Roots} else if key%2==0 {Bed::Shoal}else{Bed::Outcrop};
        let bottom=if span<5. {0.73} else {0.12};
        let level=if dry {bottom}else if leaking {1.64} else if span<5. {2.16} else {w.deck-0.27};
        Habitat{key,bed,centre,span,bottom,level,depth:s.depth,dry,leaking}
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
        let nx=((hi.x-lo.x)*4.).round() as usize;
        let nz=((hi.z-lo.z)*4.).round() as usize;
        let mut cells=vec![wet_cell(0.,top-floor,true,murk,true);nx*nz];
        for z in 0..nz {for x in 0..nx{
            let u=(x as f32+0.5)*PI/nx as f32;
            let v=(z as f32+0.5)*PI/nz as f32;
            let e=vec2(u.sin()*v.cos()*nx as f32,-u.cos()*v.sin()*nz as f32);
            cells.push(current(e*(speed/nx.max(nz) as f32),0.))
        }}
        self.o.mark(Water{lo,hi,level:top,murk,tint,flow:speed,mask:[0;4]},nx,nz,&cells);
    }
    pub(super) fn drip(&mut self,tip:Vec3,floor:f32,period:f32,seed:u32){
        let p=vec3(tip.x,floor,tip.z);
        let d=Drip{tip,floor:p,bare:Lands::Wet,land:p,on:Lands::Wet,period,phase:(seed%8191) as f32/8191.,size:1.1,seed,depth:0.};
        self.o.drips.push(d);
        self.o.alive.push(Alive{kind:3,pos:tip,seed,count:12,color:Vec3::X,size:vec3(0.12,tip.y-floor+0.4,0.12),par:vec4(period,d.phase,tip.y-floor,d.size)})
    }
    pub(super) fn tanks(&mut self,s:&Campus,w:&Wing,f:F){
        let d=s.depth;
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
            let tint=match a.bed{Bed::Kelp=>vec3(0.066,0.58,0.75),Bed::Limestone=>vec3(0.42,0.68,0.66),
                Bed::Roots=>vec3(0.27,0.57,0.43),Bed::Shoal=>vec3(0.14,0.69,0.76),Bed::Outcrop=>vec3(0.08,0.39,0.69)};
            let centre=g.sub(0.,0.,-d*0.5,0.);
            if !a.dry{self.pool(centre,water,d-1.,bottom,level,tint,r.range(0.043,0.093),r.range(0.09,0.27))}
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
            let n=(water/5.).ceil() as i32;
            for i in 0..n{
                let x=((i as f32+0.5)/n as f32-0.5)*water;
                let y=height+1.81;
                self.b(g,[x,y,-d*0.34],[1.18,0.19,0.7],FRAME);
                self.b(g,[x,y-0.12,-d*0.34],[1.,0.06,0.54],if a.dry {AMBER}else{LIT});
                for side in [-0.43,0.43]{self.rod(g,[x+side,y,-d*0.34],[x+side,w.roof,-d*0.34],0.02,STEEL)}
                let mut l=Light::spot(g.at(x,y-0.23,-d*0.34),Vec3::NEG_Y,51.,0.41,
                    if a.dry {WHITE*22.}else{(tint+0.27)*if width<5.{29.}else{148.}});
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
        let n=(a.span*1.38).ceil() as i32;
        let strike=r.range(-0.6,0.6);
        for j in 0..n{
            let u=((j as f32+r.range(0.18,0.82))/n as f32-0.5)*(a.span-1.4);
            if a.dry && u.abs()<2. {continue;}
            // Leave a central channel, with a broken, high bank on the return.
            let near=j%3==0 && u.abs()>a.span*0.16;
            let z=if near {-r.range(1.62,2.79)} else {-r.range(3.4,a.depth-1.65)};
            let root=f.at(u,a.bottom,z);
            let size=r.range(0.32,1.24).min(a.span*0.5-u.abs()-0.27).max(0.13);
            let count=if a.bed==Bed::Shoal || a.span<5. {1}
                else if !near && z< -a.depth*0.56 {r.int(3,7)} else {r.int(1,4)};
            let mut y=0.;
            for k in 0..count{
                if !a.dry && y>h*0.58 {break;}
                let scale=size*(1.-k as f32*0.083);
                let t=scale*r.range(0.24,0.47);
                let q=f.q*Quat::from_rotation_y(strike+r.about(0.,0.21))*Quat::from_rotation_z(r.about(0.,0.13));
                let p=root+Vec3::Y*(y+t*0.42)+f.q*Vec3::Z*(0.046*k as f32);
                self.o.add(Prim::block(p,q,vec3(scale,t,scale*0.8),7,r.u(),0.045).mat(if a.bed==Bed::Limestone{LIME}else{ROCK}).blend(0.035));
                y+=t*1.07;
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
                let lift=(y*0.87).min(h*0.69);
                let height=if tall {(h-lift)*r.range(0.84,0.99)}else{r.range(0.29,0.96).min((h-lift)*0.85)};
                if tall {
                    // The stipe remains visible beyond the range of the leaf pass.
                    let stem=root+Vec3::Y*lift;
                    self.add(Prim::rod(stem,stem+Vec3::Y*height,0.024,0.013),WOOD);
                }
                self.o.tufts.push(Alive{kind:if tall{2}else{1},pos:root+Vec3::Y*lift,
                    size:vec3(1.35,height+0.5,1.35),color:if tall{vec3(0.47,0.35,0.056)}else{vec3(0.21,0.39,0.076)},
                    seed:r.u(),count:if tall{192}else{56},par:vec4(height,strike,0.,18.)})
            }
        }
    }
}
