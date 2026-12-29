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
    let (count, span) = specification(seed, k);
    let mut r = random(seed, k, 3);
    let axis = V::from_angle(r.range(0., 6.2831855) as f64);
    let end = 7.+count as f64*span+10.;
    let plot = Rect { centre: axis*((end-28.)/2.), axis, half: v((end+28.)/2., if count<8 { 60. } else { 110. }) };
    Institution { builder: salt(seed, Cell::new(k.x.div_euclid(5), k.y.div_euclid(5)), 7), year: r.int(1927, 1939) as u16,
        purpose: if count<8 { "Outpost" } else if count<21 { "Fort" } else { "District" }, state: condition(seed, k), depth: r.range(20., 38.) as f64, axis, plot }
}

fn rectangle(start: V, axis: V, len: f64, width: f64) -> Rect { Rect { centre: start+axis*(len/2.), axis, half: v(len/2., width/2.) } }

fn stair(p: &mut Parcel, c: V, u: V, size: f64, low: f64, high: f64) -> Key {
    let turns = ((high-low)/5.4).ceil() as u16;
    let steps = ((high-low)/(4.*0.18*turns as f64)).ceil() as u16;
    p.add("Hoist", Rect { centre: c, axis: u, half: V::splat(size/2.) }, Shape::Stair { turns, steps_per_flight: steps, well: 2.2, flight_width: 1.4 }, [low, high], 4.)
}

// A survey precedes the appropriation. The contour slopes across the
// institution axis. The observation sectors are expressed in that frame.
#[derive(Debug)]
pub(super) struct Survey {
    pub slope: f64, pub rock: f64, pub funds: f64, pub revisions: usize,
    pub sectors: Vec<f64>, pub floors: usize, pub stopped: bool, pub duty: &'static str,
}
pub(super) fn brief(seed:u32,k:Cell)->Survey {
    let mut r=random(seed,k,31);
    let (n,_)=specification(seed,k);
    let slope=r.range(-1.,1.) as f64;
    let rock=r.f() as f64;
    let funds=r.f() as f64;
    let revisions=r.int(0,4) as usize;
    let duty=if n>=8 {"Fort"} else {*r.pick(&["Shelter","Powder store","Relay","Water gallery","Watch post"])};
    let count=if n<8 {1} else {r.int(2,(n/3+2) as i32) as usize};
    let mut sectors=(0..count).map(|_|r.range(-1.,1.) as f64).collect::<Vec<_>>();
    sectors.sort_by(f64::total_cmp);
    let stopped=funds<0.13 && rock<0.72;
    let floors=if !stopped && slope.abs()>0.58 && (rock<0.48 || n<4) {3+usize::from(funds>0.55)} else {1};
    Survey{slope,rock,funds,revisions,sectors,floors,stopped,duty}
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

fn portal(p:&mut Parcel,r:&mut Rng,from:Key,at:V,u:V,h:f64,goods:bool) {
    let (name,w)=if goods {("Goods",3.5)} else {("Men",2.2)};
    let side=if goods {u.perp()}else{-u.perp()};
    let lock=cut(p,"Lock",from,at,u*3.8+at,w,h,false);
    p.openings.last_mut().unwrap().door=Door::Sealed;
    let bend=at+u*3.8;
    let end=bend+u*r.range(5.,8.) as f64;
    let gate=cut(p,name,lock,bend,end,w,h,goods);
    p.openings.last_mut().unwrap().door=Door::Steel;
    let turn=end-u*w/2.+side*w/2.;
    cut(p,"Approach",gate,turn,turn+side*r.range(4.,9.) as f64,w,h,false);
    let check=if goods {*r.pick(&["Scales","Inspection","Dispatch","Stores"])}else{*r.pick(&["Sentry","First aid","Cloaks","Orderly"])};
    let wall=bend+u*2.-side*w/2.;
    let id=p.add(check,rectangle(wall,-side,3.6,3.4),Shape::Room,[h;2],2.6);
    p.join(gate,id,wall,-side,h,Door::Ordinary,1.2,2.);
}

fn build(seed:u32,k:Cell,origin:Point,work:Option<Institution>)->Parcel {
    let mut p=Parcel::new(Owner::Site(k),origin);
    p.work=work;
    let Some(a)=work else {junction(seed,k,&mut p);return p};
    let b=brief(seed,k);
    let u=a.axis;
    let h=-a.depth;
    let hub=stair(&mut p,V::ZERO,u,14.,TRACK,h);
    equip(seed,k,&mut p,hub);
    let (n,span)=specification(seed,k);
    let large=n>=8;
    let mut r=random(seed,k,5);
    let reach=n as f64*span;
    let cross=u.perp()*b.slope.signum();
    let width=2.6+0.8*b.funds;
    let use_rooms=match b.duty {
        "Shelter"=>vec!["Bunks","Wash","Water"],"Powder store"=>vec!["Magazine","Shells","Guard"],
        "Relay"=>vec!["Exchange","Battery","Cable"],"Water gallery"=>vec!["Pumps","Water","Filter"],
        _=>vec!["Guard","Radio","Stores"]
    };
    if b.floors>1 {
        // Landings must be at complete stair revolutions. Extend the same
        // well toward the crest, then distribute functions by lift stop.
        let top= -6.;
        let turns=b.floors*3;
        let shaft=p.space(hub);
        shaft.floor[1]=top;
        shaft.shape=Shape::Stair{turns:turns as u16,steps_per_flight:7,well:2.2,flight_width:1.4};
        for level in 0..b.floors {
            let y=TRACK+(top-TRACK)*(level+1) as f64/b.floors as f64;
            if level+1<b.floors {p.space(hub).landings.push(y)}
            let mut rooms=if level==0 {use_rooms.clone()} else if level+1==b.floors {vec!["Filter","Rest","Post"]} else if level==1 {vec!["Barracks","Kitchen","Infirmary"]}
                else {vec!["Command","Exchange","Signals"]};
            rooms.push(*r.pick(&["Tools","Wash","Radio","Command","Spares","Water"]));
            let axis=if level+1==b.floors || r.chance(0.5){u}else{cross};
            p.scope(10+level);
            drive(&mut p,&mut r,hub,axis*7.,axis,y,Wing{rooms,spur:None});
            if level+1==b.floors {sight(&mut p,u,cross,b.sectors[0]);}
            let extra=vec![*r.pick(&["Guard","Store","Aid","Bunks","Pump","Pantry"]),*r.pick(&["Battery","Cable","Food","Signals"])];
            if level+1<b.floors {extend(&mut p,20+level,|p|drive(p,&mut r,hub,-axis*7.,-axis,y,Wing{rooms:extra,spur:None}));}
        }
        p.scope(1);
        portal(&mut p,&mut r,hub,-u*7.,-u,top,false);
        return p
    }
    if b.stopped {
        // Only the funded distance receives lining. Survey headings die
        // at the appropriation limit, with no imaginary finished rooms.
        let end=reach*(0.22+b.funds*2.);
        p.scope(30);
        let lined=cut(&mut p,"Lined",hub,u*7.,u*(end+7.),width,h,false);
        for i in 0..(3+b.revisions) {
            let at=u*(7.+end*(i as f64+0.5)/(3+b.revisions) as f64);
            let dir=cross*if i%2==0{1.}else{-1.};
            let name=*r.pick(&["Trial bore","Air heading","Pilot","Drain heading","Test face","Crosscut","Blind drive","Probe"]);
            let len=r.range(8.,36.) as f64;
            let probe=if i==0 || r.chance(0.35){Some(*r.pick(&["Drain trial","Winze approach","Fault probe","Air trial","Spoil spur","Relief cut"]))}else{None};
            extend(&mut p,50+i,|p|{
                let id=cut(p,name,lined,at,at+dir*len,1.6,h,false);
                p.space(id).lining="Raw rock";
                p.openings.last_mut().unwrap().door=*r.pick(&[Door::Open,Door::Steel,Door::Open]);
                if let Some(label)=probe {
                    let turn=at+dir*len;
                    let tip=turn+(dir*b.rock+u*b.slope).normalize_or(dir)*r.range(3.,12.) as f64;
                    let drift=cut(p,label,id,turn,tip,1.4,h,false);
                    p.space(drift).lining="Raw rock";
                }
            });
        }
        return p
    }
    let mut goods=None;
    for i in 0..if large{2}else{1} {
        let cargo=i==1;
        let flank=if cargo {cross}else{-cross};
        // The haul road climbs across the slope, the foot access follows
        // the nearest contour. They meet the trunk on independent bearings.
        let grade=if cargo {0.72*b.slope.abs()}else{0.55*(1.-b.rock)};
        let dir=(flank+grade*u).normalize();
        let back=(flank*grade-u).normalize();
        p.scope(1+i);
        if large {
            let length=if cargo {40.+b.funds*34.}else{46.+b.slope.abs()*36.};
            let feed=cut(&mut p,if cargo{"Goods drive"}else{"Men's drive"},hub,dir*7.,dir*length,if cargo{3.4}else{2.6},h,cargo);
            let start=dir*(length-2.)+back*if cargo{1.7}else{1.3};
            portal(&mut p,&mut r,feed,start,back,h,cargo);
            let mid=dir*(length*0.5+1.)+back*if cargo{1.7}else{1.3};
            if cargo {goods=Some((feed,dir*length*0.65))}
            let count=if cargo {3}else{3+(b.funds*3.) as usize};
            extend(&mut p,5+i,|p|vaults(p,feed,mid,back,h,count,12.+b.rock*7.,cargo));
        } else {portal(&mut p,&mut r,hub,-u*7.,-u,h,false)}
    }
    // A turn across bedding is expensive. Follow a weak seam until
    // the observation sectors force a change of direction.
    let mut start=u*7.;
    let mut last=hub;
    let mut y=h;
    let mut tracks=vec![];
    let toe=if large {85.+b.funds*32.}else{reach*0.43};
    let mut points=vec![u*toe];
    if large {
        let shift=(1.-b.rock)*65.;
        points.push(u*(toe+(reach-toe)*(0.23+0.38*b.slope.abs()))+cross*shift);
    }
    points.push(u*reach+cross*b.sectors[b.sectors.len()/2]*if large{38.}else{8.});
    for (i,end) in points.into_iter().enumerate() {
        p.scope(30+i);
        let id=cut(&mut p,"Gallery",last,start,end,width,y,true);
        let next=h+(end.dot(u)-7.)*0.001;
        let s=p.space(id);s.floor[1]=next;s.drain=true;
        tracks.push((id,start,end,y,next));
        start=end;last=id;y=next;
    }
    if let Some((feed,at))=goods {
        if b.funds>0.38 || b.revisions>=3 {
            let to=u*(toe*0.54);
            extend(&mut p,40,|p|{
                let chord=cut(p,"Chord",feed,at,to,3.,h,true);
                p.join(chord,tracks[0].0,to,(to-at).normalize(),h,Door::Open,2.,2.3);
            });
        }
    }
    p.scope(41);
    cut(&mut p,"Escape",last,start,start+u*6.,1.4,y,false);
    let station=|x:f64|{
        let &(id,a,z,lo,hi)=tracks.iter().find(|t|t.2.dot(u)>=x).unwrap();
        let t=(x-a.dot(u))/(z-a).dot(u);
        (id,a.lerp(z,t),lo+(hi-lo)*t,(z-a).normalize())
    };

    // Supply groups face the first rail, with explosive handling isolated
    // across the goods drive. Rebuilding adds space on a separate key.
    let groups=if large {vec![
        (20.,-1.,vec!["Kitchen","Water","Pantry","Mess"]),
        (44.,-1.,vec!["Infirmary","Ward","Wash"]),
        (toe-15.,-1.,vec!["Guard","Exchange","Command"]),
        (toe-14.,1.,vec!["Engines","Cooling","Fuel","Filter"]),
        (toe-36.,1.,vec!["Receiving","Stores","Workshop"])]
    } else {vec![(toe*0.66,-1.,use_rooms)]};
    for (i,(x,side,rooms)) in groups.into_iter().enumerate() {
        let (id,at,y,_)=station(x);
        let dir=cross*side;
        extend(&mut p,60+i,|p|drive(p,&mut r,id,at+dir*(width/2.),dir,y,Wing{rooms,spur:None}));
    }
    if large {
        // A wagon can stand clear of the through line before the fork.
        let (parent,at,floor,tangent)=station(toe+9.);
        let heel=at+tangent*11.+tangent.perp()*3.9;
        extend(&mut p,75,|p|{
            let turn=cut(p,"Points",parent,at,heel,2.3,floor,true);
            cut(p,"Siding",turn,heel,heel+tangent*(10.+b.funds*10.),2.5,floor,true);
        });
    }
    // Sectors on opposite flanks depart independently. Shallow angles
    // produce long forks. Fall back to a shorter crosscut in cramped rock.
    for (i,&bearing) in b.sectors.iter().enumerate() {
        let mut branch=random(seed,k,100+i as u32);
        let sign=if bearing<0.{-1.}else{1.};
        let mut rooms=vec!["Filter","Rest","Post"];
        rooms.insert(branch.int(0,3) as usize,*branch.pick(&["Telephone","Ready rack","Periscope","Relay","Aid","Lookout"]));
        // Two neighbouring fields of fire can share their supply spur.
        let shared=if i>0 && large && (bearing-b.sectors[i-1]).abs()<0.5 {
            p.spaces.iter().find(|s|s.key.1==(99+i)*256&&s.usage=="Branch"&&s.plan.half.x>22.).map(|s|(s.key,s.plan,s.floor[0]))
        } else {None};
        if let Some((parent,arm,floor))=shared {
            let dir=(arm.axis*0.45+arm.axis.perp()*u.perp_dot(cross)).normalize();
            let at=arm.centre+dir*1.1;
            let made=extend(&mut p,100+i,|p|{
                drive(p,&mut branch,parent,at,dir,floor,Wing{rooms:rooms.clone(),spur:Some(25.+b.funds*25.)});
                sight(p,u,cross,bearing);
            });
            if made {continue}
        }
        for j in 0..6 {
            let f=if j==0 {0.93-bearing.abs()*(0.23+0.42*b.rock)}else{branch.range(0.12,0.93) as f64};
            let x=if large {toe+(reach-toe)*f}else{reach*(0.60+0.17*f)};
            let (id,at,y,tangent)=station(x);
            let side=if j>=4{-sign}else{sign};
            let normal=tangent.perp()*side*u.perp_dot(cross);
            let length=if large {(reach-x).min(180.)*(0.4+b.funds*0.5)}else{12.};
            let run=if j<2 && large {length}else{0.};
            let offset=if large {(34.+bearing.abs()*34.)/(1.+j as f64*0.24)}else{9.};
            let ray=tangent*run+normal*offset;
            let dir=ray.normalize();
            let root=at+dir*((width/2.-0.12)/dir.dot(normal));
            if extend(&mut p,100+i,|p|{
                drive(p,&mut branch,id,root,dir,y,Wing{rooms:rooms.clone(),spur:Some(ray.length())});
                sight(p,u,cross,bearing);
            }) {break}
        }
    }
    for i in 0..n/4+b.revisions+1 {
        let mut q=random(seed,k,200+i as u32);
        let x=if large {toe+(reach-toe)*q.range(0.03,0.94) as f64}else{reach*q.range(0.31,0.8) as f64};
        let (parent,at,floor,dir)=station(x);
        let side=dir.perp() * *q.pick(&[-1.,1.]);
        let mouth=at+side*width/2.;
        let mut rooms=vec![];
        if i<b.revisions || (q.f() as f64)<b.funds {
            for _ in 0..q.int(1,4) {rooms.push(*q.pick(&["Magazine","Racks","Halt","Cables","Bunks","Signals","Workshop","Stores","Reservoir","Tools"]))}
        }
        extend(&mut p,200+i,|p|drive(p,&mut q,parent,mouth,side,floor,Wing{rooms,spur:None}));
    }
    p
}
fn sight(p:&mut Parcel,u:V,cross:V,bearing:f64) {
    let post=p.spaces.iter_mut().rev().find(|s|s.usage=="Post").unwrap();
    post.fittings.push(Fitting{kind:"Sight line",plan:Rect{centre:post.plan.centre,axis:(u+cross*bearing).normalize(),half:v(0.7,0.1)},base:post.floor[0]+1.5,height:0.2});
}

fn drive(p: &mut Parcel, r: &mut Rng, parent: Key, root: V, u: V, y: f64, w: Wing) {
    let mut floor = y; let mut at = root; let mut prev = parent;
    let width = if w.rooms.is_empty() { 1.35 } else { 2.2 };
    // In the most oblique drive (0.36 rad), the corner of an 8.6 m deep suite projects 3.04 m back towards the rail.
    let mut lead = w.spur.unwrap_or_else(||r.range(4.,6.) as f64);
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
        let len = if matches!(name, "Engines"|"Barracks"|"Ward") { r.range(6., 8.) } else { r.range(3.3, 5.6) } as f64;
        let depth = if matches!(name, "Engines"|"Magazine"|"Receiving") { 7.5 } else { r.range(3.6, 6.9) as f64 };
        let side = u.perp()*(2.*j as f64-1.);
        let edge = at+side*width/2.+u*cursor[j];
        let pos = edge+u*(len/2.);
        let id = p.add(name, rectangle(pos, side, depth, len), Shape::Room, [floor; 2], if name=="Engines" { 4.5 } else { 2.9 });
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

fn junction(seed:u32,k:Cell,p:&mut Parcel) {
    let mut r=random(seed,k,32);
    let wet=condition(seed,k).water;
    let kind=if dry_seam(seed,k){*r.pick(&["Switch room","Tool store","Shelter"])}else if wet>0.45 {"Flood basin"}else if wet>0.23 {"Pumps"}else{match r.int(0,99) {
        0=>"Chapel",1..=8=>"Quarry",9..=17=>"Cavern",18..=38=>"Transfer",
        39..=59=>"Shelter",60..=83=>"Switch room",_=>"Tool store"
    }};
    let h=if matches!(kind,"Quarry"|"Cavern"){r.range(5.5,8.) as f64}else{4.};
    // Keep every approach in the common 6 m radius apron. The outer
    // wall depends on the installation and ends before the second cut.
    let half=match kind {
        "Quarry"=>v(11.5,10.),"Cavern"=>v(10.,9.),"Transfer"=>v(11.,7.5),
        "Chapel"=>v(9.,6.6),"Pumps"=>v(8.5,7.),_=>v(7.,6.6)
    };
    let id=p.add(kind,Rect{centre:V::ZERO,half,axis:V::from_angle(r.range(0.,3.14) as f64)},Shape::Room,[TRACK;2],h);
    if matches!(kind,"Cavern"|"Quarry"){p.space(id).lining="Raw rock"}
    equip(seed,k,p,id);
}

fn connect(seed:u32,k:Cell,j:Cell,p:Point,d:V)->Parcel {
    let mut way=Parcel::new(Owner::Way(k,j),p);
    let mut r=random(salt(seed,j,9),k,10);
    let len=d.length(); let u=d/len;
    let rail=len>210. || (len>145.&&r.chance(0.35));
    let n=if rail {((len-12.)/32.).ceil() as usize} else {(len/15.).floor() as usize};
    let mut a=u*6.;let mut y=TRACK;let mut last=(Owner::Site(k),0);
    let dry=dry_seam(seed,k);
    let flooded=!dry && condition(seed,k).water>0.29;
    let fault=r.int(2,n as i32-1) as usize;
    let sealed=r.chance(0.28);
    let mut bays=vec![];
    for i in 1..=n {
        let x=6.+(len-12.)*i as f64/n as f64;
        let offset=if rail||i==n||i==1||i+1==n||i.abs_diff(n/2)<=1 {0.}else{r.range(-2.8,2.8) as f64};
        let b=u*x+u.perp()*offset;
        let next=if rail||i==n {TRACK}
            else if flooded && (i==n/2 || i+1==n/2) {TRACK-0.68}
            else {TRACK+r.range(-0.36,0.36) as f64};
        let (name,w,h)=if rail {("Freight",4.2,4.)}else if r.chance(0.13){("Squeeze",0.85,1.45)}else{("Drift",r.range(1.2,2.) as f64,2.2)};
        let dir=(b-a).normalize();
        let plan=rectangle(a,dir,a.distance(b),w);
        let id=way.add(name,plan,Shape::Run,[y,next],h);
        let s=way.spaces.last_mut().unwrap();
        if rail{s.gauge=Some(1.)}
        s.lining=if dry {"Raw rock"} else if i==fault {"Timber"} else if i<fault {"Brick"} else if rail {"Concrete"} else {"Raw rock"};
        if !dry && i==fault {
            // Recess the posts outside the clear section. Each frame
            // reserves an extra 160 mm around the failed crown.
            for x in [-3.,-1.5,0.,1.5,3.] {
                s.fittings.push(Fitting{kind:"Timber frame",plan:Rect{centre:plan.centre+dir*x,half:v(0.09,w/2.+0.16),..plan},base:(y+next)/2.+x*(next-y)/a.distance(b),height:h+0.16});
            }
        }
        if flooded && i==n/2 {
            s.fittings.push(Fitting{kind:"Failed drain",plan,base:y.min(next)-0.1,height:0.24});
        }
        let (pw,ph)=if i==1{(w,h)}else{let t=&way.spaces[i-2];(t.plan.half.y*2.,t.height)};
        let door=if sealed&&i==fault{Door::Sealed}else{Door::Open};
        way.join(last,id,a,dir,y,door,w.min(pw)-0.1,h.min(ph)-0.1);
        // Track gangs recess into the wall every chain of cuts. Equipment
        // and small works use the middle third, away from converging lines.
        if i>1&&i<n&&h>=2.2 {
            let side=dir.perp()*if i%2==0 {1.}else{-1.};
            let at=plan.centre+side*w/2.;
            if rail || i%3==0 {bays.push((i,id,at,side,(y+next)/2.,false))}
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
            let (role,depth,width)=if rail&&i==fault {("Passing place",3.,18.)}
                else if !rail&&q.chance(0.45){("Side heading",q.range(3.,8.) as f64,1.6)}
                else{("Refuge",1.6,2.4)};
            let id=way.add(role,rectangle(at,dir,depth,width),Shape::Room,[h;2],2.4);
            way.join(parent,id,at,dir,h,Door::Open,width.min(2.),2.1);
        }
    }
    way.join(last,(Owner::Site(j),0),a,u,y,Door::Open,end.0,end.1);
    way
}
