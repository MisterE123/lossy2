//! Pure substrate, then drainage and deposition. Neither the survey nor a
//! building can change the substrate. All sample addresses are permanent.
use crate::far::{Body,Ground,Plan,Sample,Surface,PITCH};
use glam::{DVec2,DVec3,Vec3,dvec2,vec3};

#[derive(Clone, Copy)]
pub struct Desert(pub u32);
fn hash(seed:u32,x:i64,z:i64)->u32 {
    let mut v=(x as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ (z as u64).wrapping_mul(0xd1b54a32d192ed03) ^ seed as u64;
    v=(v^(v>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    v=(v^(v>>27)).wrapping_mul(0x94d049bb133111eb);
    (v^(v>>31)) as u32
}
fn smooth(a:f64,b:f64,x:f64)->f64 {
    let t=((x-a)/(b-a)).clamp(0.,1.);
    t*t*(3.-2.*t)
}
fn field(seed:u32,p:DVec2)->f64 {
    let k=p.floor().as_i64vec2();
    let f=p-k.as_dvec2();
    let t=f*f*(3.-2.*f);
    let row=|z| {
        let a=hash(seed,k.x,z) as f64;
        a+(hash(seed,k.x+1,z) as f64-a)*t.x
    };
    let a=row(k.y);
    (a+(row(k.y+1)-a)*t.y)*(2./u32::MAX as f64)-1.
}

// Distance in metres to the nearest polygon boundary. The field on both
// sides of a rim uses the same two cell owners.
fn crust(seed:u32,p:DVec2)->f64 {
    let p=p/1.52;
    let k=p.floor().as_i64vec2();
    let mut a=10.;
    let mut b=10.;
    for z in k.y-1..=k.y+1 {for x in k.x-1..=k.x+1 {
        let h=hash(seed,x,z);
        let q=dvec2(x as f64,z as f64)+0.17+dvec2((h&65535) as f64,(h>>16) as f64)*(0.66/65536.);
        let r=p.distance_squared(q);
        if r<a {b=a;a=r;} else if r<b {b=r;}
    }}
    (b.sqrt()-a.sqrt())*0.76
}

pub struct Land {
    pub h:f64, pub bed:f64, pub sand:f64, pub salt:f64, pub rock:f64,
    pub cut:f64, pub wash:f64, pub variance:f64, pub cliff:f64, pub rim:f64,
}
impl Desert {
    pub fn ground(self,at:DVec2)->Ground {
        let s=self.land(at,PITCH);
        let e=0.045;
        let slope=|dir|self.floor(at-dir*e)-self.floor(at+dir*e);
        Ground{height:s.h,normal:DVec3::new(slope(DVec2::X),2.*e,slope(DVec2::Y)).normalize(),
               rock:s.bed,sand:s.sand}
    }
    pub fn land(self,p:DVec2,d:f64)->Land {
        let n=|id,scale:f64| field(self.0^id,p/scale);
        let band=|w:f64| smooth(0.52,0.12,d/w);
        let fold=n(71,4600.)*148.+n(42,1750.)*59.+n(47,820.)*11.;
        let tilted=dvec2(p.x*0.78+p.y*0.62,p.y*0.78-p.x*0.62);
        let spur=|i,scale|1.-field(self.0^i,tilted/dvec2(scale,scale*0.42)).abs();
        let basement=fold+smooth(22.,110.,fold)*(spur(210,1300.)*88.+spur(211,460.)*35.*band(460.)+spur(212,130.)*10.*band(130.));
        let uplift=smooth(-12.,65.,basement);
        let hard=0.5+0.5*n(82,610.);
        let bedding=basement+uplift*(102.+hard*46.);
        // A trunk cuts down across dipping beds. Side washes grade into it.
        // Sparse level sets of the folded drainage divide give each gorge
        // a distinct width and spacing, including tributary junctions.
        let warp=n(51,870.)*390.+n(52,256.)*83.+n(53,61.)*16.;
        let axis=p.x*0.925+p.y*0.38+warp+460.*n(67,2200.);
        let across=(axis+1160.).rem_euclid(2320.)-1160.;
        let trib=p.y+0.61*across.abs()+warp*0.45+245.*n(57,580.);
        let branch=(trib+457.).rem_euclid(914.)-457.;
        let channel=across.abs().min(branch.abs()+0.022*across.abs());
        let wash=(1.-smooth(1.,12.+d,channel))*(1.-uplift);
        let joints=if d<14. {n(59,29.)*8.+n(69,9.)*2.1+n(96,3.4)*0.65} else {0.};
        let wall=across.abs()-68.-31.*n(54,310.)+joints;
        let side=branch.abs()-19.-10.*n(62,173.)+0.62*joints;
        let canyon=|a:f64| {
            let cap=1.-smooth(-4.-d*0.65,3.+d*0.65,a);
            let talus=1.-smooth(-69.-d,7.+d,a);
            0.67*cap+0.27*talus+0.06*(1.-smooth(0.,110.+d,a))
        };
        let cut=canyon(wall).max(canyon(side)*smooth(940.,50.,across.abs())*0.84)*uplift;
        let cliff=(1.-smooth(1.,10.+d,wall.abs().min(side.abs())))*uplift;
        let incision=cut*(96.+hard*62.);
        let bank=(1.-smooth(2.+n(87,47.),6.+d,channel))*(1.-uplift);
        let raw=bedding-incision-(2.1+0.7*n(88,257.))*wash-2.6*bank;
        // Resistance changes across strata. Angular fragments accumulate below.
        let layer=raw+2.3*n(61,360.);
        let ledge=if cliff>0. && d<5. {
            (field(self.0^27,dvec2(layer/6.,0.5))*1.1+field(self.0^37,dvec2(layer/1.8,0.5))*0.33)*band(10.)*cliff
        } else {0.};
        let bed=raw+ledge;
        let floor=-50.+n(63,3900.)*4.;
        let fill=(floor-bed).max(0.);
        let salt=smooth(0.,4.,fill);
        let plain=bed+fill;
        let supply=smooth(-0.23,0.37,n(91,1930.)+0.37*n(94,635.))*(1.-uplift)*(1.-salt)*(1.-wash);
        let w=p.dot(dvec2(0.87,0.493));
        let along=p.dot(dvec2(-0.493,0.87));
        let mut sand=0.;
        let mut variance=0.;
        if supply>0. {
            // Broken, overlapping fronts. The lee face runs down at tan(33°).
            // A front ends where the available sand no longer reaches it.
            let u=w+108.*n(100,610.)+46.*n(101,267.)+12.*n(102,117.);
            for (i,period) in [(0u32,226.),(1,83.)] {
                let a=band(period);
                let q=if i==0 {u} else {w*0.86+along*0.39+80.*n(116,365.)+18.*n(117,85.)};
                let id=(q/period).floor();
                let v=along/period;
                let mut bank:f64=0.;
                for j in [id-1.,id,id+1.,id+2.] {
                    let g=|key|field(self.0^(key+i*17),dvec2(j+0.25,v));
                    let crest=period*(j+0.21*g(110)+0.047*field(self.0^128,dvec2(j,v*3.1)));
                    let height=period*if i==0 {0.135} else {0.062}*(0.85+0.44*g(111))*supply;
                    let x=q-crest;
                    if x < -period*0.8 || x > period*0.40 {continue;}
                    let width=d*0.8+0.055;
                    let lee=0.65*0.5*(x+(x*x+width*width).sqrt());
                    let stoss=smooth(0.,period*0.79,(-x).max(0.));
                    bank=bank.max((height*(1.-stoss)-lee).max(0.));
                }
                let mean=period*if i==0 {0.049} else {0.019};
                sand+=a*bank+(1.-a)*mean*supply;
                variance+=(1.-a*a)*if i==0 {0.056} else {0.012};
            }
            sand+=0.18*supply;
        }
        let cover=smooth(0.,0.30,sand);
        let rock=(1.-cover)*(1.-salt);
        let mut h=plain+sand;
        if d<10. && rock>0. {
            h+=rock*((0.32+uplift*1.12)*n(64,21.)*band(21.)+(0.085+0.27*cut)*n(65,3.5)*band(3.5)+0.021*n(66,0.61)*band(0.61));
        }
        let mut rim=0.;
        if salt>0. && d<0.8 {
            let e=crust(self.0^46,p+0.045*dvec2(n(23,0.38),n(24,0.42)));
            rim=(1.-smooth(0.,0.062+d,e))*band(1.52);
            h+=salt*(0.041*rim*(1.+0.42*n(29,0.14))+0.006*n(34,0.25)*band(0.25));
        }
        variance=rock*0.038+salt*0.006+cover*(0.006+variance);
        Land{h,bed:bed+(h-plain-sand)*(1.-salt),sand,salt,rock,cut,wash,variance,cliff,rim}
    }
    // Search for a level, dry, gravel approach. Only the planner uses this.
    pub fn camp(self)->DVec2 {
        let mut best=(f64::INFINITY,DVec2::ZERO);
        for i in 0..512 {
            let p=random_at(self.0^713,i);
            let a=self.land(p,PITCH);
            if a.rock<0.95 || a.cut>0.05 || a.wash>0.1 {continue;}
            let mut score=a.h.abs()*0.002;
            for z in [-75.,-20.,0.,20.,75.] {for x in [-12.,12.] {
                score+=(self.floor(p+dvec2(x,z))-a.h).abs();
            }}
            if score<best.0 {best=(score,p);}
        }
        best.1
    }
}
impl Surface for Desert {
    fn floor(&self,p:DVec2)->f64 {self.land(p,PITCH).h}
    fn weather(&self,seconds:f64)->(f32,f32) {
        let sun=if self.0%3==0 {0.26} else {(0.22+seconds*std::f64::consts::TAU/86400.).sin() as f32*1.25};
        let wind=if self.0%4==0 {0.} else {0.69+0.24*(seconds*0.24).sin() as f32};
        (sun,wind)
    }
    fn material(&self)->&'static str {"desert.wgsl"}
    fn sites(&self)->Vec<(&'static str,DVec2)> {survey(*self)}
    fn sample(&self,p:DVec2,d:f64)->Sample {
        let l=self.land(p,d);
        let key=hash(self.0,(p.x*32.) as i64,(p.y*32.) as i64);
        let gravel=(0.69+0.15*field(self.0^200,p/112.)-0.10*l.cut+0.16*l.wash)*(1.-0.11*field(self.0^65,p/13.));
        let tint=|sand,rock,salt| {
            let a:f64=sand*(1.-l.rock-l.salt)+rock*gravel*l.rock+salt*(1.-0.18*l.rim)*l.salt;
            (255.*a.max(0.).sqrt()).round() as u8
        };
        Sample{height:l.h as f32,pigment:[tint(0.51,0.30,0.68),tint(0.266,0.168,0.632),tint(0.129,0.10,0.552), (255.*l.rock) as u8],
            slope_variance:l.variance as f32,key:(key&65535)|((l.salt*255.) as u32)<<16|((l.cliff*255.) as u32)<<24}
    }
    fn plan(&self)->Plan {
        let mut plan=Plan::default();
        plan.works.push(self.entrance());
        let base=self.camp();
        plan.road=Some((base+dvec2(0.,-1560.),base+dvec2(0.,1420.),3.1));
        for (i,x) in [-10.,11.,-12.].into_iter().enumerate(){
            let at=base+dvec2(x,(i as f64-1.)*22.);
            if i==1 {plan.focus=Some(at);}
            let y=self.floor(at);
            let facing=-x.signum();
            let stone=vec3(0.31,0.235,0.16)*(0.85+i as f32*0.09);
            let mut put=|dx:f64,z:f64,b:f64,size:Vec3,c:Vec3| {
                let p=at+dvec2(dx*facing,z);
                plan.place(self,p,y+b-self.floor(p),size,0.,c,2);
            };
            put(0.,0.,-1.5,vec3(3.2,2.42,4.4),stone);
            put(0.,0.,3.3,vec3(3.47,0.16,4.65),stone*0.55);
            put(3.22,-1.4,0.,vec3(0.04,1.12,0.62),stone*0.12);
            put(3.22,1.8,1.15,vec3(0.06,0.52,1.02),stone*0.075);
            put(0.,4.42,1.25,vec3(1.35,0.45,0.06),stone*0.08);
            put(1.2,-2.,3.6,vec3(0.46,0.63,0.47),stone*0.47);
            put(1.2,-2.,4.85,vec3(0.56,0.086,0.57),stone*0.36);
        }
        plan
    }
    fn scatter(&self,at:DVec2,out:&mut Vec<Body>){
        let centre=self.land(at+4.,0.15);
        if centre.rock<0.01 && centre.salt+smooth(1.,3.,centre.sand)>0.99 {return;}
        let mut rng=crate::plan::Rng::new(&[hash(self.0^19,at.x as i64,at.y as i64)]);
        let mut rnd=||rng.f() as f64;
        for _ in 0..420 {
            let p=at+8.*dvec2(rnd(),rnd());
            let a=self.land(p,PITCH);
            let scree=a.cut*(1.-a.cliff);
            if rnd()>a.rock*(0.55+0.28*field(self.0^690,p/3.)+scree) {continue;}
            let r=0.018+(0.122+0.66*scree)*rnd().powi(5);
            let half=vec3(r as f32,(r*(0.31+0.48*rnd())) as f32,(r*(0.51+0.53*rnd())) as f32);
            let g=(0.24+0.80*rnd()) as f32;
            out.push(Body{centre:DVec3::new(p.x,a.h+0.11*r,p.y),half,yaw:(rnd()*6.28) as f32,pigment:vec3(0.27,0.166,0.105)*g,kind:1});
        }
        // Joint-bounded, upright blocks protrude from the exposed section.
        if centre.cut>0.01 || centre.cliff>0. {for _ in 0..24 {
            let p=at+8.*dvec2(rnd(),rnd());
            let a=self.land(p,PITCH);
            if a.cliff<0.25 || a.cut<0.21 || self.ground(p).normal.y>0.32 {continue;}
            let thickness=(1.25+3.4*rnd()) as f32;
            out.push(Body{centre:DVec3::new(p.x,a.h-thickness as f64*0.32,p.y),
                half:vec3((0.72+rnd()) as f32,thickness,(1.1+rnd()) as f32),yaw:0.34+0.11*rnd() as f32,
                pigment:vec3(0.234,0.139,0.084)*(0.63+0.53*rnd() as f32),kind:3});
        }}
    }
}

fn random_at(seed:u32,i:i64)->DVec2 {
    let unit=|k| hash(seed,i,k) as f64/u32::MAX as f64;
    (dvec2(unit(3),unit(9))-0.5)*32000.
}

// First qualifying draw for each landform. No rankings or view-specific geometry.
pub fn survey(d:Desert)->Vec<(&'static str,DVec2)> {
    let mut sites=vec![];
    for i in 0..50000 {
        let p=random_at(d.0^803,i);
        let a=d.land(p,PITCH);
        let b=d.land(p-DVec2::Y*56.,0.25);
        let name=if a.sand>13. && b.h<a.h-7. {"crest"}
            else if a.salt>0.95 {"salt"}
            else if a.rock>0.97 && a.h-b.h>40. && a.cut<0.15 && d.ground(p).normal.y>0.85 {"edge"}
            else if a.wash>0.8 && a.rock>0.95 {"channel"}
            else if a.sand>0.25 && a.sand<4. && b.sand>12. {"hollow"}
            else if a.rock>0.95 && a.h<20. && a.cut<0.03 {"plain"} else {continue};
        if !sites.iter().any(|&(n,_)|n==name) {
            let mut spot=p;
            if name=="edge" {
                // Walk up to the first break of slope on this draw.
                for k in 1..=224 {
                    let q=p-DVec2::Y*(0.25*k as f64);
                    if d.land(q,PITCH).cut>0.18 || d.ground(q).normal.y<0.64 {break;}
                    spot=q;
                }
            }
            sites.push((name,spot));
        }
        if sites.len()==6 {break;}
    }
    sites.sort_by_key(|s|s.0);
    sites.push(("works",d.camp()+dvec2(0.,42.)));
    sites
}
impl Desert {
    pub fn entrance(self)->crate::threshold::Work {
        let mut lip=DVec2::ZERO;
        for i in 0..50000 {
            let q=random_at(self.0^6191,i);
            if [4.,0.,-12.,-29.].iter().all(|&z|self.land(q+dvec2(0.,z),0.25).salt>0.99) {lip=q; break;}
        }
        let y=self.floor(lip);
        crate::threshold::Work::ramp(DVec3::new(lip.x,y,lip.y),1.54,8.4,3.54,20.)
    }
    pub fn footing(self,p:Vec3,plan:&Plan)->crate::sound::Ground {
        use crate::sound::Ground as G;
        if plan.works.iter().any(|w|w.near(p.as_dvec3(),0.16)){return G::Concrete;}
        let l=self.land(dvec2(p.x as f64,p.z as f64),PITCH);
        if l.salt>0.6 {G::Gravel} else if l.sand>0.04 {G::Sand} else {G::Rock}
    }
    pub fn slip(self,p:Vec3)->Vec3 {
        let at=dvec2(p.x as f64,p.z as f64);
        let g=self.ground(at);
        if g.sand<0.11 || (g.height-p.y as f64).abs()>0.32 {return Vec3::ZERO;}
        let downhill=vec3(g.normal.x as f32,0.,g.normal.z as f32);
        downhill.normalize_or_zero()*smooth(0.44,0.65,downhill.length() as f64) as f32*3.25
    }
}

pub struct Level;
impl super::Scene for Level {
    fn id(&self)->&'static str {"desert"}
    fn title(&self)->&'static str {"The Salt Road"}
    fn shader(&self)->&'static str {"threshold.wgsl"}
    fn env(&self)->super::Env {super::Env{solid:false,fog_density:0.000105,..Default::default()}}
    fn spawn(&self,seed:u32)->(Vec3,f32) {
        let d=Desert(seed);
        let q=d.entrance().lip+DVec3::Z*5.;
        (vec3(q.x as f32,d.floor(dvec2(q.x,q.z)) as f32+1.65,q.z as f32),0.)
    }
    fn plan(&self,seed:u32,_a:&crate::plan::Aabb,out:&mut crate::plan::Plan){
        let w=Desert(seed).entrance();
        if w.near(((_a.lo+_a.hi)*0.5).as_dvec3(),80.) {w.publish(out);}
    }
    fn views(&self,seed:u32)->Vec<(String,Vec3,f32,f32)> {
        let d=Desert(seed);
        let mut v=vec![("Salt ramp".into(),self.spawn(seed).0,0.,-0.33)];
        let below=d.entrance().foot(10.)+DVec3::Y*1.65;
        v.push(("Below the salt".into(),below.as_vec3(),std::f32::consts::PI,0.25));
        v.extend(survey(d).into_iter().map(|(name,p)|(name.into(),vec3(p.x as f32,d.floor(p) as f32+1.65,p.y as f32),0.,-0.22)));
        v
    }
}

#[test] fn terrain_and_planner_agree() {
    for seed in [7,319,83051] {
        let d=Desert(seed);
        let sites=survey(d);
        assert_eq!(sites.len(),7,"{seed} {sites:?}");
        for (_,p) in sites {
            let a=d.ground(p);
            assert_eq!(a.height as f32,d.sample(p,PITCH).height);
            assert!(a.normal.is_normalized() && a.sand>=0. && a.rock<=a.height+1e-6);
        }
    }
}
