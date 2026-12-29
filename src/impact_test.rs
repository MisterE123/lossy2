//! Measure the actual solver, including integer scatter and receipt. Prescribe
//! the velocity at contact to separate the hand calculation from flight drag.
use super::*;
const CENTER: u64 = 128*257;
const N: usize = 65536;
const RATE: usize = 120;
const SECONDS: usize = 8;
const STEP: f32 = 1.0 / RATE as f32;

#[test]
fn pool_on_card() {
    if std::env::var("ALIKE").is_err() { return; }
    let g = Gpu::new(&wgpu::Instance::default(),None).0;
    let own = crate::scenes::get("sewers").unwrap().source();
    let src = crate::gpu::compose("flow",&own,&["@","field.wgsl","wave.wgsl","flow.wgsl",
        "parcels.wgsl","strands.wgsl"],false) + r#"
@compute @workgroup_size(1) fn meterInlet() {
    var p: Parcel;
    p.p = vec3f(10.28,0.0,10.28);
    p.v = vec3f(0.0,-wu.torch.x,0.0);
    p.ul = i32(wu.torch.y);
    p.state = select(FREE,TORN_DROP,wu.torch.z>0.0);
    p.diameter = wu.torch.z;
    var line: Lip;
    line.ds = 1.0;
    line.links = 3u;
    line.flux = f32(p.ul)*6e-8;
    if (wu.torch.w>0.0) {
        // An oblique parcel throws 10 percent of its mass back up.
        p.v=vec3f(3.0,-4.0,-2.0);
        var rebound=p;
        rebound.v=vec3f(-1.0,2.0,1.0);
        rebound.ul=p.ul/10;
        settle(line,p,rebound,-1,false);
    } else {pay(line,p,-1,false);}
}
"#;
    let endurance = std::env::var("POOL_HOURS").is_ok();
    let src = if endurance {src.replace("10.28","1.32")} else {src};
    let st=Bu::STORAGE;
    let ub=g.zeros(768,Bu::UNIFORM);
    let a=g.zeros(7*N as u64*16,st);
    let b=g.zeros(4*N as u64*16,st);
    let sums=g.zeros(N as u64*32+128,st);
    let mut beds=vec![[0.0f32;4];N];
    let mut water=vec![[0.0f32;4];7*N];
    let h=0.40;
    for z in 38..=218 {for x in 38..=218 {
        let k = x+z*256;
        beds[k]=[-h,0.0,1.0,1.0];
        water[k+N]=[0.0,0.0,h,1.99];
    }}
    let bed=g.buf(&beds,st);
    let passes=["meterInlet","receiveStrands","shove","heave"].map(|name|{
        let p=g.compute(&src,name).unwrap();
        let bind=|group,bufs:&[(u32,&wgpu::Buffer)]|{
            let entries:Vec<_>=bufs.iter().map(|(i,b)|wgpu::BindGroupEntry{binding:*i,resource:b.as_entire_binding()}).collect();
            g.dev.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&p.get_bind_group_layout(group),entries:&entries})
        };
        let strand=matches!(name,"meterInlet"|"receiveStrands");
        let mut buffers=vec![(0,&ub),(1,&a),(3,&bed)];
        if !strand {buffers.push((2,&b));}
        if name=="receiveStrands" {buffers.pop();}
        let flow=bind(1,&buffers);
        let receipt=strand.then(||bind(2,&[(2,&sums)]));
        (p,flow,receipt)
    });
    // A small basin runs the full two hours in short batches. Each
    // batch closes its own book so the diagnostic i32 totals cannot wrap.
    if endurance {
        beds.fill([0.0;4]);
        water.fill([0.0;4]);
        for z in 2..30 { for x in 2..30 {
            beds[x+256*z]=[-h,0.0,1.0,1.0];
            water[x+256*z+N]=[0.0,0.0,h,1.99];
        }}
        let mut u=[0.0f32;192];
        u[3]=f32::from_bits(1);
        u[5]=STEP;
        u[16]=(19.62f32*10.0).sqrt();
        u[17]=1e6;
        u[44]=1.0;
        g.queue.write_buffer(&ub,0,cast_slice(&u));
        g.queue.write_buffer(&bed,0,cast_slice(&beds));
        g.queue.write_buffer(&a,0,cast_slice(&water));
        for sec in (0..7200).step_by(2) {
            let mut e=g.dev.create_command_encoder(&Default::default());
            e.clear_buffer(&sums,(7*N*4) as u64,Some(128));
            {
                let mut c=e.begin_compute_pass(&Default::default());
                for i in 0..240 {
                    for (index,(p,flow,receipt)) in passes.iter().enumerate() {
                        if i%2!=0 && receipt.is_some() {continue;}
                        c.set_pipeline(p);
                        c.set_bind_group(1,flow,&[]);
                        if let Some(bg)=receipt {c.set_bind_group(2,bg,&[]);}
                        let n=if index==0 {1} else {4};
                        c.dispatch_workgroups(n,n,1);
                    }
                }
            }
            g.queue.submit([e.finish()]);
            if sec%60==58 {
                let raw=g.read(&a);
                let state=cast_slice::<u8,[f32;4]>(&raw);
                assert!(state.iter().flatten().all(|x|x.is_finite()));
                let height=state[16*257][0];
                assert!(height.abs()<0.4 && state[N+16*257][2]>=0.0);
                let book=g.read(&sums);
                assert_eq!(cast_slice::<u8,i32>(&book)[7*N+1],120000000);
                if sec%600==598 {println!("{} s, centre {height:.6} m",sec+2);}
            }
        }
        return;
    }
    // Verify recoil independently of the wave gauges. Compare the
    // integer ledger with depth-integrated momentum in the actual cells.
    {
        let mut u=[0.0f32;192];
        u[3]=f32::from_bits(1);
        u[5]=STEP;
        u[17]=100000.0;
        u[19]=1.0;
        u[44]=1.0;
        g.queue.write_buffer(&ub,0,cast_slice(&u));
        g.queue.write_buffer(&a,0,cast_slice(&water));
        let mut e=g.dev.create_command_encoder(&Default::default());
        {
            let mut c=e.begin_compute_pass(&Default::default());
            for (index,(p,flow,receipt)) in passes.iter().take(2).enumerate() {
                c.set_pipeline(p);
                c.set_bind_group(1,flow,&[]);
                c.set_bind_group(2,receipt.as_ref().unwrap(),&[]);
                let n=if index==0 {1} else {32};
                c.dispatch_workgroups(n,n,1);
            }
        }
        g.queue.submit([e.finish()]);
        let read=g.read(&sums);
        let book=&cast_slice::<u8,i32>(&read)[7*N..];
        assert_eq!(&book[7..11],&[90000,310000,-210000,420000]);
        let read=g.read(&a);
        let cells=cast_slice::<u8,[f32;4]>(&read);
        let mut sum=[0.0f64;4];
        for k in 0..N {
            let [y,u,v,_]=cells[k];
            let h=cells[k+N][2];
            for (total,x) in sum.iter_mut().zip([y,h*u,h*v,cells[k+4*N][2]]) {
                *total+=x as f64*6.4e6;
            }
        }
        println!("rebound in cells (uL, micro Ns) {sum:?}");
        for (x,want) in sum.into_iter().zip(&book[7..11]) {
            assert!((x-*want as f64).abs()<1.0);
        }
    }
    for (ml_s,fall) in [(1200,5.0f32),(0,5.0),(60000,10.0)] {
        let drop=ml_s==0;
        let speed=(19.62*fall).sqrt();
        let ul=if drop {34} else {ml_s*1000/60};
        let count=if drop {1} else {120};
        let mut u=[0.0f32;192];
        u[3]=f32::from_bits(1);
        u[5]=STEP;
        u[16]=speed;
        u[17]=ul as f32;
        if drop {u[18]=4.0;}
        u[44]=1.0;
        g.queue.write_buffer(&ub,0,cast_slice(&u));
        g.queue.write_buffer(&a,0,cast_slice(&water));
        let history=g.zeros((RATE*SECONDS*39*16) as u64,st);
        let mut peak=0.0f64;
        let mut silt=0.0f32;
        for sec in 0..SECONDS {
            let mut e=g.dev.create_command_encoder(&Default::default());
            if sec==0 {e.clear_buffer(&b,0,None);e.clear_buffer(&sums,0,None);}
            for i in sec*RATE..(sec+1)*RATE {
                let feed=i%2==0 && i<2*count;
                {
                    let mut c=e.begin_compute_pass(&Default::default());
                    for (index,(p,flow,receipt)) in passes.iter().enumerate() {
                        if receipt.is_some() && !feed {continue;}
                        c.set_pipeline(p);
                        c.set_bind_group(1,flow,&[]);
                        if let Some(bg)=receipt {c.set_bind_group(2,bg,&[]);}
                        let n=if index==0 {1} else {32};
                        c.dispatch_workgroups(n,n,1);
                    }
                }
                e.copy_buffer_to_buffer(&a,16*CENTER,&history,(i*39*16) as u64,39*16);
            }
            g.queue.submit([e.finish()]);
            let read=g.read(&a);
            let cells=cast_slice::<u8,[f32;4]>(&read);
            let energy=(0..N).map(|k|{
                let [y,u,v,_]=cells[k];
                3.2*(9.8*y*y+cells[N+k][2]*(u*u+v*v)+2.0*cells[4*N+k][3]) as f64
            }).sum::<f64>();
            assert!(energy.is_finite());
            peak=peak.max(energy);
            silt=silt.max(cells[N..2*N].iter().map(|c| c[0]).sum::<f32>()*0.0064);
            assert!(cells[..N].iter().flatten().all(|x|x.is_finite()));
            assert!(cells[N..2*N].iter().all(|c|c[2]>=0.0));

        }
        let read=g.read(&sums);
        let book=&cast_slice::<u8,i32>(&read)[7*N..];
        let mass=(ul*count as i32) as f64*1e-6;
        let want=mass*speed as f64;
        let j=book[10] as f64*1e-6;
        let read=g.read(&history);
        let frames=cast_slice::<u8,[f32;4]>(&read);
        let gauge=|k:usize|frames.chunks_exact(39).map(|r|if k==0 {r[0][0]} else {0.5*(r[k][0]+r[k+1][0])}).collect::<Vec<_>>();
        let centre=gauge(0);
        let trough=centre.iter().copied().fold(0.0,f32::min);
        println!("{ml_s} mL/s, {fall} m: min {:.6} mm, received {} uL, impulse {:?} micro Ns, expected {:.6} Ns, max sampled energy {peak:.7} J / {:.7} J",trough*1e3,book[1],&book[8..11],want,0.5*want*speed as f64);
        for (r,k) in [(1.0,12),(3.0,37)] {
            let v=gauge(k);
            let lo=v.iter().copied().fold(0.0,f32::min);
            let hi=v.iter().copied().fold(0.0,f32::max);
            let first=v.iter().position(|x|x.abs()>0.05*(hi-lo)).unwrap_or(v.len());
            // Spectral maximum after removing the DC component.
            let mean=v.iter().sum::<f32>()/v.len() as f32;
            let power=|i:usize|v.iter().enumerate().map(|(t,x)| Vec2::from_angle(std::f32::consts::TAU*i as f32*t as f32/v.len() as f32)*(x-mean)).sum::<Vec2>().length_squared();
            // Require at least four full cycles, excluding the fill trend.
            let mode=(4..=48).max_by(|&i,&j|power(i).total_cmp(&power(j))).unwrap();
            println!(" {r} m: {:.7} mm peak-to-peak, period {:.3} s, 5% arrival {:.3} s, long-wave {:.3} s",1e3*(hi-lo),SECONDS as f32/mode as f32,first as f32*STEP,r/(9.8*h).sqrt());
            assert!(hi>lo && first<6*RATE);
            if !drop {
                let long=r/(9.8*h).sqrt();
                assert!((first as f32*STEP/long-1.0).abs()<0.25);
            }
        }
        println!("max integrated suspended mud {silt:.6} m2");
        if drop {assert_eq!(silt,0.0);}
        if ml_s==60000 {assert!(silt>0.0);}
        assert_eq!(book[1],ul*count as i32);
        assert_eq!(book[7],book[1]);
        assert_eq!(&book[8..10],&[0,0]);
        assert!((want-j).abs()<=count as f64*1e-6);
        assert!(peak<=0.5*want*speed as f64);
        assert!(trough<0.0);
    }
}
