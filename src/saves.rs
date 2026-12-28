//! Checkpoints: those one sets on purpose (F5) and those the game sets by itself, on safe ground every so often. F9 lists them. They lie in "Lossy 2 checkpoints.txt" beside the program, one to a line, the newest last.
//! That file has one owner at a time: the thread `keep` of the copy of the game that holds the lock beside it. A second copy waits until the first has written its last and is gone, and only then reads. Nobody else touches the files; the game itself only has a list to look at (`Saves`).
//! What there is, is always everything that can be read and trusted in any of the files together (`gather`): checkpoints are only ever added, so of two generations none is wrong, one only knows less. A new generation is written into a spare file of which nothing is needed any more, read again, and only then put in the place of the old: a crash at any moment, and a second one while the first is made good, leaves a whole one.
use crate::{play::{CRAWL, STAND}, stay::{Care, Goal, Stand}};
use std::{collections::VecDeque, fs::File, io::{self, Write}, path::{Path, PathBuf}, sync::{mpsc, Arc, Condvar, Mutex}, time::{Duration, Instant}};
use glam::*;
#[derive(Clone, Debug, PartialEq)] pub struct Point { /// set by the game itself
    pub auto: bool, pub id: String, pub seed: u32, pub stand: Stand, pub torch: bool, /// seconds since 1970
    pub when: u64, /// worth trying when the air has run out. One set by hand may well hang in a shaft or lie under water: it stays in the list, but nobody is woken there. Old files do not say: then it is tried
    pub safe: bool }
/// how many of its own the game keeps. Those set by hand are his: they all stay
const AUTO: usize = 6;
/// a number that is another one if anything in the line is (FNV)
fn sum(l: &str) -> u32 { l.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) }
impl Point {
    fn words(&self) -> String { let s = &self.stand; let q = s.turn; format!("1 {} {} {} {:.3} {:.3} {:.3} {:.4} {:.4} {} {}{} turn={:.6},{:.6},{:.6},{:.6} safe={}", if self.auto { "auto" } else { "own" }, self.id, self.seed, s.feet.x, s.feet.y, s.feet.z, s.yaw, s.pitch, self.torch as u8, self.when, s.high.map_or(String::new(), |h| format!(" high={h:.3}")), q.x, q.y, q.z, q.w, self.safe as u8) }
    fn line(&self) -> String { let w = self.words(); format!("{w} sum={:08x}", sum(&w)) }
    /// the first eleven words are what there was at first; what came later, or will, stands behind them as name=value, and a version that does not know a name passes over it. `sum` speaks for all that stands before it: a line in which a digit has gone wrong is no checkpoint. Old lines have none
    fn read(l: &str) -> Option<Point> { let l = l.trim(); if let Some((w, s)) = l.split_once(" sum=") { if s.split_whitespace().next() != Some(&format!("{:08x}", sum(w))) { return None; } }
        let v: Vec<&str> = l.split_whitespace().collect(); if v.len() < 11 || v[0] != "1" { return None; } let num = |t: &str| t.parse::<f32>().ok().filter(|x| x.is_finite()); let f = |i: usize| num(v[i]); let more = |k: &str| v[11..].iter().find_map(|w| w.split_once('=').filter(|w| w.0 == k).map(|w| w.1));
        let turn = more("turn").and_then(|t| { let q: Vec<f32> = t.split(',').filter_map(num).collect(); let q = Quat::from_array(q.try_into().ok()?); (q.length() > 0.9 && q.length() < 1.1).then(|| q.normalize()) }).unwrap_or(Quat::IDENTITY); let stand = Stand { feet: vec3(f(4)?, f(5)?, f(6)?), turn, yaw: f(7)?, pitch: f(8)?, high: more("high").and_then(num).map(|h| h.clamp(CRAWL, STAND)) };
        Some(Point { auto: v[1] == "auto", id: v[2].into(), seed: v[3].parse().ok()?, stand, torch: v[9] == "1", when: v[10].parse().ok()?, safe: more("safe") != Some("0") }) }
    /// the same one, though it has been written down and read again, which rounds it?
    fn same(&self, o: &Point) -> bool { self.auto == o.auto && self.when == o.when && self.seed == o.seed && self.id == o.id && self.stand.feet.distance(o.stand.feet) < 0.02 }
    pub fn said(&self, now: u64, name: &str) -> String { let s = now.saturating_sub(self.when); let ago = if s < 90 { "just now".into() } else if s < 5400 { format!("{} min ago", (s + 30) / 60) } else if s < 129600 { format!("{} h ago", (s + 1800) / 3600) } else { format!("{} days ago", (s + 43200) / 86400) }; format!("{}   {name}, {ago}", if self.auto { "by itself" } else { "yours" }) }
    pub fn goal(&self, care: Care) -> Goal { Goal { stand: Some(self.stand), care, name: if care == Care::Safe { "Back at a safe checkpoint" } else { "Back at the checkpoint" }.into(), torch: Some(self.torch) } }
}
pub fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
/// The rule of the list. The game's own never crowd: one that comes to lie where one was takes its place, so the six it keeps are six places
fn place(v: &mut Vec<Point>, p: Point) { if v.iter().any(|q| q.same(&p)) { return; } if p.auto { v.retain(|q| !(q.auto && q.id == p.id && q.seed == p.seed && q.stand.feet.distance(p.stand.feet) < 3.0)); } v.push(p); while v.iter().filter(|q| q.auto).count() > AUTO { let i = v.iter().position(|q| q.auto).unwrap(); v.remove(i); } }
/// what is still to be written; whoever ends the program waits for it
#[derive(Clone, Default)] pub struct Owed(Arc<(Mutex<u32>, Condvar)>);
impl Owed { fn more(&self) { *self.0.0.lock().unwrap() += 1; } fn less(&self, n: u32) { *self.0.0.lock().unwrap() -= n; self.0.1.notify_all(); } /// a disk that never answers holds nobody longer than this
    pub fn wait(&self) { let _ = self.0.1.wait_timeout_while(self.0.0.lock().unwrap(), Duration::from_secs(4), |n| *n > 0); } }

// ---- the files
/// the last line tells how many there are: only so does one know a whole file from the beginning of one
fn whole(text: &str) -> bool { let mut l = text.lines().rev(); l.next().is_some_and(|e| e == end(l.count())) }
fn end(n: usize) -> String { format!("# {n} in all") }
/// where the next generation is written before it takes its place. Versions before this one know the first of them only. One is enough, unless the file itself cannot be replaced; the others are for that
const SPARE: [&str; 3] = ["new", "part", "rest"];
fn spare(f: &Path, i: usize) -> PathBuf { f.with_extension(SPARE[i]) }
/// what lies in one file: the checkpoints that can be trusted; how many lines are not understood; the bytes themselves; it is there, but cannot be read
#[derive(Default)] struct Leaf { v: Vec<Point>, strange: usize, raw: Vec<u8>, shut: bool }
/// Bytes and not text: one bad letter costs its line, not the whole. A spare file may have been cut off in the middle of a number: there a line counts only if its sum is right, or if the end of the file is there; and what was cut off was never said to be set
fn leaf(p: &Path, spare: bool) -> Leaf { let raw = match std::fs::read(p) { Ok(b) => b, Err(e) => return Leaf { shut: e.kind() != io::ErrorKind::NotFound, ..Default::default() } }; let t = String::from_utf8_lossy(&raw); let t = t.trim_start_matches('\u{feff}'); let sound = !spare || whole(t); let mut o = Leaf::default(); for l in t.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) { match Point::read(l) { Some(q) if sound || l.contains(" sum=") => o.v.push(q), _ => o.strange += sound as usize } } o.raw = raw; o }
/// the file itself, then the spare ones
fn leaves(f: &Path) -> Vec<Leaf> { std::iter::once(leaf(f, false)).chain((0..SPARE.len()).map(|i| leaf(&spare(f, i), true))).collect() }
/// Everything that is known, from wherever. The first list keeps its order; if another knows more, all go by their time
fn gather<'a>(lists: impl Iterator<Item = &'a Vec<Point>>) -> Vec<Point> { let mut v: Vec<Point> = vec![]; let mut more = false; for (i, l) in lists.enumerate() { for p in l { if !v.iter().any(|q| q.same(p)) { more |= i > 0; v.push(p.clone()); } } } if more { v.sort_by_key(|p| p.when); } let mut o = vec![]; for p in v { place(&mut o, p); } o }
// for the tests: after so many steps the power is gone, in the middle of whatever was being done
#[cfg(test)] thread_local! { static POWER: std::cell::Cell<u32> = const { std::cell::Cell::new(u32::MAX) }; }
#[cfg(test)] fn step() -> io::Result<()> { POWER.with(|p| if p.get() == 0 { Err(io::Error::other("no power")) } else { p.set(p.get() - 1); Ok(()) }) }
#[cfg(not(test))] fn step() -> io::Result<()> { Ok(()) }
/// down to the disk, and read again: a file that has not become what it should be is none
fn put(p: &Path, b: &[u8]) -> io::Result<()> { step()?; { let mut o = File::create(p)?; step()?; let (a, z) = b.split_at(b.len() / 2); o.write_all(a)?; step()?; o.write_all(z)?; if !cfg!(test) { o.sync_all()?; } } step()?; if std::fs::read(p)? == b { Ok(()) } else { Err(io::Error::other("the disk gives back something else than was written")) } }
/// what was not understood is laid aside before anything is written over it: "Lossy 2 checkpoints.old1.txt", 2 and so on, once
fn aside(f: &Path, raw: &[u8]) -> io::Result<()> { for n in 1.. { let p = f.with_extension(format!("old{n}.txt")); match std::fs::read(&p) { Ok(b) if b == raw => return Ok(()), Ok(_) => {} Err(e) if e.kind() == io::ErrorKind::NotFound => return put(&p, raw), Err(_) => {} } } unreachable!() }
/// Writes the next generation: all that lies there, all that is known, and what is new. It goes into a spare file without which nothing would be missing; so whatever happens there is another place, whole, for everything that was ever said to be set. From then on it is safe. That it also takes the place of the file is for the eye, for older versions, and to have the spare ones free again: if somebody has his hand on the file it is done the next time
fn write(f: &Path, known: &mut Vec<Point>, new: &[Point]) -> io::Result<()> {
    let old = leaves(f); *known = gather(old.iter().map(|l| &l.v).chain([&*known])); for p in new { place(known, p.clone()); }
    for l in old.iter().filter(|l| l.strange > 0) { aside(f, &l.raw)?; }
    let all = gather(old.iter().map(|l| &l.v)); let free = |i: usize| !old[i + 1].shut && { let v = gather(old.iter().enumerate().filter(|(k, _)| *k != i + 1).map(|(_, l)| &l.v)); all.iter().all(|p| v.iter().any(|q| q.same(p))) }; let Some(i) = (0..SPARE.len()).find(|i| free(*i)) else { return Err(io::Error::other("no spare file is free")) };
    let text: String = known.iter().map(|p| p.line() + "\n").collect::<String>() + &end(known.len()) + "\n"; let t = spare(f, i); put(&t, text.as_bytes())?;
    if old[0].shut { return Ok(()); } /* a virus scanner or an editor may have its hand on it for a moment */ let mut n = 0; while let Err(_) = step().and_then(|_| std::fs::rename(&t, f)) { if n >= 6 { return Ok(()); } n += 1; std::thread::sleep(Duration::from_millis(if cfg!(test) { 1 } else { 60 * n })); }
    /* the others know less */ for k in (0..SPARE.len()).filter(|k| *k != i) { if step().is_ok() { let _ = std::fs::remove_file(spare(f, k)); } } Ok(())
}
/// The right to touch the files. It ends with the program, however that ends. None: another copy has it. A disk that knows no locks: then without
fn hold(f: &Path) -> Option<Option<File>> { let Ok(l) = File::options().create(true).truncate(false).write(true).open(f.with_extension("lock")) else { return Some(None) }; match l.try_lock() { Ok(()) => Some(Some(l)), Err(std::fs::TryLockError::WouldBlock) => None, Err(_) => Some(None) } }

// ---- who writes
/// what the keeper says
#[derive(Debug, PartialEq)] pub enum Word { /// the files are read; so many lines in them were not understood
    Read(usize), /// what was set is on the disk, or why not; was one of them set by hand?
    Written(bool, Result<(), String>) }
/// all there is, up to which of those that were sent, and what has happened
struct Note { v: Vec<Point>, upto: u64, word: Word }
/// how long one who sets a checkpoint waits for another copy to be done, before he is told
const PATIENCE: Duration = Duration::from_secs(8);
/// The one who writes: a thread of its own, for a disk may be slow, and one only, so that they come in order. First the right to the files, then what lies there, then whatever comes. What could not be written stays with it and is tried again
fn keep(f: PathBuf, rx: mpsc::Receiver<Point>, tx: mpsc::Sender<Note>, owed: Owed, patience: Duration) {
    let (mut held, mut known, mut due) = (None, vec![], Vec::<Point>::new()); /* so many have come; so many of them wait for a word; since when; there is nobody left who could send any */ let (mut n, mut open, mut since, mut gone) = (0u64, 0u32, Instant::now(), false);
    loop {
        if held.is_none() { held = hold(&f); if held.is_some() { let l = leaves(&f); known = gather(l.iter().map(|l| &l.v)); let mut v = known.clone(); for p in &due { place(&mut v, p.clone()); } let _ = tx.send(Note { v, upto: n, word: Word::Read(l.iter().map(|l| l.strange).sum::<usize>() + l[0].shut as usize) }); } }
        if !due.is_empty() { let r = if held.is_some() { Some(write(&f, &mut known, &due)) } else { (since.elapsed() > patience).then(|| Err(io::Error::other("another copy of the game has them"))) }; if let Some(r) = r { let own = due.iter().any(|p| !p.auto); let good = r.is_ok(); let mut v = known.clone(); for p in &due { place(&mut v, p.clone()); } /* that it still does not go is said once */ if good || open > 0 { let _ = tx.send(Note { v, upto: n, word: Word::Written(own, r.map_err(|e| e.to_string())) }); } if good { due.clear(); } owed.less(std::mem::take(&mut open)); } }
        if gone && open == 0 { return; }
        let rest = Duration::from_millis(if held.is_none() { 50 } else { 3000 }); let came = if held.is_some() && due.is_empty() { rx.recv().ok() } else if gone { std::thread::sleep(rest); None } else { match rx.recv_timeout(rest) { Err(mpsc::RecvTimeoutError::Timeout) => continue, r => r.ok() } };
        if came.is_none() { gone = true; } if due.is_empty() { since = Instant::now(); } for p in came.into_iter().chain(rx.try_iter()) { due.push(p); n += 1; open += 1; }
    }
}
struct Keeper { to: mpsc::Sender<Point>, back: mpsc::Receiver<Note>, owed: Owed }
/// the list as the game sees it: what the keeper told last, and what has been sent to it since
#[derive(Default)] pub struct Saves { v: Vec<Point>, sent: VecDeque<(u64, Point)>, n: u64, read: bool, /// none in most tests
    keeper: Option<Keeper> }
impl Saves {
    pub fn open() -> Saves { std::env::current_exe().map_or(Saves::default(), |p| Saves::at(p.with_file_name("Lossy 2 checkpoints.txt"), PATIENCE)) }
    fn at(f: PathBuf, patience: Duration) -> Saves { let (to, rx) = mpsc::channel(); let (tx, back) = mpsc::channel(); let owed = Owed::default(); let o = owed.clone(); std::thread::spawn(move || keep(f, rx, tx, o, patience)); Saves { keeper: Some(Keeper { to, back, owed }), ..Default::default() } }
    pub fn add(&mut self, p: Point) { place(&mut self.v, p.clone()); if let Some(k) = &self.keeper { self.n += 1; self.sent.push_back((self.n, p.clone())); k.owed.more(); if k.to.send(p).is_err() { k.owed.less(1); } } }
    /// has anything happened since this was asked last?
    pub fn heard(&mut self) -> Option<Word> { let n = self.keeper.as_ref()?.back.try_recv().ok()?; while self.sent.front().is_some_and(|s| s.0 <= n.upto) { self.sent.pop_front(); } self.v = n.v; for (_, p) in &self.sent { place(&mut self.v, p.clone()); } self.read |= matches!(n.word, Word::Read(_)); Some(n.word) }
    /// another copy of the game still has the files: nobody knows yet what is in them
    pub fn waits(&self) -> bool { self.keeper.is_some() && !self.read }
    pub fn owed(&self) -> Owed { self.keeper.as_ref().map(|k| k.owed.clone()).unwrap_or_default() }
    /// newest first
    pub fn all(&self) -> Vec<Point> { self.v.iter().rev().cloned().collect() }
    /// where one may be put who cannot stay: the start, then the checkpoints of this world from the oldest to the newest. The best is the last (stay.rs takes from the end). `not`: the one that was just tried
    pub fn ways(&self, id: &str, seed: u32, not: Option<&Point>) -> Vec<Goal> { std::iter::once(Goal::start()).chain(self.v.iter().filter(|p| p.id == id && p.seed == seed && p.safe && !not.is_some_and(|n| n.same(p))).map(|p| p.goal(Care::Safe))).collect() }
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
    fn open(f: &Path) -> Saves { let mut s = Saves::at(f.into(), Duration::from_secs(20)); assert_eq!(told(&mut s), Word::Read(0)); s }
    /// the next word of the keeper
    fn told(s: &mut Saves) -> Word { let t = Instant::now(); loop { if let Some(w) = s.heard() { return w; } assert!(t.elapsed().as_secs() < 20, "no word from the keeper"); std::thread::sleep(Duration::from_millis(2)); } }
    fn xs(v: &[Point]) -> Vec<f32> { v.iter().map(|p| p.stand.feet.x).collect() }
    fn lies(f: &Path) -> Vec<Point> { gather(leaves(f).iter().map(|l| &l.v)) }
    const SET: Word = Word::Written(true, Ok(()));
    #[test] fn kept_and_read() { let p = at(-842.125, false, 1_800_000_000); assert_eq!(Point::read(&p.line()), Some(p.clone())); assert_eq!(Point::read(&(p.line() + " helmet lamp=2")), Some(p.clone())); let mut w = p; w.stand.turn = Quat::from_rotation_x(1.2); w.safe = false; w.seed = 4_294_967_295; let r = Point::read(&w.line()).unwrap(); assert!(r.stand.turn.dot(w.stand.turn) > 0.99999 && !r.safe && r.seed == w.seed); assert!(Point::read("1 own caves 7 1.0").is_none() && Point::read("1 own caves 7 NaN 1 1 1 1 1 5").is_none());
        /* as the first version wrote it */ let old = Point::read("1 own caves 7 12.500 -3.000 4.000 1.5000 -0.2500 1 1800000000").unwrap(); assert!(old.stand == Stand { feet: vec3(12.5, -3.0, 4.0), turn: Quat::IDENTITY, yaw: 1.5, pitch: -0.25, high: None } && old.safe && !old.auto); /* and what the first version reads of ours: eleven words in the old order */ assert!(at(12.5, false, 5).line().starts_with("1 own caves 7 12.500 -2.500 3.250 1.5000 -0.2500 1 5 "));
        /* one digit gone wrong, or the end missing: that is no checkpoint, though it still looks like one */ let l = at(12.5, false, 5).line(); assert!(Point::read(&l).is_some() && Point::read(&l.replace("12.500", "72.500")).is_none()); for n in 0..l.len() { if let Some(p) = Point::read(&l[..n]) { assert!(!l[..n].contains(" sum="), "{n} {p:?}"); } } }
    #[test] fn whose_they_are() { let mut s = Saves::default(); for i in 0..90 { s.add(at(i as f32, false, i)); } for i in 0..20 { s.add(at(i as f32 * 5.0, true, 100 + i)); } assert_eq!(s.all().len(), AUTO + 90, "his own are not pushed out"); /* one stands about, or wakes at the same place again and again */ for i in 0..20 { s.add(at(95.0 + (i % 3) as f32 * 0.5, true, 200 + i)); } let v: Vec<f32> = s.all().iter().filter(|p| p.auto).map(|p| p.stand.feet.x).collect(); assert!(v.len() == AUTO && v[1] == 90.0, "{v:?}"); }
    #[test] fn ways_back() { let mut s = Saves::default(); s.add(at(1.0, false, 1)); s.add(at(20.0, true, 2)); s.add(Point { safe: false, ..at(30.0, false, 3) }); s.add(Point { seed: 8, ..at(40.0, false, 4) }); let x = |v: Vec<Goal>| v.iter().map(|g| g.stand.map(|s| s.feet.x)).collect::<Vec<_>>(); assert_eq!(x(s.ways("caves", 7, None)), [None, Some(1.0), Some(20.0)]); assert_eq!(x(s.ways("caves", 7, Some(&at(20.0, true, 2)))), [None, Some(1.0)]); assert_eq!(x(s.ways("lot", 7, None)), [None]); }
    #[test] fn sets_them_in_time() { let mut s = Due::default(); let dt = 1.0 / 60.0; let mut n = vec![]; for i in 0..60 * 300 { let p = vec3(i as f32 * dt * 1.4, 0.0, 0.0); if s.step(p, i % 1800 > 300, dt) { s.set(p); n.push(i as f32 * dt); } } assert!(n.len() == 5 && n[0] < 9.0, "{n:?}"); let mut s = Due::default(); for _ in 0..6000 { assert!(!s.step(Vec3::ZERO, false, dt)); } }
    #[test] fn reaches_the_disk() { let d = folder("disk"); let f = d.join("points.txt"); let mut s = open(&f); for i in 0..30 { s.add(at(i as f32, false, i)); } s.owed().wait(); let mut n = 0; while let Some(w) = s.heard() { assert_eq!(w, SET); n += 1; } assert!(n > 0 && s.sent.is_empty() && !s.waits()); let v = s.v.clone(); drop(s); assert_eq!(open(&f).v, v); assert!((0..3).all(|i| !spare(&f, i).exists()));
        /* older versions find what they look for: the number of lines at the end, and eleven words in each */ let t = std::fs::read_to_string(&f).unwrap(); assert!(whole(&t) && t.ends_with("# 30 in all\n")); let _ = std::fs::remove_dir_all(d); }
    /// the file cannot be read or replaced, for hours: each checkpoint is on the disk all the same, in the spare files by turns, and never in one only while that is written anew
    #[test] fn its_place_is_taken() { let d = folder("held"); let f = d.join("held.txt"); std::fs::create_dir_all(f.join("x")).unwrap(); let mut s = Saves::at(f.clone(), PATIENCE); assert_eq!(told(&mut s), Word::Read(1)); for i in 0..5 { s.add(at(i as f32, false, i)); assert_eq!(told(&mut s), SET); assert_eq!(xs(&lies(&f)).len(), i as usize + 1); } drop(s); assert!(f.is_dir()); std::fs::remove_dir_all(&f).unwrap(); let mut s = open(&f); assert_eq!(xs(&s.v), [0.0, 1.0, 2.0, 3.0, 4.0]); s.add(at(5.0, false, 5)); assert_eq!(told(&mut s), SET); assert_eq!(leaf(&f, false).v.len(), 6); assert!((0..3).all(|i| !spare(&f, i).exists())); let _ = std::fs::remove_dir_all(d); }
    /// a letter that is none, a wrong digit, and a line from a version to come: the rest is read, he is told, and nothing is lost when it is written again
    #[test] fn strange_files() { let d = folder("strange"); let f = d.join("points.txt"); let mut b = (at(1.0, false, 1).line() + "\n1 own ca").into_bytes(); b.extend([0xff, 0xfe]); b.extend(b" broken\n2 something new\n"); b.extend((at(7.0, false, 2).line().replace("7.000", "9.000") + "\n" + &at(2.0, false, 2).line() + "\n").bytes()); std::fs::write(&f, &b).unwrap(); let mut s = Saves::at(f.clone(), PATIENCE); assert_eq!(told(&mut s), Word::Read(3)); assert_eq!(xs(&s.v), [1.0, 2.0]); for i in 3..5 { s.add(at(i as f32, false, i)); assert_eq!(told(&mut s), SET); } assert_eq!(std::fs::read(f.with_extension("old1.txt")).unwrap(), b); assert!(!f.with_extension("old2.txt").exists()); let l = leaf(&f, false); assert!(xs(&l.v) == [1.0, 2.0, 3.0, 4.0] && l.strange == 0); let _ = std::fs::remove_dir_all(d); }
    /// files of the versions before, also one that an editor has gone over
    #[test] fn old_files() { let d = folder("old"); let f = d.join("points.txt"); let l = |x: f32, n: u64| at(x, false, n).words(); let first = "1 own caves 7 12.500 -3.000 4.000 1.5000 -0.2500 1 1800000000"; std::fs::write(&f, format!("\u{feff}{first}\r\n{}\r\n\r\n# 2 in all", l(3.0, 1_800_000_001))).unwrap(); let mut s = open(&f); assert_eq!(xs(&s.v), [12.5, 3.0]);
        /* a whole spare file of theirs that never got its place is the newer one; one that was cut off says nothing, even where the piece of a line looks like a line */ let t = format!("{first}\n{}\n{}\n# 3 in all\n", l(3.0, 1_800_000_001), l(4.0, 1_800_000_002)); std::fs::write(spare(&f, 0), &t).unwrap(); assert_eq!(xs(&lies(&f)), [12.5, 3.0, 4.0]); std::fs::write(spare(&f, 0), &t[..t.find(" safe").unwrap_or(t.len()) - 3]).unwrap(); assert_eq!(xs(&lies(&f)), [12.5, 3.0]);
        /* an older version, which knows no lock, writes while this one runs: nothing of it is lost */ std::fs::write(&f, format!("{first}\n{}\n# 2 in all\n", l(5.0, 1_800_000_003))).unwrap(); s.add(at(6.0, false, 1_800_000_004)); assert_eq!(told(&mut s), SET); assert_eq!(xs(&leaf(&f, false).v), [12.5, 3.0, 5.0, 6.0]); assert!(leaf(&f, false).strange == 0 && !f.with_extension("old1.txt").exists()); let _ = std::fs::remove_dir_all(d); }
    /// The power goes at every single step of a write, then again at every step of the first write after that, and once more. What was said to be set is always there
    #[test] fn power_cuts() { let most = std::thread::scope(|t| { let hs: Vec<_> = (0..9).map(|a| t.spawn(move || { let d = folder(&format!("power{a}")); let f = d.join("points.txt"); let on = |n: u32| POWER.with(|p| p.set(n)); let mut most = 0;
        for barred in [false, true] { for b in 0..9 { for c in [2, 11] { let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); if barred { /* and here the file cannot be replaced */ std::fs::create_dir_all(f.join("x")).unwrap(); } on(u32::MAX); let mut sure = vec![]; let mut known = vec![]; let set = |known: &mut Vec<Point>, sure: &mut Vec<Point>, x: f32| { let p = at(x, false, x as u64); if write(&f, known, &[p.clone()]).is_ok() { sure.push(p); } }; set(&mut known, &mut sure, 1.0); set(&mut known, &mut sure, 2.0); assert_eq!(sure.len(), 2);
            for (k, n) in [a, b, c].into_iter().enumerate() { on(n); /* a new start knows only what lies there */ let mut known = lies(&f); set(&mut known, &mut sure, 3.0 + k as f32); on(u32::MAX); let v = lies(&f); assert!(sure.iter().all(|p| v.iter().any(|q| q.same(p))), "cut after {a}, {b}, {c}: {:?} of {:?}", xs(&v), xs(&sure)); assert!(v.iter().all(|p| p.stand.feet.x == p.when as f32)); most = most.max(sure.len()); } } } }
        let _ = std::fs::remove_dir_all(d); most })).collect(); hs.into_iter().map(|h| h.join().unwrap()).max().unwrap() }); assert_eq!(most, 5, "eight steps are a whole write"); }
    /// the fault this was made for: a copy sets a checkpoint, a second one starts, and then the game of the second sets one of its own
    #[test] fn two_copies() { let d = folder("two"); let f = d.join("points.txt"); let mut a = open(&f); a.add(at(1.0, false, 1)); assert_eq!(told(&mut a), SET); let mut b = Saves::at(f.clone(), Duration::from_millis(150)); std::thread::sleep(Duration::from_millis(120)); assert!(b.heard().is_none() && b.waits(), "it read the file while the first still had it"); a.add(at(2.0, false, 2));
        /* it does not wait for ever: he is told, and what he set is kept */ b.add(at(3.0, false, 3)); let Word::Written(true, Err(x)) = told(&mut b) else { panic!() }; assert!(x.contains("another copy"), "{x}"); assert_eq!(xs(&b.v), [3.0]); b.add(at(50.0, true, 4)); let t = Instant::now(); b.owed().wait(); assert!(t.elapsed().as_secs() < 2, "the end of the game is not held up by it"); a.add(at(4.0, false, 5)); a.owed().wait(); drop(a);
        /* the first is gone: everything of both, and what was set in the game that runs is the newest */ while b.waits() { let _ = b.heard(); std::thread::sleep(Duration::from_millis(2)); } while told(&mut b) != SET {} assert_eq!(xs(&b.v), [1.0, 2.0, 4.0, 3.0, 50.0]); drop(b); assert_eq!(xs(&open(&f).v), [1.0, 2.0, 4.0, 3.0, 50.0]); let _ = std::fs::remove_dir_all(d); }
}
