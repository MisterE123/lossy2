use super::*;

// Coordinates in a single joint system. u runs across the heading,
// v up the beds and t along the heading. x is the survey cross section.
struct Joints {
    frame: Frame,
    x: Vec3,
    spacing: f32,
    key: u32,
}

impl Joints {
    fn new(f: Frame, key: u32) -> Self {
        let slip = strata::fault(f.p).0;
        let grad = |d: Vec3| (strata::height_at(f.p+d,slip)-strata::height_at(f.p-d,slip))*0.5;
        // The men follow the dip across the drive. Along it they pick
        // out one continuous bench close to the grade of the survey.
        let dip = grad(f.q*Vec3::X).clamp(-0.125,0.125);
        let grade = grad(f.q*Vec3::Z).clamp(-0.003,0.003);
        let up = vec3(dip,1.,grade).normalize();
        // Take the nearer of the cave's two strikes, then square the
        // cross joints to it. The bearing is fixed for the whole cut.
        let strike = |a: f32| {
            let n = f.q.conjugate()*vec3(a.cos(),0.,a.sin());
            (n.z*n.x.signum()).atan2(n.x.abs())
        };
        let (a,b) = (strike(0.75),strike(2.06));
        let angle = if a.abs()<b.abs() {a} else {b};
        let skew = angle.signum()*angle.abs().clamp(0.105,0.34);
        let along = vec3(skew.cos(),0.,skew.sin()).cross(up).normalize();
        let axes = Mat3::from_cols(up.cross(along),up,along);
        let frame = Frame {p:f.p, q:f.q*Quat::from_mat3(&axes)};
        let x = axes.transpose()*Vec3::X;
        let spacing = 0.32 + 0.21*strata::strata(f.p).h;
        Self {frame,x,spacing,key}
    }

    fn joint(&self, i: i32) -> f32 {
        let mut r = Rng::new(&[self.key,74,i as u32]);
        (i as f32+r.range(-0.36,0.36))*self.spacing
    }

    // Bundle all the adjacent blocks needed in one bed into one cut.
    // If a sound outer stone would leave too large a recess, split it.
    fn limit(&self, r: &mut Rng, sign: f32, need: f32, strength: f32) -> (f32,bool) {
        let i = (need/self.spacing).round() as i32;
        let mut edge = i;
        while self.joint(edge)*sign<need*sign {edge+=sign as i32}
        let whole = self.joint(edge);
        let excess = (whole-need).abs();
        if excess > r.range(0.13,0.33)-strength {
            (need+sign*excess*r.range(0.09,0.52),true)
        } else {(whole,false)}
    }
}

impl Build<'_> {
    pub(super) fn adit(&mut self, f: Frame, l: f32, w: f32, h: f32) {
        let j = Joints::new(f,self.key);
        let x = j.x;
        let q = strata::height(f.p);
        let end = l*(f.q*Vec3::Z).dot(j.frame.q*Vec3::Z);
        let mut t0 = -end;
        while t0<end {
            let mut t1 = t0+self.r.range(0.73,1.42);
            if t1>end-0.42 {t1=end}
            let mid = 0.5*(t0+t1);
            // The overlap also keeps the distance field open to a
            // crawling body at the join between successive rounds.
            let reach = 0.5*(t1-t0)+0.22;
            let sole = 0.025;
            let mut bottom = sole;
            let mut first = true;
            loop {
                let bed = strata::bed(q+bottom+0.024);
                let mut top = (bed.hi-q).min(bottom+0.51+0.36*bed.h);
                // Thin leaves come away together, thick beds split.
                let min = if first {0.51} else {0.26};
                while top<bottom+min {
                    let next = strata::bed(q+top+0.012);
                    top = (next.hi-q).min(bottom+min+0.19*next.h);
                }
                let last = top>=sole+h-0.17;
                if last {
                    // A fractured cap comes out to the next parting.
                    // A sound one stops at the row of wedge holes.
                    let cap = strata::bed(q+top+0.025);
                    top = top.min(sole+h+self.r.range(-0.11,0.12));
                    if self.r.chance(0.24-0.9*bed.r) {
                        top = (cap.hi-q).min(top+self.r.range(0.085,0.26)).min(sole+h+0.26);
                    }
                }
                let lo = if first {sole} else {bottom-0.066};
                let v = (top+lo)*0.5;
                let dv = (top-lo)*0.5;
                let centre = -(x.z*mid+x.y*v)/x.x;
                let clear = if last {0.31} else {0.345};
                let extent = (clear+x.y.abs()*dv+x.z.abs()*(reach-0.15))/x.x;
                let (a,left) = j.limit(&mut self.r,-1.,centre-extent,bed.r);
                let (b,right) = j.limit(&mut self.r,1.,centre+extent,bed.r);
                let c = j.frame.at(0.5*(a+b),v,mid);
                let size = vec3((b-a)*0.5,dv,reach);
                let flags = u32::from(left) | u32::from(right)<<1 | u32::from(first)<<2;
                // The caves' broken block chips corners and splits a
                // weak bed in thinner leaves. The negative is a socket.
                let friable = self.r.chance((0.35-2.6*bed.r).clamp(0.13,0.66));
                let chip = if friable {self.r.range(0.009,0.021)} else {0.};
                let mut cut = Prim::block(c,j.frame.q,size,0,self.r.u(),0.006);
                cut.par.z=chip;
                let planes = if left || right {3} else {2};
                for _ in 0..32 {
                    let mut piece = cut.seed(self.r.u());
                    piece.par.x=planes as f32;
                    // Project the required strip onto each candidate
                    // fracture normal. Keep the longest safe prefix.
                    let count = crate::sdf::cuts(&piece).take_while(|&(n,d)| {
                        let m = n - x*(n.x/x.x);
                        let support = n.x*(centre-(a+b)*0.5) + n.x.abs()*0.295/x.x
                            + m.y.abs()*(dv-0.018) + m.z.abs()*(reach-0.117);
                        support+0.013<d
                    }).count();
                    if count>cut.par.x as usize {
                        piece.par.x=count as f32;
                        cut=piece;
                        if count==planes {break}
                    }
                }
                // Site foundations can extend several metres beyond the
                // opening. Excavate through them before fitting the mouth.
                self.out.add(cut.carve().mat(FRACTURE).tag(flags as f32,bed.h).layer(5));
                if first {
                    // Loose chips stop against the toes of the two faces.
                    for (u,k) in [(a,1.),(b,-1.)] {
                        let room = (u-centre).abs()-w*0.61;
                        let count = (room*reach*15.+self.r.f()) as i32;
                        for _ in 0..count {
                            let r = 0.012+self.r.f().powi(2)*0.095;
                            let at = mid+self.r.range(-0.38,0.38)*(t1-t0);
                            let side = u+k*(r+self.r.range(0.,0.16));
                            if (x.x*side+x.y*sole+x.z*at).abs()>0.284+r {
                                self.fragment(j.frame,side,sole-0.002,at,r,23);
                                self.out.prims.last_mut().unwrap().layer=6;
                            }
                        }
                    }
                }
                if last {break}
                first=false;
                bottom=top;
            }
            t0=t1;
        }
    }
}

impl Build<'_> {
    // Open one round at a time. The vault is the survey clearance, the
    // break is a set of negative stones bounded by actual bedding planes.
    pub(super) fn rounds(&mut self,f:Frame,l:f32,w:f32,h:f32) {
        let j=Joints::new(f,self.key);
        let mut start=0.32-l;
        while start<l-0.55 {
            let z0=start;
            let bed=strata::strata(f.at(0.,h,z0));
            start=(z0+self.r.range(1.25,2.85)+bed.h*0.68).min(l-0.21);
            let half=(start-z0)*0.5;
            let z=z0+half;
            let soft=self.r.chance((0.43-1.6*bed.r).clamp(0.08,0.59));
            let side=if self.r.chance(0.5){1.}else{-1.};
            let cap=self.r.range(0.06,0.31)+if soft {0.42}else{0.};
            let cut=f.at(side*w*0.17,h-0.32,z);
            self.out.add(Prim::block(cut,j.frame.q,vec3(w*0.86,cap+0.32,half+0.17),
                5,self.r.u(),0.024).carve().mat(FRACTURE).tag(0.,bed.h).layer(1));
            for k in [-1.,1.] {
                let loose=soft && side==k;
                let mut y=0.21;
                while y<h-0.48 {
                    let band=strata::bed(strata::height(f.at(k*w,y,z)));
                    let depth=(band.hi-strata::height(f.at(k*w,y,z))).clamp(0.48,1.15);
                    let out=if loose {self.r.range(0.37,0.78)}else{self.r.range(0.055,0.31)};
                    let at=f.at(k*(w-0.136),y+depth*0.5,z);
                    self.out.add(Prim::block(at,j.frame.q,vec3(out+0.16,depth*0.55,half+0.14),
                        4,self.r.u(),0.011).carve().mat(FRACTURE).tag(0.,band.h).layer(1));
                    y+=depth;
                }
                if loose {
                    // The scars and the corresponding detached cap lie
                    // on the same side. Keep the haulage strip clear.
                    for _ in 0..9 {
                        let r=self.r.range(0.053,0.36).min(w*0.24);
                        let x=(w-self.r.range(0.,0.36)).max(0.39+r);
                        let dz=self.r.range(-half,half);
                        self.fragment(f,k*x,0.,z+dz,r,23);
                    }
                }else if self.r.chance(0.25){
                    for i in 0..3 {
                        let y=0.78+i as f32*0.33;
                        self.out.add(Prim::pipe(f.at(k*(w-0.18),y,z0),f.at(k*(w+0.49),y,z0+0.29),
                            0.035,0.,0.003).carve().mat(23).layer(2));
                    }
                }
            }
        }
    }
}
