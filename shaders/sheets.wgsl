// A depth-tested optical layer, shared by direct, refracted and mirrored rays.
@group(2) @binding(0) var<storage, read> lips: array<Lip>;
@group(2) @binding(1) var<storage, read> ps: array<Parcel>;
@group(2) @binding(2) var sheetGrain: texture_2d<f32>;
@group(2) @binding(3) var smp: sampler;
struct OpticalLayer {
  @location(0) normalRange: vec4f,
  @location(1) waterLens: vec4f
}
// The nearest joined sheet writes depth. In front of it, drops add
// optical depths and their first moments, independent of draw order.
fn waterLens(p: vec3f, n: vec3f, t: f32, bend: f32, air: f32, tau: f32) -> OpticalLayer {
  return OpticalLayer(vec4f(n,t)*tau,vec4f(1.0,air,bend,torchOn(p))*tau);
}
struct SheetVertex {
  @builtin(position) c: vec4f,
  @location(0) p: vec3f,
  @location(1) uw: vec2f,
  @location(2) tu: vec3f,
  @location(3) tw: vec3f,
  @location(4) hurt: f32,
  @location(5) h0: f32,
  @location(6) edge: vec2f
}
fn joined(a: Parcel,b: Parcel) -> bool {
  return abs(a.state)==1 && abs(b.state)==1 && abs(a.age-b.age)<0.05 && distance(a.p,b.p)<0.55;
}
@vertex fn vs_sheet(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> SheetVertex {
  var o: SheetVertex;
  o.c = vec4f(2,2,2,1);
  let row = i/6u;
  let k = id*ROWS+row;
  if ((lips[id].links&2u)==0u || abs(ps[k].state)!=1) { return o; }
  let older = id*ROWS+((row+ROWS-1u)&(ROWS-1u));
  let a = ps[k];
  if (!joined(a,ps[k+ROWS]) || !joined(a,ps[older]) || !joined(ps[k+ROWS],ps[older+ROWS])) {return o;}
  // A fold can spread neighbouring lanes or pull two births apart.
  // Use the true area of both triangles, even where the flow stalls.
  let b = ps[k+ROWS];
  let c = ps[older];
  let d = ps[older+ROWS];
  let span = max(distance(a.p,b.p),distance(c.p,d.p));
  let area = 0.5*(length(cross(b.p-a.p,c.p-a.p))+length(cross(c.p-d.p,b.p-d.p)));
  let ds = lips[id].ds;
  let along = max(distance(a.p,c.p),distance(b.p,d.p));
  let expected = max(length(a.v),length(b.v))*f32(lips[id].stride)/60.0;
  if (span>4.5*ds || along>0.045+1.8*expected || area<1e-8) { return o; }
  let e = QQ[i%6u];
  let ss = id+u32(e.x>0.0);
  let r = select(row,older&(ROWS-1u),e.y>0.0);
  let idx0 = ss*ROWS+r;
  let p = ps[idx0];
  let l = lips[ss];
  var du = ps[k+ROWS].p-a.p;
  if ((l.links&3u)==3u && joined(p,ps[idx0-ROWS]) && joined(p,ps[idx0+ROWS])) {
    du = (ps[idx0+ROWS].p-ps[idx0-ROWS].p)*0.5;
  }
  let speed = max(length(l.v),0.25);
  let flow = (a.p+b.p-c.p-d.p)*0.5;
  // Keep one continuous texture coordinate across the clock wrap.
  let birth = select(birthOf(p),32768u,birthOf(p)==0u && r==row && birthOf(c)>birthOf(a));
  let w = f32(birth)*speed/60.0;
  o.tu = du/l.ds;
  o.tw = normalize(-p.v+vec3f(1e-5))*max(length(flow)*60.0/(speed*f32(l.stride)),0.1);
  o.p = p.p;
  o.uw = vec2f(l.u,w);
  o.hurt = p.hurt + 0.36*smoothstep(1.3,4.0,span/ds);
  o.h0 = min(0.055, f32(p.ul)*1e-9*ds/(laneWidth(l)*area));
  o.edge = vec2f(select(1.0,0.0,(l.links&3u)!=3u),f32(l.seed&255u));
  // A small leap meets moving water at both ends. Let the same bed
  // show through at the join, even if a thick fold crosses a cell.
  if ((l.links&16u)!=0u) {
    let start = smoothstep(0.0,0.074,p.age);
    let end = smoothstep(-0.01,0.098,p.p.y-l.end.y);
    o.edge.x *= start*end;
  }
  o.c = vw.vp*vec4f(o.p,1);
  return o;
}
// Noise from a store (512 x 512, 32 cells across, repeating): value and slope in one look. It keeps its size in space while the water it is painted on is drawn out: finer and finer of its own scales take over. x: value, yz: slope for each metre along the line and for each metre of water gone by
fn sheetGrainAt(u: f32, w: f32, fu: f32, fw: f32, s: f32) -> vec3f {
  let q = vec2f(u * fu, w * fw) + vec2f(0.37, 0.71) * s * 7.3;
  let v = textureSampleLevel(sheetGrain, smp, q / 32.0, 0.0);
  return vec3f(v.x, v.y * fu, v.z * fw);
}
fn torn(u: f32, w: f32, size: f32, lng: f32, stretch: f32, s: f32) -> vec3f {
  let l = log2(max(stretch / lng, 0.02));
  let k = floor(l);
  let m = smoothstep(0.2, 0.8, l - k);
  return mix(sheetGrainAt(u, w, 1.0 / size, exp2(k) / size, s), sheetGrainAt(u, w, 1.0 / size, exp2(k + 1.0) / size, s + 3.0), m) / sqrt(m * m + (1.0 - m) * (1.0 - m));
}
@fragment fn fs_sheet(i: SheetVertex) -> OpticalLayer {
  let v = i.p-vw.eye.xyz;
  let t = length(v);
  let d = v/t;
  let su = max(length(i.tu),0.05);
  let sw = max(length(i.tw),0.05);
  let nn = cross(i.tu,i.tw);
  let area = max(length(nn),0.045);
  var n = nn/area;
  let px = t*vw.px.z;
  let D = i.hurt;
  let s = i.edge.y;
  // A thin edge rolls up in moving folds. Vary the taper in material
  // space so the boundary cannot read as the outline of a quad.
  let curl = sheetGrainAt(i.uw.x,i.uw.y,31.0,9.0,s+13.0);
  let rim = sat(i.edge.x + (1.0-i.edge.x)*clamp(0.63*curl.x-0.26,-0.95,0.0));
  let h = i.h0*rim*rim;
  let c1 = 0.31 + 0.9 * sat(D / 0.8);
  let c2 = 0.23 + 1.0 * smoothstep(0.15, 0.9, D);
  let c3 = 0.27 + 1.18 * smoothstep(0.18, 1.2, D);
  let k1 = smoothstep(0.7, 0.3, px / 0.22);
  let k2 = smoothstep(0.7, 0.3, px / 0.055);
  let k3 = smoothstep(0.7, 0.3, px / 0.020);
  let u = i.uw.x;
  let w = i.uw.y;
  var x = c1 * k1 * 3.0 * torn(u, w, 0.22, mix(2.2, 3.0, sat(D)), sw, s);
  if (k2 > 0.0) {
    x += c2 * k2 * 3.0 * torn(u, w, 0.055, mix(1.2, 3.6, smoothstep(0.1, 0.5, D)) * mix(1.0, 0.45, smoothstep(0.6, 1.4, D)), sw, s + 5.0);
  }
  if (k3 > 0.0) {
    x += c3 * k3 * 3.0 * torn(u, w, 0.020, mix(1.0, 2.2, smoothstep(0.2, 0.6, D)) * mix(1.0, 0.6, smoothstep(0.7, 1.4, D)), sw, s + 8.0);
  }
  let all = c1 * c1 + c2 * c2 + c3 * c3;
  let left = c1 * c1 * (1.0 - k1 * k1) + c2 * c2 * (1.0 - k2 * k2) + c3 * c3 * (1.0 - k3 * k3);
  // Capillary ridges inherited from the lip stretch with the flow.
  let close = smoothstep(0.010,0.002,px);
  let ridge = sheetGrainAt(u+0.004*curl.x,w,164.0,24.0,s+7.5);
  let e = x.x - 0.5 * all + close*(1.35*ridge.x-0.10);
  let cover = smoothstep(0.0,0.52,rim)*sat(0.5 + 0.42 * (log(max(h, 1e-6) / 0.00035) + e) / sqrt(left + 0.01));
  if (cover < 0.025) {
    discard;
  }
  let hh = min(0.042,h * exp(min(e + 0.5 * left, 3.0)));
  let steep = min(hh, 0.012) * (1.0 + 4.0 * smoothstep(0.1, 0.8, D));
  let sx = clamp(x.y * steep, -2.5, 2.5);
  let sy = clamp(x.z / sw * steep, -2.5, 2.5);
  let side = select(1.0, -1.0, dot(n, d) > 0.0);
  let fine = close*(ridge.yz*vec2f(0.0015,0.003)+curl.yz*vec2f(0.003,0.005));
  n = normalize(n * side - i.tu / su * (0.5 * sx + fine.x) - i.tw / sw * (0.5 * sy + fine.y));
  // A fold can be very thin just as it starts to tear.
  let damage = smoothstep(0.35,1.35,D);
  let air = 0.32*(1.0-exp(-hh*(1.0+68.0*damage)))+0.115*damage;
  return waterLens(i.p,n,t,min(0.073,0.007+hh*2.7),air,3.2*cover);
}
// A moving drop exposes a strip one diameter wide. Project the velocity
// onto the image plane before expanding the footprint by half a shutter.
struct D {
  @builtin(position) c: vec4f,
  @location(0) p: vec3f,
  @location(1) uv: vec2f,
  @location(2) @interpolate(flat) ax: vec3f,
  @location(3) @interpolate(flat) k: vec4f,
  @location(4) @interpolate(flat) rnd: vec3f,
  @location(5) @interpolate(flat) gas: f32,
  @location(6) @interpolate(flat) range: f32,
  @location(7) @interpolate(flat) state: i32
}
@vertex fn vs_drop(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> D {
  var o: D;
  o.c = vec4f(2.0,2.0,2.0,1.0);
  let p = ps[id];
  if (p.ul<=0) {return o;}
  let contact = p.state==SLIDE;
  let l = lips[id/ROWS];
  // At a narrow mouth the last lane can have no sheet on either
  // side. Draw that free segment with its own cross section.
  let thread = p.state==FREE;
  if (thread) {
    if ((l.links&1u)!=0u && joined(p,ps[id-ROWS]) && distance(p.p,ps[id-ROWS].p)<=4.5*l.ds) {return o;}
    if ((l.links&2u)!=0u && joined(p,ps[id+ROWS]) && distance(p.p,ps[id+ROWS].p)<=4.5*l.ds) {return o;}
  }
  let r = h33(vec3f(l.u*120.0,f32(birthOf(p)),f32(l.seed&4095u)));
  let e = p.p-vw.eye.xyz;
  let t = max(length(e),0.001);
  let v = p.v - e*dot(p.v,e)/(t*t);
  let ax = normalize(v + 0.0001*vw.up.xyz);
  let sd = normalize(cross(ax,e));
  let size = select(max(p.diameter,0.35)*0.001,0.003,contact);
  let halfBlur = length(v)/120.0;
  let volume = f32(p.ul)*1e-9;
  let px = max(t*vw.px.z,0.0002);
  var R = 0.014+min(0.048,0.062*p.age);
  var L = halfBlur+1.18*R;
  if (contact) {
    R = clamp(l.ds*1.18,0.009,0.053);
    L = halfBlur+1.8*R;
  }
  if (p.state==SPLASH) {
    // Each slot carries a family of beads. Keep the same three
    // samples for the life of the splash, even as the eye moves.
    let spread = 0.005+min(0.024,p.age*0.117);
    R = spread+size+px;
    L = halfBlur+R;
    o.k = vec4f(size,halfBlur,volume/(0.5236*size*size*size),spread);
    o.gas = 0.14;
  } else if (thread) {
    let radius = min(0.5*l.ds,sqrt(volume*60.0/(3.14159*max(length(p.v),0.25)*f32(l.stride))));
    R = radius+px;
    L = halfBlur*f32(l.stride)+R;
    o.k = vec4f(radius,L-R,0.0,L);
    o.gas = 0.15*sat(p.hurt);
  } else {
    let lump = gn(vec3f(l.u*4.6,f32(birthOf(p))*0.165,41.2));
    let tau = volume*1.5/(size*3.14159*R*L)*exp(2.8*lump-0.48);
    o.k = vec4f(size,halfBlur,tau,L);
    // Even a slow runnel has water-air interfaces once it parts.
    // The speed at impact alone misses a short fall from a mouth.
    o.gas = select(0.124+0.095*smoothstep(3.0,10.0,length(p.v)),-0.08,contact);
  }
  o.uv = QQ[i]*vec2f(R,L);
  o.p = p.p+sd*o.uv.x+ax*o.uv.y;
  o.ax = ax;
  o.range = t;
  o.state = p.state;
  o.rnd = vec3f(r.xy,R);
  o.c = vw.vp*vec4f(o.p,1);
  return o;
}
@fragment fn fs_drop(i: D) -> OpticalLayer {
  let v = i.p-vw.eye.xyz;
  let t = length(v);
  let e = v/t;
  // Varying the pitch across one footprint turns straight streaks
  // into concentric arcs. Filter at the centre, in material space.
  let px = max(i.range*vw.px.z,0.0002);
  let R = i.rnd.z;
  let sd = normalize(cross(i.ax,e));
  if (i.state==SPLASH) {
    let spread = i.k.w;
    var cover = 0.0;
    var slope = 0.0;
    for (var j=0; j<3; j++) {
      let h = h33(vec3f(i.rnd.xy*373.0,f32(j)+8.0));
      // The companions have a fixed spread in world space. Only
      // their projection changes when the eye goes round the pool.
      let offset = (h-0.5)*1.07;
      let delta = select(vec2f(dot(offset,sd),dot(offset,i.ax)),vec2f(0.0),j==0);
      let z = i.uv-spread*delta;
      // Distance to a finite exposure segment, including the round
      // ends at the top of the arc where projected speed vanishes.
      let path = vec2f(0.0,i.k.y)+delta*0.000975;
      let u = clamp(dot(z,path)/max(dot(path,path),1e-10),-1.0,1.0);
      let d = z-path*u;
      let radius = i.k.x*select(0.12+0.23*h.z,0.46,j==0);
      let width = radius+0.78*px;
      let profile = sat(1.0-dot(d,d)/(width*width));
      let glint = select(0.04+0.58*h.z*h.z,0.56+0.44*h.z,j==0);
      let w = profile*profile*radius/width*glint*(1.0-0.88*u*u);
      cover += w;
      slope += w*(d.x/width+0.5-h.z);
    }
    let tau = cover*min(1.25,i.k.z*0.16*i.k.x/(i.k.x+i.k.y));
    if (tau<0.004) {discard;}
    let n = normalize(-e+sd*(1.8*slope/cover));
    return waterLens(i.p,n,t,0.016,i.gas,tau);
  }
  if (i.state==FREE) {
    let z = i.uv-vec2f(0.0,clamp(i.uv.y,-i.k.y,i.k.y));
    let tau = 2.8*(i.k.x/R)*(1.0-smoothstep(i.k.x-0.8*px,R,length(z)));
    if (tau<0.004) {discard;}
    let n = normalize(-e+2.2*(sd*z.x+i.ax*z.y)/R);
    return waterLens(i.p,n,t,0.028,i.gas,tau);
  }
  let q = i.uv/vec2f(R,i.k.w);
  let r2 = dot(q,q);
  if (r2>=1.0) {discard;}
  let rad = 0.5*i.k.x;
  let reach = i.k.y;
  let s = i.rnd.xy*25.0;
  let fold = sheetGrainAt(i.uv.x+s.x*R,i.uv.y+s.y*i.k.w,2.6/R,1.65/i.k.w,2.0);
  // A cross section integrated over the pixel footprint. Stretch the
  // fine structure along the shutter, right down to a single streak.
  let band = max(1.60*rad,0.0006);
  let ridges = sheetGrainAt(i.uv.x+s.x*band,i.uv.y+s.y*max(band,reach),0.55/band,1.32/max(band,reach),6.0);
  let detail = smoothstep(0.055,0.54,rad/px);
  let streak = exp(2.45*fold.x-0.47+detail*(3.1*ridges.x-0.50));
  let body = i.k.z*3.6*exp(-2.0*r2)*(1.0-r2)*streak;
  var tau = body;
  var slope = vec2f(fold.y*R,fold.z*i.k.w)*0.49;
  slope.x += ridges.y*band*detail*1.9;
  if (detail>0.0 && i.state==TORN_DROP) {
    let cell = vec2f(5.5*band,2.5*reach+6.0*band);
    let xy = i.uv/cell+s;
    let shift = h33(vec3f(floor(xy.x),s));
    let uv = vec2f(xy.x,xy.y+shift.x);
    let h = h33(vec3f(floor(uv),s.x*71.0));
    let dr = rad*(0.55+0.9*h.x*h.x);
    let z = (fract(uv)-0.5)*cell - (h.yz-0.5)*vec2f(2.8*band,2.0*band);
    let width = 0.84*dr+0.85*px;
    let share = dr/width*exp(-1.8*pow(abs(z.x)/width,2.0));
    let trail = share*(1.0-smoothstep(0.41*reach,reach+width,abs(z.y)));
    let resolved = trail*min(1.0,cell.x*cell.y*i.k.z/(4.0*dr*(reach+dr)));
    let sparse = min(1.0,0.055+0.11*i.k.z);
    tau = mix(body,body*sparse+resolved*(1.0-r2)*1.6,detail);
    slope.x += trail*z.x/width;
  }
  if (tau<0.003) {discard;}
  let n = normalize(-e+sd*slope.x+i.ax*slope.y);
  let air = select(i.gas*clamp(0.81+1.52*detail*ridges.x+0.84*fold.x,0.04,1.8),i.gas,i.state==SLIDE);
  // The air grid knows the smoothed wall. Include the film on top
  // of the finer relief when the eye is nearly tangent to it.
  let visible = select(t,max(0.01,t-0.039),i.state==SLIDE);
  return waterLens(i.p,n,visible,0.048,air,min(tau,3.8));
}
