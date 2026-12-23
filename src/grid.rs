//! Which solids are near which bit of space: an index only, invisible in the result.
use crate::plan::*;
pub const CS: f32 = 2.0;
pub struct Grid { pub org: [i32; 3], pub dim: [u32; 3], pub cells: Vec<[u32; 2]>, pub idx: Vec<u32> }
impl Grid {
    pub fn build(prims: &[Prim], a: &Aabb) -> Self {
        let org = [(a.lo.x / CS).floor() as i32, (a.lo.y / CS).floor() as i32, (a.lo.z / CS).floor() as i32]; let dim = [((a.hi.x / CS).ceil() as i32 - org[0]) as u32, ((a.hi.y / CS).ceil() as i32 - org[1]) as u32, ((a.hi.z / CS).ceil() as i32 - org[2]) as u32];
        let n = (dim[0] * dim[1] * dim[2]) as usize; let mut lists: Vec<Vec<u32>> = vec![vec![]; n];
        for (k, p) in prims.iter().enumerate() { let f = |v: f32, o: i32, d: u32, up: bool| (((v + if up { 1.5 } else { -1.5 }) / CS).floor() as i32 - o).clamp(-1, d as i32); let (x0, x1, y0, y1, z0, z1) = (f(p.lo.x, org[0], dim[0], false), f(p.hi.x, org[0], dim[0], true), f(p.lo.y, org[1], dim[1], false), f(p.hi.y, org[1], dim[1], true), f(p.lo.z, org[2], dim[2], false), f(p.hi.z, org[2], dim[2], true));
            for z in z0.max(0)..=z1.min(dim[2] as i32 - 1) { for y in y0.max(0)..=y1.min(dim[1] as i32 - 1) { for x in x0.max(0)..=x1.min(dim[0] as i32 - 1) { lists[(x as u32 + dim[0] * (y as u32 + dim[1] * z as u32)) as usize].push(k as u32); } } } }
        let (mut cells, mut idx) = (Vec::with_capacity(n), vec![]); for l in lists { cells.push([idx.len() as u32, l.len() as u32]); idx.extend(l); } if idx.is_empty() { idx.push(0); } Grid { org, dim, cells, idx }
    }
    pub fn fullest(&self) -> u32 { self.cells.iter().map(|c| c[1]).max().unwrap_or(0) }
}
