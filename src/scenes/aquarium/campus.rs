//! The road encloses a shared forecourt. Development starts against the kerb.
//! A new room can buy an unused door on an older one if its lot is still free.
//! All survey work is relative to integer district addresses.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Way { Limestone, Garage, Wash, Baths, Stage, Tube, Dock }
pub const PITCH:i64=496;
pub fn mix(mut k:u32)->u32 {
    k ^= k>>16; k=k.wrapping_mul(0x7feb352d);
    k ^= k>>15; k=k.wrapping_mul(0x846ca68b);
    k^(k>>16)
}
pub fn rotate(q:u32,x:f32,z:f32)->(f32,f32){
    match q%4 {0=>(x,z),1=>(z,-x),2=>(-x,-z),_=>(-z,x)}
}
#[derive(Clone,Copy,Debug)]
pub struct Lot {pub x:i64,pub z:i64,pub key:u32,pub rx:f32,pub rz:f32,pub entry:u32}
#[derive(Clone,Copy,Debug)]
pub struct Rect {pub x:f32,pub z:f32,pub u:f32,pub v:f32}
impl Rect {
    fn clear(self,b:Self,pad:f32)->bool{
        (self.x-b.x).abs()>=self.u+b.u+pad || (self.z-b.z).abs()>=self.v+b.v+pad
    }
    pub fn contains(self,x:f32,z:f32,r:f32)->bool{
        (self.x-x).abs()<self.u+r && (self.z-z).abs()<self.v+r
    }
}
#[derive(Clone,Debug)]
pub struct Wing {
    pub key:u32,pub x:f32,pub z:f32,pub axis:u32,
    pub width:f32,pub front:f32,pub back:f32,pub roof:f32,pub deck:f32,
    pub old:bool,pub theatre:bool,pub plant:bool,pub panes:Vec<f32>,
    pub levels:u32,pub radius:f32,pub doors:[bool;4],pub inset:bool,
}
impl Wing {
    pub fn trunk(&self)->bool{!self.panes.is_empty()}
    pub fn at(&self,u:f32,v:f32)->(f32,f32){
        let (a,b)=rotate(self.axis,u,v);(self.x+a,self.z+b)
    }
    pub fn bounds(&self)->Rect{
        let (x,z)=self.at(0.,(self.front+self.back)*0.5);
        let (u,v)=rotate(self.axis,self.width*0.5,(self.front-self.back)*0.5);
        Rect{x,z,u:u.abs(),v:v.abs()}
    }
    // Side doors of a working hall lead into the transverse wet passage.
    pub fn port(&self,q:u32,d:f32)->(f32,f32){
        let v=if self.trunk(){-d*0.5}else{0.};
        let (x,z)=match q{0=>(0.,self.front),1=>(self.width/2.,v),2=>(0.,self.back),_=>(-self.width/2.,v)};
        self.at(x,z)
    }
}
#[derive(Clone,Debug)]
pub struct Join {pub x:f32,pub z:f32,pub dir:u32,pub len:f32,pub parent:usize,pub child:usize}
impl Join{
    pub fn bounds(&self)->Rect{
        let (a,b)=rotate(self.dir,0.,self.len*0.5);
        Rect{x:self.x+a,z:self.z+b,u:if a==0.{3.}else{a.abs()},v:if b==0.{3.}else{b.abs()}}
    }
}
#[derive(Clone,Debug)]
pub struct Campus {
    pub key:u32,pub x:i64,pub z:i64,pub quarter:u32,pub depth:f32,
    pub wings:Vec<Wing>,pub joins:Vec<Join>,pub way:Option<Way>,pub lot:Lot,
    pub covered:bool,pub lantern:bool
}
impl Campus{
    pub fn turn(&self,x:f32,z:f32)->(f32,f32){rotate(self.quarter,x,z)}
    pub fn local(&self,x:i64,z:i64)->(f32,f32){rotate(4-self.quarter,(x-self.x) as f32,(z-self.z) as f32)}
    pub fn lantern(&self,w:&Wing)->bool{self.lantern && w.trunk()}
    pub fn back(&self)->f32{-self.depth-18.}
    pub fn way_at(&self)->f32{
        match self.way{
            Some(Way::Stage|Way::Garage)=>self.wings[0].front-5.,
            Some(Way::Wash|Way::Baths|Way::Dock)=>-self.depth-3.5,
            _=>4.
        }
    }
    // Work backwards from the shutter in four-metre sections. A later
    // building may have shortened the manoeuvring space outside it.
    pub fn apron(&self,w:&Wing)->f32{
        if !w.trunk() && !w.plant{return 0.}
        let mut length=0.;
        for i in 0..5{
            let (x,z)=w.at(0.25*w.width,w.back-2.-i as f32*4.);
            let (dx,dz)=self.turn(x,z);
            if ((self.x-self.lot.x) as f32+dx).abs()>222. || ((self.z-self.lot.z) as f32+dz).abs()>222.
                || self.wings.iter().any(|h|h.key!=w.key && h.bounds().contains(x,z,5.))
                || self.joins.iter().any(|j|j.bounds().contains(x,z,5.)){break}
            length+=4.;
        }
        length
    }
    pub fn occupied(&self,x:f32,z:f32,r:f32)->bool{
        let w=&self.wings[0];
        self.wings.iter().any(|h|{
            if h.bounds().contains(x,z,r+2.){return true}
            let (u,v)=rotate(4-h.axis,x-h.x,z-h.z);
            (h.trunk() || h.plant) && (u-0.25*h.width).abs()<5.+r && v<h.back+r && v>h.back-20.-r
        }) ||
        self.joins.iter().any(|j|j.bounds().contains(x,z,r)) ||
        (self.way.is_some() && (x+w.width*0.5+8.).abs()<8.+r && (z-w.z-self.way_at()).abs()<4.5+r) ||
        (self.lantern && (x-w.width*0.5-7.).abs()<8.+r && (z-w.z+self.depth*0.5).abs()<self.depth*0.5+7.+r)
    }
}
struct Draw(u32);
impl Draw {
    fn n(&mut self,n:u32)->u32{self.0=mix(self.0.wrapping_add(0x9e3779b9));self.0%n}
    fn span(&mut self,min:u32,max:u32)->f32{(min+self.n(max-min+1)) as f32}
}
// The long service roads leave a wider gap once in a run of
// developments. Their position changes from row to row. Opposite verges
// stay at least 2 * 230 m apart, including the survey tolerance.
const RUN:i64=4*PITCH+104;
fn row(seed:u32,j:i64)->i64{
    (mix(seed^j as u32^0x75f55) as i64%PITCH)-PITCH/2
}
fn address(i:i64,salt:u32)->i64{
    let group=i.div_euclid(4);
    let k=i.rem_euclid(4);
    group*RUN+k*PITCH+if k>(mix(salt^group as u32)%4) as i64 {104}else{0}
}
fn indices(x:i64,r:i64)->std::ops::RangeInclusive<i64>{
    let block=|p:i64|4*p.div_euclid(RUN)+(p.rem_euclid(RUN)/PITCH).min(3);
    (block(x-r-260)-1)..=block(x+r+260)
}
fn district(seed:u32,i:i64,j:i64)->Lot{
    let part=|x:i64|mix(x as u32)^mix((x>>32) as u32).rotate_left(11);
    let key=mix(seed^part(i).rotate_left(17)^part(j)^0xa401c732);
    let mut r=Draw(key);
    Lot{x:address(i,seed^j as u32)+row(seed,j)+r.n(25) as i64-12,z:address(j,seed^0x68d04)+r.n(25) as i64-12,
        key,rx:r.span(58,113),rz:r.span(59,100),entry:r.n(4)}
}
pub fn lots(seed:u32,x:i64,z:i64,r:i64)->impl Iterator<Item=Lot>{
    indices(z,r).flat_map(move|j|{
        let c=x-row(seed,j);
        indices(c,r).map(move|i|district(seed,i,j))
    }).filter(move|l|(l.x-x).abs()<=r+248 && (l.z-z).abs()<=r+248)
}
// Width, head, number of public circuits and the demand for a workroom
// are drawn independently. The circulation is fitted to what remains.
fn room(key:u32,small:bool,age:bool)->Wing {
    let mut r=Draw(key);
    let plant=!small && r.n(7)==0;
    let theatre=!small && !plant && r.n(6)==0;
    let wet=small || (!theatre && !plant && r.n(5)>1);
    let head=if wet {r.span(1,5)}else{0.};
    let levels=if plant||small||theatre{0}else if head>3. {2+r.n(3)}else{r.n(3)};
    let radius=if !wet{0.}else if small{1.5}else if levels==0 {2.+r.n(3) as f32}else{4.+r.n(4) as f32};
    let width=if small {r.span(11,17)}else if plant{r.span(38,48)}else if theatre{r.span(22,35)}
        else if radius>0.{2.*(radius+r.span(7,13))}else{r.span(20,28)};
    let front=if small{r.span(6,9)}else if plant{9.}else if theatre{r.span(14,22)}
        else if radius==0.{r.span(21,42)}else{radius+r.span(7,14)};
    let deck=if age{3.65}else{4.25};
    let roof=if theatre{r.span(9,15)}else if plant{6.4}else{deck*levels as f32+r.span(5,8)};
    Wing{key,x:0.,z:0.,axis:0,width,front,back:-front,roof,deck,old:age,theatre,plant,
         panes:vec![],levels,radius,doors:[false;4],inset:age && width>=21. && !plant && !theatre}
}
fn main_hall(key:u32,depth:f32,way:Option<Way>)->Wing{
    let mut r=Draw(key);
    let old=r.n(3)==0;
    let theatre=way==Some(Way::Stage);
    let width=r.span(40,68);
    let deck=if old{4.2}else{4.55+0.35*r.n(7) as f32};
    let front=if theatre{r.span(26,35)}else{r.span(18,33)};
    let roof=deck+r.span(6,13);
    let mut room=width-12.;
    let mut panes=vec![];
    while room>0.{
        let span=if room<6. || r.n(if old{7}else{3})==0 {room}
            else if panes.is_empty() && !old{room-8.}else{r.span(2,11).min(room-2.)};
        panes.push(span);room-=span;
    }
    Wing{key,x:0.,z:-front,axis:0,width,front,back:-depth-18.,roof,deck,old,theatre,plant:false,
        panes,levels:1,radius:0.,doors:[true,false,false,false],inset:false}
}
fn grow(lot:Lot,q:u32,large:bool)->Campus{
    let key=mix(lot.key^((q+1)*0x175ac179));
    let mut r=Draw(key);
    let d=r.span(8,14);
    let target=if large {6+r.n(16)}else{1+r.n(6)};
    let kiosk=!large && (target==1 || r.n(6)==0);
    let works=!kiosk && (large || target>=4);
    let way=if !works{None}else{match r.n(11){
        0|1=>Some(Way::Limestone),2=>Some(Way::Garage),3=>Some(Way::Wash),
        4 if d>9.=>Some(Way::Baths),5=>Some(Way::Stage),6=>Some(Way::Tube),
        7 if lot.entry==q || lot.key%3==0=>Some(Way::Dock),_=>None}};
    let (wide,front,limit)=if q%2==0{(226.,lot.rz,224.-lot.rz)}else{(lot.rz-7.,lot.rx,224.-lot.rx)};
    // Keep the first door on the walking apron, including when two
    // neighbours have claimed the adjacent sides of the ring.
    let frontage=if q%2==0{lot.rx}else{lot.rz};
    let mut shift=((r.n(81) as f32-40.)*(frontage-22.)/40.).round();
    shift=shift.clamp(-(wide-52.),wide-52.);
    let (dx,dz)=rotate(q,shift.round(),-front);
    let mut root=if works{main_hall(key,d,way)}else{room(key,kiosk,r.n(2)==0)};
    root.z= -root.front;root.doors[0]=true;
    let mut s=Campus{key,x:lot.x+dx as i64,z:lot.z+dz as i64,quarter:q,depth:d,wings:vec![root],
        joins:vec![],way,lot,covered:large && r.n(4)!=0,lantern:false};
    if kiosk || s.wings[0].plant{return s;}
    let fits=|a:Rect| (a.x+shift).abs()+a.u<=wide && a.z+a.v<=0. && a.z-a.v>= -limit;
    let w=&s.wings[0];
    let mut taken=vec![w.bounds()];
    if way.is_some(){taken.push(Rect{x:-w.width*0.5-8.,z:w.z+s.way_at(),u:8.,v:4.5});}
    s.lantern=works && r.n(4)==0;
    if s.lantern{taken.push(Rect{x:w.width*0.5+7.,z:w.z-d*0.5,u:7.6,v:d*0.5+7.});}
    for _ in 0..target*15{
        if s.wings.len()>=target as usize{break;}
        let n=s.wings.len();
        let parent=if r.n(3)==0{n-1}else{r.n(n as u32) as usize};
        let p=&s.wings[parent];
        let port=r.n(4);
        if p.plant || (p.theatre && port==2) || p.doors[port as usize] || (p.trunk() && (port==2 || (port==1 && s.lantern) || (port==3 && way.is_some()))){continue;}
        let dir=(p.axis+port)%4;
        let (x,z)=p.port(port,d);
        let len=r.span(6,19);
        let (a,b)=rotate(dir,0.,len);
        let mut w=room(r.n(u32::MAX),false,p.old && r.n(4)==0);
        let to=if w.plant || w.theatre{0}else{r.n(4)};
        w.axis=(dir+6-to)%4;
        let (u,v)=w.port(to,d);
        w.x=x+a-u;w.z=z+b-v;
        let site=w.bounds();
        if !fits(site) || taken.iter().any(|b|!site.clear(*b,4.)){continue;}
        let join=Join{x,z,dir,len,parent,child:n};
        let corridor=join.bounds();
        if !fits(corridor) || taken.iter().any(|b|!corridor.clear(*b,-0.05)){continue;}
        taken.extend([site,corridor]);
        s.wings[parent].doors[port as usize]=true;
        w.doors[to as usize]=true;
        s.wings.push(w);s.joins.push(join);
    }
    s
}
pub fn survey(seed:u32,x:i64,z:i64,r:i64)->impl Iterator<Item=Campus>{
    lots(seed,x,z,r)
        .flat_map(move|lot|{
            let first=mix(lot.key)%4;
            let count=match mix(lot.key^789)%10{0=>1,1..=3=>2,4..=6=>3,_=>4};
            let mut group:Vec<_>=(0..count).map(|i|grow(lot,(first+i)%4,i==0 && count>1 || i==2 && lot.key%2==0)).collect();
            // Outlying gatehouses occupy a vacant approach, never the footprint
            // of a future wing. They need neither a full plant nor a mall.
            if count<4 && lot.key%5!=0{
                let side=(first+count)%4;
                let key=mix(lot.key^0x873bd);
                let mut w=room(key,true,true);
                let tangent=((key%63) as f32-31.).round();
                let (x,z)=rotate(side,tangent,-(147.+(mix(key)%46) as f32));
                w.z= -w.front;w.doors[0]=true;
                group.push(Campus{key,x:lot.x+x as i64,z:lot.z+z as i64,quarter:side,depth:8.,
                    wings:vec![w],joins:vec![],way:None,lot,covered:false,lantern:false});
            }
            group.into_iter()
        })
}
