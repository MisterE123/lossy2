// One thread owns a birth for its whole life, including any secondary splash.
@group(2) @binding(0) var<storage, read> lips: array<Lip>;
@group(2) @binding(1) var<storage, read_write> parcels: array<Parcel>;
@group(2) @binding(2) var<storage, read_write> account: array<atomic<i32>>;
const BOOK = 458752u;
const DT = 1.0 / 60.0;
// Sixteen stamps in the spare book words. A clean group of sixteen
// pages has no transfers to consume. A clock wrap only adds a scan.
fn transferStamp(k:u32) -> u32 { return BOOK+16u+(k>>12u); }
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
  let b = bedNear(c,y);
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
  if (wu.org.w!=2 && !wvIn(c)) { return -1; }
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
// Microlitres and momentum in uL m/s. Subtract the entire outgoing
// parcel before rounding. Split by cumulative shares so all integers sum.
fn settle(l: Lip, p: Parcel, rebound: Parcel, k0: i32, warm: bool) {
  let amount = p.ul-rebound.ul;
  if (warm || amount == 0) { return; }
  var k = k0;
  if (k < 0 && l.fromSheet<0) { k = receiver(p.p); }
  if (k < 0 && (l.links & 4u) != 0u) { k = receiver(l.end); }
  if (k < 0) {
    atomicAdd(&account[BOOK+2u], amount);
    return;
  }
  atomicAdd(&account[BOOK+7u],amount);
  let v = f32(p.ul)*p.v - f32(rebound.ul)*rebound.v;
  let energy = 0.5*(f32(p.ul)*dot(p.v,p.v)-f32(rebound.ul)*dot(rebound.v,rebound.v));
  // A submerged outlet can point up as well as down. Its vertical
  // momentum lifts the surface through the same signed pressure.
  let submerged = l.fromSheet>=0 && p.age==0.0;
  let down = select(max(-v.y,0.0),-v.y,submerged);
  let speed = select(max(-p.v.y,0.0),abs(p.v.y),submerged);
  let diameter = select(sqrt(1.27324*l.flux*laneWidth(l)/max(speed,0.1)),p.diameter*0.001,p.state>=TORN_DROP);
  let reach = select(min(8.0,diameter*speed/0.32),max(0.,wbd[k].y-p.p.y),submerged);
  let air = f32(amount)*gasRatio(p);
  let c = flowPosition(u32(k));
  let f = clamp(p.p.xz/WD-vec2f(c)-0.5,vec2f(-0.5),vec2f(0.5));
  let ticket = vec4f(f32(amount),v.x,v.z,down);
  var paid = vec4i(0);
  var share = 0.0;
  for (var i=0; i<9; i++) {
    // Keep the centre until last. It takes any share falling on a bank.
    let j = select(i+select(0,1,i>=4),4,i==8);
    let offset = vec2i(j%3-1,j/3-1);
    var id = k;
    if (i<8) {
      id = poolCell(c+offset,wbd[k].y);
      if (id<0 || abs(wbd[id].y-wbd[k].y)>0.08) {continue;}
    }
    let x = abs(vec2f(offset)-f);
    let w = select(0.5*(1.5-x)*(1.5-x),0.75-x*x,x<vec2f(0.5));
    let next = select(share+w.x*w.y,1.0,i==8);
    let total = vec4i(round(ticket*next));
    let a = total-paid;
    atomicStore(&account[transferStamp(u32(id))],i32(wu.rain.y));
    let at = 7u*u32(id);
    atomicAdd(&account[at],a.x);
    atomicAdd(&account[at+1u],a.y);
    atomicAdd(&account[at+2u],a.z);
    atomicAdd(&account[at+3u],a.w);
    atomicAdd(&account[at+4u],i32(round(energy*(next-share)*0.1)));
    atomicAdd(&account[at+5u],i32(round(abs(down)*reach*(next-share))));
    atomicAdd(&account[at+6u],i32(round(air*next))-i32(round(air*share)));
    paid = total;
    share = next;
  }
}
fn pay(l: Lip,p: Parcel,k: i32,warm: bool) {
  var empty: Parcel;
  settle(l,p,empty,k,warm);
}
// One reservation for a falling lip or a pump. All lanes drawing
// from the same column compete for the same integer microlitres.
fn withdraw(k:u32, amount:i32, h:f32, cargo:u32) -> i32 {
  atomicStore(&account[transferStamp(k)],i32(wu.rain.y));
  let at=7u*k;
  let old=atomicSub(&account[at],amount);
  let take=clamp(i32(floor(h*WD*WD*1e9))+old,0,amount);
  atomicAdd(&account[at],amount-take);
  let v=wsa[k].yz;
  let mv=vec2i(round(v*f32(take)));
  atomicSub(&account[at+1u],mv.x);
  atomicSub(&account[at+2u],mv.y);
  atomicSub(&account[at+4u],i32(round(0.05*f32(take)*dot(v,v))));
  atomicSub(&account[at+6u],i32(round(f32(take)*f32(cargo)/65535.0)));
  atomicAdd(&account[BOOK+3u],take);
  atomicAdd(&account[BOOK+1u],take);
  return take;
}
// Weight the actual submerged openings of the grille. Round cumulative
// shares so a hundred cells do not round away a small discharge.
fn pumpDraw(l:Lip, wanted:i32) -> vec2i {
  let radius=max(l.reach,0.8*WD);
  let centre=vec2i(floor(l.intake.xz/WD));
  let span=i32(ceil(radius/WD));
  var weight=0.0;
  var taken=vec2i(0);
  for (var passNo=0;passNo<2;passNo++) {
    var sum=0.0;
    var paid=0;
    for (var z=-span;z<=span;z++) {for(var x=-span;x<=span;x++) {
      let c=centre+vec2i(x,z);
      let r=((vec2f(c)+0.5)*WD-l.intake.xz)/radius;
      let share=max(0.0,1.0-dot(r,r));
      if (share<=0.) {continue;}
      waterQuery(c,l.intake.y,l.fromSheet);
      let b=wvBed(c);
      if (b.w<0.9 || b.x>l.intake.y) {continue;}
      let k=wvAt(c);
      let h=wsa[k+SILT].z;
      if (h<=FILM || b.x+h<=l.intake.y) {continue;}
      sum+=share;
      if (passNo==0) {continue;}
      let total=i32(round(f32(wanted)*(sum/weight)));
      let bubbles=airOf(wsa[k].w);
      let cargo=u32(round(sat((bubbles.x+bubbles.y)/h)*65535.0));
      let debit=withdraw(k,total-paid,h,cargo);
      taken+=vec2i(debit,i32(round(f32(debit)*f32(cargo)/65535.0)));
      paid=total;
    }}
    if (sum==0.) {break;}
    weight=sum;
  }
  return taken;
}
fn launchParcel(l: Lip, t: u32, warm: bool) -> Parcel {
  let time = f32(t)*DT;
  let q = l.flux*laneWidth(l)*DT*f32(l.stride)*1e9;
  // Carry fractional microlitres between births instead of biasing a trickle.
  let phase = f32((t/l.stride)&32767u);
  var amount = i32(floor(q)+floor((phase+1.0)*fract(q))-floor(phase*fract(q)));
  let c = vec2i(floor(l.p.xz/WD));
  let b = bedNear(c,l.p.y);
  let k = wvAt(c);
  let source = (l.links & 8u) != 0u && b.w > 0.9 && abs(b.y-l.p.y)<0.21 && wsa[k+DRIFT].z < 0.5;
  if ((l.links&16u)!=0u) {
    let along = normalize(l.v.xz);
    let up = wvBed(vec2i(floor(l.p.xz/WD-along*1.5)));
    let next = wvBed(vec2i(floor(l.p.xz/WD+along*1.5)));
    let flight = 1.5*WD / max(dot(wsa[k].yz,along),0.1);
    if (!source || min(up.w,next.w)<0.9 || b.x-next.x <= max(up.x-b.x,0.0)
        + max(wsa[k+SILT].z,0.025) + 4.905*flight*flight) {var empty: Parcel; return empty;}
  }
  var cargo = 0u;
  if (l.fromSheet>=0) {
    var empty: Parcel;
    // Never pre-fill history from a closed tank. Do not start a transfer
    // until both ends are resident. A dry intake cannot emit water.
    if (warm || amount<=0) {return empty;}
    let sink=receiver(l.end);
    if (sink<0) {return empty;}
    let draw=pumpDraw(l,amount);
    if (draw.x<=0) {return empty;}
    amount=draw.x;
    cargo=u32(round(65535.0*f32(draw.y)/f32(amount)));
    if (b.w>0.9 && b.x<=l.p.y && b.y+wsa[k].x>=l.p.y && wsa[k+SILT].z>FILM) {
      let jet=Parcel(l.p,amount,l.v,FREE,0.,t|(cargo<<16u),0.,0.);
      atomicAdd(&account[BOOK],amount);
      pay(l,jet,i32(k),false);
      return empty;
    }
  }
  if (source) {
    let h = wsa[k+SILT].z;
    let air = airOf(wsa[k].w);
    cargo = u32(round(sat((air.x+air.y)/max(h,FILM))*65535.0));
    if (!warm) {
      amount=withdraw(k,amount,h,cargo);
    }
  }
  if (!warm) {atomicAdd(&account[BOOK],amount);}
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
      x.y += clamp(wsa[k].x,-0.016,0.036);
      let drift = clamp(wsa[k].yz-l.v.xz,vec2f(-0.45),vec2f(0.45));
      v += vec3f(drift.x,0.0,drift.y)*0.32;
    }
  }
  // A step leaves with exactly the current debited from the column.
  // At a supplied opening the map sets the available head. Eddies
  // can turn this velocity but cannot increase its kinetic energy.
  v *= min(1.0,speed/max(length(v),1e-6));
  if ((l.links&16u)!=0u) {
    v=vec3f(wsa[k].y,0.0,wsa[k].z);
    x.y=b.y+wsa[k].x;
  }
  let shear = 0.39*min(2.5,speed/sqrt(9.81*depth));
  return Parcel(x,amount,v,FREE,select(0.0,shear,(l.links&16u)!=0u),t|(cargo<<16u),0.0,0.0);
}
fn travelParcel(l: Lip, old: Parcel, warm: bool) -> Parcel {
  var p = old;
  let r = h33(vec3f(l.u*113.0,f32(birthOf(p)),f32(l.seed & 4095u)));
  p.age += DT;
  let speed = length(p.v);
  let drag = select(0.009,0.29/max(p.diameter,0.3),p.state >= TORN_DROP);
  p.v /= 1.0+DT*speed*drag;
  p.v.y -= 9.81*DT;
  let previous = p.p;
  p.p += DT*p.v;
  let c = vec2i(floor(p.p.xz/WD));
  // The surveyed end can be a shelf on a different storey. In the
  // live square only the swept crossing of actual water ends a flight.
  let wet = (l.links&4u)!=0u;
  let cascade = (l.links&16u)!=0u;
  var k = poolCell(c,p.p.y);
  if (k>=0 && l.fromSheet<0 && ((wbd[k].y>=l.p.y-0.04 && p.state!=SPLASH) ||
      (cascade && (wbd[k].y>l.p.y-0.024 || distance(p.p.xz,l.p.xz)<0.09)))) {k=-1;}
  var top=l.end.y;
  if (k>=0) {top=wbd[k].y+wsa[k].x;}
  let crossed=k>=0 && (previous.y>=top || p.p.y>=wbd[k].x-0.08);
  if (p.v.y<0.0 && p.p.y<=top && p.age>DT && (crossed || (!wvIn(c) && wet && l.fromSheet<0))) {
    let fraction=clamp((previous.y-top)/max(0.0001,previous.y-p.p.y),0.0,1.0);
    p.p=mix(previous,p.p,fraction);
    let jump = p.state != SPLASH && speed>1.25 && r.z<0.84;
    let thrown = select(0,i32(f32(p.ul)*(0.025+0.065*r.y)),jump);
    let incident = p;
    p.ul = thrown;
    if (thrown > 0) {
      let a = r.x*6.28318;
      // Start on the rising side of the cavity. The footprint used
      // for the receipt extends 1.5 cells past its centre.
      let wave=waveOn(p.p.xz,top,-1);
      let outward=normalize(wave.g+0.14*vec2f(cos(a),sin(a)));
      let rim=p.p.xz+outward*min(1.5*WD,0.012*speed);
      let edge=poolCell(vec2i(floor(rim/WD)),top);
      if (edge>=0) {p.p=vec3f(rim.x,wbd[edge].y+wsa[edge].x,rim.y);}
      p.p.y+=0.006;
      let radial=outward*(0.09+0.13*r.x);
      p.v=min(speed,11.0)*vec3f(radial.x,0.09+0.31*r.y*r.y,radial.y)+vec3f(p.v.x,0,p.v.z)*0.25;
      p.state = SPLASH;
      p.diameter = 0.4+3.4*r.z;
      p.age = 0.0;
    } else { p.state = 0; }
    settle(l,incident,p,k,warm);
    return p;
  }
  // Sweep the last part of a fast cascade. Air samples saturate six cm
  // inside rock, where the gradient may already have vanished.
  let riding = old.state==SLIDE;
  let gap = select(0.024,0.035,riding);
  var d = 1000.0;
  if (p.age>0.032 || riding) {
    d = rockAir(p.p);
    if (!riding && speed>4.8 && d<0.0 && d> -100.0) {
      let midpoint = 0.5*(previous+p.p);
      let h = rockAir(midpoint);
      if (h<gap && h> -100.0) {d=h; p.p=midpoint;}
    }
  }
  if (d> -100.0 && d<gap) {
    let n = rockNormal(p.p);
    let vn = min(dot(p.v,n),0.0);
    p.p += n*(0.028-d);
    p.v -= vn*n;
    // A fast bead skips off a grazing strike. A slower one wets the
    // rock. Never pin an outgoing jet to the wall it just cleared.
    let thickness = clamp(l.flux/max(speed,0.2),0.0025,0.085);
    let skip = smoothstep(0.55,3.4,-vn+0.37*speed);
    if (!riding && (p.state==SPLASH || (p.state>=TORN_DROP && r.y<0.76*skip) || (vn< -3.3 && r.y<0.81))) {
      p.v = p.v*0.78-vn*(n*(0.16+0.26*r.y)+0.24*(r-0.5));
      if (p.state!=SPLASH) {p.state=TORN_DROP;}
      p.hurt=2.0;
      p.diameter=0.85+3.2*r.x;
    } else if (dot(p.v,n)<0.08) {
      // A sliding parcel continues to own its volume on the rock.
      p.state=SLIDE;
      let drain = l.end-p.p;
      let tangent = drain-dot(drain,n)*n;
      if (wet && dot(tangent,tangent)>0.0001) {
        // In a shallow hollow, head builds towards the mapped drain.
        p.v += normalize(tangent)*DT*max(0.0,3.2-2.5*length(p.v));
      }
      p.v /= 1.0+DT*0.026*length(p.v)/(8.0*thickness);
      p.hurt=clamp(0.86*p.hurt+0.08*abs(vn),0.08,0.75);
      p.diameter=thickness*1000.0;
      if (!warm && !riding) {atomicAdd(&account[BOOK+6u],1);}
    }
    let touch = vec2i(floor(p.p.xz/WD));
    if (!warm && wvIn(touch)) {
      // Wetness records contact but owns no second copy of the flow.
      // Prefer the thickest touch this step, then the highest.
      let y = i32(clamp(32768.0+(p.p.y-wu.at.x)*1000.0,0.0,65535.0));
      let film = i32(round(thickness*select(0.38,1.0,p.state==SLIDE)*1e5));
      atomicMax(&account[BOOK+32u+rockIndex(touch)],(film<<16u)|y);
    }
  } else if (riding) {
    // Past the rim an isolated rivulet must be drawable without a quad.
    p.state = TORN_DROP;
    p.diameter = 2.2+2.6*r.x;
    p.age = min(p.age,0.22);
  }
  if (p.state == FREE) {
    p.hurt += DT*speed/(6.0*pow(max(l.flux,1e-6),0.32));
    if (p.hurt > 1.42+0.88*r.z) {
      p.state = TORN_DROP;
      let scattered = p.v+(r-0.5)*min(1.2,speed*0.14);
      p.v = scattered*min(1.0,length(p.v)/max(length(scattered),1e-6));
      p.diameter = 1.25+4.2*r.y*r.y;
    }
  }
  if (!wvIn(c) && !wet && p.p.y < l.end.y-0.08 && p.v.y<0.0) {
    pay(l,p,k,warm);
    p.ul = 0;
    p.state = 0;
  }
  return p;
}
// Reconstruct independent histories in parallel. No past impacts are
// replayed into an already filled pool.
@compute @workgroup_size(64) fn primeStrands(@builtin(global_invocation_id) g: vec3u) {
  let l = lips[g.x/ROWS];
  if (l.fromSheet>=0) {return;} // new pumps start empty, retained pumps keep their flight
  let now = u32(wu.rain.y)/2u + 32768u;
  let latest = (now-1u)/l.stride;
  let birth = (latest-((latest-g.x)&(ROWS-1u)))*l.stride;
  var p = launchParcel(l,birth%32768u,true);
  for (var i=birth; i<now && p.ul>0; i++) { p = travelParcel(l,p,true); }
  parcels[g.x] = p;
}
@compute @workgroup_size(64) fn flyStrands(@builtin(global_invocation_id) g: vec3u) {
  let l = lips[g.x/ROWS];
  let now = u32(wu.rain.y)/2u;
  var p = parcels[g.x];
  if (now%l.stride==0u && ((now/l.stride)&(ROWS-1u))==(g.x&(ROWS-1u))) {
    if (p.ul>0) {
      atomicAdd(&account[BOOK+5u],p.ul);
      pay(l,p,-1,false);
    }
    p = launchParcel(l,now,false);
  }
  if (p.ul>0) { p = travelParcel(l,p,false); }
  parcels[g.x] = p;
}
@compute @workgroup_size(8,8) fn receiveStrands(@builtin(global_invocation_id) g: vec3u) {
  let k = g.x+g.y*256u;
  let film = atomicLoad(&account[BOOK+32u+k]);
  if (film>0) {
    atomicStore(&account[BOOK+32u+k],0);
    let y = wu.at.x+f32((film&65535)-32768)*0.001;
    wsa[SKIN_AT+k] = vec4f(y,wu.at.z,f32(film>>16u)*1e-5,rockKey(wu.org.xy+((vec2i(g.xy)-wu.org.xy)&vec2i(WN-1))));
  }
  if (atomicLoad(&account[transferStamp(k)])!=i32(wu.rain.y)) {return;}
  let at = 7u*k;
  let ul = atomicExchange(&account[at],0);
  let mx = atomicExchange(&account[at+1u],0);
  let mz = atomicExchange(&account[at+2u],0);
  let j = atomicExchange(&account[at+3u],0);
  let energy = atomicExchange(&account[at+4u],0);
  let moment = atomicExchange(&account[at+5u],0);
  let gas = atomicExchange(&account[at+6u],0);
  if (ul==0 && gas==0 && j==0 && mx==0 && mz==0 && energy==0) {return;}
  let scale = 1e-9/(WD*WD);
  var m = wsa[k+SILT];
  var a = wsa[k];
  let h = m.z;
  let depth = max(0.0,h+f32(ul)*scale);
  let v = (h*a.yz+vec2f(f32(mx),f32(mz))*scale)/max(depth,1e-8);
  let lost = max(0.0,f32(energy)*10.0*scale + 0.5*(h*dot(a.yz,a.yz)-depth*dot(v,v)));
  waterReceipt(k,f32(j)*scale,lost,f32(moment)/max(1.0,abs(f32(j))),depth);
  var bubbles = airOf(a.w);
  if (gas<0) {
    let keep = max(0.0,1.0+f32(gas)*scale/max(bubbles.x+bubbles.y,1e-9));
    bubbles *= keep;
    wsa[k+MIX].x *= keep;
  } else {
    bubbles.x += f32(gas)*scale;
    wsa[k+MIX].x += f32(gas)*scale*min(depth,f32(moment)/max(abs(f32(j)),1.0));
  }
  wsa[k] = vec4f(a.x+f32(ul)*scale,select(vec2f(0),v,depth>FILM),airWord(bubbles));
  m.z = depth;
  wsa[k+SILT] = m;
  atomicAdd(&account[BOOK+1u],ul);

  atomicAdd(&account[BOOK+8u],mx);
  atomicAdd(&account[BOOK+9u],mz);
  atomicAdd(&account[BOOK+10u],j);
  atomicAdd(&account[BOOK+11u],energy);
}
