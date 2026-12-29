// A depth-tested optical layer, shared by direct, refracted and mirrored rays.
@group(2) @binding(0) var<storage, read> lips: array<Lip>;
@group(2) @binding(1) var<storage, read> ps: array<Parcel>;
@group(2) @binding(2) var sheetGrain: texture_2d<f32>;
@group(2) @binding(3) var smp: sampler;
struct OpticalLayer {
  @location(0) normalRange: vec4f,
  @location(1) waterLens: vec4f
}
fn waterLens(p: vec3f, n: vec3f, t: f32, bend: f32, air: f32, rough: f32) -> OpticalLayer {
  return OpticalLayer(vec4f(n,t),vec4f(bend,air,rough,torchOn(p)));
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
  let older = id*ROWS+((row+127u)&127u);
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
  let r = select(row,older&127u,e.y>0.0);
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
  let birth = select(p.born,32768u,p.born==0u && r==row && c.born>a.born);
  let w = f32(birth)*speed/60.0;
  o.tu = du/l.ds;
  o.tw = normalize(-p.v+vec3f(1e-5))*max(length(flow)*60.0/(speed*f32(l.stride)),0.1);
  o.p = p.p;
  o.uw = vec2f(l.u,w);
  o.hurt = p.hurt + 0.36*smoothstep(1.3,4.0,span/ds);
  o.h0 = min(0.055, f32(p.ul)*1e-9*ds/(laneWidth(l)*area));
  o.edge = vec2f(select(1.0,0.0,(l.links&3u)!=3u),f32(l.seed&255u));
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
  let cover = sat(0.5 + 0.42 * (log(max(h, 1e-6) / 0.00035) + e) / sqrt(left + 0.01));
  let r = h33(vec3f(i.c.xy, vw.misc.x * 7.0 + s + 0.5));
  if (cover < 0.02 + 0.96 * r.x) {
    discard;
  }
  let hh = min(0.042,h * exp(min(e + 0.5 * left, 3.0)));
  let steep = min(hh, 0.012) * (1.0 + 4.0 * smoothstep(0.1, 0.8, D));
  let sx = clamp(x.y * steep, -2.5, 2.5);
  let sy = clamp(x.z / sw * steep, -2.5, 2.5);
  let side = select(1.0, -1.0, dot(n, d) > 0.0);
  let fine = close*(ridge.yz*vec2f(0.0015,0.003)+curl.yz*vec2f(0.003,0.005));
  n = normalize(n * side - i.tu / su * (0.5 * sx + fine.x) - i.tw / sw * (0.5 * sy + fine.y));
  let air = 0.54*(1.0-exp(-hh*(3.0+65.0*smoothstep(0.26,1.2,D))));
  return waterLens(i.p,n,t,min(0.11,0.012+hh*3.0),air,0.14+0.18*sat(sqrt(left)));
}
// ---- loose water: a parcel is a small cloud of drops, all of one size and as many as its volume makes. Where a drop is bigger than a pixel the drops are seen, one by one; where not, the share of the pixel they cover
struct D { @builtin(position) c: vec4f, @location(0) p: vec3f, @location(1) uv: vec2f, @location(2) @interpolate(flat) ax: vec3f, @location(3) @interpolate(flat) k: vec4f, @location(4) @interpolate(flat) rnd: vec3f }
@vertex fn vs_drop(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> D {
  var o: D;
  o.c = vec4f(2.0, 2.0, 2.0, 1.0);
  let p = ps[id];
  if (p.state < TORN_DROP) {
    return o;
  }
  let r = h33(vec3f(f32(id), f32(p.born), 3.0));
  let e = p.p - vw.eye.xyz;
  let t = length(e);
  let R = 0.012 + min(0.095,0.105*p.age);
  let v = p.v;
  let ax = normalize(v - e * dot(v, e) / (t * t) + 1e-5);
  let sd = normalize(cross(ax, e));
  let size = max(p.diameter, 0.3) * 0.001;
  let blur = length(v - e * dot(v, e) / (t * t)) * 0.002;
  let L = R * (1.25 + 0.15 * length(v));
  let q = QQ[i];
  o.uv = q * vec2f(R, L);
  o.p = p.p + sd * o.uv.x + ax * o.uv.y;
  o.ax = ax;
  // clots and gaps: neighbours on the line, and those born one after another, are thick or thin together; on the whole as much water as before
  let K = ROWS;
  let u = lips[id / K].u;
  let lump = 2.6 * gn(vec3f(u * 1.6, f32(p.born)/60.0 * 5.0, 40.0)) + 2.2 * gn(vec3f(u * 5.0, f32(p.born)/60.0 * 17.0, 50.0));
  o.k = vec4f(size, blur, exp(1.5 * lump - 1.1) * (f32(p.ul)*1e-9) * 1.5 / size / (3.1416 * R * L * 0.30), R / L);
  o.rnd = vec3f(r.xy, R);
  o.c = vw.vp * vec4f(o.p, 1.0);
  return o;
}
@fragment fn fs_drop(i: D) -> OpticalLayer {
  let v = i.p - vw.eye.xyz;
  let t = length(v);
  let e = v / t;
  let px = t * vw.px.z;
  let R = i.rnd.z;
  let q = i.uv * vec2f(1.0, i.k.w) / R;
  let r2 = dot(q, q);
  if (r2 > 1.0) {
    discard;
  }
  let s = i.rnd.xy * 40.0;
  let ragged = sheetGrainAt(i.uv.x + s.x, i.uv.y * 0.45 + s.y, 0.9 / R, 0.9 / R, 1.0).x * 1.5 + sheetGrainAt(i.uv.x + s.x, i.uv.y * 0.35 + s.y, 2.7 / R, 2.7 / R, 2.0).x * 1.1;
  // how much of the picture here is covered: thinner to the rim, in strands and clots inside
  // Intermittent bundles stretched along the projected velocity.
  // The small ridges travel with each cloud, including in a still camera.
  let streak = sheetGrainAt(i.uv.x+s.x,i.uv.y+s.y,154.0,14.0,6.0);
  let ridge = streak.x*smoothstep(0.013,0.003,px);
  let a = i.k.z * exp(2.7*ridge-0.53-3.2 * r2) * (1.0 - r2) * exp(2.4 * ragged - 0.9);
  let size = i.k.x;
  let r = h33(vec3f(i.c.xy, vw.misc.x * 5.0 + i.rnd.x * 900.0));
  var n = -e;
  let sd = normalize(cross(i.ax, e));
  let near = smoothstep(0.9, 0.45, px / size);
  var cover = 1.0 - exp(-a);
  if (near > 0.0) {
    var own = 0.0;
    // three crossing sets of places, each row shifted by chance, each drop with its own size: no rows to be seen
    for (var j = 0; j < 3; j++) {
      let w = (f32(j) - 1.0) * 0.14 + (i.rnd.x - 0.5) * 0.3;
      let x = vec2f(i.uv.x + i.uv.y * w, i.uv.y - i.uv.x * w) + s + f32(j) * 3.7;
      let big = 0.6 + 0.45 * f32(j);
      let g = vec2f(3.2 * size * big, 3.4 * size * big + 1.5 * i.k.y);
      let kx = floor(x.x / g.x);
      let h0 = h33(vec3f(kx, i.rnd.x * 700.0, f32(j)));
      let y = x.y / g.y + h0.x * 17.0;
      let k = vec2f(kx, floor(y));
      let h = h33(vec3f(k, i.rnd.x * 700.0 + f32(j) * 31.0));
      let rad = 0.5 * size * big * (0.6 + 0.8 * h.z * h.z);
      let d = vec2f(x.x - (kx + 0.5) * g.x, (y - k.y - 0.5) * g.y) - (h.xy - 0.5) * max(g - 2.0 * vec2f(rad, rad + 0.5 * i.k.y), vec2f(0.0));
      let m = vec2f(d.x, sign(d.y) * max(abs(d.y) - 0.5 * i.k.y, 0.0)) / rad;
      let in_ = dot(m, m);
      let there = 1.0 - exp(-0.33 * a * g.x * g.y / (3.1416 * rad * rad + 2.0 * rad * i.k.y));
      if (in_ < 1.0 && fract(h.x * 7.0 + h.y * 13.0) < there) {
        own = 1.0;
        n = normalize(sd * m.x + i.ax * m.y - e * sqrt(max(1.0 - in_, 0.0)));
      }
    }
    cover = mix(cover, max(own, sat((a - 2.0) * 0.4)), near);
  }
  if (near < 1.0) {
    n = normalize(mix(normalize(1.3 * (sd * q.x + i.ax * q.y) - e * sqrt(1.0 - r2 * 0.9) + 0.9 * (sd * (sheetGrainAt(i.uv.x + s.x, i.uv.y + s.y, 1.6 / R, 1.6 / R, 4.0).x) + i.ax * sheetGrainAt(i.uv.x + s.x, i.uv.y + s.y, 1.6 / R, 1.6 / R, 5.0).x)), n, near));
  }
  if (cover < 0.01+0.98*r.y) {
    discard;
  }
  let airy = mix(0.29,0.065,near*exp(-a))*(0.65+0.58*sat(a*0.34));
  let tilted = normalize(n+sd*clamp(streak.y*0.002,-0.55,0.55));
  return waterLens(i.p,tilted,t,0.024,airy*clamp(1.0+ridge,0.22,1.7),0.18);
}
