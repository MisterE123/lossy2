//! The books of the endless library: which work each of them holds, how it is bound and printed, what was read and where the bookmark lies. The texts come from Project Gutenberg by way of GITenberg (assets/books).
#[path = "books/clean.rs"] pub mod clean; #[path = "books/hand.rs"] pub mod hand; #[path = "books/set.rs"] pub mod set;
use crate::{gpu::Gpu, look::{BookAt, Kind, Thing}, plan::*};
use hand::{Hand, Look, Order};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};
use winit::keyboard::KeyCode as K;
const TEXTS: &[u8] = include_bytes!("../assets/books/texts.bin"); const LIST: &str = include_str!("../assets/books/works.txt");
#[derive(Clone)] enum From { /// start, packed length, true length
    Here(usize, usize, usize), File(PathBuf) }
#[derive(Clone)] pub struct Work { pub number: u32, pub title: String, pub author: String, pub year: i32, from: From }
/// how many works have their title on the backs of books in shaders/library.wgsl
pub fn titled() -> usize { LIST.lines().count() }
fn works() -> Vec<Work> {
    let n = |i: usize| u32::from_le_bytes(TEXTS[i..i + 4].try_into().unwrap()); let count = n(4) as usize;
    let mut v: Vec<Work> = LIST.lines().map(|l| { let f: Vec<&str> = l.split('|').collect(); let id: u32 = f[0].parse().unwrap(); let i = (0..count).find(|i| n(8 + i * 16) == id).unwrap(); Work { number: id, title: f[2].into(), author: f[3].into(), year: f[4].parse().unwrap(), from: From::Here(n(12 + i * 16) as usize, n(16 + i * 16) as usize, n(20 + i * 16) as usize) } }).collect();
    // what the player has put into the folder "books" beside the program
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("books"))) { let mut f: Vec<PathBuf> = std::fs::read_dir(d).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("txt"))).collect()).unwrap_or_default(); f.sort();
        for p in f.into_iter().take(2000) { use std::io::Read; let mut head = vec![]; if std::fs::File::open(&p).and_then(|f| f.take(24_000).read_to_end(&mut head)).is_err() { continue; } let (t, a) = clean::about(&clean::decode(&head)); let name = p.file_stem().map(|s| s.to_string_lossy().replace(['_', '-'], " ")).unwrap_or_default(); v.push(Work { number: 0, title: t.unwrap_or(name), author: a.unwrap_or_default(), year: 0, from: From::File(p) }); } }
    v
}
impl Work { pub fn text(&self) -> String { match &self.from { From::Here(a, n, m) => { use std::io::Read; let mut o = vec![0; *m]; match ppmd_rust::Ppmd7Decoder::new(&TEXTS[*a..a + n], 8, 48 << 20).map(|mut d| d.read_exact(&mut o)) { Ok(Ok(())) => String::from_utf8(o).unwrap_or_default(), _ => "PThe pages are blank.".into() } } From::File(p) => std::fs::read(p).map(|b| clean::clean(&clean::decode(&b), &self.title, &self.author)).unwrap_or_else(|_| "PThe pages have been torn out.".into()) } } }
/// one volume of several: about an equal part, from one chapter to another
fn volume(t: &str, k: u32, of: u32) -> String { let l: Vec<&str> = t.lines().collect(); let mut sum = vec![0usize]; for s in &l { sum.push(sum.last().unwrap() + s.len()); } let all = *sum.last().unwrap(); let edge = |k: u32| -> usize { if k == 0 { return 0; } if k >= of { return l.len(); } let want = all * k as usize / of as usize; let i = sum.partition_point(|s| *s < want).min(l.len() - 1); let slack = all / of as usize / 3; let near = |f: &dyn Fn(&str) -> bool| (0..l.len()).filter(|j| f(l[*j])).min_by_key(|j| sum[*j].abs_diff(want)).filter(|j| sum[*j].abs_diff(want) < slack); near(&|s| s.starts_with('C')).or_else(|| near(&|s| s.starts_with('S'))).unwrap_or(i) }; l[edge(k)..edge(k + 1).max(edge(k) + 1).min(l.len())].join("\n") }
/// the place remembers this one badly
fn faulty(t: &str, seed: u32) -> String {
    let mut g = Rng::new(&[seed, 0xbad]); let l: Vec<&str> = t.lines().collect(); let heads: Vec<usize> = (0..l.len()).filter(|i| l[*i].starts_with('C')).collect(); let how = g.int(0, 3);
    if how == 0 && heads.len() > 4 { // one chapter, again and again, under the names of the others
        let k = g.int(1, (heads.len() as i32 - 2).min(6)) as usize; let own = |h: usize| -> (usize, usize, usize) { let a = heads[h]; let b = heads.get(h + 1).copied().unwrap_or(l.len()); let mut m = a + 1; while m < b && l[m].starts_with('D') { m += 1; } (a, m, b) }; let (_, m0, b0) = own(k); let mut o: Vec<&str> = l[..b0].to_vec(); for h in k + 1..heads.len() { let (a, m, _) = own(h); o.extend(&l[a..m]); o.extend(&l[m0..b0]); if o.len() > 60_000 { break; } } return o.join("\n"); }
    if how == 1 { // it stops in the middle of a sentence, and there is a good deal of paper left
        let n = (l.len() as f32 * g.range(0.18, 0.5)) as usize; let mut o: Vec<String> = l[..n.max(3).min(l.len())].iter().map(|s| s.to_string()).collect(); if let Some(s) = o.last_mut() { let w: Vec<&str> = s.split(' ').collect(); *s = w[..(w.len() * 2 / 3).max(1)].join(" "); } for _ in 0..60 { o.push("C\u{2007}".into()); o.push("P\u{2007}".into()); } return o.join("\n"); }
    // words that are gone, first a few, then more
    let n = l.len().max(1) as f32; let mut o = Vec::with_capacity(l.len()); for (i, s) in l.iter().enumerate() { let bad = ((i as f32 / n - 0.004) * 6.0).clamp(0.0, 1.0) * if how == 2 { 0.30 } else { 0.12 }; if !s.starts_with(['P', 'V', 'Q']) || bad <= 0.0 { o.push(s.to_string()); continue; } let k = if s.starts_with('V') { 2 } else { 1 }; let mut run = 0; o.push(format!("{}{}", &s[..k], s[k..].split(' ').map(|w| { if run > 0 { run -= 1; } else if g.chance(bad) { run = g.int(1, 3); } if run > 0 && !w.contains('_') { "\u{2007}".repeat(w.chars().count()) } else { w.to_string() } }).collect::<Vec<_>>().join(" "))); } o.join("\n")
}

/// what is kept about things between walks; ways/world.rs has the same two calls and can take this one's place
pub trait Keep { fn get(&self, scene: &str, seed: u32, id: u32, key: &str) -> Option<String>; fn set(&mut self, scene: &str, seed: u32, id: u32, key: &str, v: &str); fn count(&self, key: &str) -> usize; fn save(&mut self); }
type Lines = BTreeMap<(String, u32, u32), BTreeMap<String, String>>;
/// a small file of our own beside the program: place seed number key=value ...
#[derive(Default)] pub struct Own { map: Lines, path: Option<PathBuf>, dirty: bool }
impl Own { pub fn load(p: PathBuf) -> Self { let mut map = Lines::new(); if let Ok(t) = std::fs::read_to_string(&p) { for l in t.lines().filter(|l| !l.starts_with('#')) { let mut w = l.split_whitespace(); let (Some(s), Some(Ok(seed)), Some(Ok(id))) = (w.next(), w.next().map(|x| x.parse()), w.next().map(|x| u32::from_str_radix(x, 16))) else { continue }; map.insert((s.into(), seed, id), w.filter_map(|q| q.split_once('=')).map(|(a, b)| (a.into(), b.into())).collect()); } } Own { map, path: Some(p), dirty: false } } }
impl Keep for Own {
    fn get(&self, s: &str, seed: u32, id: u32, key: &str) -> Option<String> { self.map.get(&(s.into(), seed, id))?.get(key).cloned() }
    fn set(&mut self, s: &str, seed: u32, id: u32, key: &str, v: &str) { let v: String = v.chars().map(|c| if c.is_whitespace() || c == '=' { '_' } else { c }).collect(); let e = self.map.entry((s.into(), seed, id)).or_default(); if e.get(key) != Some(&v) { e.insert(key.into(), v); self.dirty = true; } }
    fn count(&self, key: &str) -> usize { self.map.values().filter(|v| v.contains_key(key)).count() }
    fn save(&mut self) { if !self.dirty { return; } let Some(p) = &self.path else { return }; let mut o = String::from("# Lossy 2: books that were taken down. place seed number key=value ...\n"); for (k, v) in &self.map { o += &format!("{} {} {:08x}", k.0, k.1, k.2); for (a, b) in v { o += &format!(" {a}={b}"); } o.push('\n'); } let t = p.with_extension("new"); if std::fs::write(&t, o).is_ok() && std::fs::rename(&t, p).is_ok() { self.dirty = false; } }
}
/// everything a book is, from its place alone
pub struct Known { pub work: usize, pub vol: Option<(u32, u32)>, pub year: i32, pub place: &'static str, pub look: Look }
const PAGES: [(u32, &str); 3] = [(2701, "Call me Ishmael"), (98, "It was the best of times"), (205, "I went to the woods because")];
/// the law: a book's number and its back decide what it holds. Titles that can be read on the back are kept to
pub fn law(id: u32, b: &BookAt, works: &[Work]) -> Known {
    let mut g = Rng::new(&[id, 0xb00c]); let n = titled(); let more = works.len() - n; let bare = b.size.0 < if b.kind == 0 { 0.011 } else { 0.016 };
    let mut work = b.title.unwrap_or_else(|| g.int(0, n as i32 - 1) as usize).min(n - 1); if let Some(p) = b.open.and_then(|o| PAGES.get(o as usize)) { work = works.iter().position(|w| w.number == p.0).unwrap_or(work); } else if more > 0 && b.vol.is_none() && g.chance(if bare || b.title.is_none() { 0.5 } else { 0.10 }) { work = n + g.int(0, more as i32 - 1) as usize; }
    let w = &works[work]; let long = match &w.from { From::Here(_, _, m) => *m, From::File(p) => std::fs::metadata(p).map(|m| m.len() as usize).unwrap_or(0) }; let vol = b.vol.and_then(|(k, of)| { let of = of.min((long / 60_000) as u32); if of > 1 { Some((k % of, of)) } else { None } });
    let old = w.year > 0 && w.year < 1700; let face = if old { if g.chance(0.6) { 2 } else { 1 } } else { *g.pick(&[0, 0, 0, 0, 1, 1, 1, 2]) }; let year = if w.year == 0 { 0 } else if face == 2 && old { w.year } else if w.year < 1780 { g.int(1790, 1911) } else if g.chance(0.5) { w.year } else { (w.year + g.int(1, 60)).min(w.year.max(1912)) }; let place = *g.pick(&["London", "London", "London", "Edinburgh", "Oxford", "New York", "Boston"]);
    let warm = g.f(); let age = (0.22 + 0.45 * b.worn + 0.35 * g.f() * g.f()).clamp(0.15, 0.95); let paper = Vec3::from([0.830, 0.775, 0.655]).lerp(vec3(0.775, 0.685, 0.525), (age * 0.8 + 0.3 * warm).min(1.0)).powf(2.2) * 1.22;
    Known { work, vol, year, place, look: Look { cover: b.cover, kind: b.kind, gold: if b.kind == 2 { vec3(0.05, 0.035, 0.025) } else { vec3(0.50, 0.33, 0.125) }, gilt: 1.0 - 0.75 * b.worn, paper, age, wet: if g.chance(0.10) { g.range(0.4, 1.0) } else { 0.0 }, face, seed: (id % 4093) as f32 } }
}

/// looking, taking, reading, putting back: what the walk needs to know of books
pub struct Reading { pub hand: Hand, works: Vec<Work>, keep: Box<dyn Keep>, sight: Option<Thing>, seen: f32, wait: f32, now: Option<(String, u32, u32)>, held: f32, mouse: (f32, f32), size: (u32, u32), say: Option<(String, String)>, roll: f32 }
impl Reading {
    pub fn new(g: &Gpu, format: wgpu::TextureFormat) -> Self { let keep = Own::load(std::env::current_exe().unwrap().with_file_name("Lossy 2 books.txt")); let mut hand = Hand::new(g, format); if let Some(n) = keep.get("-", 0, 0, "type").and_then(|v| v.parse::<usize>().ok()) { hand.size = n.min(hand::SIZES.len() - 1); } Reading { hand, works: works(), keep: Box::new(keep), sight: None, seen: 0.0, wait: 0.0, now: None, held: 0.0, mouse: (0.0, 0.0), size: (1, 1), say: None, roll: 0.0 } }
    /// a few times a second: what is before the eye?
    pub fn watch(&mut self, scene: &str, prims: &[Prim], solid: bool, eye: Vec3, dir: Vec3, dt: f32) { if self.hand.up() { self.held += dt; self.seen = 0.0; self.sight = None; return; } self.wait -= dt; if self.wait > 0.0 { return; } self.wait = 0.08; let t = crate::look::look(scene, prims, solid, eye, dir, titled()); let same = t.as_ref().map(|t| t.id) == self.sight.as_ref().map(|t| t.id); if same { self.seen += 0.08; } else { self.seen = 0.0; self.say = t.as_ref().map(|t| { let Kind::Book(b) = &t.kind; let k = law(t.id, b, &self.works); let w = &self.works[k.work]; let mut line = w.author.split(';').next().unwrap().to_string(); if let Some((v, _)) = k.vol { line += &format!(", volume {}", set::roman(v + 1).to_uppercase()); } (w.title.clone(), line) }); } self.sight = t; }
    /// how far away the thing is that E would take: whoever is nearer goes first
    pub fn reach(&self) -> Option<f32> { if self.hand.up() { return None; } self.sight.as_ref().map(|t| t.far) }
    pub fn take(&mut self, scene: &str, seed: u32) -> bool {
        let Some(t) = self.sight.clone() else { return false }; let Kind::Book(b) = &t.kind; let k = law(t.id, b, &self.works); let w = self.works[k.work].clone(); let get = |key: &str| self.keep.get(scene, seed, t.id, key); let mark = get("mark").and_then(|m| m.split_once('.').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))); let times = get("times").and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
        // now and then one that is remembered wrong; never among the first, and once so, always so
        let wrong = match get("wrong") { Some(w) => w == "1", None => times == 0 && b.open.is_none() && self.keep.count("work") >= 6 && hash(&[t.id, 0x0dd]) % 14 == 0 }; for (key, v) in [("work", format!("{}", if w.number > 0 { w.number.to_string() } else { w.title.clone() })), ("times", (times + 1).to_string()), ("wrong", (wrong as u32).to_string())] { self.keep.set(scene, seed, t.id, key, &v); } self.keep.save();
        let vol = k.vol; let id = t.id; let first = if mark.is_none() { b.open.and_then(|o| PAGES.get(o as usize)).map(|p| p.1) } else { None }; let start = match first { Some(s) => w.text().lines().position(|l| l[1..].contains(s)).map(|p| (p as u32, 0)), None => None }; let text = Arc::new(move || { let mut t = w.text(); if let Some((k, of)) = vol { t = volume(&t, k, of); } if wrong { t = faulty(&t, id); } t }); let w = &self.works[k.work];
        self.hand.take(Order { title: w.title.clone(), author: w.author.clone(), year: k.year, vol: k.vol.map(|(a, b)| (a + 1, b)), place: k.place.into(), face: k.look.face, text }, k.look, mark.or(start).unwrap_or((0, 0))); self.now = Some((scene.into(), seed, t.id)); self.held = 0.0; true }
    fn note(&mut self) { if let Some((s, seed, id)) = self.now.clone() { let m = self.hand.mark; self.keep.set(&s, seed, id, "mark", &format!("{}.{}", m.0, m.1)); let (a, b) = self.hand.where_(); if b > 0 { self.keep.set(&s, seed, id, "far", &format!("{:.3}", a as f32 / b as f32)); } self.keep.set("-", 0, 0, "type", &self.hand.size.to_string()); self.keep.save(); } }
    pub fn put_back(&mut self) { if self.hand.reading() { self.hand.close(); self.note(); } }
    /// a key while a book is open: true if the book took it
    pub fn key(&mut self, k: K) -> bool { if !self.hand.up() { return false; } match k { K::KeyE | K::Escape | K::Tab => self.put_back(), K::ArrowRight | K::KeyD | K::Space | K::PageDown => self.hand.turn(1), K::ArrowLeft | K::KeyA | K::Backspace | K::PageUp => self.hand.turn(-1), K::Home => self.hand.first(), K::End => self.hand.end(), K::Equal | K::NumpadAdd => self.hand.larger(1), K::Minus | K::NumpadSubtract => self.hand.larger(-1), K::KeyF | K::KeyM | K::F11 => return false, _ => {} } true }
    pub fn wheel(&mut self, d: f32) { self.roll -= d; while self.roll.abs() >= 1.0 { let s = self.roll.signum(); self.hand.turn(s as i32); self.roll -= s; } }
    pub fn moved(&mut self, x: f32, y: f32) { self.mouse = (x, y); }
    pub fn click(&mut self) { let (x, y) = self.mouse; self.hand.click(x, y, self.size); }
    pub fn draw(&mut self, g: &Gpu, out: &wgpu::TextureView, size: (u32, u32), dt: f32, torch: bool) { self.size = size; let want = torch as u32 as f32; self.hand.torch += (want - self.hand.torch) * (1.0 - (-dt * 14.0).exp()); self.hand.draw(g, out, size, dt); }
    /// what is written small on the glass: title and author of the book before him, or how a book is read; and how plainly
    pub fn caption(&self) -> Option<(String, String, f32)> { if self.hand.up() { if self.hand.reading() && self.held > 1.6 && self.held < 9.0 && self.keep.count("work") < 6 { return Some((String::new(), "A, D or the wheel: turn the page     + and -: size of the type     Home, End     E: put it back".into(), ((self.held - 1.6) * 1.5).min((9.0 - self.held) * 1.0).clamp(0.0, 1.0))); } return None; } let (t, a) = self.say.as_ref()?; self.sight.as_ref()?; let k = ((self.seen - 0.12) * 4.0).clamp(0.0, 1.0); if k <= 0.0 { return None; } Some((t.clone(), a.clone(), k)) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn every_text_opens() { let w = works(); assert!(w.len() >= 100); for i in [0, 40, w.len() - 1] { let t = w[i].text(); assert!(t.len() > 5000 && t.lines().all(|l| l.is_empty() || "CDSPQVTNGB".contains(&l[..1])), "{}", w[i].title); } let t = w[0].text(); let v: Vec<String> = (0..4).map(|k| volume(&t, k, 4)).collect(); assert_eq!(v.iter().map(|s| s.lines().count()).sum::<usize>(), t.lines().count()); assert!(v[2].starts_with('C')); for s in 0..12 { let f = faulty(&t, s); assert!(f.len() > 1000); } }
    #[test] fn keeps() { let p = std::env::temp_dir().join("lossy2-books-test.txt"); let _ = std::fs::remove_file(&p); let mut k = Own::load(p.clone()); k.set("library", 7, 0xabc, "mark", "12.40"); k.save(); assert_eq!(Own::load(p).get("library", 7, 0xabc, "mark").as_deref(), Some("12.40")); }
}
