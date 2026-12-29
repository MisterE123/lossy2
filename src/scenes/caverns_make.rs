// How the caves were made. Part of caverns.rs.
// The country is cut into provinces a few hundred metres wide, each with its own rock, water and time. Water runs down through the cracks from sink to spring along whatever gives way most easily:
// how much of it came together in a way, how hard the beds are there and whether the way was drowned or half dry decide what the way looks like, step by step.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Prov { /// long dry tubes under a plateau, canyons cut into some of them later
    Plateau, /// a great river trunk, sand, giant stalagmites, roofs fallen in to the day
    River, /// a net of tall cracks dissolved in still flood water
    Maze, /// rooms eaten out from below by acid water: no stream ever ran here
    Hypogene, /// water falling through a stack of beds in fluted shafts
    Shafts, /// wide low ways along one bedding plane
    Bedding, /// a maze in gypsum rock
    Gypsum, /// blue and white marble, polished by water
    Marble, Lava, Ice, /// rotted loose along beds and cracks in quartz sandstone (only on the trial map yet)
    Sandstone, /// broken out of a cliff by the sea (only on the trial map yet)
    Sea }
#[derive(Clone, Copy, Debug)] struct Pr { c: Vec3, key: u32, kind: Prov }
const PGAP: f32 = 185.0;
fn pick_prov(h: u32) -> Prov { use Prov::*; match h % 100 { 0..=18 => Plateau, 19..=34 => River, 35..=48 => Maze, 49..=61 => Hypogene, 62..=72 => Shafts, 73..=81 => Bedding, 82..=88 => Gypsum, 89..=95 => Marble, 96..=97 => Lava, _ => Ice } }
/// the provinces round a place; two neighbours are seldom of one kind
fn provs(seed: u32, p: Vec3) -> Arc<Vec<Pr>> {
    static C: OnceLock<Mutex<HashMap<(u32, i32, i32), Arc<Vec<Pr>>>>> = OnceLock::new(); let c = C.get_or_init(Default::default); let k = (seed, (p.x / 128.0).floor() as i32, (p.z / 128.0).floor() as i32); if let Some(v) = c.lock().unwrap().get(&k) { return v.clone(); }
    let b = Aabb { lo: vec3(k.1 as f32 * 128.0, 0.0, k.2 as f32 * 128.0), hi: vec3((k.1 + 1) as f32 * 128.0, 0.0, (k.2 + 1) as f32 * 128.0) }; let all = sites(seed ^ 0x91, PGAP, &b.grow(420.0 + 300.0));
    let v: Vec<Pr> = all.iter().filter(|s| b.grow(420.0).has(s.0)).map(|s| { let near: Vec<Prov> = all.iter().filter(|q| q.1 > s.1 && q.0.distance(s.0) < 300.0).map(|q| pick_prov(hash(&[q.1, 0]))).collect(); let mut kind = pick_prov(hash(&[s.1, 0])); for i in 1..5 { if !near.contains(&kind) { break; } kind = pick_prov(hash(&[s.1, i])); } if s.0.length() < 105.0 { kind = Prov::Plateau; } Pr { c: s.0, key: s.1, kind } }).collect();
    let v = Arc::new(v); c.lock().unwrap().insert(k, v.clone()); v
}
/// which province a place lies in, and how many metres it is to the next one
fn prov(seed: u32, p: Vec3) -> (Pr, f32) { let w = flat(p) + 26.0 * vec3(noise(p * vec3(0.014, 0.0, 0.014), seed ^ 92), 0.0, noise(p * vec3(0.014, 0.0, 0.014), seed ^ 93)); let v = provs(seed, p); let (mut a, mut b) = ((1e9f32, 0usize), 1e9f32); for (i, q) in v.iter().enumerate() { let d = q.c.distance(w); if d < a.0 { b = a.0; a = (d, i); } else if d < b { b = d; } } (v[a.1], (b - a.0) * 0.5) }
fn rockmat(k: Prov) -> u32 { match k { Prov::Gypsum => GYPR, Prov::Marble => MARB, Prov::Lava => LAVA, _ => LIME } }
/// how much dripstone this kind of country grows
fn grows(k: Prov) -> f32 { match k { Prov::Plateau => 0.75, Prov::River => 1.15, Prov::Maze => 0.35, Prov::Hypogene => 0.22, Prov::Shafts => 0.55, Prov::Bedding => 0.6, Prov::Gypsum | Prov::Lava => 0.0, Prov::Marble => 0.6, Prov::Ice => 0.8, Prov::Sandstone | Prov::Sea => 0.0 } }
/// height of the floor of one of the three storeys: the water stood here while the valley outside rested
fn storey(seed: u32, p: Vec3, net: u8) -> f32 { table(p) + [0.0, 13.2, 26.0][net as usize] + if net > 0 { 1.3 * noise(flat(p) / 60.0, seed ^ net as u32) } else { 0.0 } }
/// directions in which the two families of joints run (joint() in the shader has their normals)
const J1: Vec3 = vec3(-0.6816388, 0.0, 0.7316889); const J2: Vec3 = vec3(-0.8827073, 0.0, -0.4699232);

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Room { Junction, Mud, Breakdown, Aven, Sump, Choke, ClayEnd, FlowEnd, Decorated, Giant, Jewel, Balcony, /// wide and low, held up by pillars
    Low, /// domes over domes, risen from below
    Cupola, /// a shaft with fluted walls
    Dome, /// one bubble of the sponge
    Pocket }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Way { Trunk, Canyon, Tube, Keyhole, Crawl, Fallen, Ramp, /// great smooth ellipse with a level floor
    Bore, /// one crack, dissolved wide enough to walk in
    Slot, /// along one bedding plane, very wide, low
    Plane, Lava }
#[derive(Clone, Copy, Debug)] struct Node { p: Vec3, key: u32, net: u8, room: Room, r: f32, h: f32, yaw: f32, prov: Prov }
#[derive(Clone, Copy, Debug)] struct St { p: Vec3, w: f32 }
#[derive(Clone, Debug)] struct Edge { a: Node, b: Node, key: u32, way: Way, st: Vec<St>, sq: f32, day: bool, smp: Vec<(Vec3, f32, f32)>, prov: Prov, /// how many sinks feed it
    flow: f32 }
#[derive(Clone)] enum What { N(Node, Vec<Vec3>), E(Edge), /// the new map: a stretch of a way, a room
    P(Piece), C(Chamber), /// a piece of the open sea (caverns_basin.rs)
    S(Bay) }

fn eats(rock: u32) -> f32 { [1.0, 1.10, 0.84, 1.10, 1.28, 0.95, 1.10, 1.0, 0.92, 1.16, 0.9, 1.25, 1.0, 1.0][rock as usize] }

/// the shader's own chance (h33) and its two families of joints: where the cracks are drawn, the water comes through
fn h33(p: Vec3) -> Vec3 { let k = |v: f32| (v.floor() as i32 + 1048576) as u32; let mut v = [k(p.x), k(p.y), k(p.z)].map(|x| x.wrapping_mul(1664525).wrapping_add(1013904223)); for r in 0..2 { v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2])); v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0])); v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1])); if r == 0 { for x in &mut v { *x ^= *x >> 16; } } } vec3((v[0] >> 8) as f32, (v[1] >> 8) as f32, (v[2] >> 8) as f32) / 16777216.0 }
/// the nearest crack of family k: how far off it lies, and which way that is
// The long water-bearing fissures fix the seep outlets. Keep their
// spacing independent of the shorter partings used to break a bed.
fn joint_at(p: Vec3, k: usize) -> (f32, Vec3) { let t = 0.75 + k as f32 * 1.31; let n = vec3(t.cos(), 0.10 - 0.22 * k as f32, t.sin()).normalize(); let g = 1.9 + 0.9 * k as f32; let w = p + 0.06 * vec3(gn(p * 1.3), 0.0, gn(rot3(p) * 1.3 + 21.0)); let s = w.dot(n) / g; let i = s.floor(); let mut best = 99f32; for j in -1..=1 { let c = i + j as f32; let d = (s - c - h33(vec3(c, k as f32, 5.0)).x) * g; if d.abs() < best.abs() { best = d; } } (best, n) }

/// what the floods laid down hereabouts: the same over a stretch of country, so that one floor runs into the next
fn ground(p: Vec3, _net: u8) -> u32 { let z = p.y - table(p); let n = gn(vec3(p.x / 52.0, z / 45.0, p.z / 52.0) + 3.7); let u = ((8.0 - z) / 2.0).clamp(0.0, 1.0); let ts = 0.10 - 0.27 * u * u * (3.0 - 2.0 * u); if n > 0.10 { MUD } else if n < ts { SAND } else { COBBLE } } // bed() in the shader
fn bed_of(e: &Edge) -> u32 { if e.prov == Prov::Lava { return LAVA; } if e.prov == Prov::Ice && e.a.net < 2 { return ICE; } let net = e.a.net.min(e.b.net); let g = ground(e.at(0.5).0, net); g }




