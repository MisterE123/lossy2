//! Water that moves (shaders/flow.wgsl): linked pages of columns, the walker's legs in it, and the light that its waves gather.
#[path = "pages.rs"] mod pages;
use crate::gpu::Gpu;
use glam::*;
use wgpu::BufferUsages as Bu;
/// cells along a side, side of a cell (m), and the same for the net of light. shaders/wave.wgsl says the same
const N: i32 = 256; const D: f32 = 0.08; const CN: u32 = 384; const CL: u32 = 7;
// Four day receivers, one visibility buffer, then the moving sea patch.
const PATCH: u32 = CN * CN * (CL + 5);
/// side of a cell of the net of light (m)
const NET: f32 = 0.026;
#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] struct Wu { org: [i32; 4], at: [f32; 4], body: [f32; 4], bvel: [f32; 4], torch: [f32; 4], net: [f32; 4], splash: [f32; 4], mir: [f32; 16], rain: [f32; 4], drops: [[f32;4]; 16], entry: [f32;16], impacts: [[f32; 4]; 12], eye: [f32; 4], pads: [[f32;4];14] }
/// one step of the water (s), and how many of them the card gets at once: half a second. What a picture lasts longer the water does not do, and goes on from the picture's own time
const STEP: f32 = 1.0 / 120.0; const GO: u32 = 60;
/// the numbers of the picture lie at the beginning of `Flow::ub`, those of each step behind them, so many bytes apart
const SLOT: u64 = 1024;
/// what the card reads for one step: the numbers of the picture `u` (it lasts `dt`), as they were `ago` seconds before its end: the time, the age of the splash, and where the feet were. `n`: the how manieth step it is
fn moment(u: &Wu, ago: f32, dt: f32, n: u32) -> Wu { let mut u = *u; u.at[2] -= ago; for i in 0..3 { u.body[i] -= u.bvel[i] * ago.min(dt); } /* a splash begins within a step: it counts for the part of it that remains, at the middle of that part. Else a hit would be a tenth harder or softer, as it falls */ let age = u.splash[2] - ago; let part = (age / STEP).clamp(0.0, 1.0); u.splash[2] = age - 0.5 * part * STEP; if part <= 0.0 || age > 2.0 { u.splash[3] = 0.0; } u.rain[2] = part; u.rain[1] = (n % 65536) as f32; u }
/// how many steps are due when `rest` seconds have not been done yet, and what remains
fn due(rest: f32) -> (u32, f32) { let n = (rest / STEP).max(0.0) as u32; if n > GO { (GO, 0.0) } else { (n, (rest - n as f32 * STEP).clamp(0.0, STEP)) } }
/// a development tool: something is to be `age` old in the last of some pictures that lie `tick` seconds apart. So many pictures before the last it happens, in that one only
pub fn before(age: f32, tick: f32) -> usize { (age / tick).max(0.0) as usize }
/// who stands in it: feet, how they move
#[derive(Clone, Copy, Default)] pub struct Legs { pub feet: Vec3, pub vel: Vec3, pub wet: bool }
/// someone has jumped in: where on the surface, when, how hard (0.25 a hop, 1 from 1.3 m, at most 1.6)
#[derive(Clone, Copy, Default, Debug)] pub struct Splash { pub at: Vec3, pub when: f32, pub force: f32 }
/// what they feel: height of the surface, speed of the water, depth, and how much higher than at rest it stands
#[derive(Clone, Copy, Debug)] pub struct Feel { pub level: f32, pub vel: Vec2, pub deep: f32, pub at: Vec3, pub over: f32 }
/// How high the water stands where at rest it stands at `rest` (`over` in plan.rs). `wave`: what the card found there some pictures ago, how high the water it looked at stands at rest and how much higher it was then. It counts if that is this water and not another one over or under it, as `sunkAt` in shade.wgsl has it
pub fn stands(rest: f32, wave: Option<(f32, f32)>) -> f32 { rest + wave.filter(|w| (w.0 - rest).abs() < 0.4).map_or(0.0, |w| w.1) }
/// is the eye under a surface that stands at `top`? What the card says comes two or three pictures late, and a ripple runs a centimetre up or down in that time: so far the eye has to come through before it counts, either way. `was`: was it under water until now
pub const LATE: f32 = 0.01;
pub fn under(eye: f32, top: f32, was: bool) -> bool { eye < top + if was { LATE } else { -LATE } }
/// What the card says it says of one place, some pictures late. So far (m) from there it still counts, and a longer step than this from one picture to the next is no step: whoever is put somewhere else takes nothing along of the water they come from
pub const NEAR: f32 = 1.0; const JUMP: f32 = 2.0;
/// Is the eye under water? It remembers what it said last and where the eye was then
#[derive(Clone, Copy, Default, Debug)] pub struct Line { last: Option<(Vec3, bool)> }
impl Line {
    /// `rest`: how high the water at the eye stands at rest, if there is any; `wave`: what the card told of the water at an eye (where that was, and the two numbers of `stands`)
    pub fn ask(&mut self, eye: Vec3, rest: Option<f32>, wave: Option<(Vec3, f32, f32)>) -> bool {
        let wave = wave.filter(|w| w.0.distance(eye) < NEAR).map(|w| (w.1, w.2)); let now = rest.is_some_and(|r| { let top = stands(r, wave); match self.last.filter(|l| l.0.distance(eye) < JUMP) { Some(l) => under(eye.y, top, l.1), None => eye.y < top } }); self.last = Some((eye, now)); now
    }
}
const STEPS: [&str; 7] = ["ground", "shove", "heave", "report", "netwipe", "netcast", "pageActivity"];
/// a limb in the water: where it is (y: as high as it reaches), how low it reaches, how it moves, how wide it is
#[derive(Clone, Copy, Debug, Default)] pub struct Limb { pub at: Vec3, pub low: f32, pub vel: Vec3, pub r: f32 }
/// so many of them the water knows (limbs.wgsl)
pub const LIMBS: usize = 7;
pub struct Flow { pub limbs: Option<Vec<Limb>>, pub strands: Option<crate::strands::Strands>, pub flights:u32, pub l: wgpu::BindGroupLayout, p: Vec<wgpu::ComputePipeline>, pub ub: wgpu::Buffer, pub a: wgpu::Buffer, b: wgpu::Buffer, pub bed: wgpu::Buffer, pub net: wgpu::Buffer, told: wgpu::Buffer, /// what the card has been asked for, for which eye, and at which count of `jumps`
    back: Option<(crate::gpu::Back, Vec3, u32)>, /// how often the walker was put somewhere else, and where the feet were in the last picture
    jumps: u32, stood: Option<Vec3>, turn: i32, rest: f32, pages: pages::Pages, pub legs: Legs, pub felt: Option<Feel>, /// the water at an eye: where that was, how high the water there stands at rest, and how much higher it stood when the card looked (for `stands`)
    pub lens: Option<(Vec3, f32, f32)>, pub line: Line, on: bool, pub splash: Splash, /// Position, volume (m³), vertical speed and time of arrivals still due.
    pub drops: Vec<(Vec3,f32,f32,f32)>, pub mixing: Vec<(Vec3,f32,f32)>,
    /// a development tool: the next `go` also looks at the water for ten seconds (`watch`)
    pub telling: bool, /// up to when the drops of the plan have been let fall (s)
    heard: f32, /// where the square lay, and how many steps the water has done
    lay: Option<IVec2>, done: u32, active_until: f32, /// for `tale`: what the water did over the last ten seconds, on the average, and how much it moved about that
    mean: Vec<[f32; 5]> }
/// Read the two nonnegative, finite half floats written by airWord for
/// diagnostics. The surface amount has a bias of one, except in a dry word.
fn air_depth(word: f32) -> f32 {
    if word == 0.0 { return 0.0; }
    let half = |v: u32| {
        let e = v >> 10;
        if e == 0 { return v as f32 / 16777216.0; }
        f32::from_bits(((e + 112) << 23) | ((v & 1023) << 13))
    };
    let v = word.to_bits();
    (half(v & 65535) + (half(v >> 16) - 1.0).max(0.0)) / 16.0
}

impl Flow {
    pub fn layout(g: &Gpu) -> wgpu::BindGroupLayout { let v: Vec<_> = (0..6).map(|i| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: if i == 0 { wgpu::BufferBindingType::Uniform } else { wgpu::BufferBindingType::Storage { read_only: false } }, has_dynamic_offset: i == 0, min_binding_size: None }, count: None }).collect(); g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("flow"), entries: &v }) }
    /// `live`: this place has water that moves; otherwise only what the light pass wants to see is there, and it stays empty
    pub fn new(g: &Gpu, m: &wgpu::ShaderModule, fields: &wgpu::BindGroupLayout, live: bool) -> Flow {
        let l = Self::layout(g); let st = Bu::STORAGE; let p = if live { let pl = g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(fields), Some(&l)], immediate_size: 0 }); std::thread::scope(|s| { let h: Vec<_> = STEPS.iter().map(|e| { let pl = &pl; s.spawn(move || g.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(e), layout: Some(pl), module: m, entry_point: Some(e), compilation_options: Default::default(), cache: g.cache() })) }).collect(); h.into_iter().map(|h| h.join().unwrap()).collect() }) } else { vec![] };
        let (n, c) = if live { ((N * N) as u64 * 16, (PATCH as u64 + crate::waves::WORDS as u64) * 4) } else { (256, 256) }; Flow { strands:None, limbs: None, flights:0, l, p, ub: g.zeros(SLOT * (GO as u64 + 1), Bu::UNIFORM), /* behind the water of each cell what is stirred up in it and how deep it is (wave.wgsl, SILT), behind that its current (DRIFT), and last what went on from it in the last step (PASSED) */ /* the two pressure fields at whole and half steps finish a and b */ a: g.zeros(n * 7, st), b: g.zeros(n * 4 + pages::CAP as u64 * 16, st), bed: g.zeros(if live { n + pages::CAP as u64 * 64 } else { n }, st), net: g.zeros(c, st), told: g.zeros(240, st), back: None, jumps: 0, stood: None, turn: 0, rest: 0.0, pages: Default::default(), legs: Default::default(), felt: None, lens: None, line: Default::default(), on: false, splash: Default::default(), drops: vec![], telling: false, heard: 0.0, lay: None, done: 0, active_until: -1.0, mixing: vec![], mean: vec![] }
    }
    /// is there anything to do here? `near`: some water of the plan reaches into the square
    pub fn falling(&self)->bool {self.strands.as_ref().is_some_and(|s|s.running())}
    pub fn runs(&self) -> bool { self.on }
    /// the drops of this place in the roof that landed in water after the moment `was` and up to `now` (the engine's seconds, the clock that sound.rs plays them by)
    pub fn drips(&mut self, all: &[crate::plan::Drip], dt: f32, now: f32) { use crate::plan::Lands; /* from where the last picture ended, so that no drop falls between two pictures or is counted in both */ let was = if (0.0..=dt * 1.5).contains(&(now - self.heard)) { self.heard } else { now - dt }; self.heard = now; for d in all { if d.period < 0.5 || !matches!(d.on, Lands::Shallow | Lands::Deep) { continue; } let t = d.next_landing(was); if t <= now { let v = 9.1*(1.0-(-19.62*(d.tip.y-d.land.y).max(0.0)/9.1f32.powi(2)).exp()).sqrt();
            self.drops.push((d.land, std::f32::consts::PI/6.0*(0.005*d.size).powi(3), v, t)); } } }
    /// What the card has told of the water round the legs, if it has come. Once a picture, before anybody asks how high the water stands: within a picture it stands still
    pub fn hear(&mut self) { let Some((got, eye, jumps)) = self.back.as_ref().and_then(|b| b.0.come::<f32>().map(|g| (g, b.1, b.2))) else { return }; self.back = None; /* it is of a place that was left by a jump */ if jumps != self.jumps { return; } /* the card gave nothing back: what was felt last stays */ let Some(v) = got else { return }; /* gusts and ripples pass, the stream stays; but not the one of the place one has left */ let was = self.felt.filter(|f| f.at.distance(vec3(v[5], v[6], v[7])) < 2.0).map_or(vec2(v[1], v[2]), |f| f.vel); self.felt = (v[4] >= 3.0).then(|| Feel { level: v[0], vel: was.lerp(vec2(v[1], v[2]), 0.12), deep: v[3], at: vec3(v[5], v[6], v[7]), over: v[11] }); self.lens = (v[8] > 0.5).then_some((eye, v[9], v[10]));
        self.mixing.clear();
        for a in v[12..].chunks_exact(4) {
            if a[3]>=0.0 { self.mixing.push((vec3(a[0],a[1],a[2]),a[3].floor(),a[3].fract())); }
        } }
    /// lets the water go on by `dt`. `lamp`: where it is, whether it burns, where it looks; `more`: so many steps besides (for pictures: until it runs as it always does)
    pub fn go(&mut self, g: &Gpu, clock: Option<&wgpu::QuerySet>, field: &wgpu::BindGroup, plan: &crate::plan::Plan, near: bool, eye: Vec3, lamp: (Vec3, f32, Vec3), mirror: Option<Mat4>, dt: f32, time: f32, more: u32) {
        if self.p.is_empty() { return; }
        let sea = plan.waves.as_ref();
        if let Some(chart) = sea {
            let heights = chart.patch(vec2(eye.x,eye.z),time);
            g.queue.write_buffer(&self.net,PATCH as u64*4,bytemuck::cast_slice(&heights));
        }
        let feet = self.legs.feet; /* put somewhere else: what was felt there is no news of here, nor is what the card still has to say about it */ if self.stood.replace(feet).is_some_and(|s| s.distance(feet) > JUMP) { self.jumps += 1; self.felt = None; self.lens = None; } if !near { if self.on { self.on = false; self.felt = None; self.lens = None; g.queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&<Wu as bytemuck::Zeroable>::zeroed())); } self.drops.clear(); return; } self.on = true; self.turn += 1;
        let (steps, rest) = due(self.rest + dt);
        self.rest = rest;
        let org = ((eye.xz() / (16.0*D)).round().as_ivec2() * 16) - N/2;
        self.lay = Some(org);
        let directory = self.pages.update(plan,org,eye,lamp.2);
        if let Some(ref pages) = directory {
            g.queue.write_buffer(&self.bed,(N*N*16) as u64, bytemuck::cast_slice(pages));
        }
        let n = self.pages.count;
        if n == 0 && !self.falling() && sea.is_none() {
            self.on = false;
            self.felt = None;
            self.lens = None;
            if directory.is_some() { g.queue.write_buffer(&self.ub,0,bytemuck::bytes_of(&<Wu as bytemuck::Zeroable>::zeroed())); }
            self.drops.clear();
            return;
        }
        let half = N as f32 * D * 0.5;
        self.drops.retain(|d| (d.0.x-eye.x).abs()<half && (d.0.z-eye.z).abs()<half && (d.0.y-eye.y).abs()<14.0);
        if self.pages.running || sea.is_some() || self.falling() || !self.drops.is_empty() || (self.splash.force>0.0 && time-self.splash.when<0.2) {
            self.active_until=time+12.0;
        }
         let far = vec2(lamp.2.x, lamp.2.z).normalize_or(Vec2::ZERO) * (1.2 + 3.0 * (1.0 + lamp.2.y).clamp(0.0, 1.0)); let step = if sea.is_some() { 0.042 } else { NET }; let corner = ((vec2(eye.x, eye.z) + far) / step).floor() * step - CN as f32 * step * 0.5;
        // Keep the strongest nearby strikes in the unused part of each
        // uniform slot. Their positions follow the current flood via Plan::meet.
        let mut impacts = [[0.0; 4]; 12];
        let mut rank = [0.0; 12];
        let mut count = 0;
        for (p, gas) in plan.impacts() {
            let d = eye.distance_squared(p);
            let weight = gas.abs() / (1.0 + d) * (1.0 - d / 900.0).clamp(0.0, 1.0);
            if weight <= rank[11] { continue; }
            let i = rank.partition_point(|r| *r >= weight);
            rank[i..].rotate_right(1);
            impacts[i..].rotate_right(1);
            rank[i] = weight;
            impacts[i] = p.extend(gas * (1.0 - d / 900.0).clamp(0.0, 1.0)).to_array();
            count = (count + 1).min(12);
        }
        // Use the same light net for the exhibit downlight. The chosen
        // lamp must actually stand above a wet column. No ghost net when
        // leaving its pool or moving out of reach.
        let overhead = plan.lights.iter()
            .filter(|l| l.seed == crate::plan::Light::CANOPY && l.pos.distance_squared(eye) < 196.0)
            .filter(|l| plan.waters.iter().any(|w| !w.gone() && w.level < l.pos.y &&
                w.over(&plan.marks, l.pos.x, l.pos.z).is_some_and(|(_, _, open)| open)))
            .min_by(|a,b| a.pos.distance_squared(eye).total_cmp(&b.pos.distance_squared(eye)));
        let corner = overhead.map_or(corner, |l|
            (vec2(l.pos.x, l.pos.z) / step).floor() * step - CN as f32 * step * 0.5);
        let source = overhead.map_or([lamp.0.x,lamp.0.y,lamp.0.z,lamp.1],
            |l| [l.pos.x,l.pos.y,l.pos.z,-1.0]);
        let u = Wu { pads: [[0.;4];14], impacts, org: [org.x, org.y, self.turn / 4, 2], at: [eye.y, STEP, time, (more > 0) as u32 as f32], body: [feet.x, feet.y, feet.z, 0.24], bvel: [self.legs.vel.x, self.legs.vel.y, self.legs.vel.z, self.legs.wet as u32 as f32], torch: source, net: [corner.x, corner.y, step, (overhead.is_none() && lamp.1 > 0.0 && mirror.is_some()) as u32 as f32], splash: { let s = self.splash; let old = time - s.when; [s.at.x, s.at.z, old, if s.force > 0.0 && (0.0..2.0).contains(&old) { s.force } else { 0.0 }] }, mir: mirror.unwrap_or_default().to_cols_array(), rain: [(time<self.active_until) as u32 as f32, (self.done.wrapping_add(2)%65536) as f32, 0.0, count as f32], drops: [[0.0;4];16], entry: [0.0;16], eye: [eye.x, eye.y, eye.z, self.falling() as u32 as f32] }; g.queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&u));
        let e: Vec<_> = [&self.ub, &self.a, &self.b, &self.bed, &self.net, &self.told].iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: if i == 0 { wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: b, offset: 0, size: std::num::NonZeroU64::new(std::mem::size_of::<Wu>() as u64) }) } else { b.as_entire_binding() } }).collect(); let bg = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.l, entries: &e });
        self.flights=0; let mut left = steps + more; let mut first = true; while left > 0 || first { let now = left.min(GO); let start=self.done; let fresh=self.strands.as_ref().is_some_and(|s| s.fresh()); self.slots(g, &u, now, rest + (left - now) as f32 * STEP, dt); let mut e = g.dev.create_command_encoder(&Default::default());  { let mut c = e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes: clock.map(|q| wgpu::ComputePassTimestampWrites { query_set: q, beginning_of_pass_write_index: Some(12), end_of_pass_write_index: (!self.falling()).then_some(13) }) }); c.set_bind_group(0, field, &[]); c.set_bind_group(1, &bg, &[0]); if first {
                if directory.is_some() || more>0 || fresh || self.turn%4==0 {
                    c.set_pipeline(&self.p[0]);
                    c.dispatch_workgroups(2,2,n);
                }
                first=false;
            }
            if fresh && now<2 && (now==0 || (start&1)==0) {
                self.strands.as_mut().unwrap().step(&mut c,false);
            }
            // Refresh before a front can cross the one-page awake halo.
            for k in 0..now {
                let landed = self.falling() && (start.wrapping_add(k+1)&1)==0;
                if landed {
                    drop(c);
                    let at=20+2*self.flights;
                    let stamp=clock.filter(|_|at<80).map(|q|wgpu::ComputePassTimestampWrites{query_set:q,beginning_of_pass_write_index:Some(at),end_of_pass_write_index:Some(at+1)});
                    let mut pass=e.begin_compute_pass(&wgpu::ComputePassDescriptor{label:Some("flight"),timestamp_writes:stamp});
                    pass.set_bind_group(0,field,&[]);
                    pass.set_bind_group(1,&bg,&[(k+1)*SLOT as u32]);
                    self.strands.as_mut().unwrap().step(&mut pass,true);
                    drop(pass);
                    self.flights=(self.flights+1).min(30);
                    c=e.begin_compute_pass(&Default::default());
                    c.set_bind_group(0,field,&[]);
                }
                c.set_bind_group(1, &bg, &[(k + 1) * SLOT as u32]);
                // A receipt changes local columns before the pressure step.
                if n > 0 && (landed || k == 0 || (!self.falling() && k % 4 == 0)) {
                    c.set_pipeline(&self.p[6]);
                    c.dispatch_workgroups(n,1,1);
                }
                for i in [1, 2] { c.set_pipeline(&self.p[i]); c.dispatch_workgroups(2, 2, n); } } left -= now; if left == 0 { c.set_bind_group(1, &bg, &[0]); c.set_pipeline(&self.p[3]); c.dispatch_workgroups(1, 1, 1); if lamp.1 > 0.0 || sea.is_some() || overhead.is_some() { for i in [4, 5] { c.set_pipeline(&self.p[i]); c.dispatch_workgroups(CN / 8, CN / 8, 1); } } } }
            if let Some(q)=clock.filter(|_|self.falling()) {
                drop(e.begin_compute_pass(&wgpu::ComputePassDescriptor{label:None,timestamp_writes:Some(wgpu::ComputePassTimestampWrites{query_set:q,beginning_of_pass_write_index:None,end_of_pass_write_index:Some(13)})}));
            }
            let ask = left == 0 && self.back.is_none(); if ask { let b = g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 240, usage: Bu::MAP_READ | Bu::COPY_DST, mapped_at_creation: false }); e.copy_buffer_to_buffer(&self.told, 0, &b, 0, 240); g.queue.submit([e.finish()]); self.back = Some((crate::gpu::Back::of(&b), eye, self.jumps)); } else { g.queue.submit([e.finish()]); } }
        if std::mem::take(&mut self.telling) { self.watch(g, field, &bg, u); }
    }
    /// writes the numbers of the next `n` steps, the last of which ends `ago` seconds before the picture does
    fn slots(&mut self, g: &Gpu, u: &Wu, n: u32, ago: f32, dt: f32) { if n == 0 { return; } let mut v = vec![0u8; SLOT as usize * n as usize]; for k in 0..n { self.done = self.done.wrapping_add(1); let mut w = moment(u, ago + (n - 1 - k) as f32 * STEP, dt, self.done);
            // Queue until the first completed step, even at frame rates above 120 Hz.
            self.drops.retain(|&(p,volume,speed,t)| {
                if t>w.at[2] || w.rain[0]>=17.0 {return true;}
                let i=(w.rain[0] as usize).saturating_sub(1);
                w.drops[i]=p.extend(volume).to_array();
                w.entry[i]=speed;
                w.rain[0]+=1.0;
                false
            }); if let Some(limbs) = &self.limbs {
                let late = (ago + (n - 1 - k) as f32 * STEP).min(dt);
                for (pair, l) in w.pads.chunks_exact_mut(2).zip(limbs) {
                    let p = l.at - l.vel * late;
                    pair[0] = [p.x,p.y,p.z,l.r];
                    pair[1] = [l.vel.x,l.vel.y,l.vel.z,l.low-l.vel.y*late];
                }
            }
            let at = SLOT as usize * k as usize; v[at..at + std::mem::size_of::<Wu>()].copy_from_slice(bytemuck::bytes_of(&w)); } g.queue.write_buffer(&self.ub, SLOT, &v); }
    /// a development tool: lets the water go on for ten seconds and keeps the average of a hundred looks at it, for waves and boils hide how it stands. Says too what a step costs
    fn watch(&mut self, g: &Gpu, field: &wgpu::BindGroup, bg: &wgpu::BindGroup, was: Wu) {
        let n = self.pages.count; let looks = 100; let mut m = vec![[0.0f32; 5]; (N * N) as usize]; let mut sq = vec![0.0f32; m.len()]; /* whoever wades would tread on one spot all the while: without them */ let mut u = was; u.bvel = [0.0; 4]; u.at[3] = 0.0; let run = |s: &Flow, steps: u32| { let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); c.set_bind_group(0, field, &[]); for k in 0..steps { c.set_bind_group(1, bg, &[(k + 1) * SLOT as u32]); for i in [1, 2] { c.set_pipeline(&s.p[i]); c.dispatch_workgroups(2, 2, n); } } } g.queue.submit([e.finish()]); };
        for _ in 0..looks { u.at[2] += 0.1; u.splash[2] += 0.1; self.slots(g, &u, 12, 0.0, 0.1); run(self, 12); let a = g.read(&self.a); let a: &[[f32; 4]] = bytemuck::cast_slice(&a); for (k, a) in a.iter().take(m.len()).enumerate() { for i in 0..3 { m[k][i] += a[i] / looks as f32; } m[k][3] += air_depth(a[3]) / looks as f32; sq[k] += a[0] * a[0] / looks as f32; } }
        for (m, s) in m.iter_mut().zip(sq) { m[4] = (s - m[0] * m[0]).max(0.0).sqrt(); } self.mean = m; let wait = || { let _ = g.dev.poll(wgpu::PollType::wait_indefinitely()); }; let best = (0..5).map(|_| { wait(); let t = std::time::Instant::now(); run(self, GO); wait(); t.elapsed().as_secs_f32() * 1000.0 / 60.0 }).fold(f32::MAX, f32::min); println!("  water: a step takes {best:.4} ms"); /* and each part by itself, as in a picture of the game */ g.queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&u)); for (i, e) in STEPS.iter().enumerate() { let one = |k: u32| { let mut e = g.dev.create_command_encoder(&Default::default()); { let mut c = e.begin_compute_pass(&Default::default()); c.set_bind_group(0, field, &[]); c.set_bind_group(1, bg, &[0]); c.set_pipeline(&self.p[i]); let m = if i == 3 { 1 } else if i > 3 { CN / 8 } else { n }; for _ in 0..k { if i==6 { c.dispatch_workgroups(n,1,1); } else if i<3 { c.dispatch_workgroups(2,2,n); } else { c.dispatch_workgroups(m,m,1); } } } g.queue.submit([e.finish()]); }; let t = (0..5).map(|_| { wait(); let t = std::time::Instant::now(); one(20); wait(); t.elapsed().as_secs_f32() * 50.0 }).fold(f32::MAX, f32::min); println!("  water: {e} {t:.3} ms"); } g.queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&was));
    }
    /// a development tool: what the water does now, in numbers and as a map (red: speed to 1 m/s, green: height over its rest, 128 = 0, 1 mm a step, blue: depth to 1 m)
    pub fn tale(&self, g: &Gpu, file: &str) { let (a, b) = (g.read(&self.a), g.read(&self.bed)); let (a, b): (&[[f32; 4]], &[[f32; 4]]) = (bytemuck::cast_slice(&a), bytemuck::cast_slice(&b)); let (mut n, mut v, mut e, mut d, mut f) = (0, vec![], vec![], vec![], vec![]); let mut px = vec![0u8; (N * N * 3) as usize]; for k in 0..(N * N) as usize { if b[k][3] < 0.5 { continue; } let deep = b[k][1] + a[k][0] - b[k][0]; if deep < 0.005 { px[k * 3 + 2] = 40; continue; } n += 1; let s = a[k][1].hypot(a[k][2]); v.push(s); e.push(a[k][0]); d.push(deep); f.push(air_depth(a[k][3])); px[k * 3] = (s * 255.0).min(255.0) as u8; px[k * 3 + 1] = (128.0 + a[k][0] * 1000.0).clamp(0.0, 255.0) as u8; px[k * 3 + 2] = (60.0 + deep * 195.0).min(255.0) as u8; }
        let q = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); let p = |x: f32| v.get(((v.len().max(1) - 1) as f32 * x) as usize).copied().unwrap_or(0.0); format!("{:.3} {:.3} {:.3} {:.3} {:.3}", p(0.0), p(0.1), p(0.5), p(0.9), p(1.0)) }; println!("  water: {n} cells, speed {}, height {}, depth {}, air depth {}, felt {:?}", q(&mut v), q(&mut e), q(&mut d), q(&mut f), self.felt); { /* the short waves, what feeds them (stored impulse, turbulence) and the cells where they are strongest */ let n = (N * N) as usize; let half = |x: f32, k: u32| { let h = (x.to_bits() >> (16 * k)) & 0xffff; let (e, m) = ((h >> 10) & 31, (h & 1023) as f32 / 1024.0); if e == 0 { m * 2f32.powi(-14) } else { (1.0 + m) * 2f32.powi(e as i32 - 15) } }; let (mix, press) = (6 * n, 4 * n); let mut w: Vec<(f32, usize)> = (0..n).filter(|k| b[*k][3] > 0.5).filter(|k| b[*k][1] + a[*k][0] - b[*k][0] > 0.2).map(|k| { let z = a[mix + k]; ((half(z[2], 0) + half(z[2], 1) + half(z[3], 0) + half(z[3], 1)) / 65536.0, k) }).collect(); w.sort_by(|p, q| p.0.total_cmp(&q.0)); let at = |x: f32| w.get(((w.len().max(1) - 1) as f32 * x) as usize).map_or(0.0, |p| (370.0 * p.0).sqrt()); println!("  water: slope of the short waves (0, .1, .5, .9, 1) {:.4} {:.4} {:.4} {:.4} {:.4}", at(0.0), at(0.1), at(0.5), at(0.9), at(1.0)); for p in w.iter().rev().take(6) { let k = p.1; println!("  water: strongest: cell {},{} slope {:.3} speed {:.2} height {:.3} depth {:.2} impulse {:.5} turbulence {:.6} air {:.4}", k as i32 % N, k as i32 / N, (370.0 * p.0).sqrt(), a[k][1].hypot(a[k][2]), a[k][0], b[k][1] + a[k][0] - b[k][0], a[press + k][2], a[press + k][3], air_depth(a[k][3])); } } { /* what is stirred up, and what it lies on */ let n = (N * N) as usize; let s = &a[n..2 * n]; let go = &a[2 * n..3 * n]; let wet = |k: &usize| b[*k][3] > 0.5 && s[*k][2] > 0.005; let mut m: Vec<f32> = (0..s.len()).filter(wet).map(|k| (s[k][0] + s[k][1]) / s[k][2]).collect(); let kinds: [usize; 5] = std::array::from_fn(|i| (0..s.len()).filter(wet).filter(|k| s[*k][3] as usize == i).count()); let sum = |i: usize| (0..s.len()).map(|k| s[k][i]).sum::<f32>() * D * D; println!("  water: murk per m {}, over 0.5 on {:.2} m2, mud {:.3} m2, sand {:.3} m2; ground of rock, mud, silt, gravel, clay and blocks {kinds:?}; {:.3} m3", q(&mut m), m.iter().filter(|v| **v > 0.5).count() as f32 * D * D, sum(0), sum(1), sum(2)); /* does it go the way the map says? over the ten seconds of `watch` */ if !self.mean.is_empty() { let v: Vec<(f32, f32)> = (0..n).filter(wet).filter(|k| b[*k][3] > 0.9 && go[*k][0].hypot(go[*k][1]) > 0.05).map(|k| { let w = go[k][0].hypot(go[k][1]); (w, (self.mean[k][1] * go[k][0] + self.mean[k][2] * go[k][1]) / w) }).collect(); let mut p: Vec<f32> = v.iter().map(|v| v.0).collect(); let mut r: Vec<f32> = v.iter().map(|v| v.1).collect(); println!("  water: a current of the map over 5 cm/s in {} cells, {}; the water goes along it at {}, against it in {:.1} %; under rock {}", v.len(), q(&mut p), q(&mut r), v.iter().filter(|v| v.1 < -0.02).count() as f32 * 100.0 / v.len().max(1) as f32, (0..n).filter(wet).filter(|k| go[*k][2] > 0.5).count()); } } /* the cells themselves beside it (.silt), eight numbers each, as f32: height over rest, speed along x and z, froth, mud, sand, depth, kind of ground and skin */ let _ = std::fs::write(format!("{file}.silt"), (0..(N * N) as usize).flat_map(|k| a[k].iter().chain(a[k + (N * N) as usize].iter()).flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()).collect::<Vec<u8>>()); let mut o = format!("P6 {N} {N} 255\n").into_bytes(); o.extend(px); let _ = std::fs::write(file, o);
        /* the averages of `watch` beside it (.mean), nine numbers a cell, as f32: height of the ground, at rest, x and z of the cell (as i16 in one number), 1 if water can be, then height over rest, speed along x and z, air depth, how much the height moves */ if !self.mean.is_empty() { let o: Vec<u8> = b.iter().zip(&self.mean).flat_map(|(b, m)| b.iter().chain(m.iter()).flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()).collect(); let _ = std::fs::write(format!("{file}.mean"), o); }
    }
}
/// a flood of the streams at one moment: how far they have risen (m), how cloudy they are before they rise (per m), how loud it is from afar (0..1)
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Flood { pub rise: f32, pub cloud: f32, pub roar: f32 }
/// Rain that fell on the hills comes through the cave as a wave: first the water turns cloudy and it begins to rumble far off, then it rises faster than it will fall again. When: by the seed and the seconds that have gone by, once in some forty minutes. FLOOD=metres holds it at one height, FLOODT=seconds lets the first one begin then
pub fn flood(seed: u32, t: f32) -> Flood {
    static F: std::sync::OnceLock<(Option<f32>, f32)> = std::sync::OnceLock::new(); let e = |n: &str| std::env::var(n).ok().and_then(|v| v.parse::<f32>().ok()); let (hold, first) = *F.get_or_init(|| (e("FLOOD"), e("FLOODT").unwrap_or(1100.0))); if let Some(h) = hold { return Flood { rise: h, cloud: 0.3, roar: 0.0 }; }
    const EVERY: f32 = 2500.0; let n = ((t - first) / EVERY).floor(); if n < 0.0 { return Flood::default(); } let r = |k: u32| (crate::plan::hash(&[seed, n as u32, k]) % 4096) as f32 / 4095.0; let t = t - first - n * EVERY - if n > 0.0 { r(1) * 500.0 } else { 0.0 }; if t < 0.0 { return Flood::default(); }
    let s = |a: f32, b: f32| { let x = ((t - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; let top = (0.55 + 0.95 * r(2)).min(1.45); let fall = (-((t - 420.0).max(0.0)) / 240.0).exp(); let up = s(75.0, 250.0) * (0.85 + 0.15 * s(260.0, 400.0));
    let rise = (top * up * fall - 0.012).max(0.0) * (1.0 - s(1500.0, 1600.0)); let cloud = 0.5 * s(5.0, 75.0) * (1.0 - s(1200.0, 1700.0)); Flood { rise, cloud, roar: s(0.0, 100.0) * (0.15 + 0.85 * fall) * (1.0 - s(1200.0, 1500.0)) }
}
#[cfg(test)] #[path = "flow_test.rs"] mod flow_test;
#[cfg(test)] pub(crate) use flow_test::check_rapid_volume;

// The circulation bench uses the ordinary solver and parcel dispatches.
// Only this offline picture reads back the inventory and two gauges.
impl Flow {
    pub fn measure_circuit(&mut self,g:&Gpu,field:&wgpu::BindGroup,plan:&crate::plan::Plan,eye:Vec3,size:(u32,u32)) -> String {
        let Some(run)=plan.circuits.first() else {return String::new()};
        self.strands.as_mut().unwrap().prepare(g,plan,eye,size);
        let advance=|f:&mut Self,n:u32,time:f32| {
            f.go(g,None,field,plan,true,eye,(eye,0.,Vec3::NEG_Z),None,0.,time,n);
        };
        advance(self,0,0.);
        let bed=g.read(&self.bed);
        let n=(N*N) as usize;
        let directory:&[pages::Page]=bytemuck::cast_slice(&bed[n*16..]);
        let mut cells=Vec::new();
        let mut gauges=[0;2];
        for (slot,page) in directory.iter().enumerate().filter(|(_,p)|p.water>=0) {
            for j in 0..256 {
                let c=IVec2::from_array(page.origin)+ivec2(j%16,j/16);
                let k=256*slot+j as usize;
                cells.push(k);
                for (i,d) in [1.,6.].into_iter().enumerate() {
                    if c==((run.end.xz()+Vec2::Y*d)/D).floor().as_ivec2() {gauges[i]=k;}
                }
            }
        }
        let litres=|raw:&[u8]| {
            let a:&[[f32;4]]=bytemuck::cast_slice(raw);
            cells.iter().map(|&k|a[k+n][2] as f64).sum::<f64>()*f64::from(D).powi(2)*1000.
        };
        let initial=litres(&g.read(&self.a));
        let mut low=[f32::MAX;2];
        let mut high=[f32::MIN;2];
        let mut speed=[0.;2];
        advance(self,54*120,54.);
        let mut water=0.;
        for tick in 1..=240 {
            advance(self,3,54.+tick as f32/40.);
            let raw=g.read(&self.a);
            let a:&[[f32;4]]=bytemuck::cast_slice(&raw);
            for (i,&k) in gauges.iter().enumerate() {
                low[i]=low[i].min(a[k][0]);
                high[i]=high[i].max(a[k][0]);
                speed[i]+=a[k][1].hypot(a[k][2])/240.;
            }
            if tick==240 {water=litres(&raw);}
        }
        let (flight,out,back)=self.strands.as_ref().unwrap().inventory(g);
        format!("pump 60s L {initial:.4} -> {water:.4} flight {flight:.5} drawn {out:.5} returned {back:.5} at 1/6m mm/s {:.3} {:.3} pp mm {:.4} {:.4} delta L {:.5}, ",
            1000.*speed[0],1000.*speed[1],1000.*(high[0]-low[0]),1000.*(high[1]-low[1]),water+flight-initial)
    }
}
