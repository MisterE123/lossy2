//! Development renderer. The three cuts use identical eyes, addresses and lighting.
use crate::{far::*,gpu::Gpu};
use glam::Vec3;
use std::time::Instant;
use wgpu::{BufferUsages as B,TextureFormat as T,TextureUsages as U};

#[test]
fn shader_is_valid() {
    use wgpu::naga::{front::wgsl,valid::*};
    let src=include_str!("../shaders/far.wgsl");
    let module=wgsl::parse_str(src).unwrap_or_else(|e|panic!("{}",e.emit_to_string(src)));
    Validator::new(ValidationFlags::all(),Capabilities::empty()).validate(&module).unwrap_or_else(|e|panic!("{}",e.emit_to_string(src)));
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Cut { Mesh, Join, Discs, Lamps }
pub struct View {
    pub eye:WorldPos, pub yaw:f32, pub pitch:f32, pub fov:f32, pub sun:f32, pub cut:Cut,
}
pub struct Card<S> {
    pub clip:Clipmap<S>, pub g:Gpu, w:u32,h:u32, samples:wgpu::Buffer, frame:wgpu::Buffer,
    index:Vec<(wgpu::Buffer,u32)>, pipes:Vec<(wgpu::RenderPipeline,wgpu::BindGroup)>,
    bed:wgpu::TextureView,soft:wgpu::TextureView, depth:wgpu::TextureView, output:wgpu::Texture,
    times:Option<(wgpu::QuerySet,wgpu::Buffer)>,
}
impl<S:Surface> Card<S> {
    pub fn new(g:Gpu, surface:S, w:u32,h:u32)->Self {
        Self::for_format(g,surface,w,h,T::Rgba8Unorm)
    }
    pub fn for_format(g:Gpu, surface:S, w:u32,h:u32, format:T)->Self {
        let tex=|format| g.dev.create_texture(&wgpu::TextureDescriptor{
            label:None,size:wgpu::Extent3d{width:w,height:h,depth_or_array_layers:1}, mip_level_count:1,
            sample_count:1,dimension:wgpu::TextureDimension::D2,format,
            usage:U::RENDER_ATTACHMENT|U::TEXTURE_BINDING|U::COPY_SRC,
            texture_binding_view_dimension:None,view_formats:&[],
        });
        let bed=tex(T::Rgba16Float).create_view(&Default::default());
        let soft=tex(T::Rgba16Float).create_view(&Default::default());
        let depth=tex(T::Depth32Float).create_view(&Default::default());
        let output=tex(format);
        let frame=g.zeros((5+LEVELS*2) as u64*16,B::UNIFORM);
        let samples=g.zeros((AREA*LEVELS*size_of::<Sample>()) as u64,B::STORAGE);
        let index=[None,Some((0,0)),Some((1,0)),Some((0,1)),Some((1,1))].into_iter().map(|o|{
            let list=indices(o);(g.buf(&list,B::INDEX),list.len() as u32)
        }).collect();
        let m=g.dev.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some("far"),source:wgpu::ShaderSource::Wgsl(include_str!("../shaders/far.wgsl").into())});
        let add=wgpu::BlendComponent{src_factor:wgpu::BlendFactor::One,dst_factor:wgpu::BlendFactor::One,operation:wgpu::BlendOperation::Add};
        let mut pipes=vec![];
        for (i,(v,f)) in [("ground","solid"),("grain","soft"),("lamp","point"),("screen","finish")].into_iter().enumerate(){
            let p=g.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label:Some(v),layout:None,
                vertex:wgpu::VertexState{module:&m,entry_point:Some(v),compilation_options:Default::default(),buffers:&[]},
                primitive:Default::default(),multisample:Default::default(),multiview_mask:None,cache:g.cache(),
                depth_stencil:(i<2).then_some(wgpu::DepthStencilState{format:T::Depth32Float,depth_write_enabled:Some(i==0),depth_compare:Some(wgpu::CompareFunction::GreaterEqual),stencil:Default::default(),bias:Default::default()}),
                fragment:Some(wgpu::FragmentState{module:&m,entry_point:Some(f),compilation_options:Default::default(),targets:&[Some(wgpu::ColorTargetState{
                    format:if i==3 {format} else {T::Rgba16Float},blend:(i==1||i==2).then_some(wgpu::BlendState{color:add,alpha:add}),write_mask:wgpu::ColorWrites::ALL,
                })]}),
            });
            let layout=p.get_bind_group_layout(0);
            let bg=match i {
                0|1=>g.bind(&layout,&[&frame,&samples]),
                2=>g.bind(&layout,&[&frame]),
                _=>g.dev.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&layout,entries:&[
                    wgpu::BindGroupEntry{binding:0,resource:frame.as_entire_binding()},
                    wgpu::BindGroupEntry{binding:2,resource:wgpu::BindingResource::TextureView(&bed)},
                    wgpu::BindGroupEntry{binding:3,resource:wgpu::BindingResource::TextureView(&soft)}]}),
            };
            pipes.push((p,bg));
        }
        let times=g.dev.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(||(
            g.dev.create_query_set(&wgpu::QuerySetDescriptor{label:None,ty:wgpu::QueryType::Timestamp,count:6}),
            g.zeros(48,B::QUERY_RESOLVE)));
        Self{g,clip:Clipmap::new(surface),w,h,samples,frame,index,pipes,bed,soft,depth,output,times}
    }
    pub fn render(&mut self,v:&View)->(usize,f64,f64) {
        let output=self.output.create_view(&Default::default());
        self.draw(v,&output,(self.w,self.h),true)
    }
    pub fn draw(&mut self,v:&View,output:&wgpu::TextureView,size:(u32,u32),bench:bool)->(usize,f64,f64) {
        let t=Instant::now();
        let g=&self.g;
        let mut data=[[0f32;4];5+2*LEVELS];
        let c=crate::engine::Cam{eye:Vec3::ZERO,turn:glam::Quat::IDENTITY,yaw:v.yaw,pitch:v.pitch,fov:v.fov,arm:1.,torch:0.};
        let (f,r,u)=c.axes();
        let k=1./(0.5*v.fov.to_radians()).tan();
        let (w,h)=(size.0 as f32,size.1 as f32);
        data[0]=r.extend(k*h/w).to_array();
        data[1]=u.extend(k).to_array();
        data[2]=f.extend(k*h*0.5).to_array();
        data[3]=Vec3::new(-0.81*v.sun.cos(),v.sun.sin(),-0.586*v.sun.cos()).normalize().extend(0.).to_array();
        let srgb=matches!(self.output.format(),T::Rgba8UnormSrgb|T::Bgra8UnormSrgb);
        data[4]=[v.cut as u32 as f32,srgb as u8 as f32,w,h];
        let n=if v.cut==Cut::Lamps {
            data[5]=v.eye.metres().as_vec3().extend(0.).to_array();0
        } else {
            let n=self.clip.update(v.eye,|i,q|g.queue.write_buffer(&self.samples,(i*AREA*size_of::<Sample>()) as u64,bytemuck::cast_slice(q)));
            for i in 0..LEVELS {
                data[5+i*2..7+i*2].copy_from_slice(&self.clip.frame(v.eye,i));
            }
            n
        };
        g.queue.write_buffer(&self.frame,0,bytemuck::cast_slice(&data));
        let cpu=t.elapsed().as_secs_f64()*1000.;
        let mut enc=g.dev.create_command_encoder(&Default::default());
        for (j,target) in [&self.bed,&self.soft,output].into_iter().enumerate(){
            let i=match j {0=>0,1 if v.cut==Cut::Lamps=>2,1=>1,_=>3};
            let ds=(i<2).then_some(wgpu::RenderPassDepthStencilAttachment{view:&self.depth,depth_ops:Some(wgpu::Operations{
                load:if j==0 {wgpu::LoadOp::Clear(0.)} else {wgpu::LoadOp::Load},store:wgpu::StoreOp::Store}),stencil_ops:None});
            let stamp=self.times.as_ref().map(|(q,_)|wgpu::RenderPassTimestampWrites{query_set:q,beginning_of_pass_write_index:Some(j as u32*2),end_of_pass_write_index:Some(j as u32*2+1)});
            let mut pass=enc.begin_render_pass(&wgpu::RenderPassDescriptor{
                color_attachments:&[crate::engine::at(target)],depth_stencil_attachment:ds,timestamp_writes:stamp,..Default::default()
            });
            let (pipe,bg)=&self.pipes[i];
            pass.set_pipeline(pipe);pass.set_bind_group(0,bg,&[]);
            match i {
                0 if v.cut!=Cut::Lamps => for l in 0..LEVELS {
                    let a=data[6+2*l];
                    let ix=if l==0 {0} else {1+a[2] as usize+2*a[3] as usize};
                    let (buf,num)=&self.index[ix];
                    pass.set_index_buffer(buf.slice(..),wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..*num,0,l as u32..l as u32+1);
                },
                1 if v.cut!=Cut::Mesh => pass.draw(0..161*161*3,0..if v.cut==Cut::Join {3} else {LEVELS as u32}),
                2=>pass.draw(0..5000*3,0..1),
                3=>pass.draw(0..3,0..1),
                _=>{}
            }
        }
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
