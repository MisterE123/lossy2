mod gpu; mod grid; mod plan; mod scenes; mod sdf; mod trace;
use plan::*;
fn main() {
    env_logger::init(); let a: Vec<String> = std::env::args().skip(1).collect(); let cmd = a.first().cloned().unwrap_or_else(|| if std::env::current_exe().map(|e| e.to_string_lossy().to_lowercase().contains("lab")).unwrap_or(false) { "lab" } else { "play" }.into());
    let get = |k: &str| a.iter().position(|x| x == &format!("--{k}")).and_then(|i| a.get(i + 1)).cloned(); let num = |k: &str, d: f32| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let seed = num("seed", 7.0) as u32; let id = get("scene").unwrap_or("proof".into()); let Some(s) = scenes::get(&id) else { eprintln!("scenes: {}", scenes::all().iter().map(|s| s.id()).collect::<Vec<_>>().join(" ")); std::process::exit(2) }; let (sp, sy) = s.spawn(seed);
    let pos = get("pos").map(|v| { let q: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect(); vec3(q[0], q[1], q[2]) }).unwrap_or(sp); let out = get("out").unwrap_or(format!("/tmp/{id}.png"));
    match cmd.as_str() {
        // shot: trace here. pack: write the same pictures to a file for the lab to trace on a real card
        "shot" | "pack" => { let names: Vec<(String, Vec3, f32, f32)> = match get("view") { Some(v) => s.views(seed).into_iter().filter(|q| v == "all" || v.split(',').any(|n| n == q.0)).collect(), None => vec![("".into(), pos, num("yaw", sy), num("pitch", 0.0))] }; let lab = cmd == "pack"; let base = std::path::Path::new(&out).file_stem().unwrap().to_string_lossy().into_owned();
            let jobs: Vec<trace::Job> = names.iter().map(|(n, eye, yaw, pitch)| trace::Job::new(&*s, seed, &trace::Shot { eye: *eye, yaw: *yaw, pitch: *pitch, w: num("w", if lab { 1280.0 } else { 480.0 }) as u32, h: num("h", if lab { 720.0 } else { 270.0 }) as u32, spp: num("spp", if lab { 160.0 } else { 4.0 }) as u32, bounces: num("bounces", if lab { 4.0 } else { 2.0 }) as u32, fov: num("fov", 62.0), torch: num("torch", 1.0), ev: get("ev").and_then(|v| v.parse().ok()), reach: num("reach", 40.0) }, &if n.is_empty() { base.clone() } else { format!("{base}-{n}") })).collect();
            if lab { let mut o = vec![]; for j in &jobs { j.write(&mut o); } std::fs::write(&out, o).unwrap(); println!("{out}"); return; }
            let inst = wgpu::Instance::default(); let (g, _) = gpu::Gpu::new(&inst, None); println!("{} on {}", s.title(), g.name); for j in jobs { let t = std::time::Instant::now(); match j.render(&g, 32, 0) { Ok(p) => { let f = std::path::Path::new(&out).with_file_name(format!("{}.png", j.name)); trace::save(f.to_str().unwrap(), j.w, j.h, &p); println!("{} {:.1}s", f.display(), t.elapsed().as_secs_f32()); } Err(e) => { eprintln!("{e}"); std::process::exit(1) } } } }
        "lab" => lab(),
        "map" => { let n = num("px", 900.0) as u32; trace::save(&out, n, n, &trace::map(&*s, seed, pos, num("size", 80.0), n, get("cut").as_deref() == Some("z"))); println!("{out}"); }
        "views" => for (n, p, y, t) in s.views(seed) { println!("{n} {:.1},{:.1},{:.1} yaw {y:.2} pitch {t:.2}", p.x, p.y, p.z); },
        "stats" => { let t = std::time::Instant::now(); let b = Aabb::around(pos, vec3(40.0, 24.0, 40.0)); let p = trace::plan(&*s, seed, &b); let g = grid::Grid::build(&p.prims, &b); let far = Aabb::around(pos + vec3(500.0, 0.0, -700.0), vec3(40.0, 24.0, 40.0)); let q = trace::plan(&*s, seed, &far); // the same place must be the same however it is asked for
            let sub = Aabb::around(pos + vec3(9.0, 0.0, 5.0), vec3(12.0, 8.0, 12.0)); let mut u = trace::plan(&*s, seed, &sub).prims; let mut w: Vec<Prim> = p.prims.iter().filter(|x| sub.hits(x.lo, x.hi)).cloned().collect(); u.sort_by_key(|x| x.id); w.sort_by_key(|x| x.id); let same = u.len() == w.len() && u.iter().zip(&w).all(|(a, b)| a.id == b.id);
            println!("near: {} solids, fullest 2 m cell {}, {} lights; 860 m away: {} solids; {:?}; same from any side: {same}", p.prims.len(), g.fullest(), p.lights.len(), q.prims.len(), t.elapsed()); if !same { println!("  small box {} solids, large box holds {}", u.len(), w.len()); } }
        _ => eprintln!("not yet: play"),
    }
}

/// waits for files of pictures in the folder "in" beside the program, traces them on this computer's graphics card and leaves them in "out". It reads and writes nowhere else.
fn lab() {
    let dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf(); let (i, o) = (dir.join("in"), dir.join("out")); let _ = std::fs::create_dir_all(&i); let _ = std::fs::create_dir_all(&o); let inst = wgpu::Instance::default(); let (g, _) = gpu::Gpu::new(&inst, None);
    println!("Lossy 2 lab, on {}\nThis window draws test pictures for Lossy 2. Leave it open; close it to stop.\n", g.name); let _ = std::fs::write(o.join("ready.txt"), format!("{}\n", g.name)); let mut seen: std::collections::HashMap<std::path::PathBuf, u64> = Default::default(); let mut done: std::collections::HashSet<(std::path::PathBuf, std::time::SystemTime)> = Default::default();
    loop { for f in std::fs::read_dir(&i).into_iter().flatten().flatten() { let p = f.path(); if p.extension().and_then(|e| e.to_str()) != Some("job") { continue; } let Ok(m) = f.metadata() else { continue }; let key = (p.clone(), m.modified().unwrap_or(std::time::UNIX_EPOCH)); if done.contains(&key) { continue; } if seen.insert(p.clone(), m.len()) != Some(m.len()) { continue; }
            let Ok(d) = std::fs::read(&p) else { continue }; let stem = p.file_stem().unwrap().to_string_lossy().into_owned(); let mut at = 0; let mut log = String::new(); while at < d.len() { let Some(j) = trace::Job::read(&d, &mut at) else { log += "unreadable\n"; break }; let n: String = j.name.chars().map(|c| if c.is_alphanumeric() || "-_ ".contains(c) { c } else { '_' }).collect(); let t = std::time::Instant::now();
                match j.render(&g, 90, 1) { Ok(px) => { trace::save(o.join(format!("{n}.png")).to_str().unwrap(), j.w, j.h, &px); log += &format!("{n} {:.1}s\n", t.elapsed().as_secs_f32()); } Err(e) => log += &format!("{n} FAILED\n{e}\n") } }
            print!("{log}"); let _ = std::fs::write(o.join(format!("{stem}.txt")), log); done.insert(key); }
        std::thread::sleep(std::time::Duration::from_millis(400)); }
}
