//! Development entry point shared by the picture queue and the moving bench.
use crate::{far::*, engine::horizon::*, gpu::Gpu, trace};
use glam::{DVec2,DVec3};
use std::time::Instant;

fn stand(d:&impl Surface,p:DVec2,h:f64)->WorldPos {WorldPos::new(DVec3::new(p.x,d.floor(p)+h,p.y))}
pub fn xyz(s:&str)->DVec3 {
    let v:Vec<f64>=s.split(',').map(|q|q.trim().parse().expect("x,y,z in metres")).collect();
    DVec3::from_slice(&v)
}

pub fn command(d:impl Surface,get:impl Fn(&str)->Option<String>) {
    let t=Instant::now();
    let val=|k,default:f64|get(k).map_or(default,|s|s.parse().unwrap());
    let sites=d.sites();
    let path=get("path").unwrap_or_default();
    let cut=match get("cut").as_deref() {
        Some("mesh")=>Cut::Mesh, Some("lamps")=>Cut::Lamps,
        None|Some("join")=>Cut::Join,_=>panic!("--cut mesh|join|lamps")
    };
    let site=get("site").unwrap_or_else(||sites.iter().find(|s|s.0=="crest").unwrap_or(&sites[0]).0.into());
    let mut p=sites.iter().find(|s|s.0==site).expect("crest, plain, salt, edge or hollow").1;
    let wind=DVec2::new(0.87,0.493).normalize();
    if site=="crest" && !path.is_empty() {
        let centre=p;
        p=(-100..=100).map(|i|centre+wind*(i as f64*0.1)).max_by(|&a,&b|d.floor(a).total_cmp(&d.floor(b))).unwrap();
    }
    let mut yaw=val("yaw",0.) as f32;
    let mut pitch=val("pitch",-0.19) as f32;
    let mut start=stand(&d,p,1.65);
    if cut==Cut::Lamps {start=WorldPos::new(DVec3::new(0.,val("height",3.),0.));}
    if let Some(s)=get("pos"){start=WorldPos::new(xyz(&s));}
    let mut speed=val("speed",0.);
    match path.as_str(){
        "walk"|"run"|"flight"=>{
            yaw=(-wind.x).atan2(-wind.y) as f32;
            let (distance,height,rate)=match path.as_str() {"walk"=>(-3.,1.65,1.75),"run"=>(0.,1.65,7.),_=>(-60.,55.,60.)};
            start=stand(&d,p+distance*wind,height);
            speed=rate; pitch=-0.32;
        },
        "ridge"=>{
            let distance=val("distance",100.);
            let from=p-wind*distance;
            let top=d.floor(p);
            let height=(top+distance*0.045).max(d.floor(from)+1.65);
            start=WorldPos::new(DVec3::new(from.x,height,from.y));
            yaw=(-wind.x).atan2(-wind.y) as f32;
            pitch=(top-height).atan2(distance) as f32;
        },
        "turn"=>{},
        "stroll"=>speed=1.75,
        "approach"=>{
            let centre=d.plan().focus.expect("a planner focus");
            let range=val("distance",500.);
            let aim=d.floor(centre)+2.7;
            // Survey a sightline to the same roof, allowing terrain to occlude it.
            // Prefer eye level. Print any lift for a high view over intervening ridges.
            let mut best=f64::INFINITY;
            for i in 0..64 {
                let angle=-1.24+(i as f64)*std::f64::consts::TAU/64.;
                let arm=DVec2::new(angle.sin(),angle.cos())*range;
                let from=centre+arm;
                let ground=d.floor(from)+1.65;
                let mut y=ground;
                for k in 1..400 {
                    let f=k as f64/400.;
                    let h=d.floor(centre+arm*f)+0.4;
                    y=y.max(aim+(h-aim)/f+range*range*(1.-f)/12742000.);
                }
                let score=y-ground+i as f64*0.0001;
                if score<best {
                    best=score;
                    start=stand(&d,from,y-ground+1.65);
                    yaw=angle as f32;
                    pitch=(aim-1.05-y).atan2(range) as f32;
                }
            }
            println!("focus {centre:?}, {range} m, {:.2} m above ground",start.metres().y-d.floor(DVec2::new(start.metres().x,start.metres().z)));
        },
        ""=>{},
        _=>panic!("unknown path")
    }
    let step=std::env::var("STEP").ok().map(|s|s.split(',').map(|a|a.parse::<f64>().unwrap()).collect::<Vec<_>>()).filter(|s|s.len()==5);
    let frames=val("frames",step.as_ref().map_or(1.,|v|v[4])).clamp(1.,600.) as usize;
    let film=get("film").or_else(||std::env::var("FILM").ok());
    let (w,h)=(val("w",1600.) as u32,val("h",900.) as u32);
    let (g,_)=Gpu::new(&wgpu::Instance::default(),None);
    println!("{} {w}x{h} {cut:?} {site} {path} start {:?} yaw {yaw} pitch {pitch}",g.name,start.metres());
    let mut card=Card::new(g,d.clone(),w,h);
    let mut elapsed=vec![];let mut cpu=0.;let mut count=0;
    let mut gpu=[0.;3];let mut queries=0;
    for j in 0..frames {
        let time=j as f64*0.016;
        let mut angle=yaw;
        let mut eye=start.moved(DVec3::new(-(yaw as f64).sin(),0.,-(yaw as f64).cos())*time*speed);
        if path=="turn" {angle+=time as f32*2.;}
        if path=="walk"||path=="run"||path=="stroll" {
            let pos=eye.metres();
            eye=stand(&d,DVec2::new(pos.x,pos.z),1.65);
        }
        if let Some(s)=&step {
            let back=(frames-1-j) as f64;
            eye=start.moved(-DVec3::from_slice(s)*back);
            angle-=(back*s[3]) as f32;
        }
        let v=View{eye,yaw:angle,pitch,fov:val("fov",62.) as f32,sun:val("sun",0.19) as f32,cut,torch:val("torch",0.) as f32,fast:speed>18.};
        let (n,build,total)=card.render(&v);
        if j==0 {println!("first {:.2} ms including device, {:.2} generation and upload, {n} samples",t.elapsed().as_secs_f64()*1000.,build);}
        if j>0||frames==1 {
            elapsed.push(total);cpu+=build;count+=n;
            if let Some(ms)=card.costs(){for k in 0..3 {gpu[k]+=ms[k];}queries+=1;}
        }
        if let Some(dir)=&film {trace::save(&format!("{dir}/{j:03}.png"),w,h,&card.pixels());}
        if t.elapsed().as_secs_f64()>53. {println!("time limit after {} frames",j+1);break}
    }
    if let Some(out)=get("out"){trace::save(&out,w,h,&card.pixels());}
    if !elapsed.is_empty(){
        elapsed.sort_by(f64::total_cmp);
        let m=elapsed.len();
        println!("{m} timed, mean {:.3} ms, p99 {:.3}, max {:.3}, over 25 ms {}, CPU foreground + upload {:.3} ms ({:.1} samples/frame), GPU generation+shadows+bed/near splats/light+film ms {:?}",
            elapsed.iter().sum::<f64>()/m as f64,elapsed[m*99/100],elapsed[m-1],elapsed.iter().filter(|&&x|x>25.).count(),
            cpu/m as f64,count as f64/m as f64,(queries>0).then(||gpu.map(|x|x/queries as f32)));
    }
}
