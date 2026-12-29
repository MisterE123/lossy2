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
    hash(&[seed, a.x as u32, a.y as u32, b.x as u32, b.y as u32, i as u32])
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
        self.add(Prim::rod(f.p+f.q*Vec3::from(a), f.p+f.q*Vec3::from(b), r, r), m)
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

impl Scene for Complex {
    fn id(&self) -> &'static str {"complex"}

    fn title(&self) -> &'static str {"The Complex"}

    fn shader(&self) -> &'static str {"complex.wgsl"}

    fn env(&self) -> Env {
        Env {ambient:0.001, fog_density:0.004, torch_power:17., ..Env::default()}
    }

    fn ground(&self, m: u32, _: Vec3) -> Ground {
        match m {3|23|FRACTURE => Ground::Rock, 27 => Ground::Gravel,
            10 => Ground::Tile, 13 => Ground::Cloth, 29 => Ground::Plaster,
            GUTTER|DUST => Ground::Silt, 8 => Ground::Rubber,
            5|6|SHEET|CAST|STOVE|ZINC|GRIP|BARREL => Ground::Plate, 7 => Ground::Wood, 17|24|25|28 => Ground::Brick, _ => Ground::Concrete}
    }

    fn spawn(&self, seed: u32) -> (Vec3, f32) {
        let v = self.views(seed);
        let spot = v.iter().find(|view|matches!(view.0.as_str(), "Gallery"|"Freight"|"Passage")).unwrap_or(&v[0]);
        (spot.1, spot.2)
    }

    fn views(&self, seed: u32) -> Vec<(String, Vec3, f32, f32)> {
        let mut v = vec![];
        for p in parcels(seed, &Aabb::around(Vec3::ZERO, vec3(720., 80., 720.))) {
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
    }
