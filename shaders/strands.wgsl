// One thread owns a birth for its whole life, including any secondary splash.
@group(2) @binding(0) var<storage, read> lips: array<Lip>;
@group(2) @binding(1) var<storage, read_write> parcels: array<Parcel>;
@group(2) @binding(2) var<storage, read_write> account: array<atomic<i32>>;
const BOOK = 262144u;
const DT = 1.0 / 60.0;
fn rockAir(x: vec3f) -> f32 {
  var d = 1e3;
  //CAST d = airSoft(x);
  return d;
}
fn rockNormal(x: vec3f) -> vec3f {
  let e = vec2f(0.055, 0.0);
  let a = vec3f(rockAir(x+e.xyy), rockAir(x+e.yxy), rockAir(x+e.yyx));
  let b = vec3f(rockAir(x-e.xyy), rockAir(x-e.yxy), rockAir(x-e.yyx));
  return normalize(select(a-b, vec3f(0,1,0), any(min(a,b) < vec3f(-100))) + vec3f(0,1e-6,0));
}
fn poolCell(c: vec2i, y: f32) -> i32 {
  let b = wvBed(c);
  let k = wvAt(c);
  if (b.w > 0.9 && abs(b.y-y) < 0.42 && wsa[k+DRIFT].z < 0.5 && wsa[k+SILT].z > 0.003) {
    return i32(k);
  }
  return -1;
}
// A narrow stream may occupy only part of the map cell. At its edge
// the nearest supported column can be a few fine cells away.
fn receiver(x: vec3f) -> i32 {
  let c = vec2i(floor(x.xz / WD));
  if (!wvIn(c)) { return -1; }
  for (var r = 0; r <= 4; r++) {
    for (var j = -r; j <= r; j++) {
      for (var i = -r; i <= r; i++) {
        if (max(abs(i),abs(j)) != r) { continue; }
        let k = poolCell(c+vec2i(i,j),x.y);
        if (k >= 0) { return k; }
      }
    }
  }
  return -1;
}
// Counters behind the square: born, received, outside/rock, debited,
// and a deterministic candidate for a small ring.
fn pay(l: Lip, p: Parcel, amount: i32, k0: i32, warm: bool) {
  if (warm || amount == 0) { return; }
  var k = k0;
  if (k < 0 && (l.links & 4u) != 0u) { k = receiver(l.end); }
  if (k < 0) {
    atomicAdd(&account[BOOK+2u], amount);
    return;
  }
  let at = 4u*u32(k);
  let speed = max(0.0,-p.v.y);
  let a = f32(amount);
  let gas = a * min(2.8,0.056*max(0.0,speed*speed-0.36));
  atomicAdd(&account[at],amount);
  atomicAdd(&account[at+1u],i32(round(a*p.v.x*0.1)));
  atomicAdd(&account[at+2u],i32(round(a*p.v.z*0.1)));
  atomicAdd(&account[at+3u],i32(round(gas)));
  if (p.state >= TORN_DROP && speed > 0.7 && length(wsa[k].yz) < 0.28) {
    atomicMax(&account[BOOK+4u], (min(amount,32767)<<16u) | k);
  }
}
fn launchParcel(l: Lip, t: u32, warm: bool) -> Parcel {
  let time = f32(t)*DT;
  let q = l.flux*laneWidth(l)*DT*f32(l.stride)*1e9;
  // Carry fractional microlitres between births instead of biasing a trickle.
  let phase = f32((t/l.stride)&32767u);
  let amount = i32(floor(q)+floor((phase+1.0)*fract(q))-floor(phase*fract(q)));
  let c = vec2i(floor(l.p.xz/WD));
  let b = wvBed(c);
  let k = wvAt(c);
  let source = (l.links & 8u) != 0u && b.w > 0.9 && abs(b.y-l.p.y)<0.21 && wsa[k+DRIFT].z < 0.5;
  if (!warm) {
    atomicAdd(&account[BOOK],amount);
    if (source) { atomicAdd(&account[4u*k],-amount); }
  }
  let seed = f32(l.seed & 4095u);
  let speed = length(l.v);
  let depth = clamp(l.flux/max(speed,0.15),0.002,0.12);
  let s = vec3f(l.u*7.0,time*speed*4.0,seed);
  let eddy = vec3f(gn(s),gn(s+17.0),gn(s+29.0));
  let fine = gn(s*3.7);
  var v = l.v + speed*(0.16*eddy + vec3f(0.0,0.05*fine,0.0));
  var x = l.p;
  // Cross-stream motion is shared by neighbouring births. Small
  // changes of direction at the lip grow into folds further down.
  let side = normalize(cross(l.v,vec3f(0,1,0))+vec3f(1e-5,0,0));
  v += side*(0.20*speed*gn(s*vec3f(1.45,1.8,1.0)+4.6));
  if (l.v.y > -0.01) {
    x.y += depth*(0.58+0.33*eddy.y+0.14*fine);
    if (source) {
      x.y += clamp(wsa[k].x,-0.025,0.06);
      let drift = clamp(wsa[k].yz-l.v.xz,vec2f(-0.45),vec2f(0.45));
      v += vec3f(drift.x,0.0,drift.y)*0.32;
    }
  }
  return Parcel(x,amount,v,FREE,0.0,t,0.0,0.0);
}
fn travelParcel(l: Lip, old: Parcel, warm: bool) -> Parcel {
  var p = old;
  let r = h33(vec3f(l.u*113.0,f32(p.born),f32(l.seed & 4095u)));
  p.age += DT;
  let speed = length(p.v);
  let drag = select(0.009,0.29/max(p.diameter,0.3),p.state >= TORN_DROP);
  p.v /= 1.0+DT*speed*drag;
  p.v.y -= 9.81*DT;
  p.p += DT*p.v;
  let c = vec2i(floor(p.p.xz/WD));
  let k = poolCell(c,l.end.y);
  var top = l.end.y;
  if (k >= 0) { top = wbd[k].y + wsa[k].x; }
  if (p.v.y < 0.0 && p.p.y <= top && p.age > DT && (k >= 0 || (l.links & 4u) != 0u)) {
    let jump = p.state != SPLASH && speed>1.25 && r.z<0.84;
    let thrown = select(0,i32(f32(p.ul)*(0.025+0.065*r.y)),jump);
    pay(l,p,p.ul-thrown,k,warm);
    p.ul = thrown;
    if (thrown > 0) {
      let a = r.x*6.28318;
      p.p.y = top+0.012;
      p.v = min(speed,11.0)*vec3f(cos(a)*0.15,0.09+0.34*r.y*r.y,sin(a)*0.15)+vec3f(p.v.x,0,p.v.z)*0.25;
      p.state = SPLASH;
      p.diameter = 0.4+3.4*r.z;
      p.age = 0.0;
    } else { p.state = 0; }
    return p;
  }
  var d = 1e3;
  if (p.age>0.032 || p.state==SLIDE) { d = rockAir(p.p); }
  if (d > -100.0 && d < 0.024) {
    let n = rockNormal(p.p);
    let vn = min(dot(p.v,n),0.0);
    p.p += n*min(0.18,0.024-d);
    p.v -= vn*n;
    if (vn < -2.65 || p.state >= TORN_DROP) {
      p.v = p.v*0.65 - vn*(n*(0.14+0.27*r.y)+0.31*(r-0.5));
      if (p.state != SPLASH) { p.state = TORN_DROP; }
      p.diameter = 0.52+3.8*r.x;
    } else {
      p.state = SLIDE;
      let h = clamp(l.flux/max(speed,0.2),0.001,0.12);
      p.v /= 1.0+DT*0.07*speed/(8.0*h);
      p.hurt = min(0.58,p.hurt+0.006);
    }
  } else if (p.state == SLIDE) { p.state = FREE; }
  if (p.state == FREE) {
    p.hurt += DT*speed/(6.0*pow(max(l.flux,1e-6),0.32));
    if (p.hurt > 1.42+0.88*r.z) {
      p.state = TORN_DROP;
      p.v += (r-0.5)*min(1.2,speed*0.14);
      p.diameter = 1.25+4.2*r.y*r.y;
    }
  }
  if (p.p.y < l.end.y-0.08 && p.v.y<0.0) {
    pay(l,p,p.ul,k,warm);
    p.ul = 0;
    p.state = 0;
  }
  return p;
}
// Reconstruct independent histories in parallel. No past impacts are
// replayed into an already filled pool.
@compute @workgroup_size(64) fn primeStrands(@builtin(global_invocation_id) g: vec3u) {
  let l = lips[g.x/ROWS];
  let now = u32(wu.rain.y)/2u + 32768u;
  let latest = (now-1u)/l.stride;
  let birth = (latest-((latest-g.x)&127u))*l.stride;
  var p = launchParcel(l,birth%32768u,true);
  for (var i=birth; i<now && p.ul>0; i++) { p = travelParcel(l,p,true); }
  parcels[g.x] = p;
}
@compute @workgroup_size(64) fn flyStrands(@builtin(global_invocation_id) g: vec3u) {
  let l = lips[g.x/ROWS];
  let now = u32(wu.rain.y)/2u;
  var p = parcels[g.x];
  if (now%l.stride==0u && ((now/l.stride)&127u)==(g.x&127u)) {
    if (p.ul>0) { pay(l,p,p.ul,receiver(p.p),false); }
    p = launchParcel(l,now,false);
  }
  if (p.ul>0) { p = travelParcel(l,p,false); }
  parcels[g.x] = p;
}
@compute @workgroup_size(8,8) fn receiveStrands(@builtin(global_invocation_id) g: vec3u) {
  let k = g.x+g.y*256u;
  if (k==0u) {
    let hit = atomicExchange(&account[BOOK+4u],0);
    if (hit>0) {
      let id = hit & 65535;
      let c = cellOf(vec3u(u32(id)&255u,u32(id)>>8u,0u));
      let slot = 327680u + ((u32(wu.rain.y)/2u)&7u)*2u;
      wsa[slot] = vec4f((vec2f(c)+0.5)*WD,wu.at.z,0.013);
      wsa[slot+1u] = vec4f(wbd[id].y);
    }
  }
  let at = 4u*k;
  let ul = atomicExchange(&account[at],0);
  let mx = atomicExchange(&account[at+1u],0);
  let mz = atomicExchange(&account[at+2u],0);
  let gas = atomicExchange(&account[at+3u],0);
  if (ul==0 && mx==0 && mz==0 && gas==0) { return; }
  let scale = 1e-9/(WD*WD);
  var m = wsa[k+SILT];
  var a = wsa[k];
  let dh = max(-m.z,f32(ul)*scale);
  let depth = m.z+dh;
  let push = vec2f(f32(mx),f32(mz))*(10.0*scale);
  let v = (m.z*a.yz+push)/max(depth,0.006);
  let air = airOf(a.w)+f32(gas)*scale*vec2f(0.64,0.36);
  wsa[k] = vec4f(a.x+dh,select(a.yz,clamp(v,vec2f(-3.5),vec2f(3.5)),ul>0),airWord(air));
  m.z = depth;
  wsa[k+SILT] = m;
  atomicAdd(&account[BOOK+1u],max(ul,0));
  atomicAdd(&account[BOOK+3u],max(-ul,0));
}
