//! The unit of streaming is a complete keyed parcel or way. An opening can
//! refer to a neighbour outside the query. All dimensions are clear metres.
use crate::plan::{ hash, Rng };
use glam::{ DVec2 as V, dvec2 as v, I64Vec2 as Cell };
#[path = "complex_map/fort.rs"] mod fort;
#[path = "complex_map/survey.rs"] mod survey;
pub use survey::command;
#[path = "complex_map/traffic.rs"] mod traffic;
pub use traffic::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point { pub region: Cell, pub local: V }

impl Point {

    pub fn offset(self, d: V) -> Self {
        let p = self.local+d;
        let carry = ((p+4.)/8.).floor().as_i64vec2();
        Self { region: self.region+carry, local: p-carry.as_dvec2()*8. }
    }

    pub fn delta(self, other: Self) -> V { (self.region-other.region).as_dvec2()*8.+(self.local-other.local) }

    pub fn metres(p: V) -> Self { Self { region: Cell::ZERO, local: V::ZERO }.offset(p) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Owner { Site(Cell), Way(Cell, Cell) }
pub type Key = (Owner, usize);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State { pub years: u16, pub upkeep: f32, pub power: bool, pub water: f32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Institution { pub builder: u32, pub year: u16, pub purpose: &'static str, pub state: State, pub axis: V, pub depth: f64, pub plot: Rect }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub centre: V, pub axis: V, pub half: V }

impl Rect {

    fn extent(self, u: V) -> f64 { self.half.x*self.axis.dot(u).abs()+self.half.y*self.axis.perp_dot(u).abs() }

    fn overlaps(self, b: Self, offset: V) -> bool {
        let d = b.centre+offset-self.centre;
        [self.axis, self.axis.perp(), b.axis, b.axis.perp()].into_iter().all(|u|d.dot(u).abs()<self.extent(u)+b.extent(u)-1e-7)
    }

    fn corners(self) -> [V; 4] { let a = self.axis*self.half.x;
        let b = self.axis.perp()*self.half.y;
        let c = self.centre;
        [c-a-b, c+a-b, c+a+b, c-a+b] }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape { Room, Run, /// Clockwise (+axis to +perp), first flight along +axis from the
    /// (-axis,-perp) corner. Full landings below and above, outer apron
    /// at both levels. Equal risers, square corner landings, closed central hoist.
    Stair { turns: u16, steps_per_flight: u16, well: f64, flight_width: f64 } }

#[derive(Clone, Debug, PartialEq)]
pub struct Fitting {
    pub kind: &'static str, pub plan: Rect, pub base: f64, pub height: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Space {
    pub traffic: Traffic, pub story: Option<Story>,
    pub lining: &'static str, pub fittings: Vec<Fitting>, pub landings: Vec<f64>,
    pub key: Key, pub usage: &'static str, pub plan: Rect, pub shape: Shape,
    /// At -axis and +axis ends, or lower and upper landings for a stair.
    pub floor: [f64; 2], pub height: f64, pub vaulted: bool, pub gauge: Option<f64>,
    /// Covered 0.18 m gutter under centreline, discharging at the low end.
    pub drain: bool
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door { Open, Steel, Sealed, Ordinary, Later, Bricked }

#[derive(Clone, Debug, PartialEq)]
pub struct Opening { pub pair: [Key; 2], pub at: V, pub normal: V, pub sill: f64, pub width: f64, pub height: f64, pub door: Door, pub faces:[Face;2], pub first:usize }

#[derive(Clone, Debug, PartialEq)]
pub struct Parcel { next: usize, pub owner: Owner, pub origin: Point, pub work: Option<Institution>, pub spaces: Vec<Space>, pub openings: Vec<Opening>, pub ways: Vec<Way>, pub ends: Vec<Surface> }

impl Parcel {

    fn new(owner: Owner, origin: Point) -> Self { Self { next: 0, owner, origin, work: None, spaces: vec![], openings: vec![], ways: vec![], ends: vec![] } }

    // Independent key ranges for each construction operation. Later drives
    // can be inserted without renumbering the original work or either port.
    fn scope(&mut self, operation: usize) { self.next = operation * 256; }

    fn space(&mut self, id: Key) -> &mut Space {
        self.spaces.iter_mut().rev().find(|s|s.key==id).unwrap()
    }

    fn add(&mut self, usage: &'static str, plan: Rect, shape: Shape, floor: [f64; 2], height: f64) -> Key {
        let key = (self.owner, self.next);
        self.next += 1;
        self.spaces.push(Space { key, usage, traffic: Traffic::for_use(usage), story: None, lining: "Concrete", fittings: vec![], landings: vec![], plan, shape, floor, height, vaulted: shape==Shape::Run, gauge: None, drain: false });
        key
    }

    fn join(&mut self, a: Key, b: Key, at: V, normal: V, sill: f64, door: Door, width: f64, height: f64) {
        self.openings.push(Opening { pair: [a, b], at, normal, sill, width, height, door, faces:[Face::wall(1902,"Concrete");2],first:0 })
    }

    fn hits(&self, q: Window) -> bool {
        let d = self.origin.delta(q.centre);
        self.ends.iter().any(|e| (e.at+d).abs().cmple(q.half+e.radius).all() && e.top+e.radius>=q.low && e.base<=q.high) ||
        self.spaces.iter().any(|s|s.floor[0].min(s.floor[1])<=q.high && s.floor[0].max(s.floor[1])+s.height>=q.low &&
        ((s.plan.centre+d).abs()-v(s.plan.extent(V::X), s.plan.extent(V::Y))).cmple(q.half).all())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Window { pub centre: Point, pub half: V, pub low: f64, pub high: f64 }
fn salt(seed: u32, k: Cell, tag: u32) -> u32 { hash(&[seed, k.x as u32, (k.x>>32) as u32, k.y as u32, (k.y>>32) as u32, tag]) }

#[path="complex_map/basin.rs"] pub mod basin;
#[path="complex_map/network.rs"] mod network;
pub use network::{query,sites,districts,regions,threshold,first_entry};
#[cfg(test)] #[path="complex_map/tests.rs"] mod tests;
