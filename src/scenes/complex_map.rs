//! The unit of streaming is a complete keyed parcel or way. An opening can
//! refer to a neighbour outside the query. All dimensions are clear metres.
use crate::plan::{ hash, Rng };
use glam::{ DVec2 as V, dvec2 as v, I64Vec2 as Cell };
#[path = "complex_map/fort.rs"] mod fort;
#[path = "complex_map/survey.rs"] mod survey;
pub use survey::command;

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
pub struct Space {
    pub key: Key, pub usage: &'static str, pub plan: Rect, pub shape: Shape,
    /// At -axis and +axis ends, or lower and upper landings for a stair.
    pub floor: [f64; 2], pub height: f64, pub vaulted: bool, pub gauge: Option<f64>,
    /// Covered 0.18 m gutter under centreline, discharging at the low end.
    pub drain: bool
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door { Open, Steel, Gas, Ordinary, Later, Bricked }

#[derive(Clone, Debug, PartialEq)]
pub struct Opening { pub pair: [Key; 2], pub at: V, pub normal: V, pub sill: f64, pub width: f64, pub height: f64, pub door: Door }

#[derive(Clone, Debug, PartialEq)]
pub struct Parcel { pub owner: Owner, pub origin: Point, pub work: Option<Institution>, pub spaces: Vec<Space>, pub openings: Vec<Opening> }

impl Parcel {

    fn new(owner: Owner, origin: Point) -> Self { Self { owner, origin, work: None, spaces: vec![], openings: vec![] } }

    fn add(&mut self, usage: &'static str, plan: Rect, shape: Shape, floor: [f64; 2], height: f64) -> Key {
        let key = (self.owner, self.spaces.len());
        self.spaces.push(Space { key, usage, plan, shape, floor, height, vaulted: shape==Shape::Run, gauge: None, drain: false });
        key
    }

    fn join(&mut self, a: Key, b: Key, at: V, normal: V, sill: f64, door: Door, width: f64, height: f64) {
        self.openings.push(Opening { pair: [a, b], at, normal, sill, width, height, door })
    }

    fn hits(&self, q: Window) -> bool {
        let d = self.origin.delta(q.centre);
        self.spaces.iter().any(|s|s.floor[0].min(s.floor[1])<=q.high && s.floor[0].max(s.floor[1])+s.height>=q.low &&
        ((s.plan.centre+d).abs()-v(s.plan.extent(V::X), s.plan.extent(V::Y))).cmple(q.half).all())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Window { pub centre: Point, pub half: V, pub low: f64, pub high: f64 }
// The country chooses a programme. Neither geometry nor ownership needs to
// know which uses, construction era, vertical datum or transport it specifies.
pub struct Country {
    pitch: i64, reach: f64, bound: fn(u32, Cell) -> f64, proposal: fn(u32, Cell) -> Institution,
    build: fn(u32, Cell, Point, Option<Institution>) -> Parcel,
    connect: fn(u32, Cell, Cell, Point, V) -> Parcel
}

pub fn country(_seed: u32, _at: Point) -> &'static Country { &fort::HILLS }

fn salt(seed: u32, k: Cell, tag: u32) -> u32 { hash(&[seed, k.x as u32, (k.x>>32) as u32, k.y as u32, (k.y>>32) as u32, tag]) }

fn around(k: Cell, n: i64) -> impl Iterator<Item = Cell> { (-n..=n).flat_map(move |x|(-n..=n).map(move |z|k+Cell::new(x, z))) }

impl Country {

    fn site(&self, seed: u32, k: Cell) -> Point {
        let mut r = Rng::new(&[salt(seed, k, 1)]);
        Point { region: k*self.pitch, local: V::ZERO }.offset(v(r.f() as f64-0.5, r.f() as f64-0.5)*(self.pitch as f64*8.*0.68))
    }
    // One simultaneous ballot, never recursive. Even a losing proposal
    // reserves against smaller ones. Equal ranks break on permanent address.
    fn winner(&self, seed: u32, k: Cell, p: Point, a: Institution) -> bool {
        let rank = |i: Cell, b: Institution|((b.plot.half.x*100.) as i64, i.x, i.y);
        let radius = a.plot.centre.length()+a.plot.half.length();
        let n = ((radius+self.reach)/(8*self.pitch) as f64+0.68).ceil() as i64;
        around(k, n).all(|j| {
            let delta = (j-k).as_dvec2()*(self.pitch*8) as f64-a.plot.centre;
            let lim = (self.bound)(seed, j)+a.plot.half.length()+self.pitch as f64*8.;
            if delta.length_squared()>lim*lim { return true }
            let b = (self.proposal)(seed, j);
            rank(j, b)<=rank(k, a)|| !a.plot.overlaps(b.plot, self.site(seed, j).delta(p))
        })
    }
    // Relative neighbourhood graph. Every lattice neighbour is <=1.813
    // pitches away. A discarded pair has a two-hop replacement with both
    // lengths strictly smaller. Site offsets are quantized, so descent ends.
    // A witness is within 2 cells of the first end. Incident angles >=60°.
    fn neighbours(&self, seed: u32, k: Cell, p: Point) -> Vec<(Cell, V)> {
        let limit = (1.82*8.*self.pitch as f64).powi(2);
        let near: Vec<_>=around(k, 2).filter(|&j|j!=k).map(|j|(j, self.site(seed, j).delta(p))).filter(|(_, d)|d.length_squared()<=limit).collect();
        near.iter().copied().filter(|(j, d)| {
            let l = d.length_squared();
            (k.x, k.y)<(j.x, j.y)&& !near.iter().any(|(_, t)|t.length_squared()<l&&(*t-*d).length_squared()<l)
        }).collect()
    }
}

pub fn query(seed: u32, q: Window) -> Vec<Parcel> {
    let c = country(seed, q.centre);
    let base = Cell::new(q.centre.region.x.div_euclid(c.pitch), q.centre.region.y.div_euclid(c.pitch));
    let pitch = (8*c.pitch) as f64;
    let n = ((q.half+c.reach.max(2.*pitch))/pitch+1.5).ceil().as_i64vec2();
    let mut result = vec![];
    for x in -n.x..=n.x { for z in -n.y..=n.y {
            let k = base+Cell::new(x, z);
            // Cull by the cheapest conservative class radius before drawing any detail.
            let anchor = Point { region: k*c.pitch, local: V::ZERO };
            let c = country(seed, anchor);
            if (anchor.delta(q.centre).abs()-q.half).max_element()>(c.bound)(seed, k).max(2.*pitch)+0.34*pitch { continue }
            let p = c.site(seed, k); let d = p.delta(q.centre);
            let close = |r: f64|d.abs().cmple(q.half+r).all();
            if close((c.bound)(seed, k)) {
                let a = (c.proposal)(seed, k);
                if close(10.) || (d+a.plot.centre).abs().cmple(q.half+a.plot.half.length()).all() {
                    let selected = c.winner(seed, k, p, a).then_some(a);
                    let parcel = (c.build)(seed, k, p, selected);
                    if parcel.hits(q) { result.push(parcel) }
                }
            }
            if close(2.*pitch) { for (j, t) in c.neighbours(seed, k, p) {
                    let way = (c.connect)(seed, k, j, p, t);
                    if way.hits(q) { result.push(way) }
                } }
        } }
    result
}
#[cfg(test)] #[path = "complex_map/tests.rs"] mod tests;
