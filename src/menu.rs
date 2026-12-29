//! What is written on the glass: the list of places, the name of the place one enters, the volume, the credits. Drawn on the processor into one picture, only when it changes, and laid over the finished frame.
/// what the menu is told as pieces waiting while there is no picture of the place at all: then its patience does not end
pub const NOTHING: usize = usize::MAX;
use crate::gpu::Gpu;
#[path="title.rs"] pub mod title;
use title::{Deck,Screen};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
/// the places in their order: id, name, one line
pub const MUSEUM: bool = true;
const LIST: &[(&str, &str, &str)] = &[
    ("caves", "Grottos", "Memories of water and time"),
    ("complex", "The Complex", "Preservations of a past"),
    ("sewers", "The Underworks", "All that best forgotten"),
    ("dark", "The Rooms", ""),
    ("aquarium", "Aquarius", "Wonders of the deep"),
    ("beach", "The Brack", "Cracks between Sea and Land"),
    ("rig", "Mines of the Sea", ""),
    ("lot", "The Expanse", ""),
    ("meadow", "Childhood: The Garden", "Meadow Memories"),
    ("forest", "100 Acres", "A lament of forests which never were"),
    ("trailer", "Home", ""),
    ("school", "School", ""),
    ("playcastle", "Play", ""),
    ("library", "The Books", "Remembrance of all there was"),
    ("castle", "The House", "Memories of space"),
    ("desert", "The Salt Road", "The Complex  /  surface study"),
    ("museum", "The Museum", "")];
pub const PLACES: &[(&str, &str, &str)] = LIST.split_at(LIST.len() - (!MUSEUM as usize)).0;
/// What the place is called on the glass
pub fn name(id: &str) -> &str { PLACES.iter().find(|p| p.0 == id).map_or(id, |p| p.1) }
/// Coming into a place: nothing but "Falling" in the dark, then the place itself without a word, and only when one has been there for a while what it is called. Seconds since the dark lifted
const NAMED: f32 = 3.0; const RISE: f32 = 1.2; const LEAVES: f32 = 9.0; const GONE: f32 = 10.8;
/// how plainly the name stands there
fn named(t: f32) -> f32 { ((t - NAMED) / RISE).min((GONE - t) / (GONE - LEAVES)).clamp(0.0, 1.0) }
const KEYS: [(&str, &str); 26] = [("V", "survival or creative (fly, through rock too)"), ("F5", "set a checkpoint"), ("F9", "checkpoints: yours, and those set by themselves"), ("F6", "name the spot where you stand"), ("F7", "places you have named; creative mode goes there"), ("F3", "notes on the screen, for recordings"), ("G", "finder: features measured in this cave"), ("W A S D", "walk, swim where you look, wiggle in a squeeze"), ("Shift", "run or swim hard"), ("Space", "jump, grip, reach prone, rise in water"), ("C or Ctrl", "stoop or dive"), ("Z or X", "crawl"), ("Q", "turn sideways"), ("Right mouse", "breathe out and sink"), ("I / U", "select gear / put on, remove or swap suits"), ("B", "push bag, drag, leave, pick up nearby"), ("F", "lamp"), ("R, held", "back to the edge you dropped from"), ("E", "take the book before you; put it back; pull a switch"), ("Page Up, Page Down", "previous, next place"), ("1 to 9, 0", "first ten places"), ("T", "spots inside this place"), ("[  ]", "previous, next spot"), ("M, minus, equals", "sound off, softer, louder"), ("F11", "whole screen"), ("Esc or Tab", "pause menu")];
#[derive(PartialEq, Clone, Copy)] pub enum Pick { None, Begin, Resume(usize), Title, Tune, Apply, Place(usize), Louder(f32), Checkpoints, Spots, /// the list of named places; a name has been typed; one of them is to be forgotten
    Places, Named, Forget(usize), /// jump to one of the spots of this place
    Spot(usize), Credits, Quit, Close }
#[derive(PartialEq, Clone, Copy)] enum Page { Shut, List, Spots, Credits }
struct Sheet { w: usize, h: usize, px: Vec<u8> }
impl Sheet {
    /// one patch of ink, colour not multiplied by its cover
    fn ink(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) { if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.0 { return; } let i = (y as usize * self.w + x as usize) * 4; let a = a.min(1.0); for k in 0..3 { self.px[i + k] = (self.px[i + k] as f32 * (1.0 - a) + c[k] * 255.0 * a) as u8; } self.px[i + 3] = (self.px[i + 3] as f32 * (1.0 - a) + 255.0 * a) as u8; }
    fn wash(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 3], a: impl Fn(f32) -> f32) { for y in y0.max(0.0) as usize..(y1.max(0.0) as usize).min(self.h) { for x in x0.max(0.0) as usize..(x1.max(0.0) as usize).min(self.w) { self.ink(x as i32, y as i32, c, a((x as f32 - x0) / (x1 - x0))); } } }
    fn text(&mut self, f: &FontRef, s: &str, x: f32, y: f32, size: f32, c: [f32; 3], a: f32) -> f32 { let sf = f.as_scaled(PxScale::from(size)); let mut at = x; let mut last = None; for ch in s.chars() { let id = f.glyph_id(ch); if let Some(l) = last { at += sf.kern(l, id); } last = Some(id); let g = id.with_scale_and_position(size, ab_glyph::point(at, y)); if let Some(o) = f.outline_glyph(g) { let b = o.px_bounds(); o.draw(|u, v, k| self.ink(b.min.x as i32 + u as i32, b.min.y as i32 + v as i32, c, k * a)); } at += sf.h_advance(id); } at }
}
fn width(f: &FontRef, s: &str, size: f32) -> f32 { let sf = f.as_scaled(PxScale::from(size)); s.chars().map(|c| sf.h_advance(f.glyph_id(c))).sum() }
fn wrapped(f: &FontRef, s: &str, size: f32, w: f32) -> Vec<String> { let mut v = vec![String::new()]; for word in s.split_whitespace() { let l = v.last_mut().unwrap(); let t = if l.is_empty() { word.to_string() } else { format!("{l} {word}") }; if width(f, &t, size) > w && !l.is_empty() { v.push(word.into()); } else { *l = t; } } v }
/// Ink for a plate in the world, in the same face as the reading screen.
/// Four bits per pixel, eight pixels to a word, left to right.
pub fn plate(lines: &[&str]) -> Vec<u32> {
    let f = FontRef::try_from_slice(include_bytes!("../assets/DejaVuSerifCondensed.ttf")).unwrap();
    let mut sheet = Sheet { w: 768, h: 288, px: vec![0; 768 * 288 * 4] };
    for (i, &s) in lines.iter().enumerate() {
        let size = if i == 0 { 57.0 } else { 36.0 };
        let scale = size * (708.0 / width(&f, s, size).max(1.0)).min(1.0);
        sheet.text(&f, s, 30.0, 61.0 + i as f32 * 46.0, scale, [1.0; 3], 1.0);
    }
    sheet.px.chunks_exact(32).map(|row| row.chunks_exact(4).enumerate()
        .fold(0, |v, (i, p)| v | ((p[3] >> 4) as u32) << (i * 4))).collect()
}
/// the sheet of words over the picture, and the dust one falls past
const GLASS: &str = concat!(include_str!("../shaders/dust.wgsl"), "@group(0) @binding(0) var t: texture_2d<f32>; @group(0) @binding(1) var<uniform> u: vec4f;\n@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }\n@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f { let c = textureLoad(t, vec2i(p.xy), 0); let a = c.a * u.x; /* no air: the sight closes in from the rim */ let q = p.xy / vec2f(textureDimensions(t)) * 2.0 - 1.0; let f = select(0.0, smoothstep(1.35 - 1.75 * u.z, 1.75 - 1.75 * u.z, length(q * vec2f(1.0, 0.85))), u.z > 0.0); var dust = 0.0; if (u.w > 0.0) { dust = specks(p.xy, vec2f(textureDimensions(t)), u.w) * u.y * (1.0 - a); } return vec4f(c.rgb / max(c.a, 0.001) * a + vec3f(1.0, 0.95, 0.87) * dust, 1.0 - (1.0 - a) * (1.0 - u.y) * (1.0 - f)); }");
struct Glass { pipe: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, ub: wgpu::Buffer }
pub struct Menu { pub deck: Deck, page: Page, scroll: f32, mouse: (f32, f32), rows: Vec<(f32, f32, f32, f32, usize)>, face: FontRef<'static>, slant: FontRef<'static>, glass: Option<Glass>, srgb: bool, tex: Option<(wgpu::Texture, wgpu::BindGroup, (u32, u32))>, drawn: String,
    /// seconds since the place was entered; what is said of the volume and for how long
    since: f32, said: f32, /// a few words about what is before him: large, small, how plainly
    /// the name being typed for a spot; the list is that of the named places
    pub naming: Option<String>, pub own: bool,
    word: Option<(String, String, f32)>, volume: f32, place: String, going: bool, veil: f32, /// the veil has begun to lift: it never comes back before the next journey
    lifted: bool, /// how long one waits in the dark at most for the place to be there
    pub patience: f32, dark: f32, late: f32, /// by the clock on the wall: while a place is made a picture may take longer than the tenth of a second that the game counts for it
    wall: std::time::Instant, /// the spots inside this place, which one is under the hand, where he jumped last
    spots: Vec<String>, spot: usize, now: Option<usize>, /// said over the list of spots, if not the usual words
    over: Option<String>, /// how far the sight has closed in for want of air (life.rs)
    pub faint: f32, /// the name of what he jumped to
    title: Option<String>, /// one is on the way into another place, or has just come: what it is called comes late
    falls: bool, /// for how long one has been falling, by the clock on the wall
    fell: f32, told: Option<String>, slip: Option<(wgpu::Texture, wgpu::BindGroup, wgpu::Buffer, (u32, u32))>, slipped: String }
const INK: [f32; 3] = [0.93, 0.91, 0.86]; const DIM: [f32; 3] = [0.62, 0.60, 0.56]; const WARM: [f32; 3] = [0.96, 0.80, 0.52];
impl Menu {
    pub fn new(g: &Gpu, format: wgpu::TextureFormat) -> Self {
        let m = g.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("glass"), source: wgpu::ShaderSource::Wgsl(GLASS.into()) });
        let layout = g.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None }, wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None }] });
        let pl = g.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipe = g.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some("glass"), layout: Some(&pl), vertex: wgpu::VertexState { module: &m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] }, primitive: Default::default(), depth_stencil: None, multisample: Default::default(), fragment: Some(wgpu::FragmentState { module: &m, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })] }), multiview_mask: None, cache: g.cache() });
        let glass=Glass { pipe, layout, ub:g.zeros(16,wgpu::BufferUsages::UNIFORM) };
        Self::paper(Some(glass),format!("{format:?}").ends_with("Srgb"))
    }
    fn paper(glass:Option<Glass>,srgb:bool)->Self {
        Menu { naming: None, own: false, deck: Deck::new(), page: Page::Shut, scroll: 0.0, mouse: (0.0, 0.0), rows: vec![], face: FontRef::try_from_slice(include_bytes!("../assets/DejaVuSerifCondensed.ttf")).unwrap(), slant: FontRef::try_from_slice(include_bytes!("../assets/DejaVuSerifCondensed-Italic.ttf")).unwrap(), glass, srgb, tex: None, drawn: String::new(), since: 0.0, said: 0.0, word: None, volume: 1.0, place: String::new(), going: false, veil: 1.0, lifted: false, patience: 3.0, dark: 0.0, late: 0.0, wall: std::time::Instant::now(), spots: vec![], spot: 0, now: None, over: None, faint: 0.0, title: None, falls: false, fell: 0.0, told: None, slip: None, slipped: String::new() }
    }
    pub fn is_open(&self) -> bool { self.page != Page::Shut }
    pub fn open(&mut self) { self.root(Screen::Pause); }
    pub fn root(&mut self,p:Screen) { self.deck.root(p); self.page=Page::List; self.dirty(); }
    pub fn dirty(&mut self) { self.rows.clear(); self.drawn.clear(); }
    pub fn editing(&self)->bool { self.page==Page::Spots && self.naming.is_some() || self.page==Page::List && self.deck.editing }
    pub fn input(&mut self,c:winit::keyboard::KeyCode,text:&str,ctrl:bool)->Pick {
        use winit::keyboard::KeyCode::*;
        self.dirty();
        if self.page==Page::List { return self.deck.key(c,text,ctrl); }
        if self.page==Page::Spots { if let Some(t)=&mut self.naming {
            match c {
                Escape|Tab=>self.naming=None, Enter|NumpadEnter=>if !t.trim().is_empty() { return Pick::Named; },
                Backspace=>{ t.pop(); } Delete=>t.clear(),
                KeyV if ctrl=>if let Some(v)=title::clipboard(None) { self.insert(&v); },
                _ if !ctrl=>self.insert(text), _=>{}
            }
            return Pick::None;
        } if self.own && c==Delete { return Pick::Forget(self.spot); } }
        match c {
            Escape|Tab=>self.back(), ArrowUp|KeyW=>self.step(-1), ArrowDown|KeyS=>self.step(1),
            ArrowLeft=>self.step(-20), ArrowRight=>self.step(20),
            Enter|NumpadEnter|Space=>if self.page==Page::Credits { self.back(); } else if self.spot<self.spots.len() { return Pick::Spot(self.spot); },
            _=>{}
        }
        Pick::None
    }
    /// what is typed goes into the line that is being written
    pub fn insert(&mut self,t:&str) { if let Some(n)=&mut self.naming { n.extend(t.chars().filter(|c|!c.is_control())); while n.chars().count()>40 { n.pop(); } } else { self.deck.insert(t); } self.dirty(); }
    pub fn open_spots(&mut self) { self.naming=None;  if self.page==Page::Shut { self.deck.root(Screen::Pause); } self.dirty(); self.page = Page::Spots; self.spot = self.now.unwrap_or(0); }
    /// What stands in the list, which of it is where he jumped last, and what is said over it. fresh: another list than before; else the same one has grown, and the hand stays on what it was on
    pub fn list(&mut self, v: Vec<String>, now: Option<usize>, over: Option<String>, fresh: bool) { self.now = now; self.over = over; if fresh { self.spots = v; self.spot = now.unwrap_or(0); self.drawn.clear(); } else if v != self.spots { let word = |s: &String| s.split("   ").next().unwrap_or("").to_string(); if let Some(k) = self.spots.get(self.spot).map(word) { self.spot = v.iter().position(|q| word(q) == k).unwrap_or(0); } self.spots = v; self.drawn.clear(); } }
    /// a word in the corner for a moment
    pub fn say(&mut self, t: &str) { self.told = Some(t.into()); self.said = 2.5; self.drawn.clear(); }
    /// the place is not even planned: patience for the drawing of it only begins afterwards. After a minute it opens all the same
    pub fn not_yet(&mut self) { if self.late < 60.0 { self.dark = self.dark.min(6.0); } }
    /// nothing is seen yet but the name of the place
    pub fn veiled(&self) -> bool { !self.lifted }
    /// he has jumped somewhere: its name, and the veil until there is something to see
    pub fn leap(&mut self, name: &str) { self.falls = false; self.title = Some(name.into()); self.lifted = false; self.dark = 0.0; self.veil = 1.0; self.since = 0.0; self.page = Page::Shut; self.drawn.clear(); }
    /// what he jumped to last
    pub fn here(&self) -> Option<&str> { self.title.as_deref() }
    pub fn shut(&mut self) { self.page = Page::Shut; }
    /// escape: from the credits back to the list, from the list back into the place
    pub fn back(&mut self) { self.page = if self.page == Page::Credits || self.page == Page::Spots { Page::List } else { Page::Shut }; }
    pub fn credits(&mut self) { self.dirty(); self.page = Page::Credits; self.scroll = 0.0; }
    /// into a place; `falls`: from elsewhere, not only the same place made anew
    pub fn go(&mut self, id: &str, falls: bool) { self.falls = falls; self.fell = 0.0; self.drawn.clear(); self.place = id.into(); self.title = None; self.spots.clear(); self.now = None; self.going = true; self.lifted = false; self.dark = 0.0; self.veil = 1.0; self.since = 0.0; self.page = Page::Shut; }
    /// "Falling" can be read: now the long work may begin that stops the pictures
    pub fn read(&self) -> bool { !self.falls || self.fell > 0.8 }
    pub fn there(&mut self) { self.going = false; self.since = 0.0; }
    pub fn whisper(&mut self, w: Option<(String, String, f32)>) { self.word = w; }
    pub fn volume(&mut self, v: f32) { self.volume = v; self.told = None; self.said = 1.8; }
    /// at the very start nobody has asked how loud it is
    pub fn hush(&mut self) { self.said = 0.0; }
    pub fn wheel(&mut self, d: f32) { if self.page == Page::Credits { self.scroll = (self.scroll - d * 60.0).max(0.0); } else if self.is_open() { self.step(if d > 0.0 { -1 } else { 1 }); } }
    pub fn step(&mut self,d:i32) {
        match self.page {
            Page::Credits=>self.scroll=(self.scroll+d as f32*60.0).max(0.0),
            Page::Spots=>self.spot=(self.spot as i32+d).rem_euclid(self.spots.len().max(1) as i32) as usize,
            Page::List=>self.deck.step(d), _=>{}
        }
    }
    fn hit(&self)->Option<(usize,i32)> {
        let (x,y)=self.mouse;
        self.rows.iter().find(|r|x>r.0 && x<r.2 && y>r.1 && y<r.3).map(|r|(r.4,if x<self.deck.split(r.0,r.2) {-1} else {1}))
    }
    pub fn moved(&mut self,x:f32,y:f32) {
        self.mouse=(x,y);
        if let Some((k,_))=self.hit() {
            if self.page==Page::Spots { self.spot=k; } else if !self.editing() { self.deck.at=k; }
        }
    }
    pub fn click(&mut self)->Pick {
        let hit=self.hit(); self.dirty();
        if self.page==Page::Credits { self.back(); }
        else if self.page==Page::Spots { if self.naming.is_some() { return Pick::None; } if let Some((k,_))=hit { return Pick::Spot(k); } self.back(); }
        else if let Some((k,d))=hit { self.deck.at=k; return self.deck.take(d,false); }
        else { self.deck.editing=false; }
        Pick::None
    }
    pub fn note(&mut self, g: &Gpu, view: &wgpu::TextureView, size: (u32, u32), text: &str) {
        let u = (size.1 as f32 / 900.0).max(0.8); let z = 17.0 * u; let f = self.face.clone(); let n = text.lines().count(); let w = ((text.lines().map(|l| width(&f, l, z)).fold(0.0, f32::max) / 64.0).ceil() * 64.0 + 24.0).min(size.0 as f32) as u32; let h = ((n as f32 * z * 1.4 + 14.0) as u32).min(size.1); if w == 0 || h == 0 { return; }
        let new = self.slip.as_ref().map(|t| t.3 != (w, h)).unwrap_or(true); if new { let t = g.dev.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: if self.srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm }, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, texture_binding_view_dimension: None, view_formats: &[] }); let ub = g.buf(&[1.0f32, 0.0, 0.0, 0.0], wgpu::BufferUsages::UNIFORM); let b = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.glass.as_ref().unwrap().layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&t.create_view(&Default::default())) }, wgpu::BindGroupEntry { binding: 1, resource: ub.as_entire_binding() }] }); self.slip = Some((t, b, ub, (w, h))); }
        if new || self.slipped != text { self.slipped = text.into(); let mut s = Sheet { w: w as usize, h: h as usize, px: vec![0; (w * h * 4) as usize] }; s.wash(0.0, 0.0, w as f32, h as f32, [0.0; 3], |_| 0.72); for (i, l) in text.lines().enumerate() { s.text(&f, l, 10.0, 6.0 + z * (1.0 + 1.4 * i as f32), z, INK, 1.0); } g.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &self.slip.as_ref().unwrap().0, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, &s.px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }); }
        let mut e = g.dev.create_command_encoder(&Default::default()); { let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: None, color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None }); p.set_scissor_rect(0, 0, w, h); p.set_pipeline(&self.glass.as_ref().unwrap().pipe); p.set_bind_group(0, &self.slip.as_ref().unwrap().1, &[]); p.draw(0..3, 0..1); } crate::timeline::send(g, e, "menu");
    }
    fn sheet(&mut self, w: usize, h: usize) -> Sheet {
        let mut s = Sheet { w, h, px: vec![0; w * h * 4] }; let u = (h as f32 / 900.0).min(w as f32 / 1300.0); let (f, i) = (self.face.clone(), self.slant.clone()); self.rows.clear();
        if self.page == Page::Credits {
            s.wash(0.0, 0.0, w as f32, h as f32, [0.012; 3], |_| 0.94); let x = 90.0 * u; let mut y = 110.0 * u - self.scroll * u; for l in include_str!("../refs/credits_screen.txt").lines() { let (head, t) = match l.strip_prefix("# ") { Some(t) => (true, t), None => (false, l) }; let (z, c) = if head { (25.0 * u, WARM) } else { (18.0 * u, INK) }; if head { y += 20.0 * u; } for r in wrapped(&f, t, z, w as f32 - 2.0 * x) { if y > 0.0 && y < h as f32 + 30.0 { s.text(&f, &r, x, y, z, c, 1.0); } y += z * 1.5; } }
            let foot = h as f32 - 54.0 * u; s.wash(0.0, foot, w as f32, h as f32, [0.012; 3], |_| 1.0); s.text(&i, "Wheel or arrow keys to read on. Esc to go back.", x, h as f32 - 20.0 * u, 17.0 * u, DIM, 1.0); return s;
        }
        if self.page == Page::Spots {
            s.wash(0.0, 0.0, w as f32, h as f32, [0.010; 3], |x| 0.88 - 0.30 * x); let x = 90.0 * u; let name = PLACES.iter().find(|p| p.0 == self.place).map(|p| p.1).unwrap_or(""); s.text(&f, name, x, 96.0 * u, 40.0 * u, INK, 1.0); let asked = self.naming.as_ref().map(|t| format!("What is this spot called?   {t}_      Enter keeps it, Esc does not.")); s.text(&i, if let Some(t) = &asked { t.as_str() } else if let Some(o) = &self.over { o.as_str() } else if self.spots.is_empty() { "Still looking for spots worth a visit. A few seconds." } else { "Jump to a spot. While walking, [ and ] take you to the previous and the next one." }, x, 130.0 * u, 20.0 * u, DIM, 1.0);
            let (per, wide) = (20usize, 350.0 * u); let first = (self.spot / per).saturating_sub(3) * per; for (k, t) in self.spots.iter().enumerate().skip(first).take(per * 4) { let (c, l) = ((k - first) / per, k % per); let (px, y) = (x + c as f32 * wide, 185.0 * u + l as f32 * 32.0 * u); let on = k == self.spot; self.rows.push((px - 14.0 * u, y - 23.0 * u, px + wide - 24.0 * u, y + 9.0 * u, k)); if on { s.wash(px - 14.0 * u, y - 23.0 * u, px + wide - 24.0 * u, y + 9.0 * u, WARM, |t| 0.16 * (1.0 - t)); } let mut z = 20.0 * u; while width(&f, t, z) > wide - 44.0 * u && z > 11.0 * u { z -= 1.0; } s.text(&f, &title::fit(&f,t,z,wide-44.0*u,false), px, y, z, if on || self.now == Some(k) { WARM } else { INK }, 1.0); }
            if self.spots.len() > per * 4 { s.text(&i, "Arrow keys or wheel for more", x, h as f32 - 30.0 * u, 17.0 * u, DIM, 1.0); } return s;
        }
        if self.page == Page::List { self.deck.paint(&mut s,&f,&i,u,self.volume,&mut self.rows); return s; }
        let mid = |s: &mut Sheet, f: &FontRef, t: &str, y: f32, z: f32, c: [f32; 3], a: f32| { s.text(f, t, (w as f32 - width(f, t, z)) * 0.5, y, z, c, a); };
        let soft = |s: &mut Sheet, f: &FontRef, t: &str, y: f32, z: f32, c: [f32; 3], a: f32| { let x = (w as f32 - width(f, t, z)) * 0.5; for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5), (1.5, 1.5)] { s.text(f, t, x + dx * u, y + dy * u, z, [0.0; 3], 0.35 * a); } s.text(f, t, x, y, z, c, a); };
        let y = h as f32 * 0.44; let place = PLACES.iter().find(|p| p.0 == self.place);
        if self.falls {
            if !self.lifted || self.since < NAMED { mid(&mut s, &f, "Falling", y, 44.0 * u, INK, 1.0); }
            else if let Some(p) = place {
                // the title stands on whatever rock is there: a shadow without an edge behind it
                let half = (width(&f, p.1, 52.0 * u).max(width(&i, p.2, 24.0 * u)) * 0.5 + 150.0 * u).min(w as f32 * 0.5); let (mx, my, deep) = (w as f32 * 0.5, y + 12.0 * u, 150.0 * u);
                let mut t = my - deep; while t < my + deep { let v = 1.0 - ((t + 1.0 - my) / deep).powi(2); let v = v.max(0.0).powi(2); s.wash(mx - half, t, mx + half, t + 2.0, [0.0; 3], |x| { let q = 1.0 - (x * 2.0 - 1.0).powi(2); 0.62 * v * q * q }); t += 2.0; }
                soft(&mut s, &f, p.1, y, 52.0 * u, INK, 1.0); soft(&mut s, &i, p.2, y + 48.0 * u, 24.0 * u, INK, 0.9); soft(&mut s, &f, "Esc: all places and keys     T: spots in this place     F: torch", h as f32 - 60.0 * u, 17.0 * u, INK, 0.75); }
        } else if self.since < 7.0 { if let Some(p) = place {
            mid(&mut s, &f, p.1, y, 44.0 * u, INK, 1.0); mid(&mut s, &i, self.title.as_deref().unwrap_or(p.2), y + 44.0 * u, 21.0 * u, DIM, 1.0);
            mid(&mut s, &f, "[ and ]: previous and next spot     T: all spots here     Esc: all places and keys", h as f32 - 60.0 * u, 17.0 * u, INK, 0.75);
        } }
        if let Some((a, b, _)) = &self.word { if self.since >= 7.0 || self.lifted && self.since > 3.0 && !self.going { let y = h as f32 * 0.80; let mut mid = |s: &mut Sheet, f: &FontRef, t: &str, y: f32, z: f32, c: [f32; 3], a: f32| { let mut z = z; while width(f, t, z) > w as f32 * 0.8 && z > 8.0 { z *= 0.95; } let x = (w as f32 - width(f, t, z)) * 0.5; s.text(f, t, x + 1.2 * u, y + 1.2 * u, z, [0.0; 3], 0.75 * a); s.text(f, t, x, y, z, c, a); }; if a.is_empty() { mid(&mut s, &i, b, h as f32 - 22.0 * u, 17.0 * u, INK, 0.9); } else { mid(&mut s, &i, a, y, 25.0 * u, INK, 0.92); mid(&mut s, &f, b, y + 27.0 * u, 16.0 * u, DIM, 1.0); mid(&mut s, &i, "E: take it", y + 56.0 * u, 15.0 * u, DIM, 0.85); } } }
        if self.said > 0.0 { let t = if let Some(t) = &self.told { t.clone() } else if self.volume <= 0.0 { "Sound off".to_string() } else { format!("Sound {:.0} %", self.volume * 100.0) }; s.text(&f, &t, w as f32 - width(&f, &t, 20.0 * u) - 40.0 * u, 50.0 * u, 20.0 * u, INK, 0.9); } s
    }
    /// waiting: pieces still being made (the veil lifts when there is something to see)
    pub fn draw(&mut self, g: &Gpu, view: &wgpu::TextureView, size: (u32, u32), dt: f32, waiting: usize, clear: bool) {
        self.since += dt; let real = self.wall.elapsed().as_secs_f32().min(3.0); self.wall = std::time::Instant::now(); self.dark = if self.lifted || self.going { self.late = 0.0; 0.0 } else { self.late += real; self.dark + real }; self.said = (self.said - dt).max(0.0); if !self.going && !self.lifted && self.since > 0.6 && (waiting <= 12 || self.dark > if waiting == NOTHING { 240.0 } else { self.patience }) { self.lifted = true; self.since = if self.falls { 0.0 } else { 1.0 }; if std::env::var("PROF").is_ok() { println!("PROF title: dark for {:.1} s, {waiting} still waiting", self.late); } } if self.falls { self.fell += real; if self.lifted && self.since > GONE { self.falls = false; } } let held = !self.lifted; if held { /* the name stays until there is something to see */ self.since = self.since.min(2.5); self.veil = 1.0; } else { self.veil = (self.veil - dt / 1.2).max(0.0); }
        let show = if self.is_open() || self.said > 0.0 || held && !self.falls { 1.0 } else { let t = self.since; (if !self.falls { (1.0 - (t - 4.5) / 1.8).clamp(0.0, 1.0) } else if held { (self.fell / 0.8).min(1.0) } else if t < NAMED { (1.0 - t).max(0.0) } else { named(t) }).max(self.word.as_ref().map(|w| w.2).unwrap_or(0.0)) }; if show <= 0.0 && self.veil <= 0.0 && self.faint <= 0.0 && !clear { return; }
        let key = format!("{:?} {} {:?} {:?} {} {} {} {} {} {} {}", self.over, self.spot, self.now, size, self.page as u8, self.deck.at, self.scroll, self.place, self.going, self.said > 0.0, (self.volume * 100.0).round()) + if self.falls { if !self.lifted || self.since < NAMED { "f" } else { "n" } } else if self.since < 3.0 { "a" } else if self.since < 7.0 { "c" } else { "b" } + &self.word.as_ref().map(|w| format!("{}|{}", w.0, w.1)).unwrap_or_default(); if key != self.drawn || self.tex.is_none() { self.drawn = key; let s = self.sheet(size.0 as usize, size.1 as usize); if self.tex.as_ref().map(|t| t.2 != size).unwrap_or(true) { let t = g.dev.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: if self.srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm }, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, texture_binding_view_dimension: None, view_formats: &[] }); let b = g.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.glass.as_ref().unwrap().layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&t.create_view(&Default::default())) }, wgpu::BindGroupEntry { binding: 1, resource: self.glass.as_ref().unwrap().ub.as_entire_binding() }] }); self.tex = Some((t, b, size)); }
            g.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &self.tex.as_ref().unwrap().0, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, &s.px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.0 * 4), rows_per_image: None }, wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }); }
        g.queue.write_buffer(&self.glass.as_ref().unwrap().ub, 0, bytemuck::cast_slice(&[show, self.veil, self.faint, if self.falls { self.fell } else { 0.0 }])); let mut e = g.dev.create_command_encoder(&Default::default()); { let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: None, color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(wgpu::Color::BLACK) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None }); p.set_pipeline(&self.glass.as_ref().unwrap().pipe); p.set_bind_group(0, &self.tex.as_ref().unwrap().1, &[]); p.draw(0..3, 0..1); } crate::timeline::send(g, e, "menu");
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn glass_is_sound() { use wgpu::naga::{front::wgsl,valid::*}; let m=wgsl::parse_str(GLASS).unwrap_or_else(|e|panic!("{}",e.emit_to_string(GLASS))); Validator::new(ValidationFlags::all(),Capabilities::all()).validate(&m).unwrap(); }
    /// every place of the game stands in the list and the other way round
    #[test] fn lifts_once() { let step = |lifted: &mut bool, since: &mut f32, waiting: usize| { *since += 0.02; if !*lifted && *since > 0.6 && (waiting <= 12 || *since > 3.0) { *lifted = true; } *lifted }; let (mut l, mut s) = (false, 0.0); let mut seen = false; for i in 0..2000 { let w = if (i / 40) % 2 == 0 { 200 } else { 0 }; let up = step(&mut l, &mut s, w); assert!(!seen || up); seen |= up; } assert!(seen); }
    #[test] fn all_places() { let a: Vec<_> = crate::scenes::all().iter().map(|s| s.id()).filter(|i| !crate::scenes::BENCHES.contains(i)).collect(); let b: Vec<_> = PLACES.iter().map(|p| p.0).collect(); assert_eq!(a, b); }
    #[test] fn pictures() {
        use Screen::*;
        std::fs::create_dir_all("target/pages").unwrap();
        let mut m=Menu::paper(None,true); m.place="library".into();
        m.spots=(0..47).map(|i| format!("Joint maze, dry and tight {i}")).collect(); m.now=Some(3); m.spot=25;
        m.deck.input="The long way home".into(); m.deck.seed=m.deck.chosen(); m.deck.word=m.deck.input.clone();
        for (w,h) in [(1280,720),(3840,2160)] {
            let save=|label:&str,s:Sheet| {
                let rgb:Vec<_>=s.px.chunks_exact(4).flat_map(|p|[p[0],p[1],p[2]]).collect();
                crate::trace::save(&format!("target/pages/{label}-{h}.png"),w as u32,h as u32,&rgb);
            };
            for (label,page) in [("Spots",Page::Spots),("Credits",Page::Credits),("Shut",Page::Shut)] {
                m.page=page; save(label,m.sheet(w,h));
            }
            m.deck.worlds.clear();
            m.root(Title); m.deck.caving=Some(title::Caving::First); save("Caving",m.sheet(w,h));
            m.page=Page::Shut; m.deck.caving=None; m.go("caves",true); save("Falling",m.sheet(w,h)); m.there(); m.lifted=true; m.since=5.0; save("Named",m.sheet(w,h)); m.falls=false; m.lifted=false;
            for (label,p) in [("First",Title),("Pause",Pause),("New",New),("Places",Places),("Keys",Keys),("Worlds",Worlds),("Title",Title),("Picture",Picture)] {
                if p==Worlds {
                    for (k,id) in ["sewers","caves","forest","library"].into_iter().enumerate() {
                        let stand=crate::stay::Stand::eye(glam::Vec3::ZERO,0.0,0.0);
                        m.deck.worlds.push(crate::saves::Point { kit:crate::kit::Kit::start(), auto:false, mode:crate::mode::Mode::Creative, word:String::new(), id:id.into(), seed:1073741823-k as u32,
                            stand, torch:true, when:crate::saves::now()-(k as u64+1)*50000, safe:true, name:String::new(), gone:false });
                    }
                }
                m.root(p); save(label,m.sheet(w,h));
            }
        }
    }
    /// the name comes three seconds after the place, stays long enough to be read twice, and goes
    #[test] fn a_name_comes_late() {
        assert!(named(0.0)==0.0 && named(2.99)==0.0 && named(3.6)>0.4 && named(4.2)>0.999 && named(9.0)>0.999 && named(10.0)<0.5 && named(GONE)==0.0);
        assert!(crate::scenes::all().iter().all(|s| crate::scenes::BENCHES.contains(&s.id()) || PLACES.iter().any(|p| p.0==s.id())));
        let mut m=Menu::paper(None,true); m.go("caves",true); assert!(!m.read() && m.veiled()); m.fell=1.0; assert!(m.read());
        m.go("caves",false); assert!(m.read()); m.go("caves",true); m.leap("The big hall"); assert!(!m.falls && m.here()==Some("The big hall"));
    }
}
