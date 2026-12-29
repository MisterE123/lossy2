pub(super) fn service_way(p:&mut Parcel,hub:Key,u:V,y:f64,to:Use,r:&mut Rng) {
    p.scope(820);
    let mine=to=="Caves";
    let name=match to {"Caves"=>"Ore bins","Waterworks"=>"Water gallery","Aquarium"=>"Locker room","Lot"=>"Loading bay","School"=>"Shelter","Library"=>"Records","Rig"=>"Cable",_=>"Fan room"};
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
        if mine || to=="Waterworks" || to=="Aquarium" {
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
    let lock=match to {"Caves"=>"Air doors","Waterworks"=>"Overflow","Aquarium"=>"Shower","Lot"=>"Freight lift","School"=>"Gym store","Library"=>"Timed vault","Rig"=>"Cable tunnel",_=>"Vent shaft"};
    let chamber=p.add(lock,rectangle(at,tangent,6.,3.6),Shape::Room,[y;2],3.1);
    p.join(prev,chamber,at,tangent,y,if to=="Aquarium" {Door::Open}else{Door::Sealed},1.6,2.23);
    if to=="Aquarium" {
        // The dry approach ends at the showers. The tiled floor steepens beyond.
        let out=u;
        let mut base=at+tangent*3.+out*1.8;
        let mut floor=y;
        let mut last=chamber;
        for grade in [0.012,0.038,0.077,0.109,0.18,0.24] {
            let next=base+out*5.;
            let run=cut(p,"Tiled descent",last,base,next,2.6,floor,false);
            floor-=grade*5.;
            p.space(run).floor[1]=floor;
            base=next;
            last=run;
        }
        let foot=p.add("Quarantine",rectangle(base,out,6.,3.6),Shape::Room,[floor;2],3.);
        p.join(last,foot,base,out,floor,Door::Open,2.24,2.3);
        p.ways.push(Way{to:"Aquarium",cause,chamber:foot,far:base+out*6.,axis:out,sill:floor});
        return
    }
    p.ways.push(Way{to,cause,chamber,far:at+tangent*6.,axis:tangent,sill:y});
}
