//! How a place hangs together, as sound finds it: points in the air that see one another, grown a ray or two each frame outward from the listener. What cannot be heard straight is heard by the shortest way round, from the last opening on it.
use super::field::*; use crate::plan::*;
pub struct Node { pub id: u32, pub p: Vec3, links: Vec<u32>, /// metres from the ear by the shortest way, how much that way bends (radians), the first point on it
    pub far: f32, pub bend: f32, pub first: Vec3, seen: bool }
#[derive(Default)] pub struct Web { pub nodes: Vec<Node>, next: u32, turn: usize, due: f32 }
impl Web {
    fn add(&mut self, p: Vec3, to: Option<usize>) -> usize { self.next += 1; let id = self.next; let mut links = vec![]; if let Some(k) = to { links.push(self.nodes[k].id); self.nodes[k].links.push(id); } self.nodes.push(Node { id, p, links, far: f32::INFINITY, bend: 0.0, first: p, seen: false }); self.nodes.len() - 1 }
    fn nearest(&self, p: Vec3, but: usize) -> Option<(usize, f32)> { self.nodes.iter().enumerate().filter(|(i, _)| *i != but).map(|(i, n)| (i, n.p.distance_squared(p))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, d)| (i, d.sqrt())) }
    fn join(&mut self, w: &World, a: usize, b: usize) { let (ia, ib) = (self.nodes[a].id, self.nodes[b].id); if a == b || self.nodes[a].links.contains(&ib) || self.nodes[a].links.len() > 7 { return; } if w.between(self.nodes[a].p, self.nodes[b].p).0 < 0.02 { self.nodes[a].links.push(ib); self.nodes[b].links.push(ia); } }
    pub fn grow(&mut self, w: &World, eye: Vec3, now: f32, r: &mut Rng) {
        self.turn += 1; if self.nearest(eye, usize::MAX).map(|n| n.1 > 2.6).unwrap_or(true) && w.at(eye).unwrap_or(-1.0) > 0.2 { let k = self.add(eye, None); self.nodes[k].seen = true; if let Some((j, d)) = self.nearest(eye, k) { if d < 9.0 { self.join(w, k, j); } } } if self.nodes.is_empty() { return; }
        // one ray outward from somewhere already known, sooner from what is near
        let n = self.nodes.len(); let pick = |r: &mut Rng| (r.u() as usize) % n; let (a, b, c) = (pick(r), pick(r), pick(r)); let by = |i: usize| self.nodes[i].p.distance(eye) + self.nodes[i].links.len() as f32 * 2.0; let from = [a, b, c].into_iter().min_by(|x, y| by(*x).total_cmp(&by(*y))).unwrap_or(0); let d = (r.dir() * vec3(1.0, 0.7, 1.0)).normalize_or(Vec3::X); let o = self.nodes[from].p; let l = match w.ray(o, d, 20.0) { Met::Sky => 14.0, Met::Wall { dist, .. } => dist.min(20.0) }; let l = l * r.range(0.45, 0.88); let p = o + d * l;
        if l > 1.1 && w.at(p).unwrap_or(-1.0) > 0.16 { let least = 2.0 + p.distance(eye) * 0.07; match self.nearest(p, from) { Some((_, d)) if d > least && self.nodes.len() < 300 && p.distance(eye) < 46.0 => { self.add(p, Some(from)); } Some((j, _)) => self.join(w, from, j), None => { self.add(p, Some(from)); } } }
        // which of them are in sight now
        for _ in 0..2 { let i = (self.turn * 2 + (r.u() as usize % 2)) % self.nodes.len(); self.turn += 1; let q = self.nodes[i].p; self.nodes[i].seen = q.distance(eye) < 24.0 && w.between(eye, q).0 < 0.03; }
        if now >= self.due { self.due = now + 0.25; self.nodes.retain(|q| q.p.distance(eye) < 50.0); self.measure(eye); }
    }
    fn measure(&mut self, eye: Vec3) { use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}}; let at: HashMap<u32, usize> = self.nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect(); for n in &mut self.nodes { n.links.retain(|l| at.contains_key(l)); n.far = f32::INFINITY; } let mut h = BinaryHeap::new(); let mut came = vec![eye; self.nodes.len()];
        for (i, n) in self.nodes.iter_mut().enumerate() { if n.seen { n.far = n.p.distance(eye); n.bend = 0.0; n.first = n.p; h.push(Reverse(((n.far * 1000.0) as u64, i))); } }
        while let Some(Reverse((d, i))) = h.pop() { if d > (self.nodes[i].far * 1000.0) as u64 { continue; } let (p, far, bend, first, prev) = { let n = &self.nodes[i]; (n.p, n.far, n.bend, n.first, came[i]) }; for k in 0..self.nodes[i].links.len() { let Some(&j) = at.get(&self.nodes[i].links[k]) else { continue }; let q = self.nodes[j].p; let nd = far + p.distance(q); if nd < self.nodes[j].far { let turn = (p - prev).normalize_or(Vec3::ZERO).dot((q - p).normalize_or(Vec3::ZERO)).clamp(-1.0, 1.0).acos(); let n = &mut self.nodes[j]; n.far = nd; n.bend = bend + turn; n.first = first; came[j] = p; h.push(Reverse(((nd * 1000.0) as u64, j))); } } } }
    pub fn get(&self, id: u32) -> Option<&Node> { self.nodes.iter().find(|n| n.id == id && n.far.is_finite()) }
    /// a point out of sight that sound can still come round from
    pub fn hidden(&self, w: &World, eye: Vec3, near: f32, far: f32, r: &mut Rng) -> Option<Vec3> { for _ in 0..12 { let n = self.nodes.get((r.u() as usize) % self.nodes.len().max(1))?; if !n.seen && n.far > near && n.far < far && w.between(eye, n.p).0 > 0.1 { return Some(n.p); } } None }
}
