//! A study collection. Facing -Z, the seeds run left to right. The corridor
//! runs east. Each family can extend north without moving any other family.
use super::*;
use super::caverns::loans;
use crate::{casts::Recipe, covers};
use ::forms::base::{Hold, Why};
use std::{collections::HashSet, sync::{Mutex, OnceLock}};
use Soil::*;
mod catalogue;
mod gallery;
use catalogue::{Entry, LIST};

#[derive(Default)]
pub struct Museum { directory: Mutex<crate::lvt::Directory>, off: Mutex<HashSet<(usize, u32)>> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Room { Formations, Coverings, Grounds, Plants, Ice, Show, Trials }
#[derive(Clone, Copy, Debug)]
enum Soil { Sand, Mud, Cracked, Cobbles, Breakdown, Litter }
#[derive(Clone, Copy, Debug)]
enum Piece { Form(Hold, f32, &'static str), Coat(&'static str), Bed(Soil), Plant(u32), Film, Glacier, Path(loans::Section), Arrow }
const STEP: f32 = 8.5;
const PITCH: f32 = 3.2;
const WING: f32 = 54.;
const H: f32 = 4.6;
const HALF: f32 = 10.;
const TOP: f32 = 0.86;
const ROOF: f32 = 2.23;
const WALL: f32 = 1.56;
const Q: Quat = Quat::IDENTITY;
// The first 33 materials are the cave's.
const LIME: u32 = 1;
const SHELL: u32 = 40;
const OAK: u32 = 41;
const STEEL: u32 = 42;
const PAPER: u32 = 43;
const OPAL: u32 = 44;
const ON: u32 = 45;
const BASE: u32 = 46;
const WET: u32 = 47;
const SWITCH: u32 = 48;

#[derive(Clone, Copy)]
struct Row { i: usize, number: usize, e: Entry }

fn rows(list: &[Entry]) -> impl Iterator<Item = Row> + '_ {
    list.iter().enumerate().map(|(i, &e)|Row { i, e, number: list[..i].iter().filter(|k| k.room == e.room).count() })
}

impl Row {
    fn at(self, s: u32) -> Vec3 { vec3(self.e.room as usize as f32 * WING + (s as f32 - 3.) * PITCH, 0., -(self.number as f32) * STEP) }

    fn width(self) -> f32 {
        match self.e.piece {
            Piece::Form(Hold::Wall, ..) | Piece::Plant(2 | 3) | Piece::Arrow => 0.65,
            Piece::Form(..) => 0.84,
            _ => 1.065,
        }
    }

    #[cfg(test)]
    fn label(self, s: u32) -> Vec3 { self.at(s) + vec3(0., 0.697, 1.04) }

    fn switch(self, s: u32) -> Vec3 { self.at(s) + vec3(0.58, 0.78, 0.942) }

    fn view(self, s: u32, d: f32) -> (Vec3, f32, f32) {
        use Piece::*;
        let (y, z, tilt) = match self.e.piece {
            Form(Hold::Hang, h, _) => (ROOF - (h * 2.5).min(0.42), 0., -0.22),
            Form(Hold::Stand, h, _) => (TOP + 0.172 + h * 2.2, 0., 0.32),
            Form(Hold::Wall, h, _) => (WALL, h * 2., 0.09),
            Arrow => (WALL, 0., 0.09),
            Coat(_) => (WALL, 0.14, 0.07),
            Bed(_)|Film|Plant(6) => (1.04, 0.12, 0.82),
            Plant(0) => (1.25, 0.12, 0.56),
            Plant(_) => (WALL, 0.13, 0.12),
            Glacier => (1.58, 0.65, 0.05),
            Path(loans::Section::Lamp) => (1.22, 0.68, 0.35),
            Path(loans::Section::Rail) => (1.63, 0.56, 0.2),
            Path(_) => (1.08, 0.24, 0.68),
        };
        let target = self.at(s) + vec3(0., y, z);
        let mut eye = target + vec3(0., tilt, 1.).normalize() * d;
        if d >= 2. { eye.y = 1.62; }
        let v = target - eye;
        (eye, 0., v.y.atan2(-v.z))
    }

    fn mount(self, s: u32) -> Vec3 {
        let Piece::Form(hold, _, _) = self.e.piece else { unreachable!() };
        let y = match hold { Hold::Hang => ROOF, Hold::Stand => TOP + 0.172, Hold::Wall => WALL };
        self.at(s) + Vec3::Y * y
    }

    fn recipe(self, s: u32) -> Recipe {
        let Piece::Form(_, _, why) = self.e.piece else { unreachable!() };
        Recipe::form(self.e.name, &Why::of(why), s)
    }
}

fn block(o: &mut Plan, p: Vec3, r: Vec3, m: u32) {
    o.add(Prim::cuboid(p, Q, r, 0.006).mat(m).layer(4));
}

fn cut(o: &mut Plan, p: Vec3, r: Vec3) {
    o.add(Prim::cuboid(p, Q, r, 0.015).mat(SHELL).carve());
}

fn light(o: &mut Plan, p: Vec3, power: f32) {
    let mut l = Light::point(p, 0.23, vec3(1., 0.85, 0.66) * power);
    l.reach = 8.5;
    o.lights.push(l);
}

fn skylight(o: &mut Plan, at: Vec3) {
    let c = at + vec3(0., H, 0.38);
    cut(o, c, vec3(0.94, 0.48, 0.84));
    block(o, c + Vec3::Y * 0.44, vec3(0.94, 0.046, 0.84), OPAL);
    for x in [-0.93, 0., 0.93] { block(o, c + vec3(x, 0.33, 0.), vec3(0.022, 0.067, 0.85), STEEL); }
    for z in [-0.84, 0.84] { block(o, c + Vec3::Z * z, vec3(0.99, 0.044, 0.046), OAK); }
    o.lights.push(loans::sky(c + Vec3::Y * 0.42, 0.86, H));
}

fn frame(o: &mut Plan, row: Row, s: u32, on: bool) {
    plinth(o, row.at(s), row.width(), row.i, Some((row.switch(s), on)));
}

fn plinth(o: &mut Plan, p: Vec3, w: f32, page: usize, switch: Option<(Vec3, bool)>) {
    // Recessed plinth, wood apron, cast top, angled reading ledge.
    block(o, p + Vec3::Y * 0.11, vec3(w - 0.16, 0.11, 0.72), STEEL);
    block(o, p + Vec3::Y * 0.49, vec3(w - 0.06, 0.32, 0.881), OAK);
    block(o, p + Vec3::Y * 0.828, vec3(w, 0.032, 0.928), STEEL);
    let q = Quat::from_rotation_x(-0.57);
    let l = p + vec3(0., 0.697, 1.04);
    o.add(Prim::cuboid(l - q * Vec3::Z * 0.055, q, vec3(0.477, 0.188, 0.046), 0.009).mat(OAK).layer(5));
    block(o, p + vec3(0., 0.64, 0.925), vec3(0.412, 0.075, 0.079), STEEL);
    o.add(Prim::cuboid(l, q, vec3(0.448, 0.168, 0.012), 0.004).mat(PAPER).seed(page as u32).layer(6));
    let on = switch.is_none_or(|(_, on)| on);
    if let Some((button, _)) = switch {
        block(o, button - Vec3::Z * 0.03, vec3(0.058, 0.076, 0.042), STEEL);
        block(o, button + Vec3::Z * 0.018, vec3(0.029, 0.041, 0.014), SWITCH);
    }
    let lum = p + vec3(-0.55, 3.55, 1.26);
    block(o, lum + Vec3::Y * 0.59, vec3(0.019, 0.53, 0.019), STEEL);
    block(o, lum + Vec3::Y * 0.062, vec3(0.33, 0.079, 0.119), STEEL);
    block(o, lum - Vec3::Y * 0.013, vec3(0.29, 0.025, 0.098), if on { ON } else { BASE });
    if on {
        let mut l = Light::spot(lum - Vec3::Y * 0.094, vec3(0.48, -2.1, -1.2), 57., 0.145, vec3(8.6, 7.7, 6.5));
        l.reach = 4.6;
        o.lights.push(l);
    }
}

fn back(o: &mut Plan, p: Vec3, face: f32, mat: u32) {
    // A short specimen panel at eye height, carried on a foot.
    block(o, p + vec3(0., 1.10, -0.14), vec3(0.22, 0.24, 0.11), STEEL);
    block(o, p + vec3(0., WALL, face - 0.14), vec3(0.405, 0.36, 0.14), mat);
}

fn roof(o: &mut Plan, p: Vec3) {
    for x in [-0.738, 0.738] {
        block(o, p + vec3(x, 1.65, -0.43), vec3(0.044, 0.79, 0.055), STEEL);
        block(o, p + vec3(x, 2.34, -0.02), vec3(0.046, 0.082, 0.58), STEEL);
    }
    block(o, p + vec3(0., ROOF + 0.11, 0.), vec3(0.72, 0.11, 0.55), WET);
}

fn bed(o: &mut Plan, at: Vec3, m: u32, s: u32, coat: Option<&str>) {
    // Retain a clear 1.5 m inside the lip, even on the rough beds.
    let rim = if coat.is_some() { 0.113 } else { 0.093 };
    for e in [-1., 1.] {
        block(o, at + vec3(0.782 * e, rim, 0.), vec3(0.032, rim, 0.724), STEEL);
        block(o, at + vec3(0., rim, 0.692 * e), vec3(0.75, rim, 0.032), STEEL);
    }
    o.add(Prim::cuboid(at + Vec3::Y * 0.071, Q, vec3(0.75, 0.071, 0.66), 0.009)
        .mat(m).layer(4).seed(s).tag(1., 0.36));
    // The drying skin belongs on top. A whole-solid coat would wrap down
    // the sides of the mud and come through the outside of the tray.
    if let Some(name) = coat {
        o.add(Prim::ellipsoid(at + Vec3::Y * 0.142, Q, vec3(0.748, 0.085, 0.658))
            .mat(9).paint().layer(5).tag(covers::tag(name, 0.99), 0.).seed(s));
    }
}

// Set the largest fragments first. Reserve their circumscribed circles
// so later chips can fit between them without crossing another stone.
fn breakdown(o: &mut Plan, soil: Vec3, r: &mut Rng) {
    let mut placed: Vec<(Vec3, f32)> = vec![];
    for i in 0..160 {
        let radius = match i {
            0..=6 => r.range(0.17, 0.265),
            7..=35 => r.range(0.095, 0.174),
            _ => r.range(0.04, 0.10),
        };
        let d = vec3(r.range(radius - 0.75, 0.75 - radius), 0., r.range(radius - 0.66, 0.66 - radius));
        if placed.iter().any(|(c, a)| c.distance(d) < a + radius) { continue; }
        placed.push((d, radius));
        let h = vec3(0.74, r.range(0.30, 0.44), r.range(0.34, 0.49)) * radius;
        let q = Quat::from_rotation_y(r.range(0., std::f32::consts::TAU)) * Quat::from_rotation_x(r.range(-0.44, 0.44));
        o.add(loans::slab(r.u(), soil + d + Vec3::Y * (0.56 * h.y), q, h));
        if placed.len() == 23 { break; }
    }
}

fn plant(o: &mut Plan, k: u32, s: u32, p: Vec3) {
    o.tufts.push(loans::cutting(k, s, p));
}
// A cold plan (including a packed picture) must already contain the cast
// primitive. Read its envelope once at the coarsest resolution. Only the
// bounds and the drip landing survive. Finer levels use the same origin.
#[derive(Clone, Copy)]
struct Mount {
    lo: Vec3,
    hi: Vec3,
    landing: f32,
    scale: f32,
    #[cfg(test)]
    sample: tests::Sample,
}

fn measure(row: Row, s: u32, recipe: &Recipe) -> Mount {
    static MOUNTS: OnceLock<Vec<[OnceLock<Mount>; 5]>> = OnceLock::new();
    let mounts = MOUNTS.get_or_init(|| LIST.iter().map(|_| Default::default()).collect());
    *mounts[row.i][s as usize - 1].get_or_init(|| {
        let (b, _) = (recipe.make)(3).expect("catalogued form");
        let hi = b.place(b.n[0] - 1, b.n[1] - 1, b.n[2] - 1);
        let mut y = 0.;
        if b.hold == Hold::Stand {
            y = hi.y;
            while y > 0. && b.dist(Vec3::Y * y) > 0. { y -= b.cell * 0.5; }
        }
        // Use the occupied span, not the empty padding around the grid.
        // Long dripstones can grow to case scale. Tiny crystals stay small.
        let (mut lo, mut end) = (Vec3::MAX, Vec3::MIN);
        for (i, &d) in b.d.iter().enumerate() {
            if d >= 0. { continue; }
            let p = b.place(i % b.n[0], i / b.n[0] % b.n[1], i / b.n[0] / b.n[1]);
            lo = lo.min(p);
            end = end.max(p);
        }
        let edge = lo.abs().max(end.abs());
        let (target, limit) = match b.hold {
            Hold::Hang => (0.91, vec3(0.68, 1.02, 0.52)),
            Hold::Stand => (0.80, vec3(0.59, 0.91, 0.55)),
            Hold::Wall => (0.48, vec3(0.37, 0.33, 0.36)),
        };
        let scale = (target / (end - lo).max_element()).min((limit / edge).min_element()).clamp(1., 4.);
        let landing = y.max(0.);
        Mount {
            lo: b.lo, hi, landing, scale,
            #[cfg(test)]
            sample: tests::sample(&b, landing),
        }
    })
}

fn exhibit(o: &mut Plan, row: Row, s: u32) {
    use Piece::*;
    let p = row.at(s);
    let base = p + Vec3::Y * TOP;
    let soil = base + Vec3::Y * 0.142;
    let mut r = Rng::new(&[s, 911]);
    match row.e.piece {
        Form(hold, _, _) => {
            match hold {
                Hold::Hang => roof(o, p),
                Hold::Stand => {
                    roof(o, p);
                    block(o, base + Vec3::Y * 0.086, vec3(0.65, 0.086, 0.61), WET);
                },
                Hold::Wall => back(o, p, 0., LIME)
            }
            let root = row.mount(s);
            let recipe = row.recipe(s);
            let b = measure(row, s, &recipe);
            o.add(Prim::cast(recipe.key, root, Q, b.scale, b.lo, b.hi).mat(6).layer(6));
            o.bodies.push(recipe);
            if hold == Hold::Stand { loans::drip(o, s, p + Vec3::Y * ROOF, root + Vec3::Y * (b.landing * b.scale)); }
        },
        Coat(name) => {
            let strength = 0.73 + 0.051 * s as f32;
            o.add(Prim::cuboid(p + vec3(0., 1.62, -0.32), Q, vec3(0.83, 0.76, 0.32), 0.024)
                .mat(LIME).layer(4).tag(covers::tag(name, strength), 0.).seed(s));
        },
        Bed(what) => {
            let m = match what { Sand => 4, Mud|Cracked => 2, Cobbles => 3, Breakdown => 20, Litter => LIME };
            bed(o, base, m, s, matches!(what, Cracked).then_some("Mud cracks"));
            match what {
                Breakdown => breakdown(o, soil, &mut r),
                Litter => for i in 0..12 {
                    let d = vec3(r.range(-0.47, 0.47), 0., r.range(-0.36, 0.36));
                    plant(o, 1, hash(&[s, i]), soil + d);
                },
                _ => ()
            }
        },
        Plant(k @ (2|3)) => { back(o, p, 0., LIME); plant(o, k, s, p + Vec3::Y * WALL); },
        Plant(k) => {
            bed(o, base, LIME, s, None);
            if k == 6 {
                for i in 0..21 { let d = r.dir2() * r.range(0., 0.31); plant(o, 6, hash(&[s, i]), soil + d); }
            } else { plant(o, k, s, soil); }
        },
        Film => { bed(o, base, LIME, s, None); },
        Glacier => {
            // A thin section through the basal ice. The front face stays
            // at the same viewing distance as a full block.
            o.add(Prim::cuboid(base + vec3(0., 0.66, 0.38), Q, vec3(0.85, 0.66, 0.26), 0.17)
                .mat(27).tag(2., -2.).seed(s).layer(4));
        },
        Path(which) => loans::section(which, s, base, o),
        Arrow => { back(o, p, 0., LIME); o.add(loans::arrow(s, p + Vec3::Y * WALL)); }
    }
}

// Plan::geology shares the read-only index buffer. A two-row section of
// the cave country map supplies the height over the ice bed. After that
// comes an offset per kind, followed by ink only for labels in this plan.
const COLS: usize = (Room::Ice as usize * WING as usize + 16)/2;

fn map(o: &mut Plan) {
    o.geology.extend([0, 0, COLS as u32, 2, 7]);
    for _ in 0..2 { for i in 0..COLS {
        let ice = (2. * i as f32 - Room::Ice as usize as f32 * WING).abs()<11.;
        o.geology.push(if ice { 27|0xff00|(785<<16) } else { 1|0xff00 });
    } }
    o.geology.resize(5 + 2 * COLS + LIST.len(), 0);
}

fn ink(o: &mut Plan, row: Row) {
    static INK: OnceLock<Vec<OnceLock<Vec<u32>>>> = OnceLock::new();
    let pages = INK.get_or_init(|| LIST.iter().map(|_|OnceLock::new()).collect());
    let e = row.e;
    debug_assert!(!e.note.is_empty() || [e.made, e.fact, e.measure, e.capture] == [""; 4]);
    let page = pages[row.i].get_or_init(|| crate::menu::plate(&[e.name, e.made, e.fact, e.measure, e.capture]));
    o.geology[5 + 2 * COLS + row.i] = o.geology.len() as u32;
    o.geology.extend(page);
}

impl Scene for Museum {
    fn revision(&self) -> u64 {
        let mut d = self.directory.lock().unwrap();
        d.refresh();
        d.revision
    }

    fn id(&self) -> &'static str { "museum" }

    fn title(&self) -> &'static str { "The Museum" }

    fn shader(&self) -> &'static str { "museum.wgsl" }

    fn bodies(&self) -> bool { true }

    fn source(&self) -> String {
        use crate::gpu::shader;
        let cave = shader("caverns.wgsl").replace("fn scene_macro(", "fn cave_macro(")
            .replace("fn scene_micro(", "fn cave_micro(").replace("fn scene_material(", "fn cave_material(");
        with_defaults([shader("prim.wgsl"), shader("common.wgsl"), cave, shader(self.shader())].join("\n"))
    }

    fn env(&self) -> Env { Env { ambient: 0.085, fog_density: 0.002, torch_power: 2.5, ..Default::default() } }

    fn spawn(&self, _: u32) -> (Vec3, f32) { (vec3(0., 1.62, 5.6), 0.) }

    fn span(&self) -> Vec3 { vec3(40., 20., 40.) }

    fn plan(&self, _: u32, a: &Aabb, o: &mut Plan) {
        map(o);
        let off = self.off.lock().unwrap().clone();
        self.gallery(a, o);
        let end = gallery::X;
        cut(o, vec3(end * 0.5, 1.85, 11.), vec3(end * 0.5 + HALF, 1.85, 2.35));
        for j in -1..=(end/6.) as i32 + 1 {
            let p = vec3(j as f32 * 6., 3.48, 11.);
            if !a.grow(9.).has(p) { continue; }
            block(o, p + Vec3::Y * 0.11, vec3(0.28, 0.11, 0.28), ON);
            light(o, p - Vec3::Y * 0.15, 6.);
        }
        for row in rows(LIST) {
            let mid = row.at(3);
            if row.number == 0 {
                let last = rows(LIST).filter(|r| r.e.room == row.e.room).last().unwrap().at(3);
                let c = (last + mid) * 0.5 + vec3(0., H * 0.5, 3.);
                let r = vec3(HALF, H * 0.5, (mid.z - last.z) * 0.5 + 4.4);
                if !a.hits(c - r, c + r + Vec3::Z * 2.) { continue; }
                cut(o, c, r);
                cut(o, mid + vec3(0., 1.6, 8.), vec3(1.9, 1.6, 1.2));
                for x in [-1.91, 1.91] { block(o, mid + vec3(x, 1.65, 8.), vec3(0.086, 1.65, 0.71), OAK); }
                block(o, mid + vec3(0., 3.18, 8.), vec3(1.96, 0.095, 0.72), OAK);
            }
            if !a.hits(mid - vec3(HALF, 0., 1.5), mid + vec3(HALF, 5.2, 7.4)) { continue; }
            // A wall backs each rank. Both ends are open to the side aisles.
            block(o, mid + vec3(0., 2.30, -1.08), vec3(7.86, 2.30, 0.113), SHELL);
            block(o, mid + vec3(0., 3.91, -0.91), vec3(7.91, 0.17, 0.105), OAK);
            for x in [-7.85, 7.85] {
                block(o, mid + vec3(x, 2.30, -1.08), vec3(0.092, 2.30, 0.176), OAK);
            }
            for x in [-9.91, 9.91] {
                block(o, mid + vec3(x, 0.123, 3.), vec3(0.091, 0.123, 4.25), OAK);
                block(o, mid + vec3(x, 2.3, 0.), vec3(0.095, 2.3, 0.125), OAK);
            }
            block(o, mid + vec3(0., 4.44, 3.55), vec3(10., 0.16, 0.115), OAK);
            for x in [-6., 0., 6.] {
                let p = mid + vec3(x, 4.21, 3.55);
                block(o, p, vec3(0.76, 0.077, 0.09), ON);
                light(o, p - Vec3::Y * 0.2, 8.);
            }
            let mut printed = false;
            for s in 1..=5 {
                let p = row.at(s);
                if !a.hits(p - vec3(1.48, 0., 1.), p + vec3(1.48, 5.1, 1.5)) { continue; }
                if !printed { ink(o, row); printed = true; }
                if row.e.room == Room::Plants || matches!(row.e.piece, Piece::Bed(Litter)) || row.number == 0 && s == 1 { skylight(o, p); }
                frame(o, row, s, !off.contains(&(row.i, s)));
                exhibit(o, row, s);
            }
        }
    }

    fn pull(&self, _: u32, eye: Vec3) -> Option<(Vec3, bool)> {
        for row in rows(LIST) { for s in 1..=5 {
            let p = row.switch(s);
            if eye.distance(p)<1.55 {
                let mut off = self.off.lock().unwrap();
                if !off.insert((row.i, s)) { off.remove(&(row.i, s)); }
                return Some((p, true));
            }
        } }
        None
    }

    fn goals(&self) -> Vec<(String, String)> { rows(LIST).map(|r| (format!("{:?}", r.e.room), r.e.name.into())).chain(self.trial_views().into_iter().map(|v| ("Trials".into(), v.0))).collect() }

    fn seeker(&self, _: u32, k: usize) -> Option<Seek> {
        if k >= LIST.len() {
            let v = self.trial_views().into_iter().nth(k - LIST.len())?;
            return Some(Box::new(move |go| go().then(|| v.clone())));
        }
        let row = rows(LIST).nth(k)?;
        let mut s = 0;
        Some(Box::new(move |go| {
            if !go() { return None; }
            s = s%5 + 1;
            let (p, y, t) = row.view(s, 2.);
            Some((format!("{}  {s}", row.e.name), p, y, t))
        }))
    }

    fn spots(&self, _: u32) -> Vec<(String, Vec3, f32, f32)> {
        rows(LIST).map(|row| { let (p, y, t) = row.view(3, 2.); (row.e.name.into(), p, y, t) }).chain(self.trial_views()).collect()
    }

    fn views(&self, _: u32) -> Vec<(String, Vec3, f32, f32)> {
        let mut v = vec![];
        for row in rows(LIST) { for s in 1..=5 { for d in [0.4, 1., 2., 6.] {
            let (p, y, t) = row.view(s, d);
            v.push((format!("{}-{s}-{d}", row.e.slug), p, y, t));
        } } }
        v.extend(self.trial_views());
        v
    }
}

#[cfg(test)] mod tests;
