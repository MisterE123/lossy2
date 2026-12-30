// Night aquarium. All paint colours and illumination are linear.
const ACRYLIC_ = true;
fn scene_sky(d:vec3f)->vec3f {
  return mix(vec3f(0.00065,0.00054,0.00072),vec3f(0.00006,0.00009,0.00018),smoothstep(-0.08,0.38,d.y));
}
// Asymmetric current ripples. The same crest shapes the grains and the relief.
fn rippleBed(p:vec3f)->f32{
  let scour=gn(p*0.81);
  let s=p.z*22.0+3.8*scour+2.9*gn(p*2.1)+0.61*gn(p*7.8);
  let bars=sin(s)+0.26*sin(2.0*s-0.45);
  let branch=sin(1.18*s+p.x*2.6);
  return mix(bars,branch,smoothstep(0.08,0.4,scour))*(0.32+0.29*gn(p*1.43));
}
fn scene_macro(p:vec3f,h:Hit)->f32 {
  if (h.mat==4u || h.mat==28u) {
    let ledge=vec3f(p.x,p.y+0.08*gn(p*1.5),p.z);
    // Worn rock: beds that stand out where they are hard, hollows where
    // the water has eaten.
    let hard=abs(gn(ledge*vec3f(1.1,6.5,1.3)));
    let eaten=abs(gn(p*3.7+vec3f(7.0,2.0,5.0)));
    return (0.07*gn(ledge*vec3f(1.4,4.7,1.6))+0.085*(eaten-0.28)+0.045*(hard-0.25))*min(1.0,min(h.dim.x,h.dim.y)*3.0);
  }
  return 0.0;
}
fn scene_bed(p:vec3f,h:Hit)->u32{return select(0u,3u,h.mat==5u);}
fn aqUV(p:vec3f,n:vec3f)->vec2f{
  return select(select(p.xy,p.zy,abs(n.x)>abs(n.z)),p.xz,abs(n.y)>0.62);
}
fn seam(q:vec2f,step_:vec2f,width:f32)->f32{
  let u=abs(fract(q/step_+0.5)-0.5)*step_;
  return 1.0-smoothstep(width*0.39,width,min(u.x,u.y));
}
fn bond(uv:vec2f)->vec2f{return uv+vec2f(0.225*fract(0.5*floor(uv.y/0.075)),0.0);}
fn scene_micro(p:vec3f,n:vec3f,h:Hit)->f32{
  let m=h.mat;
  let uv=aqUV(p,n);
  let grit=gn(p*111.0);
  if (m==1u || m==23u || m==29u){return grit*0.0019+0.0028*gn(p*29.0)+0.004*gn(p*3.2);}
  if (m==4u || m==28u){return 0.009*gn(p*vec3f(15.0,29.0,14.0))+0.0023*grit;}
  if (m==5u) {return 0.009*rippleBed(p)+0.0019*grit;}
  if (m==6u || m==26u){return 0.00038*grit-0.0026*seam(uv,vec2f(0.46),0.006);}
  if (m==13u){return -0.008*seam(uv,vec2f(0.041,0.083),0.014);}
  if (m==2u){return -0.0022*seam(uv,vec2f(2.45,1.22),0.005)+0.0013*grit;}
  if (m==24u){return 0.0004*grit-0.0027*seam(h.lp.xy,vec2f(0.033),0.002);}
  if (m==32u){return 0.00023*grit-0.004*seam(uv,vec2f(0.152,0.076),0.005);}
  if (m==33u){return 0.0016*grit-0.009*seam(bond(uv),vec2f(0.225,0.075),0.009);}
  return 0.00034*grit;
}
// Flat wall painting. Blades branch from the same sweeping stipe, with
// gaps of primer and a different painted current on each wall.
fn frieze(uv:vec2f,seed:u32)->vec3f{
  let p=uv+vec2f(f32(seed%101u),0.0);
  let k=floor(p.x/1.53);
  var a=mix(vec3f(0.016,0.051,0.094),vec3f(0.053,0.28,0.31),smoothstep(-2.9,2.9,p.y));
  for(var i=-1;i<=1;i++){
    let r=h33(vec3f(k+f32(i),1.7,3.0));
    let y=p.y+2.96;
    let x=p.x-(k+f32(i)+0.54)*1.53-0.58*sin(y*0.86+r.x*6.0);
    let f=fract(y*1.52+r.z);
    let l=abs(x)-0.81*f;
    let leaf=abs(l+0.21*sin(3.14*f))-(0.14+0.13*r.z)*sin(f*3.14);
    let ink=min(abs(x)-0.027,leaf);
    let a1=mix(vec3f(0.056,0.205,0.128),vec3f(0.65,0.44,0.118),r.y);
    a=mix(a,a1,(1.0-smoothstep(0.0,0.023,ink))*smoothstep(y-0.16,y,3.1+r.z*3.3));
  }
  return a;
}
fn scene_material(p:vec3f,n:vec3f,ng:vec3f,h:Hit,c:Ctx)->Mat{
  let m=h.mat;
  let uv=aqUV(p,ng);
  let age=f32(h.seed%127u)/127.0;
  let grit=gn(p*148.0);
  let mottled=gn(p*3.7);
  let air=gn(p*vec3f(0.6,0.13,0.63));
  let dust=clamp(0.34*c.cav+0.14*air,0.0,0.52);
  var a=vec3f(0.51,0.49,0.43);
  var rough=0.67;
  var metal=0.0;
  var glow=vec3f(0.0);
  switch m {
    case 1u,23u,29u:{
      a=mix(vec3f(0.049,0.043,0.04),vec3f(0.102,0.093,0.085),0.49+0.44*air);
      a*=max(0.2,1.0+0.81*grit+0.17*mottled+0.19*gn(p*28.0));
      if (m==23u){a*=0.62;}
      if (m==29u){a=mix(a,vec3f(0.46,0.42,0.31),clamp(0.69+grit*0.72+mottled*0.42+age*0.14,0.0,1.0));}
      let drift=vec2f(gn(p*0.49),gn(p*0.71+8.0))*0.68+vec2f(gn(p*3.6),gn(p*4.5))*0.081;
      let split=seam(uv+drift+vec2f(3.24,2.91),vec2f(7.61,5.22),0.019);
      a*=1.0-split*(0.6+0.26*mottled);
      rough=0.86;
    }
    case 2u:{a=vec3f(0.31,0.293,0.253)*(0.94+grit*0.19+mottled*0.17+air*0.2-0.29*seam(uv,vec2f(2.45,1.22),0.009));}
    case 3u:{a=vec3f(0.72,0.68,0.585)*(0.93+0.047*age);rough=0.42;}
    case 4u,28u:{
      let bed=0.4*gn(p*vec3f(1.7,11.0,2.3))+0.41*air+0.19*grit;
      a=mix(vec3f(0.118,0.116,0.087),vec3f(0.36,0.277,0.18),0.48+bed);
      if(m==28u){a=mix(vec3f(0.22,0.202,0.18),vec3f(0.67,0.59,0.47),0.4+bed);}
      let ledges=smoothstep(0.13,0.88,ng.y+bed*0.61);
      let pores=smoothstep(0.24,0.41,gn(p*56.0)+0.42*grit);
      let crust=smoothstep(0.24,0.36,0.81*mottled+0.46*bed+0.31*grit);
      a=mix(a,vec3f(0.085,0.118,0.042),ledges*0.68);
      a=mix(a,vec3f(0.32,0.105,0.134),crust*0.76);
      a*=(0.86+0.27*grit+0.14*mottled)*(1.0-0.63*pores);rough=0.77;
    }
    case 5u:{let trough=rippleBed(p);
      a=mix(vec3f(0.35,0.27,0.149),vec3f(0.73,0.65,0.45),sat(0.64+0.33*trough+0.2*air));
      let fines=gn(p*vec3f(13.,20.,15.));
      let shell=smoothstep(0.35,0.48,grit+0.32*fines);
      a*=0.77+0.44*grit+0.24*mottled+0.22*fines;
      a=mix(a,vec3f(0.19,0.11,0.058),shell*0.76);rough=0.91;}
    case 6u,26u:{
      let tile=floor(uv/0.46);
      a=select(vec3f(0.57,0.54,0.46),vec3f(0.48,0.31,0.253),m==26u);
      if (m==6u && abs(ng.y)<0.4){a=vec3f(0.082,0.23,0.19);}
      a*=0.93+0.11*h33(vec3f(tile,3.0)).x+0.08*grit-0.43*seam(uv,vec2f(0.46),0.006);rough=0.27;
    }
    case 7u,8u,10u,13u,19u:{
      a=vec3f(0.39,0.402,0.417);
      if (m==8u || m==10u){a=select(vec3f(0.046,0.051,0.054),vec3f(0.024,0.025,0.027),m==10u);}
      if (m==19u){a=vec3f(0.28,0.18,0.094);}
      if (m==13u){a=vec3f(0.036)+0.14*seam(uv,vec2f(0.041,0.083),0.009);}
      a=mix(a,vec3f(0.208,0.072,0.025),dust*age);
      rough=clamp(0.36+0.15*air+0.07*grit-0.17*c.edge,0.16,0.64);
      metal=select(0.78,0.32,m==8u || m==10u);
    }
    case 9u,21u,31u:{a=vec3f(0.8);glow=select(vec3f(3.5,3.18,2.93),vec3f(8.4,3.77,1.08),m==21u || m==31u);}
    case 11u:{a=vec3f(0.29,0.142,0.06)*(0.94+0.25*gn(p*vec3f(2.1,69.0,48.0))+0.24*air);}
    case 12u:{a=vec3f(0.026,0.035,0.051)*(0.93+0.41*grit);rough=0.97;}
    case 14u:{a=vec3f(0.026,0.137,0.093);rough=0.33;metal=0.15;}
    case 15u:{a=vec3f(0.68,0.635,0.51);if(abs(h.lp.x)<0.17 && abs(h.lp.y)<0.1 && fract(h.lp.y*31.0)<0.39){a*=0.34;}}
    case 16u:{a=vec3f(0.79,0.45,0.019);}
    case 17u:{a=vec3f(0.014,0.013,0.012);}
    case 18u:{a=mix(vec3f(0.061,0.17,0.15),vec3f(0.27,0.059,0.044),age);}
    case 20u:{
      let run=gn(p*vec3f(18.0,0.76,18.0))+0.28*air;
      a=mix(vec3f(0.009,0.018,0.026),vec3f(0.047,0.076,0.048),sat(0.27+run));
      a+=vec3f(0.08,0.067,0.054)*smoothstep(0.29,0.43,run+0.36*grit);
      rough=0.41+0.17*mottled;
    }
    case 22u:{a=vec3f(0.028,0.106,0.215);rough=0.34;}
    case 24u:{
      let cell=floor(h.lp.xy/0.033);
      let chip=h33(vec3f(cell,4.8));
      let ink=frieze((cell+0.5)*0.033,h.seed);
      let grout=seam(h.lp.xy,vec2f(0.033),0.0024);
      a=mix(ink*(0.76+0.42*chip.z),vec3f(0.21,0.20,0.16),grout);
      rough=0.22+chip.x*0.21+grout*0.27;
    }
    case 25u:{a=vec3f(0.035,0.12,0.25);glow=vec3f(0.059,0.157,0.219);}
    case 27u:{a=vec3f(0.39,0.034,0.016);}
    case 30u:{a=vec3f(0.59,0.55,0.45)*(0.95+0.14*gn(p*vec3f(2.2,0.27,2.2)));}
    case 32u:{
      let k=h33(vec3f(floor(uv/vec2f(0.152,0.076)),1.8));
      let rim=seam(uv,vec2f(0.152,0.076),0.0039);
      a=mix(vec3f(0.014,0.12,0.084),vec3f(0.07,0.32,0.205),k.z);
      if(abs(fract((p.y+0.076)/2.432)-0.53)<0.017){a=vec3f(0.64,0.52,0.29);}
      a=mix(a,vec3f(0.39,0.37,0.29),rim);rough=0.17+k.x*0.09+0.38*rim;
    }
    case 34u:{a=vec3f(0.79,0.81,0.77);rough=0.23;}
    case 33u:{
      let b=bond(uv);
      let brick=h33(vec3f(floor(b/vec2f(0.225,0.075)),4.5));
      a=mix(vec3f(0.142,0.05,0.03),vec3f(0.43,0.19,0.09),brick.x);
      a=mix(a,vec3f(0.32,0.29,0.24),seam(b,vec2f(0.225,0.075),0.008));
      rough=0.89;
    }
    default:{}
  }
  var mat=mat0(max(a*(1.0-dust*0.54+0.047*grit+0.03*mottled),vec3f(0.006)),rough);
  mat.glow=glow;mat.metal=metal;
  return mat;
}
// A kelp plant forks into stipes. On each, twelve lengths carry fourteen
// pairs of float and lamina. One edge function for camera and shadow.
fn stipe(q:Alive,k:f32,t:f32,u:f32)->vec3f{
  let phase=dot(q.pos.xz,vec2f(0.41,0.58))+0.41*t-2.4*u;
  let d=vec2f(cos(k),sin(k));
  let h=q.par.x*(0.91+0.087*sin(k));
  let drift=q.par.yz*(1.5+0.62*sin(phase));
  let fan=d*(0.32+0.12*sin(4.8*u+k))+vec2f(sin(phase),cos(phase*0.65))*0.12;
  let xz=u*(fan+drift)*min(1.0,h*0.44);
  return q.pos+vec3f(xz.x,u*h,xz.y);
}
fn ribbon(q:Alive,i:u32,c:vec2f,t:f32)->vec3f{
  let up=vec3f(0.0,1.0,0.0);
  let weed=q.kind==1u;
  let root=f32(q.seed%8192u);
  let k=root+2.39996*f32(i/138u);
  let j=i%138u;
  let e=c.y*0.5+0.5;
  if(!weed && j<12u){
    let u=(f32(j)+e)/12.0;
    let side=vec3f(cos(k+u),0.0,sin(k+u));
    return stipe(q,k,t,u)+side*c.x*(0.021-0.012*u);
  }
  let m=select((j-12u)/9u,i/8u,weed);
  let r=h33(vec3f(f32(m),k,13.0));
  let u=0.14+0.82*(f32(m)+r.z*0.51)/14.0;
  let v=(f32(select((j-12u)%9u,i%8u,weed))+e)/8.0;
  let a=k+2.39996*f32(m);
  let dir=vec3f(cos(a),0.0,sin(a));
  let side=cross(up,dir);
  let flow=vec3f(q.par.y,0.0,q.par.z);
  let w=t*(0.94+length(flow)*1.25)+q.pos.z+u*3.7-v*3.1;
  let curl=sin(w+a)*0.13+sin(8.5*v+a)*0.075;
  let scale=min(1.0,q.par.x*0.39)*(0.65+r.x*0.49);
  var p=stipe(q,k,t,u)+scale*v*(dir*(0.88-0.4*v)+flow*1.84+side*curl+up*(0.23-v*(0.43+0.61*r.y)+0.11*sin(w)));
  if(weed){
    p=q.pos+v*q.par.x*(dir*v*(0.19+0.71*r.y)+flow*1.5+up*(1.0-0.47*v*r.y)+side*curl);
  }
  let twist=a+v*3.7+sin(w)*0.61;
  let spread=normalize(side*cos(twist)+select(up,dir,weed)*sin(twist));
  let taper=pow(max(0.0,sin(v*3.14159)),0.72);
  // no two plants of an age, and no two blades of a plant
  let age=fract(f32(q.seed%4093u)*0.6180339);
  let width=select((0.062+0.11*age)*scale*(0.6+0.85*r.z),0.026,weed)*(0.065+taper)*(1.0+0.15*sin(19.0*v+a));
  return p+spread*width*c.x;
}
fn scene_leaf(q:Alive,i:u32,n:u32,t:f32)->Leaf{
  let r=h33(vec3f(f32(i),f32(q.seed%8192u),6.0));
  var s:Leaf;
  if(q.kind==0u){
    let a=r.x*6.283185;
    let len=q.par.x*(0.41+0.65*r.z);
    s.b=vec3f(cos(a)*(0.11+0.59*r.y),1.0,sin(a)*(0.11+0.59*r.y))*len*0.5;
    s.a=vec3f(-sin(a),0.0,cos(a))*0.004;
    s.p=q.pos+s.b;
    s.alb=q.color*(0.64+0.59*r.z);
  }else{
    let j=i%138u;
    if(q.kind==2u && j>=12u && (j-12u)%9u==8u){
      let k=f32(q.seed%8192u)+2.39996*f32(i/138u);
      let m=f32((j-12u)/9u);
      let u=0.14+0.82*(m+h33(vec3f(m,k,13.0)).z*0.51)/14.0;
      let a=k+2.39996*m;
      s.p=stipe(q,k,t,u)+vec3f(cos(a),0.4,sin(a))*0.024;
      s.a=vec3f(-sin(a),0.0,cos(a))*0.023;
      s.b=vec3f(cos(a),0.74,sin(a))*0.039;
      s.alb=vec3f(0.45,0.38,0.051);
    }else{
      s.shape=9u;
      let b=ribbon(q,i,vec2f(-1,-1),t);
      s.a=(ribbon(q,i,vec2f(1,-1),t)-b)*0.5;
      s.b=(ribbon(q,i,vec2f(-1,1),t)-b)*0.5;
      s.p=b+s.a+s.b;
      s.alb=q.color*(0.84+0.28*r.z);
    }
  }
  s.n=normalize(cross(s.a,s.b)+vec3f(0.0,1e-8,0.0));
  s.rough=0.39;s.thru=0.51;s.open=0.76;return s;
}
fn scene_alive(q: Alive, i: u32, n: u32, t: f32) -> Soft {
  var s: Soft; s.cover = 0.35; s.alpha = 0.0; s.p = q.pos; s.a = vec3f(0.001); s.body = vec3f(2.2, 2.3, 2.3); /* the tip is under water now */ if (q.color.x > 4.5) { return s; } let P = q.par.x; let turn = floor(t / P - q.par.y); let since = fract(t / P - q.par.y) * P; let R = 0.0026 * q.par.w; let H = q.par.z; let T = sqrt(H / 4.905); let id = f32(q.seed);
  if (i == 0u) { /* what gathers at the tip: slow at first sight, and it draws a neck just before it goes */ let g = pow(clamp((since - 0.05 * P) / (0.95 * P), 0.0, 1.0), 0.3333); let neck = smoothstep(0.97, 1.0, since / P); let r = R * max(g, 0.25); s.p = q.pos - vec3f(0.0, r * (0.6 + 1.1 * neck), 0.0); s.a = vec3f(r, 0.0, 0.0); s.b = vec3f(0.0, r * (1.0 + 0.9 * neck), 0.0); s.a = vec3f(r * 1.2); s.b = vec3f(0.0); s.alpha = 0.55 * g; return s; }
  if (i <= 2u) { /* in the air: as long as it flies while one looks */ if (since > T) { return s; } let y = 4.905 * since * since; let len = max(9.81 * since * 0.007, R); s.p = q.pos - vec3f(0.0, y + R, 0.0); let to = normalize(cross(vec3f(0.0, 1.0, 0.0), s.p - EYE + vec3f(1e-4, 0.0, 0.0))); s.a = to * R * select(1.15, 0.5, i == 2u); s.b = vec3f(0.0, -len * select(1.0, 0.7, i == 2u), 0.0); s.body *= select(1.0, 1.8, i == 2u); s.alpha = 0.8 * min(1.0, 2.0 * R / len + 0.25); return s; }
  /* the burst. On sand there is hardly one; on hard ground it flies flat, out of water it rises */ let u = since - T; if (u < 0.0 || q.color.x > 3.5) { return s; } let w = h33(vec3f(f32(i), id, turn)); let wet = q.color.x > 1.5; let v0 = min(sqrt(H), 2.2); let up = v0 * select(0.35 + 0.35 * w.y, 0.55 + 0.45 * w.y, wet); let life = up / 4.905; if (u > life) { return s; } let a = (f32(i) + w.x) * 1.0472; let out = v0 * select(0.55, 0.22, wet) * (0.5 + w.z);
  s.p = q.pos + vec3f(cos(a) * out * u, -H + 0.004 + up * u - 4.905 * u * u, sin(a) * out * u); s.a = vec3f(R * (0.22 + 0.25 * w.z)); s.alpha = 0.55; return s; }
