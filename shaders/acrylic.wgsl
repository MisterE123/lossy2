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
    // Far from the surface no wave can change the answer, so none is asked.
    var y=w.level;
    if (abs(q.y-w.level)<0.3) {
      let wave=waveOn(q.xz,w.level,i32(i));
      y+=select(0.0,wave.e,wave.ok && abs(wave.rest-w.level)<0.22);
    }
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
      if((box.kind>3u && box.kind!=7u && box.kind!=8u) || box.op!=0u){continue;}
      // A ray reaching a crowded cell usually misses almost all its fittings.
      let t0=(box.lo-p)*inv;
      let t1=(box.hi-p)*inv;
      let first=min(t0,t1);
      let last=max(t0,t1);
      if(max(0.004,max(first.x,max(first.y,first.z)))>min(best,min(last.x,min(last.y,last.z)))){continue;}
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
      if(box.kind==1u){
        let dir=v/r;
        let pos=e/r;
        let aa=dot(dir,dir);
        let bb=dot(pos,dir);
        let disc=bb*bb-aa*(dot(pos,pos)-1.0);
        if(disc<0.0){continue;}
        at=(bb-sqrt(disc))/aa;
        if(at<0.004 || at>=best){continue;}
        face=normalize((v*at-e)/(r*r));
      }
      if(box.kind==8u){
        let cut=normalize(vec3f(r.y,r.x,0));
        if(dot(v*at-e,cut)>0.0){
          let rate=dot(v,cut);
          if(rate>=0.0){continue;}
          at=dot(e,cut)/rate;
          if(at>min(b.x,min(b.y,b.z)) || at>=best){continue;}
          face=cut;
        }
      }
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

// The refracted ray may meet the underside before it meets a rock.
// Use the same column, elevation and short-wave slope as the top view.
// The refracted ray may meet the underside before it meets a rock.
// Use the same column, elevation and short-wave slope as the top view.
fn continuation(o:vec3f,v:vec3f,j:vec3f)->vec4f{
  let hit=screenAlong(o,v,0.048,1.42,20,5);
  if(hit.z>0.0){
    let sample=fetch(vec2i(hit.xy),ray(hit.xy));
    if(sample.ok && distance(sample.p,o+v*hit.z)<0.038+0.037*hit.z){
      return vec4f(radiance(sample,v,j,false),hit.z);
    }
  }
  return beyondImage(o,v);
}
fn beneath(i:i32,x:vec3f,v:vec3f,stop:f32,j:vec3f,broth:Soup)->vec4f{
  if(v.y<0.003){return vec4f(0.0);}
  let w=waters[i];
  var t=(w.level-x.y)/v.y;
  if(t<=0.0 || t>stop+0.28){return vec4f(0.0);}
  // A tank's still surface needs one crossing, not a search: the waves at
  // the level plane, asked of this sheet alone, move the place once.
  var slope=vec2f(0.0);
  let pt=x+v*t;
  let wave=waveOn(pt.xz,w.level,i);
  if(wave.ok && abs(wave.rest-w.level)<=0.17){
    slope=wave.g;
    if (dot(wave.short,vec4f(1.0))>1e-9) {slope=waterSlope(wave,pt.xz);}
    t=(w.level+wave.e-x.y)/v.y;
  }
  let q=x+v*t;
  let cell=wetCell(w,q.xz);
  if(t<=0.0 || t>=stop || !wetIn(cell) || !wetTop(cell)){return vec4f(0.0);}
  let normal=normalize(vec3f(slope.x,-1.0,slope.y));
  if(dot(normal,v)>0.0){return vec4f(0.0);}
  // From below, a still surface seen flat is a mirror, and that one look is
  // followed. Seen steeply it is all but clear: the straight look stands.
  let bend=splitRay(crossing(q,v,0.0,normal,0u,1.333,1.0),v);
  if(bend.fresnel<0.5){return vec4f(0.0);}
  // Secondary paths have no separate temporal accumulation. Use the same
  // deterministic quadrature for them every frame, also at reduced resolution.
  let mirror=continuation(q+normal*0.014,bend.mirror,vec3f(0.5));
  let keep=transmission(broth.dim,min(mirror.w,24.0));
  return vec4f(mirror.rgb*keep+broth.tint*0.009*(1.0-keep),t);
}

struct WindowRay { l:vec3f, f:f32, film:f32 }
fn throughWindow(g:Pane, p:vec3f, d:vec3f, n:vec3f, j:vec3f, source:Px, original:vec3f, pixel:vec2i) -> WindowRay {
  let a=mediumAt(p+n*0.012);
  let enter=splitRay(crossing(p,d,0.0,n,0u,select(1.0,1.333,a>=0),1.49),d);
  let path=g.y.w/max(-dot(enter.through,n),0.01);
  let x=p+enter.through*path;
  let b=mediumAt(x-n*0.012);
  let leave=splitRay(crossing(x,enter.through,0.0,n,0u,1.49,select(1.0,1.333,b>=0)),enter.through);
  let xy=vec2f(dot(x-g.c.xyz,g.x.xyz),dot(x-g.c.xyz,g.y.xyz));
  let uv=xy/vec2f(dot(g.x.xyz,g.x.xyz),dot(g.y.xyz,g.y.xyz));
  let rim=max(abs(uv.x),abs(uv.y));
  let border=(1.0-abs(uv))*vec2f(length(g.x.xyz),length(g.y.xyz));
  let edge=min(border.x,border.y);
  let scale=clamp(0.52+0.67*gn(x*18.0)+0.31*gn(x*91.0),0.0,1.0);
  var tidal=0.0; if(b>=0){tidal=1.0-smoothstep(0.004,0.075,abs(x.y-waters[b].level));}
  let mineral=1.0-smoothstep(0.003,0.022+0.058*scale,edge);
  let growth=g.x.w*(mineral+0.28*tidal)*scale;
  // Fine vertical cleaning tracks stop at the gasket. Wicking leaves
  // a scalloped deposit at the waterline, heavier on the older panes.
  let st=vec2f(dot(x,g.x.xyz)/length(g.x.xyz),x.y);
  let rake=gn(vec3f(st.x*370.0+sin(st.y*1.7)*0.8,st.y*2.5,4.0));
  let scratches=smoothstep(0.38,0.49,rake)*smoothstep(0.035,0.12,edge);
  let dirt=g.x.w*((0.012+0.26*mineral+0.11*tidal)*(0.74+gn(x*42.0))+0.074*scratches);
  var w=WindowRay(vec3f(0.0),enter.fresnel+(1.0-enter.fresnel)*leave.fresnel,sat(dirt));
  if (rim>1.0 || w.f>=1.0) {return w;}
  let v=leave.through;
  // With air on both sides the exit ray is parallel to the
  // incident ray. Reuse the lit sample if it covers the offset.
  let attenuation=transmission(vec3f(0.16,0.045,0.027),path);
  // What lies on the bent line as on the straight one has its light already.
  let along=dot(source.p-x,v);
  let straight=source.ok && along>0.0 && distance(source.p,x+v*along)<select(0.008+vw.px.z*source.r,0.03+2.0*vw.px.z*source.r,b>=0);
  if(a<0 && b<0) {
    let t=along;
    if(!source.ok || straight){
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
  // Else it is looked for in the picture; what is not there is taken as the
  // straight line has it, which is near it and costs nothing.
  var l=select(scene_sky(v),original,source.ok);
  var depth=select(8.0,max(along,0.0),source.ok);
  if (!straight) {
    let hit=screenAlong(x,v,0.032,1.34,26,6);
    if (hit.z>0.0) {
      let s=fetch(vec2i(hit.xy),ray(hit.xy));
      if (s.ok && distance(s.p,x+v*hit.z)<0.045+0.04*hit.z) {
        l=radiance(s,v,j,false);
        depth=hit.z;
        if (b>=0) {l*=onBed(s,b,depth,waters[b].level,true);}
      }
    } else if (source.ok) {
      // Hidden behind something: what the picture has where the bent line
      // ends, so that no rim of the straight look is left round things.
      let at=mirrored(x+v*max(0.05,along));
      if (at.x!= -2.0 && at.x!= -1.0) {
        let u=fetch(vec2i(at.yz),ray(at.yz));
        if (u.ok) {l=radiance(u,v,j,false);}
      }
    }
  }
  if (b>=0) {
    let water=waters[b];
    let boxEnd=(select(water.lo,vec3f(water.hi.x,water.level,water.hi.z),v>vec3f(0.0))-x)/select(v,vec3f(0.000001),abs(v)<vec3f(0.000001));
    let broth=soupAt(b,x,true,vec2f(0.0));
    let cap=beneath(b,x,v,min(depth,min(boxEnd.x,boxEnd.z)),j,broth);
    if(cap.w>0.0){l=cap.rgb;depth=cap.w;}
    let metres=clamp(min(boxEnd.x,min(boxEnd.y,boxEnd.z)),0.0,depth);
    let keep=transmission(broth.dim,metres);
    // Only scattered light belongs here. The lamp itself is seen by
    // following the ray through the ceiling, not in a cone on the pane.
    // A single point on the view ray slices every spot cone into a
    // sharp arc. Use the same filtered incident field as the air pass.
    let irradiance=roundAt(pixel);
    let veil=broth.tint*(0.0035+0.024*irradiance/(vec3f(0.33)+irradiance));
    l=l*keep+(1.0-keep)*veil;
  }
  let stain=mix(vec3f(0.019,0.044,0.012),vec3f(0.16,0.153,0.104),smoothstep(0.47,0.9,scale));
  w.l=mix(l*attenuation,stain,sat(growth*1.34));
  return w;
}

// Only wall segments in this bearing. Keep the nearest hit, then
// resolve its bays once. Lighting on the near side belongs to the net.
fn horizon(d:vec3f)->vec3f {
  let base=fld.cnt.w;
  let sky=scene_sky(d);
  if (base==0u || d.y>0.72) {return sky;}
  let bin=u32(floor(fract(atan2(d.z,d.x)/(2.0*PI))*512.0))%512u;
  let end=base+idx[base+bin+1u];
  let eye=vw.eye.xyz;
  let pavement=(-0.1-eye.y)/min(-0.00001,d.y);
  var best=select(1280.0,min(pavement,1280.0),d.y<0.0);
  var col=select(sky,vec3f(0.00058,0.00047,0.0004),d.y<0.0);
  var hit=0u;
  var u=0.0;
  for(var i=base+idx[base+bin];i<end;i+=8u){
    let centre=bitcast<vec3f>(vec3u(idx[i],idx[i+1u],idx[i+2u]));
    let tangent=bitcast<vec2f>(vec2u(idx[i+4u],idx[i+5u]));
    let n=vec2f(-tangent.y,tangent.x);
    let den=dot(d.xz,n);
    if(abs(den)<1e-6){continue;}
    let tr=dot(centre.xz-eye.xz,n)/den;
    if(tr<17.0 || tr>=best){continue;}
    let p=eye+tr*d;
    let half=bitcast<f32>(idx[i+3u]);
    let x=dot(p.xz-centre.xz,tangent);
    if(abs(x)>half+0.04 || p.y>centre.y+0.42 || p.y<0.0){continue;}
    hit=i;
    u=x+half;
    best=tr;
  }
  if(hit!=0u){
    let roof=bitcast<f32>(idx[hit+1u]);
    let pitch=bitcast<f32>(idx[hit+6u]);
    let kind=idx[hit+7u];
    let y=eye.y+best*d.y;
    let px=max(0.045,best*vw.px.z);
    let warm=vec3f(1.0,0.734,0.43);
    if(kind==3u){
      let open=smoothstep(0.91,1.12+px,fract(y/pitch)*pitch);
      col=mix(vec3f(0.0021),vec3f(0.003,0.004,0.0047),open);
    }else{
      let top=clamp(roof*0.76,3.45,6.1);
      let x=abs(fract(u/pitch)-0.5)*pitch;
      let door=clamp(0.14*pitch,1.53,2.45);
      let old=kind==2u;
      col=select(vec3f(0.0013,0.00134,0.0014),vec3f(0.0021,0.00126,0.0009),old);
      if(pitch>=6.9 && y<top){
        let rim=min(pitch*0.5-x,abs(x-door));
        let glass=smoothstep(0.05,0.16+px,rim);
        let inside=select(vec3f(0.45,0.79,0.91),warm,old)*0.009;
        if(x<door && y<3.02){col=mix(col,warm*0.026,glass);}
        if(x>door && y>0.64){col=mix(col,inside,glass);}
      }
    }
  }
  return mix(sky,col,exp(-best*0.00143));
}
