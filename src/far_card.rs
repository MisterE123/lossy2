//! Far charts use the engine's packed splat pass and film. The opaque bed
//! and its optional shells share one material buffer with the near splats.
use super::{at,ds,tex,comp,tx,dl,sb,un,rend,bt,bb};
use crate::{far::*,far_stream::Stream,gpu::{Gpu,shader}};
use glam::{Vec3,Mat4,Vec4};
use std::{sync::Arc,time::Instant};
use crate::scenes::desert::Desert;

/// Owned by the same Engine that owns the player field, clocks and game saves.
pub struct Outside {
    pub anchor:Option<glam::DVec2>,
    pub land:Desert, pub plan:Plan, pub card:Option<Card<Desert>>,
    format:T, last:Option<(Vec3,f64)>,
    /// joined with another picture (meet.rs): no film of its own
    pub compose:bool,
    loading:Option<std::sync::mpsc::Receiver<Card<Desert>>>,
}
impl Outside {
    pub fn new(land:Desert,format:T)->Self {
        Self{land,anchor:None,plan:Plan::default(),format,compose:false,card:None,last:None,loading:None}
    }
    pub fn support(&self,ground:&mut crate::ground::Ground,need:&crate::ground::Need) {
        self.plan.support(&self.land,ground,need);
    }
    pub fn draw(&mut self,g:Arc<Gpu>,cam:&super::Cam,size:(u32,u32),out:&TextureView,clock:f64,brightness:f32)->bool {
        if self.compose {if let Some(c)=&mut self.card {if (c.w,c.h)!=size {c.resize(size.0,size.1);}}}
        if self.card.as_ref().is_none_or(|c|(c.w,c.h)!=size) {
            // Never compile outdoor pipelines on a playing frame. Leave the
            // menu veil up until both the pipeline and the first chart arrive.
            if self.loading.is_none() {
                let (send,recv)=std::sync::mpsc::sync_channel(1);
                let (land,format,device)=(self.land,self.format,g.clone());
                std::thread::spawn(move||{let _=send.send(Card::for_format(device,land,size.0,size.1,format));});
                self.loading=Some(recv);
            }
            match self.loading.as_ref().unwrap().try_recv() {
                Ok(mut card)=>{
                    card.plan=self.plan.clone();
                    self.loading=None;
                    if (card.w,card.h)!=size {if self.compose {card.resize(size.0,size.1);} else {return false;}}
                    self.card=Some(card);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected)=>panic!("outdoor pipeline creation failed"),
                Err(std::sync::mpsc::TryRecvError::Empty)=>{
                    if self.compose {return false;}
                    let mut enc=g.dev.create_command_encoder(&Default::default());
                    drop(enc.begin_render_pass(&wgpu::RenderPassDescriptor{color_attachments:&[at(out)],..Default::default()}));
                    g.queue.submit([enc.finish()]);
                    return false;
                }
            }
        }
        let c=self.card.as_mut().unwrap();
        let fast=self.last.replace((cam.eye,clock)).is_some_and(|(p,t)|p.distance(cam.eye)>18.*(clock-t).max(0.001) as f32);
        let (sun,wind)=self.land.weather(clock);
        c.brightness=brightness;
        c.compose=self.compose;
        let v=View{eye:WorldPos::new(cam.eye.as_dvec3()),yaw:cam.yaw,pitch:cam.pitch,fov:cam.fov,
            turn:cam.turn,cut:Cut::Join,sun,wind,time:clock,torch:cam.torch,fast};
        c.draw(&v,out,size,false);
        c.stream.anchor.is_some()
    }
}
use wgpu::{BufferUsages as B,TextureFormat as T,TextureUsages as U, ShaderStages as S, BindingType as Binding,RenderPipeline,BindGroup,TextureView};

const MAP:u32=1536;
const CASCADES:u32=5; // four sun maps and the handheld light
const PATCH:u32=161*161;
const MAX_BODIES:u32=15000;
const MAX_SKINS:u32=1024;
const SKIN:u32=6*8*8;
const HDR:T=T::Rgba16Float;

fn bind(g:&Gpu,layout:&wgpu::BindGroupLayout,items:Vec<wgpu::BindingResource>)->BindGroup {
    let entries=items.into_iter().enumerate().map(|(i,resource)|wgpu::BindGroupEntry{binding:i as u32,resource}).collect::<Vec<_>>();
    g.dev.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout,entries:&entries})
}
fn module(g:&Gpu,src:String,label:&str)->wgpu::ShaderModule {
    g.dev.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some(label),source:wgpu::ShaderSource::Wgsl(src.into())})
}

struct Film {
    meter:wgpu::ComputePipeline, blur:[RenderPipeline;2], develop:RenderPipeline,
    groups:[BindGroup;2], bloom:[TextureView;2], settings:wgpu::Buffer, hdr:TextureView,
}
impl Film {
    fn new(g:&Gpu,w:u32,h:u32,format:T)->Self {
        let f=S::FRAGMENT;
        let fc=f|S::COMPUTE;
        let layout=dl(g,&[(fc,tx()),(fc,sb(false)),(fc,un()),(f,tx()),(f,Binding::Sampler(wgpu::SamplerBindingType::Filtering))]);
        let m=module(g,shader("common.wgsl")+"\n"+&shader("film.wgsl"),"film");
        let hdr=tex(g,w,h,HDR);
        let bloom=std::array::from_fn(|_|tex(g,w/4,h/4,HDR));
        let exposure=g.zeros(16,B::STORAGE);
        let settings=g.zeros(32,B::UNIFORM);
        let sampler=g.dev.create_sampler(&wgpu::SamplerDescriptor{mag_filter:wgpu::FilterMode::Linear,min_filter:wgpu::FilterMode::Linear,..Default::default()});
        let group=|a,b|bind(g,&layout,vec![bt(a),bb(&exposure),bb(&settings),bt(b),wgpu::BindingResource::Sampler(&sampler)]);
        let groups=[group(&hdr,&bloom[1]),group(&bloom[0],&hdr)];
        let pipe=|entry,target|rend(g,&m,"vs",entry,&[&layout],&[(target,false)],None);
        Self{meter:comp(g,&m,"meter",&[&layout]),blur:[pipe("blurx",HDR),pipe("blury",HDR)],develop:pipe("develop",format),groups,bloom,settings,hdr}
    }
    fn finish(&self,e:&mut wgpu::CommandEncoder,out:&TextureView) {
        {
            let mut p=e.begin_compute_pass(&Default::default());
            p.set_pipeline(&self.meter);
            p.set_bind_group(0,&self.groups[0],&[]);
            p.dispatch_workgroups(1,1,1);
        }
        for (pipe,target,i) in [(&self.blur[0],&self.bloom[0],0),(&self.blur[1],&self.bloom[1],1),(&self.develop,out,0)] {
            let mut pass=e.begin_render_pass(&wgpu::RenderPassDescriptor{color_attachments:&[at(target)],..Default::default()});
            pass.set_pipeline(pipe);
            pass.set_bind_group(0,&self.groups[i],&[]);
            pass.draw(0..3,0..1);
        }
    }
}

// Import the exact functions used in the near light pass, leaving the cave
// composition byte-for-byte intact. Both are standalone WGSL functions.
fn source(material:&str)->String {
    let shade=shader("shade.wgsl");
    let mut text=shader("common.wgsl")+"\n"+&shader("pack.wgsl")+"\n";
    for name in ["fn ggx(","fn beam("] {
        let start=shade.find(name).expect("shared light function");
        let mut depth=0;
        for c in shade[start..].chars() {
            text.push(c);
            if c=='{' {depth+=1}
            if c=='}' {depth-=1;if depth==0 {break;}}
        }
        text.push('\n');
    }
    text+&shader("far.wgsl")+"\n"+&shader(material)
}

#[cfg(test)]
#[test]
fn shader_is_valid() {
    use wgpu::naga::{front::wgsl,valid::*};
    let src=source("desert.wgsl");
    let module=wgsl::parse_str(&src).unwrap_or_else(|e|panic!("{}",e.emit_to_string(&src)));
    Validator::new(ValidationFlags::all(),Capabilities::empty()).validate(&module).unwrap_or_else(|e|panic!("{}",e.emit_to_string(&src)));
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Cut { Mesh, Join, Lamps=3 }
pub struct View {
    pub eye:WorldPos, pub yaw:f32, pub pitch:f32, pub fov:f32, pub sun:f32, pub cut:Cut,
    pub fast:bool, pub torch:f32, pub time:f64, pub wind:f32, pub turn:glam::Quat,
}
pub struct Card<P> {
    land:P, pub compose:bool, stream:Stream, pub(super) plan:Plan, pub g:Arc<Gpu>, w:u32,h:u32, brightness:f32,
    cuts:wgpu::Buffer, feet:wgpu::Buffer, pub loose:Option<crate::loose::Loose>,
    samples:wgpu::Buffer, frame:wgpu::Buffer, bodies:wgpu::Buffer, draw_view:wgpu::Buffer,
    index:Vec<(wgpu::Buffer,u32)>, bed:RenderPipeline, shell:RenderPipeline,
    shadow:[RenderPipeline;2], make:wgpu::ComputePipeline, soft:RenderPipeline,
    lamps:RenderPipeline, shade:RenderPipeline, film:Film,
    light:wgpu::BindGroupLayout, map:TextureView, compare:wgpu::Sampler, sunned:[[f32;4];5], scene:BindGroup, gather:BindGroup, draw:BindGroup, lighting:BindGroup,
    targets:[TextureView;4],depth:TextureView,sun:[TextureView;5],output:wgpu::Texture,
    times:Option<(wgpu::QuerySet,wgpu::Buffer)>, tick:u32,
}
impl<P:Surface> Card<P> {
    pub fn new(g:Gpu, surface:P, w:u32,h:u32)->Self {
        Self::for_format(Arc::new(g),surface,w,h,T::Rgba8Unorm)
    }
    pub fn for_format(g:Arc<Gpu>,land:P,w:u32,h:u32,format:T)->Self {
        let output=g.dev.create_texture(&wgpu::TextureDescriptor{
            label:None,size:wgpu::Extent3d{width:w,height:h,depth_or_array_layers:1}, mip_level_count:1,
            sample_count:1,dimension:wgpu::TextureDimension::D2,format,usage:U::RENDER_ATTACHMENT|U::COPY_SRC,
            texture_binding_view_dimension:None,view_formats:&[],
        });
        let targets=std::array::from_fn(|_|tex(&g,w,h,HDR));
        let depth=tex(&g,w,h,T::Depth32Float);
        let shadows=g.dev.create_texture(&wgpu::TextureDescriptor{
            label:Some("sun"),size:wgpu::Extent3d{width:MAP,height:MAP,depth_or_array_layers:CASCADES},
            mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,format:T::Depth32Float,
            usage:U::RENDER_ATTACHMENT|U::TEXTURE_BINDING,texture_binding_view_dimension:None,view_formats:&[],
        });
        let sun=std::array::from_fn(|i|shadows.create_view(&wgpu::TextureViewDescriptor{
            dimension:Some(wgpu::TextureViewDimension::D2),base_array_layer:i as u32,array_layer_count:Some(1),..Default::default()
        }));
        let map=shadows.create_view(&Default::default());
        let compare=g.dev.create_sampler(&wgpu::SamplerDescriptor{
            mag_filter:wgpu::FilterMode::Linear,min_filter:wgpu::FilterMode::Linear,compare:Some(wgpu::CompareFunction::GreaterEqual),..Default::default()
        });
        let frame=g.zeros(48*16,B::UNIFORM);
        let samples=g.zeros((AREA*LEVELS*size_of::<Sample>()) as u64,B::STORAGE);
        let bodies=g.zeros(MAX_BODIES as u64*64,B::STORAGE);
        let cuts=g.zeros(64*32,B::STORAGE);
        let feet=g.zeros((crate::prints::SHOWN as u64*4+2)*16,B::STORAGE);
        let splats=g.zeros((MAX_SKINS*SKIN+3*PATCH) as u64*32,B::STORAGE);
        let draw_view=g.zeros(512,B::UNIFORM);
        let index=[None,Some((0,0)),Some((1,0)),Some((0,1)),Some((1,1))].into_iter().map(|o|{
            let list=indices(o);(g.buf(&list,B::INDEX),list.len() as u32)
        }).collect();
        let all=S::VERTEX|S::FRAGMENT|S::COMPUTE;
        let f=S::FRAGMENT;
        let base=dl(&g,&[(all,un()),(all,sb(true)),(all,sb(true)),(all,sb(true)),(all,sb(true))]);
        let write=dl(&g,&[(S::COMPUTE,sb(false))]);
        let read=dl(&g,&[(S::VERTEX|f,un()),(S::VERTEX|f,sb(true))]);
        let dep=|view_dimension|Binding::Texture{sample_type:wgpu::TextureSampleType::Depth,view_dimension,multisampled:false};
        let light=dl(&g,&[(f,tx()),(f,tx()),(f,tx()),(f,tx()),(f,dep(wgpu::TextureViewDimension::D2)),
            (f,dep(wgpu::TextureViewDimension::D2Array)),(f,Binding::Sampler(wgpu::SamplerBindingType::Comparison))]);
        let scene=g.bind(&base,&[&frame,&samples,&bodies,&cuts,&feet]);
        let gather=g.bind(&write,&[&splats]);
        let draw=g.bind(&read,&[&draw_view,&splats]);
        let lighting=bind(&g,&light,vec![bt(&targets[0]),bt(&targets[1]),bt(&targets[2]),bt(&targets[3]),
            bt(&depth),bt(&map),wgpu::BindingResource::Sampler(&compare)]);
        let m=module(&g,source(land.material()),"horizon");
        let packed=module(&g,shader("pack.wgsl")+"\n"+&shader("draw.wgsl"),"draw");
        let bed=rend(&g,&m,"ground","solid",&[&base],&[(HDR,false);4],Some(true));
        let shell=rend(&g,&m,"shell","solid",&[&base],&[(HDR,false);4],Some(true));
        let shadow=["cast_land","cast_shell"].map(|v|rend(&g,&m,v,"blocked",&[&base],&[],Some(true)));
        let make=comp(&g,&m,"generate",&[&base,&write]);
        let soft=rend(&g,&packed,"vs_soft","fs_soft",&[&read],&[(HDR,true);4],Some(false));
        let lamps=rend(&g,&m,"lamp","point",&[&base],&[(HDR,true);4],Some(false));
        let shade=rend(&g,&m,"screen","finish",&[&base,&light],&[(HDR,false)],None);
        let film=Film::new(&g,w,h,format);
        let times=g.dev.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(||(
            g.dev.create_query_set(&wgpu::QuerySetDescriptor{label:None,ty:wgpu::QueryType::Timestamp,count:6}),
            g.zeros(48,B::QUERY_RESOLVE)));
        let plan=land.plan();
        let stream=Stream::new(land.clone());
        let loose=land.has_loose().map(|seed|crate::loose::Loose::new(&g,seed));
        Self{loose,g,land,compose:false,plan,cuts,feet,brightness:1.,stream,w,h,samples,frame,bodies,draw_view,index,bed,shell,shadow,make,soft,lamps,shade,film,
             light,map,compare,sunned:[[0.;4];5],scene,gather,draw,lighting,targets,depth,sun,output,times,tick:0}
    }
    /// New sizes of the targets: the programs are kept.
    pub fn resize(&mut self,w:u32,h:u32) {
        let g=self.g.clone();
        self.targets=std::array::from_fn(|_|tex(&g,w,h,HDR));
        self.depth=tex(&g,w,h,T::Depth32Float);
        self.lighting=bind(&g,&self.light,vec![bt(&self.targets[0]),bt(&self.targets[1]),bt(&self.targets[2]),bt(&self.targets[3]),
            bt(&self.depth),bt(&self.map),wgpu::BindingResource::Sampler(&self.compare)]);
        self.film=Film::new(&g,w,h,self.output.format());
        (self.w,self.h)=(w,h);
    }
    /// What another picture is joined with: light, normals, depth, the maps
    /// of the sun and the numbers of them.
    pub fn joined(&self)->(&TextureView,&TextureView,&TextureView,&TextureView,[[f32;4];5]) {
        (&self.film.hdr,&self.targets[1],&self.depth,&self.map,self.sunned)
    }
    pub fn tracks(&self,v:&[Vec4]){
        if v.len()>=2 {self.g.queue.write_buffer(&self.feet,0,bytemuck::cast_slice(v));}
    }
    pub fn render(&mut self,v:&View)->(usize,f64,f64) {
        let output=self.output.create_view(&Default::default());
        self.draw(v,&output,(self.w,self.h),true)
    }
    pub fn draw(&mut self,v:&View,output:&TextureView,size:(u32,u32),bench:bool)->(usize,f64,f64) {
        let t=Instant::now();
        let g=&self.g;
        let mut data=[[0f32;4];48];
        let c=super::Cam{eye:Vec3::ZERO,turn:v.turn,yaw:v.yaw,pitch:v.pitch,fov:v.fov,arm:1.,torch:v.torch};
        let (f,r,u)=c.axes();
        let k=1./(0.5*v.fov.to_radians()).tan();
        let (w,h)=(size.0 as f32,size.1 as f32);
        data[0]=r.extend(k*h/w).to_array();
        data[1]=u.extend(k).to_array();
        data[2]=f.extend(k*h*0.5).to_array();
        let sun=Vec3::new(-0.81*v.sun.cos(),v.sun.sin(),-0.586*v.sun.cos()).normalize();
        data[3]=sun.extend(0.).to_array();
        data[45]=[super::folded(v.time),v.wind,0.,0.];
        let srgb=matches!(self.output.format(),T::Rgba8UnormSrgb|T::Bgra8UnormSrgb);
        let lamps=v.cut==Cut::Lamps;
        data[4]=[v.cut as u32 as f32,srgb as u8 as f32,w,h];
        let eye=v.eye.metres();
        let at_eye=glam::dvec2(eye.x,eye.z);
        let mut n=0;
        let mut first=0;
        let mut objects=vec![];
        let mut skins=0;
        if lamps {data[5]=eye.as_vec3().extend(0.).to_array();}
        else {
            let clearance=(eye.y-self.land.floor(at_eye)).max(1.);
            let wanted=((clearance/3.).log2().floor().clamp(0.,10.) as usize).max(if v.fast {4}else{0});
            n=self.stream.update(v.eye,wanted,bench,|i,row|g.queue.write_buffer(&self.samples,(i*AREA*size_of::<Sample>()) as u64,bytemuck::cast_slice(row)));
            if self.stream.anchor.is_none() {
                let mut enc=g.dev.create_command_encoder(&Default::default());
                drop(enc.begin_render_pass(&wgpu::RenderPassDescriptor{color_attachments:&[at(output)],..Default::default()}));
                g.queue.submit([enc.finish()]);
                return (0,0.,0.);
            }
            first=self.stream.cut(v.eye);
            let anchor=self.stream.anchor.unwrap();
            for i in first..LEVELS {
                data[5+i*2..7+i*2].copy_from_slice(&anchor.frame(v.eye,i));
            }
            let region=(eye/8.).floor();
            data[37]=(eye-region*8.).as_vec3().extend(0.).to_array();
            data[38]=region.as_vec3().extend(0.).to_array();
            if let Some((a,b,width))=self.plan.road {
                let x=(a-at_eye).as_vec2();
                let z=(b-at_eye).as_vec2();
                data[39]=[x.x,x.y,z.x,z.y];
                data[40][0]=width as f32;
            }
            data[40][1]=first as f32;
            data[40][2]=v.torch;
            let right=sun.cross(Vec3::Y).normalize();
            let up=right.cross(sun);
            for (i,extent) in [18.,142.,1170.,11200.].into_iter().enumerate(){
                let step=2.*extent/MAP as f32;
                let shift=|axis:Vec3|eye.dot(axis.as_dvec3()).rem_euclid(step as f64) as f32;
                data[41+i]=[shift(right),shift(up),extent,step];
            }
            let mut far=vec![];
            let mut holes=vec![];
            for w in &self.plan.works {
                if !w.near(eye,3000.) {continue;}
                let lip=(w.lip-eye).as_vec3();
                if w.near(eye,40.) && objects.len()+w.parts.len()>MAX_SKINS as usize {continue;}
                if holes.len()<64 && w.near(eye,150.) {
                    holes.push([lip.extend(w.half_width),Vec4::new(w.run,w.drop,w.length,0.)]);
                }
                // Joined with the near picture, the built thing is that
                // picture's: the plain solids stand for it far off only.
                for prim in w.parts.iter().filter(|_|!(self.compose && w.near(eye,48.))) {
                    let c=lip+prim.pos;
                    let metal=prim.kind==crate::plan::Kind::Capsule as u32;
                    let color=match prim.mat {3=>Vec3::new(0.21,0.074,0.027),2=>Vec3::new(0.225,0.203,0.188),_=>Vec3::new(0.365,0.323,0.286)};
                    let body=[c.extend(0.),prim.size.extend(if metal{5.}else{4.}),color.extend(prim.mat as f32),prim.rot];
                    let mut body=body;
                    // beside the near picture they are as clean as it is
                    if self.compose && !metal {body[1].w=4.4;}
                    if w.near(eye,40.) {objects.push(body);} else {far.push(body);}
                }
            }
            data[45][2]=holes.len() as f32;
            data[45][3]=objects.len() as f32;
            if !holes.is_empty(){g.queue.write_buffer(&self.cuts,0,bytemuck::cast_slice(&holes));}
            for b in self.plan.bodies.iter().chain(self.stream.bodies.iter()){
                let mut p=(b.centre-eye).as_vec3();
                p.y-=(p.x*p.x+p.z*p.z)/12742000.;
                let range=p.length();
                let mut half=b.half;
                if b.kind==3 { half*=((14.-range)/5.).clamp(0.,1.); if range>=14. {continue;} }
                // Loose stone lies on ground: none where a stair is cut into it.
                if b.kind==1 && self.plan.works.iter().any(|w|w.opens(b.centre.x,b.centre.z,b.half.x.max(b.half.z))) {continue}
                if b.kind==1 {
                    if range>15. || self.plan.distance(glam::dvec2(b.centre.x,b.centre.z))<0. {continue;}
                    half*=((15.-range)/4.).clamp(0.,1.);
                }
                if b.kind==2 {
                    // Minimum projected support for the last pixel of a roof or vent.
                    half=half.max(Vec3::splat(0.48*range/data[2][3]));
                }
                let obj=[p.extend(b.yaw),half.extend(b.kind as f32),b.pigment.extend(0.),Vec4::W];
                if range<6.+half.length() && objects.len()<MAX_SKINS as usize {objects.push(obj);}
                else {far.push(obj);}
            }
            skins=objects.len() as u32;
            objects.extend(far);
            objects.truncate(MAX_BODIES as usize);
            data[40][3]=skins as f32;
            if !objects.is_empty(){g.queue.write_buffer(&self.bodies,0,bytemuck::cast_slice(&objects));}
        }
        if !lamps {if let Some(l)=&mut self.loose {
            data[46][0]=crate::loose::NEAR;
            data[46][1]=crate::loose::RADIUS;
            // the same direction as the ripples of the far sand
            let wind=(v.wind,glam::dvec2(0.87,0.493).normalize());
            let axes=[0,1,2].map(|i|Vec4::from_array(data[i]));
            let cuts:Vec<_>=self.plan.works.iter().map(|w|(w.lip,w.half_width,w.run)).collect();
            l.prepare(g,&self.land,eye,axes,sun,data[41],wind,v.time,&cuts);
        }}
        g.queue.write_buffer(&self.frame,0,bytemuck::cast_slice(&data));
        self.sunned=[data[3],data[41],data[42],data[43],data[44]];
        let vp=Mat4::from_cols(r.extend(0.)*data[0][3],u.extend(0.)*k,Vec4::W*0.035,f.extend(0.)).transpose();
        let mut vw=[Vec4::ZERO;32];
        vw[..4].copy_from_slice(&vp.to_cols_array_2d().map(Vec4::from_array));
        vw[8].z=1./data[2][3];
        g.queue.write_buffer(&self.draw_view,0,bytemuck::cast_slice(&vw));
        let film=[data[45][0],0.016,0.,(srgb as u32+if lamps || sun.y< -0.09 {0}else{2}) as f32,1.32*self.brightness,0.,0.,0.];
        g.queue.write_buffer(&self.film.settings,0,bytemuck::cast_slice(&film));
        self.tick=self.tick.wrapping_add(1);
        let cpu=t.elapsed().as_secs_f64()*1000.;
        let mut enc=g.dev.create_command_encoder(&Default::default());
        let count=if v.cut==Cut::Join && first<3 {(3-first as u32)*PATCH+skins*SKIN} else {0};
        let mark=|e:&mut wgpu::CommandEncoder,j:u32|{
            if let Some((q,_))=&self.times {
                let _=e.begin_compute_pass(&wgpu::ComputePassDescriptor{label:None,timestamp_writes:Some(wgpu::ComputePassTimestampWrites{
                    query_set:q,beginning_of_pass_write_index:Some(j),end_of_pass_write_index:None})});
            }
        };
        mark(&mut enc,0);
        if let Some(l)=&mut self.loose {if !lamps {l.simulate(&mut enc);}}
        if count>0 {
            let mut pass=enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.make);
            pass.set_bind_group(0,&self.scene,&[]);
            pass.set_bind_group(1,&self.gather,&[]);
            pass.dispatch_workgroups(count.div_ceil(64),1,1);
        }
        for layer in 0..=5 {
            let cast=layer<5;
            if layer==4 && v.torch<=0. {continue;}
            if cast && lamps {continue;}
            let colors=self.targets.each_ref().map(at);
            let mut pass=enc.begin_render_pass(&wgpu::RenderPassDescriptor{
                color_attachments:if cast {&[]} else {&colors},
                depth_stencil_attachment:ds(if cast {&self.sun[layer]}else{&self.depth},true),..Default::default()});
            pass.set_bind_group(0,&self.scene,&[]);
            if lamps {pass.set_pipeline(&self.lamps);pass.draw(0..5000*3,0..1);continue;}
            pass.set_pipeline(if cast {&self.shadow[0]}else{&self.bed});
            let shift=if cast {layer as u32*16} else {0};
            for l in first..LEVELS {
                let a=data[6+2*l];
                let ix=if l==first {0} else {1+a[2] as usize+2*a[3] as usize};
                let (buf,num)=&self.index[ix];
                pass.set_index_buffer(buf.slice(..),wgpu::IndexFormat::Uint32);
                let id=shift+l as u32;
                pass.draw_indexed(0..*num,0,id..id+1);
            }
            pass.set_pipeline(if cast {&self.shadow[1]}else{&self.shell});
            let base=if cast {layer as u32*MAX_BODIES}else{0};
            pass.draw(0..144,base..base+objects.len() as u32);
            if let Some(l)=&self.loose {
                if layer==5 {l.solid(&mut pass);} else if layer==0 {l.shadow(&mut pass);}
            }
        }
        mark(&mut enc,1);
        mark(&mut enc,2);
        if count>0 {
            let mut colors=self.targets.each_ref().map(at);
            for c in colors.iter_mut().flatten(){c.ops.load=wgpu::LoadOp::Load;}
            let mut pass=enc.begin_render_pass(&wgpu::RenderPassDescriptor{
                color_attachments:&colors,depth_stencil_attachment:ds(&self.depth,false),..Default::default()});
            pass.set_pipeline(&self.soft);
            pass.set_bind_group(0,&self.draw,&[]);
            pass.set_blend_constant(wgpu::Color::WHITE);
            pass.draw(0..count*3,10..11);
        }
        mark(&mut enc,3);
        mark(&mut enc,4);
        {
            let mut p=enc.begin_render_pass(&wgpu::RenderPassDescriptor{color_attachments:&[at(&self.film.hdr)],..Default::default()});
            p.set_pipeline(&self.shade);
            p.set_bind_group(0,&self.scene,&[]);
            p.set_bind_group(1,&self.lighting,&[]);
            p.draw(0..3,0..1);
        }
        if let Some(l)=&self.loose {if !lamps {l.air(&mut enc,&self.film.hdr,&self.depth);}}
        if !self.compose {self.film.finish(&mut enc,output);}
        mark(&mut enc,5);
        if let Some((q,b))=&self.times {enc.resolve_query_set(q,0..6,b,0);}
        g.queue.submit([enc.finish()]);
        if bench {self.wait();}
        (n,cpu,t.elapsed().as_secs_f64()*1000.)
    }
    fn wait(&self){self.g.dev.poll(wgpu::PollType::wait_indefinitely()).unwrap();}
    pub fn costs(&self)->Option<[f32;3]> {
        let (_,b)=self.times.as_ref()?;
        let raw=self.g.read(b);
        let q:&[u64]=bytemuck::cast_slice(&raw);
        Some(std::array::from_fn(|i|q[2*i+1].wrapping_sub(q[2*i]) as f32*self.g.queue.get_timestamp_period()*1e-6))
    }
    pub fn pixels(&self)->Vec<u8> {
        let g=&self.g;
        let row=(self.w*4).div_ceil(256)*256;
        let b=g.zeros((row*self.h) as u64,B::empty());
        let mut e=g.dev.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(self.output.as_image_copy(),wgpu::TexelCopyBufferInfo{buffer:&b,layout:wgpu::TexelCopyBufferLayout{offset:0,bytes_per_row:Some(row),rows_per_image:None}},self.output.size());
        g.queue.submit([e.finish()]);
        let mut out=Vec::with_capacity((self.w*self.h*3) as usize);
        for line in g.read(&b).chunks_exact(row as usize){
            for p in line[..self.w as usize*4].chunks_exact(4) {out.extend_from_slice(&p[..3]);}
        }
        out
    }
}
