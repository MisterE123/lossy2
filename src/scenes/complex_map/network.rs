//! Expand only the decks intersected by the query. Shafts own every
//! landing; each drive owns both of its breakthroughs, even across titles.
use super::*;
use basin::{District,Deck,Cut,MAIN,STEP};
use crate::scenes::desert::Desert;
use crate::far::Surface as _;

fn owner(k:Cell,level:i64)->Owner {Owner::Site(Cell::new(k.x*32+level,k.y))}
fn station(k:Cell)->Key {(owner(k,0),0)}
fn estate(d:District)->Institution {
    Institution{builder:d.key as u32,year:d.start,purpose:basin::DUTIES[d.duty],
        state:State{years:1978-d.start,upkeep:0.29+0.065*d.budget as f32,
            power:d.key%5!=1,water:d.water as f32*if d.key%5==1{0.87}else{0.31}},
        axis: -V::Y,depth: -MAIN,plot:Rect{centre:V::ZERO,axis:V::X,half:V::splat(246.)}}
}
pub fn regions(seed:u32,q:Window,mut f:impl FnMut(basin::Charter)){
    let at=q.centre.delta(Point::metres(V::ZERO));
    let low=((at-q.half-830.)/basin::PITCH).floor().as_i64vec2();
    let high=((at+q.half+830.)/basin::PITCH).floor().as_i64vec2();
    for z in low.y..=high.y {for x in low.x..=high.x {f(basin::survey(seed,Cell::new(x,z)))}}
}
pub fn districts(seed:u32,q:Window)->Vec<District>{
    let mut out=vec![];
    regions(seed,q,|c| for d in c.nodes {
        if d.levels!=0 && Point::metres(d.at).delta(q.centre).abs().cmple(q.half+286.).all(){out.push(d)}
    });
    out
}
pub fn sites(seed:u32,q:Window,grain:f64)->Vec<(Owner,Point,Institution)> {
    districts(seed,q).into_iter().filter(|d|d.entrance && grain<=492.)
        .map(|d|(station(d.k).0,Point::metres(d.at),estate(d))).collect()
}
pub fn query(seed:u32,q:Window)->Vec<Parcel>{
    let mut out=vec![];
    regions(seed,q,|c|{
        if q.low<=MAIN+13. && q.high>=MAIN-3. {
            for &(a,b,load) in &c.links {
                let (a,b)=(c.nodes[a],c.nodes[b]);
                let delta=b.at-a.at;
                let mid=Point::metres((a.at+b.at)*0.5).delta(q.centre);
                if mid.abs().cmpgt(q.half+delta.abs()*0.5+49.).any(){continue}
                if mid.perp_dot(delta.normalize()).abs()>q.half.length()+47.{continue}
                let p=artery(seed,a,b,load);
                if p.hits(q){out.push(p)}
            }
        }
        for d in c.nodes.into_iter().filter(|d|d.levels!=0) {
            let offset=Point::metres(d.at).delta(q.centre);
            if offset.abs().cmpgt(q.half+278.).any(){continue}
            if offset.abs().cmple(q.half+87.).all(){
                let p=shaft(seed,d);
                if p.hits(q){out.push(p)}
            }
            for i in -6..=4{
                if !d.active(i) || i==0 {continue}
                let y=MAIN+STEP*i as f64;
                if y>q.high+2. || y+if i==4{30.}else{15.}<q.low{continue}
                let g=basin::deck(d,i);
                if !g.edges.iter().any(|e|{
                    let a=g.pts[e.a];let b=g.pts[e.b];
                    (offset+(a+b)*0.5).abs().cmple(q.half+(b-a).abs()*0.5+30.).all()
                }){continue}
                let p=build_deck(seed,d,i,&g);
                if p.hits(q){out.push(p)}
            }
        }
    });
    out
}
pub fn threshold(seed:u32,d:District)->crate::threshold::Work{
    let land=Desert(seed);
    let p=d.lip();
    let lip=glam::DVec3::new(p.x,land.floor(p),p.y);
    let mut w=crate::threshold::Work::ramp(lip,1.54,8.4,3.54,20.);
    w.parts.retain(|a|a.pos.z> -28.35);
    w
}
fn shaft(seed:u32,d:District)->Parcel {
    let mut p=Parcel::new(station(d.k).0,Point::metres(d.at));
    p.work=Some(estate(d));
    let mut stops:Vec<_>=(-6..=4).filter(|&i|d.active(i)).map(|i|MAIN+STEP*i as f64).collect();
    if stops.len()==1 {stops.insert(0,MAIN-20.)}
    let bottom=stops[0];
    let ceiling=*stops.last().unwrap();
    let top=if d.entrance {Desert(seed).floor(d.lip())-3.54}else{ceiling};
    // Complete turns between landings. The last turn has a level
    // bridge to the surveyed approach if the rock cover is irregular.
    let turns=((ceiling-bottom)/5.) as u16;
    let mut high=ceiling;
    if d.entrance {high+=((top-ceiling)/5.).ceil()*5.}
    let turns=(turns+((high-ceiling)/5.) as u16).max(1);
    let id=p.add("Hoist",Rect{centre:V::ZERO,axis:-V::Y,half:V::splat(7.)},
        Shape::Stair{turns,steps_per_flight:8,well:2.65,flight_width:1.42},[bottom,high],4.);
    stops.retain(|&y|y>bottom && y<high);
    p.space(id).landings=stops;
    if d.entrance{
        // The top flight absorbs the residual cut, preserving the datum
        // of every lower landing and the level floor of the approach.
        p.space(id).floor[1]=top;
        let entry=p.add("Pithead",rect(v(0.,7.),V::Y,20.,3.08),Shape::Run,[top;2],3.04);
        p.join(id,entry,v(0.,7.),V::Y,top,Door::Open,2.95,2.78);
        p.terminal(End::Door,entry,v(0.,27.),V::Y,top,4.);
    }
    // A service landing between the running levels. Its concealed
    // branch occupies the interval independently of later district cuts.
    if (ceiling-bottom)>=40. && d.key%3!=0 {
        let y=bottom+10.;
        p.space(id).landings.insert(0,y);
        let name=match d.duty{
            0|6=>"Caves",2=>"Lot",3=>"Aquarium",4=>"Library",5=>"School",7=>"Rig",_=>"Forest"
        };
        fort::service_way(&mut p,id,V::X,y,name,&mut Rng::new(&[seed,d.key as u32,93]));
    }
    for (kind,offset) in [(End::Intake,v(5.62,5.61)),(End::Exhaust,v(-5.56,5.57)),
        (End::Mast,v(5.4,-5.71)),(End::Outfall,v(-5.4,-5.71)),(End::Spoil,v(-44.,23.))]{
        if !d.entrance && kind!=End::Intake {continue}
        let ground=Desert(seed).floor(d.at+offset);
        p.ends.push(Surface{kind,room:id,at:offset,axis:V::Y,base:if kind==End::Spoil {ground-0.4}else{MAIN+3.},
            top:ground,radius:if kind==End::Spoil {15.+d.budget as f64}else{2.4}});
    }
    p.commission(seed^d.key as u32);
    p
}
fn rect(a:V,u:V,l:f64,w:f64)->Rect{Rect{centre:a+u*l*0.5,axis:u,half:v(l,w)*0.5}}
fn radius(u:V,r:f64)->f64 {r/u.abs().max_element()-0.16}
fn artery(seed:u32,a:District,b:District,load:u16)->Parcel{
    let mut p=Parcel::new(Owner::Way(a.k,b.k),Point::metres(a.at));
    let mut r=Rng::new(&[seed,a.key as u32,b.key as u32]);
    let d=b.at-a.at;
    let u=d.normalize();
    let start=radius(u,7.);
    let length=d.length()-start*2.;
    let rail=load>=4;
    let width=if load>=11 {8.4}else if rail{5.8}else if load>=2{4.4}else{3.3};
    let h=if rail{5.4}else{3.65};
    let n=((length/33.).ceil() as usize)|1;
    let mut prev=station(a.k);
    let mut floor=MAIN;
    let mut bays=vec![];
    for j in 0..n {
        let l=length/n as f64;
        let at=u*(start+j as f64*l);
        let y=MAIN-0.008*l*(j+1).min(n-1-j) as f64;
        let id=p.add(if rail{"Freight"}else{"Service"},rect(at,u,l,width),Shape::Run,[floor,y],h);
        let s=p.space(id);
        s.lining=if j==n/2+1 {"Timber"}else if a.duty==6 && j<n/2 {"Raw rock"}else if a.start<1880 && j<n/3 {"Brick"}else{"Concrete"};
        s.drain=true;
        if rail {
            s.gauge=Some(1.);
            if j==0 || j+1==n {
                let dir=if j==0 {-u}else{u};
                let plan=Rect{centre:s.plan.centre+dir*(l*0.5-6.4),axis:dir,half:v(5.6,width*0.5)};
                s.fittings.push(Fitting{kind:"Transfer apron",plan,base:if j==0{floor}else{y},height:h});
            }
        }
        s.traffic=Traffic(PEOPLE|GOODS|WATER|POWER|if matches!(a.duty,0|6)||b.duty==6{SPOIL}else{ORDERS});
        if a.key%5!=1{s.fittings.push(Fitting{kind:"Traction feeder",plan:s.plan,base:floor,height:h})}
        if s.lining=="Timber"{timber(s)}
        p.join(prev,id,at,u,floor,Door::Open,width-0.4,h-0.22);
        let pump=j==n/2;
        let side=if j%2==1 && !pump{u.perp()}else{-u.perp()};
        let centre=at+u*(l*0.5)+side*(width*0.5);
        bays.push((id,centre,side,(floor+y)*0.5,pump));
        prev=id;floor=y;
    }
    p.join(prev,station(b.k),d-u*start,u,MAIN,Door::Open,width-0.4,h-0.22);
    for (j,(id,pt,side,y,pump)) in bays.into_iter().enumerate(){
        p.scope(j+1);
        if !pump && j>1 && j+2<n && j%5==2 {
            let names=programme(a.duty,&mut r,7);
            fort::suite(&mut p,&mut r,id,pt,side,y,names);
        }else{
            let (use_,l,w,h)=if pump{("Pump recess",5.6,6.4,3.4)}
                else if j%5==3 {("Passing place",3.,11.,3.)}
                else if j%5==1 {("Telephone",3.8,3.8,3.)}
                else if j%5==4 {("Tool store",4.,4.,3.)}
                else{("Refuge",2.2,3.2,2.6)};
            let room=p.add(use_,rect(pt,side,l,w),Shape::Room,[y;2],h);
            p.join(id,room,pt,side,y,Door::Open,1.9,2.15);
            if pump{
                let at=pt+side*4.71;
                p.ends.push(Surface{kind:End::Outfall,room,at,axis:side,base:y+3.24,top:Desert(seed).floor(a.at+at),radius:3.6});
            }
        }
    }
    p.commission(seed^a.key as u32);
    p
}
fn timber(s:&mut Space){
    let mut z=0.68-s.plan.half.x;
    while z<s.plan.half.x-0.35 {
        let plan=Rect{centre:s.plan.centre+s.plan.axis*z,half:v(0.09,s.plan.half.y+0.13),..s.plan};
        s.fittings.push(Fitting{kind:"Timber frame",plan,base:s.floor[0],height:s.height+0.17});
        z+=1.53+0.49*(z*0.517).cos();
    }
}


// Recipes are material paths. A suite is a contiguous part of one
// process, occasionally taken over by the late shift or first aid.
fn programme(duty:usize,r:&mut Rng,n:usize)->Vec<&'static str>{
    let trades:&[&str]=match duty{
        0=>&["Lamp room","Tools","Workshop","Spares","Receiving","Repair","Stores","Dispatch"],
        1=>&["Stores","Workshop","Battery","Repair","Inspection","Scales","Dispatch","Tools"],
        2=>&["Receiving","Stores","Racks","Scales","Workshop","Dispatch","Magazine","Guard"],
        3=>&["Filter","Water","Pumps","Workshop","Reservoir","Wash","Engines","Orchard"],
        4=>&["Guard","Telephone","Exchange","Command","Records","Printer","Relay","Radio"],
        5=>&["First aid","Ward","Infirmary","Mess","Kitchen","Pantry","Orchard","Chapel","Rest"],
        6=>&["Lamp room","Tools","Wash","Workshop","Spares","Scales","Racks","First aid"],
        _=>&["Fuel","Engines","Battery","Cooling","Filter","Fan room","Repair","Workshop"]
    };
    let shift=&["Lamp room","Wash","Barracks","Mess","Kitchen","Bunks","Rest","First aid","Telephone","Chapel"];
    let recipe=if r.chance(0.23){&shift[..]}else{trades};
    let first=r.int(0,recipe.len() as i32-1) as usize;
    (0..n).map(|j|recipe[(first+j)%recipe.len()]).collect()
}
fn build_deck(seed:u32,d:District,i:i32,g:&Deck)->Parcel{
    let mut p=Parcel::new(owner(d.k,(i+10) as i64),Point::metres(d.at));
    let mut works=estate(d);works.year=g.year;
    works.purpose=basin::DUTIES[g.style];
    works.state.water=(works.state.water-0.058*i as f32).clamp(0.02,0.97);
    p.work=Some(works);
    let y=g.floor;
    let mut r=Rng::new(&[seed,d.key as u32,(i+8) as u32,231]);
    let mut nodes=vec![];
    let mut span=vec![4.3;g.pts.len()];
    let mut heights=vec![3.75f64;g.pts.len()];
    let mut rails=vec![false;g.pts.len()];
    let mut degree=vec![0;g.pts.len()];
    for e in &g.edges {
        for k in [e.a,e.b]{
            span[k]=f64::max(span[k],(e.width*0.43).min(7.9));
            heights[k]=heights[k].max(e.high.min(6.4));
            degree[k]+=1;
            rails[k]|=e.cut==Cut::Rail;
        }
    }
    span[0]=7.;
    // A temporary bus at the root unites the demands of different arms
    // for commissioning. The shaft parcel owns the actual open well.
    let hub=p.add("Hoist",Rect{centre:V::ZERO,axis:V::Y,half:V::splat(7.)},Shape::Room,[y;2],4.);
    nodes.push(hub);
    for (j,&pt) in g.pts.iter().enumerate().skip(1) {
        let usage=if rails[j]{"Transfer"}else if degree[j]==1{
            match g.style{0|6=>"Tool store",1=>"Receiving",2=>"Stores",3=>"Pumps",4=>"Guard",5=>"Mess",_=>"Engines"}
        }else if degree[j]>2{"Issue"}else{"Junction"};
        let axis=if degree[j]==1 {
            let e=g.edges.iter().find(|e|e.a==j||e.b==j).unwrap();
            (pt-g.pts[if e.a==j{e.b}else{e.a}]).normalize()
        }else{V::Y};
        let id=p.add(usage,Rect{centre:pt,axis,half:V::splat(span[j])},Shape::Room,[y;2],heights[j]);
        nodes.push(id);
    }
    let mut drives=vec![];
    for (j,e) in g.edges.iter().enumerate(){
        let u=(g.pts[e.b]-g.pts[e.a]).normalize();
        let lip=|k:usize,sign:f64|{
            let axis=p.spaces[k].plan.axis;
            g.pts[k]+u*sign*radius(v(u.dot(axis),u.perp_dot(axis)),span[k])
        };
        let a=lip(e.a,1.);
        let b=lip(e.b,-1.);
        let len=a.distance(b);
        let name=match e.cut{Cut::Street=>"Passage",Cut::Vault=>"Assembly hall",Cut::Engine=>"Turbine hall",
            Cut::Canal=>"Water main",Cut::Pillars=>if g.style==3 {"Settling hall"}else{"Quarry hall"},
            Cut::Extraction=>"Drift",Cut::Rail=>"Freight",Cut::Road=>"Haul road"};
        let id=p.add(name,rect(a,u,len,e.width),Shape::Run,[y;2],e.high);
        let run=p.space(id);
        run.lining=match e.cut{
            Cut::Extraction=>if r.chance(0.37){"Timber"}else{"Raw rock"},
            Cut::Street|Cut::Canal if e.born<1916=>"Brick",
            _=>"Concrete"
        };
        if run.lining=="Timber"{timber(run)}
        run.vaulted=!matches!(e.cut,Cut::Engine|Cut::Pillars);
        run.drain=matches!(e.cut,Cut::Canal)|| (e.cut==Cut::Extraction && d.water>0.44);
        if e.cut==Cut::Rail{run.gauge=Some(1.)}
        if matches!(e.cut,Cut::Vault|Cut::Engine|Cut::Road|Cut::Rail){run.traffic.0|=GOODS|POWER|AIR}
        if e.cut==Cut::Engine{run.traffic.0|=WATER|HEAT}
        if e.cut==Cut::Extraction && i< -2 && d.water>0.69 && j%4==1{
            run.fittings.push(Fitting{kind:"Failed drain",plan:run.plan,base:y-0.1,height:0.4});
        }
        for (pt,idx,normal) in [(a,e.a,-u),(b,e.b,u)]{
            p.join(id,nodes[idx],pt,normal,y,Door::Open,(e.width-0.38).min(4.6),if idx==0 {3.14}else{(e.high-0.28).min(3.55)});
        }
        drives.push((id,a,u,len,*e));
    }
    for (j,&(id,a,u,len,e)) in drives.iter().enumerate(){
        let mine=e.cut==Cut::Extraction;
        let bay_count=((len-12.)/27.).floor().max(1.) as usize;
        if len<27.{continue}
        for b in 0..bay_count{
            let side=if (b+j)%2==0 {u.perp()}else{-u.perp()};
            let pos=a+u*((b as f64+0.5)*len/bay_count as f64)+side*e.width*0.5;
            let n=if mine {3}else{r.int(4,8) as usize};
            let list=programme(g.style,&mut r,n);
            // A drilled recess starts on the edge of the actual clear
            // section. Collision is decided before accepting the suite.
            let op=200+j*64+b;
            let compact=mine || (g.style==3 && e.cut==Cut::Pillars) || r.chance(0.26);
            if mine && b%3==2 && fort::extend(&mut p,op,|p|{
                let probe=p.add("Squeeze",rect(pos,side,7.4,1.72),Shape::Run,[y;2],1.49);
                p.space(probe).lining="Raw rock";
                p.join(id,probe,pos,side,y,Door::Open,1.32,1.38);
                let end=pos+side*7.4;
                let face=p.add("Tools",rect(end,side,4.6,3.5),Shape::Room,[y;2],2.55);
                p.space(face).lining="Raw rock";
                p.join(probe,face,end,side,y,Door::Open,1.32,1.38);
            }) {continue}
            let done=!compact && fort::extend(&mut p,op,|p|fort::suite(p,&mut r,id,pos,side,y,list.clone()));
            if !done {
                let usage=if mine {if b%2==0{"Tools"}else{"Refuge"}}else{list[0]};
                fort::extend(&mut p,op,|p|{
                    let room=p.add(usage,rect(pos,side,5.75,5.6),Shape::Room,[y;2],3.3);
                    p.join(id,room,pos,side,y,if mine {Door::Open}else{Door::Steel},1.62,2.18);
                });
            }
        }
    }
    p.commission(seed^d.key as u32^((i+6) as u32));
    for o in &mut p.openings{
        if let Some((_,_,_,_,e))=drives.iter().find(|(id,..)|*id==o.pair[0]){
            o.faces[0].year=e.born;
            o.faces[1].year=if o.pair[1]==hub {d.start}else if o.pair[1].1>=256 {e.born+8}else{g.year};
            o.first=usize::from(o.faces[1].year<e.born);
        }
        for k in &mut o.pair {if *k==hub {*k=station(d.k)}}
    }
    p.spaces.remove(0);
    p
}


pub fn first_entry(seed:u32)->District{
    let c=basin::survey(seed,Cell::ZERO);
    let land=Desert(seed);
    c.nodes.into_iter().filter(|d|d.entrance).min_by(|a,b|{
        let slope=|d:&District|{
            let h=land.floor(d.lip());
            let mut relief=0f64;
            for z in [-24.,-8.,0.,4.] {for x in [-1.8,1.8] {
                relief=relief.max((land.floor(d.lip()+v(x,z))-h).abs());
            }}
            relief+d.at.length()*0.00004
        };
        slope(a).total_cmp(&slope(b))
    }).unwrap()
}
