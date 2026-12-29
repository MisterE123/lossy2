//! Development walker for levels that select a landscape. No menu entries, saves or cave origin changes.
use crate::{far::*,engine::horizon::*,gpu::Gpu};
use glam::{DVec2,DVec3};
use std::{sync::Arc,time::Instant,collections::HashSet};
use winit::{application::ApplicationHandler,event::*,event_loop::*,keyboard::{KeyCode as K,PhysicalKey},window::*};

struct WindowState<S> {
    win:Arc<Window>, surface:wgpu::Surface<'static>, config:wgpu::SurfaceConfiguration,
    card:Card<S>,
}
struct Trial<S> {
    window:Option<WindowState<S>>, d:S, plan:Plan, cam:View, held:HashSet<K>,
    fly:bool, drag:bool, last:Instant,
}
impl<S:Surface> Trial<S> {
    fn advance(&mut self) {
        let now=Instant::now();
        let dt=now.duration_since(self.last).as_secs_f64().min(0.1);
        self.last=now;
        let key=|k| self.held.contains(&k) as u8 as f64;
        let fast=key(K::ShiftLeft)>0.;
        let (s,c)=(self.cam.yaw as f64).sin_cos();
        let forward=DVec3::new(-s,0.,-c);
        let right=DVec3::new(c,0.,-s);
        let mut go=forward*(key(K::KeyW)-key(K::KeyS))+right*(key(K::KeyD)-key(K::KeyA));
        if self.fly {go.y=key(K::Space)-key(K::ControlLeft);}
        let v=match (self.fly,fast) {(true,true)=>60.,(true,false)=>12.,(false,true)=>7.,_=>1.75};
        self.cam.fast=self.fly && fast && go.length_squared()>0.;
        let next=self.cam.eye.moved(go.normalize_or_zero()*dt*v);
        let p=next.metres();
        if self.plan.occupied(p) {return;}
        let floor=self.d.floor(DVec2::new(p.x,p.z))+1.65;
        self.cam.eye=next.moved(DVec3::Y*if self.fly {(floor-p.y).max(0.)} else {floor-p.y});
    }
}
impl<S:Surface> ApplicationHandler for Trial<S> {
    fn resumed(&mut self,el:&ActiveEventLoop) {
        if self.window.is_some(){return;}
        let win=Arc::new(el.create_window(Window::default_attributes().with_title("Desert · development")
            .with_resizable(false).with_inner_size(winit::dpi::PhysicalSize::new(1600,900))).unwrap());
        let instance=wgpu::Instance::default();
        let surface=instance.create_surface(win.clone()).unwrap();
        let (g,ad)=Gpu::new(&instance,Some(&surface));
        let size=win.inner_size();
        let config=surface.get_default_config(&ad,size.width.max(1),size.height.max(1)).unwrap();
        surface.configure(&g.dev,&config);
        let card=Card::for_format(g,self.d.clone(),config.width,config.height,config.format);
        self.window=Some(WindowState{win,surface,config,card});
    }
    fn device_event(&mut self,_:&ActiveEventLoop,_:DeviceId,event:DeviceEvent) {
        if let (true,DeviceEvent::MouseMotion{delta})=(self.drag,event){
            self.cam.yaw-=delta.0 as f32*0.002;
            self.cam.pitch=(self.cam.pitch-delta.1 as f32*0.002).clamp(-1.55,1.55);
        }
    }
    fn window_event(&mut self,el:&ActiveEventLoop,_:WindowId,event:WindowEvent){
        match event {
            WindowEvent::CloseRequested=>el.exit(),
            WindowEvent::Focused(false)=>{self.drag=false;self.held.clear();}
            WindowEvent::MouseInput{button:MouseButton::Left,state,..}=>self.drag=state.is_pressed(),
            WindowEvent::KeyboardInput{event,..}=>if let PhysicalKey::Code(k)=event.physical_key{
                if !event.state.is_pressed(){self.held.remove(&k);}
                else if self.held.insert(k) {match k {
                    K::Escape=>el.exit(), K::KeyV=>self.fly=!self.fly,
                    K::Digit1=>self.cam.cut=Cut::Mesh, K::Digit2=>self.cam.cut=Cut::Join,
                    K::KeyF=>self.cam.torch=1.-self.cam.torch,
                    K::KeyL=>self.cam.sun=if self.cam.sun<0.5 {1.34} else {0.19},
                    _=>{}
                }}
            },
            WindowEvent::RedrawRequested=>{
                self.advance();
                let Some(w)=&mut self.window else{return};
                match w.surface.get_current_texture(){
                    wgpu::CurrentSurfaceTexture::Success(frame)|wgpu::CurrentSurfaceTexture::Suboptimal(frame)=>{
                        let target=frame.texture.create_view(&Default::default());
                        w.card.draw(&self.cam,&target,(w.config.width,w.config.height),false);
                        w.card.g.queue.present(frame);
                    }
                    _=>w.surface.configure(&w.card.g.dev,&w.config),
                }
            },
            _=>{}
        }
    }
    fn about_to_wait(&mut self,_:&ActiveEventLoop){if let Some(w)=&self.window {w.win.request_redraw();}}
}
pub fn play(d:impl Surface,pos:Option<String>){
    let sites=d.sites();
    let p=sites.iter().find(|s|s.0=="crest").unwrap_or(&sites[0]).1;
    let start=pos.map_or_else(||DVec3::new(p.x,d.floor(p)+1.65,p.y),|s| crate::far_trial::xyz(&s));
    let cam=View{eye:WorldPos::new(start),yaw:0.,pitch:-0.2,fov:62.,sun:0.19,cut:Cut::Join,torch:0.,fast:false};
    let mut trial=Trial{window:None,plan:d.plan(),d,cam,held:HashSet::new(),fly:false,drag:false,last:Instant::now()};
    EventLoop::new().unwrap().run_app(&mut trial).unwrap();
}
