// Far surface producer and outdoor light pass. All geometry is eye-relative.
struct Ring { origin:vec4f, phase:vec4f }
struct Frame {
    right:vec4f, up:vec4f, forward:vec4f, sun:vec4f, settings:vec4f,
    rings:array<Ring,16>, local:vec4f, region:vec4f, road:vec4f, mode:vec4f,
    cascades:array<vec4f,4>, weather:vec4f,
    // x: radius round the eye where the loose ground (loose.wgsl) is drawn;
    // y: how far it draws the salt crust
    loose:vec4f
}
struct Sample { elevation:f32, pigment:u32, variance:f32, key:u32 }
struct Body { centre:vec4f, half_size:vec4f, pigment:vec4f, rot:vec4f }
struct Opening {lip:vec4f,dim:vec4f}
@group(0) @binding(3) var<storage,read> openings:array<Opening>;
@group(0) @binding(4) var<storage,read> feet:array<vec4f>;
fn opening(p:vec3f,margin:f32)->bool {
    for(var j=0u;j<u32(cam.weather.z);j++){
        let o=openings[j];
        let q=p-o.lip.xyz;
        if abs(q.x)<o.lip.w+0.045+margin && q.z<margin && q.z> -o.dim.x-0.04-margin {return true;}
    }
    return false;
}
fn spin(q:vec4f,p:vec3f)->vec3f {
    return p+2.*cross(q.xyz,cross(q.xyz,p)+q.w*p);
}
@group(0) @binding(0) var<uniform> cam:Frame;
@group(0) @binding(1) var<storage,read> samples:array<Sample>;
@group(0) @binding(2) var<storage,read> bodies:array<Body>;
@group(1) @binding(0) var<storage,read_write> built:array<Splat>;
@group(1) @binding(0) var albedo:texture_2d<f32>;
@group(1) @binding(1) var normals:texture_2d<f32>;
@group(1) @binding(2) var params:texture_2d<f32>;
@group(1) @binding(3) var masks:texture_2d<f32>;
@group(1) @binding(4) var depth_buffer:texture_depth_2d;
@group(1) @binding(5) var shade_map:texture_depth_2d_array;
@group(1) @binding(6) var compare:sampler_comparison;

fn project(p:vec3f)->vec4f {
    return vec4f(dot(p,cam.right.xyz)*cam.right.w,dot(p,cam.up.xyz)*cam.up.w,0.035,dot(p,cam.forward.xyz));
}
fn lamp_clip(p:vec3f)->vec4f {
    let v=p-cam.right.xyz*0.19+cam.up.xyz*0.22;
    return vec4f(dot(v,cam.right.xyz),dot(v,cam.up.xyz),0.035,dot(v,cam.forward.xyz));
}
fn sun_clip(p:vec3f,i:u32)->vec4f {
    if i==4u {return lamp_clip(p);}
    let r=normalize(cross(cam.sun.xyz,vec3f(0.,1.,0.)));
    let u=cross(r,cam.sun.xyz);
    let m=cam.cascades[i];
    return vec4f((vec2f(dot(p,r),dot(p,u))+m.xy)/m.z,0.5+dot(p,cam.sun.xyz)/50000.,1.);
}
fn idx(i:u32,q:vec2i)->u32 {
    let k=vec2u(vec2i(cam.rings[i].phase.xy)+q+164)%164u;
    return i*26896u+k.y*164u+k.x;
}
struct Site {p:vec3f,n:vec3f,c:vec3f,rough:f32,info:vec3f,cover:vec2f}
fn site(i:u32,q:vec2i)->Site {
    let r=cam.rings[i].origin;
    let a=samples[idx(i,q)];
    let x=vec2i(1,0);
    let z=vec2i(0,1);
    let west=samples[idx(i,q-x)].elevation;
    let east=samples[idx(i,q+x)].elevation;
    let dx=west-east;
    let south=samples[idx(i,q-z)].elevation;
    let north=samples[idx(i,q+z)].elevation;
    let dz=south-north;
    let u=r.xz+vec2f(q)*r.w;
    let c=unpack4x8unorm(a.pigment);
    let bits=unpack4x8unorm(a.key);
    let n=normalize(vec3f(dx,2.*r.w,dz));
    // Filter steep silhouettes at the pitch of the chart before projecting.
    let edge=smoothstep(0.55,2.8,r.w)*smoothstep(0.7,2.1,length(vec2f(dx,dz))/r.w);
    let y=mix(a.elevation,0.25*(west+east+south+north),edge*0.53);
    var p=vec3f(u.x,r.y+y-dot(u,u)/12742000.,u.y);
    p+=overhang(a.elevation,n,bits.w,r.w);
    // Sand compacts under a sole. The cast, surface and splats all use
    // this displaced vertex. The fine tread stays in the material pass.
    if i<=2u && c.a<0.4 && bits.z<0.5 && feet[1].x>0.5 {
        let at=cam.local.xyz+p;
        let base=cam.region.xyz*8.;
        var dent=0.;
        for(var j=0u;j<u32(feet[1].x);j++) {
            let b=2u+j*4u;
            let off=at-(feet[b].xyz-base);
            if dot(off,off)>0.05 {continue;}
            let f=feet[b+1u].xyz;
            let step0=vec2f(dot(off,cross(f,feet[b+2u].xyz)),dot(off,f));
            let shape=length(vec2f(step0.x,max(0.,abs(step0.y)-0.072)));
            dent=max(dent,(1.-smoothstep(0.025,0.089,shape))*feet[b+1u].w);
        }
        p.y-=dent*1.85*(1.-smoothstep(0.032,0.125,r.w));
    }
    return Site(p,n,c.rgb*c.rgb,0.71+0.13*c.a,vec3f(a.variance,bits.w,0.),vec2f(c.a,bits.z));
}
fn cell(k:u32)->vec2i {return vec2i(i32(k%161u),i32(k/161u))-80;}
fn terrain(i:u32,q:vec2i)->Site {
    let a=site(i,q);
    if i==15u {return a;}
    let pitch=cam.rings[i].origin.w;
    let dist=max(max(abs(a.p.x),abs(a.p.z))/pitch,f32(max(abs(q.x),abs(q.y)))-3.);
    if dist<=54. {return a;}
    let b=site(i+1u,(q>>vec2u(1))+vec2i(cam.rings[i+1u].phase.zw));
    if dist>=76. {return b;}
    let w=smoothstep(54.,76.,dist);
    return Site(mix(a.p,b.p,w),mix(a.n,b.n,w),mix(a.c,b.c,w),mix(a.rough,b.rough,w),mix(a.info,b.info,w),mix(a.cover,b.cover,w));
}

fn yaw(v:vec3f,a:f32)->vec3f {
    let c=cos(a);
    let s=sin(a);
    return vec3f(c*v.x+s*v.z,v.y,-s*v.x+c*v.z);
}
// The closed shell and its face splats share a parameterisation.
fn face(j:u32,side:u32,uv:vec2f)->Site {
    let b=bodies[j];
    let s=select(-1.,1.,side%2u==1u);
    let axis=side/2u;
    var q=vec3f(s,uv);
    var n=vec3f(s,0.,0.);
    if axis==1u {q=q.zxy;n=n.zxy;}
    if axis==2u {q=q.yzx;n=n.yzx;}
    let kind=b.half_size.w;
    let scale=b.half_size.xyz;
    if kind==1. {
        // A fractured pebble is wider at the buried base and has an oblique top.
        let bevel=mix(0.52,0.78,fract(b.centre.w*16.3));
        q=mix(q,normalize(q),bevel);
        q.x+=0.16*q.z-0.08*q.y;
        q.z*=1.-0.17*q.y;
        q.y+=0.19*q.x+0.16*q.z;
        n=normalize(0.41*n+q*0.59);
    }
    if kind==3. {
        q=mix(q,normalize(q),0.31);
        q.x+=0.21*q.z+0.14*q.y;
        q.z+=0.09*q.y;
        q.y+=0.08*q.x;
    }
    if kind==6. {
        // Sand banked by the wind: a low, lopsided heap, its foot buried.
        var e=normalize(q);
        e.x+=0.24*e.z*e.z-0.10;
        e.z+=0.13*e.x*e.y;
        let m=normalize(normalize(q)/scale);
        return Site(b.centre.xyz+yaw(e*scale,b.centre.w),yaw(m,b.centre.w),b.pigment.xyz,0.9,vec3f(0.,0.,6.),vec2f(0.,0.));
    }
    if kind>=4. {
        if kind==5. {
            let radial=q.xz/max(length(q.xz),1e-5);
            q=vec3f(radial.x,q.y,radial.y);
            if axis!=1u {n=vec3f(q.x,0.,q.z);}
        }
        return Site(b.centre.xyz+spin(b.rot,q*scale),spin(b.rot,n),b.pigment.xyz,
            select(0.82,0.46,kind==5.),vec3f(0.,0.,kind),vec2f(0.,0.));
    }
    let p=b.centre.xyz+yaw(q*scale,b.centre.w);
    return Site(p,normalize(yaw(n,b.centre.w)),b.pigment.xyz,0.8,vec3f(0.,0.,kind),vec2f(1.,0.));
}
const UV=array<vec2f,6>(vec2f(-1.,-1.),vec2f(-1.,1.),vec2f(1.,1.),vec2f(-1.,-1.),vec2f(1.,1.),vec2f(1.,-1.));
fn facet(j:u32,k:u32)->Site {
    let tile=(k/6u)%4u;
    let uv=UV[k%6u]*0.5+vec2f(f32(tile%2u),f32(tile/2u))-0.5;
    return face(j,k/24u,uv);
}
struct V {
    @builtin(position) pos:vec4f, @location(0) c:vec4f, @location(1) n:vec4f,
    @location(2) info:vec3f, @location(3) cover:vec2f, @location(4) hit:vec3f,
}
fn vertex(a:Site)->V {
    return V(project(a.p),vec4f(a.c,1.),vec4f(a.n,a.rough),a.info,a.cover,a.p);
}
@vertex fn ground(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->V {
    return vertex(terrain(i,cell(k)));
}
@vertex fn shell(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->V {
    return vertex(facet(i,k));
}
struct Caster { @builtin(position) pos:vec4f, @location(0) point:vec4f }
@vertex fn cast_land(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->Caster {
    let p=terrain(i%16u,cell(k)).p;
    return Caster(sun_clip(p,i/16u),vec4f(p,1.));
}
@vertex fn cast_shell(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->Caster {
    let p=facet(i%15000u,k).p;
    return Caster(sun_clip(p,i/15000u),vec4f(p,0.));
}
@fragment fn blocked(v:Caster){
    if v.point.w>0.5 && (opening(v.point.xyz,0.) || length(v.point.xz)<cam.loose.x) {discard;}
}
struct Output {@location(0) a:vec4f,@location(1) b:vec4f,@location(2) c:vec4f,@location(3) d:vec4f}
@fragment fn solid(v:V)->Output {
    // The stair cuts the ground and the sand banked on it.
    if (v.info.z<0.5 || v.info.z>5.5) && opening(v.hit,0.) {discard;}
    if v.info.z<0.5 && v.cover.x<0.55 {
        let out=length(v.hit.xz);
        if out<cam.loose.x-0.55 || (v.cover.y>0.85 && out<cam.loose.y-1.5) {discard;}
    }
    return Output(v.c,v.n,vec4f(v.info,0.),vec4f(0.,0.5,v.cover));
}

@compute @workgroup_size(64) fn generate(@builtin(global_invocation_id) t:vec3u) {
    let k=t.x;
    let first=u32(cam.mode.y);
    let total=(3u-first)*25921u;
    var a:Site;
    var radius=0.;
    var seed=0u;
    if k<total {
        let i=first+k/25921u;
        let q=cell(k%25921u);
        a=site(i,q);
        let pitch=cam.rings[i].origin.w;
        seed=samples[idx(i,q)].key&65535u;
        let dist=max(abs(a.p.x),abs(a.p.z))/pitch;
        let w=select(smoothstep(27.,38.,dist),1.,i==first)*(1.-smoothstep(54.,76.,dist));
        radius=pitch*w*(1.-smoothstep(3.,6.,length(a.p)));
        if opening(a.p,radius) {radius=0.;}
        if length(a.p.xz)<cam.loose.x+radius && a.cover.x<0.55 {radius=0.;}
    } else {
        let m=k-total;
        if m>=u32(cam.mode.w)*384u {return;}
        let uv=vec2f(f32(m%8u),f32((m/8u)%8u))*0.25-0.875;
        a=face(m/384u,(m/64u)%6u,uv);
        radius=min(0.092,length(bodies[m/384u].half_size.xyz)*0.14);
        if a.info.z>=2. {
            let h=bodies[m/384u].half_size.xyz;
            let side=(m%384u)/128u;
            let span=min(h[(side+1u)%3u],h[(side+2u)%3u]);
            radius=min(radius,span*0.095);
        }
        seed=(m%384u)*103u;
        if a.info.z>5.5 && opening(a.p,0.) {radius=0.;}
    }
    let noise=vec3f(pcg3(vec3u(seed,seed^783u,231u))&vec3u(255u))/255.-0.5;
    let tangent=normalize(cross(a.n,select(vec3f(0.,1.,0.),vec3f(1.,0.,0.),abs(a.n.y)>0.8)));
    let jitter=tangent*noise.x+cross(tangent,a.n)*noise.z;
    let n=normalize(a.n+jitter*0.19);
    var p=a.p+jitter*(radius*0.28)-normalize(a.p)*(radius*0.22);
    if radius<0.0005 {p=-cam.forward.xyz*100.;}
    let color=clamp(a.c*(1.+0.27*noise.y),vec3f(0.),vec3f(1.));
    built[k]=Splat(p,octE(n),pack4x8unorm(vec4f(sqrt(color),a.rough)),hdrE(a.info),
        pack4x8unorm(vec4f(0.,0.5,a.cover)),pack2x16float(vec2f(0.,radius*100.)));
}

struct LampV {@builtin(position) pos:vec4f,@location(0) rgb:vec3f,@location(1) q:vec2f,@location(2) share:f32}
const TRI=array<vec2f,3>(vec2f(0.,2.),vec2f(-1.732051,-1.),vec2f(1.732051,-1.));
// The lamp stress case. One filtered point per emitter. In the plane below,
// integrate a regular comb of pools by its first three Fourier harmonics.
@vertex fn lamp(@builtin(vertex_index) k:u32)->LampV {
    let j=k/3u;
    let p=vec3f((f32(j%50u)-24.5)*22.,8.,-22.*f32(j/50u)-20.)-cam.rings[0].origin.xyz;
    var clip=project(p);
    let radius=0.21*cam.forward.w/max(1.,clip.w);
    let sigma=sqrt(radius*radius+0.65);
    let c=TRI[k%3u];
    clip.x+=c.x*3.*sigma*clip.w*2./cam.settings.z;
    clip.y+=c.y*3.*sigma*clip.w*2./cam.settings.w;
    return LampV(clip,vec3f(1.,0.68,0.32)*86.*radius*radius/(sigma*sigma),c,1.);
}
@fragment fn point(v:LampV)->Output {
    return Output(vec4f(v.rgb*exp(-4.5*dot(v.q,v.q)),0.),vec4f(0.),vec4f(0.),vec4f(0.));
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

fn cascade(p:vec3f,n:vec3f,i:u32)->f32 {
    let texel=cam.cascades[i].w;
    let q=sun_clip(p+texel*(n*1.24+cam.sun.xyz*0.52),i);
    let uv=q.xy*vec2f(0.5,-0.5)+0.5;
    let delta=vec2f(0.56,0.24)*select(1.,1.9,i>=2u)/1536.;
    let ortho=vec2f(-delta.y,delta.x);
    return 0.25*(textureSampleCompareLevel(shade_map,compare,uv+delta,i32(i),q.z)+
        textureSampleCompareLevel(shade_map,compare,uv-delta,i32(i),q.z)+
        textureSampleCompareLevel(shade_map,compare,uv+ortho,i32(i),q.z)+
        textureSampleCompareLevel(shade_map,compare,uv-ortho,i32(i),q.z));
}
fn daylight(p:vec3f,n:vec3f)->f32 {
    let r=length(p);
    var i=0u;
    for (;i<3u;i++) {if r<cam.cascades[i].z*0.96 {break;}}
    let a=cascade(p,n,i);
    let w=smoothstep(0.71,0.96,r/cam.cascades[i].z);
    if w<=0. {return a;}
    if i==3u {return mix(a,1.,w);}
    return mix(a,cascade(p,n,i+1u),w);
}
// Visibility of the sky round the receiver, across multiple octaves of relief.
fn openness(p:vec3f,r:f32)->f32 {
    var blocked_sky=0.;
    for (var j=0u;j<3u;j++) {
        let l=min(15u,max(u32(cam.mode.y),u32(max(0.,ceil(log2(1.+r*0.65)))))+j*3u);
        let a=cam.rings[l].origin;
        let q=vec2i(round((p.xz-a.xz)/a.w));
        let radius=13.*a.w;
        var total=0.;
        for(var axis=0;axis<4;axis++){
            let k=q+array<vec2i,4>(vec2i(13,0),vec2i(-13,0),vec2i(0,13),vec2i(0,-13))[axis];
            let h=samples[idx(l,clamp(k,vec2i(-80),vec2i(80)))].elevation+a.y;
            total+=smoothstep(0.,1.6,(h-p.y)/radius);
        }
        blocked_sky=max(blocked_sky,total*0.25);
    }
    return 1.-0.78*blocked_sky;
}
fn sky_color(d:vec3f)->vec3f {
    let low=1.-smoothstep(0.04,0.68,cam.sun.y);
    let mu=max(0.,dot(d,cam.sun.xyz));
    let upper=mix(vec3f(0.057,0.235,0.59),vec3f(0.092,0.125,0.33),low);
    let haze=mix(vec3f(0.88,1.02,1.24),vec3f(1.18,0.414,0.211),low);
    let base=mix(upper,haze,exp(-5.1*max(0.,d.y)));
    let day=base+vec3f(1.,0.53,0.19)*(pow(mu,12.)*0.84+pow(mu,235.)*3.2);
    let night=mix(vec3f(0.00036,0.00068,0.00172),vec3f(0.003,0.0045,0.008),exp(-6.*max(0.,d.y)));
    return mix(night,day,smoothstep(-0.15,0.14,cam.sun.y));
}
fn firmament(d:vec3f,sky:vec3f)->vec3f {
    let v=vec3f(d.x*1.8,d.y*16.,d.z*3.);
    let mist=fbm(v+vec3f(0.71,4.2,0.44),5);
    let day=smoothstep(-0.15,0.14,cam.sun.y);
    let veil=smoothstep(0.025,0.26,mist)*smoothstep(0.,0.12,d.y)*day;
    let stars=d*275.;
    let centre=floor(stars)+cp(floor(stars));
    let starlight=pow(h13(centre),17.)*exp(-dot(stars-centre,stars-centre)*27.)*
        smoothstep(0.015,0.32,d.y)*(1.-day)*0.13;
    let mu=max(0.,dot(d,cam.sun.xyz));
    let dust=mix(vec3f(0.38,0.265,0.29),vec3f(0.82,0.83,0.88),smoothstep(0.1,0.8,cam.sun.y));
    return mix(sky,dust+max(mist,0.)*vec3f(0.78,0.53,0.39),veil*0.54)
        +vec3f(1.,0.74,0.39)*smoothstep(0.999982,0.999994,mu)*63.*smoothstep(-0.01,0.02,cam.sun.y)+starlight;

}
// Search the same local solids that contributed the lining and its depth.
// The target lies just above the shaft. A roof crossing rejects a sky ray.
fn reaches(p:vec3f,d:vec3f)->f32 {
    for(var j=0u;j<u32(cam.weather.w);j++){
        let b=bodies[j];
        let inv=vec4f(-b.rot.xyz,b.rot.w);
        let a=spin(inv,p-b.centre.xyz);
        let v=spin(inv,d);
        let k=1./select(v,vec3f(1e-7),abs(v)<vec3f(1e-7));
        let t=(-b.half_size.xyz-a)*k;
        let s=(b.half_size.xyz-a)*k;
        let lo=min(t,s);
        let hi=max(t,s);
        if max(0.002,max(lo.x,max(lo.y,lo.z)))<min(1.,min(hi.x,min(hi.y,hi.z))){return 0.;}
    }
    return 1.;
}
fn skylight(p:vec3f,n:vec3f)->f32 {
    for(var j=0u;j<u32(cam.weather.z);j++){
        let o=openings[j];
        let q=p-o.lip.xyz;
        if q.y>=0. || abs(q.x)>o.lip.w+0.38 || q.z>0.5 || q.z< -o.dim.x-o.dim.z-0.3 {continue;}
        let below=max(0.,-q.z-o.dim.x);
        let aperture=vec3f(-q.x,0.21-q.y,clamp(q.z+2.,-o.dim.x+1.,-0.5)-q.z);
        let bounce=exp(-below*0.7)/(1.+0.58*q.y*q.y);
        var direct=max(0.,dot(n,normalize(aperture)));
        // Reject the covered part of the passage before visiting each
        // primitive. At the lintel the ray must still be below the slab.
        if below>0. && q.y+aperture.y*below/aperture.z > -0.62 {direct=0.;}
        if direct>0. {direct*=reaches(p+n*0.025,aperture);}
        return clamp(0.00014+bounce*(0.44+0.56*direct),0.,1.);
    }
    return 1.;
}
struct Finish {color:vec3f,n:vec3f,rough:f32,ao:f32}
@fragment fn finish(@builtin(position) pix:vec4f)->@location(0) vec4f {
    let uv=(pix.xy-0.5*cam.settings.zw)*vec2f(1.,-1.)/cam.forward.w;
    let dir=normalize(cam.forward.xyz+cam.right.xyz*uv.x+cam.up.xyz*uv.y);
    let at=vec2i(pix.xy);
    let a=textureLoad(albedo,at,0);
    let eye=cam.rings[0].origin.xyz;
    let plane=eye.xz+dir.xz*eye.y/max(0.0001,-dir.y);
    let width=fwidth(plane);
    if cam.settings.x==3. {
        let inside=1.-smoothstep(vec2f(539.,1089.),vec2f(561.,1111.)+width,abs(plane-vec2f(0.,-1109.)));
        let road=vec3f(0.011,0.012,0.016)+vec3f(0.36,0.22,0.08)*pools(plane,width)*inside.x*inside.y;
        return vec4f(select(vec3f(0.007,0.011,0.024),road,dir.y<0.)+a.rgb,1.);
    }
    let sky=sky_color(dir);
    if a.w<0.001 {return vec4f(drift(dir,300.,firmament(dir,sky),smoothstep(-0.15,0.14,cam.sun.y)),1.);}
    let b=textureLoad(normals,at,0);
    let info=textureLoad(params,at,0).xyz/a.w;
    let mixin=textureLoad(masks,at,0).zw/a.w;
    let n=normalize(b.xyz);
    let r=0.035/max(1e-8,textureLoad(depth_buffer,at,0)*dot(dir,cam.forward.xyz));
    let p=dir*r;
    let size=r/cam.forward.w;
    let surf=surface(p,n,a.rgb/a.w,b.w/a.w,info,mixin,size);
    let low=1.-smoothstep(0.05,0.71,cam.sun.y);
    let day=smoothstep(-0.15,0.14,cam.sun.y);
    let sun=mix(vec3f(4.95,4.55,3.84),vec3f(5.1,2.56,1.19),low)*smoothstep(-0.007,0.07,cam.sun.y);
    let ambient=mix(vec3f(0.28,0.36,0.49),vec3f(0.129,0.161,0.309),low);
    let visible=daylight(p,n);
    let ao=openness(p,r)*surf.ao;
    let sky_light=ambient*ao*(0.55+0.45*surf.n.y)+vec3f(0.076,0.045,0.033)*(1.-surf.n.y*0.65);
    // A crust hollow can be below lip height and still be outdoors.
    // Only the lining and fittings can receive the passage's light.
    var access=1.;
    if info.z>3.5 && info.z<6.5 {access=skylight(p,n);}
    var light=surf.color*sky_light*access*(day*0.995+0.005)+sun*visible*ggx(surf.n,-dir,cam.sun.xyz,surf.color,surf.rough,0.,info.x);
    if cam.mode.z>0. && r<32. {
        let pos=cam.right.xyz*0.19-cam.up.xyz*0.22;
        let v=pos-p;
        let l=normalize(v);
        let angle=acos(clamp(dot(-l,normalize(cam.forward.xyz*8.-pos)),-1.,1.));
        let clip=lamp_clip(p+n*(0.003+size*1.25));
        let tc=clip.xy/clip.w*vec2f(0.5,-0.5)+0.5;
        let cone=textureSampleCompareLevel(shade_map,compare,tc,4,clip.z/clip.w);
        let power=cone*cam.mode.z*14.*beam(angle)/(dot(v,v)+0.02);
        light+=vec3f(1.,0.93,0.82)*power*ggx(surf.n,-dir,l,surf.color,surf.rough,0.,0.);
    }
    // The open-air branch of shade.wgsl, evaluated with the actual hit distance.
    let k=exp(-0.000105*r*access);
    let dust=mix(sky,vec3f(0.52,0.52,0.71),low*0.53*day);
    return vec4f(drift(dir,r,light*k+dust*(1.-k),day),1.);
}
