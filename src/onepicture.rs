//! The built world and the open land are one picture. The land is drawn into
//! targets of its own (far_card.rs), the near picture into its own, and they
//! meet by depth before the eye settles on the light (shaders/meet.wgsl).
use crate::{far::Surface as _,engine::{Cam,horizon::Outside},gpu::Gpu};
use glam::{Vec3,Vec4};
use wgpu::{BufferUsages as B,TextureFormat as T,BindingType as Binding,ShaderStages as S,TextureView,TextureSampleType as Sample,TextureViewDimension as Dim};

pub struct Meet {
    pipe:wgpu::RenderPipeline, layout:wgpu::BindGroupLayout, numbers:wgpu::Buffer, heights_buffer:wgpu::Buffer, compare:wgpu::Sampler,
    /// where the near picture's light goes while the two are two
    under:Option<((u32,u32),TextureView)>,
    /// the height of the land round the eye, and the corner it was taken at
    heights:Option<([i32;2],Vec<f32>)>,
}
impl Meet {
    pub fn new(g:&Gpu,module:&wgpu::ShaderModule,fields:&wgpu::BindGroupLayout)->Self {
        let f=S::FRAGMENT;
        let tex=|sample_type,view_dimension|(f,Binding::Texture{sample_type,view_dimension,multisampled:false});
        let float=Sample::Float{filterable:true};
        let entries=[(f,Binding::Buffer{ty:wgpu::BufferBindingType::Uniform,has_dynamic_offset:false,min_binding_size:None}),
            tex(float,Dim::D2),tex(float,Dim::D2),tex(float,Dim::D2),tex(Sample::Uint,Dim::D2),tex(float,Dim::D2),tex(float,Dim::D2),
            tex(Sample::Depth,Dim::D2),tex(Sample::Depth,Dim::D2Array),(f,Binding::Sampler(wgpu::SamplerBindingType::Comparison)),
            (f,Binding::Buffer{ty:wgpu::BufferBindingType::Storage{read_only:true},has_dynamic_offset:false,min_binding_size:None})]
            .into_iter().enumerate().map(|(i,(visibility,ty))|wgpu::BindGroupLayoutEntry{binding:i as u32,visibility,ty,count:None}).collect::<Vec<_>>();
        let layout=g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{label:Some("meet"),entries:&entries});
        let pipe=crate::engine::rend(g,module,"vs","fs",&[fields,&layout],&[(T::Rgba16Float,false)],None);
        let compare=g.dev.create_sampler(&wgpu::SamplerDescriptor{
            mag_filter:wgpu::FilterMode::Linear,min_filter:wgpu::FilterMode::Linear,compare:Some(wgpu::CompareFunction::GreaterEqual),..Default::default()});
        Self{pipe,layout,numbers:g.zeros(29*16,B::UNIFORM),heights_buffer:g.zeros(4096*4,B::STORAGE|B::COPY_DST),compare,under:None,heights:None}
    }
    pub fn under(&mut self,g:&Gpu,size:(u32,u32))->TextureView {
        if self.under.as_ref().is_none_or(|(s,_)|*s!=size) {
            self.under=Some((size,crate::engine::tex(g,size.0,size.1,T::Rgba16Float)));
        }
        self.under.as_ref().unwrap().1.clone()
    }
    /// near: albedo, normal and what the lines of sight met (shade.wgsl).
    pub fn draw(&mut self,g:&Gpu,e:&mut wgpu::CommandEncoder,fields:&wgpu::BindGroup,land:&Outside,cam:&Cam,
                near:[&TextureView;3],window:&crate::plan::Aabb,out:&TextureView) {
        let Some(card)=&land.card else {return};
        let Some((size,light))=&self.under else {return};
        let (light_land,normal,depth,maps,sun)=card.joined();
        let (f,r,u)=cam.axes();
        let th=(cam.fov.to_radians()*0.5).tan();
        let mut data=[Vec4::ZERO;29];
        data[27]=window.lo.extend(0.);
        data[28]=window.hi.extend(0.);
        data[0]=cam.eye.extend(0.);
        data[1]=r.extend(th*size.0 as f32/size.1 as f32);
        data[2]=u.extend(th);
        data[3]=f.extend(0.);
        for i in 0..5 {data[4+i]=Vec4::from_array(sun[i]);}
        let mut n=0;
        for w in land.plan.works.iter().filter(|w|w.near(cam.eye.as_dvec3(),120.)).take(8) {
            let lip:Vec3=w.lip.as_vec3();
            data[10+n]=lip.extend(w.half_width);
            data[18+n]=Vec4::new(w.run,w.drop,w.length,0.);
            n+=1;
        }
        let under=(cam.eye.y as f64)<land.land.floor(glam::dvec2(cam.eye.x as f64,cam.eye.z as f64))-0.2;
        data[9]=Vec4::new(n as f32,size.0 as f32,size.1 as f32,under as u32 as f32);
        // 64 by 64 heights, 4 m apart: is a surface in the open air?
        let corner=[(cam.eye.x/16.).floor() as i32*4-32,(cam.eye.z/16.).floor() as i32*4-32];
        if self.heights.as_ref().is_none_or(|(c,_)|*c!=corner) {
            let h=(0..4096).map(|i|land.land.floor(glam::dvec2((corner[0]+(i%64)) as f64*4.,(corner[1]+(i/64)) as f64*4.)) as f32).collect();
            self.heights=Some((corner,h));
            g.queue.write_buffer(&self.heights_buffer,0,bytemuck::cast_slice(&self.heights.as_ref().unwrap().1));
        }
        data[26]=Vec4::new(corner[0] as f32*4.,corner[1] as f32*4.,4.,0.);
        g.queue.write_buffer(&self.numbers,0,bytemuck::cast_slice(&data));
        use wgpu::BindingResource::{TextureView as V,Sampler};
        let entries=[self.numbers.as_entire_binding(),V(light),V(near[0]),V(near[1]),V(near[2]),V(light_land),V(normal),V(depth),V(maps),Sampler(&self.compare),self.heights_buffer.as_entire_binding()]
            .into_iter().enumerate().map(|(i,resource)|wgpu::BindGroupEntry{binding:i as u32,resource}).collect::<Vec<_>>();
        let group=g.dev.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&self.layout,entries:&entries});
        let colors=[crate::engine::at(out)];
        let mut p=e.begin_render_pass(&wgpu::RenderPassDescriptor{color_attachments:&colors,..Default::default()});
        p.set_pipeline(&self.pipe);
        p.set_bind_group(0,fields,&[]);
        p.set_bind_group(1,&group,&[]);
        p.draw(0..3,0..1);
    }
    /// Whether anything of the land can be seen from here: from under the
    /// ground only through an opening.
    pub fn sees(land:&Outside,eye:Vec3)->bool {
        let at=glam::dvec2(eye.x as f64,eye.z as f64);
        eye.y as f64>land.land.floor(at)-1.5 || land.plan.works.iter().any(|w|w.near(eye.as_dvec3(),40.))
    }
}
