// One picture of the built world and the open land (meet.rs). The two meet by
// depth. The land comes lit by its own sun and sky (far.wgsl). The same sun
// and sky are given here to what the near picture draws.
struct Meet {
    eye:vec4f, right:vec4f, up:vec4f, forward:vec4f, sun:vec4f,
    cascades:array<vec4f,4>, info:vec4f,
    lips:array<vec4f,8>, dims:array<vec4f,8>, grid:vec4f,
}
@group(1) @binding(0) var<uniform> mt:Meet;
@group(1) @binding(1) var near_light:texture_2d<f32>;
@group(1) @binding(2) var near_albedo:texture_2d<f32>;
@group(1) @binding(3) var near_normal:texture_2d<f32>;
@group(1) @binding(4) var near_memo:texture_2d<u32>;
@group(1) @binding(5) var land_light:texture_2d<f32>;
@group(1) @binding(6) var land_normal:texture_2d<f32>;
@group(1) @binding(7) var land_depth:texture_depth_2d;
@group(1) @binding(8) var sun_maps:texture_depth_2d_array;
@group(1) @binding(9) var sun_compare:sampler_comparison;
@group(1) @binding(10) var<storage,read> heights:array<f32>;

fn ground_at(p:vec2f)->f32 {
    let q=clamp((p-mt.grid.xy)/mt.grid.z,vec2f(0.0),vec2f(62.999));
    let i=vec2u(q);
    let f=q-floor(q);
    let k=i.x+64u*i.y;
    return mix(mix(heights[k],heights[k+1u],f.x),mix(heights[k+64u],heights[k+65u],f.x),f.y);
}

@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    return vec4f(f32(i&1u)*4.0-1.0,f32(i>>1u)*4.0-1.0,0.0,1.0);
}
fn unfold(u:u32)->vec3f {
    let e=unpack2x16snorm(u);
    var v=vec3f(e,1.0-abs(e.x)-abs(e.y));
    let t=max(-v.z,0.0);
    v.x+=select(t,-t,v.x>=0.0);
    v.y+=select(t,-t,v.y>=0.0);
    return normalize(v);
}
// What the land and the plain solids far off leave of the sun.
fn land_sun(p:vec3f,n:vec3f)->f32 {
    let r=length(p);
    var i=0u;
    for (;i<3u;i++) {if r<mt.cascades[i].z*0.96 {break;}}
    let m=mt.cascades[i];
    let right=normalize(cross(mt.sun.xyz,vec3f(0.,1.,0.)));
    let up=cross(right,mt.sun.xyz);
    let q=p+m.w*(n*1.24+mt.sun.xyz*0.52);
    let uv=(vec2f(dot(q,right),dot(q,up))+m.xy)/m.z*vec2f(0.5,-0.5)+0.5;
    let z=0.5+dot(q,mt.sun.xyz)/50000.;
    let d=vec2f(0.56,0.24)/1536.;
    let o=vec2f(-d.y,d.x);
    return 0.25*(textureSampleCompareLevel(sun_maps,sun_compare,uv+d,i32(i),z)+
        textureSampleCompareLevel(sun_maps,sun_compare,uv-d,i32(i),z)+
        textureSampleCompareLevel(sun_maps,sun_compare,uv+o,i32(i),z)+
        textureSampleCompareLevel(sun_maps,sun_compare,uv-o,i32(i),z));
}
// Sun and sky on a surface of the near picture. Its shadows from what is
// built come from the solids themselves.
fn daylight(p:vec3f,n:vec3f,albedo:vec3f)->vec3f {
    let low=1.-smoothstep(0.05,0.71,mt.sun.y);
    let sunlight=mix(vec3f(4.95,4.55,3.84),vec3f(5.1,2.56,1.19),low)*smoothstep(-0.007,0.07,mt.sun.y);
    let ambient=mix(vec3f(0.28,0.36,0.49),vec3f(0.129,0.161,0.309),low);
    let day=smoothstep(-0.15,0.14,mt.sun.y)*0.995+0.005;
    var sky=0.;
    var reach=false;
    var lit=vec3f(0.);
    if p.y>ground_at(p.xz)-0.3 {sky=0.55+0.45*n.y;reach=true;}
    for(var j=0u;j<u32(mt.info.x);j++) {
        let lip=mt.lips[j];
        let dim=mt.dims[j];
        let q=p-lip.xyz;
        if reach && q.y>-0.25 {continue;}
        if abs(q.x)>lip.w+1.5 || q.z>1.5 || q.z< -dim.x-dim.z-2. {continue;}
        reach=true;
        let below=max(0.,-q.z-dim.x);
        // the open part over the flight, aimed at under its lintel
        let aim=lip.xyz+vec3f(clamp(q.x,-lip.w*0.5,lip.w*0.5),select(0.3,-1.1,below>0.),
            clamp(q.z,-dim.x+0.8,-0.6));
        let to=aim-p;
        let l=normalize(to);
        let area=2.*lip.w*dim.x*max(l.y,0.12);
        var direct=area/(area+dot(to,to)*1.6)*max(0.,0.3+0.7*dot(n,l));
        // Inside the cut nothing stands between: it is a straight passage.
        // Only what lies beside it has to feel its way.
        let inside=abs(q.x)<lip.w+0.1 && q.y<0.;
        if direct>0.004 && !inside {direct*=vis(p+n*0.03,aim,32);}
        sky=max(sky,direct+0.11*exp(-below*0.3)*(0.6+0.4*abs(n.y)));
    }
    if !reach {return vec3f(0.);}
    lit=albedo*ambient*sky*day;
    let ndl=dot(n,mt.sun.xyz);
    if ndl>0. && sunlight.g>0. {
        var seen=land_sun(p-mt.eye.xyz,n);
        if seen>0. {seen*=vis(p+n*0.03,p+mt.sun.xyz*16.,48);}
        lit+=albedo*sunlight*ndl*seen/3.14159;
    }
    return lit;
}
// From under the ground the land and the sky are seen through an opening or
// not at all, however the plain heights of the land lie.
fn through(d:vec3f)->bool {
    if mt.info.w<0.5 {return true;}
    for(var j=0u;j<u32(mt.info.x);j++) {
        let lip=mt.lips[j];
        let t=(lip.y-mt.eye.y)/d.y;
        if t<=0. {continue;}
        let q=mt.eye.xyz+d*t-lip.xyz;
        if abs(q.x)<lip.w+0.3 && q.z<0.6 && q.z> -mt.dims[j].x-0.3 {return true;}
    }
    return false;
}
// The walls and floor of a cut lie under the ground and are to be seen.
fn in_cut(p:vec3f)->bool {
    for(var j=0u;j<u32(mt.info.x);j++) {
        let lip=mt.lips[j];
        let q=p-lip.xyz;
        if abs(q.x)<lip.w+0.6 && q.z<0.6 && q.z> -mt.dims[j].x-mt.dims[j].z-0.6 {return true;}
    }
    return false;
}
@fragment fn fs(@builtin(position) pix:vec4f)->@location(0) vec4f {
    let at=vec2i(pix.xy);
    let uv=pix.xy/mt.info.yz*2.-1.;
    let d=normalize(mt.forward.xyz+mt.right.xyz*uv.x*mt.right.w-mt.up.xyz*uv.y*mt.up.w);
    let near=textureLoad(near_light,at,0);
    let far=abs(near.a);
    var none=far>59.9 && near.a>0.;
    // A pixel the near picture could only fill from a neighbour (shade.wgsl)
    // has no stuff of its own to light. Underground that dark is right; in
    // the open it stood as a ragged black slab round everything far off.
    // Where the land or the ground lies behind it, that is shown. Against
    // the sky it stays: that is how thin steel far off shows at all.
    let memo=textureLoad(near_memo,at,0);
    if !none && mt.info.w<0.5 && memo.x==0u && (memo.y&0x80000000u)!=0u && textureLoad(near_albedo,at,0).w<0.004 {
        let p=mt.eye.xyz+d*far;
        let sky=textureLoad(land_depth,at,0)==0.;
        none=!in_cut(p) && (!sky || p.y-ground_at(p.xz)<1.2);
    }
    let depth=textureLoad(land_depth,at,0);
    var land=1e9;
    if depth>0. {land=0.035/(depth*max(1e-4,dot(d,mt.forward.xyz)));}
    // the land seen from beneath is the ground itself: nothing to show
    // Only from under the ground: from above, the steep far side of a rim
    // leans away from the eye too, and was left black.
    let under=mt.info.w>0.5 && depth>0. && dot(textureLoad(land_normal,at,0).xyz,d)>0.02;
    // What lies under the ground outside a cut cannot be seen from over it,
    // wherever the far land happens to be drawn.
    let at_near=mt.eye.xyz+d*far;
    let deep=ground_at(at_near.xz)-at_near.y;
    let buried=!none && !in_cut(at_near) && depth>0. && deep>0.1;
    if !under && (land<far-0.02 || none || buried) && through(d) {
        return vec4f(textureLoad(land_light,at,0).rgb,min(land,60000.));
    }
    if none {return near;}
    var albedo=vec3f(0.);
    var n=vec3f(0.,1.,0.);
    if memo.x!=0u {
        let c=vec3f(f32(memo.y&2047u)/2047.,f32((memo.y>>11u)&2047u)/2047.,f32(memo.y>>22u)/1023.);
        albedo=c*c;
        n=unfold(memo.z);
    } else {
        let a=textureLoad(near_albedo,at,0);
        if a.w<0.004 {return near;}
        albedo=a.rgb/a.w;
        n=normalize(textureLoad(near_normal,at,0).xyz);
    }
    if dot(n,d)>0. {n=-n;}
    return vec4f(near.rgb+daylight(mt.eye.xyz+d*far,n,albedo),near.a);
}
