//! Loose matter round the player: salt crust that bears, cracks and breaks, and
//! sand that the wind moves (docs/WIND.md). Nothing here knows a level: a land
//! says what lies loose on it (`far::Surface::loose`).
//!
//! The crust's plates and fragments are fixed by place. What a walker has done
//! is one list of breaks, where and how hard; the card makes the broken pieces
//! out of each (shaders/loose.wgsl). The sand is a thickness in cells of 2 cm
//! that lives on the card (shaders/loose_sim.wgsl). One wind, slack behind what
//! stands up and in gusts, moves sand, grains and dust.
use crate::{far::Surface,gpu::{Gpu,shader}};
use glam::{dvec2,DVec2,DVec3,Vec3,Vec4};
use std::collections::HashMap;
use wgpu::{BufferUsages as B,BindingType as Binding,ShaderStages as S,TextureFormat as T,TextureView};

/// the near patch with sand and relief, and how far the crust is drawn
pub const NEAR:f32=7.;
pub const RADIUS:f32=30.;
const FRAG:f64=0.13;
const POLY:f64=1.52;
const SAND_N:i64=768;
const SAND_CELL:f64=0.02;
const BASE_N:i64=128;
const BASE_CELL:f64=0.5;
/// breaks on the card at once, and kept in all
const SHOWN:usize=600;
const KEPT:usize=3000;
const CRESTS:usize=96;
const HAZE:u32=420;
const PLUME:u32=110;
/// crests are looked for on a grid this wide, this far out
const LOOK:f64=6.;
const LOOKED:i64=28;
const GRAINS:u32=150000;
const PUFFS:usize=16;
const PUFF:u32=220;

/// The same hash as in shaders/loose_common.wgsl.
pub fn lh(x:i32,z:i32,salt:u32)->u32 {
    let mut v=(x as u32).wrapping_mul(0x8da6b343)^(z as u32).wrapping_mul(0xd8163841)^salt.wrapping_mul(0xcb1ab31f);
    v=(v^(v>>16)).wrapping_mul(0x7feb352d);
    v=(v^(v>>15)).wrapping_mul(0x846ca68b);
    v^(v>>16)
}
fn unit2(h:u32)->DVec2 {dvec2((h&65535) as f64,(h>>16) as f64)/65536.}
fn unit1(h:u32)->f64 {(h>>8) as f64/16777216.}
fn vn(q:DVec2,salt:u32)->f64 {
    let i=q.floor();
    let f=q-i;
    let t=f*f*(DVec2::splat(3.)-2.*f);
    let (x,z)=(i.x as i64 as i32,i.y as i64 as i32);
    let a=unit1(lh(x,z,salt))*(1.-t.x)+unit1(lh(x.wrapping_add(1),z,salt))*t.x;
    let b=unit1(lh(x,z.wrapping_add(1),salt))*(1.-t.x)+unit1(lh(x.wrapping_add(1),z.wrapping_add(1),salt))*t.x;
    (a*(1.-t.y)+b*t.y)*2.-1.
}
/// The great polygons of a salt crust: metres to the nearest edge, and numbers
/// for the polygon and for that edge. Card and planner share it.
pub fn polygon(seed:u32,p:DVec2)->(f64,u32,u32) {
    let q=p/POLY;
    let q=q+0.030*dvec2(vn(q*4.,11),vn(q*4.,12));
    let k=q.floor();
    let f=q-k;
    let (mut a,mut b,mut ia,mut ib)=(10.,10.,0,0);
    for z in -1..=1 {for x in -1..=1 {
        let h=lh((k.x as i64+x) as i32,(k.y as i64+z) as i32,seed.wrapping_add(46));
        let r=(dvec2(x as f64,z as f64)+0.15+unit2(h)*0.7-f).length_squared();
        if r<a {b=a;ib=ia;a=r;ia=h;} else if r<b {b=r;ib=h;}
    }}
    ((b.sqrt()-a.sqrt())*0.76,ia,ia^ib)
}

#[derive(Clone,Copy)]
struct Mark {at:DVec2,ahead:(f32,f32),half:(f32,f32),depth:f32}

/// where a boot came down on the crust: which way, how deep it went (under
/// 5 mm: the crust bore), how far the break reaches, the seam near by
#[derive(Clone,Copy)]
struct Break {at:DVec2,ahead:(f32,f32),depth:f32,reach:f32,rim:(f32,f32),seed:f32}

/// what a foot did to the ground
#[derive(Default,Clone,Copy)]
pub struct Gave {
    /// pieces newly broken and newly cracked
    pub broke:u32, pub cracked:u32,
    /// there was sand, or crust, under it
    pub sand:f32, pub crust:bool,
}

#[repr(C)] #[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable,Default)]
struct Uniform {
    right:Vec4,up:Vec4,forward:Vec4,sun:Vec4,eye:Vec4,cascade:Vec4,wind:Vec4,gust:Vec4,
    window:[i32;4],lattice:[i32;4],part:Vec4,cells:[i32;4],cellpart:Vec4,snap:Vec4,
    marks:[Vec4;16],puffs:[Vec4;PUFFS],
    // where stairs are cut into the ground: lip and half width; run
    cuts:[Vec4;16],
}

pub struct Loose {
    seed:u32,
    breaks:Vec<Break>, fresh:bool, placed:Option<(DVec2,(i64,i64))>,
    break_buffer:wgpu::Buffer, grid_buffer:wgpu::Buffer,
    marks:Vec<Mark>,
    puffs:[(DVec3,f64);PUFFS], next_puff:usize,
    /// height without crust, salt, sand, rock; which world cell lies in a slot
    base:Vec<Vec4>, held:Vec<Option<(i64,i64)>>, lee_buffer:wgpu::Buffer, leeward:DVec2,
    /// crests sand streams from: what was looked at, by place; those shown
    looked:HashMap<(i64,i64),Option<(DVec3,f32)>>, next_look:i64, crests:Vec<(DVec3,f32)>, crest_buffer:wgpu::Buffer,
    /// the eye is far under the ground: nothing of this is in sight
    deep:bool,
    /// each foot: where it was, whether it swings, where it last trod, how fast
    feet:[(DVec3,bool,DVec3,f64);2],
    centre:Option<(i64,i64)>,
    window:Option<(i64,i64)>, seeded:Option<(i64,i64)>,
    clock:f64, since:f64, run:DVec2, stepping:bool,
    anchor:DVec2,
    numbers:wgpu::Buffer, blow:wgpu::Buffer, base_buffer:wgpu::Buffer,
    frame:wgpu::BindGroup, frame_sim:wgpu::BindGroup, draw:wgpu::BindGroup, sim:wgpu::BindGroup, air:wgpu::BindGroup, none:wgpu::BindGroup,
    passes:[wgpu::ComputePipeline;4],
    ground:wgpu::RenderPipeline, cast:wgpu::RenderPipeline, grains:wgpu::RenderPipeline, dust:wgpu::RenderPipeline,
    near:(wgpu::Buffer,u32), far:(wgpu::Buffer,u32), out:(wgpu::Buffer,u32), shade:(wgpu::Buffer,u32),
}

/// a square grid of cells without those whose both numbers lie in `hole`
fn grid(n:u32,hole:std::ops::Range<u32>)->Vec<u32> {
    let mut out=vec![];
    let row=n+1;
    for z in 0..n {for x in 0..n {
        if hole.contains(&x) && hole.contains(&z) {continue}
        let v=z*row+x;
        out.extend([v,v+row,v+row+1,v,v+row+1,v+1]);
    }}
    out
}

impl Loose {
    pub fn new(g:&Gpu,seed:u32)->Self {
        let layout=|list:&[(S,Binding)]|{
            let e:Vec<_>=list.iter().enumerate().map(|(i,&(visibility,ty))|wgpu::BindGroupLayoutEntry{binding:i as u32,visibility,ty,count:None}).collect();
            g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{label:Some("loose"),entries:&e})
        };
        let buffer=|ty|Binding::Buffer{ty,has_dynamic_offset:false,min_binding_size:None};
        let un=buffer(wgpu::BufferBindingType::Uniform);
        let ro=buffer(wgpu::BufferBindingType::Storage{read_only:true});
        let rw=buffer(wgpu::BufferBindingType::Storage{read_only:false});
        let all=S::VERTEX|S::FRAGMENT|S::COMPUTE;
        let frame_layout=layout(&[(all,un),(all,ro),(all,ro)]);
        let draw_layout=layout(&[(S::VERTEX|S::FRAGMENT,ro),(S::VERTEX|S::FRAGMENT,ro),(S::VERTEX|S::FRAGMENT,ro)]);
        let break_buffer=g.zeros((SHOWN*48) as u64,B::STORAGE);
        let grid_buffer=g.zeros((BASE_N*BASE_N*16) as u64,B::STORAGE);
        let lee_buffer=g.zeros((BASE_N*BASE_N*4) as u64,B::STORAGE);
        let crest_buffer=g.zeros((CRESTS*32) as u64,B::STORAGE);
        let sim_layout=layout(&[(S::COMPUTE,rw),(S::COMPUTE,rw)]);
        let air_layout=layout(&[(S::VERTEX|S::FRAGMENT,un),(S::VERTEX,ro)]);
        let none_layout=layout(&[]);
        let numbers=g.zeros(size_of::<Uniform>() as u64,B::UNIFORM);
        let blow=g.zeros(64,B::UNIFORM);
        let base_buffer=g.zeros((BASE_N*BASE_N*16) as u64,B::STORAGE);
        let sand=g.zeros((SAND_N*SAND_N*4) as u64,B::STORAGE);
        let next=g.zeros((SAND_N*SAND_N*4) as u64,B::STORAGE);
        let frame=g.bind(&frame_layout,&[&numbers,&base_buffer,&lee_buffer]);
        let frame_sim=g.bind(&frame_layout,&[&numbers,&base_buffer,&lee_buffer]);
        let draw=g.bind(&draw_layout,&[&break_buffer,&sand,&grid_buffer]);
        let sim=g.bind(&sim_layout,&[&sand,&next]);
        let air=g.bind(&air_layout,&[&blow,&crest_buffer]);
        let none=g.bind(&none_layout,&[]);
        let module=|src:String,label|g.dev.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some(label),source:wgpu::ShaderSource::Wgsl(src.into())});
        let moved=module(source("loose_sim.wgsl"),"loose sim");
        let drawn=module(source("loose.wgsl"),"loose");
        let pipeline_layout=|l:&[&wgpu::BindGroupLayout]|g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor{label:None,
            bind_group_layouts:&l.iter().map(|x|Some(*x)).collect::<Vec<_>>(),immediate_size:0});
        let sim_pl=pipeline_layout(&[&frame_layout,&sim_layout]);
        let passes=["seed","lift","land","creep"].map(|e|g.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor{
            label:Some(e),layout:Some(&sim_pl),module:&moved,entry_point:Some(e),compilation_options:Default::default(),cache:None}));
        let ground=crate::engine::rend(g,&drawn,"ground","solid",&[&frame_layout,&draw_layout],&[(T::Rgba16Float,false);4],Some(true));
        let cast=crate::engine::rend(g,&drawn,"shade_cast","blank",&[&frame_layout,&draw_layout],&[],Some(true));
        let air_pl=pipeline_layout(&[&frame_layout,&none_layout,&air_layout]);
        let flying=|vertex,fragment|g.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
            label:Some(vertex),layout:Some(&air_pl),
            vertex:wgpu::VertexState{module:&drawn,entry_point:Some(vertex),compilation_options:Default::default(),buffers:&[]},
            primitive:Default::default(),
            depth_stencil:Some(wgpu::DepthStencilState{format:T::Depth32Float,depth_write_enabled:Some(false),
                depth_compare:Some(wgpu::CompareFunction::GreaterEqual),stencil:Default::default(),bias:Default::default()}),
            multisample:Default::default(),
            fragment:Some(wgpu::FragmentState{module:&drawn,entry_point:Some(fragment),compilation_options:Default::default(),
                targets:&[Some(wgpu::ColorTargetState{format:T::Rgba16Float,blend:Some(wgpu::BlendState::ALPHA_BLENDING),write_mask:wgpu::ColorWrites::ALL})]}),
            multiview_mask:None,cache:None});
        let (grains,dust)=(flying("grains","mote"),flying("dust","haze"));
        let index=|list:Vec<u32>|(g.buf(&list,B::INDEX),list.len() as u32);
        Self{seed,breaks:vec![],fresh:true,placed:None,break_buffer,grid_buffer,lee_buffer,leeward:DVec2::ZERO,looked:HashMap::new(),next_look:0,crests:vec![],crest_buffer,deep:false,marks:vec![],puffs:[(DVec3::ZERO,-100.);PUFFS],next_puff:0,
            base:vec![Vec4::ZERO;(BASE_N*BASE_N) as usize],held:vec![None;(BASE_N*BASE_N) as usize],
            centre:None,feet:[(DVec3::ZERO,false,DVec3::ZERO,0.);2],window:None,seeded:None,clock:0.,since:0.,run:DVec2::ZERO,stepping:false,anchor:DVec2::ZERO,
            numbers,blow,base_buffer,frame,frame_sim,draw,sim,air,none,passes,ground,cast,grains,dust,
            // the rings overlap by a cell or two: their pitches do not meet exactly
            near:index(grid(512,0..0)),far:index(grid(256,65..191)),out:index(grid(256,98..158)),
            // every other vertex of the near grid does for its shadows
            shade:index(grid(256,0..0).into_iter().map(|v|(v/257)*2*513+(v%257)*2).collect())}
    }

    fn at_base(&self,p:DVec2)->Vec4 {
        let c=(p/BASE_CELL).floor();
        let i=(c.x as i64).rem_euclid(BASE_N)+(c.y as i64).rem_euclid(BASE_N)*BASE_N;
        self.base[i as usize]
    }

    /// A foot has come down at `at`, pointing `ahead`; weight 1 is a walking
    /// step. The crust under it gives, the sand is pressed out from under it.
    pub fn step(&mut self,at:DVec3,ahead:Vec3,weight:f32) -> Gave {
        let p=dvec2(at.x,at.z);
        let g=self.at_base(p);
        let mut out=Gave{sand:g.z,..Default::default()};
        // above or below the loose ground it does nothing
        if (at.y as f32-g.x).abs()>0.3 || g.w>0.55 {return out;}
        let a=Vec3::new(ahead.x,0.,ahead.z).normalize_or(Vec3::NEG_Z);
        let a=dvec2(a.x as f64,a.z as f64);
        if g.z>0.2 && self.marks.len()<8 {
            self.marks.push(Mark{at:p,ahead:(a.x as f32,a.y as f32),half:(0.066,0.152),depth:0.034*weight.min(2.).sqrt()});
        }
        if g.y<0.4 {return out;}
        out.crust=true;
        // what the ground right under the sole bears, and how the plate lies
        let (edge,poly,_)=polygon(self.seed,p);
        let luck=|salt|unit1(lh((p.x*61.) as i32,(p.y*61.) as i32,salt)) as f32;
        let load=(weight as f64/strength(edge,poly)) as f32*(0.75+0.5*luck(977));
        let e=0.02;
        let toward=-dvec2(polygon(self.seed,p+DVec2::X*e).0-edge,polygon(self.seed,p+DVec2::Y*e).0-edge).normalize_or_zero();
        let rim=toward*(1.-((edge-0.04)/0.2).clamp(0.,1.));
        // a boot on broken ground only stirs it
        let again=self.breaks.iter().rev().take(400).any(|b|b.depth>0.005 && b.at.distance(p)<0.13);
        let (depth,reach)=if load<0.72 {(0.002,0.2+0.1*luck(3))} else {
            (((load-0.45)*0.065).clamp(0.014,0.062),
             (0.125+0.055*load.min(1.8))*(1.+0.35*rim.length() as f32)*(0.85+0.3*luck(5)))
        };
        self.breaks.push(Break{at:p,ahead:(a.x as f32,a.y as f32),depth,reach,rim:(rim.x as f32,rim.y as f32),seed:(luck(41)*4096.).floor()});
        if self.breaks.len()>KEPT {self.breaks.remove(0);}
        self.fresh=true;
        if depth<0.005 {
            out.cracked=1;
        } else {
            out.broke=if again {1} else {2+(load*2.5) as u32};
            out.cracked=2;
            let y=at.y.max(g.x as f64)+0.01;
            self.puffs[self.next_puff]=(DVec3::new(p.x,y,p.y),self.clock);
            self.next_puff=(self.next_puff+1)%PUFFS;
        }
        out
    }

    /// The breaks near the eye for the card, and which of them touch each cell.
    fn place_breaks(&mut self,g:&Gpu,p:DVec2) {
        let cell=((p.x/8.).floor() as i64,(p.y/8.).floor() as i64);
        if !self.fresh && self.placed==Some((self.anchor,cell)) {return}
        self.fresh=false;
        self.placed=Some((self.anchor,cell));
        let mut near:Vec<&Break>=self.breaks.iter().rev().filter(|b|b.at.distance(p)<RADIUS as f64-1.).take(SHOWN).collect();
        near.reverse();
        let mut list=Vec::with_capacity(near.len()*3);
        let mut cells=vec![[0u32;4];(BASE_N*BASE_N) as usize];
        // newest first: a cell that is full forgets the oldest
        for (i,b) in near.iter().enumerate().rev() {
            let span=(b.reach*2.2) as f64;
            let lo=((b.at-span)/BASE_CELL).floor();
            let hi=((b.at+span)/BASE_CELL).floor();
            for z in lo.y as i64..=hi.y as i64 {for x in lo.x as i64..=hi.x as i64 {
                let k=(x.rem_euclid(BASE_N)+z.rem_euclid(BASE_N)*BASE_N) as usize;
                if let Some(slot)=cells[k].iter_mut().find(|v|**v==0) {*slot=i as u32+1;}
            }}
        }
        for b in &near {
            list.push(Vec4::new((b.at.x-self.anchor.x) as f32,(b.at.y-self.anchor.y) as f32,b.ahead.0,b.ahead.1));
            list.push(Vec4::new(b.depth,b.reach,b.rim.0,b.rim.1));
            list.push(Vec4::new(b.seed,0.,0.,0.));
        }
        // the older one first, so that the later step lies on top
        for c in &mut cells {c.sort_by_key(|&v|if v==0 {u32::MAX} else {v});}
        if !list.is_empty() {g.queue.write_buffer(&self.break_buffer,0,bytemuck::cast_slice(&list));}
        g.queue.write_buffer(&self.grid_buffer,0,bytemuck::cast_slice(&cells));
    }

    /// How hard the wind blows in each held cell, over the open wind: slack
    /// behind higher ground, faster up a slope and over its top.
    fn shelter(&self,g:&Gpu,c:(i64,i64),dir:DVec2) {
        let h=|x:f64,z:f64|{
            let k=((x.floor() as i64).clamp(c.0-BASE_N/2,c.0+BASE_N/2-1),(z.floor() as i64).clamp(c.1-BASE_N/2,c.1+BASE_N/2-1));
            self.base[(k.0.rem_euclid(BASE_N)+k.1.rem_euclid(BASE_N)*BASE_N) as usize].x as f64
        };
        let mut all=vec![1f32;(BASE_N*BASE_N) as usize];
        for z in c.1-BASE_N/2..c.1+BASE_N/2 {for x in c.0-BASE_N/2..c.0+BASE_N/2 {
            let here=h(x as f64,z as f64);
            let back=|m:f64|h(x as f64+0.5-dir.x*m/BASE_CELL,z as f64+0.5-dir.y*m/BASE_CELL);
            let behind=[1.5,3.,6.,11.].iter().map(|&m|(back(m)-here)/m).fold(-1f64,f64::max);
            let slack=((behind-0.02)/0.16).clamp(0.,1.);
            let rise=(here-back(5.))/5.;
            let fast=(1.+2.2*rise).clamp(0.75,1.45);
            all[(x.rem_euclid(BASE_N)+z.rem_euclid(BASE_N)*BASE_N) as usize]=(fast*(1.-0.9*slack)) as f32;
        }}
        g.queue.write_buffer(&self.lee_buffer,0,bytemuck::cast_slice(&all));
    }

    /// Look a few places further for crests the sand streams from: ground that
    /// rose up the wind and drops steeply beyond.
    fn look(&mut self,land:&impl Surface,p:DVec2,dir:DVec2) {
        let side=2*LOOKED+1;
        let c=((p.x/LOOK).floor() as i64,(p.y/LOOK).floor() as i64);
        for _ in 0..60 {
            let k=self.next_look.rem_euclid(side*side);
            self.next_look+=1;
            if k==0 {
                // a round is done: the nearest, a little apart from each other
                self.looked.retain(|k,_|(k.0-c.0).abs()<=LOOKED+4 && (k.1-c.1).abs()<=LOOKED+4);
                let mut found:Vec<(DVec3,f32)>=self.looked.values().flatten().copied().collect();
                found.sort_by(|a,b|dvec2(a.0.x,a.0.z).distance(p).total_cmp(&dvec2(b.0.x,b.0.z).distance(p)));
                self.crests.clear();
                for f in found {
                    if self.crests.len()<CRESTS && self.crests.iter().all(|o|o.0.distance(f.0)>4.5) {self.crests.push(f);}
                }
            }
            let cell=(c.0+k%side-LOOKED,c.1+k/side-LOOKED);
            if self.looked.contains_key(&cell) {continue}
            let at=dvec2(cell.0 as f64+unit1(lh(cell.0 as i32,cell.1 as i32,19)),cell.1 as f64+unit1(lh(cell.0 as i32,cell.1 as i32,23)))*LOOK;
            let h=|q:DVec2|land.loose(q)[0] as f64;
            let mut best:Option<(DVec3,f32)>=None;
            if land.loose(at)[2]>0.6 {
                // along the wind through the cell, for the brink
                let line:Vec<f64>=(-4..=7).map(|i|h(at+dir*(i as f64*2.))).collect();
                for i in 2..6 {
                    let (rose,drop)=(line[i]-line[i-2],line[i]-line[i+3]);
                    if rose>0.12 && drop>1.1 && line[i]>=line[i+1] {
                        let q=at+dir*((i as f64-4.)*2.);
                        best=Some((DVec3::new(q.x,line[i],q.y),((drop-0.8)/2.5).clamp(0.3,1.) as f32));
                        break;
                    }
                }
            }
            self.looked.insert(cell,best);
        }
    }

    /// The feet themselves, heel and ball of each, every picture: a foot that
    /// comes to rest on the ground treads it. What it did, and where.
    pub fn walk(&mut self,soles:[[DVec3;2];2],dt:f64)->[Option<(Gave,DVec3)>;2] {
        std::array::from_fn(|i|{
            let [heel,ball]=soles[i];
            let mid=(heel+ball)*0.5;
            let (was,swung,last,pace)=self.feet[i];
            // smoothed: the joints are drawn between the body's own steps
            let now=dvec2(mid.x-was.x,mid.z-was.z).length()/dt.max(0.001);
            let speed=pace+(now.min(20.)-pace)*0.5;
            let low=heel.y.min(ball.y)-(self.at_base(dvec2(mid.x,mid.z)).x as f64);
            // it swung, and now comes to rest
            let lands=swung && speed<1.3 && low<0.2 && low> -0.3;
            self.feet[i]=(mid,swung && !lands || speed>2.5 && now<20.,last,speed);
            if !lands || mid.distance(last)<0.12 {return None;}
            self.feet[i].2=mid;
            let ahead=(ball-heel).as_vec3();
            let fast=((mid.distance(last)-0.6)*0.5).clamp(0.,0.6) as f32;
            let gave=self.step(mid,ahead,1.+fast);
            Some((gave,mid))
        })
    }

    /// Before the picture: what of the ground is held near the eye is brought
    /// up to date, and the numbers of this picture are written.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(&mut self,g:&Gpu,land:&impl Surface,eye:DVec3,axes:[Vec4;3],sun:Vec3,cascade:[f32;4],wind:(f32,DVec2),clock:f64,cuts:&[(DVec3,f32,f32)]) {
        let dt=(clock-self.clock).clamp(0.,0.1);
        self.clock=clock;
        let p=dvec2(eye.x,eye.z);
        // the ground without its crust, in cells of 25 cm round the eye
        let c=((p.x/BASE_CELL).floor() as i64,(p.y/BASE_CELL).floor() as i64);
        let (strength,dir)=wind;
        if self.centre!=Some(c) || self.leeward!=dir {
            self.centre=Some(c);
            let mut any=false;
            for z in c.1-BASE_N/2..c.1+BASE_N/2 {for x in c.0-BASE_N/2..c.0+BASE_N/2 {
                let i=(x.rem_euclid(BASE_N)+z.rem_euclid(BASE_N)*BASE_N) as usize;
                if self.held[i]==Some((x,z)) {continue}
                self.held[i]=Some((x,z));
                self.base[i]=Vec4::from_array(land.loose(dvec2(x as f64,z as f64)*BASE_CELL));
                any=true;
            }}
            if any {g.queue.write_buffer(&self.base_buffer,0,bytemuck::cast_slice(&self.base));}
            if any || self.leeward!=dir {self.shelter(g,c,dir);}
            self.leeward=dir;
        }
        self.deep=eye.y<self.at_base(p).x as f64-4.;
        if strength>0.05 && !self.deep {self.look(land,p,dir);}
        let anchor=(p/4.).floor()*4.;
        self.anchor=anchor;
        let lattice=|size:f64|{let q=anchor/size;let k=q.floor();(k.as_ivec2(),(q-k).as_vec2())};
        let (frag,frag_part)=lattice(FRAG);
        let (poly,poly_part)=lattice(POLY);
        let (cell,cell_part)=lattice(SAND_CELL);
        let (bc,bc_part)=lattice(BASE_CELL);
        let first=((p.x/SAND_CELL).floor() as i64-SAND_N/2,(p.y/SAND_CELL).floor() as i64-SAND_N/2);
        // a step of the sand twelve times a second while the wind carries it
        self.since+=dt;
        self.stepping=!self.marks.is_empty() || (strength>0.02 && self.since>=1./12.);
        if self.stepping {self.since=(self.since-1./12.).clamp(0.,1./12.);}
        let old=self.window;
        // the window moves in whole strides, so the card seeds seldom
        let moved=old.is_none_or(|o|(o.0-first.0).abs()>24 || (o.1-first.1).abs()>24);
        let now=if moved {first} else {old.unwrap()};
        self.window=Some(now);
        let mut u=Uniform::default();
        u.right=axes[0]; u.up=axes[1]; u.forward=axes[2];
        u.sun=sun.extend(0.);
        u.eye=Vec4::new((eye.x-anchor.x) as f32,eye.y as f32,(eye.z-anchor.y) as f32,RADIUS);
        u.cascade=Vec4::from_array(cascade);
        u.wind=Vec4::new(dir.x as f32,dir.y as f32,strength,(clock%3600.) as f32);
        let across=dvec2(-dir.y,dir.x);
        let corner=((p-30.72)/0.24).floor()*0.24-anchor;
        u.gust=Vec4::new(((anchor.dot(dir)-clock*3.)/7.).rem_euclid(4096.) as f32,(anchor.dot(across)/2.6).rem_euclid(4096.) as f32,corner.x as f32,corner.y as f32);
        let before=match old {Some(o) if moved=>(o.0 as i32,o.1 as i32),Some(_)=>(now.0 as i32,now.1 as i32),None=>(i32::MAX,i32::MAX)};
        u.window=[now.0 as i32,now.1 as i32,before.0,before.1];
        u.lattice=[frag.x,frag.y,poly.x,poly.y];
        u.part=Vec4::new(frag_part.x,frag_part.y,poly_part.x,poly_part.y);
        u.cells=[cell.x,cell.y,bc.x,bc.y];
        u.cellpart=Vec4::new(cell_part.x,cell_part.y,bc_part.x,bc_part.y);
        let corner=((p-3.84)/0.06).floor()*0.06-anchor;
        u.snap=Vec4::new(corner.x as f32,corner.y as f32,f32::from_bits(self.seed),self.marks.len() as f32);
        for (i,m) in self.marks.drain(..).enumerate() {
            u.marks[2*i]=Vec4::new((m.at.x-anchor.x) as f32,(m.at.y-anchor.y) as f32,m.ahead.0,m.ahead.1);
            u.marks[2*i+1]=Vec4::new(m.half.0,m.half.1,m.depth,0.);
        }
        for (i,(at,when)) in self.puffs.iter().enumerate() {
            u.puffs[i]=Vec4::new((at.x-anchor.x) as f32,at.y as f32,(at.z-anchor.y) as f32,(when%3600.) as f32);
        }
        let near=cuts.iter().filter(|c|dvec2(c.0.x,c.0.z).distance(p)<(RADIUS+c.2) as f64+4.).take(8);
        for (i,&(lip,half,run)) in near.enumerate() {
            u.cuts[2*i]=Vec4::new((lip.x-anchor.x) as f32,lip.y as f32,(lip.z-anchor.y) as f32,half);
            u.cuts[2*i+1]=Vec4::new(run,0.,0.,0.);
        }
        g.queue.write_buffer(&self.numbers,0,bytemuck::bytes_of(&u));
        self.place_breaks(g,p);
        let mut list=vec![Vec4::ZERO;CRESTS*2];
        for (i,&(at,power)) in self.crests.iter().enumerate() {
            list[2*i]=Vec4::new((at.x-anchor.x) as f32,at.y as f32,(at.z-anchor.y) as f32,power);
            list[2*i+1]=Vec4::new(unit1(lh(at.x as i32,at.z as i32,7)) as f32,5.+3.*power,0.,0.);
        }
        g.queue.write_buffer(&self.crest_buffer,0,bytemuck::cast_slice(&list));
        // what flies
        self.run+=dir*(strength as f64*2.4*dt);
        let turn=|v:f64|v.rem_euclid(1.) as f32;
        let low=1.-((sun.y as f64-0.05)/0.66).clamp(0.,1.) as f32;
        let day=((sun.y+0.15)/0.29).clamp(0.,1.);
        let direct=Vec3::new(4.95,4.55,3.84).lerp(Vec3::new(5.1,2.56,1.19),low)*(sun.y*14.).clamp(0.,1.);
        let ambient=Vec3::new(0.28,0.36,0.49).lerp(Vec3::new(0.129,0.161,0.309),low)*(day*0.995+0.005);
        let air=[Vec4::new(turn(eye.x/14.),turn(eye.z/14.),turn(self.run.x/14.),turn(self.run.y/14.)),
            Vec4::new(0.,0.,(clock%600.) as f32,0.),
            (direct*(0.035+0.22*sun.y.max(0.))).extend(0.),ambient.extend(0.)];
        g.queue.write_buffer(&self.blow,0,bytemuck::cast_slice(&air));
    }

    pub fn simulate(&mut self,e:&mut wgpu::CommandEncoder) {
        if self.deep {return;}
        let seeding=self.seeding();
        if !seeding && !self.stepping {return;}
        let mut p=e.begin_compute_pass(&Default::default());
        p.set_bind_group(0,&self.frame_sim,&[]);
        p.set_bind_group(1,&self.sim,&[]);
        for (i,pipe) in self.passes.iter().enumerate() {
            if i==0 && !seeding || i>0 && !self.stepping {continue}
            p.set_pipeline(pipe);
            p.dispatch_workgroups(SAND_N as u32/8,SAND_N as u32/8,1);
        }
    }
    fn seeding(&mut self)->bool {
        let now=self.window;
        let fresh=now!=self.seeded;
        self.seeded=now;
        fresh
    }

    /// into the targets of the ground
    pub fn solid<'a>(&'a self,pass:&mut wgpu::RenderPass<'a>) {
        if self.deep {return;}
        pass.set_pipeline(&self.ground);
        pass.set_bind_group(0,&self.frame,&[]);
        pass.set_bind_group(1,&self.draw,&[]);
        for (i,(buf,n)) in [&self.near,&self.far,&self.out].into_iter().enumerate() {
            pass.set_index_buffer(buf.slice(..),wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..*n,0,i as u32..i as u32+1);
        }
    }
    /// into the nearest map of the sun
    pub fn shadow<'a>(&'a self,pass:&mut wgpu::RenderPass<'a>) {
        if self.deep {return;}
        pass.set_pipeline(&self.cast);
        pass.set_bind_group(0,&self.frame,&[]);
        pass.set_bind_group(1,&self.draw,&[]);
        pass.set_index_buffer(self.shade.0.slice(..),wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.shade.1,0,0..1);
    }
    /// over the lit picture, behind whatever stands in it
    pub fn air(&self,e:&mut wgpu::CommandEncoder,light:&TextureView,depth:&TextureView) {
        if self.deep {return;}
        let mut p=e.begin_render_pass(&wgpu::RenderPassDescriptor{
            color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:light,depth_slice:None,resolve_target:None,
                ops:wgpu::Operations{load:wgpu::LoadOp::Load,store:wgpu::StoreOp::Store}})],
            depth_stencil_attachment:Some(wgpu::RenderPassDepthStencilAttachment{view:depth,
                depth_ops:Some(wgpu::Operations{load:wgpu::LoadOp::Load,store:wgpu::StoreOp::Store}),stencil_ops:None}),
            ..Default::default()});
        p.set_pipeline(&self.dust);
        p.set_bind_group(0,&self.frame,&[]);
        p.set_bind_group(1,&self.none,&[]);
        p.set_bind_group(2,&self.air,&[]);
        p.draw(0..6,0..HAZE+CRESTS as u32*PLUME);
        p.set_pipeline(&self.grains);
        p.draw(0..6,0..GRAINS+PUFFS as u32*PUFF);
    }
}
/// thick ground bears, thin gives; the seams of the polygons are hollow
fn strength(edge:f64,poly:u32)->f64 {
    (0.55+1.15*unit1(poly.wrapping_mul(2654435761)).powi(2))*(1.-0.35*(1.-edge/0.12).clamp(0.,1.))
}
fn source(name:&str)->String {shader("loose_common.wgsl")+"\n"+&shader(name)}

#[cfg(test)]
#[test]
fn loose_programs() {
    use wgpu::naga::{front::wgsl,valid::*};
    for name in ["loose_sim.wgsl","loose.wgsl"] {
        let src=source(name);
        let module=wgsl::parse_str(&src).unwrap_or_else(|e|panic!("{}",e.emit_to_string(&src)));
        Validator::new(ValidationFlags::all(),Capabilities::empty()).validate(&module).unwrap_or_else(|e|panic!("{}",e.emit_to_string(&src)));
    }
}
