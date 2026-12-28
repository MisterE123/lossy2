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
// A wing is one run of masonry. Lists are access requirements in order
// from the railway. Separate the sick from machinery, and powder from fuel.
type Use = &'static str;
struct Wing { rooms: Vec<Use>, side: f64, block: bool }

fn programme(n: usize, r: &mut Rng) -> Vec<Vec<Wing>> {
    let large = n>=8;
    let plant = *r.pick(&[-1., 1.]);
    let blocks = if large { r.int(2, (n/3) as i32) as usize } else { 1 };
    let mut out = vec![];
    for i in 0..n {
        let mut bay = vec![];
        let mut need = |side, rooms, block|bay.push(Wing { rooms, side, block });
        let side = *r.pick(&[-1., 1.]);
        if large&&i==0 {
            need(plant, vec!["Filter", "Engines", "Cooling", "Fuel"], false);
            need(-plant, vec!["Receiving", "Stores", "Workshop"], false);
        } else if large&&i==1 {
            need(-plant, vec!["Kitchen", "Water", "Pantry", "Mess"], false);
            need(plant, vec!["Guard", "Exchange", "Command"], false);
        } else if large&&i==2 {
            need(-plant, vec!["Infirmary", "Ward", "Wash"], false);
            need(plant, vec!["Barracks", "Barracks", "Latrine"], false);
        } else if i>=n-blocks {
            let sign = if i%2==0 { plant } else { -plant };
            let mut top = vec!["Filter", "Rest", "Post"];
            if r.chance(0.65) { top.insert(r.int(0, 3) as usize, *r.pick(&["Telephone", "Ready rack", "Periscope", "Relay", "Aid", "Lookout"])) }
            need(sign, top, true);
            if large&&r.chance(0.72) { need(-sign, vec!["Halt", "Magazine"], false) }
        } else {
            let mut rooms = if !large&&i==0 { vec!["Guard", *r.pick(&["Water", "Barracks", "Radio", "Stores", "Workshop"])] }
            else if large&&i==3 { vec!["Halt", "Magazine", "Shells"] }
            else { vec![*r.pick(&["Magazine", "Signals", "Stores", "Barracks", "Workshop", "Halt", "Radio"])] };
            for _ in 0..if large { r.int(1, 4) } else { r.int(0, 1) } { rooms.push(*r.pick(&["Racks", "Stores", "Rest", "Wash", "Battery", "Tools", "Cable"])) }
            need(side, rooms, false);
            if large&&i==3 { need(-side, vec!["Siding"], false) } else if r.chance(if large { 0.84 } else { 0.34 }) {
                let mut extra = vec![];
                for _ in 0..if large { r.int(1, 4) } else { r.int(0, 1) } { extra.push(*r.pick(&["Reservoir", "Stores", "Signals", "Tools", "Battery", "Bunks"])) }
                need(-side, extra, false)
            }
        }
        out.push(bay)
    }
    out
}

fn build(seed: u32, k: Cell, origin: Point, work: Option<Institution>) -> Parcel {
    let mut p = Parcel::new(Owner::Site(k), origin);
    p.work = work;
    let Some(a) = work else {
        p.add("Junction", Rect { centre: V::ZERO, half: V::splat(7.), axis: V::X }, Shape::Room, [TRACK; 2], 4.);
        return p
    };
    let u = a.axis; let h = -a.depth;
    let hub = stair(&mut p, V::ZERO, u, 14., TRACK, h);
    let (n, span) = specification(seed, k);
    let mut r = random(seed, k, 5);
    let bays = programme(n, &mut r);
    // Blind outer thresholds until a surface crossing exists.
    for (s, name, w) in [(-1., "Men", 2.2), (1., "Goods", 3.5)] {
        let mut at = -7.*u+u.perp()*(s*r.range(2.3, 4.) as f64);
        let mut last = hub;
        let checkpoint = *r.pick(&["Lock", "Approach"]);
        let checks = if name=="Men" { ["Sentry", "Cloaks", "First aid", "Orderly"] } else { ["Scales", "Tools", "Dispatch", "Stores"] };
        for (usage, dir, len, door) in [("Lock", -u, 3.8, Door::Gas), (name, -u, r.range(4., 7.) as f64, Door::Steel), ("Approach", s*u.perp(), r.range(3., 9.) as f64, Door::Open)] {
            // Turn out of the side wall, leaving the far end as a blast pocket.
            if usage=="Approach" { at+=u*(w/2.)+dir*(w/2.) }
            let id = p.add(usage, rectangle(at, dir, len, w), Shape::Run, [h; 2], 2.6);
            p.join(last, id, at, dir, h, door, w-0.4, 2.25);
            if usage==checkpoint {
                let outward = if usage=="Approach" { -u } else { s*u.perp() };
                // The outer check can be reached from the bend or from its return.
                let count = if len>6.5&&r.chance(0.5) { 2 } else { 1 };
                let mut previous = None;
                for j in 0..count {
                    let along = len/count as f64;
                    let wall = at+dir*along*(j as f64+0.5)+outward*w/2.;
                    let room = p.add(r.pick(&checks), rectangle(wall, outward, r.range(2.8, 5.4) as f64, along), Shape::Room, [h; 2], 2.5);
                    let mut access = if checkpoint=="Lock" { Door::Gas } else { Door::Ordinary };
                    if let Some(other) = previous {
                        p.join(other, room, wall-dir*along/2.+outward*1.3, dir, h, Door::Later, 1., 2.);
                        if r.chance(0.5) { access = Door::Bricked }
                    }
                    p.join(id, room, wall, outward, h, access, 1.2, 2.1);
                    previous = Some(room)
                }
            }
            last = id; at+=dir*len
        } }
    let mut last = hub; let mut start = u*7.; let mut y = h;
    let width = r.range(2.6, 3.45) as f64;
    for (i, bay) in bays.into_iter().enumerate() {
        let slack = (span-22.).max(0.)*0.46;
        let end_x = 7.+span*(i+1) as f64+if i+1==n { 0. } else { r.range(-1., 1.) as f64*slack };
        let z = start.dot(u.perp());
        let bend = if i==0 { 0. } else { (z+r.range(-0.14, 0.14) as f64*(end_x-start.dot(u))).clamp(-13., 13.) };
        let end = u*end_x+u.perp()*bend;
        let dir = (end-start).normalize();
        let length = start.distance(end);
        let next = h+(end_x-7.)*0.001;
        let id = p.add("Gallery", rectangle(start, dir, length, width), Shape::Run, [y, next], 3.3);
        let track = &mut p.spaces[id.1];
        track.gauge = Some(0.6);
        track.drain = true;
        p.join(last, id, start, dir, y, Door::Open, width-0.1, 2.5);
        for wing in bay {
            if wing.rooms==["Siding"] {
                let s = dir.perp()*wing.side;
                let toe = start+dir*2.; let heel = toe+dir*10.+s*3.8;
                let spur = (heel-toe).normalize();
                let level = |x: f64|y+(next-y)*x/length;
                let turn = p.add("Points", rectangle(toe, spur, toe.distance(heel), 2.), Shape::Run, [level(2.), level(12.)], 2.8);
                let siding = p.add("Siding", rectangle(heel, dir, length-15., 2.5), Shape::Run, [level(12.), level(length-3.)], 2.8);
                for q in [turn, siding] { p.spaces[q.1].gauge = Some(0.6) }
                p.join(id, turn, toe, spur, level(2.), Door::Open, 1.8, 2.4);
                p.join(turn, siding, heel, dir, level(12.), Door::Open, 1.8, 2.4);
                continue
            }
            let t = 0.5+(0.5-10.8/length)*r.range(-1., 1.) as f64;
            let floor = y+(next-y)*t;
            let root = start.lerp(end, t);
            let side = wing.side;
            let room = (length*t).min(length*(1.-t))-9.5;
            let angle = (room/if wing.block { 95. } else { 45. }).min(0.22);
            let cross = (side*u.perp()).rotate(V::from_angle(angle*r.range(-1., 1.) as f64));
            let station = root+cross*((width/2.-0.18)/dir.perp_dot(cross).abs());
            drive(&mut p, &mut r, id, station, cross, floor, wing, n>=8);
        }
        last = id; start = end; y = next;
    }
    let end = p.add("Escape", rectangle(start, u, r.range(3., 8.) as f64, 1.3), Shape::Run, [y; 2], 1.9);
    p.join(last, end, start, u, y, Door::Steel, 0.95, 1.8);
    p
}

fn drive(p: &mut Parcel, r: &mut Rng, parent: Key, root: V, u: V, y: f64, w: Wing, large: bool) {
    let mut floor = y; let mut at = root; let mut prev = parent;
    let width = if w.rooms.is_empty() { 1.35 } else { 2.2 };
    // In the most oblique drive (0.36 rad), the corner of an 8.6 m deep suite projects 3.04 m back towards the rail.
    let mut lead = if w.block { if large { r.range(25., 55.) } else { r.range(5., 12.) } } else { r.range(4., 6.) } as f64;
    if w.block {
        let approach = p.add("Branch", rectangle(at, u, lead, width), Shape::Run, [y; 2], 2.6);
        p.join(prev, approach, at, u, y, Door::Open, 1.9, 2.3);
        at+=u*lead; floor = -5.;
        let shaft = stair(p, at+u*4., u, 8., y, floor);
        p.join(approach, shaft, at, u, y, Door::Gas, 1.5, 2.1);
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
    let role = if rooms.is_empty() { "Heading" } else if w.block { "Block" } else { "Passage" };
    let hall = p.add(role, rectangle(at, u, len, width), Shape::Run, [floor; 2], 2.6);
    p.join(prev, hall, at, u, floor, Door::Open, width-0.2, 2.25);
    for (id, pos, side, door) in rooms { p.join(hall, id, pos, side, floor, door, 1.5, 2.15) }
}
// Station zero is always the interchange. The first and last cuts extend
// inside its landing. Freight lines terminate at the platform, no implied
// through running. Hand cuts wander only in the interior of the edge.
fn connect(seed: u32, k: Cell, j: Cell, p: Point, d: V) -> Parcel {
    let mut way = Parcel::new(Owner::Way(k, j), p);
    let mut r = random(salt(seed, j, 9), k, 10);
    let len = d.length(); let u = d/len;
    let rail = len>210. || (len>145.&&r.chance(0.35));
    let n = if rail { 1 } else { (len/15.).floor() as usize };
    let mut a = u*6.;
    let mut y = TRACK;
    let mut last = (Owner::Site(k), 0);
    for i in 1..=n {
        let x = 6.+(len-12.)*i as f64/n as f64;
        let offset = if i==n||i==1||i+1==n { 0. } else { r.range(-2.8, 2.8) as f64 };
        let b = u*x+u.perp()*offset;
        let next = if i==n { TRACK } else { TRACK+r.range(-0.45, 0.45) as f64 };
        let (name, w, h) = if rail { ("Freight", 4.2, 4.) } else if r.chance(0.13) { ("Squeeze", 0.85, 1.45) } else { ("Drift", r.range(1.2, 2.) as f64, 2.2) };
        let dir = (b-a).normalize();
        let id = way.add(name, rectangle(a, dir, a.distance(b), w), Shape::Run, [y, next], h);
        if rail { way.spaces[id.1].gauge = Some(1.) }
        let (pw, ph) = if i==1 { (w, h) } else { let s = &way.spaces[i-2];
            (s.plan.half.y*2., s.height) };
        way.join(last, id, a, dir, y, Door::Open, w.min(pw)-0.1, h.min(ph)-0.1);
        last = id; a = b; y = next
    }
    let s = &way.spaces[last.1];
    way.join(last, (Owner::Site(j), 0), a, u, y, Door::Open, s.plan.half.y*2.-0.1, s.height-0.1);
    way
}
