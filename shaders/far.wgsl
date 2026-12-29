// Shared visibility and tangent Gaussian reconstruction. All positions relative to the eye.
struct Ring { origin: vec4f, phase: vec4f }
struct Frame {
    right: vec4f, up: vec4f, forward: vec4f, sun: vec4f, settings: vec4f,
    rings: array<Ring,16>
}
struct Sample { height:f32, pigment:u32, variance:f32, key:u32 }
@group(0) @binding(0) var<uniform> cam:Frame;
@group(0) @binding(1) var<storage,read> samples:array<Sample>;
@group(0) @binding(2) var bed:texture_2d<f32>;
@group(0) @binding(3) var grains:texture_2d<f32>;

fn project(p:vec3f)->vec4f {
    return vec4f(dot(p,cam.right.xyz)*cam.right.w,dot(p,cam.up.xyz)*cam.up.w,0.035,dot(p,cam.forward.xyz));
}
fn idx(i:u32, q:vec2i)->u32 {
    let k=vec2u(vec2i(cam.rings[i].phase.xy)+q+164)%164u;
    return i*26896u+k.y*164u+k.x;
}
struct Site { p:vec3f, n:vec3f, albedo:vec3f, variance:f32 }
fn site(i:u32,q:vec2i)->Site {
    let r=cam.rings[i].origin;
    let a=samples[idx(i,q)];
    let x=vec2i(1,0);
    let z=vec2i(0,1);
    let dx=samples[idx(i,q-x)].height-samples[idx(i,q+x)].height;
    let dz=samples[idx(i,q-z)].height-samples[idx(i,q+z)].height;
    let u=r.xz+vec2f(q)*r.w;
    let c=unpack4x8unorm(a.pigment).xyz;
    let drop=dot(u,u)/12742000.;
    return Site(vec3f(u.x,r.y+a.height-drop,u.y),normalize(vec3f(dx,2.*r.w,dz)),c*c,a.variance);
}
fn light(a:Site)->vec3f {
    let n=normalize(a.n);
    let l=dot(n,cam.sun.xyz);
    let sky=vec3f(0.32,0.39,0.51)*(0.62+0.38*n.y);
    // An unresolved distribution of slopes still catches light across the terminator.
    let diffuse=0.5*(l+sqrt(l*l+a.variance*(1.-l*l)));
    let direct=mix(vec3f(1.58,0.69,0.32),vec3f(1.31,1.19,1.03),cam.sun.y);
    return a.albedo*(sky+direct*diffuse);
}
struct V {
    @builtin(position) pos:vec4f,
    @location(0) rgb:vec3f,
    @location(1) q:vec2f,
    @location(2) share:f32,
}
fn cell(k:u32)->vec2i { return vec2i(i32(k%161u),i32(k/161u))-80; }
@vertex fn ground(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->V {
    let q=cell(k);
    let a=site(i,q);
    let dist=max(abs(a.p.x),abs(a.p.z))/cam.rings[i].origin.w;
    var p=a.p;
    var c=light(a);
    if i<15u && dist>55. {
        let b=site(i+1u,(q>>vec2u(1))+vec2i(cam.rings[i+1u].phase.zw));
        let w=smoothstep(55.,76.,dist);
        p=mix(p,b.p,w);
        c=mix(c,light(b),w);
        if w>=1. {p=b.p;}
    }
    return V(project(p),c,vec2f(0.),1.);
}
@fragment fn solid(v:V)->@location(0) vec4f {return vec4f(v.rgb,1.);}

const TRI=array<vec2f,3>(vec2f(0.,2.),vec2f(-1.732051,-1.),vec2f(1.732051,-1.));
@vertex fn grain(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->V {
    let q=cell(k/3u);
    let a=site(i,q);
    let step=cam.rings[i].origin.w;
    let dist=max(abs(a.p.x),abs(a.p.z))/step;
    var w=1.-smoothstep(55.,76.,dist);
    if i>0u { w*=smoothstep(27.5,38.,dist); }
    if cam.settings.x==1. {w*=1.-smoothstep(3.,6.,length(a.p));}
    if w<=0. || dot(a.n,a.p)>0.12*length(a.p) {
        return V(vec4f(0.,0.,-1.,1.),vec3f(0.),vec2f(0.),0.);
    }
    let key=samples[idx(i,q)].key;
    let noise=unpack4x8unorm(key)-0.5;
    let t=normalize(vec3f(a.n.y,-a.n.x,0.));
    let b=cross(t,a.n);
    let c=TRI[k%3u];
    let jitter=0.38*noise.xy;
    let delta=(c*1.75+jitter)*step;
    let p=a.p+t*delta.x+b*delta.y;
    // Relax the occlusion test by a fraction of a cell. The true bed owns depth.
    var clip=project(p);
    clip.z*=1.+0.38*step/max(0.035,clip.w);
    var s=a;
    s.albedo*=1.+noise.z*0.23;
    s.n+=0.11*(noise.x*t+noise.w*b);
    return V(clip,light(s),c,w);
}
@fragment fn soft(v:V)->@location(0) vec4f {
    let r=dot(v.q,v.q);
    if r>1. {discard;}
    return vec4f(v.rgb,1.)*((exp(-4.2*r)-0.015)*v.share);
}

// The lamp stress case. One filtered point per emitter. In the plane below,
// integrate a regular comb of pools by its first three Fourier harmonics.
@vertex fn lamp(@builtin(vertex_index) k:u32)->V {
    let j=k/3u;
    let p=vec3f((f32(j%50u)-24.5)*22.,8.,-22.*f32(j/50u)-20.)-cam.rings[0].origin.xyz;
    var clip=project(p);
    let radius=0.21*cam.forward.w/max(1.,clip.w);
    let sigma=sqrt(radius*radius+0.65);
    let c=TRI[k%3u];
    clip.x+=c.x*3.*sigma*clip.w*2./cam.settings.z;
    clip.y+=c.y*3.*sigma*clip.w*2./cam.settings.w;
    return V(clip,vec3f(1.,0.68,0.32)*86.*radius*radius/(sigma*sigma),c,1.);
}
@fragment fn point(v:V)->@location(0) vec4f {
    return vec4f(v.rgb*exp(-4.5*dot(v.q,v.q)),0.);
}
@vertex fn screen(@builtin(vertex_index) k:u32)->@builtin(position) vec4f {
    let q=vec2f(f32((k<<1u)&2u),f32(k&2u));
    return vec4f(q*2.-1.,0.,1.);
}
fn pools(q:vec2f, footprint:vec2f)->f32 {
    let p=(q-vec2f(11.,-20.))*(6.283185/22.);
    let s=0.5*(vec2f(16.)+footprint*footprint/12.)*0.081567;
    let f=1.+2.*(cos(p)*exp(-s)+cos(2.*p)*exp(-4.*s)+cos(3.*p)*exp(-9.*s));
    return 0.2077*f.x*f.y;
}
@fragment fn finish(@builtin(position) pix:vec4f)->@location(0) vec4f {
    let uv=(pix.xy-0.5*cam.settings.zw)*vec2f(1.,-1.)/cam.forward.w;
    let dir=normalize(cam.forward.xyz+cam.right.xyz*uv.x+cam.up.xyz*uv.y);
    let at=vec2i(pix.xy);
    let a=textureLoad(bed,at,0);
    let g=textureLoad(grains,at,0);
    var sky=mix(vec3f(0.87,0.71,0.58),vec3f(0.19,0.38,0.69),smoothstep(-0.04,0.78,dir.y));
    var color=mix(sky,a.rgb,a.a);
    let local=g.rgb/max(0.00001,g.a);
    if cam.settings.x==1. {color=mix(color,local,smoothstep(0.,1.6,g.a));}
    if cam.settings.x==2. {color=mix(sky,local,smoothstep(0.,0.1,g.a));}
    let eye=cam.rings[0].origin.xyz;
    let p=eye.xz+dir.xz*eye.y/max(0.0001,-dir.y);
    let width=fwidth(p);
    if cam.settings.x==3. {
        let inside=1.-smoothstep(vec2f(539.,1089.),vec2f(561.,1111.)+width,abs(p-vec2f(0.,-1109.)));
        let road=vec3f(0.011,0.012,0.016)+vec3f(0.36,0.22,0.08)*pools(p,width)*inside.x*inside.y;
        color=select(vec3f(0.007,0.011,0.024),road,dir.y<0.)+g.rgb;
    }
    if cam.settings.y>0. {return vec4f(color,1.);}
    return vec4f(pow(max(color,vec3f(0.)),vec3f(1./2.2)),1.);
}
