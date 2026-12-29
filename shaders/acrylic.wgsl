// Finite acrylic slabs. The thin edges are buried in the rebate.
// x cross y points out into the gallery. The panel is centred in depth.
fn faceDistance(g: Pane, d: vec3f, k: f32, n: vec3f) -> f32 {
  return (dot(g.c.xyz - vw.eye.xyz, n) - sign(k)*length(n)*g.y.w*0.5)/k;
}

fn mediumAt(q: vec3f) -> i32 {
  for (var i=0u; i<fld.cnt.z; i++) {
    let w=waters[i];
    if (any(q<w.lo) || any(q>w.hi)) {continue;}
    let cell=wetCell(w,q.xz);
    if (!wetIn(cell)) {continue;}
    let wave=waveAt(q.xz);
    let y=w.level+select(0.0,wave.e,wave.ok && abs(wave.rest-w.level)<0.22);
    if (q.y<y && (!celled(w) || q.y>=y-f32((cell>>16u)&255u)*0.1)) {return i32(i);}
  }
  return -1;
}

// A reflected ray can point behind the viewer. Walk the same spatial
// index as the field. Use oriented envelopes for small fittings and
// the actual faces for walls, floors and all the frame members.
fn beyondImage(p: vec3f, d: vec3f) -> vec4f {
  let stepDir=select(vec3i(-1),vec3i(1),d>vec3f(0.0));
  let inv=1.0/select(d,vec3f(1e-7),abs(d)<vec3f(1e-7));
  var cell=vec3i(floor(p/CS));
  var edge=(vec3f(cell+max(stepDir,vec3i(0)))*CS-p)*inv;
  var best=64.0;
  var win= -1;
  var normal=vec3f(0.0);
  for(var it=0;it<36;it++) {
    let c=cell-fld.org.xyz;
    if(any(c<vec3i(0)) || any(c>=vec3i(fld.dim.xyz))){break;}
    let list=cellv[u32(c.x)+fld.dim.x*(u32(c.y)+fld.dim.y*u32(c.z))];
    for(var j=0u;j<list.y;j++) {
      let k=idx[list.x+j];
      let box=prims[k];
      if((box.kind>3u && box.kind!=7u) || box.op!=0u){continue;}
      let e=unrot(box.pos-p,box.rot);
      let v=unrot(d,box.rot);
      let id=1.0/select(v,vec3f(1e-7),abs(v)<vec3f(1e-7));
      let r=select(box.size,box.size.xyx,box.kind==2u || box.kind==3u);
      let t=e*id;
      let delta=r*abs(id);
      let a=t-delta;
      let b=t+delta;
      var at=max(a.x,max(a.y,a.z));
      if(at<0.004 || at>=best || at>min(b.x,min(b.y,b.z))){continue;}
      var face=select(vec3f(0.0),-sign(v),a==vec3f(at));
      // Clip against the very same planes as Kind::Block. A miss between
      // two rocks should still see the sand, even outside the image.
      if(box.kind==7u) {
        var exit=min(b.x,min(b.y,b.z));
        for(var plane=0u;plane<u32(box.par.x);plane++){
          let angle=hashv(box.seed,plane*3u)*6.2831853;
          let z=hashv(box.seed,plane*3u+1u)*2.0-1.0;
          let rad=sqrt(1.0-z*z);
          let n=vec3f(rad*cos(angle),z,rad*sin(angle));
          let limit=dot(abs(n),r)*(0.42+0.3*hashv(box.seed,plane*3u+2u));
          let slope=dot(v,n);
          let h=limit+dot(n,e);
          if(slope< -0.000001){
            if(h/slope>at){at=h/slope;face=n;}
          }else if(slope>0.000001){exit=min(exit,h/slope);}
          else if(h<0.0){exit= -1.0;}
        }
        if(at>exit || at>=best){continue;}
      }
      best=at;
      win=i32(k);
      normal=unrot(face,vec4f(-box.rot.xyz,box.rot.w));
    }
    let next=min(edge.x,min(edge.y,edge.z));
    if(next>best){break;}
    let stepMask=edge<=vec3f(next);
    cell+=select(vec3i(0),stepDir,stepMask);
    edge+=select(vec3f(0.0),CS*abs(inv),stepMask);
  }
  if(win<0){return vec4f(scene_sky(d),best);}
  let q=p+d*best;
  var ctx:Ctx;
  let m=scene_material(q,normal,normal,local(hitOf(0.0,win),q),ctx);
  return vec4f(m.glow + m.albedo*(lampAir(q,normal)+0.002)/PI,best);
}

struct WindowRay { l:vec3f, f:f32, film:f32 }
fn throughWindow(g:Pane, p:vec3f, d:vec3f, n:vec3f, j:vec3f, source:Px, original:vec3f) -> WindowRay {
  let a=mediumAt(p+n*0.012);
  let enter=splitRay(crossing(p,d,0.0,n,0u,select(1.0,1.333,a>=0),1.49),d);
  let path=g.y.w/max(-dot(enter.through,n),0.01);
  let x=p+enter.through*path;
  let b=mediumAt(x-n*0.012);
  let leave=splitRay(crossing(x,enter.through,0.0,n,0u,1.49,select(1.0,1.333,b>=0)),enter.through);
  let xy=vec2f(dot(x-g.c.xyz,g.x.xyz),dot(x-g.c.xyz,g.y.xyz));
  let uv=xy/vec2f(dot(g.x.xyz,g.x.xyz),dot(g.y.xyz,g.y.xyz));
  let rim=max(abs(uv.x),abs(uv.y));
  let dirt=g.x.w*(0.02+0.55*smoothstep(0.91,1.0,rim))*(0.65+gn(x*45.0));
  var w=WindowRay(vec3f(0.0),enter.fresnel+(1.0-enter.fresnel)*leave.fresnel,sat(dirt));
  if (rim>1.0 || w.f>=1.0) {return w;}
  let v=leave.through;
  // With air on both sides the exit ray is parallel to the
  // incident ray. Reuse the lit sample if it covers the offset.
  let attenuation=transmission(vec3f(0.16,0.045,0.027),path);
  if(a<0 && b<0) {
    let t=dot(source.p-x,v);
    if(!source.ok || (t>0.0 && distance(source.p,x+v*t)<0.008+vw.px.z*source.r)){
      w.l=original*attenuation;
      return w;
    }
    let uvw=mirrored(x+v*max(0.02,t));
    if(uvw.x!= -2.0 || any(uvw.yz!=vec2f(0.0))){
      let u=fetch(vec2i(uvw.yz),ray(uvw.yz));
      let r=dot(u.p-x,v);
      if(u.ok && r>0.0 && distance(u.p,x+v*r)<0.012+vw.px.z*u.r*1.6) {
        w.l=radiance(u,v,j,false)*attenuation;
        return w;
      }
    }
  }
  let hit=screenAlong(x,v,0.032,1.34,26,6);
  var l=vec3f(0.0);
  var depth=hit.z;
  if (depth>0.0) {
    let s=fetch(vec2i(hit.xy),ray(hit.xy));
    if (s.ok && distance(s.p,x+v*depth)<0.045+0.04*depth) {
      l=radiance(s,v,j,false);
      if (b>=0) {l*=onBed(s,b,depth,waters[b].level,true);}
    } else {depth=-1.0;}
  }
  if (depth<=0.0) {
    let traced=beyondImage(x,v);
    depth=traced.w;
    l=traced.rgb;
  }
  if (b>=0) {
    let water=waters[b];
    let boxEnd=(select(water.lo,vec3f(water.hi.x,water.level,water.hi.z),v>vec3f(0.0))-x)/select(v,vec3f(0.000001),abs(v)<vec3f(0.000001));
    let metres=clamp(min(boxEnd.x,min(boxEnd.y,boxEnd.z)),0.0,depth);
    let broth=soupAt(b,x,true,vec2f(0.0));
    let keep=transmission(broth.dim,metres);
    let mid=x+v*metres*0.48;
    let scatter=lampAir(mid,vec3f(0.0));
    // Forward illumination is strongest close to the top. Do not turn the
    // whole viewing window into a diffuser underneath a narrow spotlight.
    let veil=broth.tint*scatter/(vec3f(1.0)+scatter*0.62);
    l=l*keep+(1.0-keep)*veil*0.056;
  }
  w.l=l*attenuation;
  return w;
}

// Beyond the last cached surface. A bearing contains only wings and
// lamp standards that could subtend this direction during the next walk.
fn horizon(d:vec3f)->vec3f {
  let base=fld.cnt.w;
  let sky=scene_sky(d);
  if (base==0u || d.y>0.72) {return sky;}
  let bin=u32(floor(fract(atan2(d.z,d.x)/(2.0*PI))*128.0))%128u;
  let end=base+idx[base+bin+1u];
  let eye=vw.eye.xyz;
  let pavement=(-0.1-eye.y)/min(-0.00001,d.y);
  var best=select(520.0,min(pavement,520.0),d.y<0.0);
  var col=select(sky,vec3f(0.00058,0.00047,0.0004),d.y<0.0);
  var glow=vec3f(0.0);
  var near=520.0;
  for (var i=base+idx[base+bin];i<end;i+=8u){
    let centre=bitcast<vec3f>(vec3u(idx[i],idx[i+1u],idx[i+2u]));
    let relative=centre-eye;
    let flags=idx[i+7u];
    if (flags==0u){
      let t=dot(relative.xz,d.xz)/max(0.001,dot(d.xz,d.xz));
      if(t<18.0 || t>best){continue;}
      let offset=d*t-relative;
      let miss=length(offset.xz);
      let size=max(0.13,vw.px.z*t*0.8);
      if(miss<size && offset.y<0.33 && offset.y> -centre.y) {best=t;col=vec3f(0.0014);}
      let bulb=length(vec2f(length(offset.xz-vec2f(sign(offset.x)*1.32,0.0)),offset.y-0.2));
      if (bulb<3.4 && t<near) {
        let b=bulb/size;
        glow=vec3f(1.0,0.47,0.15)*(1.8*exp(-b*b*0.45)+0.028*exp(-bulb*1.6));
        near=t;
      }
      if (best==pavement){
        let fall=eye+d*pavement-centre;
        col+=vec3f(1.8,0.86,0.27)/dot(fall,fall)*(1.0-smoothstep(9.0,29.0,length(fall)));
      }
      continue;
    }
    let r=bitcast<vec3f>(vec3u(idx[i+3u],idx[i+4u],idx[i+5u]));
    let deck=bitcast<f32>(idx[i+6u]);
    let id=flags-1u;
    let odd=(id&1u)!=0u;
    let box=vec3f(select(r.x,r.y,odd),centre.y*0.5+0.22,select(r.y,r.x,odd));
    // The ridge at the actual mast line, two metres inside the fascia.
    let facing=select(1.0,-1.0,(id&2u)!=0u);
    let zDir=select(d.z,d.x,odd)*facing;
    let zOrigin=select(relative.z,relative.x,odd)*facing;
    let tr=(zOrigin+r.y-2.0)/select(zDir,1e-6,abs(zDir)<1e-6);
    if(tr>19.0 && tr<best){
      let off=d*tr-relative;
      let across=select(off.x,off.z,odd);
      let pitch=r.z*select(1.0,2.0,(id&8u)!=0u);
      let axis=round((across+r.x)/pitch)*pitch-r.x;
      let dh=select(1.1+(2.0+f32(id>>6u))*(0.48+0.52*cos(PI*axis/r.x)),0.0,(id&512u)!=0u);
      let block=(id&48u)==0u;
      let line=max(0.099,tr*vw.px.z*0.63);
      if(abs(axis)<=r.x+0.01 && off.y>=0.0 && off.y<dh+line && abs(axis-across)<select(line,0.625,block)){
        best=tr;
        col=vec3f(0.0021);
        if(!block && off.y>dh-line){col=vec3f(1.0,0.49,0.16);}
      }
    }
    let v=relative-vec3f(0.0,centre.y*0.5-0.22,0.0);
    let inv=1.0/select(d,vec3f(1e-6),abs(d)<vec3f(1e-6));
    let a=(v-box)*inv;
    let b=(v+box)*inv;
    let entry=min(a,b);
    let leave=max(a,b);
    let t=max(entry.x,max(entry.y,entry.z));
    if(t<17.0 || t>=best || t>min(leave.x,min(leave.y,leave.z))) {continue;}
    let at=eye+d*t;
    let q=at-centre;
    let x=select(q.x,q.z,odd);
    let front=select(q.z,q.x,odd)*select(1.0,-1.0,(id&2u)!=0u);
    let bar=abs(fract((x+r.x)/r.z+0.5)-0.5)*r.z;
    col=vec3f(0.0018,0.0017,0.0016);
    if (front>r.y-0.02 && at.y>0.63 && at.y<centre.y-1.1 && abs(at.y-3.28)>0.14 && bar>0.1) {
      let lobby=(id&4u)==0u;
      col=select(vec3f(0.006,0.005,0.005),vec3f(0.056,0.043,0.029),lobby);
      if(abs(at.y-deck)<0.17){col*=0.22;}
      if(abs(x)<2.45 && at.y<3.2){col=vec3f(0.095,0.073,0.056);}
    }
    best=t;
  }
  return mix(sky,col,exp(-best*0.003))+select(vec3f(0.0),glow,near<=best+0.12);
}
