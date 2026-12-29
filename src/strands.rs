//! Fixed lanes along each supplying line. A lane owns 256 consecutive births.
//! Positions and fluxes are in SI units except at the Jet boundary (litres/s).
use crate::{gpu::Gpu,plan::Plan};
use glam::*;
use wgpu::{BufferUsages as Bu,ShaderStages as Ss,TextureFormat as Tf};
use wgpu::util::DeviceExt;
use bytemuck::cast_slice;
use crate::engine::{dl,sb,tx,rend,tex,at,ds};

#[repr(C)]
#[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable)]
struct Lip {
    p: Vec3, flux: f32,
    v: Vec3, ds: f32,
    end: Vec3, from: i32,
    intake: Vec3, reach: f32,
    u: f32, seed: u32, links: u32, stride: u32,
}
const ROWS:u32=256;
fn lines(plan:&Plan,eye:Vec3)->Vec<Lip>{
    let mut out=Vec::new();
    for run in plan.circuits.iter().filter(|r| r.near(eye)) {
        let p=run.pump;
        let side=p.dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let n=(p.width/0.042).ceil().max(2.) as u32;
        let ds=p.width/n as f32;
        let seed=crate::plan::hash(&p.mouth.to_array().map(f32::to_bits));
        for i in 0..=n {
            let u=ds*i as f32-p.width*0.5;
            out.push(Lip{p:p.mouth+side*u,flux:p.flow/p.width,v:run.exit,ds,
                end:run.end,from:run.from as i32,intake:p.intake,reach:p.reach,u,seed,
                links:4+u32::from(i>0)+2*u32::from(i<n),stride:1});
        }
    }
    for f in &plan.supplies {
        let j=f.jet;
        if eye.clamp(j.p.min(f.end),j.p.max(f.end)).distance(eye)>32.0+j.w {continue;}
        let side=j.dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let width=(2.0*j.w).max(0.008);
        let n=(width/0.042).ceil().max(3.0) as u32;
        let ds=width/n as f32;
        let stride=if j.p.y-f.end.y>30.0 {2} else {1};
        // End points own half a lane. Taper the sides without changing the integral.
        let weight=|i:u32| {let x=2.0*i as f32/n as f32-1.0; 1.0-0.74*x*x};
        let sum:f32=(0..n).map(weight).sum();
        for i in 0..=n {
            let u=ds*i as f32-width*0.5;
            let flux=0.001*j.q*weight(i)/(ds*sum);
            let v=if j.drops {Vec3::NEG_Y*j.v} else {j.dir*j.v};
            out.push(Lip{p:j.p+side*u,flux,v,ds,end:f.end,from:-1,intake:Vec3::ZERO,reach:0.,u,seed:j.seed,
                links:u32::from(i>0)+2*u32::from(i<n)+4*u32::from(f.wet)+8*u32::from(j.under<f32::MAX),stride});
        }
    }
    steps(plan,eye,&mut out);
    out
}

// A broken grade in a running channel is another lip. Use the physical
// film level from Water::over, not the buried interpolation surface.
// Estimate the part of the face discharge which clears the step from
// the fall of the bed in excess of a ballistic flight across that face.
fn steps(plan:&Plan,eye:Vec3,out:&mut Vec<Lip>) {
    use crate::plan::{WET,HIGH};
    let anchor=(eye/3.0).round()*3.0;
    let mut sites=Vec::new();
    for w in &plan.waters {
        if w.gone() || !w.celled() || w.mask[3]&4095==0 || w.flow>1.0 {continue;}
        if anchor.clamp(w.lo.min(w.hi),w.lo.max(w.hi)).distance(anchor)>9.0 {continue;}
        let origin=w.lo.xz();
        let size=ivec2(w.mask[1] as i32,w.mask[2] as i32);
        let mid=((anchor.xz()-origin)/WET).floor().as_ivec2();
        let start=(mid-32).max(IVec2::ZERO);
        let stop=(mid+32).min(size);
        let at=(w.mask[0]-1) as usize;
        let len=(size.x*size.y) as usize;
        if plan.marks.len()<at+len*3 {continue;}
        let cell=|a:IVec2| {
            if a.min_element()<0 || a.cmpge(size).any(){return None;}
            let i=at+(a.x+a.y*size.x) as usize;
            let c=plan.marks[i];
            if c&(1<<25)==0 {return None;}
            let film=(c>>16 & if w.mask[3]&HIGH!=0 {15} else {255})==0;
            let p=origin+(a.as_vec2()+0.5)*WET;
            let (y,b,open)=w.over(&plan.marks,p.x,p.y)?;
            if (!open && !film) || y-b<0.005 {return None;}
            let bits=plan.marks[i+len] as i32;
            let v=vec2(((bits<<20)>>20) as f32,((bits<<8)>>20) as f32)*0.004;
            Some((vec3(p.x,y,p.y),y-b,film,v))
        };
        for z in start.y..stop.y {for x in start.x..stop.x {
            let here=ivec2(x,z);
            let Some((p,h,film,flow))=cell(here) else {continue};
            if (p.y-anchor.y).abs()>6.0 || h>0.48 {continue;}
            let mut best=0.0;
            let mut face=None;
            for d in [IVec2::X,IVec2::Y,IVec2::NEG_X,IVec2::NEG_Y] {
                let Some((q,_,next,v))=cell(here+d) else {continue};
                let drop=p.y-q.y;
                if !(film || next) || !(0.045..1.35).contains(&drop) {continue;}
                let along=d.as_vec2();
                let run=flow.dot(along).max(v.dot(along)*0.5);
                if run<=0.025 {continue;}
                // Clearance is measured below the incident tangent. Reject
                // stair noise on the coarse map again against the live bed.
                let grade=cell(here-d).map_or(0.0, |(up,depth,_,_)|
                    (up.y-depth-(p.y-h)).max(0.0));
                let speed=run.min(4.0);
                let lift=drop-grade-h-4.905*(0.5*WET/speed).powi(2);
                let score=run*lift;
                if score>best {
                    best=score;
                    let flux=h.min(0.095)*run.min(3.8)*(lift/(drop+0.035)).clamp(0.0,0.77);
                    face=Some((q,along,speed,flux));
                }
            }
            let Some((q,a,speed,flux))=face else {continue};
            if flux<0.00055 || plan.supplies.iter().any(|s|s.jet.p.distance(p)<s.jet.w+0.24) {continue;}
            let dir=vec3(a.x,0.0,a.y);
            let key=p.x.to_bits().wrapping_mul(0x9e3779b1)^p.z.to_bits().rotate_left(13)^dir.x.to_bits().rotate_left(8);
            sites.push((p,q,dir,speed,flux,key));
        }}
    }
    // An eye above a chute looks down its length. Ranking by 3D distance
    // spent the entire budget on the water upstream, behind the walker.
    let rank=|p:Vec3| ((p-anchor)*vec3(1.0,0.28,1.0)).length_squared();
    sites.sort_by(|a,b|rank(a.0).total_cmp(&rank(b.0)).then(a.5.cmp(&b.5)));
    for (p,end,dir,speed,flux,seed) in sites.into_iter().take(48) {
        let side=dir.cross(Vec3::Y);
        let ds=WET/5.0;
        for i in 0..=5 {
            let u=(i as f32-2.5)*ds;
            out.push(Lip{p:p+dir*0.045+side*u,flux,v:dir*speed,ds,end,from:-1,intake:Vec3::ZERO,reach:0.,
                u,seed,links:28+u32::from(i>0)+2*u32::from(i<5),stride:1});
        }
    }
}

struct Active {
    keys:Vec<(u32,u32)>, lip:wgpu::Buffer, parcels:wgpu::Buffer, sums:wgpu::Buffer,
    fly:wgpu::BindGroup, draw:wgpu::BindGroup, fresh:bool,
}
pub struct Strands {
    sim:Vec<wgpu::ComputePipeline>, paint:Vec<wgpu::RenderPipeline>,
    sim_l:wgpu::BindGroupLayout, draw_l:wgpu::BindGroupLayout,
    grain:Option<(wgpu::TextureView,wgpu::Sampler)>, active:Option<Active>, layer:[wgpu::TextureView;3],
}
impl Strands {
    pub fn new(g:&Gpu,fields:&wgpu::BindGroupLayout,flow:&wgpu::BindGroupLayout,live:&wgpu::BindGroupLayout,
               sim:&wgpu::ShaderModule,draw:&wgpu::ShaderModule)->Self{
        let c=Ss::COMPUTE;
        let sim_l=dl(g,&[(c,sb(true)),(c,sb(false)),(c,sb(false))]);
        let pl=g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor{label:None,bind_group_layouts:&[Some(fields),Some(flow),Some(&sim_l)],immediate_size:0});
        let sim=["primeStrands","flyStrands","receiveStrands"].into_iter().map(|e|g.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor{
            label:Some(e),layout:Some(&pl),module:sim,entry_point:Some(e),compilation_options:Default::default(),cache:g.cache()
        })).collect();
        let (v,f)=(Ss::VERTEX,Ss::FRAGMENT);
        let draw_l=dl(g,&[(v,sb(true)),(v,sb(true)),(f,tx()),(f,wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))]);
        let paint=[("vs_sheet","fs_sheet"),("vs_drop","fs_drop")].into_iter().map(|(vs,fs)|rend(g,draw,vs,fs,&[fields,live,&draw_l],&[(Tf::Rgba16Float,fs=="fs_drop");2],Some(fs=="fs_sheet"))).collect();
        Self{sim,paint,sim_l,draw_l,grain:None,active:None,layer:Self::targets(g,(1,1))}
    }
    fn targets(g:&Gpu,(w,h):(u32,u32))->[wgpu::TextureView;3]{
        [Tf::Rgba16Float,Tf::Rgba16Float,Tf::Depth32Float].map(|f|tex(g,w,h,f))
    }
    pub fn prepare(&mut self,g:&Gpu,plan:&Plan,eye:Vec3,size:(u32,u32))->bool{
        let lips=lines(plan,eye);
        let size=if lips.is_empty(){(1,1)}else{size};
        if (self.layer[0].texture().width(),self.layer[0].texture().height())!=size { self.layer=Self::targets(g,size); }
        if lips.is_empty(){self.active=None;return false;}
        let keys:Vec<_>=lips.iter().map(|l|(l.seed,l.links)).collect();
        if self.active.as_ref().is_none_or(|a|a.keys!=keys){
            let lip=g.buf(&lips,Bu::STORAGE);
            let parcels=g.zeros(48*ROWS as u64*lips.len() as u64,Bu::STORAGE);
            // Adding a nearby fall must not discard already debited
            // parcels. Keep the complete history of each retained pump.
            if let Some(old)=&self.active {
                let mut copy=None;
                let mut start=0;
                for lanes in lips.chunk_by(|a,b| a.seed==b.seed) {
                    if lanes[0].from<0 {break;}
                    let n=lanes.len();
                    if let Some(i)=old.keys.windows(n).position(|v| v==&keys[start..start+n]) {
                        let row=48*u64::from(ROWS);
                        let e=copy.get_or_insert_with(|| g.dev.create_command_encoder(&Default::default()));
                        e.copy_buffer_to_buffer(&old.parcels,i as u64*row,&parcels,start as u64*row,n as u64*row);
                    }
                    start+=n;
                }
                if let Some(e)=copy {g.queue.submit([e.finish()]);}
            }
            let sums=g.zeros(256*256*32+128,Bu::STORAGE);
            let fly=g.bind(&self.sim_l,&[&lip,&parcels,&sums]);
            let (texture,smp)=self.grain.get_or_insert_with(||grain(g));
            let entries=[lip.as_entire_binding(),parcels.as_entire_binding(),wgpu::BindingResource::TextureView(texture),wgpu::BindingResource::Sampler(smp)];
            let entries:Vec<_>=entries.into_iter().enumerate().map(|(i,resource)|wgpu::BindGroupEntry{binding:i as u32,resource}).collect();
            let draw=g.dev.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&self.draw_l,entries:&entries});
            self.active=Some(Active{keys,lip,parcels,sums,fly,draw,fresh:true});
        } else if let Some(a)=&self.active {g.queue.write_buffer(&a.lip,0,cast_slice(&lips));}
        true
    }
    /// Inventory for an isolated circuit on the test card (litres).
    pub fn inventory(&self,g:&Gpu)->(f64,f64,f64) {
        let Some(a)=self.active.as_ref() else {return (0.,0.,0.)};
        let raw=g.read(&a.parcels);
        let held:i64=bytemuck::cast_slice::<_,i32>(&raw).chunks_exact(12).map(|p|i64::from(p[3])).sum();
        let books=g.read(&a.sums);
        let totals=&bytemuck::cast_slice::<_,u32>(&books)[7*65536..];
        (held as f64*1e-6,totals[3] as f64*1e-6,totals[1] as f64*1e-6)
    }
    pub fn running(&self)->bool{self.active.is_some()}
    pub fn fresh(&self)->bool { self.active.as_ref().is_some_and(|a|a.fresh) }
    pub fn step(&mut self,c:&mut wgpu::ComputePass, advance:bool){
        let Some(a)=&mut self.active else{return};
        c.set_bind_group(2,&a.fly,&[]);
        let n=a.keys.len() as u32*ROWS/64;
        if std::mem::take(&mut a.fresh){ c.set_pipeline(&self.sim[0]);c.dispatch_workgroups(n,1,1); }
        if !advance {return;}
        c.set_pipeline(&self.sim[1]);c.dispatch_workgroups(n,1,1);
        c.set_pipeline(&self.sim[2]);c.dispatch_workgroups(32,32,1);
    }
    pub fn layer(&self,i:usize)->&wgpu::TextureView{&self.layer[i]}
    pub fn draw(&self,e:&mut wgpu::CommandEncoder,fields:&wgpu::BindGroup,live:&wgpu::BindGroup,timestamp_writes:Option<wgpu::RenderPassTimestampWrites>){
        let Some(a)=&self.active else{return};
        let mut p=e.begin_render_pass(&wgpu::RenderPassDescriptor{
            color_attachments:&[at(&self.layer[0]),at(&self.layer[1])],depth_stencil_attachment:ds(&self.layer[2],true),timestamp_writes,..Default::default()
        });
        let n=a.keys.len() as u32;
        p.set_pipeline(&self.paint[0]);p.set_bind_group(0,fields,&[]);p.set_bind_group(1,live,&[]);p.set_bind_group(2,&a.draw,&[]);
        p.draw(0..ROWS*6,0..n);
        p.set_pipeline(&self.paint[1]);p.draw(0..6,0..n*ROWS);
    }
}
fn grain(g: &Gpu) -> (wgpu::TextureView, wgpu::Sampler) {
    let (n, c) = (512usize, 32i32);
    let h = |x: i32, y: i32| {
        let mut v = (x.rem_euclid(c) as u32).wrapping_mul(0x27d4eb2d) ^ (y.rem_euclid(c) as u32).wrapping_mul(0x165667b1); v = (v ^ (v >> 15)).wrapping_mul(0x2c1b3c6d);
        v ^= v >> 13;
        v = v.wrapping_mul(0x9e3779b1);
        v ^= v >> 16;
        let a = (v & 0xffff) as f32 / 65536.0 * std::f32::consts::TAU;
        vec2(a.cos(), a.sin())
    };
    let f = |x: f32, y: f32| {
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let d = |a: i32, b: i32| h(i as i32 + a, j as i32 + b).dot(vec2(u - a as f32, v - b as f32));
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        1.3 * l(l(d(0, 0), d(1, 0), s(u)), l(d(0, 1), d(1, 1), s(u)), s(v))
    };
    let e = 0.02;
    let px: Vec<[f32; 4]> = (0..n * n).map(|k| {
        let (x, y) = (((k % n) as f32 + 0.5) / 16.0, ((k / n) as f32 + 0.5) / 16.0);
        [f(x, y), (f(x + e, y) - f(x - e, y)) / (2.0 * e), (f(x, y + e) - f(x, y - e)) / (2.0 * e), 0.0]
    }).collect();
    let half = |v: f32| -> u16 {
        let b = v.to_bits();
        let s = (b >> 16 & 0x8000) as u16;
        let x = (b >> 23 & 255) as i32 - 112;
        if x <= 0 { s } else { s | (x as u16) << 10 | (b >> 13 & 1023) as u16 }
    };
    let v: Vec<u16> = px.iter().flatten().map(|v| half(*v)).collect();
    let t = g.dev.create_texture_with_data(&g.queue, &wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: Tf::Rgba16Float, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[], texture_binding_view_dimension: None }, Default::default(), cast_slice(&v));
    (t.create_view(&Default::default()), g.dev.create_sampler(&wgpu::SamplerDescriptor { address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat, mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::fall::{Jet,Supply};

    fn supply(edge:bool,q:f32)->Supply {
        Supply {jet:Jet {p:vec3(1.0,1.2,1.0), dir:Vec3::X,v:1.4,w:0.15,q,drops:false,
            seed:33,under:if edge {1.0} else {f32::MAX}},
            end:vec3(1.7,0.0,1.0),speed:5.0,wet:true,hits:vec![]}
    }
    fn check_line(edge:bool,q:f32) {
        let mut plan=Plan::default();
        plan.supplies.push(supply(edge,q));
        let lips=lines(&plan,Vec3::ZERO);
        let mut total=0.0;
        for (i,l) in lips.iter().enumerate() {
            assert_eq!(l.links&8!=0,edge);
            assert_eq!(l.links&1!=0,i>0);
            assert_eq!(l.links&2!=0,i+1<lips.len());
            let width=if l.links&3==3 {l.ds} else {l.ds*0.5};
            total+=(1e9*width*l.flux/60.0).round()*60.0/1e6;
        }
        assert!((total-q).abs()<q*0.001);
        assert!(lines(&plan,Vec3::splat(100.0)).is_empty());
    }
    #[test] fn edge_shares_its_whole_current() {check_line(true,150.0);}
    #[test] fn opening_has_its_own_supply() {check_line(false,0.42);}

    #[test] fn a_step_needs_discharge_and_a_drop() {
        use crate::plan::*;
        let mut plan=Plan::default();
        plan.waters.push(Water {lo:Vec3::ZERO,hi:vec3(0.5,1.0,0.25),level:0.8,
            flow:0.5,tint:Vec3::ONE,murk:0.0,mask:[1,2,1,slopes(0.3,1.0)]});
        plan.marks=vec![wet_cell(0.0,0.0,false,0.0,true),wet_cell(-0.25,0.0,false,0.0,true),
            current(Vec2::X,0.0),0,5<<18,5<<18];
        let lips=lines(&plan,Vec3::ZERO);
        assert_eq!(lips.len(),6);
        assert!(lips.iter().all(|l|l.flux>0.0 && l.flux<=0.05 && l.end.y<l.p.y));
        // Exactly the same fall on the incoming face is a grade.
        plan.waters[0].mask[1]=3;
        plan.waters[0].hi.x=0.75;
        let step=plan.marks.clone();
        plan.marks=vec![wet_cell(0.25,0.0,false,0.0,true),step[0],step[1],
            0,step[2],0,5<<18,5<<18,5<<18];
        assert!(lines(&plan,Vec3::ZERO).is_empty());
        plan.waters[0].mask[1]=2;
        plan.marks=step;
        plan.marks[2]=0;
        assert!(lines(&plan,Vec3::ZERO).is_empty());
        plan.marks[2]=current(Vec2::X,0.0);
        plan.marks[1]=plan.marks[0];
        assert!(lines(&plan,Vec3::ZERO).is_empty());
    }

    #[test] fn steep_brook_rejects_continuous_grade() {
        let eye=vec3(732.56,28.55,-363.02);
        let caves=crate::scenes::get("caves").unwrap();
        let plan=crate::trace::plan(&*caves,7|(1<<30),&crate::plan::Aabb::around(eye,Vec3::splat(12.0)));
        let mut list=Vec::new();
        steps(&plan,eye,&mut list);
        // The surveyed 24 cm of continuous bed in ref/BROOK_AIR.md.
        // The grade drops 4-5 cm per fine cell, with no exposed lip.
        let inside=|l:&Lip|l.p.distance(eye)<5.0 && (731.32..=731.56).contains(&l.p.x);
        let flux:f32=list.iter().filter(|l|inside(l)).map(|l|l.flux*l.ds).sum();
        println!("{} candidate lanes, {:.3} L/s across the grade before fine clearance",list.len(),flux*1000.0);
        assert!(flux<0.001);
    }

    /// What the strands of a fall carry is what the plan gives it, jet by jet
    #[test] fn falls_carry_what_the_plan_gives() {
        let eye=vec3(-40.85,3.35,-600.01);
        let caves=crate::scenes::get("caves").unwrap();
        let p=crate::trace::plan(&*caves,7,&crate::plan::Aabb::around(eye,Vec3::splat(16.0)));
        let lanes=lines(&p,eye);
        let mut total=0.0;
        for s in p.supplies.iter() {
            let j=s.jet;
            let own:Vec<_>=lanes.iter().filter(|l|l.seed==j.seed).collect();
            if own.is_empty() {continue;}
            let q=own.iter().map(|l|l.ds*l.flux*if l.links&3==3 {1.0} else {0.5}).sum::<f32>()*1000.0;
            assert!((q-j.q).abs()<0.001,"{q} of {}",j.q);
            total+=q;
        }
        println!("fall {total:.3} L/s");
        assert!(total>1.0);
    }

    #[test] fn strand_programs() {
        for scene in crate::scenes::all() {
            let id=scene.id();
            if crate::scenes::BENCHES.contains(&id) {continue;}
            let own=scene.source();
            for (name,parts) in [
                ("flow", &["@","field.wgsl","wave.wgsl","flow.wgsl","parcels.wgsl","strands.wgsl"][..]),
                ("sheets",&["@","field.wgsl","alive.wgsl","parcels.wgsl","sheets.wgsl"][..]),
                ("shade",&["@","field.wgsl","wave.wgsl","shade.wgsl"][..]),
                ("meet",&["@","field.wgsl","meet.wgsl"][..]),
            ] {
                if name=="meet" {if scene.surface(1).is_none() {continue;}} else if name!="flow" && !matches!(id,"caves"|"sewers") {continue;}
                println!("validating {name} for {id}");
                let src=crate::gpu::compose(name,&own,parts,scene.bodies());
                use wgpu::naga::{front::wgsl,valid::*};
                let m=wgsl::parse_str(&src).unwrap_or_else(|e|panic!("{id} {name}: {}",e.emit_to_string(&src)));
                Validator::new(ValidationFlags::all(),Capabilities::all()).validate(&m)
                    .unwrap_or_else(|e|panic!("{id} {name}: {}",e.emit_to_string(&src)));
            }
        }
    }

    #[test]
    fn pump_ports() {
        use crate::plan::{Pump,Water};
        let mut plan=Plan::default();
        // Two ports at different depths and on opposite sides of the
        // page window. A submerged return starts inside its receiver.
        plan.waters.push(Water{lo:vec3(-14.,-2.,-2.),hi:vec3(14.,0.02,2.),
            level:0.,flow:0.2,tint:Vec3::ONE,murk:0.,mask:[0;4]});
        for (y,z,flow) in [(0.35,0.,0.02),(-0.4,1.,0.06)] {
            plan.pumps.push(Pump{intake:vec3(13.,-0.5,z),reach:0.32,
                mouth:vec3(-13.,y,z),dir:Vec3::X,width:0.38,flow});
        }
        plan.meet();
        assert_eq!(plan.waters[0].flow,0.);
        assert_eq!(plan.circuits.len(),2);
        assert!(plan.circuits[0].end.x > -13.);
        assert_eq!(plan.circuits[1].end.x,-13.);
        let ports=lines(&plan,Vec3::ZERO);
        let q:f32=ports.iter().map(|p|p.flux*p.ds*if p.links&3==3 {1.} else {0.5}).sum();
        assert!((q-0.08).abs()<1e-7);
        plan.pumps[0].intake.y=1.;
        plan.meet();
        assert_eq!(plan.circuits.len(),1);
    }

    // Run the shipping kernels with a full, flat receiver. Start empty,
    // turn off the source and drain the ring to test the actual transfers.
    #[test] fn account_on_card() {
        if std::env::var("ALIKE").is_err(){return;}
        let g=crate::gpu::Gpu::new(&wgpu::Instance::default(),None).0;
        let own=crate::scenes::get("sewers").unwrap().source();
        let src=crate::gpu::compose("flow",&own,&["@","field.wgsl","wave.wgsl","flow.wgsl","parcels.wgsl","strands.wgsl"],false);
        // A shelf across the edge flow, clear of the spring. Only the
        // distance lookup changes. The production collision, runoff and
        // receiver must carry the whole discharge past it.
        let src=src.replace("//CAST d = airSoft(x);", "d = max(x.y-0.82,max(x.x-1.51,x.z-1.45));");
        let mut plan=Plan::default();
        plan.supplies.push(supply(true,1.2));
        let mut spring=supply(false,0.8);
        spring.jet.p.z=2.0;
        // The map stopped following the spring on dry rock. Its
        // parcels must continue down to the actual water at zero.
        spring.end.z=2.0;
        spring.end.y=0.65;
        spring.wet=false;
        plan.supplies.push(spring);
        let mut lips=lines(&plan,Vec3::ZERO);
        let st=Bu::STORAGE;
        let lip=g.buf(&lips,st);
        let ps=g.zeros(48*ROWS as u64*lips.len() as u64,st);
        let sums=g.zeros(65536*32+128,st);
        let mut a=vec![[0.0f32;4];65536*7];
        for v in &mut a[65536..131072] {v[2]=1.0;}
        let water=g.buf(&a,st);
        let mut beds=vec![[-1.0f32,0.0,1.0,1.0];65536];
        for j in 9..=15 { beds[256*j+12][1]=1.2; }
        let bed=g.buf(&beds,st);
        let ub=g.zeros(1024,Bu::UNIFORM);
        let kernels=["flyStrands","receiveStrands"].map(|entry|{
            let p=g.compute(&src,entry).unwrap();
            let bind=|group,bufs:&[(u32,&wgpu::Buffer)]|{
                let entries:Vec<_>=bufs.iter().map(|(i,b)|wgpu::BindGroupEntry{binding:*i,resource:b.as_entire_binding()}).collect();
                g.dev.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&p.get_bind_group_layout(group),entries:&entries})
            };
            let b=if entry=="flyStrands" {bind(1,&[(0,&ub),(1,&water),(3,&bed)])} else {bind(1,&[(0,&ub),(1,&water)])};
            let c=if entry=="flyStrands" {bind(2,&[(0,&lip),(1,&ps),(2,&sums)])} else {bind(2,&[(2,&sums)])};
            (p,b,c)
        });
        for t in 1..=360+ROWS {
            if t==361 {
                for l in &mut lips {l.flux=0.0;}
                g.queue.write_buffer(&lip,0,cast_slice(&lips));
            }
            let mut u=[0.0f32;192];
            u[6]=t as f32/60.0;
            u[45]=(t*2) as f32;
            g.queue.write_buffer(&ub,0,cast_slice(&u));
            let mut e=g.dev.create_command_encoder(&Default::default());
            {
                let mut c=e.begin_compute_pass(&Default::default());
                for (i,(p,b,d)) in kernels.iter().enumerate(){
                    c.set_pipeline(p); c.set_bind_group(1,b,&[]); c.set_bind_group(2,d,&[]);
                    if i==0 { c.dispatch_workgroups(ROWS/64*lips.len() as u32,1,1); } else { c.dispatch_workgroups(32,32,1); }
                }
            }
            g.queue.submit([e.finish()]);
        }
        let words=g.read(&sums);
        let totals=&cast_slice::<u8,i32>(&words)[458752..];
        let water=g.read(&water);
        let landed:f64=cast_slice::<u8,[f32;4]>(&water)[..65536].iter().map(|x|x[0].max(0.0) as f64*0.0064).sum();
        println!("born {} uL, received {} uL, depth integral {landed} m3",totals[0],totals[1]);
        assert_eq!(totals[0],totals[7],"some water never reached a column");
        assert_eq!(totals[0],totals[1]);
        assert_eq!(totals[2],0);
        assert_eq!(totals[5],0,"expired with water still on the rock");
        assert!(totals[6]>0,"nothing entered the rock film");
        assert!((totals[3] as f64/7_200_000.0-1.0).abs()<0.001);
        let drawn:f64=cast_slice::<u8,[f32;4]>(&water)[..65536].iter().map(|x|-x[0].min(0.0) as f64*0.0064).sum();
        assert!((drawn/0.0072-1.0).abs()<0.001);
        assert!((landed/0.012-1.0).abs()<0.001);
    }
}
#[cfg(test)] #[path="impact_test.rs"] mod impact_test;
