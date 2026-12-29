//! Growth has no scene dependencies. A site supplies the resources and
//! contacts, in metres. Only the resulting tree reaches the renderer.
use super::Knot;
use crate::plan::Rng;
use glam::{vec3, Mat3, Quat, Vec3};
use std::sync::Arc;

const Y: Vec3 = Vec3::Y;
const TIP: u32 = 1 << 31;
pub const LIMIT: usize = 1_360_000;

#[derive(Clone, Copy)]
pub struct Site {
    pub p: Vec3, pub n: Vec3, pub sun: Vec3, pub seed: u32,
    pub light: f32, pub water: f32, pub drip: f32, pub trap: f32,
    pub wall: bool, pub niche: bool, pub fall: f32, pub age: f32, pub stone: bool,
}

pub struct Grove {
    pub(super) layers: [Vec<Knot>; 3],
    pub(super) lo: Vec3,
    pub(super) hi: Vec3,
    pub key: u32,
    pub(super) bounds: Vec<(Vec3,Vec3)>,
    pub(super) shade:Vec<[f32;2]>,
}
impl Grove {
    pub fn len(&self) -> usize { self.layers.iter().map(Vec::len).sum() }
}

fn turn(n: Vec3, a: f32) -> Vec3 {
    let x = n.any_orthonormal_vector();
    x * a.cos() + n.cross(x) * a.sin()
}

fn splat(p: Vec3, d: Vec3, up: Vec3, axes: Vec3, rgb: Vec3, through: f32) -> Knot {
    let x = d.normalize_or(Vec3::X);
    let y = up.cross(x).normalize_or(x.any_orthonormal_vector());
    let normal = x.cross(y);
    Knot { p, axes, q: Quat::from_mat3(&Mat3::from_cols(x,y,normal)).to_array(),
        normal, rgb, through, cover: 0.98, rough: 0.86, spare: TIP }
}

fn rod(a: Vec3, b: Vec3, width: f32, n: Vec3, rgb: Vec3) -> Knot {
    splat((a+b)*0.5,b-a,n,vec3(a.distance(b)*0.48,width,width),rgb,0.11)
}

// Accumulate area-weighted moments in the organ's frame. The diagonal
// includes the variance within each child, even for a single thin rib.
fn parent(children: &mut [Knot], index: u32, d: Vec3, n: Vec3) -> Knot {
    let mut k = splat(children[0].p,d,n,Vec3::ZERO,Vec3::ZERO,0.);
    let inv = Quat::from_array(k.q).conjugate();
    let mut normal = Vec3::ZERO;
    let mut centre = Vec3::ZERO;
    let mut mass = 0.;
    for c in &mut *children {
        c.spare |= index;
        let w = c.axes.x*c.axes.y*c.cover;
        mass += w;
        centre += (c.p-k.p)*w;
        k.rgb += c.rgb*w;
        k.through += c.through*w;
        normal += c.normal*w;
    }
    let scale = 1./mass.max(1e-20);
    k.p += centre*scale;
    k.rgb *= scale;
    k.through *= scale;
    k.normal = normal.normalize_or(k.normal);
    for c in children {
        let q = Mat3::from_quat(inv*Quat::from_array(c.q));
        let a = q.x_axis*c.axes.x;
        let b = q.y_axis*c.axes.y;
        let e = q.z_axis*c.axes.z;
        let delta = inv*(c.p-k.p);
        k.axes += (delta*delta+a*a+b*b+e*e)*(c.axes.x*c.axes.y*c.cover*scale);
    }
    k.axes = vec3(k.axes.x.sqrt(), k.axes.y.sqrt(), k.axes.z.sqrt());
    k.cover = (mass/(k.axes.x*k.axes.y).max(1e-16)).min(0.995);
    k.spare = 0;
    k
}

#[derive(Default)]
struct Growth([Vec<Knot>; 3]);
impl Growth {
    fn len(&self) -> usize { self.0.iter().map(Vec::len).sum() }
    fn bounds(&self,before:[usize;3])->(Vec3,Vec3) {
        let mut lo=Vec3::splat(f32::MAX);
        let mut hi=-lo;
        for (layer,n) in self.0.iter().zip(before) {
            for k in &layer[n..] {
                let r=k.axes.max_element()*3.;
                lo=lo.min(k.p-r);
                hi=hi.max(k.p+r);
            }
        }
        (lo,hi)
    }
    fn join(&mut self, level: usize, first: usize, d: Vec3, n: Vec3) {
        if self.0[level+1].len()==first { return }
        let i = self.0[level].len() as u32;
        let k = parent(&mut self.0[level+1][first..],i,d,n);
        self.0[level].push(k);
    }
    fn tip(&mut self, k: Knot) { self.0[2].push(k); }
    fn stem(&mut self, a: Vec3, b: Vec3, w: f32, n: Vec3, rgb: Vec3) {
        self.0[0].push(rod(a,b,w,n,rgb));
    }

    fn fern(&mut self, s: Site, size: f32, r: &mut Rng) {
        let up = (s.n*if s.wall {1.1} else {0.53} + Y + s.sun*0.14).normalize();
        let foot = s.p + s.n*0.021;
        let phase = r.f()*6.28;
        let count = if s.wall {r.int(5,8)} else {r.int(8,12)};
        let green = vec3(0.021,0.060,0.009).lerp(vec3(0.049,0.091,0.014),r.f());
        let bark = vec3(0.053,0.020,0.006);
        for _ in 0..20 {
            let dir = turn(s.n,r.f()*6.28);
            self.stem(s.p-s.n*0.017,foot+dir*r.range(0.006,0.029)+up*r.f()*0.034,
                r.range(0.002,0.006),dir,bark*r.range(0.38,1.3));
        }
        for j in 0..count {
            let age = 0.12+0.86*(j as f32+r.f()*0.8)/count as f32;
            let mut d = turn(up,phase + 2.4*j as f32 + r.range(-0.28,0.28));
            if s.wall { d = (d+1.22*s.n-0.56*Y).normalize_or(s.n); }
            let side = up.cross(d).normalize();
            let len = size*r.range(0.72,1.1)*(0.36+age*2.5).min(1.);
            let bend = 0.26+1.56*age+r.range(-0.17,0.20);
            let angle = 1.67-0.68*age+r.range(-0.08,0.08);
            let drift = r.range(-0.14,0.14)+0.1*side.dot(s.sun);
            let path = |t:f32| {
                let u = if age<0.22 { t.min(0.68) } else { t };
                let b = angle-bend*u;
                let mut p = (d*(angle.sin()-b.sin())+up*(b.cos()-angle.cos()))/bend;
                if t>u {
                    let a = b+17.*(t-u);
                    p += (d*(a.sin()-b.sin())+up*(b.cos()-a.cos()))/17.;
                }
                foot+d*0.009+len*(p+side*drift*t*t)
            };
            let old = ((age+s.age*0.06-0.77)*4.7).clamp(0.,1.);
            let tint = green.lerp(vec3(0.105,0.044,0.008),old)*r.range(0.72,1.25);
            let stalk = tint*0.82+vec3(0.020,0.012,0.001);
            for i in 0..if age>0.89 { 25 } else { 30 } {
                let t=i as f32/30.;
                self.stem(path(t),path(t+1./30.),len*(0.0048-0.0036*t),d,stalk);
            }
            let ranks = if s.wall {r.int(17,24)} else {r.int(24,34)};
            let twist = r.f()*6.28;
            for i in 0..ranks {
                let u=(i as f32+r.range(0.18,0.76))/ranks as f32;
                if (age>0.89 && u>0.77) || r.chance(0.02+0.15*old) { continue }
                let t=0.208+0.785*u;
                let a=path(t);
                let f=(path(t+0.004)-path(t-0.004)).normalize_or(d);
                let n=(f.cross(side)+side*0.36*(twist+u*6.).sin()).normalize_or(up);
                let dir=(side*if i%2==0 {1.} else {-1.}+f*(0.21+0.59*u+r.f()*0.22)
                    +n*(r.range(0.08,0.45)-0.23*u+0.28*(7.*u+twist).sin())).normalize();
                let width=[0.65,0.90,1.,0.975,0.915,0.83,0.695,0.54,0.39,0.205,0.046];
                let h=(u*10.) as usize;
                let l=len*0.235*(width[h]+(width[h+1]-width[h])*(10.*u).fract())
                    *r.range(0.85,1.16)*if age<0.23 {0.36} else {1.};
                let across=n.cross(dir).normalize_or(f);
                let pos=|v:f32| a+l*(dir*v+n*0.09*(v*3.9).sin()+across*0.065*v*v);
                let start=self.0[1].len();
                for k in 0..4 {
                    let v=k as f32*0.25;
                    self.0[1].push(rod(pos(v),pos(v+0.25),l*(0.009-0.005*v),n,stalk));
                }
                let leaves=if l>0.047 {16} else {10};
                for k in 0..=leaves {
                    let v=0.026+0.91*(k as f32+r.f()*0.5)/leaves as f32;
                    if r.chance(0.015+old*0.14) { continue }
                    let q=pos(v);
                    let blade=if k==leaves {dir} else {
                        (across*if k%2==0 {1.} else {-1.}+dir*(0.24+0.71*v+r.f()*0.25)+n*r.range(-0.27,0.27)).normalize()
                    };
                    let b=l*(0.24-0.15*v.powf(1.64))*r.range(0.76,1.16);
                    let w=l*if leaves==16 {0.032} else {0.047}*(1.-0.55*v);
                    let roll=0.34*(k as f32*1.63+twist).sin();
                    let face=(n+dir*roll).normalize_or(n);
                    let c=tint*r.range(0.75,1.34)*(0.78+0.28*v);
                    let first=self.0[2].len();
                    for m in 0..3 {
                        let x=(m as f32+0.5)/3.;
                        let axis=blade+face*(0.55-1.10*x);
                        self.tip(splat(q+b*(blade*x+face*0.55*x*(1.-x)),axis,face+dir*roll*x,
                            vec3(b*0.22,w*if m==2 {0.62} else {1.},0.00024),c*(0.63+0.64*x),0.29));
                    }
                    self.join(1,first,blade,n);
                }
                self.join(0,start,dir,n);
            }
        }
    }

    // A folded blade with a twisted midrib, uneven margins and missing tissue.
    fn leaf(&mut self, a: Vec3, d: Vec3, n: Vec3, l: f32, c: Vec3, age: f32, living: bool, r: &mut Rng) {
        let x=n.cross(d).normalize_or(d.any_orthonormal_vector());
        let up=d.cross(x);
        let start=self.0[1].len();
        let curl=r.range(-0.22,0.23);
        let twist=r.range(-0.38,0.38);
        let width=r.range(0.19,0.34);
        let rib=|t:f32| a+l*(d*t+up*curl*t*(1.-t)+x*0.05*(4.*t).sin());
        for i in 0..9 {
            let t=(i as f32+0.5)/9.;
            let tangent=(rib(t+0.01)-rib(t-0.01)).normalize_or(d);
            let margin=if living { (1.36-0.85*t)*(1.+0.13*(15.*t).sin()) }
                else {1.25-0.56*t};
            let w=l*width*(3.14*t).sin().powf(0.68)*margin;
            let first=self.0[2].len();
            let vein=|v:f32|rib(v)+up*l*0.013;
            let pale=c*1.25+vec3(0.024,0.014,0.002);
            self.tip(rod(vein(t-0.056),vein(t+0.056),l*0.009,up,pale));
            for k in [-1.,1.] {
                let fold=k*0.32+twist*(2.*t-1.);
                let edge=(x+up*fold).normalize();
                if i%2==1 {
                    let end=vein(t+0.067)+edge*k*w*0.78;
                    self.tip(rod(vein(t-0.02),end,l*0.0048,up,pale));
                }
                for m in 0..3 {
                    if m>0 && r.chance(age*age*0.23) { continue }
                    let y=(m as f32+0.5)/3.;
                    let p=rib(t)+k*edge*w*y+up*(w*0.10*(y*4.).sin());
                    self.tip(splat(p,tangent,up-x*fold,vec3(l*0.086,w*r.range(0.22,0.28),l*0.006),
                        c*r.range(0.62,1.30)*(1.-0.21*y),0.18));
                }
            }
            self.join(1,first,x,up);
        }
        self.join(0,start,d,up);
    }

    fn sprout(&mut self,s:Site,ivy:bool,r:&mut Rng) {
        let mut p=s.p-s.n*0.008;
        let axis=if ivy {(-Y+s.n*0.23).normalize()} else {(Y+s.sun*0.4+r.dir2()*0.28).normalize()};
        let len=if ivy {r.range(0.35,1.3)} else {r.range(0.09,0.32)};
        let steps=if ivy {14} else {6};
        let phase=r.f()*6.28;
        for j in 0..steps {
            let dir=turn(axis,phase+2.4*j as f32);
            let next=p+(axis+dir*0.26+s.n*if j==0 {0.86} else {0.})*len/steps as f32;
            self.stem(p,next,0.0017,dir,vec3(0.042,0.039,0.009));
            let f=(dir+Y*r.range(0.12,0.86)+s.n*0.42).normalize();
            let a=next+f*0.019;
            self.stem(next,a,0.00085,axis,vec3(0.060,0.081,0.013));
            self.leaf(a,f,Y+0.65*s.n,r.range(0.038,0.086),
                vec3(0.019,0.061,0.012).lerp(vec3(0.064,0.121,0.017),j as f32/steps as f32),0.2,true,r);
            p=next;
        }
    }

    fn moss(&mut self,s:Site,r:&mut Rng,contact:&impl Fn(Vec3,Vec3)->Option<Vec3>) {
        let radius=if s.wall {r.range(0.074,0.145)} else {r.range(0.105,0.222)};
        let lean=turn(s.n,r.f()*6.28);
        let lime=vec3(0.038,0.076,0.009).lerp(vec3(0.102,0.124,0.021),r.f());
        let height=r.range(0.024,0.039);
        // Each tuft has its own contact. Its shoots spread out from the
        // sheltered brown foot and turn together towards the light.
        for _ in 0..(radius*radius*2300.) as usize {
            let u=r.f().sqrt();
            let angle=r.f()*6.28;
            let out=turn(s.n,angle);
            let q=s.p+out*radius*u*(0.92+0.17*(angle*3.).sin()+0.11*(angle*5.).cos());
            let Some(root)=contact(q,s.n) else {continue};
            let base=self.0[1].len();
            let h=height*(1.14-0.67*u.powi(3))*r.range(0.71,1.14);
            let dir=(s.n+lean*0.25+s.sun*0.19+out*0.42*u).normalize_or(s.n);
            let tint=lime*r.range(0.63,1.22);
            // Interwoven old growth carries the living tips over tiny
            // irregularities between the individual contact probes.
            self.0[1].push(splat(root+s.n*h*0.32,out,s.n,
                vec3(0.022,0.017,0.011),tint*0.23+vec3(0.008,0.004,0.001),0.05));
            for _ in 0..8 {
                let a=root+s.n*0.006+turn(s.n,r.f()*6.28)*r.f().sqrt()*0.022;
                let v=(dir+r.dir()*0.31).normalize();
                let l=h*r.range(0.62,1.21);
                let first=self.0[2].len();
                self.tip(rod(a-s.n*0.011,a+v*l*0.8,0.0028,s.n,vec3(0.019,0.012,0.003)));
                let phase=r.f()*6.28;
                for j in 0..5 {
                    let side=turn(v,phase+2.4*j as f32);
                    let t=0.38+0.14*j as f32;
                    self.tip(splat(a+v*l*t+side*0.0018,v+side*0.85,v-side,
                        vec3(0.0046,0.0022,0.00084),tint*(t*t*r.range(0.95,1.54)),0.16));
                }
                if r.chance(0.017) {
                    let tip=a+v*(l+0.018);
                    self.tip(rod(a+v*l*0.8,tip,0.00031,s.n,vec3(0.084,0.031,0.004)));
                    self.tip(rod(tip,tip+v*0.003,0.00087,s.n,vec3(0.18,0.085,0.013)));
                }
                self.join(1,first,v,out);
            }
            self.join(0,base,out,s.n);
        }
    }

    fn drift(&mut self,s:Site,amount:f32,r:&mut Rng,contact:&impl Fn(Vec3,Vec3)->Option<Vec3>) {
        let n=s.n;
        let axis=turn(n,r.f()*6.28);
        let wet=1.-0.46*s.water;
        let brown=vec3(0.061,0.027,0.009)*wet;
        let wide=amount.sqrt()*0.26;
        for _ in 0..(amount*87.) as usize+1 {
            let dir=turn(n,r.f()*6.28);
            let q=s.p+(dir+axis*dir.dot(axis)*0.44)*wide*r.f().sqrt();
            let Some(a)=contact(q,n) else {continue};
            let t=turn(n,r.f()*6.28);
            let x=n.cross(t);
            let l=r.range(0.009,0.033)*(0.74+0.52*amount);
            let pebble=r.chance(0.055+0.11*s.drip);
            let c=if pebble {vec3(0.080,0.070,0.062)} else {brown}*r.range(0.28,1.33);
            let first=self.0[1].len();
            let core=self.0[2].len();
            self.tip(splat(a+n*0.006,t,n,vec3(l*1.10,l*0.76,l*0.38),c*0.54,0.));
            // The outer rind fractures into sharp, differently oriented
            // grains. Fold them into the clod again at standing distance.
            let mut grit=Rng::new(&[s.seed,a.x.to_bits(),a.z.to_bits()]);
            for _ in 0..if l>0.024 {5} else {1} {
                let uv=turn(n,grit.f()*6.28);
                let h=grit.range(0.08,0.9);
                let p=a+n*0.006+l*(uv*h+n*(0.62-0.33*h));
                let scale=l*grit.range(0.7,1.45);
                self.tip(splat(p,grit.dir(),n+uv,vec3(0.23,0.125,0.073)*scale,
                    c*grit.range(0.37,2.35),0.));
            }
            self.join(1,core,t,n);
            // Small fragments spill from the clod into the spaces
            // between neighbours. Gravity keeps their lower faces buried.
            for j in 0..9 {
                let y=r.f();
                let scale=if j<4 {1.48} else {0.87};
                let p=a+n*0.006+l*(scale*(t*r.range(-1.2,1.2)+x*r.range(-0.83,0.83))
                    +n*(0.09+0.53*y/scale));
                let v=(t+r.dir()*0.75).normalize();
                self.0[1].push(splat(p,v,n+r.dir()*0.7,
                    vec3(0.39,0.23,0.16)*l*r.range(0.28,1.15)/scale,c*r.range(0.37,1.82),0.));
                if j==0 && !pebble {
                    // Flakes of bark and needles lie across the dark core.
                    self.0[1].push(rod(p,p+v*l*1.87,l*0.045,n,c*1.45));
                }
            }
            self.join(0,first,t,n);
        }
        if amount<0.18 {return}
        for _ in 0..(amount*6.) as usize {
            let d=turn(n,r.f()*6.28);
            let q=s.p+turn(n,r.f()*6.28)*wide*r.f().sqrt();
            let Some(a)=contact(q,n) else {continue};
            let length=r.range(0.048,0.142);
            let age=(s.age+r.range(-0.32,0.28)).clamp(0.,1.);
            let c=vec3(0.165,0.080,0.020).lerp(vec3(0.039,0.019,0.008),age)*wet*r.range(0.62,1.36);
            let a=a+n*(0.016+0.009*(1.-age));
            if r.chance(0.56) {
                self.leaf(a-d*length*0.5,d,n,length,c,age,false,r);
            } else {
                let mut p=a;
                let w=r.range(0.00065,0.0036);
                for j in 0..6 {
                    let v=p+(d+r.dir()*0.18)*length*0.28;
                    self.stem(p,v,w*(1.-0.09*j as f32),n,c*0.56);
                    if j==3 {self.stem(p,p+(d+n.cross(d))*length*0.34,w*0.5,n,c);}
                    p=v;
                }
            }
        }
    }
}


// Budgets are separate so a stand of large ferns cannot starve the soil.
// Accept a whole organ or none of it. Parent indices are local to a level
// until the final concatenation.
pub fn grow(key:u32, sites:&[Site], contact:impl Fn(Vec3,Vec3)->Option<Vec3>+Sync) -> Arc<Grove> {
    // A drift makes many separate contacts. Work ahead one short run
    // of sites at a time, then join whole drifts in seed order up to
    // the same cutoff as a serial walk. Never split a branch at the cap.
    let drifts=|| {
        let make=|s:&Site| {
            if s.wall || s.n.y<0.63 {return None}
            let mut r=Rng::new(&[s.seed,2]);
            let load=s.fall*(0.58+0.76*s.trap+0.55*s.age)*(1.-0.43*s.drip);
            if !r.chance(0.22+load) {return None}
            let mut g=Growth::default();
            g.drift(*s,load.min(1.),&mut r,&contact);
            (g.len()>0).then_some(g)
        };
        let mut all=Growth::default();
        let mut bounds=Vec::new();
        'run: for run in sites.chunks(128) {
            let parts=std::thread::scope(|scope| {
                let jobs:Vec<_>=run.chunks(32).map(|chunk|
                    scope.spawn(||chunk.iter().filter_map(&make).collect::<Vec<_>>())
                ).collect();
                jobs.into_iter().flat_map(|j|j.join().unwrap()).collect::<Vec<_>>()
            });
            for mut part in parts {
                if all.len()+part.len()>LIMIT-880_000 {break 'run}
                bounds.push(part.bounds([0;3]));
                for level in (0..3).rev() {
                    if level>0 {
                        let first=all.0[level-1].len() as u32;
                        for k in &mut part.0[level] {k.spare+=first;}
                    }
                    all.0[level].append(&mut part.0[level]);
                }
            }
        }
        (all,bounds)
    };
    let batch=|class:usize| {
        let mut g=Growth::default();
        let mut crowns=Vec::new();
        let mut bounds=Vec::new();
        for &s in sites {
            let mut r=Rng::new(&[s.seed,class as u32]);
            if (class==3)!=s.wall {continue}
            let lit=(s.light/0.014).clamp(0.,1.);
            let damp=(s.water*1.15+s.trap*0.38).min(1.);
            let before=g.0.each_ref().map(Vec::len);
            match class {
                3 => {
                    if !s.niche {
                        if s.n.y>0.03 && r.chance(0.28*lit*damp) {
                            g.moss(s,&mut r,&contact);
                        } else {continue}
                    } else {
                        if crowns.iter().any(|p:&Vec3|p.distance(s.p)<0.34) {continue}
                        crowns.push(s.p);
                        if r.chance(0.82*lit.sqrt()) {
                            let size=r.range(0.22,0.43);
                            g.fern(s,size,&mut r);
                        } else {
                            g.sprout(s,true,&mut r);
                        }
                        g.moss(s,&mut r,&contact);
                    }
                }
                0 => {
                    let vigor=lit*damp*(0.11+s.drip*0.78+s.trap*0.58);
                    if r.chance(0.082*vigor) && crowns.iter().all(|p:&Vec3| p.distance(s.p)>0.61) {
                        let size=r.range(0.29,0.66)*(0.75+0.28*lit);
                        crowns.push(s.p);
                        g.fern(s,size,&mut r);
                    } else if s.n.y>0.72 && s.light>0.031 && r.chance(0.025*damp) {
                        g.sprout(s,false,&mut r);
                    } else if s.n.y<0.52 && r.chance(0.11*lit*damp) {
                        g.sprout(s,true,&mut r);
                    }
                }
                1 => {
                    let bed=if s.stone {1.35} else {0.7};
                    if damp>0.46 && r.chance(0.54*lit.sqrt()*damp*damp*bed) {
                        g.moss(s,&mut r,&contact);
                    }
                }
                _ => unreachable!(),
            }
            if g.len()>[405_000,305_000,LIMIT-880_000,170_000][class] {
                for (layer,n) in g.0.iter_mut().zip(before) {layer.truncate(n);}
                break
            }
            if g.len()>before.iter().sum::<usize>() {
                bounds.push(g.bounds(before));
            }
        }
        (g,bounds)
    };
    let mut groups=std::thread::scope(|scope| {
        let fern=scope.spawn(|| batch(0));
        let moss=scope.spawn(|| batch(1));
        let wall=scope.spawn(|| batch(3));
        let fall=drifts();
        [fern.join().unwrap(),moss.join().unwrap(),fall,wall.join().unwrap()]
    });
    let mut lo=Vec3::splat(f32::MAX);
    let mut hi=-lo;
    let mut bounds=Vec::new();
    for (_,b) in &mut groups {
        for &(l,h) in b.iter() {lo=lo.min(l);hi=hi.max(h);}
        bounds.append(b);
    }
    let mut offset=0;
    let mut base=[0;4];
    let layers=std::array::from_fn(|level| {
        let mut out=Vec::with_capacity(groups.iter().map(|(g,_)|g.0[level].len()).sum());
        for ((g,_),b) in groups.iter_mut().zip(&mut base) {
            let next=offset+out.len() as u32;
            for k in &mut g.0[level] {
                k.spare+=*b;
                // A root with children is omitted from the shadow cut.
                if level==0 && k.spare==0 {k.spare=1<<30;}
            }
            out.append(&mut g.0[level]);
            *b=next;
        }
        offset+=out.len() as u32;
        out
    });
    let shade=canopy(&layers,lo,hi);
    Arc::new(Grove{layers,lo,hi,key,bounds,shade})
}

// Vertical optical mass and mean height, in world space. The receiver
// is reconstructed from the engine's resolved hit, including its relief.
fn canopy(layers:&[Vec<Knot>;3],lo:Vec3,hi:Vec3)->Vec<[f32;2]> {
    const N:usize=768;
    let mut map=vec![[0.;2];N*N];
    let scale=N as f32/(hi-lo).max(Vec3::splat(0.001));
    for k in layers.iter().flatten().filter(|k|k.spare & TIP!=0) {
        let c=(k.p-lo)*scale;
        let m=k.axes.x*k.axes.y*scale.x*scale.z*k.cover*(0.38+0.62*k.normal.y.abs());
        let radius=(0.58+m*0.56).sqrt().min(4.);
        let range=|v:f32| ((v-1.9*radius).max(0.) as usize)..(((v+1.9*radius).ceil() as usize).min(N));
        for z in range(c.z) {for x in range(c.x) {
            let r2=((x as f32+0.5-c.x).powi(2)+(z as f32+0.5-c.z).powi(2))/(radius*radius);
            let w=(1.-r2*0.28).max(0.).powi(2)*m/(radius*radius);
            let a=&mut map[z*N+x];
            a[0]+=w;
            a[1]+=w*k.p.y;
        }}
    }
    for a in &mut map {a[1]/=a[0].max(0.00001);}
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(seed:u32) -> Site {
        Site {p:Vec3::ZERO,n:Y,sun:Y,seed,light:0.05,water:0.95,drip:0.6,
            trap:0.94,wall:false,niche:false,fall:0.95,age:0.35,stone:true}
    }

    #[test]
    fn same_fern_from_seed() {
        let fern=|seed| {
            let mut g=Growth::default();
            g.fern(sample(seed),0.45,&mut Rng::new(&[seed]));
            g
        };
        let (a,b,c)=(fern(157),fern(157),fern(158));
        let bytes=|v:&Growth| -> Vec<u8> {v.0.iter().flat_map(|l|bytemuck::cast_slice::<Knot,u8>(l).iter().copied()).collect()};
        assert_eq!(bytes(&a),bytes(&b));
        assert_ne!(a.0[2][0].p,c.0[2][0].p);
        assert!(a.len()>5000 && a.len()<40000);
    }

    #[test]
    fn moss_follows_contacts() {
        let mut g=Growth::default();
        let s=sample(7);
        let height=|p:Vec3|0.32*p.x+0.012*(35.*p.z).sin();
        g.moss(s,&mut Rng::new(&[7]),&|p,_| {
            (p.x<0.06).then(||vec3(p.x,height(p),p.z))
        });
        assert!(g.0[0].len()>5);
        for k in &g.0[0] {
            assert!(k.p.x<0.085 && (k.p.y-height(k.p)).abs()<0.042);
        }
    }

    #[test]
    fn complete_branches_fit() {
        let sites:Vec<_>=(0..1800).map(|i| Site{p:Vec3::X*i as f32*0.8,..sample(i)}).collect();
        let g=grow(7,&sites,|p,_|Some(p));
        assert!((900_000..=LIMIT).contains(&g.len()));
        let mut offset=0;
        let mut previous=0..0;
        for layer in &g.layers {
            for k in layer {
                assert!(k.p.is_finite() && k.axes.is_finite() && k.rgb.is_finite());
                assert!(offset==0 || previous.contains(&(k.spare & !TIP)));
            }
            previous=offset..offset+layer.len() as u32;
            offset=previous.end;
        }
    }
}
