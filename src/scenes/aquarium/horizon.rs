//! Low-detail answer for the gap between the splat cache and the horizon.
//! Bin by bearing, with room for the walk before the next plan arrives.
//! The near field always wins. No second representation for collisions.
use super::*;
const N:usize=128;
const RANGE:i64=475;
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
        for w in &s.wings{
            let f=frame(s,w,origin);
            let depth=(w.front-s.back())*0.5;
            let p=f.at(0.,w.roof,(s.back()+w.front)*0.5);
            let q=(s.quarter+if w.reverse{2}else{0})%4;
            let width=w.width*0.5;
            let pitch=w.width/(w.width/5.).round();
            if s.lantern(w){
                let sign=if w.reverse{-1.}else{1.};
                let c=f.at(sign*(width+7.),w.deck+6.4,-s.depth*0.5);
                let r=s.depth*0.5+6.;
                let bearing=(s.quarter+1)%4;
                b.put(c,r.hypot(7.),[r.to_bits(),7f32.to_bits(),(r/4.).to_bits(),w.deck.to_bits(),bearing+513]);
            }
            let flags=q+4*(w.theatre as u32)+8*(w.old as u32)+16*(w.key%3)+64*(w.key%5);
            b.put(p,width.hypot(depth),[width.to_bits(),depth.to_bits(),pitch.to_bits(),w.deck.to_bits(),flags+1]);
        }
    }
    let field=Aabb::around(at,Vec3::splat(RANGE as f32));
    let mut lamps=Plan::default();
    Build{o:&mut lamps,key:seed}.parking(seed,origin,&field,Detail::Skyline,&lots);
    for l in &lamps.lights {b.put(l.pos,4.,[0;5])}
    // Scene-specific extension of the field index, as for the rock map.
    let table=&mut o.geology;
    table.resize(N+1,0);
    for (k,bin) in b.bins.iter().enumerate(){
        table[k]=table.len() as u32;
        table.extend(bin.iter().flatten());
    }
    table[N]=table.len() as u32;
}
