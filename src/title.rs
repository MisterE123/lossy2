//! The seed is an unsigned decimal modulo 2^30 or FNV-1a over the exact UTF-8 bytes.
use super::*;
use crate::{mode::Mode, saves::Point};
use winit::keyboard::KeyCode as K;
pub const MASK: u32 = (1 << 30) - 1;
pub fn number(t: &str) -> u32 {
    if t.bytes().all(|b| b.is_ascii_digit()) {
        t.bytes().fold(0u32, |n,b| n.wrapping_mul(10).wrapping_add((b-b'0') as u32)) & MASK
    } else { crate::saves::sum(t) & MASK }
}
fn chance() -> u32 {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    crate::saves::sum(&format!("{n:x}")) & MASK
}
pub fn scripted(args: &[String], set: impl Fn(&str)->bool) -> bool {
    args.iter().any(|s| matches!(s.as_str(), "--scene" | "--seed" | "--pos" | "--out")) ||
        ["LOSSY_KEYS", "START", "ROUTE", "END", "SHOTS"].iter().any(|s| set(s))
}
/// Only the first reading requires acknowledgement. A visit from the menu never times out.
#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Caving { First, Again, Manual }
impl Caving {
    pub fn startup(direct:bool,seen:bool)->Option<Self> {
        if direct { None } else if seen { Some(Self::Again) } else { Some(Self::First) }
    }
    pub fn done(self,seconds:f32,pressed:bool)->bool {
        match self {
            Self::First=>pressed && seconds>=1.0,
            Self::Again=>pressed || seconds>=3.0,
            Self::Manual=>pressed,
        }
    }
}
#[cfg(windows)]
fn clipboard(write: Option<&str>) -> Option<String> {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name="user32")] extern "system" {
        fn GetActiveWindow() -> Handle;
        fn OpenClipboard(w: Handle) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn GetClipboardData(format: u32) -> Handle;
        fn SetClipboardData(format: u32, h: Handle) -> Handle;
    }
    #[link(name="kernel32")] extern "system" {
        fn GlobalAlloc(flags: u32, size: usize) -> Handle;
        fn GlobalFree(h: Handle) -> Handle;
        fn GlobalSize(h: Handle) -> usize;
        fn GlobalLock(h: Handle) -> *mut u16;
        fn GlobalUnlock(h: Handle) -> i32;
    }
    unsafe {
        if OpenClipboard(GetActiveWindow()) == 0 { return None; }
        let result = if let Some(t) = write {
            let wide: Vec<_> = t.encode_utf16().chain([0]).collect();
            let h = GlobalAlloc(2, wide.len()*2);
            let p = GlobalLock(h);
            if !p.is_null() { p.copy_from_nonoverlapping(wide.as_ptr(), wide.len()); GlobalUnlock(h); }
            if p.is_null() || EmptyClipboard() == 0 || SetClipboardData(13,h).is_null() { GlobalFree(h); None } else { Some(t.into()) }
        } else {
            let h = GetClipboardData(13); let p = GlobalLock(h);
            if p.is_null() { None } else {
                let v = std::slice::from_raw_parts(p, GlobalSize(h)/2);
                let t = String::from_utf16_lossy(v.split(|c| *c == 0).next().unwrap_or_default());
                GlobalUnlock(h); Some(t)
            }
        };
        CloseClipboard(); result
    }
}
#[cfg(not(windows))] fn clipboard(_: Option<&str>) -> Option<String> { None }
#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Screen { Title, Pause, New, Places, Worlds, Picture, Keys }
use Screen::*;
#[derive(Clone,Copy,PartialEq)]
enum Action { Read, Open(Screen), Resume(usize), Begin, Copy, Draw, Seed, Mode, Place(usize), Adjust(usize), Volume, Do(Pick), Back }
#[derive(Clone)] struct Line(Action,String,String);
pub struct Deck {
    pub caving: Option<Caving>, pub page: Screen, pub at: usize, stack: Vec<(Screen,usize)>, pub worlds: Vec<Point>,
    pub place: usize, pub mode: Mode, pub input: String, pub editing: bool, random: u32, before: String,
    pub seed: u32, pub word: String, pub picture: crate::picture::Picture, pub bodies: bool, pub notice: String,
}
impl Deck {
    pub fn new() -> Self {
        Self { caving:None, page:Title, at:0, stack:vec![], worlds:vec![], place:0, mode:Mode::Survival, input:String::new(), editing:false, random:chance(), before:String::new(),
            seed:0, word:String::new(), picture:crate::picture::Picture::new(crate::engine::Quality::HIGH), bodies:true, notice:String::new() }
    }
    pub fn root(&mut self,page:Screen) { self.caving=None; self.stack.clear(); self.page=page; self.at=0; self.editing=false; self.notice.clear(); }
    pub fn chosen(&self)->u32 { if self.input.is_empty() { self.random } else { number(&self.input) } }
    pub fn name(&self)->String { if self.input.bytes().all(|b| b.is_ascii_digit()) { String::new() } else { self.input.clone() } }
    fn offset(&self)->f32 { if self.page==Pause {740.0} else {340.0} }
    pub fn split(&self,left:f32,right:f32)->f32 { left+(right-left)*(self.offset()+150.0)/1140.0 }
    fn lines(&self,volume:f32)->Vec<Line> {
        use Action::*;
        let mut v=vec![];
        let mut row=|a,t:&str,h:&str| v.push(Line(a,t.into(),h.into()));
        let saved=|p:&Point| {
            let name=PLACES.iter().find(|q| q.0==p.id).map_or(p.id.as_str(),|q| q.1);
            let ago=p.ago(crate::saves::now());
            if self.page==Worlds { return format!("{name}   ·   {:?}   ·   {ago}",p.mode); }
            format!("{name}   ·   {}   ·   {:?}   ·   {}",p.seed,p.mode,ago)
        };
        match self.page {
            Title | Pause => {
                if self.page==Title {
                    if let Some(p)=self.worlds.first() { row(Resume(0),"Go on",&saved(p)); }
                } else {
                    row(Do(Pick::Close),"Go on","");
                    let w=if self.word.is_empty() { String::new() } else { format!(" ({})",self.word) };
                    row(Copy,&format!("This world: seed {}{w}",self.seed),"Copy   ·   Ctrl+C");
                    row(Do(Pick::Checkpoints),"Checkpoints","F9"); row(Do(Pick::Spots),"Spots in this place","T");
                    row(Open(Places),"Change place","Keep this seed");
                }
                row(Open(New),"New world","");
                if self.page==Title { row(Open(Worlds),"Worlds",&format!("{} saved",self.worlds.len())); }
                row(Open(Picture),"Picture","");
                row(Volume,"Volume",&format!("{:.0} %",volume*100.0));
                row(Open(Keys),"Keys",""); row(Do(Pick::Credits),"Credits","");
                if self.page==Pause { row(Do(Pick::Title),"Back to title",""); }
                row(Do(Pick::Quit),"Leave","");
                if self.page==Title { row(Read,"Before you go caving",""); }
            }
            New => {
                row(Open(Places),"Place",PLACES[self.place].1);
                let t=if self.editing { format!("{}│",self.input) } else if self.input.is_empty() { "By chance".into() } else { self.input.clone() };
                row(Seed,"Seed",&t); row(Draw,"Another one",&format!("Seed {}",self.chosen()));
                row(Mode,"Mode",&format!("{:?}",self.mode));
                row(Begin,"Begin",&format!("{}   ·   {}",PLACES[self.place].1,self.chosen()));
            }
            Places => for (k,p) in PLACES.iter().enumerate() { row(Place(k),p.1,p.2); },
            Worlds => for (k,p) in self.worlds.iter().enumerate() { row(Resume(k),&format!("Seed {}",p.seed),&saved(p)); },
            Picture => for (k,(_,t,h)) in crate::picture::ITEMS.iter().enumerate() {
                row(Adjust(k),t,&format!("{}|{h}",self.picture.value(k,self.bodies)));
            }
            Keys => {}
        }
        if !matches!(self.page,Title|Pause) { row(Back,"Back",""); }
        v
    }
    fn back(&mut self)->Pick {
        if self.editing { self.editing=false; self.input=self.before.clone(); return Pick::None; }
        if let Some((p,i))=self.stack.pop() {
            let apply=self.page==Picture; self.page=p; self.at=i;
            if apply { Pick::Apply } else { Pick::None }
        } else if self.page==Pause { Pick::Close } else { Pick::None }
    }
    pub fn step(&mut self,d:i32) { if !self.editing { self.at=(self.at as i32+d).rem_euclid(self.lines(0.0).len() as i32) as usize; } }
    fn copy(&mut self) {
        let n=if self.page==New { self.chosen() } else { self.seed };
        self.notice=if clipboard(Some(&n.to_string())).is_some() { format!("Copied seed {n}") } else { "Clipboard unavailable".into() };
    }
    pub fn key(&mut self,c:K,text:&str,ctrl:bool)->Pick {
        self.notice.clear();
        if ctrl && c==K::KeyC && matches!(self.page,New|Pause) { self.copy(); return Pick::None; }
        if self.editing {
            match c {
                K::Escape => return self.back(),
                K::Enter | K::NumpadEnter | K::Tab => self.editing=false,
                K::Backspace => { self.input.pop(); }
                K::Delete => self.input.clear(),
                K::KeyV if ctrl => if let Some(t)=clipboard(None) { self.insert(&t); },
                _ if !ctrl => self.insert(text), _=>{}
            }
            return Pick::None;
        }
        match c {
            K::ArrowUp | K::KeyW => self.step(-1), K::ArrowDown | K::KeyS => self.step(1),
            K::ArrowLeft | K::ArrowRight => return self.take(if c==K::ArrowLeft {-1} else {1},true),
            K::Enter | K::NumpadEnter | K::Space => return self.take(1,false),
            K::Escape | K::Tab => return self.back(), _=>{}
        }
        Pick::None
    }
    pub fn insert(&mut self,t:&str) { self.input.extend(t.chars().filter(|c| !c.is_control())); }
    pub fn take(&mut self,d:i32,side:bool)->Pick {
        use Action::*;
        self.editing=false; self.notice.clear();
        let Some(Line(a,_,_))=self.lines(0.0).into_iter().nth(self.at) else { return Pick::None };
        if side && !matches!(a,Volume|Adjust(_)|Mode) { return Pick::None; }
        match a {
            Read=>self.caving=Some(Caving::Manual), Do(p)=>return p, Resume(k)=>return Pick::Resume(k), Back=>return self.back(),
            Open(p)=>{ self.stack.push((self.page,self.at)); self.at=0;
                if p==New { self.input.clear(); self.random=chance(); self.place=0; self.mode=crate::mode::Mode::Survival; }
                if p==Places && self.page==New { self.at=self.place; } self.page=p;
            }
            Place(k)=>{ self.place=k; self.back(); if self.page==Pause { return Pick::Place(k); } }
            Copy=>self.copy(), Draw=>{ self.input.clear(); self.random=chance(); }
            Seed=>{ self.before=self.input.clone(); self.editing=true; }
            Mode=>self.mode=self.mode.other(), Begin=>return Pick::Begin,
            Volume=>return Pick::Louder(d as f32),
            Adjust(i)=>{ self.picture.change(i,d,self.bodies); return Pick::Tune; }
        }
        Pick::None
    }
}
pub(super) fn fit(f:&FontRef,t:&str,z:f32,w:f32,end:bool)->String {
    let font=f.as_scaled(PxScale::from(z)); let mut room=w-width(f,"…",z);
    let mut s=String::new();
    let mut add=|c| { room-=font.h_advance(f.glyph_id(c)); if room<0.0 { false } else { s.push(c); true } };
    if end { if !t.chars().rev().all(&mut add) { s.push('…'); } s.chars().rev().collect() }
    else { if !t.chars().all(&mut add) { s.push('…'); } s }
}
impl Deck {
    pub(super) fn paint(&self,s:&mut Sheet,f:&FontRef,i:&FontRef,u:f32,volume:f32,rows:&mut Vec<(f32,f32,f32,f32,usize)>) {
        let (w,h)=(s.w as f32,s.h as f32);
        let x=(w-1120.0*u)*0.5;
        s.wash(0.0,0.0,w,h,[0.041,0.048,0.055],|_| if self.page==Pause {0.91} else {1.0});
        if self.caving.is_some() {
            let x=(w-1000.0*u)*0.5;
            s.text(f,"Before you go into a real cave",x,222.0*u,56.0*u,INK,1.0);
            s.wash(x,259.0*u,x+1000.0*u,260.5*u,WARM,|t|0.45*(1.0-t));
            let mut y=340.0;
            for paragraph in [
                "This is a game. Real caving can be very dangerous: never attempt it alone or with amateurs.",
                "With experienced cavers it is safe and a lot of fun. Find a grotto, a local caving club, and go with them."
            ] {
                for line in wrapped(f,paragraph,32.0*u,940.0*u) {
                    s.text(f,&line,x,y*u,32.0*u,INK,1.0); y+=48.0;
                }
                y+=32.0;
            }
            s.text(f,"caves.org",x,y*u,29.0*u,WARM,1.0);
            s.text(i,"Press any key to go on",x,826.0*u,26.0*u,DIM,1.0);
            return;
        }
        let head=match self.page {Title=>"Lossy 2",Pause=>"Pause",Worlds=>"Worlds",Places=>"Places",New=>"New world",Keys=>"Keys",Picture=>"Picture"};
        let lines=self.lines(volume);
        let per=if self.page==Places {18} else {12};
        let first=self.at/per*per;
        let dy=match self.page { Places=>33.0, Title=>59.0, New=>65.0, _=>49.0 };
        let top=if matches!(self.page,New|Title) {155.0} else {105.0};
        s.text(f,head,x,top*u,if self.page==Title {72.0*u} else {54.0*u},INK,1.0);
        s.wash(x,(top+31.0)*u,x+1120.0*u,(top+32.5)*u,WARM,|t|0.45*(1.0-t));
        if self.page==Keys {
            for (k,(a,b)) in KEYS.iter().enumerate() {
                let y=(180.0+29.0*k as f32)*u;
                s.text(f,a,x,y,22.0*u,INK,1.0); s.text(i,b,x+295.0*u,y,22.0*u,DIM,1.0);
            }
        }
        if self.page==Worlds && self.worlds.is_empty() { s.text(i,"No checkpoints yet.",x,193.0*u,26.0*u,DIM,1.0); }
        for (k,Line(_,a,b)) in lines.iter().enumerate().skip(first).take(per) {
            let y=if self.page==Keys {795.0} else if self.page==Worlds && self.worlds.is_empty() {260.0} else {top+92.0+dy*(k-first) as f32};
            let y=y*u; let on=k==self.at; let z=if self.page==Places || matches!(lines[k].0,Action::Read) {23.0} else {29.0};
            let (l,r)=(x-20.0*u,x+1120.0*u); let (t,bottom)=(y-(dy*0.5+8.0)*u,y+(dy*0.5-8.0)*u);
            rows.push((l,t,r,bottom,k));
            if on { s.wash(l,t,r,bottom,WARM,|v|0.135*(1.0-v)); s.wash(l,t,l+3.0*u,bottom,WARM,|_|0.8); }
            let offset=self.offset();
            s.text(f,&fit(f,a,z*u,(offset-18.0)*u,false),x,y,z*u,if on {WARM} else {INK},1.0);
            let (b,hint)=if self.page==Picture { b.split_once('|').unwrap_or((b,"")) } else { (b.as_str(),"") };
            let size=if self.page==Picture {24.0} else {23.0};
            let room=if self.page==Picture {278.0} else {1120.0-offset};
            let edit=self.editing && k==1;
            let font=if edit {f} else {i};
            let color=if on||edit {INK} else {[0.74,0.72,0.68]};
            if matches!(lines[k].0,Action::Volume|Action::Adjust(_)|Action::Mode) {
                let value=b;
                let center=x+(offset+130.0)*u;
                s.text(f,"‹",center-130.0*u,y,28.0*u,WARM,0.9);
                s.text(f,"›",center+115.0*u,y,28.0*u,WARM,0.9);
                s.text(f,value,center-width(f,value,size*u)*0.5,y,size*u,color,1.0);
            } else { s.text(font,&fit(font,b,size*u,room*u,edit),x+offset*u,y,size*u,color,1.0); }
            s.text(i,&fit(i,hint,21.0*u,495.0*u,false),x+625.0*u,y,21.0*u,DIM,1.0);
        }
        let foot=if !self.notice.is_empty() {self.notice.clone()} else if self.editing { "Type a number or a word.   Ctrl+V paste   ·   Ctrl+C copy number   ·   Delete clear   ·   Enter keep".into() }
            else if self.page==New { "Choose Seed to type a word or number. Leave it empty for chance.".into() }
            else if self.page==Picture { "Left or right to change, or click either half.   Esc to return.".into() }
            else if lines.len()>per { format!("{} / {}    ·    Wheel or arrows for more    ·    Esc to return",self.at+1,lines.len()) }
            else if self.page==Title { "Real caves: never alone, never with amateurs. Go with a grotto.".into() } else { "Esc to return".into() };
        s.text(i,&foot,x,856.0*u,21.0*u,DIM,1.0);
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn seeds() {
        for (s,n) in [("0",0),("00017",17),("1073741823",MASK),("1073741824",0),("18446744073709551617",1),("cave",389152344),("水",303659181),("é",513665217)] {
            assert_eq!(number(s),n);
        }
    }
    #[test] fn before_caving() {
        let first=Caving::startup(false,false).unwrap();
        assert!(!first.done(0.99,true) && !first.done(60.0,false) && first.done(1.0,true));
        let again=Caving::startup(false,true).unwrap();
        assert!(again.done(0.1,true) && !again.done(2.99,false) && again.done(3.0,false));
        for seen in [false,true] { assert_eq!(Caving::startup(true,seen),None); }
        let mut d=Deck::new(); d.key(K::ArrowUp,"",false); d.key(K::Enter,"",false);
        let page=d.caving.unwrap(); assert!(!page.done(60.0,false) && page.done(0.1,true));
    }
    #[test] fn direct() {
        assert!(!scripted(&["play".into()],|_|false));
        for k in ["--scene","--seed","--pos","--out"] { assert!(scripted(&[k.into()],|_|false)); }
        for k in ["LOSSY_KEYS","START","END","SHOTS","ROUTE"] { assert!(scripted(&[],|s|s==k)); }
    }
    #[test] fn keys() {
        use K::*;
        let mut d=Deck::new();
        let press=|d:&mut Deck,c| d.key(c,"",false);
        press(&mut d,Enter); assert_eq!(d.page,New); press(&mut d,Enter); assert_eq!(d.page,Places);
        press(&mut d,ArrowDown); press(&mut d,Enter); assert_eq!(d.place,1);
        press(&mut d,ArrowDown); press(&mut d,Enter); d.key(KeyW,"w",false); d.key(KeyV,"v",false);
        assert!(d.input=="wv" && d.at==1); press(&mut d,Enter);
        for _ in 0..3 { press(&mut d,ArrowDown); }
        assert!(press(&mut d,Enter)==Pick::Begin); press(&mut d,Escape);
        for page in [Worlds,Picture] { press(&mut d,ArrowDown); press(&mut d,Enter); assert_eq!(d.page,page); press(&mut d,Escape); }
        press(&mut d,ArrowDown); assert!(press(&mut d,ArrowLeft)==Pick::Louder(-1.0));
        press(&mut d,ArrowDown); press(&mut d,Enter); assert_eq!(d.page,Keys); press(&mut d,Escape);
        press(&mut d,ArrowDown); assert!(press(&mut d,Enter)==Pick::Credits);
        d.root(Screen::Pause);
        for p in [Pick::Checkpoints,Pick::Spots] {
            if d.at==0 { press(&mut d,ArrowDown); }
            press(&mut d,ArrowDown); assert!(press(&mut d,Enter)==p);
        }
        press(&mut d,ArrowDown); press(&mut d,Enter); assert_eq!(d.page,Places); press(&mut d,Escape);
        press(&mut d,ArrowDown); press(&mut d,Enter); assert_eq!(d.page,New); press(&mut d,Escape);
        press(&mut d,ArrowDown); press(&mut d,Enter); assert_eq!(d.page,Picture);
        press(&mut d,ArrowRight); assert!(press(&mut d,Escape)==Pick::Apply && d.page==Screen::Pause);
        d.root(Screen::Pause); press(&mut d,ArrowUp); press(&mut d,ArrowUp); assert!(press(&mut d,Enter)==Pick::Title);
    }
}
