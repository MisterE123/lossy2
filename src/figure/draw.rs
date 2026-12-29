//! Looking at the body without a graphics card: strips of pictures of the skeleton in the rock, from the side and from the front. FIGURES=folder makes the tests of tests.rs draw what they do there.
use super::{build::*, *};

pub struct Sheet { w: usize, h: usize, px: Vec<u8> }
impl Sheet {
    pub fn new(w: usize, h: usize) -> Sheet { Sheet { w, h, px: vec![255; w * h * 3] } }
    fn dot(&mut self, x: i32, y: i32, c: [u8; 3], a: f32) { if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return; } let i = (y as usize * self.w + x as usize) * 3; for k in 0..3 { self.px[i + k] = (self.px[i + k] as f32 * (1.0 - a) + c[k] as f32 * a) as u8; } }
    /// a line with round ends, r pixels to each side
    fn line(&mut self, a: Vec2, b: Vec2, r: f32, c: [u8; 3], o: f32) { let (lo, hi) = (a.min(b) - r - 1.0, a.max(b) + r + 1.0); for y in lo.y as i32..=hi.y as i32 { for x in lo.x as i32..=hi.x as i32 { let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let d = b - a; let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); let e = (r + 0.5 - p.distance(a + d * t)).clamp(0.0, 1.0); if e > 0.0 { self.dot(x, y, c, e * o); } } } }
    pub fn save(&self, path: &std::path::Path) { let f = std::fs::File::create(path).unwrap(); let mut e = png::Encoder::new(std::io::BufWriter::new(f), self.w as u32, self.h as u32); e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight); e.write_header().unwrap().write_image_data(&self.px).unwrap(); }
}
/// one moment: all joints, and every spot of skin with its radius and load
#[derive(Clone)] pub struct Shot { sk: Skeleton, skin: Vec<(Vec3, f32, f32)>, feet: Vec3, level: Option<f32> }
impl Shot { pub fn of(f: &Figure) -> Shot { Shot { sk: f.skeleton(), skin: f.body.skins.iter().map(|s| (f.body.spot(s.on), s.r, s.load)).collect(), feet: f.feet, level: f.level } } }

/// pixels per metre, and what a panel shows (m): width, below and above the feet
const PX: f32 = 120.0;
/// A strip: one column per shot; above seen from the side (`across` points to the right in the picture), below from the front
pub fn strip(name: &str, rock: &dyn Rock, shots: &[Shot], across: Vec3, size: Vec3) {
    let Ok(dir) = std::env::var("FIGURES") else { return }; std::fs::create_dir_all(&dir).unwrap(); let (pw, ph) = ((size.x * PX) as usize, ((size.y + size.z) * PX) as usize); let cols = shots.len().min(10); let rows = shots.len().div_ceil(cols); let mut s = Sheet::new(cols * pw, rows * 2 * ph);
    for (n, shot) in shots.iter().enumerate() { for (view, u) in [across, across.cross(Vec3::Y)].into_iter().enumerate() {
        let o = vec2(((n % cols) * pw) as f32, (((n / cols) * 2 + view) * ph) as f32); let mid = shot.feet; let to = |p: Vec3| o + vec2((p - mid).dot(u) * PX + pw as f32 * 0.5, (size.z - (p.y - mid.y)) * PX);
        for y in 0..ph { for x in 0..pw { let p = mid + u * ((x as f32 - pw as f32 * 0.5) / PX) + Vec3::Y * (size.z - y as f32 / PX); let d = rock.at(p); let (px, py) = ((o.x as usize + x) as i32, (o.y as usize + y) as i32); if d < 0.0 { s.dot(px, py, if d > -0.012 { [90, 80, 70] } else { [205, 198, 188] }, 1.0); } else if shot.level.is_some_and(|l| l > p.y) { s.dot(px, py, [205, 225, 245], 1.0); } if x == 0 { s.dot(px, py, [120; 3], 1.0); } } }
        for (p, r, load) in &shot.skin { let c = if *load > 5.0 { [240, 150, 40] } else { [190, 190, 200] }; s.line(to(*p), to(*p), r * PX, c, 0.45); }
        let k = &shot.sk; let n = &k.nodes; let mut bone = |a: Vec3, b: Vec3, c: [u8; 3]| s.line(to(a), to(b), 1.6, c, 1.0);
        let (l, r, t) = ([40, 90, 220], [210, 40, 40], [20, 20, 20]); for (i, c) in [l, r].into_iter().enumerate() { bone(k.shoulders[i], n[elbow(i)], c); bone(n[elbow(i)], n[wrist(i)], c); bone(n[wrist(i)], n[hand(i)], c); bone(k.hips[i], n[knee(i)], c); bone(n[knee(i)], n[ankle(i)], c); bone(n[ankle(i)], n[heel(i)], c); bone(n[heel(i)], n[ball(i)], c); bone(n[ankle(i)], n[ball(i)], c); }
        bone(k.hips[0], k.hips[1], t); bone(k.shoulders[0], k.shoulders[1], t); bone(0.5 * (k.hips[0] + k.hips[1]), k.cores[1].0, t); bone(k.cores[1].0, k.cores[2].0, t); bone(k.cores[2].0, k.cores[3].0, t); bone(k.cores[3].0, k.eye, [0, 150, 60]); s.line(to(k.cores[3].0), to(k.cores[3].0), 9.0, t, 0.5); } }
    s.save(&std::path::Path::new(&dir).join(format!("{name}.png"))); }
