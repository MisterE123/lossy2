//! The surface contract and the traffic used by survey and construction.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land { pub height:f64, pub rock:f64, pub sand:f64 }
pub fn ground(at: Point) -> Land {
    let p = at.delta(Point::metres(V::ZERO));
    let bed = (p.x/267.).sin()*0.28+(p.y/173.).cos()*0.19;
    let sand = (0.38-bed+0.12*(p.x/41.+p.y/81.).sin()).max(0.);
    // A level deflation plain until the terrain survey is available.
    Land {height:0.37,rock:0.5+bed,sand}
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Traffic(pub u8);
pub const PEOPLE:u8=1;
pub const GOODS:u8=2;
pub const ORDERS:u8=4;
pub const POWER:u8=8;
pub const AIR:u8=16;
pub const WATER:u8=32;
pub const SPOIL:u8=64;
impl Traffic {
    pub fn has(self, flow:u8)->bool { self.0 & flow != 0 }
    pub fn for_use(name:&str)->Self {
        Self(PEOPLE | match name {
            "Water"|"Reservoir"|"Pumps"|"Pump recess"|"Wash"|"Overflow"|"Cooling"|"Flood basin"|"Water gallery"=>WATER|POWER,
            "Engines"|"Fuel"|"Workshop"|"Battery"=>POWER|GOODS|AIR,
            "Filter"|"Fan room"|"Air doors"=>AIR|POWER,
            "Kitchen"|"Pantry"|"Mess"|"Orchard"|"Ward"|"Infirmary"=>WATER|AIR|GOODS|POWER,
            "Telephone"|"Exchange"|"Command"|"Printer"|"Observation"|"Cable"|"Radio"|"Relay"|"Signals"|"Records"|"Post"|"Guard"|"Weather"=>ORDERS|POWER,
            "Freight"|"Stores"|"Siding"|"Magazine"|"Receiving"|"Loading bay"|"Racks"|"Shells"=>GOODS,
            "Mine"|"Ore bins"|"Drift"|"Squeeze"|"Pithead"|"Hoist"=>SPOIL|AIR,
            "Bunks"|"Barracks"|"Rest"|"Lamp room"|"First aid"|"Shelter"=>AIR|POWER,
            "Transhipment"=>GOODS|POWER,
            "Dispatch"|"Triage"=>GOODS|ORDERS|POWER,
            _=>AIR
        })
    }
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Exit { Orderly, Abandoned, Salvaged, InUse }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Story { pub dug:&'static str, pub last:&'static str, pub crew:u16, pub years:u16, pub exit:Exit }
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum End { Door, Intake, Exhaust, Spoil, Mast, Lookout, Outfall }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Surface { pub kind:End, pub room:Key, pub at:V, pub axis:V, pub base:f64, pub top:f64, pub radius:f64 }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Way {pub to:&'static str, pub cause:Key, pub chamber:Key, pub far:V, pub axis:V, pub sill:f64}

// Each side of a mouth keeps its own survey, including when its
// neighbour lives in a different parcel. The year is the first cut,
// before a conversion fitted it out for its last use.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Face {
    pub year:u16, pub lining:&'static str, pub slope:f64,
    pub traffic:Traffic, pub gauge:Option<f64>,
}
impl Face {
    pub fn wall(year:u16,lining:&'static str)->Self {
        Self{year,lining,slope:0.,traffic:Traffic(PEOPLE),gauge:None}
    }
    fn of(s:&Space,built:u16,dir:V)->Self {
        let earlier=match s.lining {"Raw rock"=>47,"Timber"=>32,"Brick"=>17,_=>0};
        let year=built.saturating_sub(earlier)+match s.usage {
            "Hoist"|"Mine"|"Drift"|"Freight"=>0,
            "Branch"|"Passage"|"Gallery"|"Block"|"Bypass"=>1,
            _ if s.story.is_some_and(|t|t.dug!=t.last)=>0,
            _=>2,
        };
        let slope=if s.shape==Shape::Run {(s.floor[1]-s.floor[0])*s.plan.axis.dot(dir)/(2.*s.plan.half.x)}else{0.};
        Self{year,lining:s.lining,slope,traffic:s.traffic,gauge:s.gauge}
    }
}

impl Parcel {
    pub fn terminal(&mut self,kind:End,room:Key,at:V,axis:V,base:f64,radius:f64){
        let top=ground(self.origin.offset(at)).height;
        self.ends.push(Surface{kind,room,at,axis,base,top,radius});
    }

    pub fn commission(&mut self,seed:u32) {
        let state=self.work.map(|a|a.state);
        for s in &mut self.spaces {
            if s.shape!=Shape::Room {continue}
            let mut r=Rng::new(&[seed,s.key.1 as u32,441]);
            let upkeep=state.map_or(0.32,|a|a.upkeep);
            let years=state.map_or(80,|a|a.years);
            let essential=s.traffic.has(POWER) && matches!(s.usage,"Pumps"|"Filter"|"Engines"|"Exchange"|"Battery");
            let exit=if essential && state.is_some_and(|a|a.power){Exit::InUse}
                else if r.chance(0.54*(1.-upkeep)){Exit::Salvaged}
                else if r.chance(upkeep){Exit::Orderly}else{Exit::Abandoned};
            let area=s.plan.half.x*s.plan.half.y*4.;
            let density=match s.usage {"Bunks"|"Barracks"|"Rest"|"Mess"|"Chapel"=>2.3,"Ward"|"Infirmary"=>5.,_=>10.};
            let crew=(area/density*r.range(0.48,1.) as f64).ceil() as u16;
            let dug=if self.work.is_some_and(|a| (1940..=1949).contains(&a.year)) && r.chance(0.69) {
                *r.pick(&["Store","Barracks","Workshop","Ore bins"])
            }else{s.usage};
            s.story=Some(Story{dug,last:s.usage,crew,years:r.int(1,years as i32) as u16,exit});
        }
        // Trace demands back to the actual source of each supply. The
        // entrance admits a shift, a receiving dock supplies stores,
        // generators feed the bus, etc. Rails between sites are supplied
        // at the first mouth. Bricked doors cannot carry a live route.
        let index:std::collections::HashMap<_,_>=self.spaces.iter().enumerate().map(|(i,s)|(s.key,i)).collect();
        let mut adjacent=vec![vec![];self.spaces.len()];
        for (edge,o) in self.openings.iter().enumerate() {
            if o.door==Door::Bricked {continue}
            if let [Some(&a),Some(&b)]=o.pair.map(|k|index.get(&k)){
                adjacent[a].push((b,edge));
                adjacent[b].push((a,edge));
            }
        }
        let mut carried=vec![0u8;self.openings.len()];
        let sources:&[(u8,&[&str])]=&[
            (PEOPLE,&["Pithead"]),
            (GOODS,&["Receiving","Loading bay","Pithead"]),
            (ORDERS,&["Radio","Exchange","Telephone","Guard","Pithead"]),
            (POWER,&["Engines","Battery","Switch room","Pithead"]),
            (AIR,&["Filter","Fan room","Pithead"]),
            (WATER,&["Pumps","Pump recess","Reservoir","Water"]),
            (SPOIL,&["Pithead"]),
        ];
        for &(flow,names) in sources {
            let source=if self.work.is_none() {0}else{
                names.iter().find_map(|&name|self.spaces.iter().position(|s|s.usage==name)).unwrap_or(0)
            };
            let mut tree=vec![source];
            let mut parent=vec![None;self.spaces.len()];
            parent[source]=Some((source,usize::MAX));
            let mut head=0;
            while head<tree.len(){
                let i=tree[head];head+=1;
                for &(j,edge) in &adjacent[i] {
                    if parent[j].is_none() {parent[j]=Some((i,edge));tree.push(j)}
                }
            }
            for i in tree.into_iter().rev(){
                if i==source || !self.spaces[i].traffic.has(flow) {continue}
                let (j,edge)=parent[i].unwrap();
                carried[edge]|=flow;
                self.spaces[j].traffic.0|=flow;
            }
        }
        let year=self.work.map_or(if matches!(self.owner,Owner::Site(_)){1902}else{1912},|a|a.year);
        for (edge,o) in self.openings.iter_mut().enumerate() {
            for (i,key) in o.pair.iter().enumerate() {
                if let Some(&j)=index.get(key) {
                    let dir=if i==0 {-o.normal}else{o.normal};
                    o.faces[i]=Face::of(&self.spaces[j],year,dir);
                    if o.pair.iter().all(|k|k.0==self.owner) {
                        o.faces[i].traffic=Traffic(carried[edge]);
                    }
                }
            }
            o.first=usize::from(o.faces[1].year<o.faces[0].year);
        }
    }
}

impl Institution {
    pub fn entrance(&self)->(V,V) {(-self.axis*11.6,-self.axis)}
}

/// Coarse answers require neither furnishings nor excavation. The permanent
/// owner and point are also used by detailed plans across region boundaries.
pub fn sites(seed:u32,q:Window,grain:f64)->Vec<(Owner,Point,Institution)> {
    let c=country(seed,q.centre);
    let base=Cell::new(q.centre.region.x.div_euclid(c.pitch),q.centre.region.y.div_euclid(c.pitch));
    let n=((q.half.max_element()+c.reach)/(8*c.pitch) as f64).ceil() as i64+1;
    let mut out=vec![];
    for k in around(base,n){
        let at=c.site(seed,k);
        if (at.delta(q.centre).abs()-q.half).max_element()>(c.bound)(seed,k){continue}
        let a=(c.proposal)(seed,k);
        if a.plot.half.x*2.<grain || (at.delta(q.centre)+a.plot.centre).abs().cmpgt(q.half+a.plot.half.length()).any(){continue}
        if c.winner(seed,k,at,a){out.push((Owner::Site(k),at,a))}
    }
    out
}

// Cross sections measured in the direction leaving this decision point.
// The other parcel owns a lower-network mouth, including its lining joint.
#[derive(Clone,Copy,Debug)]
pub struct Arrival {
    pub neighbour:Key,
    pub at:V, pub out:V, pub sill:f64, pub slope:f64, pub width:f64, pub height:f64,
    pub traffic:Traffic, pub gauge:Option<f64>, pub lining:&'static str, pub door:Door,
}
impl Parcel {
    pub fn arrivals(&self,s:&Space)->Vec<Arrival>{
        self.openings.iter().filter(|o|o.pair.contains(&s.key)).map(|o|{
            let forward=o.pair[0]==s.key;
            let face=o.faces[usize::from(forward)];
            let out=if forward {o.normal}else{-o.normal};
            Arrival{neighbour:o.pair[usize::from(forward)],at:o.at,out,sill:o.sill,slope:face.slope,width:o.width,height:o.height,door:o.door,
                lining:face.lining,traffic:face.traffic,gauge:face.gauge}
        }).collect()
    }
}
