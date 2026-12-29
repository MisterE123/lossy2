//! Diagnostic only. Reuse the scene, selected LOD and production generation kernels.
use super::*;

impl Engine {
    pub fn wall(&mut self, eye: Vec3, out: &str, with: Option<String>) {
        assert_eq!(self.scene.id(), "caves");
        let g = self.g.clone();
        while !self.grown() {
            self.want_field(eye);
            self.receive(eye);
            let _ = g.dev.poll(wgpu::PollType::Poll);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let field = self.field.as_ref().unwrap();
        let s = &self.slots[0];
        let src = compose("gen", &self.scene.source(), &["@", "field.wgsl", "pack.wgsl", "gen.wgsl"], true);
        let layout = g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { bind_group_layouts: &[Some(&self.fields), Some(&self.gens)], ..Default::default() });
        let make = |code:String, names:[&str;2]| {
            let m = g.dev.create_shader_module(wgpu::ShaderModuleDescriptor {label:Some("wall"),source: wgpu::ShaderSource::Wgsl(code.into())});
            names.map(|name| g.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(name), layout: Some(&layout), module: &m, entry_point: Some(name), compilation_options: Default::default(), cache: g.cache()
            }))
        };
        // Diagnostic writes are absent from both timed kernels.
        let old = with.map(|path| {
            assert!(std::env::var_os("TIMED").is_some(), "use TIMED=1 to compare");
            *INSTEAD.lock().unwrap()=path;
            let before = compose("gen",&self.scene.source(),&["@","field.wgsl","pack.wgsl","gen.wgsl"],true);
            INSTEAD.lock().unwrap().clear();
            assert_ne!(src,before,"no shader difference");
            make(before,["bricks","voxels"])
        });
        // Observe the real compaction stages, indexed by the original cube, never by lane.
        let src = src.replace("let mine = li <", "if (on && li == 0u && w.y == 0u) { probe[brickIndex(v0)] = 1u; } let mine = li <")
            .replace("told_[e0] = select", "probe[cubeIndex(v0+v1)] = markCube(d, 2u); told_[e0] = select")
            .replace("var gr = vec3f(0.0);", "probe[cubeIndex(v0+v1)] = markCube(d, 3u); var gr = vec3f(0.0);")
            .replace("let n = octD(h.y);", "probe[cubeIndex(vec3u(v))] = markCube(d, 4u); let n = octD(h.y);")
            .replace("if (in_) { let edge", "if (in_) { probe[cubeIndex(vec3u(v))] = markCube(d, 5u); let edge")
            + include_str!("../tools/wall.wgsl");
        let [rays,vox]=make(src,["wallRays","voxels"]);
        let data = std::fs::read(format!("{out}.rays")).unwrap();
        assert!(data.len() % 32 == 0 && !data.is_empty());
        let n = data.len()/32;
        let buf = g.zeros((256*256*256+32768)*4, Bu::STORAGE);
        let bg = g.bind(&self.gens, &[&s.ub,&s.ctr,&s.list,&s.args,&s.out,&buf,&s.soft]);
        let run = |p: &wgpu::ComputePipeline, x, y, z| {
            let mut e = g.dev.create_command_encoder(&Default::default());
            {
                let mut c = e.begin_compute_pass(&Default::default());
                c.set_pipeline(p);
                c.set_bind_group(0, &field.bg, &[]);
                c.set_bind_group(1, &bg, &[]);
                c.dispatch_workgroups(x,y,z);
            }
            if std::env::var_os("TIMED").is_some(){timed(&g,e,1)}else{g.queue.submit([e.finish()]);}
        };
        let chunk = |lo,delta,first| g.queue.write_buffer(&s.ub,0,bytemuck::bytes_of(&Ch{lo,delta,bricks:32,cap:CAP,first,lit:0}));
        chunk(eye,0.0,n as u32);
        g.queue.write_buffer(&buf,0,&data);
        run(&rays,(n as u32).div_ceil(64),1,1);
        let hits = g.read(&buf);
        std::fs::write(format!("{out}.hits"),&hits[..n*32]).unwrap();
        let mut keys = std::collections::BTreeSet::new();
        for h in bytemuck::cast_slice::<u8,[f32;8]>(&hits[..n*32]) {
            if h[3] <= 0.0 { continue; }
            let p = vec3(h[0],h[1],h[2]);
            // Include adjacent pieces whose discs can reach across a seam.
            for i in 0..8 {
                let a = p + Vec3::from_array(std::array::from_fn(|j| if i & (1<<j) == 0 {-0.09} else {0.09}));
                for l in (self.lowest()..self.q.levels).rev() {
                    let [x,y,z] = (a/self.size(l)).floor().as_ivec3().to_array();
                    let b = self.bounds(Key(l,x,y,z));
                    if !self.divides(l,&b,eye.distance(eye.clamp(b.lo,b.hi))) {
                        keys.insert((l,x,y,z));
                        break;
                    }
                }
            }
        }
        println!("{n} rays, pieces {keys:?}");
        for (l,x,y,z) in keys {
            let k = Key(l,x,y,z);
            let b = self.bounds(k);
            println!("{k:?} CPU empty {} spacing {}", self.nothing(&b), self.size(l)/256.0);
            if let Some([find,seek])=&old {
                let mut times=[vec![],vec![]];
                let mut sums=[0u64;2];
                for rep in 0..13 {
                    for index in [rep%2,1-rep%2] {
                        let (first,second)=if index==0 {(find,seek)} else {(&self.p_bricks,&self.p_vox)};
                        let start=TIMED.lock().unwrap()[1].0;
                        g.queue.write_buffer(&s.ctr,0,&[0;16]);
                        chunk(b.lo,(b.hi.x-b.lo.x)/256.0,0);
                        run(first,4,4,4);
                        let n=bytemuck::cast_slice::<u8,u32>(&g.read(&s.ctr))[0];
                        if n>0 {
                            for i in 0..PARTS {
                                if i!=0 {chunk(b.lo,self.size(l)/256.0,i);}
                                run(second,n.div_ceil(PARTS),2,1);
                            }
                        }
                        let count=bytemuck::cast_slice::<u8,u32>(&g.read(&s.ctr))[1];
                        if rep>0 {
                            times[index].push((TIMED.lock().unwrap()[1].0-start)*1e3);
                            sums[index]+=count as u64;
                        }
                    }
                }
                let ms=times.map(|mut t| {t.sort_by(f64::total_cmp);(t[5]+t[6])*0.5});
                println!("{k:?} median bricks+voxels ms {ms:?}, splats over 12 runs {sums:?}");
                continue;
            }
            let stem = format!("{out}.{l}_{x}_{y}_{z}");
            let mut e = g.dev.create_command_encoder(&Default::default());
            e.clear_buffer(&buf,0,None);
            g.queue.submit([e.finish()]);
            g.queue.write_buffer(&s.ctr,0,&[0;16]);
            chunk(b.lo,(b.hi.x-b.lo.x)/256.0,0);
            run(&self.p_bricks,4,4,4);
            let bricks = bytemuck::cast_slice::<u8,u32>(&g.read(&s.ctr))[0];
            if bricks == 0 { continue; }
            for i in 0..PARTS {
                if i != 0 {chunk(b.lo,self.size(l)/256.0,i);}
                run(&vox,bricks.div_ceil(PARTS),2,1);
            }
            let count = bytemuck::cast_slice::<u8,u32>(&g.read(&s.ctr))[1];
            println!("{stem} {bricks} bricks {count} splats");
            assert!(count <= CAP);
            chunk(b.lo,self.size(l)/256.0,0);
            if count > 0 { run(&self.p_dress,count.div_ceil(64),1,1); }
            std::fs::write(format!("{stem}.splats"),&g.read(&s.out)[..count as usize*32]).unwrap();
            std::fs::write(format!("{stem}.why"),g.read(&buf)).unwrap();
        }
    }
}

