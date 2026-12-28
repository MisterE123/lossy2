//! The way somebody goes, written down while they go it (F3, or without hands), so that it can be gone again (ROUTE). What is written is only ever added to, by a thread of its own that takes the steps in their order: an hour costs no more a minute than the first one did, and nothing is let go because a disk is busy. What could not be written stays and is tried again. The last steps are written when the recording stops, however it stops: whoever ends the program waits for them (`settled`).
use std::{fs::File, io::{self, Seek, Write}, path::{Path, PathBuf}, sync::{mpsc, Condvar, Mutex}, time::{Duration, Instant}};
/// seconds, feet (3), yaw, pitch, height (he stoops, crawls), speed (3: how hard he falls into water), torch, switch pulled
pub type Step = [f32; 12];
/// so many steps are written together, or as many as came in five seconds; after so long what failed is tried again, and so often when nothing more is to come
const BATCH: usize = 25; const LATER: Duration = Duration::from_millis(1000); const LAST: usize = 5;
/// recordings that are not yet all on the disk
static OPEN: (Mutex<u32>, Condvar) = (Mutex::new(0), Condvar::new());
/// True: every recording that has ended is on the disk. Waits two seconds at most
pub fn settled() -> bool { OPEN.1.wait_timeout_while(OPEN.0.lock().unwrap(), Duration::from_secs(2), |n| *n > 0).is_ok_and(|r| *r.0 == 0) }
/// a recording that goes on; let go of, it ends
pub struct Recorder { tx: mpsc::Sender<Step>, last: f32 }
struct Paper { dir: PathBuf, /// without hands always the same file, else the next free number
    one: bool, head: String, to: Option<File>, good: u64, /// the last batch did not get there whole
    torn: bool }
impl Paper {
    fn add(&mut self, v: &[Step]) -> io::Result<()> { if self.to.is_none() { let f = if self.one { File::create(self.dir.join("Lossy 2 path.txt"))? } else { let mut n = 1; loop { match File::options().write(true).create_new(true).open(self.dir.join(format!("Lossy 2 walk {n}.txt"))) { Ok(f) => break f, Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1, Err(e) => return Err(e) } } }; self.to = Some(f); self.good = 0; }
        let f = self.to.as_mut().unwrap(); let mut t = if self.good == 0 { self.head.clone() } else { String::new() }; for w in v { t += &(w.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(" ") + "\n"); } if self.torn { /* half a batch that got there is written over */ f.set_len(self.good)?; f.seek(io::SeekFrom::Start(self.good))?; } self.torn = true; f.write_all(t.as_bytes())?; f.flush()?; self.torn = false; self.good += t.len() as u64; Ok(()) }
}
impl Recorder {
    pub fn new(dir: &Path, one: bool, head: String) -> Recorder { let (tx, rx) = mpsc::channel::<Step>(); *OPEN.0.lock().unwrap() += 1; let mut p = Paper { dir: dir.into(), one, head, to: None, good: 0, torn: false };
        std::thread::spawn(move || { let (mut v, mut said, mut since) = (vec![], false, Instant::now()); let mut left = LAST; loop { let over = match rx.recv_timeout(LATER) { Ok(s) => { v.push(s); v.extend(rx.try_iter()); false } Err(mpsc::RecvTimeoutError::Timeout) => false, Err(_) => true }; if over && v.is_empty() { break; } if !over && (v.len() < BATCH && since.elapsed().as_secs() < 5 || v.is_empty()) { continue; } since = Instant::now(); match p.add(&v) { Ok(()) => { v.clear(); left = LAST; } Err(e) => { if !said { eprintln!("the way could not be written, and is tried again: {e}"); said = true; } if over { left -= 1; if left == 0 { break; } std::thread::sleep(LATER / 5); } } } } *OPEN.0.lock().unwrap() -= 1; OPEN.1.notify_all(); });
        Recorder { tx, last: -1.0 } }
    /// is it time for the next step? Five a second
    pub fn due(&self, t: f32) -> bool { t - self.last >= 0.2 }
    pub fn step(&mut self, s: Step) { self.last = s[0]; let _ = self.tx.send(s); }
}
/// what such a file says
pub fn read(t: &str) -> Vec<Step> { t.lines().filter(|l| !l.starts_with('#')).filter_map(|l| { let mut v = l.split_whitespace().map(|v| v.parse().ok()).collect::<Option<Vec<f32>>>()?; if v.len() == 6 { v.extend([crate::play::STAND, 0.0, 0.0, 0.0, 1.0, 0.0]); } v.try_into().ok() }).collect() }
#[cfg(test)] mod tests { use super::*;
    fn at(i: usize) -> Step { let mut s = [0.5; 12]; s[0] = i as f32 * 0.25; s[1] = i as f32; s }
    /// Three steps and off, as when F3 is pressed twice; an hour of them; a folder that is not there until later. All in their order, none twice. (One test, for `settled` counts all recordings)
    #[test] fn every_step_is_kept() { let d = std::env::temp_dir().join(format!("lossy2-way-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); let rec = |dir: &Path, one: bool, n: usize| { let mut r = Recorder::new(dir, one, "# caves seed 7\n".into()); for i in 0..n { assert!(r.due(at(i)[0])); r.step(at(i)); } }; /* a busy machine may take longer than anybody waits at the end of the game */ let settled = || (0..15).any(|_| settled()); let there = |p: PathBuf| { let t = std::fs::read_to_string(p).unwrap(); assert!(t.starts_with("# caves seed 7\n")); read(&t) };
        rec(&d, false, 3); assert!(settled()); assert_eq!(there(d.join("Lossy 2 walk 1.txt")), [at(0), at(1), at(2)]); rec(&d, false, 18000); assert!(settled()); let v = there(d.join("Lossy 2 walk 2.txt")); assert!(v.len() == 18000 && v.iter().enumerate().all(|(i, s)| *s == at(i))); rec(&d, true, 40); assert!(settled()); rec(&d, true, 2); assert!(settled()); assert_eq!(there(d.join("Lossy 2 path.txt")).len(), 2);
        let e = d.join("later"); let mut r = Recorder::new(&e, false, "# caves seed 7\n".into()); for i in 0..30 { r.step(at(i)); } std::thread::sleep(Duration::from_millis(300)); assert!(!e.exists()); std::fs::create_dir(&e).unwrap(); for i in 30..60 { r.step(at(i)); } drop(r); assert!(settled()); assert!(there(e.join("Lossy 2 walk 1.txt")) == (0..60).map(at).collect::<Vec<_>>()); let _ = std::fs::remove_dir_all(d); }
}
