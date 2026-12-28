//! Checkpoints: those one sets on purpose (F5) and those the game sets by itself, on safe ground every so often. F9 lists them. They lie in "Lossy 2 checkpoints.txt" beside the program, one to a line, the newest last.
use crate::{play::{CRAWL, STAND}, stay::{Care, Goal, Stand}};
use std::{io::{self, Write}, path::{Path, PathBuf}, sync::{mpsc, Arc, Condvar, Mutex}, time::Duration};
use glam::*;
#[derive(Clone, Debug, PartialEq)] pub struct Point { /// set by the game itself
    pub auto: bool, pub id: String, pub seed: u32, pub stand: Stand, pub torch: bool, /// seconds since 1970
    pub when: u64, /// worth trying when the air has run out. One set by hand may well hang in a shaft or lie under water: it stays in the list, but nobody is woken there. Old files do not say: then it is tried
    pub safe: bool }
/// how many of its own the game keeps. Those set by hand are his: they all stay
const AUTO: usize = 6;
impl Point {
    fn line(&self) -> String { let s = &self.stand; let q = s.turn; format!("1 {} {} {} {:.3} {:.3} {:.3} {:.4} {:.4} {} {}{} turn={:.6},{:.6},{:.6},{:.6} safe={}", if self.auto { "auto" } else { "own" }, self.id, self.seed, s.feet.x, s.feet.y, s.feet.z, s.yaw, s.pitch, self.torch as u8, self.when, s.high.map_or(String::new(), |h| format!(" high={h:.3}")), q.x, q.y, q.z, q.w, self.safe as u8) }
    /// the first eleven words are what there was at first; what came later, or will, stands behind them as name=value, and a version that does not know a name passes over it
    fn read(l: &str) -> Option<Point> { let v: Vec<&str> = l.split_whitespace().collect(); if v.len() < 11 || v[0] != "1" { return None; } let num = |t: &str| t.parse::<f32>().ok().filter(|x| x.is_finite()); let f = |i: usize| num(v[i]); let more = |k: &str| v[11..].iter().find_map(|w| w.split_once('=').filter(|w| w.0 == k).map(|w| w.1));
        let turn = more("turn").and_then(|t| { let q: Vec<f32> = t.split(',').filter_map(num).collect(); let q = Quat::from_array(q.try_into().ok()?); (q.length() > 0.9 && q.length() < 1.1).then(|| q.normalize()) }).unwrap_or(Quat::IDENTITY); let stand = Stand { feet: vec3(f(4)?, f(5)?, f(6)?), turn, yaw: f(7)?, pitch: f(8)?, high: more("high").and_then(num).map(|h| h.clamp(CRAWL, STAND)) };
        Some(Point { auto: v[1] == "auto", id: v[2].into(), seed: v[3].parse().ok()?, stand, torch: v[9] == "1", when: v[10].parse().ok()?, safe: more("safe") != Some("0") }) }
    pub fn said(&self, now: u64, name: &str) -> String { let s = now.saturating_sub(self.when); let ago = if s < 90 { "just now".into() } else if s < 5400 { format!("{} min ago", (s + 30) / 60) } else if s < 129600 { format!("{} h ago", (s + 1800) / 3600) } else { format!("{} days ago", (s + 43200) / 86400) }; format!("{}   {name}, {ago}", if self.auto { "by itself" } else { "yours" }) }
    pub fn goal(&self, care: Care) -> Goal { Goal { stand: Some(self.stand), care, name: if care == Care::Safe { "Back at a safe checkpoint" } else { "Back at the checkpoint" }.into(), torch: Some(self.torch) } }
}
pub fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
/// what is still to be written; whoever ends the program waits for it
#[derive(Clone, Default)] pub struct Owed(Arc<(Mutex<u32>, Condvar)>);
impl Owed { fn more(&self) { *self.0.0.lock().unwrap() += 1; } fn less(&self) { *self.0.0.lock().unwrap() -= 1; self.0.1.notify_all(); } /// a disk that never answers holds nobody longer than this
    pub fn wait(&self) { let _ = self.0.1.wait_timeout_while(self.0.0.lock().unwrap(), Duration::from_secs(4), |n| *n > 0); } }
/// was it one that he set, and did it reach the disk
pub type Word = (bool, Result<(), String>);
/// Written by a thread of its own, for a disk may be slow; by one only, so that they come in order. It says when each is truly there
struct Pen { to: mpsc::Sender<(bool, String)>, back: mpsc::Receiver<Word>, owed: Owed }
impl Pen {
    /// strange: something in the file was not understood
    fn new(f: PathBuf, mut strange: bool) -> Pen { let (to, rx) = mpsc::channel::<(bool, String)>(); let (tx, back) = mpsc::channel(); let owed = Owed::default(); let o = owed.clone(); std::thread::spawn(move || for (own, text) in rx { let r = write(&f, &text, &mut strange).map_err(|e| e.to_string()); let _ = tx.send((own, r)); o.less(); }); Pen { to, back, owed } }
}
/// the last line tells how many there are: only so does one know a whole file from the beginning of one
fn whole(text: &str) -> bool { let mut l = text.lines().rev(); l.next().is_some_and(|e| e == end(l.count())) }
fn end(n: usize) -> String { format!("# {n} in all") }
/// Whole, down to the disk, and only then put in its place: a crash at any moment leaves the old file or the new one. What was not understood is laid aside first, and if that cannot be done nothing is written over it
fn write(f: &Path, text: &str, strange: &mut bool) -> io::Result<()> {
    if *strange { let to = (1..).map(|n| f.with_extension(format!("old{n}.txt"))).find(|p| !p.exists()).unwrap(); match std::fs::copy(f, to) { Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e), _ => *strange = false } }
    let t = f.with_extension("new"); { let mut o = std::fs::File::create(&t)?; o.write_all(text.as_bytes())?; o.sync_all()?; }
    /* a virus scanner or an editor may have its hand on it for a moment */ let mut n = 0; loop { match std::fs::rename(&t, f) { Err(e) if n >= 6 => return Err(e), Err(_) => { n += 1; std::thread::sleep(Duration::from_millis(60 * n)); } Ok(()) => return Ok(()) } }
}
/// What is there, and whether there is anything that was not understood. Bytes and not text: one bad letter costs its line, not the whole. A whole file that never got its place (see `write`) is the newer one
fn load(f: &Path) -> (Vec<Point>, bool) { let read = |t: &str| t.lines().filter_map(Point::read).collect::<Vec<_>>(); let (v, strange) = match std::fs::read(f) { Ok(b) => { let t = String::from_utf8_lossy(&b); (read(&t), t.lines().any(|l| !l.trim().is_empty() && !l.starts_with('#') && Point::read(l).is_none())) } Err(e) => (vec![], e.kind() != io::ErrorKind::NotFound) }; match std::fs::read_to_string(f.with_extension("new")) { Ok(t) if whole(&t) => (read(&t), strange), _ => (v, strange) } }
#[derive(Default)] pub struct Saves { v: Vec<Point>, /// none in most tests
    pen: Option<Pen> }
impl Saves {
    pub fn open() -> Saves { std::env::current_exe().map_or(Saves::default(), |p| Saves::at(p.with_file_name("Lossy 2 checkpoints.txt"))) }
    fn at(f: PathBuf) -> Saves { let (v, strange) = load(&f); Saves { v, pen: Some(Pen::new(f, strange)) } }
    /// the game's own never crowd: one that comes to lie where one was takes its place, so the six it keeps are six places
    pub fn add(&mut self, p: Point) { let own = !p.auto; if p.auto { self.v.retain(|q| !(q.auto && q.id == p.id && q.seed == p.seed && q.stand.feet.distance(p.stand.feet) < 3.0)); } self.v.push(p); while self.v.iter().filter(|q| q.auto).count() > AUTO { let i = self.v.iter().position(|q| q.auto).unwrap(); self.v.remove(i); }
        if let Some(q) = &self.pen { let text: String = self.v.iter().map(|p| p.line() + "\n").collect::<String>() + &end(self.v.len()) + "\n"; q.owed.more(); if q.to.send((own, text)).is_err() { q.owed.less(); } } }
    /// has one been written since this was asked last?
    pub fn heard(&self) -> Option<Word> { self.pen.as_ref()?.back.try_recv().ok() }
    pub fn owed(&self) -> Owed { self.pen.as_ref().map(|p| p.owed.clone()).unwrap_or_default() }
    /// newest first
    pub fn all(&self) -> Vec<Point> { self.v.iter().rev().cloned().collect() }
    /// where one may be put who cannot stay: the start, then the checkpoints of this world from the oldest to the newest. The best is the last (stay.rs takes from the end). `not`: the one that was just tried
    pub fn ways(&self, id: &str, seed: u32, not: Option<&Point>) -> Vec<Goal> { std::iter::once(Goal::start()).chain(self.v.iter().filter(|p| p.id == id && p.seed == seed && p.safe && Some(*p) != not).map(|p| p.goal(Care::Safe))).collect() }
}
/// Is it time for the game to set one? Only where one has stood or walked on safe ground for a while, breathes, and does not struggle to get out: never into a trap. The first soon after arriving, then not before a minute and 12 m are gone
#[derive(Default)] pub struct Due { since: f32, safe: f32, last: Option<Vec3> }
impl Due {
    pub fn step(&mut self, feet: Vec3, safe: bool, dt: f32) -> bool { self.since += dt; self.safe = if safe { self.safe + dt } else { 0.0 }; self.safe > 2.5 && self.last.is_none_or(|l| self.since > 60.0 && l.distance(feet) > 12.0) }
    /// one has been set, by whomever
    pub fn set(&mut self, feet: Vec3) { self.last = Some(feet); self.since = 0.0; }
    pub fn calm(&mut self) { self.safe = 0.0; }
}
#[cfg(test)] mod tests { use super::*;
    fn at(x: f32, auto: bool, when: u64) -> Point { Point { auto, id: "caves".into(), seed: 7, stand: Stand { feet: vec3(x, -2.5, 3.25), turn: Quat::IDENTITY, yaw: 1.5, pitch: -0.25, high: Some(0.75) }, torch: true, when, safe: true } }
    /// a folder of its own under the computer's temporary ones: never beside the game
    fn folder(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("lossy2-saves-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn wait(s: &Saves) -> Word { s.owed().wait(); s.heard().expect("no word from the pen") }
    #[test] fn kept_and_read() { let p = at(-842.125, false, 1_800_000_000); assert_eq!(Point::read(&p.line()), Some(p.clone())); assert_eq!(Point::read(&(p.line() + " helmet lamp=2")), Some(p.clone())); let mut w = p; w.stand.turn = Quat::from_rotation_x(1.2); w.safe = false; w.seed = 4_294_967_295; let r = Point::read(&w.line()).unwrap(); assert!(r.stand.turn.dot(w.stand.turn) > 0.99999 && !r.safe && r.seed == w.seed); assert!(Point::read("1 own caves 7 1.0").is_none() && Point::read("1 own caves 7 NaN 1 1 1 1 1 5").is_none());
        /* as the first version wrote it */ let old = Point::read("1 own caves 7 12.500 -3.000 4.000 1.5000 -0.2500 1 1800000000").unwrap(); assert!(old.stand == Stand { feet: vec3(12.5, -3.0, 4.0), turn: Quat::IDENTITY, yaw: 1.5, pitch: -0.25, high: None } && old.safe && !old.auto); /* and what the first version reads of ours: eleven words in the old order */ assert!(at(12.5, false, 5).line().starts_with("1 own caves 7 12.500 -2.500 3.250 1.5000 -0.2500 1 5 ")); }
    #[test] fn whose_they_are() { let mut s = Saves::default(); for i in 0..90 { s.add(at(i as f32, false, i)); } for i in 0..20 { s.add(at(i as f32 * 5.0, true, 100 + i)); } assert_eq!(s.all().len(), AUTO + 90, "his own are not pushed out"); /* one stands about, or wakes at the same place again and again */ for i in 0..20 { s.add(at(95.0 + (i % 3) as f32 * 0.5, true, 200 + i)); } let v: Vec<f32> = s.all().iter().filter(|p| p.auto).map(|p| p.stand.feet.x).collect(); assert!(v.len() == AUTO && v[1] == 90.0, "{v:?}"); }
    #[test] fn ways_back() { let mut s = Saves::default(); s.add(at(1.0, false, 1)); s.add(at(20.0, true, 2)); s.add(Point { safe: false, ..at(30.0, false, 3) }); s.add(Point { seed: 8, ..at(40.0, false, 4) }); let x = |v: Vec<Goal>| v.iter().map(|g| g.stand.map(|s| s.feet.x)).collect::<Vec<_>>(); assert_eq!(x(s.ways("caves", 7, None)), [None, Some(1.0), Some(20.0)]); assert_eq!(x(s.ways("caves", 7, Some(&at(20.0, true, 2)))), [None, Some(1.0)]); assert_eq!(x(s.ways("lot", 7, None)), [None]); }
    #[test] fn sets_them_in_time() { let mut s = Due::default(); let dt = 1.0 / 60.0; let mut n = vec![]; for i in 0..60 * 300 { let p = vec3(i as f32 * dt * 1.4, 0.0, 0.0); if s.step(p, i % 1800 > 300, dt) { s.set(p); n.push(i as f32 * dt); } } assert!(n.len() == 5 && n[0] < 9.0, "{n:?}"); let mut s = Due::default(); for _ in 0..6000 { assert!(!s.step(Vec3::ZERO, false, dt)); } }
    #[test] fn reaches_the_disk() { let d = folder("disk"); let f = d.join("points.txt"); let mut s = Saves::at(f.clone()); for i in 0..30 { s.add(at(i as f32, false, i)); } s.owed().wait(); assert_eq!(Saves::at(f.clone()).v, s.v); for _ in 0..30 { assert_eq!(s.heard(), Some((true, Ok(())))); } assert!(s.heard().is_none() && !f.with_extension("new").exists());
        /* its place is taken by something that cannot be replaced: he is told, and the next start finds it all the same */ let g = d.join("held.txt"); std::fs::create_dir_all(g.join("x")).unwrap(); let mut s = Saves { v: vec![], pen: Some(Pen::new(g.clone(), false)) }; s.add(at(3.0, false, 3)); assert!(wait(&s).1.is_err()); assert_eq!(load(&g).0, s.v); /* but not if it was cut off in the middle */ let t = std::fs::read_to_string(g.with_extension("new")).unwrap(); std::fs::write(g.with_extension("new"), &t[..t.len() - 4]).unwrap(); assert!(load(&g).0.is_empty()); let _ = std::fs::remove_dir_all(d); }
    /// a letter that is none, and a line from a version to come: the rest is read, and nothing is lost when it is written again
    #[test] fn strange_files() { let d = folder("strange"); let f = d.join("points.txt"); let mut b = (at(1.0, false, 1).line() + "\n1 own ca").into_bytes(); b.extend([0xff, 0xfe]); b.extend(b" broken\n2 something new\n"); b.extend((at(2.0, false, 2).line() + "\n").bytes()); std::fs::write(&f, &b).unwrap(); let mut s = Saves::at(f.clone()); assert_eq!(s.v.len(), 2); s.add(at(3.0, false, 3)); assert_eq!(wait(&s), (true, Ok(()))); s.add(at(4.0, false, 4)); assert!(wait(&s).1.is_ok()); assert_eq!(std::fs::read(f.with_extension("old1.txt")).unwrap(), b); assert!(!f.with_extension("old2.txt").exists()); assert_eq!(load(&f), (s.v.clone(), false));
        /* there, but it cannot be read: nothing is written over it */ let g = d.join("shut.txt"); std::fs::create_dir(&g).unwrap(); let mut s = Saves::at(g.clone()); s.add(at(1.0, false, 1)); assert!(wait(&s).1.is_err() && g.is_dir() && !g.with_extension("new").exists()); let _ = std::fs::remove_dir_all(d); }
}
