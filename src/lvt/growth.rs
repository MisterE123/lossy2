//! Growth has no scene dependencies. A site supplies the resources and
//! contacts, in metres. Only the resulting tree reaches the renderer.
use super::Knot;
use crate::plan::Rng;
use glam::{vec3, Mat3, Quat, Vec3};
use std::sync::Arc;

const Y: Vec3 = Vec3::Y;
const TIP: u32 = 1 << 31;
// On an outer strip the +Y axis of the knot points out of the blade.
// Bit 30 already marks a root omitted from the shadow cut.
const MARGIN: u32 = 1 << 29;
// Each cut writes one 48-byte ellipse at most. Even the uncut
// tree must fit the 128 MiB storage binding on the smallest card.
const CROWNS: usize = 670_000;
const CARPET: usize = 420_000;
const LITTER: usize = 790_000;
const LEDGES: usize = 210_000;
pub const LIMIT: usize = CROWNS + CARPET + LITTER + LEDGES;

#[derive(Clone, Copy)]
pub struct Site {
    pub p: Vec3, pub n: Vec3, pub sun: Vec3, pub seed: u32,
    pub light: f32, pub water: f32, pub drip: f32, pub trap: f32,
    pub wall: bool, pub niche: bool, pub fall: f32, pub age: f32, pub stone: bool,
}

pub const RESIDENT_BYTES:usize=300_000_000;

// Preserve world positions and links exactly. Shape components are in
// metres with 15 micrometre resolution. Square-root coding gives dark
// organic pigments more precision. The Museum keeps the full LVT1 format.
fn packed(k:&Knot) -> [u32;10] {
    #[cfg(test)]
    assert!(k.p.is_finite() && k.axes.is_finite() && k.rgb.is_finite());
    let un16=|x:f32| (x.clamp(0.,1.)*65535.+0.5) as u32;
    let pair=|x:f32,y:f32| un16(x) | (un16(y)<<16);
    let quat=|x:f32,y:f32| pair(x*0.5+0.5,y*0.5+0.5);
    let rgba=|v:Vec3,w:f32| {
        let u=|x:f32|(x.clamp(0.,1.)*255.+0.5) as u32;
        u(v.x) | u(v.y)<<8 | u(v.z)<<16 | u(w)<<24
    };
    let [x,y,z,w]=k.q;
    [k.p.x.to_bits(),k.p.y.to_bits(),k.p.z.to_bits(),pair(k.axes.x,k.axes.y),
     pair(k.axes.z,k.cover),quat(x,y),quat(z,w),rgba(k.rgb.map(f32::sqrt),k.through),
     rgba(k.normal*0.5+0.5,k.rough),k.spare]
}

pub struct Grove {
    pub(super) layers: [Vec<[u32;10]>; 3],
    pub(super) lo: Vec3,
    pub(super) hi: Vec3,
    pub key: u32,
    pub(super) bounds: Vec<(Vec3,Vec3)>,
    pub(super) shade:Vec<[f32;2]>,
}
impl Grove {
    pub fn len(&self) -> usize { self.layers.iter().map(Vec::len).sum() }
}

// Linear reflected light. Keep the full range of olive hues without
// letting successive tip and age multipliers bleach a blade.
fn foliage(c:Vec3) -> Vec3 {
    let y=c.dot(vec3(0.2126,0.7152,0.0722)).max(1e-6);
    c*(y.clamp(0.04,0.10)/y)
}

fn wall_radius(u:f32)->f32 {
    0.015+0.15*u.powi(4)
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
        let young=size<0.26;
        let count = if young {r.int(2,5)} else if s.wall {r.int(5,8)} else {r.int(8,12)};
        let green = vec3(0.026,0.052,0.017).lerp(vec3(0.048,0.064,0.022),r.f());
        let bark = vec3(0.053,0.020,0.006);
        for _ in 0..20 {
            let dir = turn(s.n,r.f()*6.28);
            self.stem(s.p-s.n*0.017,foot+dir*r.range(0.006,0.029)+up*r.f()*0.034,
                r.range(0.002,0.006),dir,bark*r.range(0.38,1.3));
        }
        for j in 0..count {
            let age = if young {0.09+0.43*(j as f32+r.f()*0.8)/count as f32}
                else {0.12+0.86*(j as f32+r.f()*0.8)/count as f32};
            let mut d = turn(up,phase + 2.4*j as f32 + r.range(-0.28,0.28));
            if s.wall { d = (d+1.22*s.n-0.56*Y).normalize_or(s.n); }
            let side = up.cross(d).normalize();
            let len = size*r.range(0.72,1.1)*(0.36+age*2.5).min(1.);
            let bend = 0.26+1.56*age+r.range(-0.17,0.20)+0.45*s.age*(age-0.67).max(0.)*3.;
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
            let old = ((age+s.age*0.095-0.74)*5.1).clamp(0.,1.);
            let pale=(1.-age*2.45).max(0.);
            let tint = green.lerp(vec3(0.070,0.090,0.035),pale)
                .lerp(vec3(0.088,0.041,0.014),old)*r.range(0.81,1.16);
            let stalk = tint*0.82+vec3(0.020,0.012,0.001);
            for i in 0..if age>0.89 { 25 } else { 30 } {
                let t=i as f32/30.;
                let mut stem=rod(path(t),path(t+1./30.),len*(0.0048-0.0036*t),d,stalk);
                stem.through=0.24;
                self.0[0].push(stem);
            }
            let ranks = if young {r.int(10,17)} else if s.wall {r.int(17,24)} else {r.int(24,34)};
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
                    let mut rib=rod(pos(v),pos(v+0.25),l*(0.009-0.005*v),n,stalk);
                    rib.through=0.24;
                    self.0[1].push(rib);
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
                    let gold=vec3(0.118,0.073,0.028);
                    let bronze=(old*0.38*v+(u-0.84).max(0.)*4.*s.age).min(1.);
                    let c=tint.lerp(gold,bronze)*r.range(0.78,1.18)*(0.86+0.20*v);
                    let first=self.0[2].len();
                    for m in 0..3 {
                        let x=(m as f32+0.5)/3.;
                        let axis=blade+face*(0.55-1.10*x);
                        let dry=if m==2 {age*age*v*0.67} else {0.};
                        let pigment=foliage(c.lerp(gold,dry)*(0.79+0.39*x));
                        self.tip(splat(q+b*(blade*x+face*0.55*x*(1.-x)),axis,face+dir*roll*x,
                            vec3(b*0.22,w*if m==2 {0.62} else {1.},0.00024),pigment,0.44-0.21*old));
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
        // Water takes the flesh before it takes the midrib. Small
        // tears grow together into missing sections of the margin.
        let rows=if living || l>0.114 {9} else {7};
        let step=1./rows as f32;
        let hole=r.f();
        for i in 0..rows {
            let t=(i as f32+0.5)*step;
            let tangent=(rib(t+0.01)-rib(t-0.01)).normalize_or(d);
            let breadth=|v:f32| {
                let margin=if living {(1.36-0.85*v)*(1.+0.13*(15.*v).sin())}
                    else {1.25-0.56*v};
                l*width*(std::f32::consts::PI*v).sin().max(0.).powf(0.68)*margin
            };
            let w=breadth(t);
            let first=self.0[2].len();
            let vein=|v:f32|rib(v)+up*l*0.021;
            let pale=c*1.33+vec3(0.022,0.014,0.004);
            self.tip(rod(vein(t-step*0.51),vein(t+step*0.51),l*0.009,up,pale));
            for k in [-1.,1.] {
                let fold=k*0.32+twist*(2.*t-1.);
                let edge=(x+up*fold).normalize();
                if i%2==1 || !living {
                    let end=vein(t+0.067)+edge*k*w*0.78;
                    self.tip(rod(vein(t-0.02),end,l*0.0048,up,pale));
                }
                let strips=if living || w>0.022 {3} else {2};
                for m in 0..strips {
                    let lost=if living {0.006} else {
                        age*age*(0.61+0.32*m as f32+0.4*(1.-((t-hole)*6.).abs()).max(0.))
                    };
                    if r.chance(lost.min(1.)) { continue }
                    let y=(m as f32+0.5)/strips as f32;
                    let outer=m+1==strips;
                    let p=rib(t)+k*edge*w*y+up*(w*0.10*(y*4.).sin());
                    let mut axis=tangent;
                    if outer {
                        // A free edge is tangent to the width curve, not
                        // parallel to the midrib. Neighbouring cuts meet.
                        let slope=(breadth(t+0.5*step)-breadth(t-0.5*step))/(l*step);
                        axis+=edge*(k*slope);
                    }
                    let tone=c*r.range(0.84,1.13)*(1.-0.28*y);
                    let span=w*r.range(0.65,0.71)/strips as f32;
                    let mut blade=splat(p,axis,k*(up-x*fold),
                        vec3(l*step*if outer {0.86} else {0.72},span,l*0.004),
                        if living {foliage(tone)} else {tone},if living {0.33} else {0.18});
                    blade.normal*=k;
                    if outer {blade.spare|=MARGIN;}
                    self.tip(blade);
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
                vec3(0.025,0.054,0.019).lerp(vec3(0.063,0.087,0.033),j as f32/steps as f32),0.2,true,r);
            p=next;
        }
    }

    // A ledge holds a short, broken lip. A seep carries fragments
    // downhill, with the longest trail below the point of attachment.
    fn colony(&mut self,s:Site,r:&mut Rng,contact:&impl Fn(Vec3,Vec3)->Option<Vec3>) {
        let across=Y.cross(s.n).normalize_or(s.n.any_orthonormal_vector());
        let down=(-Y).reject_from_normalized(s.n).normalize_or(across);
        // Rays arriving from above also find steep faces. The surface
        // decides which habit grows here, regardless of probe direction.
        let s=Site{wall:s.wall || s.n.y<0.73,..s};
        if s.wall && s.n.y<0.34 && s.trap<0.24 && s.water<0.62 {return}
        let lip=!s.wall || (s.n.y>0.48 && s.trap>0.2);
        let radius=if s.wall {
            wall_radius(r.f())*(0.67+0.33*s.water)
        } else {r.range(0.115,0.18)};
        self.moss(s,radius,r,contact);
        for sign in [-1.,1.] {
            let mut p=s.p;
            let run=if !s.wall {r.int(2,5)} else if lip || sign<0. {r.int(0,3)} else {r.int(1,6)};
            for j in 0..run {
                let dir=if lip {across*sign+down*r.range(-0.31,0.62)}
                    else {down*sign+across*r.range(-0.48,0.48)};
                let next=p+dir*radius*r.range(0.53,1.09);
                let Some(q)=contact(next,s.n) else {break};
                if q.distance(next)>0.038_f32.min(radius*0.47) {break}
                p=q;
                let scale=if s.wall {r.range(0.32,0.92)/(1.+j as f32*0.23)}
                    else {r.range(0.64,1.14)};
                self.moss(Site{p,..s},radius*scale,r,contact);
            }
        }
    }

    fn moss(&mut self,s:Site,radius:f32,r:&mut Rng,contact:&impl Fn(Vec3,Vec3)->Option<Vec3>) {
        let lean=turn(s.n,r.f()*6.28);
        let olive=vec3(0.032,0.049,0.017).lerp(vec3(0.062,0.071,0.027),r.f());
        let height=r.range(0.024,0.040)*(radius/0.11).clamp(0.20,1.);
        let hang=if s.wall {(-Y).reject_from_normalized(s.n)} else {Vec3::ZERO};
        let phase=r.f()*6.28;
        let count=(radius*radius*1320.).ceil() as usize;
        for i in 0..count {
            let u=if i==0 {0.} else {r.f().sqrt()};
            let angle=r.f()*6.28;
            let out=turn(s.n,angle);
            let spread=0.95+0.21*(angle*3.+phase).sin()+0.14*(angle*5.-phase).cos();
            let q=s.p+(out*spread+hang*0.48*u)*radius*u;
            let Some(root)=contact(q,s.n) else {continue};
            let base=self.0[1].len();
            // The felt runs out before the last stems do. Single short
            // shoots emerge through a thin, translucent olive film.
            let edge=((u-0.42)*1.85).clamp(0.,1.);
            let h=height*(1.-0.76*edge)*r.range(0.71,1.14);
            let dir=(s.n+lean*0.27+s.sun*0.17+out*0.35*u+hang*(0.6+1.4*u)).normalize_or(s.n);
            let tint=olive*r.range(0.83,1.17);
            let span=radius.min(0.035)*(1.-0.36*edge);
            let mut felt=splat(root+s.n*(0.001+0.12*h),out,s.n,
                vec3(span,span*0.59,h*0.24),tint*0.39+vec3(0.009,0.005,0.003),0.06);
            felt.cover=0.60-0.54*edge;
            self.0[1].push(felt);
            let shoots=(1.+(1.-edge)*4.6*(radius/0.06).min(1.)) as usize;
            for _ in 0..shoots {
                let a=root+s.n*0.004+turn(s.n,r.f()*6.28)*r.f().sqrt()*span*0.71;
                let v=(dir+r.dir()*0.38).normalize();
                let l=h*r.range(0.72,1.18);
                let w=(h/0.020).clamp(0.42,1.);
                let first=self.0[2].len();
                self.tip(rod(a-s.n*0.008,a+v*l*0.8,0.0020*w,s.n,vec3(0.018,0.013,0.004)));
                let phase=r.f()*6.28;
                for j in 0..3 {
                    let side=turn(v,phase+2.4*j as f32);
                    let t=0.52+0.23*j as f32;
                    self.tip(splat(a+v*l*t+side*0.0018*w,v+side*0.85,v-side,
                        vec3(0.0064,0.0032,0.00094)*w,foliage(tint*t*r.range(0.84,1.19)),0.29));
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
        let wide=0.34+0.15*amount;
        // Fine earth belongs to the continuous bed. Only the loose
        // pieces above it need their own tree. Scatter in the tangent
        // plane, then find the surface again under each piece.
        for _ in 0..(amount*14.+r.f()) as usize {
            let t=turn(n,r.f()*6.28);
            let q=s.p+turn(n,r.f()*6.28)*wide*r.f().sqrt();
            let Some(a)=contact(q,n) else {continue};
            let stone=r.chance(0.07+0.11*s.drip);
            let c=if stone {vec3(0.046,0.033,0.020)} else {brown}*r.range(0.43,1.34);
            let l=r.range(0.005,0.022)*if stone {1.45} else {1.};
            let start=self.0[1].len();
            let x=n.cross(t);
            for j in 0..5 {
                let offset=t*r.range(-0.68,0.68)+x*r.range(-0.46,0.46);
                let p=a+n*0.004+l*(offset+n*r.range(0.02,0.37));
                let span=if j==0 {1.2} else {r.range(0.36,0.91)};
                self.0[1].push(splat(p,t+r.dir()*0.55,n+r.dir()*0.47,
                    vec3(0.64,0.39,0.26)*l*span,c*r.range(0.56,1.62),0.));
            }
            if !stone {
                self.0[1].push(rod(a+n*0.014,a+n*0.017+t*l*2.8,l*0.055,n,c*1.5));
            }
            self.join(0,start,t,n);
        }
        for _ in 0..(amount*15.+r.f()) as usize {
            let d=turn(n,r.f()*6.28);
            let q=s.p+turn(n,r.f()*6.28)*wide*r.f().sqrt();
            let Some(root)=contact(q,n) else {continue};
            let length=r.range(0.054,0.157);
            let age=(s.age*0.43+r.range(-0.16,0.79)).clamp(0.,1.);
            let fresh=match r.int(0,4) {
                0=>vec3(0.116,0.036,0.010),
                1=>vec3(0.103,0.083,0.021),
                2=>vec3(0.140,0.093,0.037),
                _=>vec3(0.098,0.049,0.015),
            };
            let c=fresh.lerp(vec3(0.034,0.015,0.005),age)*wet*r.range(0.66,1.22);
            let a=root+n*(0.008+(1.-age)*(0.005+0.014*amount));
            if r.chance(0.77) {
                self.leaf(a-d*length*0.5,d,n,length,c,age,false,r);
            } else {
                let mut p=a;
                let w=r.range(0.0008,0.0038);
                for j in 0..7 {
                    let q=p+(d+r.dir()*0.28)*length*0.28;
                    let Some(base)=contact(q,n) else {break};
                    let v=base+n*(0.011+0.004*r.f());
                    self.stem(p,v,w*(1.-0.093*j as f32),n,c*0.52);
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
            let load=s.fall*(0.60+0.60*s.trap+0.19*s.age)*(1.-0.34*s.drip);
            if load<0.025 {return None}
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
                if all.len()+part.len()>LITTER {break 'run}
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
                        if (s.trap>0.35 || s.n.y>0.32 || s.water>0.76) && s.water>0.47 && r.chance(0.32*lit.sqrt()*damp) {
                            g.colony(s,&mut r,&contact);
                        } else {continue}
                    } else {
                        if crowns.iter().any(|p:&Vec3|p.distance(s.p)<0.34) {continue}
                        crowns.push(s.p);
                        if r.chance(0.78*lit.sqrt()) {
                            let size=r.range(0.22,0.43);
                            g.fern(s,size,&mut r);
                        } else {
                            g.sprout(s,true,&mut r);
                        }
                        g.colony(s,&mut r,&contact);
                    }
                }
                0 => {
                    let vigor=lit*lit*damp*(0.11+s.drip*0.78+s.trap*0.58);
                    if r.chance(0.098*vigor) && crowns.iter().all(|p:&Vec3| p.distance(s.p)>0.54) {
                        let size=r.range(0.29,0.66)*(0.75+0.28*lit);
                        crowns.push(s.p);
                        g.fern(s,size,&mut r);
                        // Daughter crowns emerge along the same damp fissure.
                        for _ in 0..r.int(1,4) {
                            let q=s.p+turn(s.n,r.f()*6.28)*r.range(0.13,0.31);
                            if let Some(p)=contact(q,s.n) {
                                g.fern(Site{p,..s},r.range(0.11,0.253),&mut r);
                            }
                        }
                    } else if s.n.y>0.72 && s.light>0.031 && r.chance(0.025*damp) {
                        g.sprout(s,false,&mut r);
                    } else if s.n.y<0.52 && r.chance(0.11*lit*damp) {
                        g.sprout(s,true,&mut r);
                    }
                }
                1 => {
                    let bed=if s.stone {2.4} else {0.22+0.65*s.drip+0.46*s.trap};
                    if damp>0.51 && r.chance(0.34*lit.sqrt()*damp*damp*bed) {
                        g.colony(s,&mut r,&contact);
                    }
                }
                _ => unreachable!(),
            }
            if g.len()>[CROWNS,CARPET,LITTER,LEDGES][class] {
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
    if std::env::var_os("PROF").is_some() {
        for (g,b) in &groups { eprintln!("PROFILE {} sites, {} knots {:?}",b.len(),g.len(),g.0.each_ref().map(Vec::len)); }
    }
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
    drop(groups);
    // Encode on the plan worker, never during a frame. Integrate light
    // from the full precision tree before discarding the source knots.
    let shade=canopy(&layers,lo,hi);
    let layers=layers.map(|layer|layer.iter().map(packed).collect());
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
        g.moss(s,0.15,&mut Rng::new(&[7]),&|p,_| {
            (p.x<0.06).then(||vec3(p.x,height(p),p.z))
        });
        assert!(g.0[0].len()>5);
        for k in &g.0[0] {
            assert!(k.p.x<0.085 && (k.p.y-height(k.p)).abs()<0.042);
        }
    }

    #[test]
    fn sizes_and_reflectance() {
        assert!(wall_radius(1.)>=10.*wall_radius(0.));
        assert!(wall_radius(0.5)<0.03);
        let mut g=Growth::default();
        for i in 0..6 {
            let s=sample(i);
            let mut r=Rng::new(&[i]);
            g.moss(s,0.13,&mut r,&|p,_| Some(p));
            g.fern(s,0.5,&mut r);
        }
        let mut count=0;
        for k in &g.0[2] {
            if k.through>0.20 {
                let y=k.rgb.dot(vec3(0.2126,0.7152,0.0722));
                assert!((0.03999..=0.10001).contains(&y));
                count+=1;
            }
        }
        assert!(count>1000);
    }

    #[test]
    fn compact_positions_and_budget() {
        let k=rod(vec3(335.04,74.2,211.9),vec3(335.05,74.2,211.9),0.0008,Y,vec3(0.007,0.051,0.013));
        let a=packed(&k);
        assert_eq!(a[..3],k.p.to_array().map(f32::to_bits));
        assert_eq!(a[9],k.spare);
        assert!(((a[3]>>16) as f32/65535.-k.axes.y).abs() < 0.000008);
        assert!(LIMIT*48 < 128*1024*1024);
        assert!(3*(40*LIMIT+768*768*8+1024) <= RESIDENT_BYTES);
        assert!(RESIDENT_BYTES+68*LIMIT+256*129*4+1040 < 500_000_000);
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
                assert!(k[..3].iter().all(|&w|f32::from_bits(w).is_finite()));
                assert!(offset==0 || previous.contains(&(k[9] & !(TIP | MARGIN))));
            }
            previous=offset..offset+layer.len() as u32;
            offset=previous.end;
        }
    }
}
