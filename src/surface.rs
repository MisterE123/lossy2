//! Short-range distances for the walker. Cache the ordered *list* of shapes
//! in a half-metre bin, never distances. The cache dies with the plan.
use crate::{grid::Grid, near::Block, plan::{Kind, Plan}, sdf};
use glam::*;
use std::cell::RefCell;

#[derive(Default)]
struct Bin {
    key: Option<IVec3>,
    indices: Vec<usize>,
    panes: Vec<usize>,
    grown: bool,
}

pub struct Cache(RefCell<Vec<Bin>>);
impl Default for Cache {
    fn default() -> Self { Self(RefCell::new((0..2048).map(|_|Bin::default()).collect())) }
}

pub struct Surface<'a> {
    pub plan: &'a Plan,
    pub grid: &'a Grid,
    pub solid: bool,
    pub cache: &'a Cache,
    pub relief: bool,
    pub fine: Option<&'a dyn Block>,
    pub wide: &'a crate::engine::Feel,
}

// Saturation is conservative for tracing. A wider halo retains both halves
// of blends, including cuts in a solid world. Grid cells and bins align.
const RANGE: f32 = 0.34;
impl Block for Surface<'_> {
    fn normal_step(&self) -> f32 { 0.008 }
    fn at(&self, p: Vec3) -> Option<f32> {
        let key=(p*2.).floor().as_ivec3();
        let mut bins=self.cache.0.borrow_mut();
        let index=(key.x&15)+16*((key.z&15)+16*(key.y&7));
        let bin=&mut bins[index as usize];
        if bin.key!=Some(key) {
            let grid=self.grid;
            let c: IVec3=(key>>2u32)-IVec3::from_array(grid.org);
            let dim=UVec3::from_array(grid.dim);
            if c.min_element()<0 || c.as_uvec3().cmpge(dim).any() {return None}
            let [start,len,..]=grid.cells[(c.x as u32+dim.x*(c.y as u32+dim.y*c.z as u32)) as usize];
            let mid=key.as_vec3()*0.5+0.25;
            bin.indices.clear();
            bin.panes.clear();
            bin.grown=false;
            for &i in &grid.idx[start as usize..(start+len) as usize] {
                let q=&self.plan.prims[i as usize];
                if q.op==2 {continue}
                let border=RANGE+0.25+q.blend;
                if q.op!=3 && (mid.cmplt(q.lo-border).any() || mid.cmpgt(q.hi+border).any()) {continue}
                if q.kind==Kind::Cast as u32 {bin.grown=true;continue}
                bin.indices.push(i as usize);
            }
            for (i,q) in self.plan.panes.iter().enumerate() {
                if (mid-q.c).abs().cmple(q.x.abs()+q.y.abs()+0.65).all() {bin.panes.push(i)}
            }
            bin.key=Some(key);
        }
        let mut d=if self.solid {self.plan.virgin(p).max(-1.5)} else {1.5};
        for &i in &bin.indices {
            let q=&self.plan.prims[i];
            let e=sdf::prim(q,p);
            d=match q.op {
                0=>sdf::smin(d,e,q.blend),
                1=>-sdf::smin(-d,e,q.blend),
                _=>d.max(e)
            };
        }
        // Cast interiors and procedural relief exist only in the sampled field.
        if bin.grown || self.relief {
            let field=self.fine.and_then(|f|f.at(p)).unwrap_or_else(||self.wide.at(p));
            d=if self.relief {field} else {field.min(d)};
        }
        for &i in &bin.panes {
            let q=&self.plan.panes[i];
            let v=p-q.c;
            let x=q.x.normalize_or_zero();
            let y=q.y.normalize_or_zero();
            d=d.min(vec3((v.dot(x).abs()-q.x.length()).max(0.),
                (v.dot(y).abs()-q.y.length()).max(0.), v.dot(x.cross(y))).length()-0.02);
        }
        Some(d.clamp(-RANGE,RANGE))
    }
}
