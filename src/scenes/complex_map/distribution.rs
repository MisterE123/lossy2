// A storey is assigned to a transfer, not to a row of rooms. The incoming
// load decides section, headroom, and whether a rail reaches the handover.
fn build(seed:u32,k:Cell,origin:Point,work:Option<Institution>)->Parcel {
    let mut p=Parcel::new(Owner::Site(k),origin);
    p.work=work;
    let Some(a)=work else {
        junction(seed,k,&mut p);
        p.commission(salt(seed,k,70));
        return p
    };
    let u=a.axis;
    let side=u.perp();
    let mut r=random(seed,k,5);
    let land=ground(origin);
    let top=land.height;
    let h=top-a.depth;
    let hub=stair(&mut p,V::ZERO,u,14.,TRACK,top);
    p.space(hub).landings.push(h);
    equip(seed,k,&mut p,hub);
    p.scope(1);
    let entry=p.add("Pithead",rectangle(-u*7.,-u,4.6,3.6),Shape::Run,[top;2],3.15);
    p.join(hub,entry,-u*7.,-u,top,Door::Steel,1.75,2.25);
    let (at,axis)=a.entrance();
    p.terminal(End::Door,entry,at,axis,top,3.);
    let (count,span)=specification(seed,k);
    let rail=matches!(a.purpose,"District"|"Fort"|"Depot");
    let hospital=a.purpose=="Field hospital";
    let early=a.year<1920;
    let relay=a.year>=1950 || a.purpose=="Control";
    let mut loads:Vec<Vec<Use>>=vec![];
    // A watch has to see the entrance without standing in the firing line.
    // Keep stores at ground level for a depot. A hidden post needs only a
    // hatch and a telephone. Both use the same protected return.
    if rail || early || hospital || a.purpose=="Control" {
        p.scope(3);
        let outward=if salt(seed,k,301)%2==0 {side}else{-side};
        let point= -u*9.37+outward*1.8;
        let duty=if hospital {"First aid"}else{ "Guard" };
        let sentry=p.add(duty,rectangle(point,outward,4.4,3.98),Shape::Room,[top;2],2.88);
        p.join(entry,sentry,point+u*0.87,outward,top,Door::Steel,1.16,2.08);
        p.space(sentry).fittings.push(Fitting{kind:"Port",plan:rectangle(point-u*0.79,outward,0.31,0.89),base:top+1.27,height:0.33});
        if rail || hospital {
            let room=if hospital {"Triage"}else{"Receiving"};
            let at= -u*9.42-outward*1.8;
            let store=p.add(room,rectangle(at,-outward,5.6,4.22),Shape::Room,[top;2],3.28);
            p.join(entry,store,at,-outward,top,Door::Steel,2.,2.34);
        }
    }
    // Start with the two supplies without which this garrison cannot stay.
    let mut supplies=vec!["Water","Pumps"];
    if !early {supplies.extend(["Engines","Filter"])}
    if a.state.water>0.2 {supplies.push("Reservoir")}
    loads.push(supplies);
    let staff=if hospital {vec!["First aid","Infirmary","Stores","Wash"]}
        else if relay {vec!["Cable","Exchange","Telephone","Relay"]}
        else if rail {vec!["Receiving","Workshop","Stores","Spares"]}
        else {vec!["Guard","Bunks","Stores"]};
    loads.push(staff);
    if early {loads.push(vec!["Kitchen","Pantry","Chapel"])}
    if relay {loads.push(vec!["Command","Radio","Weather","Records"])}
    if hospital || rail {loads.push(vec!["Kitchen","Mess","Pantry",if land.sand>0.51 {"Orchard"}else{"Wash"}])}
    if rail {loads.push(vec!["Exchange","Command","Radio","Battery"])}
    if count>=8 {loads.push(vec!["Ward","Infirmary","Bunks","Chapel"])}
    if r.chance(0.48) {loads.push(vec![*r.pick(&["Tools","Dispatch","Battery"]),*r.pick(&["Chapel","Rest","Orchard","Telephone"])])}
    // A second route for stretchers or ammunition. The long cut is used
    // twice, with return traffic out through the other cross passage.
    if hospital || early || rail {
        let branch=if r.chance(0.5){side}else{-side};
        p.scope(2);
        let n=if rail {3}else{r.int(2,4) as usize};
        let approach=cut(&mut p,"Bypass",hub,branch*7.,branch*11.,if hospital {3.}else{2.2},h,false);
        let start=p.spaces.len();
        vaults(&mut p,approach,branch*11.,branch,h,n,r.range(7.,13.) as f64,rail);
        for s in &mut p.spaces[start..] {
            if hospital && s.usage=="Barracks" {s.usage="Ward";s.traffic=Traffic::for_use("Ward")}
            if early {s.lining="Brick"}
        }
    }
    // Size the shift from the haulage duty. Drivers finish their shift at
    // a different stop from the clean wards and the signalling desks.
    let crew=if rail {r.int(18,74)}else if early {r.int(5,24)}else{r.int(9,36)};
    let stop=TRACK+(top-TRACK)*if early {0.5}else{0.3};
    p.space(hub).landings.push(stop);
    p.scope(6);
    let back=if r.chance(0.5){side}else{-side};
    let mut shift=vec!["Lamp room","Wash",if crew>16 {"Barracks"}else{"Rest"},"Mess"];
    if crew>24 {shift.push("Kitchen")}
    if crew>36 {shift.push("Bunks")}
    if r.chance(0.6){shift.push(*r.pick(&["Aid","Stores","Pantry","Chapel","Tools"]))}
    drive(&mut p,&mut r,hub,back*7.,back,stop,Wing{rooms:shift,spur:None});
    if r.chance(0.63) {
        p.scope(7);
        let mut shops=vec![*r.pick(&["Fuel","Battery","Spares","Cable"]),*r.pick(&["Workshop","Repair","Tools"])];
        if crew>15 {shops.push(*r.pick(&["Stores","Radio","First aid","Ready rack"]))}
        drive(&mut p,&mut r,hub,-back*7.,-back,stop,Wing{rooms:shops,spur:None});
    }
    p.space(hub).landings.sort_by(f64::total_cmp);
    let mut from=hub;
    let mut x=7.;
    let mut y=h;
    let mut direction=if r.chance(0.5){1.}else{-1.};
    let width=if rail {3.65}else if hospital {3.1}else if early {2.1}else{2.65};
    let mut i=0;
    let mut station=0;
    let mut prior:Option<(Key,f64,f64,f64)>=None;
    while i<loads.len(){
        let paired=i+1<loads.len() && (station==0 || station==2 || r.chance(0.58));
        let n=if paired {2}else{1};
        let goods=loads[i..i+n].iter().flatten().any(|&name|Traffic::for_use(name).has(GOODS));
        let freight=rail && station==0;
        let half=if freight {v(10.,5.)}else if hospital || goods {v(3.6,3.3)}else{v(2.6,3.)};
        let run=if station==0 {if hospital || early || rail {9.}else{6.9}}
            else if station==1 && rail {5.}
            else {r.range(11.,14.) as f64};
        p.scope(10+station);
        let begin=x;
        x+=run;
        let line=cut(&mut p,if rail {"Gallery"}else{"Passage"},from,u*begin,u*x,width,y,rail);
        let grade=if rail {0.012}else if hospital {0.021}else {0.048};
        y+=run*grade;
        p.space(line).floor[1]=y;
        p.space(line).drain=true;
        let node=if freight {"Siding"}else if hospital {"Triage"}else if goods {"Issue"}else{"Junction"};
        let at=u*(x+half.x);
        let room=p.add(node,Rect{centre:at,axis:u,half},Shape::Room,[y;2],if freight {5.4}else{3.65});
        p.space(room).vaulted=true;
        if rail {p.space(room).gauge=Some(0.6)}
        p.join(line,room,u*x,u,y,Door::Open,width-0.25,2.65);
        for j in 0..n {
            let dir=side*direction;
            let root=at+dir*half.y;
            let rooms=loads[i+j].clone();
            let mut made=extend(&mut p,100+i+j,|p|drive(p,&mut r,room,root,dir,y,Wing{rooms,spur:None}));
            // If a previous work owns a corner of the proposed wing,
            // retry past its breast wall before surrendering the programme.
            if !made {
                let mut turn=random(seed,k,410+(i+j) as u32);
                made=extend(&mut p,100+i+j,|p|{
                    let next=root+dir*7.8;
                    let leg=cut(p,"Approach",room,root,next,2.2,y,false);
                    drive(p,&mut turn,leg,next,dir,y,Wing{rooms:loads[i+j].clone(),spur:None});
                });
            }
            if !made {
                // In a narrow return the last bay is reached end-on.
                let name=loads[i+j][0];
                extend(&mut p,100+i+j,|p|{
                    let id=p.add(name,rectangle(root,dir,5.6,4.),Shape::Room,[y;2],3.);
                    p.join(room,id,root,dir,y,Door::Steel,1.5,2.16);
                });
            }
            direction= -direction;
        }
        // A parallel stretcher return around the spine. Keep the two
        // circulation routes independent when an isolation door is shut.
        if let Some((last,prev_x,prev_w,prev_y))=prior {
            let offset= -side*(width/2.+0.78);
            if !rail && (hospital || r.chance(0.38)) {
                extend(&mut p,700+station,|p|{
                    let begin=u*(prev_x+prev_w)+offset;
                    let finish=u*x+offset;
                    let id=cut(p,"Chord",last,begin,finish,1.45,prev_y,false);
                    p.space(id).floor[1]=y;
                    p.join(id,room,finish,u,y,Door::Open,1.25,2.12);
                });
            }
        }
        prior=Some((room,x+half.x,half.x,y));
        if paired || r.chance(0.3){direction= -direction}
        x+=half.x*2.;
        from=room;i+=n;station+=1;
    }
    if count>=8 {
        // Remote observation groups share a single narrow gauge. Each
        // cut is short enough to query without expanding the entire line.
        let limit=count as f64*span;
        let mut j=0;
        while x+38.<limit {
            p.scope(300+j);
            let len=r.range(24.,34.) as f64;
            let tip=x+len;
            let next=cut(&mut p,"Gallery",from,u*x,u*tip,width,y,true);
            p.space(next).drain=true;
            y+=len*0.001;
            p.space(next).floor[1]=y;
            let post=j%4==2;
            let bay=p.add(if post {"Junction"}else{"Halt"},rectangle(u*tip,u,5.,5.4),Shape::Room,[y;2],3.8);
            p.space(bay).gauge=Some(0.6);
            p.join(next,bay,u*tip,u,y,Door::Open,3.,2.6);
            if post {
                let d=side*direction;
                let root=u*(tip+2.5)+d*2.7;
                let rooms=vec!["Telephone","Rest","Post",*r.pick(&["Aid","Racks","Bunks","Guard"])];
                extend(&mut p,500+j,|p|drive(p,&mut r,bay,root,d,y,Wing{rooms,spur:Some(9.)}));
                direction= -direction;
            }
            x=tip+5.;from=bay;j+=1;
        }
    }
    p.scope(800);
    if rail {
        let transfer=cut(&mut p,"Gallery",from,u*x,u*(x+6.),width,y,true);
        x+=6.;
        from=transfer;
        let len=if count>=8 {24.}else{13.};
        let hall=p.add("Transhipment",rectangle(u*x,u,len,10.),Shape::Room,[y;2],6.);
        p.space(hall).gauge=Some(0.6);
        p.space(hall).vaulted=true;
        p.join(from,hall,u*x,u,y,Door::Open,3.,2.6);
        for k in [-1.,1.] {
            let normal=side*k;
            let at=u*(x+len*0.66)+normal*5.;
            let name=if k<0. {"Stores"}else{"Workshop"};
            let id=p.add(name,rectangle(at,normal,8.,7.),Shape::Room,[y;2],4.6);
            p.join(hall,id,at,normal,y,Door::Steel,2.2,2.4);
        }
        x+=len;
        from=hall;
    }
    let end=if relay {"Printer"}else if rail {"Dispatch"}else if hospital {"Rest"}else{"Post"};
    let last=p.add(end,rectangle(u*x,u,5.2,4.8),Shape::Room,[y;2],3.);
    p.join(from,last,u*x,u,y,Door::Steel,1.5,2.15);

    // At the far end the duty determines the last climb. A small
    // observation work is dug from its own end and met from below.
    if early || relay {
        p.scope(810);
        let point=u*(x+5.2);
        let top_floor=top-0.11;
        let lookout=stair(&mut p,point+u*4.,u,8.,y,top_floor);
        p.join(last,lookout,point,u,y,Door::Steel,1.33,2.09);
        let post=p.add(if relay {"Weather"}else{"Observation"},rectangle(point+u*8.,u,4.2,5.4),Shape::Room,[top_floor;2],2.92);
        p.join(lookout,post,point+u*8.,u,top_floor,Door::Open,1.45,2.12);
        p.terminal(End::Lookout,post,point+u*12.2,u,top_floor,3.4);
    }

    // The concealed service connection leaves on the other side of the
    // well below the public floor. A returning miner sees the shaft first.
    let low=TRACK+(top-TRACK)*0.2;
    let to=if rail && land.rock>0.54 {"Caves"}
        else if hospital {"School"}else if relay {if r.chance(0.5){"Library"}else{"Rig"}}
        else if land.sand>0.55 {if land.sand>0.71 {"Waterworks"}else{"Pools"}}else if early {"Forest"}else{"Lot"};
    if r.chance(if to=="Caves"{0.78}else{0.35}) {
        p.space(hub).landings.insert(0,low);
        service_way(&mut p,hub,-u,low,to,&mut r);
    }
    for s in &mut p.spaces {
        if s.floor[0]<h-0.01 || s.floor[0]>=top {continue}
        if early {s.lining=if a.purpose=="Dugout" && s.shape==Shape::Run && s.plan.half.x<3.2 {"Timber"}else{"Brick"}}
        if a.year<1940 {s.vaulted=true}
    }
    for (name,kind) in [("Filter",End::Intake),("Engines",End::Exhaust),("Radio",End::Mast)] {
        if let Some(s)=p.spaces.iter().find(|s|s.usage==name || (early && name=="Filter" && s.usage=="Kitchen")) {
            p.terminal(kind,s.key,s.plan.centre+s.plan.axis*(s.plan.half.x-0.65),s.plan.axis,s.floor[0]+s.height-0.3,1.65);
        }
    }
    let riser= -side*5.87+u*8.16;
    p.terminal(End::Outfall,hub,riser,u,h+2.77,3.6);
    let volume=p.spaces.iter().map(|s|s.plan.half.x*s.plan.half.y*4.*(s.height+(s.floor[1]-s.floor[0]).abs())).sum::<f64>();
    p.terminal(End::Spoil,hub,-u*30.+side*39.,u,top-0.4,(volume*0.75).cbrt().min(20.));
    p.commission(salt(seed,k,70));
    p
}

fn service_way(p:&mut Parcel,hub:Key,u:V,y:f64,to:Use,r:&mut Rng) {
    p.scope(820);
    let mine=to=="Caves";
    let name=match to {"Caves"=>"Ore bins","Waterworks"=>"Water gallery","Pools"=>"Boot bay","Lot"=>"Loading bay","School"=>"Shelter","Library"=>"Records","Rig"=>"Cable",_=>"Fan room"};
    let start=u*7.;
    let cause=p.add(name,rectangle(start,u,8.,6.),Shape::Room,[y;2],3.5);
    p.join(hub,cause,start,u,y,Door::Steel,1.65,2.2);
    let dir=u.perp()*if r.chance(0.5){1.}else{-1.};
    let mut at=u*11.+dir*3.;
    let mut prev=cause;
    // Two changes of bearing hide the lock even with the first door open.
    let mut tangent=dir;
    let mut y=y;
    for (i,(length,lining)) in [(16.,"Concrete"),(22.,"Brick"),(17.,"Timber")].into_iter().enumerate(){
        let axis=if i==1 {u}else{dir};
        let len=if mine {length}else{length*0.52};
        let tip=at+axis*len;
        let run=cut(p,if mine {"Mine"}else{"Service"},prev,at,tip,3.,y,mine);
        p.space(run).lining=if mine {if i==1 {"Raw rock"}else{lining}}else{"Concrete"};
        if to=="Waterworks" {p.space(run).lining="Brick";p.space(run).vaulted=true}
        if mine || to=="Waterworks" || to=="Pools" {
            p.space(run).drain=true;
            y+=len*if mine {0.013}else{0.008};
            p.space(run).floor[1]=y;
        }
        if mine {
            let s=p.space(run);
            let mut along=0.74;
            // Near the portal and the approach to the broken cap the
            // survey calls for close timbering. The sound middle is bolted.
            while along<len-0.3 {
                let t=along/len;
                if i==2 || i==1 && t>0.72 {
                    let plan=Rect{centre:at+axis*along,axis,half:v(0.09,1.66)};
                    s.fittings.push(Fitting{kind:"Timber frame",plan,base:s.floor[0]+t*(y-s.floor[0]),height:3.36});
                }
                along+=if i==1 || t<0.27 {0.94}else{1.61};
            }
        }
        let bend=p.add(if mine {"Pit stop"}else{"Landing"},rectangle(tip,axis,4.,4.),Shape::Room,[y;2],3.);
        p.join(run,bend,tip,axis,y,Door::Open,2.5,2.5);
        tangent=if i==0 {u}else{dir};
        at=tip+axis*2.+tangent*2.;
        prev=bend;
    }
    let lock=match to {"Caves"=>"Air doors","Waterworks"=>"Overflow","Pools"=>"Footbath","Lot"=>"Freight lift","School"=>"Gym store","Library"=>"Timed vault","Rig"=>"Cable tunnel",_=>"Vent shaft"};
    let chamber=p.add(lock,rectangle(at,tangent,6.,3.6),Shape::Room,[y;2],3.1);
    p.join(prev,chamber,at,tangent,y,if to=="Pools" {Door::Open}else{Door::Sealed},1.6,2.23);
    if to=="Pools" {
        // The vehicle wash and the descending tiled hall share their
        // approach. There is no link from here to the old waterworks.
        let out=tangent.perp();
        let mut base=at+tangent*3.+out*1.8;
        let mut floor=y;
        let mut last=chamber;
        for grade in [0.02,0.063,0.108] {
            let next=base+out*5.;
            let run=cut(p,"Tiled descent",last,base,next,2.6,floor,false);
            floor-=grade*5.;
            p.space(run).floor[1]=floor;
            base=next;
            last=run;
        }
        let foot=p.add("Cascade",rectangle(base,out,6.,3.6),Shape::Room,[floor;2],3.);
        p.join(last,foot,base,out,floor,Door::Open,2.24,2.3);
        p.ways.push(Way{to:"Slide",cause,chamber:foot,far:base+out*6.,axis:out,sill:floor});
    }
    p.ways.push(Way{to,cause,chamber,far:at+tangent*6.,axis:tangent,sill:y});
}
