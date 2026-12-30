//! What a scene is made of, before it is splats: solid shapes in continuous space, lights, water, sounds.
//! A scene never asks "which cell am I in". It answers "what is there, near here?" the same way every time.
use bytemuck::{Pod, Zeroable};
pub use glam::{vec2, vec3, vec4, Mat3, Quat, Vec2, Vec3, Vec4};

#[repr(u32)] #[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Box = 0, Ellipsoid = 1, Capsule = 2, Cylinder = 3, Cone = 4, Torus = 5, Vault = 6, Block = 7, Prism = 8, Bezier = 9, Stairs = 10, Slab = 11, Talus = 12, /// a grown body, given as a small volume (casts.rs)
    Cast = 19 }
#[repr(u32)] #[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op { Add = 0, Carve = 1, Paint = 2, Keep = 3 }

/// One solid. 96 bytes, mirrored by shaders/prim.wgsl.
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Prim { pub pos: Vec3, pub kind: u32, pub rot: Vec4, pub size: Vec3, pub round: f32, pub par: Vec4, pub mat: u32, pub op: u32, pub blend: f32, pub seed: u32, pub lo: Vec3, pub layer: u32, pub hi: Vec3, pub id: u32 }

impl Prim {
    fn new(kind: Kind, pos: Vec3, rot: Quat, size: Vec3, round: f32) -> Self {
        Prim { pos, kind: kind as u32, rot: vec4(rot.x, rot.y, rot.z, rot.w), size, round, par: Vec4::ZERO, mat: 0, op: 0, blend: 0.0, seed: 0, lo: Vec3::ZERO, layer: 1, hi: Vec3::ZERO, id: 0 }.fit()
    }
    /// box: half sizes, edge rounding radius
    pub fn cuboid(pos: Vec3, rot: Quat, half: Vec3, round: f32) -> Self { Self::new(Kind::Box, pos, rot, half, round) }
    pub fn ellipsoid(pos: Vec3, rot: Quat, radii: Vec3) -> Self { Self::new(Kind::Ellipsoid, pos, rot, radii, 0.0) }
    /// round-ended rod from a to b, radius ra at a and rb at b
    pub fn rod(a: Vec3, b: Vec3, ra: f32, rb: f32) -> Self { let d = b - a; let mut p = Self::new(Kind::Capsule, (a + b) * 0.5, Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)), vec3(ra, d.length() * 0.5, rb), 0.0); p.par.x = rb; p.fit() }
    /// upright (local y) cylinder: radius, half height; hollow with inner radius if inner > 0 (open ends)
    pub fn cylinder(pos: Vec3, rot: Quat, r: f32, half_h: f32, inner: f32, round: f32) -> Self { let mut p = Self::new(Kind::Cylinder, pos, rot, vec3(r, half_h, r), round); p.par.x = inner; p }
    /// flat-ended cylinder or pipe from a to b
    pub fn pipe(a: Vec3, b: Vec3, r: f32, inner: f32, round: f32) -> Self { let d = b - a; Self::cylinder((a + b) * 0.5, Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)), r, d.length() * 0.5, inner, round) }
    /// cone frustum along local y: r0 at the bottom, r1 at the top
    pub fn cone(pos: Vec3, rot: Quat, r0: f32, r1: f32, half_h: f32, round: f32) -> Self { let mut p = Self::new(Kind::Cone, pos, rot, vec3(r0.max(r1), half_h, r0.max(r1)), round); p.par = vec4(r0, r1, 0.0, 0.0); p }
    /// ring in the local xz plane: ring radius, tube radius, half angle of the arc kept (PI = whole), arc centred on local +x
    pub fn torus(pos: Vec3, rot: Quat, ring: f32, tube: f32, half_arc: f32) -> Self { let mut p = Self::new(Kind::Torus, pos, rot, vec3(ring + tube, tube, ring + tube), 0.0); p.par = vec4(ring, tube, half_arc, 0.0); p }
    /// tunnel body along local z: half width, half length; walls straight to `spring` above the floor, then an elliptical arch rising `rise`. pos is at floor level.
    pub fn vault(pos: Vec3, rot: Quat, half_w: f32, spring: f32, rise: f32, half_len: f32) -> Self { let mut p = Self::new(Kind::Vault, pos, rot, vec3(half_w, spring + rise, half_len), 0.0); p.par = vec4(spring, rise, 0.0, 0.0); p.fit() }
    /// a broken block of rock: box cut by `cuts` (3..8) planes chosen by seed, so no two alike
    pub fn block(pos: Vec3, rot: Quat, half: Vec3, cuts: u32, seed: u32, round: f32) -> Self { let mut p = Self::new(Kind::Block, pos, rot, half, round); p.par.x = cuts as f32; p.seed = seed; p }
    /// wedge: right-angled along local x (full height at -x, zero at +x), half depth z
    pub fn prism(pos: Vec3, rot: Quat, half: Vec3, round: f32) -> Self { Self::new(Kind::Prism, pos, rot, half, round) }
    /// curved tube through a (radius ra), pulled toward b, ending at c (radius rc). squash < 1 flattens it vertically. The body of passages, cables, roots, hoses.
    pub fn bezier(a: Vec3, b: Vec3, c: Vec3, ra: f32, rc: f32, squash: f32) -> Self { let mut p = Self::new(Kind::Bezier, a, Quat::IDENTITY, c, rc); p.rot = vec4(b.x, b.y, b.z, ra); p.par.x = squash; p.fit() }
    /// flight rising along local +z from pos (foot of the flight, floor level): half width, step count, going, rise
    pub fn stairs(pos: Vec3, rot: Quat, half_w: f32, steps: u32, going: f32, rise: f32) -> Self { let n = steps as f32; let mut p = Self::new(Kind::Stairs, pos, rot, vec3(half_w, n * rise, n * going), 0.0); p.par = vec4(n, going, rise, 0.0); p.fit() }
    /// everything below the plane through pos whose up is the local y axis (unbounded unless size is given: half extents x,z)
    pub fn slab(pos: Vec3, rot: Quat, half: Vec3, round: f32) -> Self { Self::new(Kind::Slab, pos, rot, half, round) }

    /// A grown body (casts.rs) named by the key of its recipe: `pos` = where it holds on (its own origin), its pose, how many times its natural size. lo, hi: the room it may take up in its own metres; what reaches beyond is not seen. Several poses may name the same body.
    /// Colour, wetness and clearness come from the body, not from the scene's material function; `mat` only says what it is to foot and ear. Stands in layer 4 and melts into the rock over 4 mm (`Set::lay` puts it in 6, after all digging): change neither below layer 4 nor the seed (the key).
    pub fn cast(key: u32, pos: Vec3, rot: Quat, scale: f32, lo: Vec3, hi: Vec3) -> Self { let mut p = Self::new(Kind::Cast, pos, rot, (hi - lo) * 0.5 * scale, scale); p.par = ((lo + hi) * 0.5 * scale).extend(0.0); p.seed = key; p.layer = 4; p.blend(0.004) }

    pub fn mat(mut self, m: u32) -> Self { self.mat = m; self }
    pub fn carve(mut self) -> Self { self.op = Op::Carve as u32; self.layer = 0; self }
    /// only change the material of what is already there, within the shape
    pub fn paint(mut self) -> Self { self.op = Op::Paint as u32; self.layer = 3; self }
    /// order of building: 0 the space is hollowed out, 1 structure, 2 things, 3 marks. Within a layer order does not matter except by id.
    pub fn layer(mut self, l: u32) -> Self { self.layer = l; self }
    /// melt into neighbours over this many metres (flowstone, mortar fillets, clay). 0 = crisp
    pub fn blend(mut self, k: f32) -> Self { self.blend = k; self.fit() }
    pub fn seed(mut self, s: u32) -> Self { self.seed = s; self }
    /// a round floor whose rim is that of a ledge of rock (metres, about)
    pub fn ledge(mut self, k: f32) -> Self { self.par.z = k; self.fit() }
    /// loose stone: lumpy by so many metres. An ellipsoid becomes a pile, `deep` of its height under the floor
    pub fn loose(mut self, k: f32, deep: f32) -> Self { self.par.z = -k; if self.kind == Kind::Ellipsoid as u32 { self.par.x = deep; } self.fit() }
    /// the blocks that lie on such a pile, on a net of `g` metres
    pub fn boards(mut self, g: f32) -> Self { self.par.z = -g; self.fit() }
    /// a heap of blocks
    pub fn blocks(mut self, g: f32, seed: u32) -> Self { self.par.z = -10.0 - g; self.seed = seed; self.blend = 0.02; self.fit() }
    /// free parameter handed to the material function (wear, paint number, age): 0..1 each
    pub fn tag(mut self, y: f32, z: f32) -> Self { self.par.y = if self.kind == Kind::Cone as u32 || self.kind == Kind::Torus as u32 || self.kind == Kind::Vault as u32 || self.kind == Kind::Stairs as u32 || self.kind == Kind::Cast as u32 { self.par.y } else { y }; self.par.w = z; self }

    /// Limits of the loose pile in its own frame. The radial coordinate is
    /// measured in metres along the shorter axis. See heapD in prim.wgsl.
    pub fn heap_limits(&self) -> (f32, f32) {
        let high = self.size.y - self.par.x;
        // 2 added to round marks a pile that has settled (sdf::heap_close)
        let round = if self.round >= 2.0 { self.round - 2.0 } else { self.round };
        let pad = (0.8 + 0.32 * round * high) / 0.7;
        (1.6 * self.size.x.min(self.size.z) + pad, self.par.x + 1.2 * high - 1.4 * self.par.z + pad)
    }
    fn is_heap(&self) -> bool { self.kind == Kind::Ellipsoid as u32 && self.par.z < 0.0 && self.par.z >= -9.0 }

    /// world bounds, with room for blending
    pub fn fit(mut self) -> Self {
        let m = self.blend + 0.02;
        if self.kind == Kind::Bezier as u32 { let (a, b, c) = (self.pos, vec3(self.rot.x, self.rot.y, self.rot.z), self.size); let r = self.rot.w.max(self.round) + (self.par.z * 2.4).max(-self.par.z * 1.4); let q = if self.par.x > 0.0 { self.par.x } else { 1.0 }; let m = (self.blend / q.min(1.0)).min(self.blend + 1.3) + 0.02; let e = vec3(r + m, r * q.max(1.0) + m * q.max(1.0), r + m); self.lo = a.min(b).min(c) - e; self.hi = a.max(b).max(c) + e; return self; } // a flattened solid's distance is given short, so its melting reaches further
        let (c, h, q, m) = self.own(m); let k = Mat3::from_quat(q);
        // A pile has an elliptical footprint. Project its two radii together
        // so a rotated pile does not include the empty corners of its box.
        let e = if self.is_heap() {
            let x = k.x_axis * h.x;
            let z = k.z_axis * h.z;
            (x * x + z * z).map(f32::sqrt) + k.y_axis.abs() * h.y
        } else {
            k.x_axis.abs() * h.x + k.y_axis.abs() * h.y + k.z_axis.abs() * h.z
        };
        let w = self.pos + q * c; self.lo = w - e - m; self.hi = w + e + m; self
    }
    /// the box that turns with it: its middle and half sizes in its own frame, the way it is turned, and the room for blending round it
    fn own(&self, m: f32) -> (Vec3, Vec3, Quat, f32) {
        if self.kind == Kind::Talus as u32 { return (Vec3::ZERO, self.size, Quat::IDENTITY, m); }
        let m = if self.kind == Kind::Ellipsoid as u32 { m + (self.blend * 0.6).min(1.3) } else { m };
        let q = Quat::from_xyzw(self.rot.x, self.rot.y, self.rot.z, self.rot.w);
        let (mut c, mut h) = (Vec3::ZERO, self.size);
        // A joint-bounded block reaches beyond the perpendicular half-width.
        if self.kind == Kind::Block as u32 && self.par.z > 0.0 && self.par.y < 0.0 {
            h.z = (h.z + 0.25785004 * h.x) / 0.96618495;
            h += self.round * 1.4;
        }
        /* a bent sheet of ice, with its lumps */ if self.kind == Kind::Block as u32 && self.par.z < 0.0 { h += vec3(1.0, 1.0, 1.0) * -self.par.z * 0.6 + Vec3::Y * self.par.w.abs() * 1.35; }
        if self.kind == Kind::Box as u32 && self.par.z < 0.0 { h += vec3(0.02, 0.014, 0.022); }
        if self.kind == Kind::Capsule as u32 { let r = self.size.x.max(self.par.x); h = vec3(r, self.size.y + r, r); }
        if self.is_heap() {
            let (radius, top) = self.heap_limits();
            let bottom = -(h.y - self.par.x).min(0.6);
            let scale = (radius + m) / h.x.min(h.z);
            c.y = 0.5 * (top + bottom);
            h = vec3(h.x * scale, 0.5 * (top - bottom) + m, h.z * scale);
            return (c, h, q, 0.0);
        }
        if self.kind == Kind::Ellipsoid as u32 && self.par.z < -9.0 {
            h = vec3(h.x * 1.6, h.y * 1.15 + (-self.par.z - 10.0) * 0.85, h.z * 1.6);
        }
        if self.kind == Kind::Cylinder as u32 { h += vec3(1.0, 0.0, 1.0) * self.par.z * 2.4; }
        if self.kind == Kind::Vault as u32 { c = vec3(0.0, self.size.y * 0.5, 0.0); h = vec3(self.size.x, self.size.y * 0.5, self.size.z); }
        if self.kind == Kind::Stairs as u32 { c = vec3(0.0, self.size.y * 0.5, self.size.z * 0.5); h = vec3(self.size.x, self.size.y * 0.5 + 0.6, self.size.z * 0.5 + 0.4); }
        if self.kind == Kind::Cast as u32 { c = self.par.truncate(); }
        if self.kind == Kind::Prism as u32 { h += self.round; }
        if self.kind == Kind::Slab as u32 { c = vec3(0.0, -self.size.y, 0.0); }
        (c, h, q, m)
    }
    /// field.wgsl, `apart`: certainly further than r from here, though its box is not
    #[cfg(test)] pub fn apart(&self, p: Vec3, r: f32) -> bool { if self.op == 3 { return false; } let m = self.blend + 0.02 + r;
        if self.kind == 9 { let (a, b, c) = (self.pos, self.rot.truncate(), self.size); let sq = if self.par.x > 0.0 { self.par.x } else { 1.0 }; let iv = vec3(1.0, 1.0 / sq, 1.0); let h = (c - a) * iv; let q = (p - a) * iv; let bow = ((a - b * 2.0 + c) * iv).length() * 0.25; let d = (q - h * (q.dot(h) / h.dot(h).max(1e-6)).clamp(0.0, 1.0)).length(); return (d - bow - self.rot.w.max(self.round) - (self.par.z * 2.4).max(self.par.z * -1.4)) * sq.min(1.0) > m; }
        if self.kind == 1 && self.par.z >= 0.0 { let z = self.size; let e = m + (self.blend * 0.6).min(1.3); let l = (Quat::from_vec4(self.rot).inverse() * (p - self.pos)).abs(); if l.cmpgt(z + e).any() { return true; } return ((l / z).length() - 1.0) * z.min_element() > e; } false }
    /// does it truly reach into this box? `lo` and `hi` surround a slanted or bent solid with much that it never touches: in a hall full of streams' beds and rubble every place asked 133 solids and 13 were near. The room for blending is the same as in `fit`. Never says no where the solid is; may say yes where it is not
    pub fn reaches(&self, lo: Vec3, hi: Vec3) -> bool {
        if self.lo.cmpgt(hi).any() || self.hi.cmplt(lo).any() { return false; } if self.op == 3 { return true; } let m = self.blend + 0.02;
        if self.kind == Kind::Bezier as u32 { let (a, b, c) = (self.pos, vec3(self.rot.x, self.rot.y, self.rot.z), self.size); let r = self.rot.w.max(self.round) + (self.par.z * 2.4).max(-self.par.z * 1.4); let q = if self.par.x > 0.0 { self.par.x } else { 1.0 }; let m = (self.blend / q.min(1.0)).min(self.blend + 1.3) + 0.02; let e = vec3(r + m, r * q.max(1.0) + m * q.max(1.0), r + m);
            let d = a - b * 2.0 + c; let n = 8; let e = e + d.abs() / (4 * n * n) as f32 + 0.001; let at = |i: i32| { let t = i as f32 / n as f32; a + (b - a) * 2.0 * t + d * t * t }; let mut u = at(0); for i in 1..=n { let v = at(i); if (u.min(v) - e).cmple(hi).all() && (u.max(v) + e).cmpge(lo).all() { return true; } u = v; } return false; }
        let (c, h, q, m) = self.own(m); if q.w.abs() > 0.99999 { return true; } let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5); let w = mid - (self.pos + q * c); let k = Mat3::from_quat(q);
        [(k.x_axis, h.x), (k.y_axis, h.y), (k.z_axis, h.z)].into_iter().all(|(x, h)| x.dot(w).abs() <= h + m + x.abs().dot(half) + 0.001)
    }
}

/// kind 0 point (radius = size of the glowing thing), 1 spot (dir, cos of outer angle), 2 daylight shaft (parallel light through a hole: radius of the hole)
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Light { pub pos: Vec3, pub radius: f32, pub color: Vec3, pub kind: u32, pub dir: Vec3, pub cone: f32, pub reach: f32, pub flicker: f32, pub seed: u32, pub _p: u32 }
impl Light {
    /// A spot under a sky disc. Its seed is otherwise unused (no flicker).
    pub const CANOPY: u32 = 0x41435155;
    pub const SKY: u32 = 0x534b5900;
    /// First and one past last sky spot, in the actual uploaded order. Most plans
    /// have none. No material lookups through the lists of show-cave lamps then.
    pub fn sky_span(lights: &[Light]) -> u32 {
        let sky = |l: &Light| l.kind == 1 && l.seed == Self::SKY;
        let Some(first) = lights.iter().position(sky) else { return 0 };
        let end = lights.iter().rposition(sky).unwrap() + 1;
        first as u32 | ((end as u32) << 16)
    }
    /// parallel light from the sky: direction it travels, how blurred its edge is (0.01 clear sun, 0.1 veiled), what falls on a surface square to it
    pub fn sun(dir: Vec3, blur: f32, color: Vec3) -> Self { Light { kind: 3, dir: dir.normalize(), ..Self::point(Vec3::ZERO, blur, color) } }
    /// colour in linear light, watts-ish: a 40 W bulb is about (6,3.6,1.8)
    pub fn point(pos: Vec3, radius: f32, color: Vec3) -> Self { Light { pos, radius, color, kind: 0, dir: Vec3::NEG_Y, cone: -1.0, reach: 25.0, flicker: 0.0, seed: 0, _p: 0 } }
    pub fn spot(pos: Vec3, dir: Vec3, cone_deg: f32, radius: f32, color: Vec3) -> Self { Light { kind: 1, dir: dir.normalize(), cone: cone_deg.to_radians().cos(), ..Self::point(pos, radius, color) } }
}
/// a level surface of water inside a box; the solid world cuts its real outline
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Water { pub lo: Vec3, pub level: f32, pub hi: Vec3, pub murk: f32, pub tint: Vec3, pub flow: f32, /// its outline, if it has one of its own: 1 + where in Plan::marks it begins, cells along x, cells along z, and by how much its surface falls from the level to its lowest place (mm, 0: it is flat). Otherwise the whole box is water
    pub mask: [u32; 4] }
/// side of a cell of such an outline (m)
pub const WET: f32 = 0.25;
/// one cell of water. Bits 0-15: how much higher its surface stands than the level (mm, 32768 = not at all); 16-23: how deep it is (0.1 m; in a sheet that is there only in a flood four bits of 0.5 m, and in 20-23 how milky it is); 24: there is a surface here (without: only water under rock); 25: there is water here (without: only a height, for the slope beside it); 26-31: how murky (0.0125 per m)
pub fn wet_cell(up: f32, deep: f32, open: bool, murk: f32, wet: bool) -> u32 { ((up * 1000.0).round().clamp(-32000.0, 32000.0) as i32 + 32768) as u32 | ((deep * 10.0).ceil().clamp(0.0, 255.0) as u32) << 16 | (open as u32) << 24 | (wet as u32) << 25 | ((murk * 80.0).round().clamp(0.0, 63.0) as u32) << 26 }
/// the second number of a cell. Bits 0-11 and 12-23: the current along x and z (4 mm/s); 24-31: by how much less than the whole rise a flood rises here (1/127 of it; under 0: by more)
pub fn current(v: Vec2, less: f32) -> u32 { let g = |v: f32| (v * 250.0).round().clamp(-2047.0, 2047.0) as i32 as u32 & 0xfff; g(v.x) | g(v.y) << 12 | ((less * 127.0).round().clamp(-127.0, 127.0) as i32 as u32) << 24 }
/// how a surface that slopes is told in the last number of a water. Bits 0-11: by how much it falls in all (cm); 12-15: how steep it is at the most, 8 * (k / 15)^2. 0: it is level
pub fn slopes(fall: f32, steep: f32) -> u32 { ((fall * 100.0 - 1e-3).ceil().clamp(1.0, 4095.0) as u32) | (((steep.max(0.0) / 8.0).sqrt() * 15.0 - 1e-3).ceil().clamp(1.0, 15.0) as u32) << 12 }
/// by how much less than the whole rise a flood rises in a cell
pub fn less(v: u32) -> f32 { (v as i32 >> 24) as f32 / 127.0 }
/// the water over one place: how high it stands, at the most that its waves make of it, and how fast it goes (m/s). None: nobody knows, which is not the same as at rest
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Pool { pub level: f32, pub speed: Option<f32> }
/// One water over one place at one moment: its number in the plan, how high it stands there at rest and just now, where its bottom is, and whether one can see its surface there
#[derive(Clone, Copy, Debug)] pub struct Stand { pub sheet: usize, pub rest: f32, pub top: f32, pub bed: f32, pub open: bool }
/// what else the last number of the mask says: this water stands there only in a flood; the flood takes its place; it is not there now. Bits 16-28: how far the flood has risen (mm), or how cloudy the water has grown (0.001 per m)
pub const HIGH: u32 = 1 << 31; pub const DROWNED: u32 = 1 << 30; pub const GONE: u32 = 1 << 29;
/// how far behind the line of its cliffs a round water still counts (m): into the deepest notch and corner of theirs. Farther in its caves have cells of their own. The same number stands in wetCell (field.wgsl, trace.wgsl)
pub const RIM: f32 = 12.0;
/// so far into its caves the waves of the sea are felt (m)
pub const CALM: f32 = 80.0;
/// points of the shore of a round water
pub const ROUND: usize = 256;
impl Water {
    /// the open sea: its outline is no field of cells but a table of half widths round its middle (Plan::sea)
    pub fn round(&self) -> bool { self.mask[0] > 0 && !self.celled() }
    /// is it kept as cells? Only then do the marks hold rows of them (the same in field.wgsl)
    pub fn celled(&self) -> bool { self.mask[2] > 0 }
    /// the middle of a round water
    pub fn middle(&self, marks: &[u32]) -> Vec3 { let o = self.mask[0] as usize - 1; vec3(f32::from_bits(marks[o]), self.level, f32::from_bits(marks[o + 1])) }
    /// how far a place lies behind the shore of such a water; under 0: out on it
    pub fn off(&self, marks: &[u32], x: f32, z: f32) -> f32 { let o = self.mask[0] as usize - 1; let g = |k: usize| f32::from_bits(marks[o + k]); let n = self.mask[1] as usize; let (u, v) = (x - g(0), z - g(1)); let a = (v.atan2(u) / std::f32::consts::TAU + 1.0) * n as f32; let i = a as usize; (u * u + v * v).sqrt() - g(2 + i % n) - (g(2 + (i + 1) % n) - g(2 + i % n)) * a.fract() }
    /// the length of the shore of a round water, from its table alone
    pub fn coast(&self, marks: &[u32]) -> f32 { let o = self.mask[0] as usize + 1; let n = self.mask[1] as usize; marks[o..o + n].iter().map(|r| f32::from_bits(*r)).sum::<f32>() / n as f32 * std::f32::consts::TAU }
    /// how much of its waves is left `off` metres behind its shore: they die in the caves, and at CALM there is nothing left of them (sea.wgsl, calmed)
    pub fn calmed(off: f32) -> f32 { let end = (-CALM / 25.0f32).exp(); (((-off.max(0.0) / 25.0).exp() - end) / (1.0 - end)).max(0.0) }
    /// half the height of its great waves out in the open (m); 0: it has none
    pub fn amp(&self) -> f32 { (self.flow - 1.0).max(0.0) * 0.45 }
    /// the flood rises by so much more or less: `rise` in all (m; 0: there is none), `cloud`: how cloudy the streams are before (per m)
    pub fn surge(&mut self, rise: f32, cloud: f32) { let m = self.mask[3]; if m & (HIGH | DROWNED) == 0 { return; } let was = (m >> 16 & 0x1fff) as f32 * 0.001; let set = |v: f32| ((v * 1000.0).round().clamp(0.0, 8191.0) as u32) << 16; if m & HIGH != 0 { let now = set(rise); let d = (now >> 16) as f32 * 0.001 - was; self.level += d; self.hi.y += d; /* the more it carries, the browner */ let k = (rise / 0.4).clamp(0.0, 1.0); self.murk = 1.0 + 3.0 * k; self.tint = vec3(0.56, 0.62, 0.52).lerp(vec3(0.80, 0.69, 0.53), k); self.mask[3] = m & 0x8000_ffff | now | if now == 0 { GONE } else { 0 }; } else { /* no rain clouds the sea */ if self.flow <= 1.0 { self.tint = vec3(0.42, 0.66, 0.60).lerp(vec3(0.56, 0.62, 0.52), (cloud * 2.0).min(1.0)); } self.mask[3] = m & 0x4000_ffff | set(cloud) | if rise >= 0.0005 { GONE } else { 0 }; } }
    pub fn gone(&self) -> bool { self.mask[3] & GONE != 0 }
    /// how much higher than the level a cell stands now. A flood does not rise by the same everywhere: what it has not made of its share yet stands over the level (`current`)
    fn up(&self, marks: &[u32], k: usize) -> f32 { let at = (self.mask[0] - 1) as usize + k; match marks.get(at) { None | Some(0) => 0.0, Some(v) => { let y = ((v & 0xffff) as f32 - 32768.0) * 0.001; if self.mask[3] & HIGH == 0 { y } else { y + self.left() * less(marks.get(at + (self.mask[1] * self.mask[2]) as usize).copied().unwrap_or(0)) } } } }
    /// how far a flood still has to rise to its highest stand
    fn left(&self) -> f32 { self.hi.y - 0.02 - self.level - (self.mask[3] >> 16 & 0x1fff) as f32 * 0.001 }
    /// how high the surface stands at rest over a place, smooth from cell to cell: what `wetUp` in field.wgsl says, for the picture and all that feels the water must mean the same surface
    pub fn top(&self, marks: &[u32], x: f32, z: f32) -> f32 { if !self.celled() || self.mask[3] & 0xffff == 0 { return self.level; } let (nx, nz) = (self.mask[1] as i32, self.mask[2] as i32); let p = (vec2(x, z) - vec2(self.lo.x, self.lo.z)) / WET - 0.5; let c = p.floor(); let f = p - c; let up = |i: i32, j: i32| { let k = (c.x as i32 + i).clamp(0, nx - 1) + nx * (c.y as i32 + j).clamp(0, nz - 1); self.up(marks, k as usize) }; let row = |j: i32| up(0, j) + (up(1, j) - up(0, j)) * f.x; self.level + row(0) + (row(1) - row(0)) * f.y }
    /// the water over or under a place: height of its surface at rest, height of its bottom (at least so deep), and whether one can see that surface there. `marks`: those of its plan
    pub fn over(&self, marks: &[u32], x: f32, z: f32) -> Option<(f32, f32, bool)> { self.column(marks, x, z).map(|c| (c.0, c.1.x, c.2)) }
    /// the same, with the bottom from the least to the most that its rounded depth allows (`wetFloor` in flow.wgsl)
    fn column(&self, marks: &[u32], x: f32, z: f32) -> Option<(f32, Vec2, bool)> { /* a sheet has its near edge and not its far one: exactly on the line between two there is one of them, not none */ if x < self.lo.x || x >= self.hi.x || z < self.lo.z || z >= self.hi.z { return None; } if self.gone() { return None; } if self.mask[0] == 0 { return Some((self.level, Vec2::splat(self.lo.y), true)); } if self.round() { return (self.off(marks, x, z) < RIM).then_some((self.level, Vec2::splat(self.lo.y), true)); } let (i, j) = (((x - self.lo.x) / WET) as u32, ((z - self.lo.z) / WET) as u32); if i >= self.mask[1] || j >= self.mask[2] { return None; } let c = *marks.get((self.mask[0] - 1 + i + self.mask[1] * j) as usize)?; if c >> 25 & 1 == 0 || self.mask[3] & HIGH != 0 && (c >> 26) as f32 * 0.025 > (self.mask[3] >> 16 & 0x1fff) as f32 * 0.001 { return None; } let l = self.level + ((c & 0xffff) as f32 - 32768.0) * 0.001;
        if self.mask[3] & 0xffff != 0 && c >> 16 & if self.mask[3] & HIGH != 0 { 15 } else { 255 } == 0 {
            let k = self.mask[0] - 1 + i + self.mask[1] * (j + 2 * self.mask[2]);
            let gas = *marks.get(k as usize)?;
            let depth = (gas >> 18 & 127) as f32 * 0.01;
            if depth > 0.0 {
                let left = if self.mask[3] & HIGH != 0 { self.left() } else { 0.0 };
                let full = l + left + ((gas << 14) as i32 >> 26) as f32 * 0.05;
                let top = full - left * (gas >> 25) as f32 / 64.0;
                let bed = full - depth;
                if top <= bed { return None; }
                return Some((top, vec2(bed, bed + 0.01), c >> 24 & 1 == 1));
            }
        }
        /* a sheet of the flood has its depth from its highest stand (wetFloor in flow.wgsl) */ let (bed, step) = if self.mask[3] & HIGH != 0 { (l + self.left() - (c >> 16 & 15) as f32 * 0.5, 0.5) } else { (l - (c >> 16 & 255) as f32 * 0.1, 0.1) }; Some((self.top(marks, x, z), vec2(bed, bed + step).max(Vec2::splat(self.lo.y)), c >> 24 & 1 == 1)) }
}
/// a living or streaming thing made of `count` soft splats that scene_alive() places anew every frame, or (in `tufts`) of leaves placed by scene_leaf(). size = how far its splats may reach from pos (used to leave out what is not in view). For tufts par.w = distance to which all leaves are drawn
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Alive { pub pos: Vec3, pub kind: u32, pub size: Vec3, pub count: u32, pub color: Vec3, pub seed: u32, pub par: Vec4 }
/// For kind 2, glow stores the slab thickness in metres. The surrounding
/// media are looked up in the water map at each face. Otherwise this is
/// a flat sheet of glass: centre, two half axes at right angles; what lies behind it is seen through `murk` per metre of water coloured `tint`, which itself shines with `glow`; dirt 0..1
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Pane { pub c: Vec3, pub murk: f32, pub x: Vec3, pub dirt: f32, pub y: Vec3, pub glow: f32, pub tint: Vec3, pub kind: f32 }
/// something that can be heard, read or found
#[derive(Clone, Debug)] pub struct Sound { pub pos: Vec3, pub kind: &'static str, pub gain: f32, pub seed: u32 }
#[derive(Clone, Debug)] pub struct Note { pub pos: Vec3, pub title: String, pub text: String }

/// One place where water drips, seen and heard as the same drops. All of it follows from one law of time (t = the engine's seconds, `t` in the shaders): drop number n lets go of the tip at (n + phase) * period and lands `fall()` seconds later; between, the next one swells.
/// The picture is made from it by the scene (an Alive with the same numbers), the sound by sound.rs; nobody rolls dice of his own about when, nor looks for himself where: the rock never moves, so `tip` and `floor` stay; `land`, `on` and `depth` follow the water (`Plan::settle`).
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Drip { /// where the drop hangs, and the ground straight below
    pub tip: Vec3, pub floor: Vec3, /// what that ground is
    pub bare: Lands, /// where it lands now, on the ground or on water that stands over it
    pub land: Vec3, /// what it lands on
    pub on: Lands, /// depth of the water there in metres (0 if none)
    pub depth: f32, /// seconds from drop to drop (2 to 40), and what part of one is over at time 0 (0..1)
    pub period: f32, pub phase: f32, /// size of the drop against a usual one of 5 mm (0.7 to 1.3)
    pub size: f32, pub seed: u32 }
#[repr(u32)] #[derive(Clone, Copy, PartialEq, Debug)] pub enum Lands { /// bare rock or a dry block: a hard tick
    Rock = 0, /// a stalagmite, flowstone, a splash cup: rock under a film of water
    Wet = 1, /// a pool of up to 12 cm: the note of a small bubble
    Shallow = 2, /// deeper water: a low, round note
    Deep = 3, /// sand, silt, mud: hardly more than a tap
    Soft = 4, /// nowhere: the tip itself is under water, and lets nothing go
    Drowned = 5 }
impl Drip {
    /// what the picture has to know of where it lands: how far it falls (par.z) and on what (color.x)
    pub fn shows(&self, a: &mut Alive) { let h = self.tip.y - self.land.y; a.par.z = h; a.size.y = h + 0.4; a.color.x = self.on as u32 as f32; }
    /// how long a drop is in the air
    pub fn fall(&self) -> f32 { ((self.tip.y - self.land.y).max(0.0) * 2.0 / 9.81).sqrt() }
    /// where it lands in these waters: on the first surface below the tip, if one can be seen there. Water under the ground it would fall to, or in another passage above, is none of its business
    fn meets(&self, waters: &[Water], marks: &[u32]) -> (Vec3, Lands, f32) {
        let mut top = self.floor.y + 0.004; let mut wet = false; for w in waters { let Some((l, bed, open)) = w.column(marks, self.tip.x, self.tip.z) else { continue }; if l > self.tip.y - 0.05 { if bed.y < self.tip.y { return (self.tip, Lands::Drowned, 0.0); } } else if open && l > top { top = l; wet = true; } }
        if !wet { return (self.floor, self.bare, 0.0); } let deep = top - self.floor.y; (vec3(self.tip.x, top, self.tip.z), if deep < 0.12 { Lands::Shallow } else { Lands::Deep }, deep)
    }
    /// seconds since the last drop let go
    pub fn since(&self, t: f32) -> f32 { (t / self.period - self.phase).rem_euclid(1.0) * self.period }
    /// the first moment after t at which a drop lands
    pub fn next_landing(&self, t: f32) -> f32 { let k = (self.phase * self.period + self.fall()).rem_euclid(self.period); let n = ((t - k) / self.period).floor(); /* the division may round over a whole number, either way */ (0..3).map(|i| k + (n + i as f32) * self.period).find(|l| *l > t).unwrap_or(t + self.period) }
}

#[derive(Clone, Copy, Debug)] pub struct Aabb { pub lo: Vec3, pub hi: Vec3 }
impl Aabb { pub fn around(c: Vec3, r: Vec3) -> Self { Aabb { lo: c - r, hi: c + r } } pub fn hits(&self, lo: Vec3, hi: Vec3) -> bool { self.lo.cmple(hi).all() && self.hi.cmpge(lo).all() } pub fn has(&self, p: Vec3) -> bool { p.cmpge(self.lo).all() && p.cmple(self.hi).all() } pub fn grow(&self, m: f32) -> Self { Aabb { lo: self.lo - m, hi: self.hi + m } } }

pub const SIGHTS: usize = 2000;
/// A leak into a bund with a float-operated return. Addresses are offsets
/// into marks, which survive culling even if only one end is in the field.
#[derive(Clone)]
pub struct Sump {
    pub phase: f32,
    pub capacity: f32, // cubic metres between the float switches
    pub inflow: f32,   // cubic metres per second
    pub pump: f32,
    pub sheets: Vec<(u32, f32, f32)>, // mark, rest level, signed inverse area
}
impl Sump {
    /// The world is at rest unless the player disturbs it: what leaks out is
    /// pumped back as fast, and the level stands still.
    fn volume(&self) -> f32 { self.capacity * self.inflow / self.pump }
}
impl Plan {
    pub fn balance(&mut self) -> bool {
        let mut changed = false;
        for sump in &self.sumps {
            let volume = sump.volume();
            for &(mark, rest, share) in &sump.sheets {
                let Some(w) = self.waters.iter_mut().find(|w| w.mask[0] == mark) else { continue };
                let level = rest + volume * share;
                if level != w.level {
                    w.level = level;
                    w.hi.y = level + 0.02;
                    changed = true;
                }
            }
        }
        changed
    }
}
/// Closed circulation. Metres, seconds and cubic metres per second.
/// The horizontal extent of the grille is a radius, the outlet a full width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pump {
    pub intake: Vec3, pub reach: f32,
    pub mouth: Vec3, pub dir: Vec3, pub width: f32, pub flow: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Circuit {
    pub pump: Pump, pub from: usize, pub to: usize, pub exit: Vec3, pub end: Vec3,
}
impl Circuit {
    pub fn near(&self, eye: Vec3) -> bool {
        let a=self.pump.intake;
        let b=self.pump.mouth;
        eye.clamp(a.min(b),a.max(b)).distance(eye) < 10.25
    }
}
impl Pump {
    pub fn circuit(&self, plan: &Plan) -> Option<Circuit> {
        if !(self.flow>0. && self.width>0. && self.reach>0.) {return None;}
        let dir=self.dir.try_normalize()?;
        let in_water=|q: Vec3| plan.waters.iter().enumerate().find_map(|(i,w)| {
            let (top,bed,open)=w.over(&plan.marks,q.x,q.z)?;
            (open && q.y<=top && q.y>=bed-0.02).then_some((i,top))
        });
        let (from,_)=in_water(self.intake)?;
        // A rectangular free outlet at critical depth. The pump supplies
        // the head. The flight, including all collisions, belongs to strands.
        let exit=dir*(9.81*self.flow/self.width).cbrt();
        for j in 0..=240 {
            let t=j as f32/60.;
            let mut end=self.mouth+exit*t-Vec3::Y*(4.905*t*t);
            if let Some((to,surface))=in_water(end) {
                end.y=surface;
                return Some(Circuit{pump:*self,from,to,exit,end});
            }
        }
        None
    }
}

#[derive(Default, Clone)] pub struct Plan { pub things: Vec<crate::moving::Hinge>, pub waves: Option<std::sync::Arc<crate::waves::Chart>>, pub groves: Vec<std::sync::Arc<crate::lvt::growth::Grove>>, pub trials: Vec<crate::lvt::Instance>, pub prims: Vec<Prim>, pub lights: Vec<Light>, pub waters: Vec<Water>, /// the outlines of the waters that have one (Water::mask)
    pub marks: Vec<u32>, pub alive: Vec<Alive>, pub tufts: Vec<Alive>, pub panes: Vec<Pane>, pub sounds: Vec<Sound>, pub notes: Vec<Note>, pub drips: Vec<Drip>, /// what grows here (casts.rs): the recipes of the bodies that prims of kind Cast name. They are made beside the game, the nearest first, and appear when they are done
    pub bodies: Vec<crate::casts::Recipe>, /// grown bodies in their places, for scenes that keep a plan: whoever hands the plan out turns them into solids (Set::lay)
    pub sets: Vec<Set>, /// for the finder: what was built, where, and how big
    pub named: Vec<(String, Vec3, f32)>, /// where mist lies (mist.rs)
    /// some grown bodies far off are still shown by their plain shapes: the plan is asked for once more
    pub rest: bool,
    /// asked for somebody who stands in the middle of the place and has seen nothing of it yet: what he cannot see from there may come later (rest)
    pub arrive: bool,
    /// how much of what he sees from there goes on beyond the end of this plan (0 to 1)
    pub open: f32,
    /// and in which directions (of SIGHTS all round)
    pub ends: Vec<Vec3>,
    /// Potential paths and the lines still flowing at the present flood level.
    pub falls: Vec<crate::fall::Fall>, pub supplies: Vec<crate::fall::Supply>,
    /// the waters as they stand without a flood, once there has been one (surge)
    pub calm: Vec<Water>,
    pub sumps: Vec<Sump>,
    pub pumps: Vec<Pump>, pub circuits: Vec<Circuit>,
    pub mist: Option<crate::mist::Mist>,
    /// Optional world-space rock map, appended after the water and mist in idx.
    pub geology: Vec<u32>,
    /// heights of the open land, after the rock map in idx (threshold.rs)
    pub ground: Vec<u32> }
impl Plan {
    pub fn ground_offset(&self, indices: usize) -> u32 {
        if self.ground.is_empty() { return 0; }
        (indices + self.marks.len() + self.mist.as_ref().map_or(0, |m| m.cells.len()) + self.geology.len()) as u32
    }
    /// virgin rock in a solid world: under open land it ends a little under it (field.wgsl, openGround)
    pub fn virgin(&self, p: glam::Vec3) -> f32 {
        if self.ground.is_empty() { return -50.0; }
        let w = &self.ground;
        let f = |k: u32| f32::from_bits(w[k as usize]);
        let n = w[3];
        let q = ((glam::vec2(p.x, p.z) - glam::vec2(f(0), f(1))) / f(2)).clamp(glam::Vec2::ZERO, glam::Vec2::splat(n as f32 - 1.001));
        let i = q.as_uvec2();
        let t = q - q.floor();
        let k = 4 + i.x + n * i.y;
        let h = (f(k) * (1.0 - t.x) + f(k + 1) * t.x) * (1.0 - t.y) + (f(k + n) * (1.0 - t.x) + f(k + n + 1) * t.x) * t.y;
        ((p.y - h + 0.2) * 0.8).clamp(-50.0, 50.0)
    }
    pub fn geology_offset(&self, indices: usize) -> u32 {
        if self.geology.is_empty() { return 0; }
        (indices + self.marks.len() + self.mist.as_ref().map_or(0, |m| m.cells.len())) as u32
    }
}
/// one grown body in its place, and the plain solids that stand there until it is made
#[derive(Clone)] pub struct Set { pub tint: f32, pub r: crate::casts::Recipe, pub pos: Vec3, pub rot: Quat, pub scale: f32, pub mat: u32, pub until: Vec<Prim> }
impl Set { pub fn lay(&self, a: &Aabb, o: &mut Plan) { if !a.grow(2.5).has(self.pos) { return; } match crate::casts::get(self.r.key) { Some(b) => { let p = Prim::cast(self.r.key, self.pos, self.rot, self.scale, b.lo, b.hi).mat(self.mat).tag(0.0, self.tint).layer(6); /* after all digging: what is dug later would cut it */ if a.hits(p.lo, p.hi) { o.bodies.push(self.r.clone()); o.prims.push(p); } } None => o.prims.extend(self.until.iter().filter(|p| a.hits(p.lo, p.hi)).cloned()) } } }
impl Plan {
    pub fn add(&mut self, p: Prim) -> &mut Self { self.prims.push(p); self }
    /// a water with an outline of its own, row by row along x; behind it, as large again, its current (`current`): nothing if none is given
    pub fn mark(&mut self, mut w: Water, nx: usize, nz: usize, cells: &[u32]) { w.mask = [self.marks.len() as u32 + 1, nx as u32, nz as u32, w.mask[3]]; self.marks.extend(cells); self.marks.resize(w.mask[0] as usize - 1 + nx * nz * if w.mask[3] & 0xffff != 0 { 3 } else { 2 }, 0); self.waters.push(w); }
    /// the open sea round `c`; `shore`: how far it is from there to the cliffs in one direction. It is always the first of all waters: there the card looks for it (shaders/sea.wgsl)
    pub fn sea(&mut self, mut w: Water, c: Vec3, shore: impl Fn(Vec3) -> f32) { w.mask = [self.marks.len() as u32 + 1, ROUND as u32, 0, 0]; self.marks.extend([c.x.to_bits(), c.z.to_bits()]); let mut far = 0.0f32; for k in 0..ROUND { let a = k as f32 / ROUND as f32 * std::f32::consts::TAU; let r = shore(vec3(a.cos(), 0.0, a.sin())); far = far.max(r); self.marks.push(r.to_bits()); } let e = vec3(far + RIM, 0.0, far + RIM); w.lo = vec3(c.x, w.lo.y, c.z) - e; w.hi = vec3(c.x, w.hi.y, c.z) + e; /* and next come those of its caves: who looks for the sea (seaOver in sea.wgsl) need not go through all pools */ let (a, b): (Vec<Water>, Vec<Water>) = self.waters.drain(..).partition(|w| w.flow > 1.0); self.waters.push(w); self.waters.extend(a); self.waters.extend(b); }
    /// that sea, if it lies near
    /// does daylight from over that sea reach into this box?
    pub fn day(&self, a: &Aabb) -> bool { self.open_sea().is_some_and(|w| { let (c, e) = ((a.lo + a.hi) * 0.5, (a.hi - a.lo) * 0.5); w.off(&self.marks, c.x, c.z) < 70.0 + e.x.hypot(e.z) }) }
    pub fn open_sea(&self) -> Option<&Water> { self.waters.first().filter(|w| w.round() && w.flow > 1.0) }
    /// Shared by the swimmer, the hull, sound and the height patch sent to the card.
    pub fn swell(&self, p: Vec3, t: f32) -> Option<f32> {
        Some(self.waves.as_ref()?.height(vec2(p.x,p.z),t))
    }
    /// All water over and under a place as it stands at the moment `t`: the one answer to how high water is, for the eye, the body, the ear and the places to come back to. `felt`: what the card found of the small waves there (flow::stands); the sea has its own, and what legs do to it is only painted on it
    pub fn stand<'a>(&'a self, x: f32, z: f32, t: f32, felt: Option<(f32, f32)>) -> impl Iterator<Item = Stand> + 'a { let sea = self.open_sea().is_some(); let mut lift = None; self.waters.iter().enumerate().filter_map(move |(sheet, w)| { let (rest, bed, open) = w.over(&self.marks, x, z)?; let top = if w.flow <= 1.0 { crate::flow::stands(rest, felt) } else if sea { rest + *lift.get_or_insert_with(|| self.swell(vec3(x, rest, z), t).unwrap_or(0.0)) } else { rest }; Some(Stand { sheet, rest, top, bed, open }) }) }
    /// so high the sea can stand here in its greatest waves (over `rest`): none of them adds up to more
    pub fn crest(&self, s: &Stand, x: f32, z: f32) -> f32 { let w = &self.waters[s.sheet]; if w.flow <= 1.0 { return s.top; } s.rest + self.waves.as_ref().map_or(crate::waves::HIGH, |q| 0.15 + q.crest(vec2(x,z))) }
    /// A rest trough is no refuge. Reject even a hand-set checkpoint
    /// if the feet or the ground within a step can be swept by a crest.
    pub fn in_swell(&self, p: Vec3) -> bool {
        let Some(chart) = &self.waves else {return false};
        [Vec2::ZERO,Vec2::X,-Vec2::X,Vec2::Y,-Vec2::Y].into_iter().any(|d| {
            let q = vec2(p.x,p.z)+d*0.45;
            let reach = chart.crest(q);
            reach>0.12 && self.waters.iter().filter(|w| w.flow>1.).any(|w|
                w.over(&self.marks,q.x,q.y).is_some_and(|(y,bed,_)|
                    p.y>=bed-0.6 && p.y<y+0.15+reach))
        })
    }
    /// the waters of another plan, with their outlines
    pub fn pour(&mut self, o: &Plan) { if self.waves.is_none() { self.waves = o.waves.clone(); } let at = self.marks.len() as u32; self.marks.extend(&o.marks);
        self.pumps.extend_from_slice(&o.pumps);
        self.sumps.extend(o.sumps.iter().cloned().map(|mut s| {
            for (mark, _, _) in &mut s.sheets { *mark += at; }
            s
        }));
        self.waters.extend(o.waters.iter().map(|w| { let mut w = *w; if w.mask[0] > 0 { w.mask[0] += at; } w })); }
    /// how fast the plan lets this water run over a place (m/s): the most in the nine cells round it, for the current changes from one to the next. Where no currents are kept it is at rest
    pub fn drift(&self, w: &Water, p: Vec3) -> f32 { let n = w.mask[1] as i32 * w.mask[2] as i32; if !w.celled() { return 0.0; } let (i, j) = (((p.x - w.lo.x) / WET).floor() as i32, ((p.z - w.lo.z) / WET).floor() as i32); let mut most = 0.0f32; for (x, z) in (-1..=1).flat_map(|z| (-1..=1).map(move |x| (i + x, j + z))) { if x < 0 || z < 0 || x >= w.mask[1] as i32 || z >= w.mask[2] as i32 { continue; } let c = self.marks.get((w.mask[0] as i32 - 1 + n + x + w.mask[1] as i32 * z) as usize).copied().unwrap_or(0); most = most.max(vec2(((c << 20) as i32 >> 20) as f32, ((c << 8) as i32 >> 20) as f32).length() * 0.004); } most }
    /// the highest water this place lies in at rest, for all that is made before anybody is there: which, and how high its surface stands here. `slack`: how far under its bottom still counts (m)
    pub fn wet_at(&self, p: Vec3, slack: f32) -> Option<(&Water, f32)> { self.waters.iter().filter_map(|w| { let (l, b, _) = w.over(&self.marks, p.x, p.z)?; (p.y < l && p.y > b - slack).then_some((w, l)) }).max_by(|a, b| a.1.total_cmp(&b.1)) }
    /// The drops land on the water as it stands now, for a flood rises over dry ground and drowns tips. `now`: the engine's seconds, or None if nobody has seen or heard them yet. A drop that is in the air keeps the landing it let go for, so that picture, sound and ring of it are one, and none is counted twice or left out. Gives which of `alive` have changed, and whether some still have to wait for their drop
    pub fn settle(&mut self, now: Option<f32>) -> (Vec<usize>, bool) {
        let mut new = vec![]; let mut owed = false; for (i, d) in self.drips.iter().enumerate() { let (land, on, deep) = d.meets(&self.waters, &self.marks); if on == d.on && (land.y - d.land.y).abs() < 0.002 { continue; } if now.is_some_and(|t| d.on != Lands::Drowned && d.since(t) < d.fall() + 0.12) { owed = true; continue; } new.push((i, land, on, deep)); }
        if new.is_empty() { return (vec![], owed); } let seen: std::collections::HashMap<[u32; 3], usize> = self.alive.iter().enumerate().map(|(i, a)| (a.pos.to_array().map(f32::to_bits), i)).collect(); let mut out = vec![]; for (i, land, on, deep) in new { let d = &mut self.drips[i]; (d.land, d.on, d.depth) = (land, on, deep); if let Some(k) = seen.get(&d.tip.to_array().map(f32::to_bits)) { d.shows(&mut self.alive[*k]); out.push(*k); } } (out, owed)
    }
    /// This plan takes the place of `old` at the moment `now`, while drops fall. A drip is the same one if it comes from the same crack (`seed`) and keeps its time: a drop of it that is in the air goes on to where it was going, whatever this plan says of the water there, or it could land just before the last picture ended and never be seen or heard, or land twice. Says whether some still wait to be settled
    pub fn succeed(&mut self, old: Option<&Plan>, now: f32) -> bool {
        self.settle(None); let Some(old) = old else { return false }; let was: std::collections::HashMap<u32, &Drip> = old.drips.iter().map(|d| (d.seed, d)).collect(); let at: std::collections::HashMap<[u32; 3], usize> = self.alive.iter().enumerate().filter(|a| a.1.kind == 3).map(|(i, a)| (a.pos.to_array().map(f32::to_bits), i)).collect(); let mut owed = false;
        for d in &mut self.drips { let Some(o) = was.get(&d.seed) else { continue }; if o.on == Lands::Drowned || o.since(now) >= o.fall() + 0.12 || (o.period, o.phase) != (d.period, d.phase) || o.tip.distance(d.tip) > 0.01 { continue; } let k = at.get(&d.tip.to_array().map(f32::to_bits)); *d = Drip { floor: d.floor, bare: d.bare, ..**o }; if let Some(k) = k { self.alive[*k].pos = d.tip; d.shows(&mut self.alive[*k]); } owed = true; } owed
    }
    /// keep only what touches the box, give ids, put in building order. The engine calls this after plan().
    pub fn finish(&mut self, a: &Aabb) {
        self.things.retain(|h|a.grow(3.5).has(h.pivot));
        self.things.sort_by_key(|h|h.key);
        self.things.dedup_by_key(|h|h.key);
        self.prims.retain(|p| a.hits(p.lo, p.hi)); ordered(&mut self.prims);
        self.lights.retain(|l| l.kind == 3 || a.grow(l.reach).has(l.pos)); self.lights.sort_by_key(|l| hash(&[l.pos.x.to_bits(), l.pos.y.to_bits(), l.pos.z.to_bits()])); self.lights.dedup_by_key(|l| hash(&[l.pos.x.to_bits(), l.pos.y.to_bits(), l.pos.z.to_bits()])); /* a round one is a table for others too: open_seas has said whether it is needed (caverns_basin.rs) */ self.waters.retain(|w| w.round() || a.hits(w.lo, w.hi)); for v in [&mut self.alive, &mut self.tufts] { v.retain(|q| a.hits(q.pos - q.size, q.pos + q.size)); v.sort_by_key(|q| hash(&[q.pos.x.to_bits(), q.pos.y.to_bits(), q.pos.z.to_bits(), q.kind, q.seed])); v.dedup_by_key(|q| hash(&[q.pos.x.to_bits(), q.pos.y.to_bits(), q.pos.z.to_bits(), q.kind, q.seed])); } self.panes.retain(|q| { let e = q.x.abs() + q.y.abs(); a.hits(q.c - e, q.c + e) }); self.lights.sort_by_key(|l| (l.kind != 3) as u32);
        let k = |d: &Drip| hash(&[d.tip.x.to_bits(), d.tip.y.to_bits(), d.tip.z.to_bits()]); let b = a.grow(1.0); self.drips.retain(|d| b.has(d.tip) || b.has(d.land)); self.drips.sort_by_key(k); self.drips.dedup_by_key(|d| k(d)); let mut had = std::collections::HashSet::new(); self.bodies.retain(|b| had.insert(b.key));
        self.pumps.retain(|p| a.hits(p.intake.min(p.mouth)-Vec3::splat(p.reach),p.intake.max(p.mouth)+Vec3::splat(p.width)));
        self.falls.retain(|f| { let (l, h) = f.bounds(); a.hits(l, h) }); self.falls.sort_by_key(|f| f.key()); self.falls.dedup_by_key(|f| f.key()); self.meet();
    }
    pub fn impacts(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.supplies.iter().flat_map(|f| {
            let depth = move |v: f32| {
                let power = 0.5 * f.jet.q * (v * v - 0.36).max(0.0);
                0.085 * power / (power + 32.0)
            };
            f.hits.iter().map(move |h| (h.p, -depth(h.v)))
                .chain(f.wet.then(|| (f.end, depth(f.speed))))
        }).chain(self.circuits.iter().filter_map(|run| {
            let h=run.pump.mouth.y-run.end.y;
            let watts=500.*run.pump.flow*(run.exit.length_squared()+19.62*h);
            (h>0.).then(|| (run.end,0.085*watts/(watts+32.)))
        }))
    }
    pub fn meet(&mut self) {
        self.circuits=self.pumps.iter().filter_map(|p|p.circuit(self)).collect();
        for run in &self.circuits {
            for i in [run.from,run.to] {
                let w=&mut self.waters[i];
                if w.flow<=1. { w.flow=0.; }
                if !w.celled() {continue;}
                let n=(w.mask[1]*w.mask[2]) as usize;
                let start=w.mask[0] as usize-1+n;
                // Preserve the flood share in the top byte.
                for v in &mut self.marks[start..start+n] {*v &= 0xff000000;}
            }
        }
        let mut new = vec![]; for f in &self.falls { let (l, h) = f.bounds(); let near: Vec<&Water> = self.waters.iter().filter(|w| !w.gone() && w.lo.x <= h.x && w.hi.x >= l.x && w.lo.z <= h.z && w.hi.z >= l.z && w.lo.y <= h.y).collect(); new.extend(f.supply(&|p| near.iter().filter_map(|w| { let (l, b, open) = w.over(&self.marks, p.x, p.z)?; (open && p.y < l && p.y > b - 0.05).then_some(l) }).min_by(|a, b| a.total_cmp(b)))); } self.supplies = new; }
    /// The flood stands so high now (Water::surge), and all that falls ends at it. Always from the waters as they are without one: so it is the same however the flood came there
    pub fn surge(&mut self, rise: f32, cloud: f32) { if self.calm.len() != self.waters.len() { self.calm = self.waters.clone(); } for (w, c) in self.waters.iter_mut().zip(&self.calm) { *w = *c; w.surge(rise, cloud); } self.meet(); }
}
/// The order in which solids are put together. It is part of the shape: a hollow dug before a bank is laid down leaves another rock than one dug after it, and even two hollows that melt into one another do. So whoever puts solids together, for the picture or to ask where the ground is, does it by this one order; and the same solid twice is one
pub fn ordered(v: &mut Vec<Prim>) { for p in v.iter_mut() { p.id = hash_prim(p); } let k = |p: &Prim| ((p.layer as u64) << 32) | p.id as u64; v.sort_by_key(k); v.dedup_by_key(|p| k(p)); }
fn hash_prim(p: &Prim) -> u32 { hash(&[p.kind, p.pos.x.to_bits(), p.pos.y.to_bits(), p.pos.z.to_bits(), p.size.x.to_bits(), p.size.y.to_bits(), p.size.z.to_bits(), p.rot.x.to_bits(), p.rot.y.to_bits(), p.rot.z.to_bits(), p.mat, p.op, p.round.to_bits(), p.seed]) }

// ---- chance, and places without a lattice
pub fn hash(v: &[u32]) -> u32 { let mut h = 0x9e37_79b9u32; for &x in v { h ^= x; h = h.wrapping_mul(0x85eb_ca6b); h ^= h >> 13; h = h.wrapping_mul(0xc2b2_ae35); h ^= h >> 16; } h }
#[derive(Clone)] pub struct Rng(u64);
impl Rng {
    pub fn new(v: &[u32]) -> Self { let a = hash(v); let b = hash(&[a, 77]); Rng(((a as u64) << 32 | b as u64) | 1) }
    pub fn u(&mut self) -> u32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32 }
    pub fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn int(&mut self, a: i32, b: i32) -> i32 { a + (self.f() * (b - a + 1) as f32) as i32 }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
    /// bell curve: mostly near m, now and then far off. Real sizes are like this; use it instead of range for anything built or grown.
    pub fn about(&mut self, m: f32, sd: f32) -> f32 { let s: f32 = (0..6).map(|_| self.f()).sum::<f32>() - 3.0; m + s * sd * 1.414 }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[(self.f() * v.len() as f32) as usize % v.len()] }
    pub fn dir2(&mut self) -> Vec3 { let a = self.f() * std::f32::consts::TAU; vec3(a.cos(), 0.0, a.sin()) }
    pub fn dir(&mut self) -> Vec3 { let z = self.range(-1.0, 1.0); let a = self.f() * std::f32::consts::TAU; let r = (1.0 - z * z).sqrt(); vec3(r * a.cos(), z, r * a.sin()) }
}
/// Scattered sites over endless ground, none closer than `gap` to another, no rows and no columns to be found in them. Deterministic, and the same whatever area you ask about.
/// Returns (position with y = 0, key). Average spacing is about 1.35 x gap.
pub fn sites(seed: u32, gap: f32, a: &Aabb) -> Vec<(Vec3, u32)> {
    // candidates of falling priority in hash buckets; a candidate stands if no neighbour of higher priority is too close (two rounds settle it)
    let c = gap; let get = |i: i32, j: i32| -> Vec<(Vec3, u32, u32)> { (0..3u32).map(|n| { let k = hash(&[seed, i as u32, j as u32, n]); (vec3((i as f32 + (hash(&[k, 1]) >> 8) as f32 / 16777216.0) * c, 0.0, (j as f32 + (hash(&[k, 2]) >> 8) as f32 / 16777216.0) * c), k, hash(&[k, 3])) }).collect() };
    let near = |i: i32, j: i32, r: i32| -> Vec<(Vec3, u32, u32)> { let mut v = vec![]; for y in -r..=r { for x in -r..=r { v.extend(get(i + x, j + y)); } } v };
    let first = |p: &(Vec3, u32, u32)| -> bool { let (i, j) = ((p.0.x / c).floor() as i32, (p.0.z / c).floor() as i32); near(i, j, 1).iter().all(|q| q.1 == p.1 || q.0.distance_squared(p.0) > gap * gap || q.2 < p.2) };
    let mut out = vec![]; let (i0, i1, j0, j1) = ((a.lo.x / c).floor() as i32, (a.hi.x / c).floor() as i32, (a.lo.z / c).floor() as i32, (a.hi.z / c).floor() as i32);
    for j in j0..=j1 { for i in i0..=i1 { for p in get(i, j) {
        if p.0.x < a.lo.x || p.0.x > a.hi.x || p.0.z < a.lo.z || p.0.z > a.hi.z { continue; }
        let won = first(&p); let ok = won || { let ns = near(i, j, 1); let close: Vec<_> = ns.iter().filter(|q| q.1 != p.1 && q.0.distance_squared(p.0) <= gap * gap).collect(); close.iter().all(|q| !first(q)) && close.iter().filter(|q| q.2 > p.2).all(|_| false) };
        if ok { out.push((p.0, p.1)); } } } }
    out
}
/// neighbours joined as nature joins them (relative neighbourhood graph: an edge stands unless a third site is nearer to both ends). Pairs are (a, b) with a.1 < b.1; ask with an area grown by 3 gaps.
pub fn links(s: &[(Vec3, u32)], max: f32) -> Vec<(usize, usize)> {
    let mut out = vec![]; for i in 0..s.len() { for j in 0..s.len() { if s[i].1 >= s[j].1 { continue; } let d = s[i].0.distance_squared(s[j].0); if d > max * max { continue; } if (0..s.len()).any(|k| k != i && k != j && s[k].0.distance_squared(s[i].0) < d && s[k].0.distance_squared(s[j].0) < d) { continue; } out.push((i, j)); } } out
}
/// smooth value noise in -1..1, continuous over the whole world
pub fn noise(p: Vec3, seed: u32) -> f32 {
    let i = p.floor(); let f = p - i; let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); let h = |x: i32, y: i32, z: i32| (hash(&[seed, (i.x as i32 + x) as u32, (i.y as i32 + y) as u32, (i.z as i32 + z) as u32]) >> 8) as f32 / 8388608.0 - 1.0;
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(l(h(0, 0, 0), h(1, 0, 0), w.x), l(h(0, 1, 0), h(1, 1, 0), w.x), w.y), l(l(h(0, 0, 1), h(1, 0, 1), w.x), l(h(0, 1, 1), h(1, 1, 1), w.x), w.y), w.z)
}
#[cfg(test)] mod drip_law { use super::*;
    /// a sheet over 4 m, level and bottom; `flood`: there only in a flood
    fn pool(level: f32, low: f32, flood: bool) -> Water { let mut w = Water { lo: vec3(-2.0, low, -2.0), level, hi: vec3(2.0, level + 0.02, 2.0), murk: 0.1, tint: Vec3::ONE, flow: 0.0, mask: [0, 0, 0, if flood { HIGH } else { 0 }] }; w.surge(0.0, 0.0); w }
    fn drip(tip: f32, period: f32, phase: f32) -> (Drip, Alive) { let d = Drip { tip: vec3(0.1, tip, 0.1), floor: vec3(0.1, 0.0, 0.1), bare: Lands::Rock, land: vec3(0.1, 0.0, 0.1), on: Lands::Rock, depth: 0.0, period, phase, size: 1.0, seed: 0 }; let mut a: Alive = Zeroable::zeroed(); a.pos = d.tip; a.par = vec4(period, phase, 0.0, 1.0); d.shows(&mut a); (d, a) }
    /// a drop falls on the first water below its tip and above the ground; what lies in a passage above or under the ground is not in its way
    #[test] fn drops_land_on_the_first_water() { for (waters, y, on) in [(vec![], 0.0, Lands::Rock), (vec![pool(4.4, 3.5, false)], 0.0, Lands::Rock), (vec![pool(-1.0, -2.0, false)], 0.0, Lands::Rock), (vec![pool(0.08, -0.1, false), pool(4.4, 3.5, false)], 0.08, Lands::Shallow), (vec![pool(0.5, 0.0, false), pool(4.4, 3.5, false), pool(-1.0, -2.0, false)], 0.5, Lands::Deep), (vec![pool(3.2, 0.0, false)], 3.0, Lands::Drowned)] { let (d, a) = drip(3.0, 5.0, 0.0); let mut p = Plan { waters, drips: vec![d], alive: vec![a], ..Default::default() }; p.settle(None); let (d, a) = (p.drips[0], p.alive[0]); println!("{} waters: lands at {:.2} on {:?}", p.waters.len(), d.land.y, d.on); assert!(d.on == on && (d.land.y - y).abs() < 1e-5 && (a.par.z - (3.0 - y)).abs() < 1e-5 && a.color.x == on as u32 as f32); } }
    /// A flood rises over the ground, drowns the tip and falls again. The landing goes with it; each drop lands once, at the height that the picture shows and at the moment that sound and ring go by, whatever the water does while it falls
    #[test] fn landings_follow_the_flood() { for (dt, period, phase) in [(1.0 / 60.0, 1.9f32, 0.3f32), (0.1, 2.4, 0.8), (1.0 / 144.0, 5.0, 0.1)] { let (d, a) = drip(3.0, period, phase); let mut p = Plan { waters: vec![pool(0.0, -0.5, true)], drips: vec![d], alive: vec![a], ..Default::default() }; let (mut t, mut last, mut n, mut lag, mut dry, mut drowned) = (0.0f32, None, 0, 0.0f32, 0, 0.0f32);
        while t < 900.0 { let was = t; t += dt; let rise = (3.3 * (t / 900.0 * std::f32::consts::PI).sin()).max(0.0); p.waters[0].surge(rise, 0.0); p.settle(Some(t)); let d = p.drips[0]; assert!((p.alive[0].par.z - (d.tip.y - d.land.y)).abs() < 1e-6 && p.alive[0].color.x == d.on as u32 as f32); if d.on == Lands::Drowned { drowned += dt; last = None; continue; } let l = d.next_landing(was); if l > t { continue; } let k = ((l - d.fall()) / period - phase).round() as i32; if let Some(j) = last { assert!(k == j + 1, "drop {k} after {j} at {t}"); } last = Some(k); n += 1; dry += (d.on == Lands::Rock) as i32; let top = p.waters[0].level.max(0.0); lag = lag.max((d.land.y - top).abs()); } println!("pictures of {:.0} ms, a drop each {period} s: {n} landings, {dry} on dry ground; the water at most {:.1} mm off its landing; tip under water for {drowned:.0} s", dt * 1000.0, lag * 1000.0); /* it rises by 11.5 mm a second at most */ assert!(lag < 0.0115 * period + 0.004 && drowned > 100.0 && n > 80); } }
    /// while a flood rises and falls a new plan comes three times a second: every drop lands once all the same. (Settled as if nobody had seen it, some were lost and some came twice)
    #[test] fn a_new_plan_lets_the_drop_fall() { let count = |new: bool| { let (d, a) = drip(3.0, 1.7, 0.3); let base = Plan { waters: vec![pool(0.0, -0.5, true)], drips: vec![d], alive: vec![a], ..Default::default() }; let (dt, mut t, mut last, mut lost, mut twice, mut n) = (1.0f32 / 60.0, 0.0f32, None::<i32>, 0, 0, 0); let mut p = base.clone(); for i in 0..36000 { let was = t; t += dt; let rise = 1.2 * (0.5 - 0.5 * (t / 30.0 * std::f32::consts::TAU).cos()); p.waters[0].surge(rise, 0.0); p.settle(Some(t)); if i % 20 == 7 { let mut q = base.clone(); q.waters[0].surge(rise, 0.0); if new { q.succeed(Some(&p), t); } else { q.settle(None); } p = q; }
        let d = p.drips[0]; let l = d.next_landing(was); if l > t { continue; } let k = ((l - d.fall()) / d.period - d.phase).round() as i32; if let Some(j) = last { lost += (k - j - 1).max(0); twice += (k <= j) as i32; } last = Some(k); n += 1; } (n, lost, twice) }; let (a, b) = (count(false), count(true)); println!("ten minutes, a new plan every 0.33 s: {} landings, {} lost, {} twice; settled anew each time: {} landings, {} lost, {} twice", b.0, b.1, b.2, a.0, a.1, a.2); assert!(a.1 + a.2 > 0 && (b.1, b.2) == (0, 0)); }
    #[test] fn one_law() { let d = Drip { tip: vec3(0.0, 3.0, 0.0), floor: Vec3::ZERO, bare: Lands::Wet, land: Vec3::ZERO, on: Lands::Wet, depth: 0.0, period: 7.3, phase: 0.42, size: 1.0, seed: 1 }; for i in 0..400 { let t = i as f32 * 0.37; let l = d.next_landing(t); assert!(l > t - 1e-3 && l <= t + d.period + 1e-3, "{t} {l}"); let s = d.since(l); assert!((s - d.fall()).abs() < 2e-3 || (s - d.fall()).abs() > d.period - 2e-3, "{s} {}", d.fall()); } }
}
