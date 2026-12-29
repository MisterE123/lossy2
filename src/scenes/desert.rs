//! Development surface. Lengths in metres. The rock, wash and drift thicknesses
//! are evaluated directly at the requested scale, including at negative addresses.
use crate::far::{Sample,Surface};
use glam::DVec2;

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
fn drift(phase:f64)->f64 {
    let f=phase.rem_euclid(1.);
    // Long stoss slope, short avalanche face. Round only the trough.
    let u=(f/0.73).min((1.-f)/0.27);
    u*u*(1.7-0.7*u)
}

#[derive(Debug)]
pub struct Land { pub h:f64, pub sand:f64, pub salt:f64, pub rock:f64, pub cut:f64, pub variance:f64 }
impl Desert {
    pub fn land(self,p:DVec2,d:f64)->Land {
        let n=|id,scale:f64| field(self.0^id,p/scale);
        let band=|w:f64| smooth(0.48,0.13,d/w);
        let basement= n(71,4600.)*146.+n(42,1750.)*58.;
        let uplift=smooth(-18.,72.,basement);
        let hard=0.5+0.5*n(82,610.);
        let bedding=basement+uplift*(104.+hard*42.);
        // Tributaries converge on the trunk as their distance to it shrinks.
        let warp=n(51,710.)*201.+n(52,230.)*49.+n(53,65.)*12.;
        let across=(p.x+0.31*p.y+warp+1000.).rem_euclid(2300.)-1150.;
        let branch=(p.y+0.58*across.abs()+warp*0.35).rem_euclid(790.)-395.;
        let wall=across.abs()-37.-22.*n(54,310.);
        let throat=branch.abs()-7.;
        let erode=|s:f64,w:f64| 1.-smooth(-d*0.45,w+d*0.55,s);
        let trunk=0.62*erode(wall,41.+(1.-hard)*80.)+0.38*erode(wall,192.);
        let side=erode(throat,57.)*smooth(875.,65.,across.abs())*0.79;
        let cut=trunk.max(side)*uplift;
        let bed=bedding-cut*(118.+hard*42.);
        // Hard beds stand proud in the section exposed by incision.
        let ledge=if d<6. { (bed*0.49+n(61,280.)).sin()*1.45*band(13.)*cut*(1.-cut)*3. } else {0.};
        let floor=-50.+n(63,3900.)*4.;
        let fill=(floor-bed).max(0.);
        let salt=smooth(0.,5.,fill);
        let plain=bed+fill+ledge;
        let supply=smooth(-0.22,0.39,n(91,1930.)+0.34*n(94,635.))*(1.-uplift)*(1.-salt);
        let wind=p.x*0.87+p.y*0.493;
        let bend=82.*n(100,410.)+29.*n(101,163.)+7.*n(102,75.);
        let phase=(wind+bend)/181.;
        let large=band(181.);
        let small=band(47.);
        let mut sand=supply*(3.+24.*(0.45+large*(drift(phase)-0.45)));
        if small>0. { sand+=supply*small*3.9*(drift((wind+bend*0.68+n(103,72.)*11.)/47.)-0.45); }
        let cover=smooth(0.,0.35,sand);
        let rock=(1.-cover)*(1.-salt);
        let mut h=plain+sand;
        if d<8. { h+=rock*(0.55+uplift*1.8)*n(64,17.)*band(17.); }
        if d<1. { h+=rock*0.095*n(65,2.4)*band(2.4); }
        let ripple=band(0.19);
        if ripple>0. && cover>0. {
            h+=0.007*cover*ripple*(drift((wind+0.048*n(104,0.59)+0.15*n(105,2.1))/0.19)-0.45);
        }
        let variance=0.026*rock+0.004*salt+cover*(0.004*(1.-ripple*ripple)+0.011*(1.-small*small)+0.067*(1.-large*large));
        Land{h,sand,salt,rock,cut,variance}
    }
}
impl Surface for Desert {
    fn sample(&self,p:DVec2,d:f64)->Sample {
        let l=self.land(p,d);
        let key=hash(self.0,(p.x*32.) as i64,(p.y*32.) as i64);
        let gravel=0.69+0.12*field(self.0^200,p/112.)-0.17*l.cut;
        let tint=|sand,rock,salt| {
            let a:f64=sand*(1.-l.rock-l.salt)+rock*gravel*l.rock+salt*l.salt;
            (255.*a.sqrt()).round() as u8
        };
        Sample{height:l.h as f32,pigment:[tint(0.55,0.36,0.77),tint(0.292,0.201,0.735),tint(0.142,0.124,0.68), (255.*l.rock) as u8],slope_variance:l.variance as f32,key}
    }
}

// Find examples in generated ground. Never feed survey choices back to the generator.
pub fn survey(d:Desert)->Vec<(&'static str,DVec2)> {
    let mut best=[(f64::NEG_INFINITY,DVec2::ZERO);5];
    for z in -64..=64 { for x in -64..=64 {
        let p=DVec2::new(x as f64,z as f64)*96.;
        let a=d.land(p,0.1);
        let ahead=d.land(p-DVec2::Y*145.,1.);
        let scores=[a.sand,a.rock-a.h.abs()*0.001+ahead.salt,a.salt-0.00002*p.length(),a.h-ahead.h+50.*ahead.cut, a.sand.min(4.)+ahead.sand-a.sand*0.45];
        for (k,s) in scores.into_iter().enumerate() { if s>best[k].0 {best[k]=(s,p);} }
    }}
    ["crest","plain","salt","edge","hollow"].into_iter().zip(best.map(|(_,p)|p)).collect()
}

#[test]
fn land_is_addressed_and_filtered() {
    let d=Desert(7);
    for (_,p) in survey(d) {
        let a=d.sample(p,0.03125);
        let b=d.sample(p,256.);
        assert!(a.height.is_finite() && b.height.is_finite());
        assert_eq!(a,d.sample(p,0.03125));
        println!("{p} {a:?} {b:?}");
    }
    let p=survey(d)[0].1;
    assert!(d.land(p,0.03).sand>15.);
    assert!(d.land(p,128.).variance>d.land(p,0.03).variance);
    assert!(d.land(survey(d)[2].1,1.).salt>0.9);
}
