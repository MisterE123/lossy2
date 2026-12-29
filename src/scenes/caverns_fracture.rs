// Joint normals are 0.75 and 2.06 radians in xz. J1 and J2 are their
// horizontal traces, not the normals. See breaking() in caverns.src.wgsl.
const JOINT_ANGLE: f32 = 1.31;
#[derive(Clone, Copy, Debug)]
struct Fracture {
    source: f32,
    bed: f32,
    leaf: f32,
    spacing: Vec2,
    angle: f32,
    wear: f32,
    split: f32,
    mode: u32,
}

fn breaking(at: Vec3, family: u32, age: f32) -> Fracture {
    let q = strata::height(at);
    let b = strata::bed(q);
    let rock = match family { GYPR..=ICE => family - 10, _ => b.rock };
    let t = b.hi - b.lo;
    let n = (strata::SUBN[rock as usize] * (0.55 + 0.9 * b.h)).round().max(1.0);
    let (_, lo, hi) = strata::split(q, b.lo, b.hi, n, b.key);
    let mut leaf = hi - lo;
    let mut span = t;
    let mut mode = 0;
    let mut soft = 0.0;
    // Cleavage, sheeting, cooling and regelation replace sedimentary
    // partings. Thickness of the local unit controls the cooling length.
    match family {
        GYPR => { mode = 1; leaf = leaf.min(0.035 + 0.06 * b.h); soft = 0.14; }
        MARB => { mode = 2; span = t.max(1.45); leaf = span; }
        LAVA => {
            mode = if t > 1.05 { 4 } else { 3 };
            span = t.sqrt();
            leaf = if mode == 4 { span * 0.78 } else { 0.055 + 0.15 * t };
        }
        ICE => { mode = 5; leaf = 0.06 + 0.19 * b.h; span = 1.1 + t * 0.5; soft = 0.19; }
        _ => {}
    }
    let spacing = (Vec2::new(0.78 + 0.26 * b.h, 1.48 - 0.31 * b.h) * span)
        .clamp(Vec2::splat(0.30), Vec2::splat(3.0));
    let split = (1.0 - leaf / span).clamp(0.0, 1.0);
    Fracture { source: q, bed: t, leaf, spacing, angle: JOINT_ANGLE,
        wear: 0.012 + soft + age * 0.105, split, mode }
}

// White & White: coherent beds, one bed, a flake of it. A chip smaller
// than the thinnest leaf is a spall, not another invented bed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Breakdown { Block, Slab, Chip }

impl Fracture {
    fn depth(self, width: f32, impact: f32) -> (Breakdown, f32) {
        let capacity = width * (0.54 + 0.45 * impact);
        if self.mode == 0 && capacity >= self.bed * 1.85 && impact > 0.87 {
            let next = strata::bed(strata::bed(self.source).hi + 0.002);
            let thick = self.bed + next.hi - next.lo;
            if thick <= capacity { return (Breakdown::Block, thick); }
        }
        if self.mode == 0 && self.bed <= capacity * 1.22 && impact > 0.58 * self.split {
            return (Breakdown::Slab, self.bed);
        }
        let depth = match self.mode {
            1 if impact > 0.69 => capacity,
            1 | 3 | 5 => self.leaf.min(width * (0.10 + 0.17 * impact)),
            2 | 4 => capacity.min(self.leaf),
            _ => {
                let target = (capacity * (1.0 - 0.76 * self.split)).min(self.bed);
                if target >= self.leaf {
                    (target / self.leaf).floor() * self.leaf
                } else { target }
            }
        };
        (Breakdown::Chip, depth)
    }

    // Two free prim parameters. par.y is an exact negative integer:
    // mode, spacing ratio in 32nds, split probability in 16ths and
    // thickness in mm. par.w carries the stratigraphic coordinate,
    // biased clear of the negative tags reserved for stream gravel.
    fn tag(self) -> (f32, f32) {
        let ratio = (32.0 * self.spacing.x / self.spacing.y).round().min(63.0) as u32;
        let split = (15.0 * self.split).round() as u32;
        let mm = (1000.0 * self.leaf).round().clamp(1.0, 2047.0) as u32;
        (-((mm << 13 | split << 9 | ratio << 3 | self.mode) as f32), self.source + 4096.0)
    }

    fn fragment(self, seed: u32, at: Vec3, turn: Quat, extent: f32) -> Prim {
        let mut r = Rng::new(&[seed, 0xbede]);
        let impact = r.f();
        let width = (self.spacing.y * r.range(0.72, 1.42)).min(extent * 2.0);
        let (_, depth) = self.depth(width, impact);
        let mut across = width * self.spacing.x / self.spacing.y * r.range(0.78, 1.08);
        if self.mode == 1 && impact <= 0.69 { across *= 0.45; }
        if self.mode == 4 { across = width; }
        let h = vec3(across, depth, width) * 0.5;
        let cuts = if self.mode == 4 { 5 + seed % 2 } else { 1 + seed % 2 };
        let (code, source) = self.tag();
        let mut p = Prim::block(at, turn, h, cuts, seed, self.wear * h.min_element())
            .mat(BLOCK).layer(L_GROWN).blend(0.006).tag(code, source);
        p.par.z = chips(h);
        p.fit()
    }
}

// The lowest open scar over the fall supplies the parent bed. If there
// isn't one, use the height of the roof of this passage or chamber.
fn fall_source(ps: &[Prim], at: Vec3, roof: Vec3, family: u32, age: f32) -> Fracture {
    let scar = ps.iter().filter(|p| p.kind == 7 && p.op == Op::Carve as u32
        && p.par.y < 0.0 && p.pos.y > at.y && p.pos.y < roof.y + 1.5
        && at.x >= p.lo.x && at.x <= p.hi.x && at.z >= p.lo.z && at.z <= p.hi.z
        && crate::sdf::prim(p, vec3(at.x, p.pos.y, at.z)) <= 0.0)
        .min_by(|a,b| a.pos.y.total_cmp(&b.pos.y));
    match scar {
        Some(p) => breaking(p.pos, p.mat, age),
        None => breaking(roof, family, age),
    }
}

// Inverse survival law. Above the knee the cumulative exponent
// steepens from one to two. The largest piece is one joint cell.
fn fall_size(u: f32) -> f32 {
    if u < 0.8 { 0.12 / (1.0 - 0.875 * u) }
    else { 0.40 / (1.0 - 4.2 * (u - 0.8)).sqrt() }
}

// Fracture the settled envelope only once the passage, deposits and
// formations have been placed. Changing a spall cannot reroll a column.
// Piles use the next two integer bands of round (the fraction is age).
fn impact(ps: &mut [Prim]) {
    for p in ps {
        if p.op != Op::Add as u32 { continue; }
        if p.kind == 1 && p.par.z < 0.0 && matches!(p.mat, RUBBLE | BLOCK) {
            if p.round < 2.0 { p.round += 2.0; }
        } else if p.kind == 7 && p.mat == BLOCK && p.par.y < 0.0 && p.par.z > 0.0 {
            let mode = -p.par.y as u32 & 7;
            // A fillet of fines at the foot closes the needle-thin shadow
            // slits left by a hard intersection with the supporting surface.
            p.blend = (0.12*p.size.min_element()).clamp(0.006,0.026);
            // Leave the cooling prism its own polygon.
            if mode != 4 {
                p.par.x = (3 + (p.seed >> 8) % 3) as f32 + p.par.x.fract();
            }
        }
    }
}

#[cfg(test)]
mod fracture_tests {
    use super::*;

    #[test]
    fn impact_keeps_the_bed_and_loses_corners() {
        let mut varied = 0;
        let mut pairs = 0;
        for seed in 0..256 {
            let law = breaking(vec3(0.23*seed as f32, 3.0, 7.0), LIME, 0.2);
            let parent = law.fragment(seed, Vec3::ZERO, Q, 0.83);
            let mut solids = [parent, parent.mat(LIME).carve(), parent.mat(DRIP)];
            let untouched = solids;
            impact(&mut solids);
            let p = &solids[0];
            assert_eq!(bytemuck::cast_slice::<Prim,u8>(&solids[1..]),
                       bytemuck::cast_slice::<Prim,u8>(&untouched[1..]));
            assert_eq!((p.pos, p.rot, p.size, p.par.w), (parent.pos, parent.rot, parent.size, parent.par.w));
            let sh = shape(p);
            let oblique = sh.faces.iter().filter(|(n,_,_)| n.y.abs() > 0.02 && n.y.abs() < 0.9999).count();
            varied += usize::from(oblique >= 2);
            assert!(sh.faces.iter().any(|(n,_,_)| *n == Vec3::NEG_Y));
            if seed & 24 == 8 && p.size.z > 0.21 {
                // In a line along the lower bed, look for rock on both
                // sides of an actual gap, independently of the seed.
                let mut changes = 0;
                let mut inside = false;
                for j in -55..=55 {
                    let q = vec3(0.0, -0.63*p.size.y, p.size.z*j as f32/50.0);
                    let solid = crate::sdf::prim(p,q) < 0.0;
                    if solid && !inside { changes += 1; }
                    inside = solid;
                }
                pairs += usize::from(changes >= 2);
            }
        }
        println!("{varied} with two or more oblique faces, {pairs} separated pairs");
        assert!(varied > 210 && pairs > 10);
    }

    #[test]
    fn under_the_scar() {
        let mut slabs = 0;
        let mut plates = [0; 2];
        let mut count = [0; 2];
        for i in 0..480 {
            let roof = vec3(11.0 + i as f32 * 0.63, 14.0 + (i % 31) as f32, 7.1);
            let mut v = vec![];
            scar(&mut v, roof, Vec3::splat(1.2), 1, LIME);
            let cut = v[0];
            let at = cut.pos - Vec3::Y * 9.0;
            let law = fall_source(&v, at, roof + Vec3::Y * 0.8, LIME, 0.0);
            let bed = strata::strata(cut.pos);
            assert!((law.bed - (bed.hi - bed.lo)).abs() < 0.001);
            assert!((law.bed - 2.0 * cut.size.y).abs() < 0.10 * law.bed);
            let turn = yawq(facing(J1) + 0.045);
            let mut p = law.fragment(i, at, turn, 2.0);
            impact(std::slice::from_mut(&mut p));
            let sh = shape(&p);
            let scar_shape = shape(&cut);
            for j in [J1, J2] {
                for (piece, hull) in [(&p, &sh), (&cut, &scar_shape)] {
                    let axis = Quat::from_vec4(piece.rot);
                    assert!(hull.faces.iter().any(|(n,_,_)| {
                        let side = (axis * *n).cross(Vec3::Y);
                        side.dot(j).abs() > 5f32.to_radians().cos()
                    }));
                }
            }
            // Recover the source thickness independently from the material tag.
            let source = strata::bed(p.par.w - 4096.0);
            assert!(((source.hi - source.lo) / (cut.size.y * 2.0) - 1.0).abs() < 0.1);
            if (p.size.y * 2.0 - law.bed).abs() < 0.001 {
                assert!((p.size.y / cut.size.y - 1.0).abs() < 0.1);
                slabs += 1;
            }
            if law.bed < 0.45 || law.bed > 1.2 {
                let k = usize::from(law.bed > 1.2);
                count[k] += 1;
                plates[k] += i32::from(p.size.y < p.size.z * 0.30);
            }
        }
        println!("{slabs} whole beds, plates {plates:?} of {count:?}");
        assert!(slabs > 35 && count.iter().all(|n| *n > 30));
        assert!(plates[0] * count[1] > plates[1] * count[0]);
    }

    #[test]
    fn fracture_mirror() {
        let (g, _) = crate::gpu::Gpu::new(&wgpu::Instance::default(), None);
        let mut r = Rng::new(&[57]);
        let n = 640;
        let ps: Vec<Vec4> = (0..n).map(|i| vec4(r.range(-700.0,700.0), r.range(-35.0,80.0),
            r.range(-700.0,700.0), [LIME,GYPR,MARB,LAVA,ICE][i % 5] as f32)).collect();
        let src = Caverns.source() + &crate::gpu::shader("field.wgsl") + r#"
@group(1) @binding(0) var<storage, read_write> tp: array<vec4f>;
@group(1) @binding(1) var<storage, read_write> to: array<vec4f>;
@compute @workgroup_size(64) fn tm(@builtin(global_invocation_id) g: vec3u) {
    let p = tp[g.x];
    let a = breakAt(p.xyz, u32(p.w), 0.35);
    to[g.x*2u] = vec4f(a.bed, a.leaf, a.spacing);
    to[g.x*2u+1u] = vec4f(a.angle, a.wear, a.splitChance, f32(a.mode));
}"#;
        let pl = g.compute(&src, "tm").unwrap();
        let u = wgpu::BufferUsages::STORAGE;
        let (a,b) = (g.buf(&ps,u),g.zeros(n as u64 * 32,u));
        let bg = g.bind(&pl.get_bind_group_layout(1), &[&a,&b]);
        let mut e = g.dev.create_command_encoder(&Default::default());
        {
            let mut c = e.begin_compute_pass(&Default::default());
            c.set_pipeline(&pl);
            c.set_bind_group(1,&bg,&[]);
            c.dispatch_workgroups(n as u32 / 64,1,1);
        }
        g.queue.submit([e.finish()]);
        let buf = g.read(&b);
        let out: &[Vec4] = bytemuck::cast_slice(&buf);
        for (p, pair) in ps.iter().zip(out.chunks_exact(2)) {
            let a = breaking(p.truncate(), p.w as u32, 0.35);
            assert!(pair[0].abs_diff_eq(vec4(a.bed,a.leaf,a.spacing.x,a.spacing.y),0.0002), "{p}: {pair:?} {a:?}");
            assert!(pair[1].abs_diff_eq(vec4(a.angle,a.wear,a.split,a.mode as f32),0.0002), "{p}: {pair:?} {a:?}");
        }
    }
}
