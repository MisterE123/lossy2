//! Secondary workings. Each candidate owns its doors and must fit the reserved rock.
use super::*;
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
pub(super) fn extend(p:&mut Parcel, op:usize, make:impl FnOnce(&mut Parcel))->bool {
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


pub(super) fn suite(p:&mut Parcel,r:&mut Rng,from:Key,at:V,axis:V,y:f64,rooms:Vec<Use>){
    drive(p,r,from,at,axis,y,Wing{rooms,spur:None});
}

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

include!("distribution.rs");
