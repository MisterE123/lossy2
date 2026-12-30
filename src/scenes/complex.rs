//! Rock is removed first. Cast linings (4) are opened to their finished
//! profiles (5), then supports (6) are cut at mouths (7). Ironwork and
//! leaves come last (8). Never let the hash order decide a cut.
use super::*;
use super::complex_map::{query, Point, Window, Parcel, Space, Opening, Door, Shape, Owner};
use glam::DVec2 as V;
use crate::sdf::gn;
#[path = "strata.rs"] mod strata;
use std::f32::consts::{PI, FRAC_PI_2};
#[path = "complex_build/acoustics.rs"] mod acoustics;
#[path = "complex_build/shell.rs"] mod shell;
#[path = "complex_build/adit.rs"] mod adit;
#[path = "complex_build/shaft.rs"] mod shaft;
#[path = "complex_build/fabric.rs"] mod fabric;
#[path = "complex_build/services.rs"] mod services;
#[path = "complex_build/works.rs"] mod works;
#[path = "complex_build/rooms.rs"] mod rooms;
#[path = "complex_build/joinery.rs"] mod joinery;
#[path = "complex_build/plant.rs"] mod plant;
#[path = "complex_build/basin.rs"] mod basin;
#[cfg(test)] #[path = "complex_build/tests.rs"] mod tests;
#[path = "complex_build/surface.rs"] mod surface;
#[path = "complex_build/junction.rs"] mod junction;
#[path = "complex_build/rail.rs"] mod rail;
#[path = "complex_build/halls.rs"] mod halls;
#[path = "complex_build/occupation.rs"] mod occupation;
#[path = "complex_build/ways.rs"] mod ways;
pub struct Complex;
const CONC: u32 = 4;
const IRON: u32 = 6;
const WOOD: u32 = 7;
const SHEET: u32 = 31;
const CAST: u32 = 32;
const STOVE: u32 = 33;
const ZINC: u32 = 34;
const GRIP: u32 = 35;
const GUTTER: u32 = 36;
const LIME: u32 = 37;
const TRACE: u32 = 38;
const DUST: u32 = 39;
const BARREL: u32 = 40;
const SWEEP: u32 = 41;
const FRACTURE: u32 = 42;

fn world(p: V, y: f64) -> Vec3 {
    vec3(p.x as f32, y as f32, p.y as f32)
}

fn origin(p: &Parcel) -> V {
    p.origin.delta(Point::metres(V::ZERO))
}

fn yaw(d: V) -> f32 {d.x.atan2(d.y) as f32}

fn address(seed: u32, owner: Owner, i: usize) -> u32 {
    let (a, b) = match owner {Owner::Site(a) => (a, a), Owner::Way(a, b) => (a, b)};
    hash(&[seed, a.x as u32, (a.x>>32) as u32, a.y as u32, (a.y>>32) as u32, b.x as u32, (b.x>>32) as u32,b.y as u32,(b.y>>32) as u32, i as u32])
}
// Local +z follows the drive. The origin is on the finished floor.
#[derive(Clone, Copy)]
struct Frame {p: Vec3, q: Quat}

impl Frame {
    fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p+self.q*vec3(x, y, z)
    }

    fn on(self, x: f32, y: f32, z: f32, angle: f32) -> Self {
        Self {p: self.at(x, y, z), q: self.q*Quat::from_rotation_y(angle)}
    }

    fn block(self, c: [f32;3], h: [f32;3]) -> Prim {
        Prim::cuboid(self.at(c[0], c[1], c[2]), self.q, h.into(), 0.004)
    }
}

struct Build<'a> {items: Option<&'a mut Vec<&'static str>>, out: &'a mut Plan, key: u32, r: Rng}

impl Build<'_> {
    fn add(&mut self, p: Prim, m: u32) {
        self.out.add(p.mat(m).seed(self.key).layer(8));
    }

    fn bar(&mut self, f: Frame, a: [f32;3], b: [f32;3], r: f32, m: u32) {
        let start=f.p+f.q*Vec3::from(a);
        let end=f.p+f.q*Vec3::from(b);
        let length=start.distance(end);
        if length<0.0002 {return}
        // The face of a wheel, boss or gauge is turned flat. Round caps
        // on these short parts would hide the spokes and the dial.
        if length<2.2*r {
            self.add(Prim::pipe(start,end,r,0.,(length*0.12).min(0.003)),m)
        }else{
            self.add(Prim::rod(start,end,r,r),m)
        }
    }

    fn bx(&mut self, f: Frame, c: [f32;3], h: [f32;3], m: u32) {
        self.add(f.block(c, h), m)
    }
}

fn frame(p: &Parcel, s: &Space) -> Frame {
    let dy = if s.shape==Shape::Run {s.floor[1]-s.floor[0]} else {0.};
    Frame {p: world(origin(p)+s.plan.centre, s.floor[0]+dy*0.5), q: Quat::from_rotation_y(yaw(s.plan.axis))*Quat::from_rotation_x(-dy.atan2(2.*s.plan.half.x) as f32)
    }
}

fn parcels(seed: u32, a: &Aabb) -> Vec<Parcel> {
    let c = (a.lo+a.hi)*0.5;
    let d = a.hi-c;
    query(seed, Window {centre: Point::metres(V::new(c.x as f64, c.z as f64)), half: V::new(d.x as f64, d.z as f64), low: a.lo.y as f64, high: a.hi.y as f64})
}

// A finder entry is a kind of place. Examples come from the same survey
// as the walls, including the direction from which the place is entered.
const GOALS:&[(&str,&str,&str)]=&[
    ("Ways","Mine to the caves","Caves"),
    ("Ways","Tiled descent to the Aquarium","Aquarium"),
    ("Ways","Freight lift to the Lot","Lot"),("Ways","School shelter","School"),
    ("Ways","Library vault","Library"),("Ways","Forest vent","Forest"),("Ways","Rig cable","Rig"),
    ("Works","Surface entrance","Entrance"),("Works","Ore bins","Ore bins"),
    ("Works","Assembly line","Assembly hall"),("Works","Pump station","Pump recess"),
    ("Works","Rail turntable","Transfer"),("Works","Filter beds","Filter"),
    ("Works","Emergency engines","Engines"),("Works","Magazine","Magazine"),
    ("Shift","Lamp room","Lamp room"),("Shift","Kitchen","Kitchen"),
    ("Shift","Ward","Ward"),("Shift","Telephone exchange","Exchange"),
    ("Shift","Orchard","Orchard"),("Shift","Chapel","Chapel"),
];

impl Scene for Complex {
    fn id(&self) -> &'static str {"complex"}

    fn surface(&self,seed:u32)->Option<super::desert::Desert>{Some(super::desert::Desert(seed))}
    fn surface_plan(&self,seed:u32,at:V)->crate::far::Plan{surface::landscape(seed,at)}
    fn field_span(&self,seed:u32,eye:Vec3)->Vec3{
        let mut span=self.span();
        // Expand the long axis only where there is a line of sight.
        for d in super::complex_map::districts(seed,Window{centre:Point::metres(V::new(eye.x as f64,eye.z as f64)),half:V::ZERO,low:-310.,high:0.}){
            use super::complex_map::basin::*;
            let q=V::new(eye.x as f64,eye.z as f64)-d.at;
            let i=((eye.y as f64-MAIN)/STEP).floor() as i32;
            if !(-6..=4).contains(&i)||i==0||!d.active(i){continue}
            let g=deck(d,i);
            for e in g.edges {
                let a=g.pts[e.a];let b=g.pts[e.b];let u=(b-a).normalize();
                if a.distance(b)>135. && (q-a).perp_dot(u).abs()<e.width*0.5+6. &&
                    (q-a).dot(u)>-10. && (q-b).dot(u)<10.{
                    let far=world(u.abs()*238.,0.);
                    span=span.max(far+vec3(20.,0.,20.));
                }
            }
        }
        span
    }
    fn title(&self) -> &'static str {"The Complex"}

    fn opaque_depth(&self, m:u32) -> Option<f32> {
        match m {
            1|2 => Some(0.055),
            CONC|5|IRON|WOOD|10|17|24|25|28|29|SHEET => Some(0.025),
            _ => None,
        }
    }

    fn shader(&self) -> &'static str {"complex.wgsl"}

    fn env(&self) -> Env {
        Env {ambient:0.001, fog_density:0.004, torch_power:17., ..Env::default()}
    }

    fn ground(&self, m: u32, _: Vec3) -> Ground {
        match m {3|23|FRACTURE => Ground::Rock, 27|46 => Ground::Gravel,
            10 => Ground::Tile, 13 => Ground::Cloth, 29 => Ground::Plaster,
            GUTTER|DUST => Ground::Silt, 8 => Ground::Rubber,
            5|6|SHEET|CAST|STOVE|ZINC|GRIP|BARREL => Ground::Plate, 7 => Ground::Wood, 17|24|25|28 => Ground::Brick, _ => Ground::Concrete}
    }

    fn goals(&self)->Vec<(String,String)>{
        GOALS.iter().map(|&(group,title,_)|(group.to_owned(),title.to_owned())).collect()
    }

    fn seeker(&self,seed:u32,k:usize)->Option<super::Seek>{
        let &(group,title,target)=GOALS.get(k)?;
        let mut next=0i32;
        let mut queue=vec![];
        Some(Box::new(move |go|{
            while go() {
                if let Some(a)=queue.pop(){return Some(a)}
                // Square spiral. Assign by the point of arrival, never by
                // whichever search window first intersected a long parcel.
                let n=next;
                next+=1;
                let ring=(((n+1) as f64).sqrt()*0.5-0.5).ceil() as i32;
                let edge=2*ring;
                let dist=(edge+1).pow(2)-1-n;
                let (x,z)=if ring==0 {(0,0)}else{match dist/edge{
                    0=>(ring-dist,ring),1=>(-ring,ring-(dist-edge)),
                    2=>(-ring+dist-2*edge,-ring),_=>(ring,-ring+dist-3*edge)
                }};
                let mid=V::new(x as f64,z as f64)*1056.;
                let area=Window{centre:Point::metres(mid),half:V::splat(540.),low:-310.,high:640.};
                for p in query(seed,area) {
                    if !go(){return None}
                    for s in &p.spaces {
                        let found=if group=="Ways" {p.ways.iter().any(|a|a.chamber==s.key && a.to==target)}
                            else if target=="Entrance"{s.usage=="Pithead"}else{s.usage==target};
                        if !found {continue}
                        let at=origin(&p)+s.plan.centre;
                        if (at-mid).abs().max_element()>=528. {continue}
                        let (eye,yaw)=if target=="Entrance" {
                            use crate::far::Surface;
                            let apron=at+s.plan.axis*23.2;
                            (world(apron,super::desert::Desert(seed).floor(apron)+1.62),yaw(s.plan.axis))
                        } else if let Some(a)=p.arrivals(s).into_iter().find(|a|a.door!=Door::Bricked) {
                            (world(origin(&p)+a.at-a.out*0.88,a.sill+1.58),yaw(a.out))
                        } else {continue};
                        let name=p.work.map_or_else(||title.to_string(),|a|format!("{}  /  {}  {}",title,a.purpose,a.year));
                        queue.push((name,eye,yaw,-0.09));
                    }
                }
                queue.sort_by(|a,b|b.1.length_squared().total_cmp(&a.1.length_squared()));
            }
            None
        }))
    }

    fn spawn(&self, seed: u32) -> (Vec3, f32) {
        use crate::far::Surface;
        let land=super::desert::Desert(seed);
        let at=super::complex_map::first_entry(seed).lip()+V::Y*4.8;
        (world(at,land.floor(at)+1.62),0.)
    }

    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> {
        let mut v = vec![];
        for p in parcels(seed, &Aabb::around(Vec3::ZERO, vec3(730., 315., 730.))) {
            for e in &p.ends {
                if e.kind==super::complex_map::End::Door {
                    use crate::far::Surface;
                    let apron=origin(&p)+e.at+e.axis*13.2;
                    let eye=world(apron,super::desert::Desert(seed).floor(apron)+1.62);
                    v.push(("Entrance".into(),eye,yaw(e.axis),-0.04));
                }
            }
            for s in &p.spaces {
                let f = frame(&p, s);
                let (x, y, z, t) = match s.shape {
                    Shape::Stair {..} => (-3.1, 1.62, -2.9, 0.38),
                    _ if s.height<1.8 => (0., 0.92, -1., -0.12),
                    _ => (0., 1.62, -s.plan.half.x as f32*0.51, -0.09)};
                let eye = f.at(x, y, z);
                if eye.length()<760. {v.push((s.usage.to_string(), eye, yaw(-s.plan.axis), t))
                }
            }
        }
        v.sort_by(|a, b|a.1.length_squared().total_cmp(&b.1.length_squared()));
        let mut names = std::collections::HashSet::new();
        v.retain(|e|names.insert(e.0.clone()));
        v
    }

    fn plan(&self, seed: u32, a: &Aabb, out: &mut Plan) {
        build(seed, a, out, None)
    }
}

pub(super) type Inventory = std::collections::HashMap<super::complex_map::Key, Vec<&'static str>>;
pub(super) fn build(seed: u32, a: &Aabb, out: &mut Plan, mut log: Option<&mut Inventory>) {
        let area = a.grow(26.);
        let mut ramps=vec![];

        let mut parcels = parcels(seed, &area);
        // A way owns its two mouths. Carry their bearings into the hall so
        // that no wall fittings are built across an incoming excavation.
        let mut incoming = std::collections::HashMap::new();
        for p in &parcels {
            for o in &p.openings {
                for key in o.pair {
                    if key.0!=p.owner {
                        let mut mouth = o.clone();
                        mouth.at+=origin(p);
                        incoming.entry(key.0).or_insert_with(Vec::new).push(mouth);
                    }
                }
            }
        }
        for p in &mut parcels {
            let own = p.openings.len();
            if let Some(ends) = incoming.remove(&p.owner) {
                for mut o in ends {o.at-=origin(p);p.openings.push(o)
                }
            }
            let build = |i|{
                let k = address(seed, p.owner, i);(k, Rng::new(&[k, 12]))};
            for (i,&end) in p.ends.iter().enumerate() {
                let (key,r)=build(2_000_000+i);
                if end.kind==super::complex_map::End::Door {
                    let lip=origin(p)+end.at+V::Y*8.4;
                    let mut ramp=crate::threshold::Work::ramp(glam::DVec3::new(lip.x,end.top,lip.y),1.54,8.4,3.54,20.);
                    ramp.parts.retain(|a|a.pos.z> -28.35);
                    let f=Frame{p:ramp.lip.as_vec3(),q:Quat::IDENTITY};
                    out.add(f.block([0.,-1.7,-15.],[1.55,1.84,12.4]).carve().layer(5).mat(CONC));
                    // the head of the stair is cut open up to the lip
                    out.add(f.block([0.,-0.35,-2.0],[1.55,0.95,2.0]).carve().layer(5).mat(CONC));
                    for part in &mut ramp.parts{part.layer=8;part.mat=if part.mat==3 {IRON}else{CONC}}
                    ramp.publish(out);
                    ramps.push(ramp);
                }else if end.kind!=super::complex_map::End::Spoil {Build{out,key,r,items:None}.head(p,end);}
            }
            for s in &p.spaces {
                let f = frame(&p, s);
                let h = s.height as f32+if s.shape==Shape::Run {0.} else {(s.floor[1]-s.floor[0]) as f32};
                let bounds = Prim::cuboid(f.at(0., h*0.5, 0.), f.q, vec3(s.plan.half.y as f32, h*0.5, s.plan.half.x as f32), 0.);
                if !area.hits(bounds.lo, bounds.hi) {continue}
                let (key, r) = build(s.key.1);
                let items = log.as_deref_mut().map(|book| {
                    let list = book.entry(s.key).or_default();
                    list.clear();
                    list.extend(s.fittings.iter().map(|t| t.kind).filter(|k| matches!(*k, "Platform"|"Grated sump"|"Pillar")));
                    list
                });
                Build {out, key, r, items}.space(&p, s, f, h, address(seed, p.owner, 0));
            }
            for (i, o) in p.openings[..own].iter().enumerate() {
                let f = Frame {p: world(origin(&p)+o.at, o.sill), q: Quat::from_rotation_y(yaw(o.normal))};
                if !area.grow(5.).has(f.p) {continue}
                let (key, r) = build(i+1_000_000);
                Build {out, key, r, items: None}.opening(&p, o, f);
            }
        }
        out.settle(None);
        for d in &out.drips {
            let mut drop=Alive{pos:d.tip,kind:3,size:Vec3::splat(0.4),count:9,color:Vec3::ZERO,
                seed:d.seed%4096,par:glam::vec4(d.period,d.phase,0.,d.size)};
            d.shows(&mut drop);
            out.alive.push(drop);
        }
        // Over the ground there is air, and the stair goes up into it.
        crate::threshold::open_sky(out,&super::desert::Desert(seed),a,&ramps);
    }
