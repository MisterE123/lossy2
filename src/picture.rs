//! Player choices. Quality keeps its scene-specific defaults until detail is set by hand.
use crate::engine::Quality;
#[derive(Clone,Copy,PartialEq)]
pub struct Picture {
    pub q: Quality, pub detail: Option<f32>, pub aim: u32, pub floor: f32, pub angle: u32, pub full: bool, pub wait: bool, pub light: u32,
}
const PRESETS: [(&str,Quality);3] = [("Low",Quality::LOW),("Medium",Quality { pool:18_000_000, slots:7, shadow:1536, reach:2.1, close:5.0, ..Quality::HIGH }),("High",Quality::HIGH)];
pub const ITEMS: [(&str,&str,&str);10] = [
    ("PRESET","Preset","Detail, splats and shadows change together on return"),
    ("AIM","Pictures a second","Higher rates leave less time for detail"),
    ("SHARPNESS","Least sharpness","More pixels cost time on every picture"),
    ("DETAIL","Fine detail","A longer reach needs more splats"),
    ("SPLATS","Splats kept","Pool and work buffers · changes on return"),
    ("SHADOW","Shadow size","Larger maps take time and memory · changes on return"),
    ("ANGLE","Angle of view","A wider view shows more at once"),
    ("FULLSCREEN","Full screen","A larger window can cost more time"),
    ("VSYNC","Wait for screen","Waiting avoids tearing but may add delay"),
    ("BRIGHTNESS","Brightness","Bright light can wash out pale rock"),
];
fn cycle<T:Copy+PartialEq>(v:&[T], now:T, d:i32)->T {
    let i = v.iter().position(|x| *x==now).unwrap_or(0);
    v[(i as i32+d).rem_euclid(v.len() as i32) as usize]
}
impl Picture {
    pub fn new(q: Quality) -> Self { Self { q, detail:None, aim:60, floor:0.6, angle:66, full:false, wait:true, light:100 } }
    fn preset(self) -> Option<usize> { PRESETS.iter().position(|p| self==Self::new(p.1)) }
    pub fn lower(&mut self) -> bool {
        let k = if self.q.pool > 18_000_000 || self.q.slots > 7 { 1 } else if self.q != Quality::LOW { 0 } else { return false };
        self.q = PRESETS[k].1; self.detail = None; true
    }
    pub fn reach(self, bodies:bool) -> f32 { self.detail.unwrap_or(if bodies { self.q.cast().reach } else { self.q.reach }) }
    pub fn value(self,i:usize,bodies:bool)->String {
        let on = |b| if b { "On" } else { "Off" };
        match i {
            0 => self.preset().map_or("Own",|k| PRESETS[k].0).into(),
            1 => if self.aim==0 { "Screen".into() } else { self.aim.to_string() },
            2 => format!("{:.0} %",self.floor*100.0),
            3 => format!("{:.1}",self.reach(bodies)),
            4 => format!("{} M   ·   {:.2} GB",self.q.pool/1_000_000,self.q.splat_bytes() as f64 / 1e9),
            5 => self.q.shadow.to_string(), 6 => format!("{}°",self.angle),
            7 => on(self.full).into(), 8 => on(self.wait).into(), _ => format!("{} %",self.light)
        }
    }
    pub fn change(&mut self,i:usize,d:i32,bodies:bool) {
        match i {
            0 => { *self=Self::new(PRESETS[(self.preset().unwrap_or(if d>0 {2} else {0}) as i32+d).rem_euclid(3) as usize].1); }
            1 => self.aim=cycle(&[30,40,60,0],self.aim,d),
            2 => self.floor=cycle(&[0.5,0.6,0.75,1.0],self.floor,d),
            3 => self.detail=Some(cycle(&[0.8,1.0,1.2,1.5,1.8,2.0,2.1,2.2,2.5,3.0],self.reach(bodies),d)),
            4 => self.q.pool=cycle(&[6,12,18,24,32,40],self.q.pool/1_000_000,d)*1_000_000,
            5 => self.q.shadow=cycle(&[512,1024,1536,2048,3072,4096],self.q.shadow,d),
            6 => self.angle=55+(self.angle as i32-55+d).rem_euclid(36) as u32,
            7 => self.full=!self.full, 8 => self.wait=!self.wait,
            _ => self.light=50+(self.light as i32-50+10*d).rem_euclid(110) as u32
        }
    }
    fn path()->std::path::PathBuf { std::env::current_exe().unwrap().with_file_name("Lossy 2 settings.txt") }
    pub fn read(q:Quality,script:bool)->(Self,f32,bool,bool) {
        let mut seen=false;
        let mut p=Self::new(q); let (mut volume,mut mute)=(1.0,false);
        let file=Self::path();
        let mut set=|key:&str,t:&str| {
            let v=t.parse::<u32>().unwrap_or(u32::MAX);
            match key {
                "PRESET" => if let Some(x)=PRESETS.iter().find(|x| x.0.eq_ignore_ascii_case(t)) { p.q=x.1; p.detail=None; },
                "AIM" if matches!(v,0|30|40|60) => p.aim=v,
                "SHARPNESS" if matches!(v,50|60|75|100) => p.floor=v as f32/100.0,
                "DETAIL" => if let Ok(x)=t.parse::<f32>() { if (0.8..=3.0).contains(&x) { p.detail=Some(x); } },
                "SPLATS" if matches!(v,6|12|18|24|32|40) => p.q.pool=v*1_000_000,
                "SHADOW" if matches!(v,512|1024|1536|2048|3072|4096) => p.q.shadow=v,
                "ANGLE" if (55..=90).contains(&v) => p.angle=v,
                "FULLSCREEN" if v<=1 => p.full=v==1, "VSYNC" if v<=1 => p.wait=v==1,
                "BRIGHTNESS" if (50..=150).contains(&v) && v%10==0 => p.light=v,
                "VOLUME" => if let Ok(x)=t.parse::<f32>() { if (0.03..=3.2).contains(&x) { volume=x; } },
                "CAVING_SEEN" if v<=1 => seen=v==1,
                "MUTE" if v<=1 => mute=v==1, _ => {}
            }
        };
        if !script {
            if let Ok(bytes)=std::fs::read(&file) {
                for l in String::from_utf8_lossy(&bytes).lines() { if let Some((k,v))=l.split_once('=') { set(k.trim(),v.trim()); } }
            } else if !file.exists() {
                if let Ok(t)=std::fs::read_to_string(file.with_file_name("Lossy 2 volume.txt")) {
                    let mut words=t.split_whitespace(); set("VOLUME",words.next().unwrap_or("")); if words.next()==Some("muted") { set("MUTE","1"); }
                }
            }
        }
        for (k,_,_) in ITEMS { if let Ok(v)=std::env::var(format!("LOSSY_{k}")) { set(k,&v); } }
        (p,volume,mute,seen)
    }
    pub fn save(self,volume:f32,mute:bool,seen:bool) {
        let base=PRESETS.iter().find(|x| x.1.slots==self.q.slots).unwrap().0;
        let mut t=format!("PRESET={base}\nAIM={}\nSHARPNESS={:.0}\nSPLATS={}\nSHADOW={}\n",self.aim,self.floor*100.0,self.q.pool/1_000_000,self.q.shadow);
        if let Some(d)=self.detail { t+=&format!("DETAIL={d}\n"); }
        t+=&format!("ANGLE={}\nFULLSCREEN={}\nVSYNC={}\nBRIGHTNESS={}\nVOLUME={volume}\nMUTE={}\n",self.angle,self.full as u8,self.wait as u8,self.light,mute as u8);
        if seen { t+="CAVING_SEEN=1\n"; }
        let _=std::fs::write(Self::path(),t);
    }
}
