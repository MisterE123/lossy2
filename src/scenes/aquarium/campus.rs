//! The cheap survey. All dimensions in whole or quarter metres, independently
//! of which pieces of the building are currently loaded.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Way { Limestone, Garage, Wash, Baths, Stage, Tube, Dock }
#[derive(Clone, Debug)]
pub struct Wing {
    pub key: u32,
    pub left: f32,
    pub width: f32,
    pub front: f32,
    pub roof: f32,
    pub deck: f32,
    pub old: bool, pub reverse: bool,
    pub theatre: bool,
    pub panes: Vec<f32>, // widths of independent basins along the supply main
}
impl Wing {
    pub fn centre(&self) -> f32 { self.left + self.width*0.5 }
}
#[derive(Clone, Debug)]
pub struct Campus {
    pub key:u32, pub x:i64, pub z:i64, pub quarter:u32,
    pub depth:f32, pub wings:Vec<Wing>, pub way:Option<Way>,
}
pub const PITCH:i64=200;
pub fn mix(mut k:u32)->u32 {
    k ^= k>>16; k=k.wrapping_mul(0x7feb352d);
    k ^= k>>15; k=k.wrapping_mul(0x846ca68b);
    k^(k>>16)
}
pub fn site(seed:u32,i:i64,j:i64)->Campus {
    let part=|x:i64| mix(x as u32)^mix((x>>32) as u32).rotate_left(11);
    let key=mix(seed ^ part(i).rotate_left(17) ^ part(j) ^ 0xa401_c732);
    let mut k=key;
    let mut draw=|n| { k=mix(k.wrapping_add(0x9e3779b9)); k%n };
    let x=i*PITCH + (j&1)*PITCH/2 + draw(29) as i64-14;
    let z=j*PITCH + draw(41) as i64-20;
    let quarter=draw(4);
    let depth=8.+draw(7) as f32;
    let n=2+draw(2);
    let main=draw(n);
    let coast=draw(4)==0;
    let rock=draw(3)==0;
    let way=match draw(14) {
        0..=2 if rock=>Some(Way::Limestone),
        3 if n==3=>Some(Way::Garage),
        4..=5 if coast=>Some(Way::Wash),
        6 if depth>=11.=>Some(Way::Baths),
        7=>Some(Way::Stage),
        8 if depth>=10.=>Some(Way::Tube),
        9..=10 if coast=>Some(Way::Dock),
        _=>None,
    };
    let mut wings=Vec::new();
    let mut left=0.;
    for t in 0..n {
        let old=draw(3)==0;
        let theatre=if way==Some(Way::Stage) && t==0 {true}
            else {t!=main && draw(3)==0};
        let width=38.+2.*draw(if n==2 {9} else {4}) as f32;
        let front=if theatre {25.+draw(7) as f32} else if main==t {26.+draw(8) as f32} else {17.+draw(8) as f32};
        let deck=4.2+0.35*draw(if old {3} else {7}) as f32;
        let roof=deck+if main==t {7.+draw(5) as f32} else {4.+draw(3) as f32};
        let mut room=width-12.;
        let mut panes=Vec::new();
        // First reserve one large water for every court. A nursery or an
        // older collection will subdivide the remaining frontage.
        while room>0. {
            let span=if panes.is_empty() && t==main {if draw(2)==0 {room} else {room-8.}}
                else if room<6. || draw(if old {6} else {3})==0 {room}
                else {(2.+draw(9) as f32).min(room-2.)};
            panes.push(span);
            room-=span;
        }
        wings.push(Wing{key:draw(u32::MAX),left,width,front,roof,deck,old,reverse:t>0 && mix(key^t)%5<2,theatre,panes});
        left+=width;
    }
    if wings.iter().all(|w|w.theatre){ wings[1].theatre=false; }
    for wing in &mut wings {wing.left-=left*0.5;}
    Campus{key,x,z,quarter,depth,wings,way}
}
impl Campus {
    pub fn turn(&self,x:f32,z:f32)->(f32,f32) {
        match self.quarter {0=>(x,z),1=>(z,-x),2=>(-x,-z),_=>(-z,x)}
    }
    pub fn local(&self,x:i64,z:i64)->(f32,f32) {
        let (a,b)=self.turn((x-self.x) as f32,(self.z-z) as f32);(a,-b)
    }
    pub fn lantern(&self,w:&Wing)->bool{
        self.key%3!=0 && self.wings.last().is_some_and(|last|last.left==w.left)
    }
    pub fn back(&self)->f32 { -self.depth-18. }
    pub fn way_at(&self)->f32 {
        match self.way {
            Some(Way::Stage | Way::Garage)=>self.wings[0].front-5.,
            Some(Way::Wash | Way::Baths | Way::Dock)=>-self.depth-3.5,
            _=>4.,
        }
    }
}
/// Integer address stays exact. Subtract the caller's origin before
/// converting to metres in a render frame.
pub fn survey(seed:u32,x:i64,z:i64,r:i64)->impl Iterator<Item=Campus>{
    let j0=(z-r-100).div_euclid(PITCH);
    let j1=(z+r+100).div_euclid(PITCH);
    (j0..=j1).flat_map(move|j| {
        let centre=x-(j&1)*PITCH/2;
        ((centre-r-110).div_euclid(PITCH)..=(centre+r+110).div_euclid(PITCH))
            .map(move|i|site(seed,i,j))
            .filter(move|s|s.key%9!=0 && (s.x-x).abs()<=r+96 && (s.z-z).abs()<=r+96)
    })
}
