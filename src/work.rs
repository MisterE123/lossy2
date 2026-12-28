//! Work of seconds that is done aside, while the pictures go on: above all the plans of the world (`Engine::want_field`). Whoever wants something holds an `Ask`. Let go of before it was answered, it tells the worker, who stops at the next stage of its work. So of many wishes that follow each other quickly (a switch pulled again and again, one place after the other out of the menu) only the last is worked at to the end, and never more than a few at once (`Gate`). A worker that falls over is noticed too: then there is nothing to wait for, and whoever asked asks again (`Patience`).
use std::{sync::{atomic::{AtomicBool, Ordering::SeqCst}, mpsc, Arc, Condvar, Mutex}, time::{Duration, Instant}};
/// so many may work at once; the others wait their turn
pub struct Gate { most: u32, busy: Mutex<u32>, free: Condvar }
impl Gate { pub const fn new(most: u32) -> Gate { Gate { most, busy: Mutex::new(0), free: Condvar::new() } }
    /// None: while it waited nobody wanted it any more
    fn enter(&'static self, go: &Go) -> Option<Inside> { let mut n = self.busy.lock().unwrap(); while *n >= self.most { if !go.on() { return None; } n = self.free.wait_timeout(n, Duration::from_millis(50)).unwrap().0; } if !go.on() { return None; } *n += 1; Some(Inside(self)) } }
struct Inside(&'static Gate);
impl Drop for Inside { fn drop(&mut self) { *self.0.busy.lock().unwrap_or_else(|e| e.into_inner()) -= 1; self.0.free.notify_one(); } }
/// for the one who works: does anybody still want this?
#[derive(Clone)] pub struct Go(Arc<AtomicBool>);
impl Go { pub fn on(&self) -> bool { !self.0.load(SeqCst) } }
pub struct Ask<T> { rx: mpsc::Receiver<T>, off: Arc<AtomicBool>, had: bool }
#[derive(Debug, PartialEq)] pub enum Got<T> { Yet, Here(T), /// nobody works at it any more, and nothing has come
    Gone }
impl<T: Send + 'static> Ask<T> {
    /// `f` looks at `Go` between its stages and gives nothing once it is off
    pub fn new(gate: &'static Gate, f: impl FnOnce(&Go) -> Option<T> + Send + 'static) -> Ask<T> { let (tx, rx) = mpsc::channel(); let off = Arc::new(AtomicBool::new(false)); let go = Go(off.clone()); std::thread::spawn(move || { let Some(_in) = gate.enter(&go) else { return }; if let Some(v) = f(&go) { let _ = tx.send(v); } }); Ask { rx, off, had: false } }
    pub fn look(&mut self) -> Got<T> { match self.rx.try_recv() { Ok(v) => { self.had = true; Got::Here(v) } Err(mpsc::TryRecvError::Empty) => Got::Yet, Err(_) => Got::Gone } }
    /// the same, and waits for it
    pub fn wait(&mut self) -> Got<T> { match self.rx.recv() { Ok(v) => { self.had = true; Got::Here(v) } Err(_) => Got::Gone } }
}
impl<T> Drop for Ask<T> { fn drop(&mut self) { if !self.had { self.off.store(true, SeqCst); } } }
/// what failed is tried again, after a pause that grows from half a second to eight
#[derive(Default)] pub struct Patience { failed: u32, until: Option<Instant> }
impl Patience { pub fn may(&self) -> bool { self.until.is_none_or(|t| Instant::now() >= t) } pub fn good(&mut self) { *self = Self::default(); }
    /// gives the pause
    pub fn bad(&mut self) -> Duration { let d = Duration::from_millis(500 << self.failed.min(4)); self.failed += 1; self.until = Some(Instant::now() + d); d } }
/// What is done ahead, for later: by one thread at a time, and of those that wait only the newest, for the others are of places he is not going to any more
pub struct Ahead(Mutex<(bool, Option<Box<dyn FnOnce() + Send>>)>);
impl Ahead { pub const fn new() -> Ahead { Ahead(Mutex::new((false, None))) } pub fn aside(&'static self, f: impl FnOnce() + Send + 'static) { let mut s = self.0.lock().unwrap(); s.1 = Some(Box::new(f)); if std::mem::replace(&mut s.0, true) { return; } drop(s); std::thread::spawn(move || loop { let f = { let mut s = self.0.lock().unwrap(); let f = s.1.take(); s.0 = f.is_some(); f }; let Some(f) = f else { return }; let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); }); } }
#[cfg(test)] mod tests { use super::*; use std::sync::atomic::AtomicU32;
    fn soon(f: impl Fn() -> bool) -> bool { let t = Instant::now(); while !f() { if t.elapsed().as_secs() > 5 { return false; } std::thread::sleep(Duration::from_millis(1)); } true }
    /// a switch pulled thirty times: never more than two work, those nobody waits for stop at their next stage, and the last one comes
    #[test] fn only_the_last_is_finished() { static G: Gate = Gate::new(2); static NOW: AtomicU32 = AtomicU32::new(0); static MOST: AtomicU32 = AtomicU32::new(0); static LEFT: AtomicU32 = AtomicU32::new(0); let ask = |i: u32| Ask::new(&G, move |go| { MOST.fetch_max(NOW.fetch_add(1, SeqCst) + 1, SeqCst); let t = Instant::now(); /* all but the last would take for ever */ while i < 29 && go.on() { assert!(t.elapsed().as_secs() < 60, "nobody told {i} to stop"); std::thread::sleep(Duration::from_millis(1)); } NOW.fetch_sub(1, SeqCst); if i < 29 { LEFT.fetch_add(1, SeqCst); return None; } Some(i) }); let mut a = ask(0); /* the first is at work before the next is wanted */ assert!(soon(|| MOST.load(SeqCst) > 0)); for i in 1..30 { std::thread::sleep(Duration::from_millis(3)); a = ask(i); } assert_eq!(a.wait(), Got::Here(29)); assert!(soon(|| *G.busy.lock().unwrap() == 0)); assert!((1..=2).contains(&MOST.load(SeqCst)) && LEFT.load(SeqCst) > 0, "{} at once", MOST.load(SeqCst)); }
    /// one that falls over is noticed, leaves its place at the gate, and is asked again after a pause; one that has been answered is not told to stop
    #[test] fn who_falls_over_is_noticed() { static G: Gate = Gate::new(1); let mut a: Ask<u32> = Ask::new(&G, |_| if G.most == 1 { panic!("on purpose, for a test") } else { None }); assert_eq!(a.wait(), Got::Gone); assert_eq!(a.look(), Got::Gone); let mut p = Patience::default(); assert!(p.may()); assert_eq!((p.bad().as_millis(), p.bad().as_millis()), (500, 1000)); assert!(!p.may()); p.good(); assert!(p.may()); let (tx, rx) = mpsc::channel(); let mut a = Ask::new(&G, move |go| { let _ = tx.send(go.clone()); Some(7) }); let go = rx.recv().unwrap(); assert_eq!(a.wait(), Got::Here(7)); drop(a); assert!(go.on()); }
    #[test] fn ahead_only_the_newest() { static A: Ahead = Ahead::new(); let done = Arc::new(Mutex::new(vec![])); let (tx, rx) = mpsc::channel(); let (go, may) = mpsc::channel::<()>(); let d = done.clone(); A.aside(move || { tx.send(()).unwrap(); may.recv().unwrap(); d.lock().unwrap().push(0); }); rx.recv().unwrap(); for i in 1..20 { let d = done.clone(); A.aside(move || d.lock().unwrap().push(i)); } go.send(()).unwrap(); assert!(soon(|| !A.0.lock().unwrap().0)); let d = done.lock().unwrap(); assert!(*d == [0, 19], "{d:?}"); }
}
