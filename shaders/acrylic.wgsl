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

// The refracted ray may meet the underside before it meets a rock.
// Use the same column, elevation and short-wave slope as the top view.
fn continuation(o:vec3f,v:vec3f,j:vec3f)->vec4f{
  let hit=screenAlong(o,v,0.038,1.36,24,5);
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
  var slope=vec2f(0.0);
  for(var k=0;k<3;k++){
    let pt=x+v*t;
    let wave=waveAt(pt.xz);
    if(!wave.ok || abs(wave.rest-w.level)>0.17){break;}
    t=(w.level+wave.e-x.y)/v.y;
    slope=waterSlope(wave,pt.xz);
  }
  let q=x+v*t;
  let cell=wetCell(w,q.xz);
  if(t<=0.0 || t>=stop || !wetIn(cell) || !wetTop(cell)){return vec4f(0.0);}
  let normal=normalize(vec3f(slope.x,-1.0,slope.y));
  if(dot(normal,v)>0.0){return vec4f(0.0);}
  let bend=splitRay(crossing(q,v,0.0,normal,0u,1.333,1.0),v);
  let mirror=continuation(q+normal*0.014,bend.mirror,j);
  let travel=min(mirror.w,24.0);
  let keep=transmission(broth.dim,travel);
  let dark=broth.tint*0.009;
  var l=mirror.rgb*keep+dark*(1.0-keep);
  if(bend.fresnel<0.999){
    let through=continuation(q-normal*0.014,bend.through,j);
    l=mix(through.rgb,l,bend.fresnel);
  }
  return vec4f(l,t);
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
  let border=(1.0-abs(uv))*vec2f(length(g.x.xyz),length(g.y.xyz));
  let edge=min(border.x,border.y);
  let scale=clamp(0.52+0.67*gn(x*18.0)+0.31*gn(x*91.0),0.0,1.0);
  var tidal=0.0; if(b>=0){tidal=1.0-smoothstep(0.004,0.075,abs(x.y-waters[b].level));}
  let mineral=1.0-smoothstep(0.003,0.022+0.058*scale,edge);
  let growth=g.x.w*(mineral+0.28*tidal)*scale;
  let dirt=g.x.w*(0.012+0.19*mineral)*(0.74+gn(x*42.0));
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
    let broth=soupAt(b,x,true,vec2f(0.0));
    let cap=beneath(b,x,v,min(depth,min(boxEnd.x,boxEnd.z)),j,broth);
    if(cap.w>0.0){l=cap.rgb;depth=cap.w;}
    let metres=clamp(min(boxEnd.x,min(boxEnd.y,boxEnd.z)),0.0,depth);
    let keep=transmission(broth.dim,metres);
    // Only scattered light belongs here. The lamp itself is seen by
    // following the ray through the ceiling, not in a cone on the pane.
    let scatter=lampAir(x+v*metres*0.4,vec3f(0.0));
    let veil=broth.tint*(0.007+0.012*scatter/(vec3f(1.0)+scatter));
    l=l*keep+(1.0-keep)*veil;
  }
  let stain=mix(vec3f(0.019,0.044,0.012),vec3f(0.16,0.153,0.104),smoothstep(0.47,0.9,scale));
  w.l=mix(l*attenuation,stain,sat(growth*1.34));
  return w;
}

// Beyond the last cached surface. A bearing contains only wings and
// lamp standards that could subtend this direction during the next walk.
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
  var glow=vec3f(0.0);
  var near=1280.0;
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
      // Project both real lamp heads. The kernel widens with pixel
      // footprint while its integral stays proportional to emitting area.
      let across=normalize(vec2f(-d.z,d.x)+vec2f(1e-8));
      let dx=abs(dot(offset.xz,across));
      let h=offset.y-0.215;
      let x0=dx-abs(across.x)*1.32;
      let x1=dx+abs(across.x)*1.32;
      let b2=x0*x0+h*h;
      if (b2<11.56 && t<near) {
        let width2=0.047+0.29*t*t*vw.px.z*vw.px.z;
        let pair=exp(-b2*0.5/width2)+exp(-(x1*x1+h*h)*0.5/width2);
        glow=vec3f(1.0,0.47,0.15)*(0.139*pair/width2+0.028*exp(-sqrt(b2)*1.6));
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
    if(id<512u && tr>19.0 && tr<best){
      let off=d*tr-relative;
      let across=select(off.x,off.z,odd);
      let pitch=r.z*select(1.0,2.0,(id&8u)!=0u);
      let axis=round((across+r.x)/pitch)*pitch-r.x;
      let dh=select(1.1+(2.0+f32(id>>6u))*(0.48+0.52*cos(PI*axis/r.x)),0.0,id>=512u);
      let block=(id&48u)==0u;
      let line=max(0.099,tr*vw.px.z*0.63);
      if(abs(axis)<=r.x+0.01 && off.y>=0.0 && off.y<dh+line && abs(axis-across)<select(line,0.625,block)){
        best=tr;
        col=vec3f(0.0021);
        if(!block && off.y>dh-line){col=vec3f(1.0,0.49,0.16);}
      }
    }
    let addition=id>=1024u;
    let tower=(id&4096u)!=0u;
    let link=(id&8192u)!=0u;
    if(tower){
      let radius=0.5*f32((id>>14u)&31u)+1.41;
      let a=dot(d.xz,d.xz);
      let b=dot(d.xz,relative.xz);
      let disc=b*b-a*(dot(relative.xz,relative.xz)-radius*radius);
      if(disc>0.0){
        let tc=(b-sqrt(disc))/max(a,0.0001);
        let y=tc*d.y-relative.y;
        if(tc>16.0 && tc<best && y>0.0 && y<2.49){
          best=tc;
          col=select(vec3f(0.004,0.005,0.006),vec3f(0.0014),fract(y*1.08+0.42)<0.21);
        }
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
    let px=max(0.035,t*vw.px.z);
    let old=(id&8u)!=0u;
    let warm=vec3f(1.0,0.734,0.43);
    let cool=vec3f(0.45,0.79,0.91);
    let face=front>r.y-0.03;
    let flank=abs(x)>r.x-0.03;
    let half=select(r.x,r.y,flank);
    let u=select(x,front,flank);
    let bays=select(5.5,2.3,old);
    let pitch=select(r.z,2.0*half/ceil(2.0*half/select(bays,4.2,!old && ((id>>14u)&31u)>6u)),flank);
    let bay=(u+half)/pitch;
    let bar=abs(fract(bay+0.5)-0.5)*pitch;
    let mullion=smoothstep(0.04,0.15+px*0.32,bar);
    let y=at.y;
    let height=centre.y;
    let lampHeight=select(deck,3.34,link);
    let storeys=select(1.0,f32(id>>19u),addition);
    let level=min(floor(y/lampHeight),storeys);
    let above=y-level*lampHeight;
    let floorEdge=select(height-0.67-y,lampHeight-above,level<storeys);
    let glass=smoothstep(0.08,0.19+px*0.45,min(above,floorEdge))*mullion;
    // Integrate the pool below each fixture separately from the narrow
    // fitting. The source is set in from the outside of the glass.
    let room=h33(vec3f(floor(bay),level,f32(id%1024u)));
    let offset=select(d.x,d.z,flank)*1.7/max(0.24,abs(select(d.z,d.x,flank)));
    let along=abs(fract(bay+offset/pitch)-0.5)*pitch;
    let below=floorEdge-0.38-d.y*1.7;
    let pool=exp(-0.37*along*along-0.65*abs(below));
    let strip=(1.0-smoothstep(0.48,0.75+px,along))*exp(-below*below/(0.016+px*px))*0.14/(px+0.14);
    let backlit=0.11+0.89*smoothstep(0.26,0.88,room.z);
    let stone=select(vec3f(0.0013,0.00134,0.0014),vec3f(0.0021,0.00126,0.0009),old);
    col=stone*(0.7+0.32*room.y+0.39*exp(-y*0.42));
    let low=select(select(0.66,3.59,addition),1.14,link);
    let open=select(face,(!flank || (id&48u)!=16u || link) && ((id&4u)==0u || face),addition);
    if (open && y>low && y<height-0.81 && (id&2048u)==0u){
      let light=select(cool,warm,old || !addition);
      let spill=select(0.0024,0.00032,(id&4u)!=0u);
      let inside=light*(spill+backlit*(0.0023+0.011*pool+0.078*strip));
      let edge=0.21+0.79*smoothstep(0.09,0.21+px*0.34,abs(y-3.28));
      col=mix(col,inside,glass*edge);
    }
    if(face && !link && abs(x)<select(2.45,1.68,addition) && y<3.13){
      col=warm*(0.015+0.042*smoothstep(1.65,3.13,y));
    }
    best=t;
  }
  return mix(sky,col,exp(-best*0.00143))+select(vec3f(0.0),glow,near<=best+0.12);
}
