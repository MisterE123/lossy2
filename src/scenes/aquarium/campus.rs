//! Survey in metres about each deed. The address tree only scatters deeds.
//! No cut in that tree is used as a street, a lot line or a wall.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Way { Limestone, Garage, Wash, Baths, Stage, Tube, Dock }
pub fn mix(mut k:u32)->u32{
    k^=k>>16;k=k.wrapping_mul(0x7feb352d);k^=k>>15;k=k.wrapping_mul(0x846ca68b);k^(k>>16)
}
struct Draw(u32);
impl Draw{
    fn key(&mut self)->u32{self.0=mix(self.0.wrapping_add(0x9e3779b9));self.0}
    fn f(&mut self)->f32{(self.key()>>8) as f32/16777216.}
    fn range(&mut self,a:f32,b:f32)->f32{a+(b-a)*self.f()}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct P{pub x:f32,pub z:f32}
pub fn pt(x:f32,z:f32)->P{P{x,z}}
impl P{
    pub fn add(self,b:P)->P{pt(self.x+b.x,self.z+b.z)}
    pub fn sub(self,b:P)->P{pt(self.x-b.x,self.z-b.z)}
    pub fn mul(self,k:f32)->P{pt(self.x*k,self.z*k)}
    pub fn dot(self,b:P)->f32{self.x*b.x+self.z*b.z}
    pub fn cross(self,b:P)->f32{self.x*b.z-self.z*b.x}
    pub fn len(self)->f32{self.dot(self).sqrt()}
    pub fn turn(self,q:u32)->P{match q%4{0=>self,1=>pt(self.z,-self.x),2=>self.mul(-1.),_=>pt(-self.z,self.x)}}
}
#[derive(Clone,Copy,Debug)]
pub struct Rect{pub c:P,pub u:f32,pub v:f32}
impl Rect{
    pub fn corners(self)->[P;4]{[pt(-self.u,-self.v),pt(self.u,-self.v),pt(self.u,self.v),pt(-self.u,self.v)].map(|a|self.c.add(a))}
    pub fn hits(self,b:Rect,g:f32)->bool{(self.c.x-b.c.x).abs()<self.u+b.u+g && (self.c.z-b.c.z).abs()<self.v+b.v+g}
    pub fn has(self,p:P,g:f32)->bool{(self.c.x-p.x).abs()<self.u+g && (self.c.z-p.z).abs()<self.v+g}
}
pub fn edges(p:&[P])->impl Iterator<Item=(P,P)>+'_ {
    p.iter().copied().zip(p.iter().copied().cycle().skip(1))
}
pub fn clip(poly:&[P],n:P,k:f32)->Vec<P>{
    let mut out=Vec::with_capacity(poly.len()+1);
    for (a,b) in edges(poly){
        let x=a.dot(n)-k;let y=b.dot(n)-k;
        if x<=0.{out.push(a)}
        if (x<0. && y>0.) || (x>0. && y<0.){out.push(a.add(b.sub(a).mul(x/(x-y))))}
    }
    out
}
#[derive(Clone,Copy,Debug)]
struct Deed{x:i64,z:i64,key:u32}
impl Deed{
    fn delta(self,b:Self)->P{pt((self.x-b.x) as f32,(self.z-b.z) as f32)}
}
// Random split positions and different termination scales. Every child
// supplies an anchor within 465 m of any point in it.
fn deeds(seed:u32,x:i64,z:i64,r:i64)->Vec<Deed>{
    let mut out=vec![];
    let m=1i64<<57;
    let mut todo=vec![(-m,-m,m,m,mix(seed^0x6548adc1))];
    while let Some((a,b,c,d,key))=todo.pop(){
        if a>x+r || c<x-r || b>z+r || d<z-r{continue}
        let (u,v)=(c-a,d-b);
        let mut rng=Draw(key);
        if u.max(v)>320 || (u.max(v)>126 && (u*v) as f32>rng.range(13600.,50300.)){
            let t=rng.range(0.34,0.66);
            let left=mix(key^0xeb7357b1);let right=mix(key^0x113ab523);
            if u>v{
                let cut=a+(u as f64*t as f64) as i64;
                todo.extend([(a,b,cut,d,left),(cut,b,c,d,right)]);
            }else{
                let cut=b+(v as f64*t as f64) as i64;
                todo.extend([(a,b,c,cut,left),(a,cut,c,d,right)]);
            }
        }else{
            out.push(Deed{x:a+(u as f32*rng.range(0.19,0.81)) as i64,z:b+(v as f32*rng.range(0.19,0.81)) as i64,key})
        }
    }
    out
}
#[derive(Clone,Copy,Debug)]
pub struct History{
    pub age:f32,pub means:f32,pub wear:f32,pub tide:f32,pub cut:f32,
    pub grid:f32,pub patron:u32,pub conversion:f32,pub roof:f32,
}
#[derive(Clone,Debug)]
pub struct Wing{
    pub key:u32,pub site:Rect,pub axis:u32,pub width:f32,pub front:f32,
    pub roof:f32,pub deck:f32,pub old:bool,pub levels:u32,pub radius:f32,
    pub panes:Vec<f32>,pub depth:f32,pub apron:f32,pub access:f32,
    pub span:f32,pub bow:f32,pub load:f32,pub light:f32,pub age:f32,
    pub bench:f32,pub isolation:f32,pub cut:f32,pub way:Option<Way>,pub slide:bool,
}
impl Wing{
    pub fn local(&self,p:P)->P{self.site.c.add(p.turn(self.axis))}
    pub fn bank(&self)->bool{!self.panes.is_empty()}
    pub fn works(&self)->bool{self.isolation>0.71 && self.width>=39. && self.front>=12.}
    pub fn stage(&self)->bool{self.bench>0.78 && self.front>13. && self.width>21. && !self.works()}
}
#[derive(Clone,Copy,Debug)]
pub struct Garage{
    pub site:Rect, pub axis:u32, pub half:f32, pub depth:f32,
    pub down:i32, pub up:i32, pub way:bool,
}

#[derive(Clone,Debug)]
pub struct Campus{
    pub key:u32,pub x:i64,pub z:i64,pub history:History,pub hull:Vec<P>,
    pub paving:Vec<[P;4]>,pub garage:Option<Garage>,
    pub yard:Vec<Rect>,pub island:Option<Rect>,pub wings:Vec<Wing>,
}
impl Campus{
    pub fn contains(&self,r:Rect,g:f32)->bool{
        edges(&self.hull).all(|(a,b)|{
            let e=b.sub(a);
            e.cross(r.c.sub(a))>=e.z.abs()*r.u+e.x.abs()*r.v+g*e.len()
        })
    }
    pub fn extent(&self)->f32{self.hull.iter().map(|a|a.len()).fold(0.,f32::max)}
    pub fn inside(&self,p:P)->bool{!self.paving.iter().any(|q|edges(q).all(|(a,b)|b.sub(a).cross(p.sub(a))>= -0.001)) || self.island.is_some_and(|a|a.has(p,0.))}
    // The forecourt begins as a yard along an inherited dock or cut.
    // Successive owners buy differing amounts of each bank. Adjacent
    // sections share the entire central aisle, including at a bend.
    fn court(&mut self,reserve:f32){
        let mut rng=Draw(self.key^0xf109);
        if reserve==0. && rng.f()>0.46+0.21*self.history.means{return}
        let axis=(rng.key()%2) as u32;
        let test=|a:f32,b:f32|self.contains(Rect{c:pt(0.,0.),u:if axis==0{a}else{b},v:if axis==0{b}else{a}},19.);
        if !test(20.,20.){return}
        let (mut u,mut v)=(20.,20.);
        let bias=rng.range(0.38,0.69);
        for _ in 0..170{
            let wide=rng.f()<bias;
            if wide && test(u+2.,v){u+=2.}else if test(u,v+2.){v+=2.}else if test(u+2.,v){u+=2.}else{break}
        }
        // Free boundaries on either side of the old access aisle. Push
        // each section up to the inward offset of the neighbouring deeds.
        let extent=|x:f32,side:f32|{
            let o=pt(x,0.).turn(axis);let d=pt(0.,side).turn(axis);
            let mut reach=460f32;
            for (a,b) in edges(&self.hull){
                let wall=b.sub(a);
                let rate=wall.cross(d);
                if rate< -0.00001{
                    reach=reach.min((wall.cross(o.sub(a))-16.*wall.len())/(-rate))
                }
            }
            reach
        };
        let held=u>=25. && (rng.f()<0.32+self.history.cut*0.19 || reserve>0. && rng.f()<0.5);
        let half=(u*0.81).clamp(21.,39.);
        let setback=(v*0.82).max(17.);
        let n=((u*2./rng.range(13.,32.)).ceil() as usize).clamp(3,16);
        let mut cuts=vec![-u,u];
        if held{cuts.extend([-half,half])}
        for i in 1..n{
            let x=u*(2.*(i as f32+rng.range(-0.26,0.26))/n as f32-1.);
            if !held || (x.abs()-half).abs()>5.{cuts.push(x)}
        }
        cuts.sort_by(f32::total_cmp);
        let mut banks=Vec::new();
        let wide=rng.range(-0.53,0.53);
        for &x in &cuts{
            let slope=x/u*wide;
            let a=extent(x,-1.).min(1.67*v);
            let b=extent(x,1.).min(1.88*v);
            let north=if held && x.abs()<=half{setback}else{
                (a*rng.range(0.51,1.)*(1.+slope)).clamp(11.,a)
            };
            let south=(b*rng.range(0.42,1.)*(1.+slope)).clamp(if held{17.}else{11.},b);
            banks.push((north,south))
        }
        for i in 0..cuts.len()-1{
            let (l,r)=(cuts[i],cuts[i+1]);
            let (a,b)=banks[i];let (c,d)=banks[i+1];
            let q=[pt(l,-a),pt(r,-c),pt(r,d),pt(l,b)].map(|p|p.turn(axis));
            // When a corner of the deed cuts across the reservation the
            // true front is still its chord. Reserve just the bounding box.
            let mut lo=q[0];let mut hi=lo;
            for p in &q{lo.x=lo.x.min(p.x);lo.z=lo.z.min(p.z);hi.x=hi.x.max(p.x);hi.z=hi.z.max(p.z)}
            self.paving.push(q);
            self.yard.push(Rect{c:lo.add(hi).mul(0.5),u:(hi.x-lo.x)/2.,v:(hi.z-lo.z)/2.});
        }
        if held{
            let depth=(setback+11.).clamp(27.,44.);
            let centre=pt(0.,depth/2.-setback).turn(axis);
            let size=pt(half,depth/2.).turn(axis);
            let down=if rng.f()<0.35+self.history.cut*0.6{1+(rng.f()*1.36) as i32}else{0};
            let up=if down>0 && rng.f()<0.39{0}else{1+(rng.f()*2.75) as i32};
            self.garage=Some(Garage{site:Rect{c:centre,u:size.x.abs(),v:size.z.abs()},axis,
                half,depth,up,down,way:mix(self.key^0xc435)%13==0});
        }else if v>54. && u>44. && rng.f()<0.34{
            let w=rng.range(8.,15.);
            if cuts.iter().zip(&banks).filter(|(x,_)|x.abs()<w+34.).all(|(_,p)|p.0.min(p.1)>18.){
                self.island=Some(Rect{c:pt(0.,0.),u:w,v:10.});
            }
        }
    }
    // The old apron was raised above the drain. Fit its retaining
    // walls between both chords, leaving a walk beside the shopfronts.
    pub fn terrace(&self,i:usize)->Option<(Rect,u32,f32)>{
        let k=mix(self.key^i as u32^0x7583);
        if k%100>20+(self.history.cut*42.) as u32{return None}
        let q=self.paving[i];
        let axis=if q[0].x==q[3].x{0}else{1};
        let [a,b,c,d]=q.map(|p|p.turn(4-axis));
        let l=a.z.max(b.z)+5.4;
        let r=c.z.min(d.z)-5.4;
        let w=((b.x-a.x)*0.5-2.1).min(10.);
        if w<5.4 || r-l<27.{return None}
        let h=((r-l)*0.5).min(32.);
        let size=pt(w,h).turn(axis);
        let site=Rect{c:pt((a.x+b.x)*0.5,l+h).turn(axis),u:size.x.abs(),v:size.z.abs()};
        if self.island.is_some_and(|g|g.hits(site,3.)) ||
           self.garage.is_some_and(|g|g.site.hits(site,2.)){return None}
        Some((site,axis+2*((k>>8)&1),0.52+0.86*self.history.cut))
    }
    pub fn fronts(&self)->Vec<(P,P)>{
        let mut result=vec![];
        for (i,q) in self.paving.iter().enumerate(){
            result.extend([(q[0],q[1]),(q[2],q[3])]);
            if i==0{result.push((q[3],q[0]))}
            if i+1==self.paving.len(){result.push((q[1],q[2]))}
        }
        if let Some(r)=self.island{result.extend(edges(&r.corners()).map(|(a,b)|(b,a)))}
        result
    }
}
fn reserve(k:u32)->f32{
    if k%31==0{224.+(mix(k)%185) as f32}else{0.}
}
// The older, better financed deeds extinguish claims inside their basin.
// The surviving deeds divide land by distance. Both sides compute identical
// common edges from relative coordinates, even kilometres from the origin.
pub fn survey(seed:u32,x:i64,z:i64,r:i64)->Vec<Campus>{
    let mut all=deeds(seed,x,z,r+2520);
    let keep:Vec<_>=all.iter().copied().filter(|s|reserve(s.key)>0.).collect();
    all.retain(|a|reserve(a.key)>0. || !keep.iter().any(|b|a.delta(*b).len()<reserve(b.key)));
    let mut out=vec![];
    for &a in &all{
        let dx=(a.x-x) as f32;let dz=(a.z-z) as f32;
        let far=(dx.abs().max(dz.abs())-r as f32).max(0.);
        if far>692.{continue}
        let mut hull=Rect{c:pt(0.,0.),u:700.,v:700.}.corners().to_vec();
        let mut radius=1000.;
        let mut influence=[0f32;5];let mut total=0.;
        for b in &all{
            let n=b.delta(a);let rr=n.dot(n);
            if rr<1400.*1400. && rr<radius*radius*4. && rr>0.{
                hull=clip(&hull,n,rr*0.5);
                radius=hull.iter().map(|p|p.dot(*p)).fold(0.,f32::max).sqrt();
                if radius<far{break}
            }
            if rr<560.*560.{
                let w=(1.-rr/(560.*560.)).powi(5);
                let mut rng=Draw(b.key);
                for v in &mut influence{*v+=rng.f()*w}
                total+=w;
            }
        }
        if radius<far || hull.len()<3{continue}
        let here=Rect{c:pt(-dx,-dz),u:r as f32,v:r as f32};
        if [pt(1.,0.),pt(-1.,0.),pt(0.,1.),pt(0.,-1.)].iter().any(|n|hull.iter().all(|p|p.sub(here.c).dot(*n)>here.u)){continue}
        let mut rng=Draw(a.key^0x792c);
        let [age,means,damage,tide,cut]=influence.map(|v|(0.5+(v/total-0.5)*2.73).clamp(0.02,0.98));
        let conversion=(age*rng.range(0.5,1.5)).min(1.);
        let history=History{age,means,wear:(age*damage+0.28*(1.-means)).min(1.),tide,cut,
            grid:rng.range(4.6,7.1)+means*3.6-conversion*1.43,patron:rng.key(),conversion,
            roof:5.8+means*4.1+rng.range(0.,3.2)};
        let mut s=Campus{key:a.key,x:a.x,z:a.z,history,hull,paving:vec![],garage:None,yard:vec![],island:None,wings:vec![]};
        s.court(reserve(a.key));
        out.push(s)
    }
    out
}
impl Campus{
    // Parcels grow from a pressure vessel or a group of receiving benches.
    // An existing wall can force the owner to turn, shorten or divide the
    // vessel. Never spend the last clear strip around a claim.
    pub fn develop(&mut self){
        if !self.wings.is_empty(){return}
        let h=self.history;
        let mut rng=Draw(self.key^h.patron);
        let area=edges(&self.hull).map(|(a,b)|a.cross(b)).sum::<f32>()*0.5
            -self.yard.iter().map(|r|4.*r.u*r.v).sum::<f32>();
        let mut lo=pt(0.,0.);let mut hi=lo;
        for p in &self.hull{lo.x=lo.x.min(p.x);lo.z=lo.z.min(p.z);hi.x=hi.x.max(p.x);hi.z=hi.z.max(p.z)}
        let rounds=(area/470.).clamp(9.,410.) as usize;
        let mut ground=0.;
        for it in 0..rounds{
            let key=rng.key();let mut g=Draw(key);
            let age=(h.age+g.range(-0.53,0.36)-0.19*ground).clamp(0.,1.);
            let light=(h.means*0.36+0.72*g.f()-h.wear*0.21).clamp(0.,1.);
            let load=(0.14+g.f()*0.57+h.tide*0.36).min(1.);
            let mut isolation=g.f().powf(1.4)+h.cut*0.1;
            let bench=g.f().powi(2);
            let span=h.grid*g.range(0.8,1.29);
            let demand=(1.-it as f32/rounds as f32).powi(2);
            let mut u=7.4+(1.+h.means)*demand*g.range(11.,25.)+g.range(0.,6.);
            let mut v=6.4+demand*g.range(5.,22.)+g.range(0.,5.);
            if isolation>0.71{u=u.max(20.2);v=v.max(12.6)}
            let mut best=None;let mut score=-1e8;
            let orient=g.key()%4;
            for attempt in 0..42{
                let c=if attempt==0 && self.yard.is_empty(){pt(0.,0.)}
                    else{pt(rng.range(lo.x,hi.x),rng.range(lo.z,hi.z))};
                let q=(orient+if attempt%3==0{1}else{0})%4;
                let size=pt(u,v).turn(q);
                let r=Rect{c,u:size.x.abs(),v:size.z.abs()};
                if !self.contains(r,5.6) || self.yard.iter().any(|b|b.hits(r,5.4)) || self.wings.iter().any(|w|w.site.hits(r,3.9)){continue}
                let slope=c.dot(pt(h.tide-0.5,h.cut-0.5));
                let value= -c.len()*demand+slope*(isolation-light)+rng.range(0.,10.);
                if value>score{score=value;best=Some((r,q))}
            }
            let Some((site,axis))=best else{continue};
            let mut way=None;
            if u>14. && v>12. && key%117==0{
                way=Some(match mix(key)%9{
                    0|1=>Way::Limestone,2|3=>Way::Wash,4=>Way::Baths,5=>Way::Stage,6=>Way::Tube,_=>Way::Dock});
                isolation=0.;
            }
            let access=3.45+g.f()*(u*0.32);
            let apron=(2.3+bench*6.1+light*3.).min(v*0.63);
            let depth=((2.*v-apron-4.1).min(7.2+9.1*load)).max(2.2);
            let deck=3.57+load*0.97;
            let mut levels=(((load*0.93+g.f())*h.means.sqrt()*2.3).floor() as u32).min(4);
            let works=isolation>0.71 && u>=19.5 && v>=12.;
            let stage=bench>0.78 && v>13. && u>10.5 && !works;
            let mut radius=0.;
            let mut panes=vec![];
            let mut slide=false;
            if way.is_some() || stage || works{levels=0}
            else if u.min(v)>9.7 && g.f()+load*0.65>0.93{
                radius=((u.min(v)-6.5)*g.range(0.49,0.94)).max(2.).min(10.).floor();
            }else if u>=10. && depth>=6. && g.f()<0.78{
                let mut rest=2.*u-12.;
                slide=rest>17. && depth>8. && key%61==0;
                while rest>0.{
                    let w=if slide || rest<8. || g.f()<load*0.68 {rest}
                        else{g.range(2.1,span*1.67).min(rest-2.1)};
                    panes.push(w);rest-=w;
                }
                levels=1;
            }else if u<10. || v<12.{levels=0}
            let cut=if v>13. && u>11. && levels==0 && way.is_none() && !stage && !works && radius==0. && h.cut+g.f()>1.02{3.42}else{0.};
            let roof=(deck*levels as f32+4.6+light*2.7).max(if stage{9.1}else if works{6.8}else{radius+3.4}).max(if slide{12.}else{0.});
            let wing=Wing{key,site,axis,width:2.*u,front:v,roof,deck,old:age>0.54,levels,radius,panes,depth,apron,
                access,span,bow:g.range(-0.7,1.)*(1.-age),load,light,age,bench,isolation,cut,way,slide};
            self.wings.push(wing);
            ground+=4.*u*v/area;
        }
    }
}

// These are stretches of inherited structure left between the new
// excavations. Openings are cut after the new visitor route is known.
#[derive(Clone,Copy)]
pub struct Rib{pub a:P,pub b:P,pub retained:f32}
impl Campus{
    pub fn ribs(&self)->Vec<Rib>{
        let mut ribs=vec![];
        let h=self.history;
        let angle=(h.patron%6143) as f32*0.001;
        let extent=self.extent();
        for q in 0..2{
            let e=pt(angle.cos(),angle.sin()).turn(q);
            let n=pt(-e.z,e.x);
            let step=h.grid*(if q==0{2.2+h.conversion}else{3.5+h.tide*2.});
            let count=(extent/step).ceil() as i32;
            for j in -count..=count{
                let mut rng=Draw(mix(h.patron^(j as u32).rotate_left(11).wrapping_add(q)));
                let height=(j as f32+rng.f()*0.46)*step;
                // Inset perpendicular to each boundary. Shortening along a
                // shallow crossing instead would leave a pier in the doorway.
                let mut lo=-extent;let mut hi=extent;
                for (a,b) in edges(&self.hull){
                    let d=b.sub(a);
                    let inset=3.66*d.len()-d.cross(n.mul(height).sub(a));
                    let rate=d.cross(e);
                    if rate.abs()<0.00001{
                        if inset>0.{hi=-extent}
                    }else if rate>0.{lo=lo.max(inset/rate)}
                    else{hi=hi.min(inset/rate)}
                }
                if hi<=lo{continue}
                let mut runs=vec![(lo,hi)];
                for r in self.yard.iter().chain(self.wings.iter().map(|w|&w.site)){
                    let d=r.c.sub(n.mul(height));
                    let mut lo=-9999f32;let mut hi=9999f32;
                    for (p,v,w) in [(d.x,e.x,r.u),(d.z,e.z,r.v)]{
                        if v.abs()<1e-6{if p.abs()>w+2.6{lo=99999.};continue}
                        lo=lo.max(p/v-(w+2.6)/v.abs());
                        hi=hi.min(p/v+(w+2.6)/v.abs());
                    }
                    if lo>=hi{continue}
                    let mut next=vec![];
                    for (a,b) in runs{
                        if a<lo{next.push((a,b.min(lo)))}
                        if b>hi{next.push((a.max(hi),b))}
                    }
                    runs=next
                }
                for (x,y) in runs{
                    if y-x<5.2{continue}
                    let retained=rng.f()*h.conversion+0.38*rng.f();
                    ribs.push(Rib{a:e.mul(x).add(n.mul(height)),b:e.mul(y).add(n.mul(height)),retained})
                }
            }
        }
        ribs
    }
}
impl Wing{
    pub fn lagoon(&self)->bool{
        !self.bank() && self.radius==0. && !self.works() && !self.stage() && self.way.is_none() &&
        self.width>=16. && (self.bow+self.light>0.37 || self.cut>0.)
    }
    pub fn rim(&self,t:f32)->(f32,f32){
        let x=(self.width*0.5-if self.levels==0{4.1}else{5.1}).max(1.);
        let phase=std::f32::consts::PI*t;
        let bend=self.bow*(phase*(1.+self.load)).sin();
        let half=x*(0.52+0.19*(phase*2.).cos()+0.15*(phase*3.+self.age).sin()).clamp(0.25,0.76);
        (x*0.235*bend,half)
    }
    pub fn reach(&self)->f32{self.front-if self.levels==0{4.6}else{6.2}}
    pub fn crown(&self,x:f32)->f32{
        let x=x.clamp(-1.,1.);
        let crown=(1.-x*x).max(0.);
        let teeth=(1.-(x*self.width/self.span).fract().abs()*2.).abs();
        let rib=self.bow.abs();
        self.roof+0.19+self.width.min(46.)*0.091*(rib*crown.sqrt()+(1.-rib)*teeth*self.load)
    }
    pub fn partition(&self,side:u32)->f32{
        let n=mix(self.key^side.wrapping_mul(0x1493acdf)) as f32/4294967296.;
        if self.works() || self.stage(){0.93}
        else{(n*0.5+self.isolation*0.55+self.age*0.35-self.light*0.31).clamp(0.,1.)}
    }
}

// A window that needs dark adaptation borrows floor from its apron.
// Project the jambs out into the room until the sight lines clear the
// neighbouring opening. Keeping some returns short makes cross-aisles.
impl Wing {
    pub fn returns(&self)->Vec<(P,P,f32)>{
        let mut out=Vec::new();
        let clear=self.front-self.depth/2.;
        if !self.bank() || clear<6.8{return out}
        let mut x=6.-self.width/2.;
        for (i,&span) in self.panes.iter().enumerate(){
            let entropy=mix(self.key.wrapping_add(i as u32));
            let dir=if entropy&1==0{1.}else{-1.};
            let reach=(clear-3.4).min(self.apron+self.access);
            let length=reach*((1.-self.light)*0.62+0.38*((entropy>>8) as f32/16777216.));
            let height=(self.deck+0.73).min(0.85+4.7*(1.-self.light)+0.56*dir);
            let x0=if i==0{x-0.1}else{x};
            if length>=2.1 && (i==0 || self.panes[i-1].min(span)>4.8){
                let sweep=(length*0.36).min(span*0.27).min(2.9);
                let curve=|t:f32|pt(x0+dir*sweep*t*t,self.depth/2.+0.04+length*t);
                let n=if self.age>0.6{1}else{(length*0.82).ceil() as u32};
                for j in 0..n{
                    out.push((curve(j as f32/n as f32),curve((j+1) as f32/n as f32),height))
                }
            }
            x+=span;
        }
        out
    }
}

impl Wing {
    // Additional wet trains need their own isolation rooms. Reception and
    // the loading bollards share a centre line, even in the widest depots.
    pub fn trains(&self)->u32{
        let demand=self.width/(7.7+(1.-self.load)*4.6);
        (((demand.floor() as u32).saturating_sub(5))/2).min(3)
    }
    pub fn loading(&self)->f32{
        self.width/(5+2*self.trains()) as f32*1.25
    }
}
