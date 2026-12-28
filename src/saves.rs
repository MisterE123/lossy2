//! Checkpoints: those one sets on purpose (F5) and those the game sets by itself, on safe ground every so often. F9 lists them. They lie in "Lossy 2 checkpoints.txt" beside the program, one to a line, the newest last.
use glam::*;
#[derive(Clone, Debug, PartialEq)] pub struct Point { /// set by the game itself
    pub auto: bool, pub id: String, pub seed: u32, /// where the feet stood, turned so that up is up; the view
    pub feet: Vec3, pub yaw: f32, pub pitch: f32, pub torch: bool, /// seconds since 1970
    pub when: u64 }
/// how many of each kind are kept
const AUTO: usize = 6; const OWN: usize = 60;
impl Point {
    fn line(&self) -> String { format!("1 {} {} {} {:.3} {:.3} {:.3} {:.4} {:.4} {} {}", if self.auto { "auto" } else { "own" }, self.id, self.seed, self.feet.x, self.feet.y, self.feet.z, self.yaw, self.pitch, self.torch as u8, self.when) }
    /// what a later version adds stands at the end of the line and is passed over here
    fn read(l: &str) -> Option<Point> { let v: Vec<&str> = l.split_whitespace().collect(); if v.len() < 11 || v[0] != "1" { return None; } let f = |i: usize| v[i].parse::<f32>().ok().filter(|x| x.is_finite()); Some(Point { auto: v[1] == "auto", id: v[2].into(), seed: v[3].parse().ok()?, feet: vec3(f(4)?, f(5)?, f(6)?), yaw: f(7)?, pitch: f(8)?, torch: v[9] == "1", when: v[10].parse().ok()? }) }
    pub fn said(&self, now: u64, name: &str) -> String { let s = now.saturating_sub(self.when); let ago = if s < 90 { "just now".into() } else if s < 5400 { format!("{} min ago", (s + 30) / 60) } else if s < 129600 { format!("{} h ago", (s + 1800) / 3600) } else { format!("{} days ago", (s + 43200) / 86400) }; format!("{}   {name}, {ago}", if self.auto { "by itself" } else { "yours" }) }
}
pub fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
#[derive(Default)] pub struct Saves { v: Vec<Point>, /// where they are written; none in tests
    file: Option<std::path::PathBuf>, /// since the last one the game set: seconds; how long one has stood safely
    since: f32, safe: f32, last: Option<Vec3> }
impl Saves {
    pub fn open() -> Saves { let file = std::env::current_exe().ok().map(|p| p.with_file_name("Lossy 2 checkpoints.txt")); let v = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default().lines().filter_map(Point::read).collect(); Saves { v, file, ..Default::default() } }
    pub fn add(&mut self, p: Point) { let auto = p.auto; self.last = Some(p.feet); self.since = 0.0; self.v.push(p); let most = if auto { AUTO } else { OWN }; while self.v.iter().filter(|q| q.auto == auto).count() > most { let i = self.v.iter().position(|q| q.auto == auto).unwrap(); self.v.remove(i); }
        /* written by somebody else, for a disk may be slow; whole and then put in its place, so that a crash never leaves half a file */ if let Some(f) = self.file.clone() { use std::sync::{Mutex, atomic::{AtomicU64, Ordering::SeqCst}}; static ASKED: AtomicU64 = AtomicU64::new(0); static DONE: Mutex<u64> = Mutex::new(0); let n = ASKED.fetch_add(1, SeqCst) + 1; let text: String = self.v.iter().map(|p| p.line() + "\n").collect(); std::thread::spawn(move || { let mut d = DONE.lock().unwrap(); if *d > n { return; } *d = n; let t = f.with_extension("new"); if std::fs::write(&t, text).is_ok() { let _ = std::fs::rename(&t, &f); } }); } }
    /// newest first
    pub fn all(&self) -> Vec<Point> { self.v.iter().rev().cloned().collect() }
    pub fn newest(&self, id: &str, seed: u32) -> Option<Point> { self.v.iter().rev().find(|p| p.id == id && p.seed == seed).cloned() }
    /// another place, or thrown somewhere else: the next one may come soon
    pub fn elsewhere(&mut self) { self.last = None; self.safe = 0.0; }
    /// is it time for the game to set one? Only where one has stood or walked on dry firm ground for a while, breathes, and does not struggle to get out: never into a trap. The first soon after arriving, then not before a minute and 12 m are gone
    pub fn due(&mut self, feet: Vec3, safe: bool, dt: f32) -> bool { self.since += dt; self.safe = if safe { self.safe + dt } else { 0.0 }; self.safe > 2.5 && self.last.is_none_or(|l| self.since > 60.0 && l.distance(feet) > 12.0) }
}
#[cfg(test)] mod tests { use super::*;
    fn at(x: f32, auto: bool, when: u64) -> Point { Point { auto, id: "caves".into(), seed: 7, feet: vec3(x, -2.5, 3.25), yaw: 1.5, pitch: -0.25, torch: true, when } }
    #[test] fn kept_and_read() { let p = at(-842.125, false, 1_800_000_000); assert_eq!(Point::read(&p.line()), Some(p.clone())); assert_eq!(Point::read(&(p.line() + " helmet")), Some(p)); assert!(Point::read("1 own caves 7 1.0").is_none() && Point::read("1 own caves 7 NaN 1 1 1 1 1 5").is_none()); let mut s = Saves::default(); s.add(at(0.0, false, 1)); for i in 0..20 { s.add(at(i as f32, true, 10 + i)); } assert_eq!(s.all().len(), AUTO + 1); assert_eq!(s.newest("caves", 7).unwrap().feet.x, 19.0); assert!(s.newest("caves", 8).is_none()); assert!(!s.all().last().unwrap().auto, "his own is not pushed out by the game's"); }
    #[test] fn sets_them_in_time() { let mut s = Saves::default(); let dt = 1.0 / 60.0; let mut n = vec![]; for i in 0..60 * 300 { let p = vec3(i as f32 * dt * 1.4, 0.0, 0.0); if s.due(p, i % 1800 > 300, dt) { s.add(Point { feet: p, ..at(0.0, true, i) }); n.push(i as f32 * dt); } } assert!(n.len() == 5 && n[0] < 9.0, "{n:?}"); let mut s = Saves::default(); for _ in 0..6000 { assert!(!s.due(Vec3::ZERO, false, dt)); } }
}
