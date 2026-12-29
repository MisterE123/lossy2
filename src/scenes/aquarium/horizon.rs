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
    for s in survey(seed,origin[0]+at.x.round() as i64,origin[1]+at.z.round() as i64,RANGE){
        let g=root(&s,origin);
        for (a,c) in s.fronts(){
            let (f,len)=g.line(a,c);
            let q=(f.yaw()/RIGHT).round() as i32;
            let flags=q.rem_euclid(4) as u32+8*(s.history.age>0.54) as u32;
            b.put(f.at(0.,s.history.roof,-1.),len*0.5+1.,
                [(len*0.5).to_bits(),1f32.to_bits(),s.history.grid.to_bits(),4f32.to_bits(),flags+1]);
        }
        parking::standards(&s,|p,h,_,on|{
            if on{b.put(g.at(p.x,h-0.34,p.z),4.,[0;5])}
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
