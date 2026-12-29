use super::*;
use crate::gpu::Gpu;
use glam::{ Mat4, Vec4 };

fn twig() -> Tree { make(vec![[1, 2], [3, 2], [5, 2], [0, 0], [0, 0], [0, 0], [0, 0]]) }
fn tuft() -> Tree {
    let mut children = vec![[0, 0]; 518];
    children[0] = [1, 517];
    make(children)
}
fn make(children: Vec<[u32; 2]>) -> Tree {
    let header = Header { magic: *b"LVT1", n: children.len() as u32, roots: 1, lo: vec3(-0.5, 0., -0.5), hi: vec3(0.5, 1., 0.5) };
    let knots = (0..children.len()).map(|i| {
        let t = i as f32 / children.len() as f32;
        let d = if i == 0 { 0.2 } else if i<=2 { 0.09 } else { 0.02 };
        Knot { p: vec3((i as f32).sin() * 0.12, 0.2 + t * 0.46, t * 0.32), axes: vec3(d * 0.4, d, d * 0.2), q: [0., 0., 0., 1.],
            rgb: vec3(0.14, 0.27, 0.06), cover: 0.83, normal: Vec3::Y, through: 0.43, rough: 0.7, spare: 0xfebcdef1 }
    }).collect();
    Tree { header, knots, children }
}
#[test]
fn round_trip_and_reject_damage() {
    for t in [twig(), tuft()] {
        let mut bytes = vec![];
        t.write(&mut bytes).unwrap();
        let read = |b: &[u8]| Tree::read(b, b.len() as u64);
        let mut again = vec![];
        read(&bytes).unwrap().write(&mut again).unwrap();
        assert_eq!(bytes, again);
        for end in [0, 3, 35, 36, bytes.len() / 2, bytes.len() - 1] {
            assert!(!read(&bytes[..end]).err().unwrap().is_empty());
        }
        for offset in [0, 4, 8, 36, 36 + 80 * t.knots.len(), 36 + 80 * t.knots.len() + 4] {
            let mut broken = bytes.clone();
            broken[offset..offset + 4].fill(255);
            assert!(!read(&broken).err().unwrap().is_empty());
        }
    }
}
fn fixture(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lossy-trials-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}
#[test]
fn watch_appearance_replacement_removal() {
    let p = fixture("watch");
    let mut d = Directory::default();
    fs::write(p.join("list.json"),r#"[{"name":"test"}]"#).unwrap();
    let file = p.join("test.lvt");
    fs::write(&file, b"LVT").unwrap();
    d.update(Some(&p));
    assert!(d.entries.is_empty());
    for t in [twig(), tuft()] {
        t.write(fs::File::create(&file).unwrap()).unwrap();
        d.update(Some(&p));
        assert_eq!(d.entries[0].count(), t.header.n);
        let revision = d.revision;
        d.update(Some(&p));
        assert_eq!(revision, d.revision);
    }
    fs::remove_file(&file).unwrap();
    d.update(Some(&p));
    assert!(d.entries.is_empty());
    fs::remove_dir_all(p).unwrap();
}

#[test]
fn shaders() {
    use wgpu::naga::{ front::wgsl, valid::* };
    let src = crate::gpu::shader("trials.wgsl");
    let draw = format!("{}\n{}", src.split("// Cut bindings").next().unwrap(), crate::gpu::shader("trials_draw.wgsl"));
    for code in [&src, &draw, &crate::gpu::shader("ground_shadow.wgsl")] {
        let m = wgsl::parse_str(code).unwrap_or_else(|e|panic!("{}", e.emit_to_string(code)));
        Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&m).unwrap_or_else(|e|panic!("{}", e.emit_to_string(code)));
    }
}

#[test]
fn cut_and_sort() {
    if std::env::var_os("SOFT").is_none() { return }
    let (g, _) = Gpu::new(&wgpu::Instance::default(), None);
    let g = Arc::new(g);
    let mut card = Card::new(&g);
    let target = |format|g.dev.create_texture(&wgpu::TextureDescriptor { label: None,
        size: wgpu::Extent3d { width: 32, height: 32, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
        dimension: wgpu::TextureDimension::D2, texture_binding_view_dimension: None, format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }).create_view(&Default::default());
    let color = target(wgpu::TextureFormat::Rgba16Float);
    let depth = target(wgpu::TextureFormat::Depth32Float);
    let p = fixture("cut");
    fs::write(p.join("list.json"),r#"[{"name":"test"}]"#).unwrap();
    for t in [twig(), tuft()] {
        t.write(fs::File::create(p.join("test.lvt")).unwrap()).unwrap();
        let mut d = Directory::default();
        d.update(Some(&p));
        let mut plan = crate::plan::Plan::default();
        plan.trials.push(Instance { spec: d.entries[0].clone(), aisle: 0., sink: 0., foot: Vec3::ZERO });
        for z in [0.8, 1.05, 1.28, 2., 2.13, 2.45, 3.5] {
            let eye = vec3(0., 0.5, z);
            let vp = Mat4::perspective_infinite_reverse_rh(std::f32::consts::FRAC_PI_2, 1., 0.05) * Mat4::look_to_rh(eye, Vec3::NEG_Z, Vec3::Y);
            let mut v = vp.to_cols_array_2d().to_vec();
            v.extend([eye.extend(1.), Vec3::X.extend(1.), Vec3::Y.extend(1.), Vec3::NEG_Z.extend(0.),
                Vec4::new(1. / 32., 1. / 32., 1. / 16., 1.), Vec4::ZERO, eye.extend(0.)].map(|v|v.to_array()));
            v.extend(vp.to_cols_array_2d());
            let view = g.buf(&v, wgpu::BufferUsages::UNIFORM);
            let mut e = g.dev.create_command_encoder(&Default::default());
            card.draw(&g, false, &mut e, &plan, &view, vp, eye, Vec3::NEG_Z, 0.1, &color, &depth, &depth, &target(wgpu::TextureFormat::Rgba32Uint), None);
            g.queue.submit([e.finish()]);
            let (state, args, draw) = card.results(&g);
            let words: &[[f32; 4]] = bytemuck::cast_slice(&state);
            let mut counts = 0;
            for (i, &[first, n]) in t.children.iter().enumerate() {
                let incoming = if i == 0 { 1. } else {
                    let parent = t.children.iter().position(|&[first, n]|(first..first + n).contains(&(i as u32))).unwrap();
                    words[parent][0]
                };
                let [opened, kept, _, _] = words[i];
                assert!(kept>=0. && opened>=0. && (kept + opened - incoming).abs()<1e-5);
                if n == 0 { assert_eq!(opened, 0.) }
                else { assert!(kept<1. || words[first as usize][1] == 0.) }
                let r = t.knots[i].axes.max_element() * 16. / (z - t.knots[i].p.z);
                if r<=1.2 { assert_eq!(opened, 0.) }
                if n != 0 && r>=1.8 { assert_eq!(kept, 0.) }
                counts+=usize::from(kept>0.);
            }
            let indirect: &[u32] = bytemuck::cast_slice(&args);
            assert_eq!(indirect[1] as usize, counts + 1);
            let sorted: &[[f32; 12]] = bytemuck::cast_slice(&draw);
            assert!(sorted[..counts].iter().all(|a|a[3]>0. && a[11]>0.));
            assert!(sorted[..counts].windows(2).all(|w|w[0][3] + 0.004>=w[1][3]));
        }
    }
    fs::remove_dir_all(p).unwrap();
}
