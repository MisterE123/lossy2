use super::*;

impl Build<'_> {
    // Wall with a list of clear intervals. Finish each return with a jamb
    // instead of cutting through the fittings of a neighbouring room.
    pub(super) fn wall(&mut self,f:F,start:f32,end:f32,h:f32,holes:&[(f32,f32,f32)],m:u32){
        let mut x=start;
        for &(c,w,top) in holes{
            let a=c-w*0.5;let b=c+w*0.5;
            self.b(f,[(a+x)*0.5,h*0.5,0.],[a-x,h,0.23],m);
            self.b(f,[c,(top+h)*0.5,0.],[w,h-top,0.23],m);
            if top<h-0.1 {self.b(f,[c,top,0.],[w+0.17,0.13,0.32],FRAME);}
            for side in [a,b] {self.b(f,[side,top*0.5,0.],[0.12,top,0.32],FRAME)}
            x=b;
        }
        self.b(f,[(end+x)*0.5,h*0.5,0.],[end-x,h,0.23],m)
    }
    // Every cut leaves convex offcuts. The lower slab has holes only at
    // the sunken baths. The upper slab also admits the open sky and the
    // individually framed tall roofs.
    pub(super) fn skin(&mut self,s:&Campus,g:F,full:bool){
        let h=s.history;
        if full{
            for p in subtract(&s.hull,s.wings.iter().filter(|w|w.cut>0.).map(|w|w.site.corners()).chain(s.garage.filter(|b|b.down>0).map(|b|b.site.corners()))){
                self.slab(g,&p,-0.168,0.34,if h.age>0.59{PINK}else{TILE});
            }
        }
        for p in subtract(&s.hull,s.paving.iter().copied().chain(s.wings.iter().map(|w|w.site.corners()))){
            self.slab(g,&p,h.roof+0.16,0.37,if h.wear>0.55{CONCRETE}else{WALL});
        }
    }
    pub(super) fn slab(&mut self,g:F,p:&[P],y:f32,depth:f32,m:u32){
        for i in 2..p.len(){
            let points=[p[0],p[i-1],p[i]];
            let mut longest=0.;let mut at=0;
            for j in 0..3{
                let len=points[j].sub(points[(j+1)%3]).len();
                if len>longest{longest=len;at=j}
            }
            if longest<0.013{continue}
            let a=points[at];let b=points[(at+1)%3];let c=points[(at+2)%3];
            let e=b.sub(a).mul(1./longest);
            let foot=a.add(e.mul(c.sub(a).dot(e)));
            let altitude=c.sub(foot);
            let h=altitude.len();
            if h<0.003{continue}
            let v=vec3(altitude.x,0.,altitude.z)/h;
            for base in [a,b]{
                let d=base.sub(foot);let l=d.len();
                if l<0.003{continue}
                let u=vec3(d.x,0.,d.z)/l;
                let q=Quat::from_mat3(&Mat3::from_cols(u,v,u.cross(v))).normalize();
                let mid=base.add(c).mul(0.5);
                // A triangular offcut's enclosing rectangle can extend
                // across several adjoining properties. Keep the actual
                // triangle bounds for the field and the streaming query.
                let mut slab=Prim::prism(g.at(mid.x,y,mid.z),g.q*q,vec3(l/2.,h/2.,depth/2.),0.019);
                let [p,q,r]=[base,foot,c].map(|a|g.at(a.x,y,a.z));
                let pad=vec3(0.027,depth/2.+0.027,0.027);
                slab.lo=p.min(q).min(r)-pad;
                slab.hi=p.max(q).max(r)+pad;
                self.add(slab,m)

            }
        }
    }
    pub(super) fn fabric(&mut self,s:&Campus,f:F,len:f32,retain:f32){
        let h=s.history;
        let n=(len/h.grid).ceil() as i32;
        let pitch=len/n as f32;
        let band=if retain>0.44 {BRONZE}else{STEEL};
        let face=if h.age>0.5{GLAZE}else{WALL};
        self.b(f,[0.,h.roof-0.25,0.],[len+0.28,0.55,0.39],band);
        for i in 0..=n{
            let x=i as f32*pitch-len/2.;
            self.pipe(f,[x,0.,0.],[x,h.roof,0.],0.145+h.age*0.145,face);
            self.pipe(f,[x,0.,0.],[x,0.52,0.],0.325+h.age*0.1,band);
            self.b(f,[x,h.roof-0.59,0.],[0.82,0.43,0.71],band);
            if i==n{break}
            let c=x+pitch/2.;
            if retain>0.48 && pitch>3.9 && i%3!=1{
                let h0=if retain>0.81{h.roof-0.4}else{2.5+1.6*retain};
                self.b(f,[c,h0/2.,0.],[pitch,h0,0.28],if h.wear>0.47{BRICK}else{face});
                self.b(f,[c,1.76,0.],[pitch-1.1,1.72,0.37],MURAL);
                if i%2==0{self.bench(f,c,0.78,pitch-1.3)}
            }
            if i%2==0{
                self.strip(f,[c,h.roof-0.64,0.],pitch.min(3.)*0.78,if h.tide>0.61{COLD*6.}else{WHITE*5.})
            }
        }
    }
    pub(super) fn house(&mut self,s:&Campus,w:&Wing,f:F,detail:Detail){
        let (u,v)=(w.width/2.,w.front);
        let h=w.roof;let old=w.age>0.54;
        let metal=if old{BRONZE}else{STEEL};
        let exhibit=w.bank() || w.radius>0. || w.lagoon();
        let brick=if exhibit{FRAME}else if old{BRICK}else if w.light<0.26{FRAME}else{WALL};
        let soffit=if exhibit{FRAME}else if s.history.wear>0.56{CONCRETE}else{WALL};
        let count=((w.width/w.span).ceil() as usize*3).clamp(6,30);
        let step=w.width/count as f32;
        // A raised span changes the silhouette and the depth of the girder
        // above the top gallery. Plate slope comes from its two supports.
        for j in 0..count{
            let x=-u+step*j as f32;
            let p=w.crown(x/u);let q=w.crown((x+step)/u);
            let rot=f.q*Quat::from_rotation_z((q-p).atan2(step));
            self.add(Prim::cuboid(f.at(x+step/2.,(p+q)/2.,0.),rot,
                vec3(step.hypot(q-p)/2.+0.075,0.165,v+0.08),0.015),soffit);
            for side in [-1.,1.]{
                let top=p.max(q);let sill=h.min(s.history.roof)-0.33;
                self.b(f,[x+step/2.,(top+sill)/2.,side*v],[step+0.03,top-sill,0.27],brick);
            }
        }
        for side in [-1.,1.]{
            let top=s.history.roof.max(w.crown(side));
            let low=h.min(s.history.roof)-0.32;
            self.b(f,[side*u,(top+low)/2.,0.],[0.24,top-low,2.*v],brick);
        }
        if detail!=Detail::Inside{return}
        let n=(v*2./w.span).ceil() as usize;
        for j in 0..=n{
            let z=(2.*v-0.64)*(j as f32/n as f32-0.5);
            self.b(f,[0.,h-0.18,z],[w.width,0.35,0.23],metal);
            for side in [-1.,1.]{
                let x=side*(u-0.32);
                if z.abs()>2.4{
                    self.pipe(f,[x,-w.cut,z],[x,h,z],0.12+0.12*w.age,metal);
                    self.pipe(f,[x,-w.cut,z],[x,0.56-w.cut,z],0.3,if old{GLAZE}else{CONCRETE});
                }
                if w.bow>0.47{
                    self.add(Prim::bezier(f.at(x,h-1.55,z),f.at(x*0.54,h+1.07,z),f.at(0.,h-0.14,z),0.116,0.077,1.),metal)
                }else{
                    for k in 0..3{
                        let a=x*k as f32/3.;let b=x*(k+1) as f32/3.;
                        self.rod(f,[a,h-0.24,z],[b,w.crown(b/u)-0.12,z],if w.load>0.63{0.038}else{0.088},metal);
                        self.rod(f,[a,h-0.2,z],[a,w.crown(a/u)-0.09,z],0.044,metal);
                    }
                }
            }
            if j<n && (!exhibit || j%3==0){
                self.strip(f,[if j%2==0{u*0.6}else{-u*0.6},h-0.53,z],w.span*0.32,
                    (if old{WHITE}else{COLD})*if exhibit{0.39}else{1.8+w.light*7.});
            }
        }
        for q in 0..4{
            let (half,b)=if q%2==0{(u,v)}else{(v,u)};
            let g=f.sub(0.,0.,0.,q as f32*RIGHT).sub(0.,0.,b,0.);
            let top=h.max(s.history.roof);
            let mut open=(half*(1.-w.partition(q))).max(1.96);
            if exhibit{open=open.min(2.05+w.light*1.78)}
            if w.works() && q==2{open=half-0.46}
            if w.cut>0.{
                let mut ports=vec![];
                if q%2==0{ports.push((-4.52,2.52,w.cut+3.14))}
                self.wall(g.sub(0.,-w.cut,0.,0.),-half,half,top+w.cut,&ports,brick);
                continue
            }
            let m=if w.old && q%2==0 {GLAZE}else{brick};
            if w.stage() && q==2 || w.works() && q%2==1{
                self.b(g,[0.,top/2.,0.],[2.*half,top,0.29],m);
            }else{
                let doors=if w.works() && q==2{vec![(-w.loading(),3.82,3.7)]}
                    else{vec![(0.,open*2.,(3.23+w.light*3.7).min(h-0.51))]};
                self.wall(g,-half,half,top,&doors,m);
                for sign in [-1.,1.]{
                    let len=half-open;
                    if len<1.3{continue}
                    self.b(g,[sign*(half-len/2.),0.19,0.],[len,0.31,0.35],metal);
                    if len>4.{
                        self.b(g,[sign*(half-len/2.),1.92,0.15],[len-1.,1.99,0.12],MURAL);
                    }
                }
            }
            if q==0{
                self.strip(g,[0.,3.04,0.37],2.26,WHITE*if exhibit{0.62}else{2.7});
                self.b(g,[open+0.09,1.63,0.19],[0.47,0.66,0.14],GUIDE);
                let label=if w.works(){"Water treatment"}else if w.stage(){"Theatre"}else if w.radius>0.{"Deep water"}
                    else if w.bank(){"Inspection walk"}else if w.lagoon(){"Tidal court"}else{"West collection"};
                self.note(g,[open,1.63,0.31],label,if w.old{"Original wing. The brass line marks the old threshold."}else{"Public gallery. Leave the marked route clear."});
                self.b(g,[0.,0.032,0.],[open*2.,0.027,0.17],if w.old{BRONZE}else{STRIPE})
            }
        }
        self.programme(s,w,f)
    }
}

pub(super) fn subtract(hull:&[P],cuts:impl Iterator<Item=[P;4]>)->Vec<Vec<P>>{
    let mut pieces=vec![hull.to_vec()];
    for r in cuts{
        let mut next=Vec::new();
        for mut p in pieces{
            let planes=[0,1,2,3].map(|i|{
                let edge=r[(i+1)%4].sub(r[i]);
                let n=pt(edge.z,-edge.x).mul(1./edge.len().max(0.0001));
                (n,r[i].dot(n))
            });
            if planes.iter().any(|(n,k)|p.iter().all(|a|a.dot(*n)>=*k-0.0002)){next.push(p);continue}
            for (n,k) in planes{
                let outside=campus::clip(&p,n.mul(-1.),-k);
                if outside.len()>=3{next.push(outside)}
                p=campus::clip(&p,n,k);
                if p.len()<3{break}
            }
        }
        pieces=next
    }
    pieces
}
