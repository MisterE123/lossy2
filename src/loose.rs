//! Loose matter round the player: salt crust that bears, cracks and breaks, and
//! sand that the wind moves (docs/WIND.md). Nothing here knows a level: a land
//! says what lies loose on it (`far::Surface::loose`).
//!
//! The crust's plates and fragments are fixed by place. What a walker has done
//! to a fragment is kept here by its address and copied to the card. The sand is
//! a thickness in cells of 2 cm that lives on the card (shaders/loose_sim.wgsl).
use crate::{far::Surface,gpu::{Gpu,shader}};
use glam::{dvec2,DVec2,DVec3,Vec3,Vec4};
use std::collections::HashMap;
use wgpu::{BufferUsages as B,BindingType as Binding,ShaderStages as S,TextureFormat as T,TextureView};

pub const RADIUS:f32=7.;
const FRAG:f64=0.13;
const POLY:f64=1.52;
const SAND_N:i64=768;
const SAND_CELL:f64=0.02;
const BASE_N:i64=96;
const BASE_CELL:f64=0.25;
const STATE_N:i64=256;
const GRAINS:u32=150000;
const PUFFS:usize=16;
const PUFF:u32=220;
const SOLES:usize=48;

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

/// what was done to one fragment
#[derive(Clone,Copy,Default)]
struct Piece {sink:f32,tip:(f32,f32),crack:f32}
impl Piece {
    fn word(&self)->u32 {
        let t=|v:f32|((v/0.45).clamp(-1.,1.)*127.+128.).round() as u32;
        (self.sink/0.06*255.).clamp(0.,255.) as u32|t(self.tip.0)<<8|t(self.tip.1)<<16|((self.crack*255.) as u32)<<24
    }
}
const WHOLE:u32=128<<8|128<<16;

#[derive(Clone,Copy)]
struct Mark {at:DVec2,ahead:(f32,f32),half:(f32,f32),depth:f32}

/// where a sole went into the crust, and how deep (m)
#[derive(Clone,Copy)]
struct Sole {at:DVec2,ahead:(f32,f32),depth:f32,seed:f32}

/// what a foot did to the ground
#[derive(Default,Clone,Copy)]
pub struct Gave {
    /// fragments newly broken and newly cracked
    pub broke:u32, pub cracked:u32,
    /// there was sand, or crust, under it
    pub sand:f32, pub crust:bool,
}

#[repr(C)] #[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable,Default)]
struct Uniform {
    right:Vec4,up:Vec4,forward:Vec4,sun:Vec4,eye:Vec4,cascade:Vec4,wind:Vec4,
    window:[i32;4],lattice:[i32;4],part:Vec4,cells:[i32;4],cellpart:Vec4,snap:Vec4,
    marks:[Vec4;16],puffs:[Vec4;PUFFS],
    // where stairs are cut into the ground: lip and half width; run
    cuts:[Vec4;16],
}

pub struct Loose {
    seed:u32,
    pieces:HashMap<(i32,i32),Piece>,
    changed:Vec<(i32,i32)>,
    marks:Vec<Mark>,
    soles:Vec<Sole>, sole_buffer:wgpu::Buffer,
    puffs:[(DVec3,f64);PUFFS], next_puff:usize,
    /// height without crust, salt, sand, rock; which world cell lies in a slot
    base:Vec<Vec4>, held:Vec<Option<(i64,i64)>>,
    /// each foot: where it was, whether it swings, where it last trod, how fast
    feet:[(DVec3,bool,DVec3,f64);2],
    centre:Option<(i64,i64)>, state_at:Option<(i32,i32)>,
    window:Option<(i64,i64)>, seeded:Option<(i64,i64)>,
    clock:f64, since:f64, run:DVec2, stepping:bool,
    anchor:DVec2,
    numbers:wgpu::Buffer, blow:wgpu::Buffer, base_buffer:wgpu::Buffer, state:wgpu::Buffer,
    frame:wgpu::BindGroup, frame_sim:wgpu::BindGroup, draw:wgpu::BindGroup, sim:wgpu::BindGroup, air:wgpu::BindGroup, none:wgpu::BindGroup,
    passes:[wgpu::ComputePipeline;4],
    ground:wgpu::RenderPipeline, cast:wgpu::RenderPipeline, grains:wgpu::RenderPipeline,
    near:(wgpu::Buffer,u32), far:(wgpu::Buffer,u32), shade:(wgpu::Buffer,u32),
}

fn grid(n:u32,hole:bool)->Vec<u32> {
    let mut out=vec![];
    let row=n+1;
    for z in 0..n {for x in 0..n {
        // a cell of overlap: the two pitches do not meet exactly
        if hole && (n/4+1..3*n/4-1).contains(&x) && (n/4+1..3*n/4-1).contains(&z) {continue}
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
        let frame_layout=layout(&[(all,un),(all,ro)]);
        let draw_layout=layout(&[(S::VERTEX|S::FRAGMENT,ro),(S::VERTEX|S::FRAGMENT,ro),(S::VERTEX|S::FRAGMENT,ro)]);
        let sole_buffer=g.zeros(((1+2*SOLES)*16) as u64,B::STORAGE);
        let sim_layout=layout(&[(S::COMPUTE,rw),(S::COMPUTE,rw)]);
        let air_layout=layout(&[(S::VERTEX,un)]);
        let none_layout=layout(&[]);
        let numbers=g.zeros(size_of::<Uniform>() as u64,B::UNIFORM);
        let blow=g.zeros(64,B::UNIFORM);
        let base_buffer=g.zeros((BASE_N*BASE_N*16) as u64,B::STORAGE);
        let state=g.zeros((STATE_N*STATE_N*4) as u64,B::STORAGE);
        let sand=g.zeros((SAND_N*SAND_N*4) as u64,B::STORAGE);
        let next=g.zeros((SAND_N*SAND_N*4) as u64,B::STORAGE);
        let frame=g.bind(&frame_layout,&[&numbers,&base_buffer]);
        let frame_sim=g.bind(&frame_layout,&[&numbers,&base_buffer]);
        let draw=g.bind(&draw_layout,&[&state,&sand,&sole_buffer]);
        let sim=g.bind(&sim_layout,&[&sand,&next]);
        let air=g.bind(&air_layout,&[&blow]);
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
        let grains=g.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
            label:Some("grains"),layout:Some(&air_pl),
            vertex:wgpu::VertexState{module:&drawn,entry_point:Some("grains"),compilation_options:Default::default(),buffers:&[]},
            primitive:Default::default(),
            depth_stencil:Some(wgpu::DepthStencilState{format:T::Depth32Float,depth_write_enabled:Some(false),
                depth_compare:Some(wgpu::CompareFunction::GreaterEqual),stencil:Default::default(),bias:Default::default()}),
            multisample:Default::default(),
            fragment:Some(wgpu::FragmentState{module:&drawn,entry_point:Some("mote"),compilation_options:Default::default(),
                targets:&[Some(wgpu::ColorTargetState{format:T::Rgba16Float,blend:Some(wgpu::BlendState::ALPHA_BLENDING),write_mask:wgpu::ColorWrites::ALL})]}),
            multiview_mask:None,cache:None});
        let index=|list:Vec<u32>|(g.buf(&list,B::INDEX),list.len() as u32);
        Self{seed,pieces:HashMap::new(),changed:vec![],marks:vec![],soles:vec![],sole_buffer,puffs:[(DVec3::ZERO,-100.);PUFFS],next_puff:0,
            base:vec![Vec4::ZERO;(BASE_N*BASE_N) as usize],held:vec![None;(BASE_N*BASE_N) as usize],
            centre:None,feet:[(DVec3::ZERO,false,DVec3::ZERO,0.);2],state_at:None,window:None,seeded:None,clock:0.,since:0.,run:DVec2::ZERO,stepping:false,anchor:DVec2::ZERO,
            numbers,blow,base_buffer,state,frame,frame_sim,draw,sim,air,none,passes,ground,cast,grains,
            near:index(grid(512,false)),far:index(grid(256,true)),
            // every other vertex of the near grid does for its shadows
            shade:index(grid(256,false).into_iter().map(|v|(v/257)*2*513+(v%257)*2).collect())}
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
        let across=dvec2(-a.y,a.x);
        if g.z>0.2 && self.marks.len()<8 {
            self.marks.push(Mark{at:p,ahead:(a.x as f32,a.y as f32),half:(0.066,0.152),depth:0.034*weight.min(2.).sqrt()});
        }
        if g.y<0.4 {return out;}
        out.crust=true;
        // what the ground right under the sole bears
        {
            let (edge,poly,_)=polygon(self.seed,p);
            let load=weight as f64/strength(edge,poly);
            let depth=(((load-0.45)*0.045) as f32).clamp(0.0025,0.036);
            let seed=(unit1(lh((p.x*97.) as i32,(p.y*97.) as i32,41))*64.) as f32;
            self.soles.push(Sole{at:p,ahead:(a.x as f32,a.y as f32),depth,seed});
            if self.soles.len()>600 {self.soles.remove(0);}
        }
        let salt=self.seed.wrapping_add(3);
        let k=(p/FRAG).floor();
        for z in -5..=5i64 {for x in -5..=5i64 {
            let cell=((k.x as i64+x) as i32,(k.y as i64+z) as i32);
            let site=(dvec2(cell.0 as f64,cell.1 as f64)+0.15+unit2(lh(cell.0,cell.1,salt))*0.7)*FRAG;
            let d=site-p;
            let r=dvec2(d.dot(across)/0.085,d.dot(a)/0.175).length();
            if r>2.6 {continue}
            // thick ground bears, thin gives; seams of the polygons are hollow
            let (edge,poly,_)=polygon(self.seed,site);
            let seam=(1.-edge/0.12).clamp(0.,1.);
            let luck=unit1(lh(cell.0,cell.1,977));
            let load=weight as f64/strength(edge,poly)*(0.65+0.7*luck);
            let was=self.pieces.get(&cell).copied().unwrap_or_default();
            let mut now=was;
            let toward=d.normalize_or_zero();
            let tip=|s:f64|((toward.x*s) as f32,(toward.y*s) as f32);
            if r<1.15 {
                if load>0.7 {
                    // goes through: deeper each time, never below the mud's bed
                    let deep=(0.008+0.026*(load-0.7).min(1.)) as f32*(1.15-0.45*r as f32).max(0.3);
                    now.sink=(was.sink+deep*if was.sink>0. {0.35}else{1.}).min(0.042);
                    let lean=(unit2(lh(cell.0,cell.1,31))-0.5)*0.22;
                    let t=tip(0.07+0.12*r);
                    now.tip=(t.0+lean.x as f32,t.1+lean.y as f32);
                    now.crack=1.;
                } else if load>0.3 {
                    now.crack=now.crack.max(0.45+0.3*luck as f32);
                    now.sink=was.sink.max(0.0025);
                }
            } else {
                // round the sole: plates levered up at their outer side, and
                // cracks that run on along the seams
                let reach=(2.6-r)/1.45*load*(0.6+1.6*seam);
                if unit1(lh(cell.0,cell.1,978))<reach*0.55 {
                    now.crack=now.crack.max(0.3+0.5*(2.6-r as f32)/1.45);
                    if r<1.7 && load>0.9 && was.sink==0. {
                        now.tip=tip(-0.10-0.08*luck);
                        now.sink=0.004;
                    }
                }
            }
            if now.word()!=was.word() {
                if now.sink>was.sink+0.006 {out.broke+=1;} else if now.crack>was.crack+0.2 {out.cracked+=1;}
                self.pieces.insert(cell,now);
                self.changed.push(cell);
            }
        }}
        if out.broke>0 {
            let y=at.y.max(g.x as f64)+0.01;
            self.puffs[self.next_puff]=(DVec3::new(p.x,y,p.y),self.clock);
            self.next_puff=(self.next_puff+1)%PUFFS;
        }
        out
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
        if self.centre!=Some(c) {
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
        }
        // the fragments: all anew after a long way, else those just trodden
        let f=((p.x/FRAG).floor() as i32,(p.y/FRAG).floor() as i32);
        if self.state_at.is_none_or(|s|(s.0-f.0).abs()>40 || (s.1-f.1).abs()>40) {
            self.state_at=Some(f);
            self.changed.clear();
            let mut all=vec![WHOLE;(STATE_N*STATE_N) as usize];
            let half=STATE_N as i32/2;
            for (k,v) in &self.pieces {
                if (k.0-f.0).abs()<half && (k.1-f.1).abs()<half {all[state_slot(*k)]=v.word();}
            }
            g.queue.write_buffer(&self.state,0,bytemuck::cast_slice(&all));
        }
        for k in self.changed.drain(..) {
            g.queue.write_buffer(&self.state,state_slot(k) as u64*4,bytemuck::bytes_of(&self.pieces[&k].word()));
        }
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
        let (strength,dir)=wind;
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
        // the soles near enough to be seen, the later over the earlier
        let mut near:Vec<&Sole>=self.soles.iter().rev().filter(|s|s.at.distance_squared(p)<(RADIUS*RADIUS) as f64).take(SOLES).collect();
        near.reverse();
        let mut list=vec![Vec4::new(near.len() as f32,0.,0.,0.)];
        for s in near {
            list.push(Vec4::new((s.at.x-anchor.x) as f32,(s.at.y-anchor.y) as f32,s.ahead.0,s.ahead.1));
            list.push(Vec4::new(s.depth,s.seed,0.,0.));
        }
        g.queue.write_buffer(&self.sole_buffer,0,bytemuck::cast_slice(&list));
        // what flies
        self.run+=dir*(strength as f64*2.4*dt);
        let turn=|v:f64|v.rem_euclid(1.) as f32;
        let across=dvec2(-dir.y,dir.x);
        let low=1.-((sun.y as f64-0.05)/0.66).clamp(0.,1.) as f32;
        let day=((sun.y+0.15)/0.29).clamp(0.,1.);
        let direct=Vec3::new(4.95,4.55,3.84).lerp(Vec3::new(5.1,2.56,1.19),low)*(sun.y*14.).clamp(0.,1.);
        let ambient=Vec3::new(0.28,0.36,0.49).lerp(Vec3::new(0.129,0.161,0.309),low)*(day*0.995+0.005);
        let air=[Vec4::new(turn(eye.x/14.),turn(eye.z/14.),turn(self.run.x/14.),turn(self.run.y/14.)),
            Vec4::new(((anchor.dot(dir)-clock*2.6)*0.55).rem_euclid(4096.) as f32,(anchor.dot(across)*2.3).rem_euclid(4096.) as f32,(clock%600.) as f32,0.),
            (direct*(0.035+0.22*sun.y.max(0.))).extend(0.),ambient.extend(0.)];
        g.queue.write_buffer(&self.blow,0,bytemuck::cast_slice(&air));
    }

    pub fn simulate(&mut self,e:&mut wgpu::CommandEncoder) {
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
        pass.set_pipeline(&self.ground);
        pass.set_bind_group(0,&self.frame,&[]);
        pass.set_bind_group(1,&self.draw,&[]);
        for (i,(buf,n)) in [&self.near,&self.far].into_iter().enumerate() {
            pass.set_index_buffer(buf.slice(..),wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..*n,0,i as u32..i as u32+1);
        }
    }
    /// into the nearest map of the sun
    pub fn shadow<'a>(&'a self,pass:&mut wgpu::RenderPass<'a>) {
        pass.set_pipeline(&self.cast);
        pass.set_bind_group(0,&self.frame,&[]);
        pass.set_bind_group(1,&self.draw,&[]);
        pass.set_index_buffer(self.shade.0.slice(..),wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.shade.1,0,0..1);
    }
    /// over the lit picture, behind whatever stands in it
    pub fn air(&self,e:&mut wgpu::CommandEncoder,light:&TextureView,depth:&TextureView) {
        let mut p=e.begin_render_pass(&wgpu::RenderPassDescriptor{
            color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:light,depth_slice:None,resolve_target:None,
                ops:wgpu::Operations{load:wgpu::LoadOp::Load,store:wgpu::StoreOp::Store}})],
            depth_stencil_attachment:Some(wgpu::RenderPassDepthStencilAttachment{view:depth,
                depth_ops:Some(wgpu::Operations{load:wgpu::LoadOp::Load,store:wgpu::StoreOp::Store}),stencil_ops:None}),
            ..Default::default()});
        p.set_pipeline(&self.grains);
        p.set_bind_group(0,&self.frame,&[]);
        p.set_bind_group(1,&self.none,&[]);
        p.set_bind_group(2,&self.air,&[]);
        p.draw(0..6,0..GRAINS+PUFFS as u32*PUFF);
    }
}
/// thick ground bears, thin gives; the seams of the polygons are hollow
fn strength(edge:f64,poly:u32)->f64 {
    (0.55+1.15*unit1(poly.wrapping_mul(2654435761)).powi(2))*(1.-0.35*(1.-edge/0.12).clamp(0.,1.))
}
fn state_slot(k:(i32,i32))->usize {
    (k.0.rem_euclid(STATE_N as i32)+k.1.rem_euclid(STATE_N as i32)*STATE_N as i32) as usize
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
