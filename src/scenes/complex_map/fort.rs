//! The interwar programme. The lower railway is a separate easement:
//! its crown is below every gallery. Only the transfer stair enters it.
use super::*;
pub(super) static HILLS: Country = Country { pitch: 24, reach: 1800., bound, proposal, build, connect };
const TRACK: f64 = -49.;

fn random(seed: u32, k: Cell, t: u32) -> Rng { Rng::new(&[salt(seed, k, t)]) }

fn bound(seed: u32, k: Cell) -> f64 { match salt(seed, k, 22)%200 { 0 => 1800., 1..=19 => 860., _ => 210. } }

fn specification(seed: u32, k: Cell) -> (usize, f64) {
    let mut r = random(seed, k, 2);
    match salt(seed, k, 22)%200 { 0 => (r.int(21, 26) as usize, r.range(54., 65.) as f64),
        1..=19 => (r.int(8, 18) as usize, r.range(32., 46.) as f64),
        _ => (r.int(2, 5) as usize, r.range(23., 34.) as f64) }
}

fn condition(seed: u32, k: Cell) -> State {
    let mut r = random(seed, k, 4);
    let upkeep = r.f(); let power = r.chance(upkeep);
    State { years: r.int(66, 105) as u16, upkeep, power, water: r.f()*(1.-upkeep)*if power { 0.15 } else { 1. } }
}

fn proposal(seed: u32, k: Cell) -> Institution {
    let (count,span)=specification(seed,k);
    let mut r=random(seed,k,3);
    let site=HILLS.site(seed,k);
    let land=ground(site);
    let district=Cell::new(k.x.div_euclid(4),k.y.div_euclid(4));
    let builder=salt(seed,district,7);
    let era=if count>=8 {2} else {(builder%5+salt(seed,k,48)%3)%5};
    let year=[1874,1915,1931,1942,1957][era as usize]+r.int(0,3) as u16;
    let purpose=match era {
        0=>"Casemates",1=>if land.sand>0.38 {"Cistern fort"}else{"Dugout"},
        2=>if count>=21 {"District"}else if count>=8 {"Fort"}else{"Depot"},
        3=>if land.rock<0.6 {"Field hospital"}else{"Control"},
        _=>if land.sand<0.25 {"Listening post"}else{"Relay"}
    };
    let bearing=V::from_angle(r.range(0.,6.2831855) as f64);
    let axis=[bearing,bearing.perp(),-bearing,-bearing.perp()].into_iter().max_by(|a,b|{
        let score=|u:V|{let l=ground(site.offset(u*48.));l.rock-l.sand*0.3};
        score(*a).total_cmp(&score(*b))
    }).unwrap();
    let end=if count>=8 {count as f64*span+42.}else{123.+(count-2) as f64*4.};
    let plot=Rect{centre:axis*((end-50.)/2.),axis,half:v((end+50.)/2.,if count>=8 {68.}else{53.})};
    let turns=match era{0=>3,1=>2,2=>6,3=>4,_=>5};
    let depth=(land.height-TRACK)*turns as f64/10.;
    Institution{builder,year,purpose,state:condition(seed,k),depth,axis,plot}
}

fn rectangle(start: V, axis: V, len: f64, width: f64) -> Rect { Rect { centre: start+axis*(len/2.), axis, half: v(len/2., width/2.) } }

fn stair(p: &mut Parcel, c: V, u: V, size: f64, low: f64, high: f64) -> Key {
    let turns = ((high-low)/5.4).ceil() as u16;
    let steps = ((high-low)/(4.*0.18*turns as f64)).ceil() as u16;
    p.add("Hoist", Rect { centre: c, axis: u, half: V::splat(size/2.) }, Shape::Stair { turns, steps_per_flight: steps, well: 2.2, flight_width: 1.4 }, [low, high], 4.)
}

type Use = &'static str;
struct Wing { rooms: Vec<Use>, spur: Option<f64> }

// Reject a proposed extension as a unit. The original mouth and all old
// keys survive. The candidate may touch only the cuts it explicitly joins.
fn extend(p:&mut Parcel, op:usize, make:impl FnOnce(&mut Parcel))->bool {
    let (n,m)=(p.spaces.len(),p.openings.len());
    p.scope(op); make(p);
    let a=p.work.unwrap().plot;
    let clear=(n..p.spaces.len()).all(|i|{
        let s=&p.spaces[i];
        let d=s.plan.centre-a.centre;
        [a.axis,a.axis.perp()].iter().all(|&u|d.dot(u).abs()+s.plan.extent(u)<=a.extent(u)) &&
        p.spaces[..i].iter().all(|t|{
            s.floor[0].max(s.floor[1])+s.height<=t.floor[0].min(t.floor[1]) ||
            t.floor[0].max(t.floor[1])+t.height<=s.floor[0].min(s.floor[1]) ||
            !s.plan.overlaps(t.plan,V::ZERO) ||
            p.openings[m..].iter().any(|o|o.pair.contains(&s.key)&&o.pair.contains(&t.key))
        })
    });
    if !clear {p.spaces.truncate(n);p.openings.truncate(m)}
    clear
}

fn cut(p:&mut Parcel,name:Use,from:Key,a:V,b:V,w:f64,h:f64,rail:bool)->Key {
    let u=(b-a).normalize();
    let id=p.add(name,rectangle(a,u,a.distance(b),w),Shape::Run,[h;2],3.2);
    if rail {p.space(id).gauge=Some(0.6)}
    p.join(from,id,a,u,h,Door::Open,w.min(2.1),2.2);
    id
}

// A row of through vaults between two cross passages. For explosives the
// two outer runs form a protected circuit around the magazine.
fn vaults(p:&mut Parcel,feed:Key,at:V,u:V,h:f64,n:usize,len:f64,powder:bool) {
    let across=u.perp();
    let span=if powder {16.} else {n as f64*5.6};
    let hall=|p:&mut Parcel,x|p.add("Cross passage",Rect{centre:at+u*x,axis:across,half:v(span/2.,1.1)},Shape::Run,[h;2],2.7);
    let front=hall(p,1.1);
    p.join(feed,front,at,u,h,Door::Sealed,1.8,2.2);
    let back=hall(p,len+3.3);
    for i in 0..n {
        let (name,width,z)=if powder {
            match i {0=>("Bypass",2.,-6.5),1=>("Magazine",8.,0.),_=>("Bypass",2.,6.5)}
        } else {("Barracks",4.6,(i as f64-(n-1) as f64/2.)*5.6)};
        let start=at+u*2.2+across*z;
        let id=p.add(name,rectangle(start,u,len,width),Shape::Room,[h;2],3.7);
        p.space(id).vaulted=true;
        let door=if name=="Magazine"{Door::Steel}else{Door::Open};
        p.join(front,id,start,u,h,door,1.7,2.2);
        p.join(id,back,start+u*len,u,h,door,1.7,2.2);
    }
}

include!("distribution.rs");

fn drive(p: &mut Parcel, r: &mut Rng, parent: Key, root: V, u: V, y: f64, w: Wing) {
    let mut floor = y; let mut at = root; let mut prev = parent;
    let width = if w.rooms.is_empty() { 1.35 } else if w.rooms.contains(&"Ward") || w.rooms.contains(&"Infirmary") {2.85} else { 2.2 };
    // In the most oblique drive (0.36 rad), the corner of an 8.6 m deep suite projects 3.04 m back towards the rail.
    let mut lead = w.spur.unwrap_or_else(||r.range(1.55,2.3) as f64);
    if w.spur.is_some() {
        let approach = p.add("Branch", rectangle(at, u, lead, width), Shape::Run, [y; 2], 2.6);
        p.join(prev, approach, at, u, y, Door::Open, 1.9, 2.3);
        at+=u*lead; floor = -5.;
        let shaft = stair(p, at+u*4., u, 8., y, floor);
        p.join(approach, shaft, at, u, y, Door::Sealed, 1.5, 2.1);
        prev = shaft; at+=u*8.; lead = 1.5
    }
    let mut cursor = [lead; 2]; let mut prior = [None; 2];
    let first = r.int(0, 1) as usize;
    let mut rooms = vec![];
    for (i, &name) in w.rooms.iter().enumerate() {
        let j = if cursor[0]-cursor[1]>6. { 1 } else if cursor[1]-cursor[0]>6. { 0 } else if i==0 { first } else if i==1&&r.chance(0.72) { 1-first } else { r.int(0, 1) as usize };
        let len = if matches!(name, "Orchard"|"Command"|"Engines"|"Barracks"|"Ward") { r.range(6., 8.) } else { r.range(3.3, 5.6) } as f64;
        let depth = if matches!(name, "Orchard"|"Command"|"Engines"|"Magazine"|"Receiving") { 7.5 } else { r.range(3.6, 6.9) as f64 };
        // A cross aisle must leave the depth of one full cot against
        // the back wall, including its two footboards.
        let depth=match name {
            "Barracks"|"Bunks"|"Ward"|"Rest"|"First aid"|"Infirmary"|"Mess"=>depth.max(4.85),
            "Water"|"Reservoir"=>depth.max(5.25), _=>depth
        };
        let side = u.perp()*(2.*j as f64-1.);
        let edge = at+side*width/2.+u*cursor[j];
        let pos = edge+u*(len/2.);
        let id = p.add(name, rectangle(pos, side, depth, len), Shape::Room, [floor; 2], if matches!(name,"Orchard"|"Command"|"Engines") { 4.5 } else { 2.9 });
        let mut access = Door::Ordinary;
        if let Some(other) = prior[j] {
            let change = *r.pick(&[Door::Bricked, Door::Later, Door::Later, Door::Open]);
            p.join(other, id, edge+side*1.8, u, floor, change, 1.4, 2.1);
            if change!=Door::Bricked&&r.chance(0.4) { access = Door::Bricked }
        }
        prior[j] = Some(id);
        rooms.push((id, pos, side, access));
        cursor[j]+=len
    }
    let len = cursor[0].max(cursor[1])+r.range(0.6, 2.) as f64;
    let role = if rooms.is_empty() { "Heading" } else if w.spur.is_some() { "Block" } else { "Passage" };
    let hall = p.add(role, rectangle(at, u, len, width), Shape::Run, [floor; 2], 2.6);
    p.join(prev, hall, at, u, floor, Door::Open, width-0.2, 2.1);
    for (id, pos, side, door) in rooms { p.join(hall, id, pos, side, floor, door, 1.5, 2.15) }
}

// A junction has an unobstructed peripheral walk. Equipment belongs to
// the hall, so the builder can distinguish an excavation from its contents.
fn equip(seed:u32,k:Cell,p:&mut Parcel,id:Key) {
    let s=p.space(id);
    let t=s.plan;
    let kind=if s.usage=="Hoist" {"Platform"} else {s.usage};
    let mut feature=|kind,offset:V,x,z,base,height|s.fittings.push(Fitting{
        kind,plan:Rect{centre:t.centre+t.axis*offset.x+t.axis.perp()*offset.y,axis:t.axis,half:v(x,z)*0.5},
        base:TRACK+base,height
    });
    match kind {
        "Pumps"=>{feature("Grated sump",V::ZERO,4.,3.,-2.8,2.8);feature("Pump bank",v(0.,2.5),3.,1.2,0.,1.6)}
        "Transfer"=>{feature("Turntable",V::ZERO,6.,6.,-0.6,0.6);feature("Siding",v(0.,4.),8.,1.4,0.,0.12)}
        "Quarry"=>for x in [-2.8,2.8]{for z in [-2.8,2.8]{feature("Pillar",v(x,z),1.6,1.6,0.,s.height)}},
        "Flood basin"=>feature("Water",V::ZERO,8.,7.,-0.5,0.65),
        "Cavern"=>feature("Breakthrough",V::ZERO,6.,5.,3.,2.),
        "Platform"=>feature("Platform",v(0.,4.2),7.,1.7,0.,0.14),
        "Switch room"=>feature("Cable rack",V::ZERO,5.,0.9,0.,2.),
        "Chapel"=>feature("Altar",V::ZERO,2.2,1.,0.,1.),
        "Shelter"=>feature("Bunks",V::ZERO,4.,2.,0.,2.),
        _=>feature("Tool racks",V::ZERO,3.+(salt(seed,k,51)%3) as f64,1.5,0.,2.1)
    }
}

// Long runs in dry, competent rock need little besides cable isolation
// and tools. A seam is shared by neighbouring headings across plot lines.
fn dry_seam(seed:u32,k:Cell)->bool {
    salt(seed,Cell::new(k.x.div_euclid(4),k.y.div_euclid(4)),80)%6==0
}

fn freight(seed:u32,mut k:Cell,mut j:Cell,length:f64)->bool{
    if (k.x,k.y)>(j.x,j.y) {std::mem::swap(&mut k,&mut j)}
    length>210. || (length>145. && random(salt(seed,j,9),k,10).chance(0.35))
}

fn junction(seed:u32,k:Cell,p:&mut Parcel) {
    // Survey both halves of the graph, although only the lower address
    // owns the excavation. The principal haul sets out the breast wall.
    let arms=HILLS.arms(k,p.origin,&mut |j|HILLS.site(seed,j));
    let tracks=arms.iter().filter(|(j,d)|freight(seed,k,*j,d.length())).count();
    let axis=arms.iter().max_by_key(|(j,d)| (freight(seed,k,*j,d.length()),d.length() as u32))
        .map_or(V::X,|(_,d)|d.normalize());
    let mut r=random(seed,k,32);
    let wet=condition(seed,k).water;
    let kind=if tracks>1 {"Transfer"}else if tracks==1 {if wet>0.38 {"Pumps"}else{"Receiving"}}else if dry_seam(seed,k){*r.pick(&["Switch room","Tool store","Shelter"])}else if wet>0.45 {"Flood basin"}else if wet>0.23 {"Pumps"}else{match r.int(0,99) {
        0=>"Chapel",1..=8=>"Quarry",9..=17=>"Cavern",18..=38=>"Tool store",
        39..=59=>"Shelter",60..=83=>"Switch room",_=>"Tool store"
    }};
    let h=if matches!(kind,"Quarry"|"Cavern"){r.range(5.5,8.) as f64}else{4.};
    // Keep every approach in the common 6 m radius apron. The outer
    // wall depends on the installation and ends before the second cut.
    let half=match kind {
        "Quarry"=>v(11.5,10.),"Cavern"=>v(10.,9.),"Transfer"=>v(11.,7.5),
        "Receiving"=>v(10.5,7.8),"Chapel"=>v(9.,6.6),"Pumps"=>v(8.5,7.),_=>v(7.,6.6)
    };
    let id=p.add(kind,Rect{centre:V::ZERO,half:half+v(0.,arms.len().saturating_sub(2) as f64*0.87),axis},Shape::Room,[TRACK;2],h);
    if matches!(kind,"Cavern"|"Quarry"){p.space(id).lining="Raw rock"}
    equip(seed,k,p,id);
}

// Set an incoming way back to the actual breast wall. The hall was
// surveyed first, even across a parcel boundary or at an oblique meeting.
fn contact(seed:u32,k:Cell,out:V)->(f64,Face){
    let at=HILLS.site(seed,k);
    let a=proposal(seed,k);
    let (rect,face)=if HILLS.winner(seed,k,at,a){
        (Rect{centre:V::ZERO,axis:a.axis,half:V::splat(7.)},Face::wall(a.year,"Concrete"))
    }else{
        let mut p=Parcel::new(Owner::Site(k),at);
        junction(seed,k,&mut p);(p.spaces[0].plan,Face::wall(1904,p.spaces[0].lining))
    };
    ((rect.half.x/rect.axis.dot(out).abs()).min(rect.half.y/rect.axis.perp_dot(out).abs())-0.16,face)
}

fn connect(seed:u32,k:Cell,j:Cell,p:Point,d:V)->Parcel {
    let mut way=Parcel::new(Owner::Way(k,j),p);
    let mut r=random(salt(seed,j,9),k,10);
    let len=d.length(); let u=d/len;
    let rail=freight(seed,k,j,len);

    let (start,near)=contact(seed,k,u);
    let (offset,far)=contact(seed,j,-u);
    let finish=len-offset;
    let n=if rail {((finish-start)/30.).ceil() as usize | 1} else {(((finish-start)/13.).floor() as usize).max(3)};
    let mut a=u*start;let mut y=TRACK;let mut last=(Owner::Site(k),0);
    let dry=dry_seam(seed,k);
    let fed=condition(seed,k).power || condition(seed,j).power;
    let flooded=!dry && condition(seed,k).water>0.29;
    let fault=r.int(2,n as i32-1) as usize;
    let sealed=r.chance(0.28);
    let mut bays=vec![];
    for i in 1..=n {
        let x=start+(finish-start)*i as f64/n as f64;
        let offset=if rail||i==n||i==1||i+1==n||i.abs_diff(n/2)<=1 {0.}else{r.range(-2.8,2.8) as f64};
        let b=u*x+u.perp()*offset;
        let next=if i==n {TRACK}
            else if rail {TRACK-0.012*(x-start).min(finish-x)}
            else if flooded && (i==n/2 || i+1==n/2) {TRACK-0.76}
            else {TRACK+r.range(-0.35,0.22) as f64};
        let (name,w,h)=if rail {("Freight",4.2,4.)}else if r.chance(0.13){("Squeeze",0.85,1.45)}else{("Drift",r.range(1.2,2.) as f64,2.2)};
        let dir=(b-a).normalize();
        let plan=rectangle(a,dir,a.distance(b),w);
        let id=way.add(name,plan,Shape::Run,[y,next],h);
        let s=way.spaces.last_mut().unwrap();
        if rail{
            s.gauge=Some(1.);s.drain=true;
            if fed {
                s.fittings.push(Fitting{kind:"Traction feeder",plan,base:y,height:h});
            }
        }
        if !rail && i==n/2 && name!="Squeeze"{s.drain=true}
        s.lining=if dry {"Raw rock"} else if i==fault {"Timber"} else if i<fault {"Brick"} else if rail {"Concrete"} else {"Raw rock"};
        if !dry && i==fault {
            // Recess the posts outside the clear section. Each frame
            // reserves an extra 160 mm around the failed crown.
            let mut x=0.68-plan.half.x;
            let slip=0.54*plan.half.x;
            while x<plan.half.x-0.5 {
                s.fittings.push(Fitting{kind:"Timber frame",plan:Rect{centre:plan.centre+dir*x,half:v(0.09,w/2.+0.16),..plan},base:(y+next)/2.+x*(next-y)/a.distance(b),height:h+0.16});
                // Double the sets at the two crushed margins of the fault.
                let margin=(x.abs()-slip).abs();
                x+=if margin<1.35 {0.84}else{1.72+0.34*(x*0.84).sin()};

            }
        }
        if flooded && !rail && i==n/2 {
            s.fittings.push(Fitting{kind:"Failed drain",plan,base:y.min(next)-0.1,height:0.24});
        }
        let (pw,ph)=if i==1{(w,h)}else{let t=&way.spaces[i-2];(t.plan.half.y*2.,t.height)};
        let door=if !rail&&sealed&&i==fault{Door::Sealed}else{Door::Open};
        way.join(last,id,a,dir,y,door,w.min(pw)-0.1,h.min(ph)-0.1);
        // Track gangs recess into the wall every chain of cuts. Equipment
        // and small works use the middle third, away from converging lines.
        if i>1&&i<n&&h>=2.2 {
            let side=dir.perp()*if i%2==0 && (!rail || i!=n/2+1) {1.}else{-1.};
            let at=plan.centre+side*w/2.;
            if rail || i%2==0 {bays.push((i,id,at,side,(y+next)/2.,false))}
            if !dry && i==n/2 && len>135. && random(salt(seed,j,109),k,110).chance(0.4){
                bays.push((i,id,plan.centre-side*w/2.,-side,(y+next)/2.,true))
            }
        }
        last=id;a=b;y=next
    }
    let s=&way.spaces[last.1];
    let end=(s.plan.half.y*2.-0.1,s.height-0.1);
    for (i,parent,at,dir,h,work) in bays {
        way.scope(i*2+usize::from(work));
        let mut q=random(salt(seed,j,67),k,i as u32);
        if work {
            let rooms=match q.int(0,4){
                0=>vec!["Shelter","Bunks"],1=>vec!["Post","Guard"],2=>vec!["Powder store","Fuse store"],
                3=>vec!["Telephone","Battery"],_=>vec!["Water gallery","Pumps"]
            };
            drive(&mut way,&mut q,parent,at,dir,h,Wing{rooms,spur:None});
        }else{
            let (role,depth,width)=if rail && i==n/2+1 {("Pump recess",5.6,6.4)}
                else if rail&&i==fault {("Passing place",3.,12.)}
                else if !rail&&q.chance(0.45){("Side heading",q.range(3.,8.) as f64,1.6)}
                else{("Refuge",1.6,2.4)};
            let id=way.add(role,rectangle(at,dir,depth,width),Shape::Room,[h;2],if role=="Pump recess"{3.4}else{2.4});
            way.join(parent,id,at,dir,h,Door::Open,width.min(2.),2.1);
            if role=="Pump recess" {
                way.terminal(End::Outfall,id,at+dir*4.71,dir,h+3.24,3.6);
            }
        }
    }
    way.join(last,(Owner::Site(j),0),a,u,y,Door::Open,end.0,end.1);
    way.openings[0].faces[0]=near;
    way.openings.last_mut().unwrap().faces[1]=far;
    way.commission(salt(seed,k,96)^salt(seed,j,97));
    way
}
