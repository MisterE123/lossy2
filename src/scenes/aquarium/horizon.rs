//! Low-detail answer for the gap between the splat cache and the horizon.
//! Bin by bearing, with room for the walk before the next plan arrives.
//! The near field always wins. No second representation for collisions.
use super::*;
const N:usize=512;
const RANGE:i64=1250;
struct Bearings { at:Vec3, bins:[Vec<[u32;8]>;N] }
impl Bearings{
    fn put(&mut self,p:Vec3,r:f32,words:[u32;5]){
        let delta=p-self.at;
        let d=delta.x.hypot(delta.z);
        if d>RANGE as f32+r || d+r<22. {return;}
        let angle=delta.z.atan2(delta.x);
        let step=2.*PI/N as f32;
        let half=if d<=r+16. {PI}else{((r+16.)/d).asin()};
        let lo=((angle-half)/step).floor() as i32;
        let hi=(((angle+half)/step).ceil() as i32).min(lo+N as i32);
        let mut record=[0;8];
        record[..3].copy_from_slice(&p.to_array().map(f32::to_bits));
        record[3..].copy_from_slice(&words);
        for i in lo..hi{self.bins[i.rem_euclid(N as i32) as usize].push(record)}
    }
}

pub(super) fn distant(seed:u32,origin:[i64;2],at:Vec3,o:&mut Plan){
    let mut b=Bearings{at,bins:std::array::from_fn(|_|Vec::new())};
    let lots:Vec<_>=survey(seed,origin[0]+at.x.round() as i64,origin[1]+at.z.round() as i64,RANGE+50).collect();
    for s in &lots{
        for j in &s.joins{
            let r=j.bounds();
            let (x,z)=s.turn(r.x,r.z);
            let p=vec3((s.x-origin[0]) as f32+x,4.42,(s.z-origin[1]) as f32+z);
            b.put(p,j.len,[2.8f32.to_bits(),(j.len/2.).to_bits(),3f32.to_bits(),4f32.to_bits(),8193+(s.quarter+j.dir)%4]);
        }
        for w in &s.wings{
            let f=frame(s,w,origin);
            let depth=(w.front-w.back)*0.5;
            let p=f.at(0.,w.roof,(w.back+w.front)*0.5);
            let q=(s.quarter+w.axis)%4;
            let width=w.width*0.5;
            let pitch=if w.trunk(){w.width/(w.width/5.).round()}else{w.pitch(w.width)};
            if s.lantern(w){
                let sign=1.;
                let c=f.at(sign*(width+7.),w.deck+6.4,-s.depth*0.5);
                let r=s.depth*0.5+6.;
                let bearing=(s.quarter+1)%4;
                b.put(c,r.hypot(7.),[r.to_bits(),7f32.to_bits(),(r/4.).to_bits(),w.deck.to_bits(),bearing+513]);
            }
            let form=if w.trunk(){0}else if w.plant{2048}else if w.radius>0. && w.levels>=2 {4096}else{1024};
            let flags=form+q+4*(w.theatre as u32)+8*(w.old as u32)+16*(w.key%3)+64*(w.key%5)
                +if w.trunk(){0}else{((w.radius as u32*2)<<14)+(w.levels<<19)};
            b.put(p,width.hypot(depth),[width.to_bits(),depth.to_bits(),pitch.to_bits(),w.deck.to_bits(),flags+1]);
        }
    }
    for l in campus::lots(seed,origin[0]+at.x.round() as i64,origin[1]+at.z.round() as i64,RANGE){
        parking::standards(l,&lots,|x,z,h,_,on|{
            if on{b.put(vec3((l.x-origin[0]) as f32+x,h-0.34,(l.z-origin[1]) as f32+z),4.,[0;5])}
        });
    }
    // Scene-specific extension of the field index, as for the rock map.
    let table=&mut o.geology;
    table.resize(N+1,0);
    for (k,bin) in b.bins.iter().enumerate(){
        table[k]=table.len() as u32;
        table.extend(bin.iter().flatten());
    }
    table[N]=table.len() as u32;
}

// Keep the room key through the silhouette, bands and door reveal.
// An area query never needs to enumerate tanks, seats or drainage.
impl Wing {
    pub(super) fn pitch(&self,width:f32)->f32{
        let pitch=if self.old{2.3}else if self.radius>3.{4.2}else{5.5};
        width/(width/pitch).ceil()
    }
}
impl Build<'_> {
    pub(super) fn mass(&mut self,s:&Campus,w:&Wing,f:F){
        let (u,v,h)=(w.width/2.,(w.front-w.back)*0.5,w.roof);
        let g=f.sub(0.,0.,w.front-v,0.);
        let wall=if w.old{BRICK}else if w.trunk(){FRAME}else{WALL};
        self.b(g,[0.,h/2.,0.],[2.*u,h+0.52,2.*v],wall);
        if s.lantern(w){
            self.b(f,[u+7.,w.deck/2.+3.2,-s.depth/2.],[14.,w.deck+6.4,s.depth+12.],FRAME)
        }
        if w.radius>0. && w.levels>=2{
            self.pipe(g,[0.,h,0.],[0.,h+2.47,0.],w.radius+1.36,STEEL)
        }else if !w.trunk() && (w.old || w.plant || w.theatre){
            self.b(g,[0.,h+0.77,0.],[u*1.56,1.7,v*1.62],if w.plant{STEEL}else{wall});
        }
        if w.trunk(){
            let n=(w.width/5.).round() as u32;
            for k in 0..=n{
                if w.old && k%2==1{continue}
                let x=w.width*k as f32/n as f32-u;
                let top=h+1.1+(2.+(w.key%5) as f32)*(0.48+0.52*(PI*x/u).cos());
                if w.key%3==0{self.b(f,[x,(h+top)/2.,w.front-2.],[1.25,top-h,4.],wall)}
                else{self.pipe(f,[x,h,w.front-2.],[x,top,w.front-2.],0.092,STEEL);
                    self.b(f,[x,top,w.front-2.],[0.2,0.21,0.2],BEACON)}
            }
        }
        for i in 0..4{
            let side=i%2==1;
            let (a,b)=if side{(v,u)}else{(u,v)};
            let face=g.sub(0.,0.,0.,i as f32*RIGHT);
            if i==0{self.b(face,[0.,1.55,b+0.1],[3.41,3.1,0.23],GUIDE)}
            if (i>0 && (w.trunk() || w.theatre)) || w.plant || (side && w.key%3==1){continue}
            let start=if w.trunk() && !w.theatre {0.66}else{3.59};
            self.b(face,[0.,(h-0.86+start)/2.,b+0.03],[2.*a-0.24,h-0.86-start,0.15],GUIDE);
        }
    }
}
