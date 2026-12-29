//! One persistent slot per (world tile, water). Only the dispatch list
//! and the links change when the window moves. The addresses of retained
//! columns, including their half-step pressure and sediment, never move.
use super::{D, N};
use crate::plan::{Plan, Water};
use glam::*;
use std::collections::HashMap;

const SIDE: i32 = 16;
const WIDTH: i32 = N / SIDE;
const SPAN: f32 = D * SIDE as f32;
pub(super) const CAP: usize = (WIDTH * WIDTH) as usize;

// Four vec4s after the beds, shared by simulation, strands and drawing.
// A directory entry can serve three independent purposes: physical
// slot, head of a vertical list for a world tile, and dispatch number.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
pub(super) struct Page {
    pub origin: [i32; 2],
    pub water: i32,
    pub generation: i32,
    pub links: [i32; 8],
    pub head: i32,
    pub next: i32,
    pub dispatch: i32,
    pub sealed: i32,
}

const EMPTY: Page = Page {
    origin: [0; 2], water: -1, generation: 0, links: [-1; 8],
    head: -1, next: -1, dispatch: -1, sealed: 0,
};

#[derive(Default)]
pub(super) struct Pages {
    slots: HashMap<(IVec2, [u32; 6]), (usize, i32)>,
    serial: i32,
    pub count: u32,
    pub running: bool,
    last: Option<(IVec2, Vec<[u32; 6]>, usize, i32, Vec<bool>, Vec<(usize,usize)>)>,
}

// Plan indices can change as a room enters the field. A rise in flood
// level changes the head, not the identity of the water.
fn identity(w: &Water) -> [u32; 6] {
    [w.lo.x.to_bits(), w.lo.z.to_bits(), w.lo.y.to_bits(),
     w.hi.x.to_bits(), w.hi.z.to_bits(), 0]
}

// Survey the course, including one bank sample beyond the tile. Check
// both presence and supply. The solid field supplies every bed height.
fn activity(w: &Water, marks: &[u32], lo: Vec2) -> Option<bool> {
    let hi = lo + SPAN;
    if w.lo.x >= hi.x || w.lo.z >= hi.y || w.hi.x <= lo.x || w.hi.z <= lo.y { return None; }
    if w.round() { return (w.off(marks, lo.x+SPAN*0.5, lo.y+SPAN*0.5) < 13.0).then_some(false); }
    if !w.celled() { return Some(false); }
    let size = ivec2(w.mask[1] as i32, w.mask[2] as i32);
    let corner = vec2(w.lo.x,w.lo.z);
    let a = (((lo-corner)*4.0).floor().as_ivec2()-1).max(IVec2::ZERO);
    let b = (((hi-corner)*4.0).ceil().as_ivec2()+1).min(size);
    if a.x>=b.x || a.y>=b.y {return None;}
    // Zero surface fall does not imply zero current. The second
    // plane stores two signed 12-bit velocity components.
    let stride = (size.x*size.y) as usize;
    let mut wet = None;
    for j in a.y..b.y {
        let row = w.mask[0] as usize - 1 + (j*size.x) as usize;
        for k in row+a.x as usize..row+b.x as usize {
            if marks[k] & (1<<25) == 0 {continue;}
            if w.mask[3]&4095!=0 || marks.get(k+stride).is_some_and(|v| v&0xffffff!=0) {return Some(true);}
            wet = Some(false);
        }
    }
    wet
}

// Priority under pressure. At this one resolution keep a baseline
// even behind the eye. The visible gain comes from projected cell
// size, incidence and activity in the course.
fn demand(offset: Vec3, forward: Vec3, moving: bool) -> f32 {
    let distance = offset.length().max(SPAN);
    let ray = offset / distance;
    let visible = (ray.dot(forward) + SPAN / distance).clamp(0.0, 1.0);
    let projected = D * 750.0 * ray.y.abs().max(0.15) / distance;
    (1.0 + visible * projected.min(2.0) * if moving { 0.5 } else { 0.2 }) / distance
}

impl Pages {
    pub fn update(&mut self, plan: &Plan, org: IVec2, eye: Vec3, forward: Vec3) -> Option<Vec<Page>> {
        let mut ids: Vec<_> = plan.waters.iter().map(identity).collect();
        // Two distinct records can have coincident bounds.
        for i in 0..ids.len() {
            let mut key = ids[i];
            while ids[..i].contains(&key) { key[5] += 1; }
            ids[i] = key;
        }
        let runs: Vec<_>=plan.circuits.iter().filter(|r| r.near(eye)).collect();
        let stamp = (org, ids, plan.marks.as_ptr() as usize, eye.y.floor() as i32, plan.waters.iter().map(Water::gone).collect(),runs.iter().map(|r|(r.from,r.to)).collect());
        if self.last.as_ref() == Some(&stamp) { return None; }
        let mut wanted = Vec::new();
        // A small closed tank keeps its whole bed even with the eye at
        // one end. A longer reach only reserves the two working ports.
        let mut closed = vec![false;plan.waters.len()];
        for (i,w) in plan.waters.iter().enumerate() {
            if w.gone() || (w.flow>1.0 && w.mask[0]==0) {continue;}
            let bottom = w.level - (w.mask[3]&4095) as f32*0.01;
            let pumped=runs.iter().any(|r| r.from==i || r.to==i);
            if !pumped && (bottom>eye.y+14.0 || w.level<eye.y-14.0) { continue; }
            let base=org/SIDE;
            let mut tiles=Vec::new();
            if pumped {
                let low=(w.lo.xz()/SPAN).floor().as_ivec2();
                let high=(w.hi.xz()/SPAN).ceil().as_ivec2();
                closed[i]=i64::from(high.x-low.x)*i64::from(high.y-low.y)<=CAP as i64;
                if closed[i] {
                    for z in low.y..high.y { for x in low.x..high.x {tiles.push(ivec2(x,z));} }
                } else {
                    for r in &runs {
                        for (port,p,radius) in [(r.from,r.pump.intake,r.pump.reach),(r.to,r.end,r.pump.width)] {
                            if port!=i {continue;}
                            let centre=(p.xz()/SPAN).floor().as_ivec2();
                            let n=(radius/SPAN).ceil().clamp(1.,WIDTH as f32) as i32;
                            for z in -n..=n {for x in -n..=n {tiles.push(centre+ivec2(x,z));}}
                        }
                    }
                }
            }
            if !closed[i] {
                tiles.extend((0..WIDTH*WIDTH).map(|b|base+ivec2(b%WIDTH,b/WIDTH)));
            }
            if pumped { tiles.sort_unstable_by_key(|p|(p.y,p.x)); tiles.dedup(); }
            for tile in tiles {
                let hash=(tile-base)&IVec2::splat(WIDTH-1);
                let bucket=(hash.x+WIDTH*hash.y) as usize;
                let lo = tile.as_vec2()*SPAN;
                let Some(moving) = activity(w,&plan.marks,lo) else {continue};
                let p = lo+0.5*SPAN;
                let delta = vec3(p.x, w.top(&plan.marks,p.x,p.y), p.y) - eye;
                let mut score = demand(delta,forward,moving);
                if pumped {
                    if closed[i] {score+=2.;}
                    if runs.iter().any(|r|
                        (r.from==i && p.distance(r.pump.intake.xz())<r.pump.reach+SPAN) ||
                        (r.to==i && p.distance(r.end.xz())<r.pump.width+SPAN)) {score+=4.;}
                }
                wanted.push((score,bucket,tile,i,moving));
            }
        }
        if wanted.len()>CAP {
            wanted.sort_by(|a,b| b.0.total_cmp(&a.0));
            for &(_,_,_,i,_) in &wanted[CAP..] {closed[i]=false;}
            wanted.truncate(CAP);
        }
        self.running = wanted.iter().any(|p| p.4);
        let mut pages = vec![EMPTY; CAP];
        let mut slots = HashMap::with_capacity(wanted.len());
        let mut used = [false; CAP];
        for &(_,_,tile,i,_) in &wanted {
            let key = (tile,stamp.1[i]);
            if let Some(&old) = self.slots.get(&key) {
                used[old.0] = true;
                slots.insert(key,old);
            }
        }
        let mut free = (0..CAP).filter(|&i| !used[i]);
        let mut by_water = HashMap::with_capacity(wanted.len());
        for (j,&(_,bucket,tile,i,_)) in wanted.iter().enumerate() {
            let (s,generation) = *slots.entry((tile,stamp.1[i])).or_insert_with(|| {
                self.serial = self.serial % 16_777_215 + 1;
                (free.next().unwrap(), self.serial)
            });
            pages[s].origin = (tile*SIDE).to_array();
            pages[s].water = i as i32;
            pages[s].sealed = closed[i] as i32;
            pages[s].generation = generation;
            pages[s].next = pages[bucket].head;
            pages[bucket].head = s as i32;
            pages[j].dispatch = s as i32;
            by_water.insert((tile,i),s);
        }
        for (&(tile,i),&s) in &by_water {
            for j in 0..8 {
                let k = j as i32 + (j>=4) as i32;
                let offset = ivec2(k%3-1,k/3-1);
                if let Some(&other) = by_water.get(&(tile+offset,i)) {
                    pages[s].links[j] = other as i32;
                }
            }
        }
        self.last = Some(stamp);
        self.slots = slots;
        self.count = wanted.len() as u32;
        Some(pages)
    }
}
