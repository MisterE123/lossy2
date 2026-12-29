//! LVT1 trees stay outside the game data. Only the directory and the small
//! headers are needed to lay out a gallery. Resident trees belong to the card.
use bytemuck::{ Pod, Zeroable };
use glam::{ Vec3, vec3 };
use std::{ fs, path::{ Path, PathBuf }, sync::Arc, time::{ Instant, SystemTime }, io::Read };
mod card;
pub mod growth;
pub use card::Card;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
struct Header {
    magic: [u8; 4], n: u32, roots: u32, lo: Vec3, hi: Vec3,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Knot {
    p: Vec3, axes: Vec3, q: [f32; 4], rgb: Vec3, cover: f32,
    normal: Vec3, through: f32, rough: f32, spare: u32,
}
struct Tree {
    header: Header, knots: Vec<Knot>, children: Vec<[u32; 2]>,
}
impl Header {
    fn read(input: &mut impl Read, len: u64) -> Result<Self, String> {
        let mut h = Self::zeroed();
        input.read_exact(bytemuck::bytes_of_mut(&mut h)).map_err(|_|"short LVT1 header")?;
        if &h.magic != b"LVT1" { return Err("expected LVT1".into()) }
        // One 80-byte record per knot must fit a 128 MiB storage binding.
        if h.n == 0 || h.roots == 0 || h.roots>h.n || h.n>1_677_721 { return Err(format!("unsupported count ({} knots, {} roots)", h.n, h.roots)) }
        if len != 36 + 88 * h.n as u64 { return Err(format!("wrong length for {} knots ({len} bytes)", h.n)) }
        if !h.lo.is_finite() || !h.hi.is_finite() || !(h.hi - h.lo).cmpgt(Vec3::ZERO).all() || (h.hi - h.lo).max_element()>1000. { return Err("invalid bounding box".into()) }
        Ok(h)
    }
}
impl Tree {
    fn read(mut input: impl Read, len: u64) -> Result<Self, String> {
        let header = Header::read(&mut input, len)?;
        let mut knots = vec![Knot::zeroed(); header.n as usize];
        let mut children = vec![[0u32; 2]; knots.len()];
        input.read_exact(bytemuck::cast_slice_mut(&mut knots)).map_err(|_|"short knot table")?;
        input.read_exact(bytemuck::cast_slice_mut(&mut children)).map_err(|_|"short child table")?;
        let mut assigned = vec![false; knots.len()];
        assigned[..header.roots as usize].fill(true);
        for (i, (k, &[first, n])) in knots.iter().zip(&children).enumerate() {
            if !assigned[i] { return Err(format!("orphan knot {i}")) }
            if !k.p.is_finite() || !k.axes.is_finite() || k.axes.min_element()<0. || k.axes.max_element()>1000. ||
                !(0.999..=1.001).contains(&glam::Quat::from_array(k.q).length_squared()) || !k.rgb.is_finite() || !k.normal.is_finite() ||
                !k.cover.is_finite() || !k.through.is_finite() || !k.rough.is_finite() { return Err(format!("invalid knot {i}")) }
            if n == 0 { continue }
            if first<=i as u32 || first>=header.n || n>header.n - first { return Err(format!("bad children at {i}")) }
            for a in &mut assigned[first as usize..(first + n) as usize] {
                if std::mem::replace(a, true) { return Err(format!("duplicate child of {i}")) }
            }
        }
        Ok(Self { header, knots, children })
    }
    #[cfg(test)]
    fn write(&self, mut out: impl std::io::Write) -> std::io::Result<()> {
        out.write_all(bytemuck::bytes_of(&self.header))?;
        out.write_all(bytemuck::cast_slice(&self.knots))?;
        out.write_all(bytemuck::cast_slice(&self.children))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Stamp(PathBuf, Option<SystemTime>, u64);
fn stamp(path: PathBuf) -> Stamp {
    let m = fs::metadata(&path).ok();
    Stamp(path, m.as_ref().and_then(|m|m.modified().ok()), m.map_or(0, |m|m.len()))
}
#[derive(Debug)]
pub struct Spec {
    file: Stamp, header: Header, pub name: String, pub family: String, pub description: String, pub seed: u32,
}
impl Spec {
    pub fn size(&self) -> Vec3 { self.header.hi - self.header.lo }
    pub fn count(&self) -> u32 { self.header.n }
    pub fn scale(&self) -> f32 {
        let d = self.size().max_element();
        if d<0.25 { (0.4 / d).floor().min(100.) } else { (1.24 / d).min(1.) }
    }
    fn load(&self) -> Result<Tree, String> {
        let f = fs::File::open(&self.file.0).map_err(|e|e.to_string())?;
        let t = Tree::read(&f, f.metadata().map_err(|e|e.to_string())?.len())?;
        if t.header != self.header { return Err("file changed during read".into()) }
        Ok(t)
    }
}
#[derive(Clone)]
pub struct Instance { pub spec: Arc<Spec>, pub foot: Vec3, pub aisle: f32, pub sink: f32 }
impl Instance {
    fn center(&self) -> Vec3 { self.foot + Vec3::Y * self.spec.size().y * self.spec.scale() * 0.5 }
    fn origin(&self) -> Vec3 { self.center() - (self.spec.header.lo + self.spec.header.hi) * 0.5 * self.spec.scale() }
}
#[derive(Default)]
pub struct Directory {
    checked: Option<Instant>, files: Vec<Stamp>, pub entries: Vec<Arc<Spec>>, pub revision: u64,
}
fn directory() -> Option<PathBuf> {
    [std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.join("trials"))),
        Some(PathBuf::from("trials")), std::env::var_os("TRIALS").map(PathBuf::from)]
        .into_iter().flatten().find(|p|p.is_dir())
}
impl Directory {
    pub fn refresh(&mut self) {
        if self.checked.is_some_and(|t|t.elapsed().as_secs() == 0) { return }
        self.checked = Some(Instant::now());
        self.update(directory().as_deref());
    }
    fn update(&mut self, dir: Option<&Path>) {
        let Some(dir) = dir else {
            if !self.files.is_empty() { self.files.clear(); self.entries.clear(); self.revision+=1; }
            return
        };
        let list = stamp(dir.join("list.json"));
        if self.files.first() == Some(&list) && self.files.iter().skip(1).all(|f|stamp(f.0.clone()) == *f) { return }
        let mut files = vec![list.clone()];
        let mut entries = vec![];
        let mut names = std::collections::HashSet::new();
        let read = fs::read(&list.0).map_err(|e|e.to_string()).and_then(|s|serde_json::from_slice::<Vec<serde_json::Value>>(&s).map_err(|e|e.to_string()));
        match read {
            Err(e) => eprintln!("Trials: {}: {e}", list.0.display()),
            Ok(rows) => for row in rows {
                let name = row["name"].as_str().unwrap_or("");
                if name.is_empty() || !name.chars().all(|c|c.is_alphanumeric() || "-_".contains(c))
                    || !names.insert(name.to_owned()) {
                    eprintln!("Trials: invalid or repeated name {name:?}");
                    continue
                }
                let file = stamp(dir.join(format!("{name}.lvt")));
                files.push(file.clone());
                let h = fs::File::open(&file.0).map_err(|e|e.to_string()).and_then(|mut f|Header::read(&mut f, file.2));
                let header = match h { Ok(h) => h, Err(e) => { eprintln!("Trials: {name}: {e}"); continue }};
                entries.push(Arc::new(Spec { file, header, name: name.into(), family: row["family"].as_str().unwrap_or(name).into(),
                    description: row["description"].as_str().unwrap_or("").into(), seed: row["seed"].as_u64().unwrap_or(0) as u32 }));
            }
        }
        let order = ["fern", "moss", "earth", "branch", "ivy", "sedge", "seedling", "body"];
        entries.sort_by_key(|e|(order.iter().position(|f|*f == e.family).unwrap_or(order.len()), e.family.clone(), e.seed, e.name.clone()));
        self.files = files; self.entries = entries; self.revision+=1;
    }
}
#[cfg(test)] mod tests;
