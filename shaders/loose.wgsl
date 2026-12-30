// The loose ground round the eye, as one fine mesh into the land's own targets:
// salt crust in plates and fragments over damp mud, sand as the simulation has
// it, and what flies above both.
// every step that has broken the ground near by: place and way; depth, reach,
// the seam near it (towards it, shorter the farther); a number of its own
@group(1) @binding(0) var<storage,read> breaks:array<vec4f>;
@group(1) @binding(1) var<storage,read> sand:array<i32>;
// for each base cell, up to four of them: their number from 1, or none
@group(1) @binding(2) var<storage,read> at_cell:array<vec4u>;

fn warped(q:vec2f)->vec2f {
    let b=u.lattice.zw*4;
    return q+0.085*vec2f(vn(b,q*3.,11u),vn(b,q*3.,12u))+0.02*vec2f(vn(b,q*12.,13u),vn(b,q*12.,14u));
}
// distance to the edge of the great polygon, and a number for that edge
fn polygon(x:vec2f)->vec2f {
    let q=warped(u.part.zw+x/POLY);
    let k=vec2i(floor(q));
    let f=fract(q);
    var a=10.;
    var b=10.;
    var ia=0u;
    var ib=0u;
    for(var z=-1;z<=1;z++){for(var i=-1;i<=1;i++){
        let h=lh(u.lattice.zw+k+vec2i(i,z),bitcast<u32>(u.snap.z)+46u);
        let d=vec2f(f32(i),f32(z))+0.15+unit2(h)*0.7-f;
        let r=dot(d,d);
        if r<a {b=a;ib=ia;a=r;ia=h;} else if r<b {b=r;ib=h;}
    }}
    return vec2f((sqrt(b)-sqrt(a))*0.76,unit1((ia^ib)*0x2c1b3c6du));
}
// noise on the lattice of the fragments, m cells to a fragment
fn grain(x:vec2f,m:i32,salt:u32)->f32 {return vn(u.lattice.xy*m,(u.part.xy+x/FRAG)*f32(m),salt);}
// only what the pixel can tell apart
fn seen(wave:f32,px:f32)->f32 {return 1.-smoothstep(0.3,0.9,px/wave);}

struct Crust {h:f32,mud:f32,rim:f32,lip:f32,soil:f32}
// one sector's own numbers
fn part(seed:u32,k:i32,n:i32,salt:u32)->f32 {return unit1(lh(vec2i(((k%n)+n)%n,i32(salt)),seed));}
// Where a boot came down the crust gives way in plates: cracks run out from
// the blow, the pieces between them hinge down into the mud with their outer
// edges standing, the middle is crumbs, and hair cracks run on to the rim.
fn give(x:vec2f,c:Crust,px:f32,j:u32)->Crust {
    var o=c;
    let a=breaks[j*3u];
    let b=breaks[j*3u+1u];
    let seed=u32(breaks[j*3u+2u].x);
    let depth=b.x;
    let reach=b.y;
    var d=x-a.xy;
    if dot(d,d)>reach*reach*10. {return o;}
    d+=vec2f(grain(x,2,86u),grain(x,2,87u))*0.018+vec2f(grain(x,5,96u),grain(x,5,97u))*0.005*seen(0.03,px)+vec2f(grain(x,13,88u),grain(x,13,89u))*0.004*seen(0.01,px);
    var q=vec2f(dot(d,vec2f(-a.w,a.z)),dot(d,a.zw)/1.3);
    // near a seam the plate is hollow underneath and breaks along it
    let near=length(b.zw);
    if near>0.01 {
        let toward=vec2f(dot(b.zw,vec2f(-a.w,a.z)),dot(b.zw,a.zw))/near;
        let along=vec2f(-toward.y,toward.x);
        q-=along*dot(q,along)*(0.45*near)-toward*max(0.,dot(q,toward))*0.25*near;
    }
    let rr=length(q);
    let n=i32(3u+seed%3u);
    var v=(atan2(q.y,q.x)/6.2831853+0.5)*f32(n);
    var k=i32(floor(v));
    let lo=(part(seed,k,n,1u)-0.5)*0.75;
    let hi=(part(seed,k+1,n,1u)-0.5)*0.75;
    if v<f32(k)+lo {k-=1;} else if v>f32(k+1)+hi {k+=1;}
    let sa=f32(k)+(part(seed,k,n,1u)-0.5)*0.75;
    let sb=f32(k+1)+(part(seed,k+1,n,1u)-0.5)*0.75;
    // turns wrap round
    if v-sa>f32(n)*0.5 {v-=f32(n);} else if sa-v>f32(n)*0.5 {v+=f32(n);}
    let side=min(abs(v-sa),abs(sb-v))*6.2831853/f32(n)*rr;
    let edge_r=reach*(0.55+0.85*part(seed,k,n,2u))+0.018*grain(x,3,90u);
    let soft=max(0.0025,px*1.2);
    // a hair crack of the kind that runs on: along the sector's sides
    let run=reach*(1.05+1.1*part(seed,k,n,3u)*part(seed,k,n,3u));
    let crack_w=max(0.0013,px*0.6);
    if depth<0.005 {
        // the crust bore: a few cracks and the dust scuffed off
        let thin=(1.-smoothstep(0.,crack_w,side))*(1.-smoothstep(reach*0.7,run*0.55,rr))*step(0.45,part(seed,k,n,4u));
        o.h-=0.003*thin*seen(0.008,px);
        o.lip=max(o.lip,0.5*thin*seen(0.008,px));
        o.soil=max(o.soil,0.16*(1.-smoothstep(0.05,0.11,length(q*vec2f(1.4,0.8)))));
        return o;
    }
    let outside=smoothstep(edge_r-soft,edge_r+soft,rr);
    if outside<1. {
        let t=clamp(rr/edge_r,0.,1.);
        // some pieces stay nearly where they were
        let fall=select(0.6+0.7*part(seed,k,n,5u),0.1,part(seed,k,n,6u)<0.2);
        // a second break across the larger pieces
        let cross_at=0.45+0.25*part(seed,k,n,7u)+0.09*grain(x,5,91u);
        let inner=1.-step(cross_at,t);
        let across=(v-sa)/max(0.2,sb-sa)-0.5;
        let skew=across*(part(seed,k,n,8u)-0.5)*0.055;
        // a slab hinges: flat, its outer edge levered up
        // one piece of each break is tipped right up on its outer side
        let tipped=select(0.,0.028,((k%n)+n)%n==i32((seed/7u)%u32(n)));
        var y=mix(-depth*fall,0.004+(0.024*part(seed,k,n,9u)+tipped)*min(1.,depth*40.),clamp((t-0.1)/0.9,0.,1.));
        y+=skew*t-inner*depth*fall*(0.15+0.3*part(seed,k,n,10u));
        // the crust's own skin rides on the slab, its knobs worn flatter
        y+=c.h*0.65;
        var gap=(0.003+0.012*(1.-t)*(1.-t))*(0.5+part(seed,k,n,11u))*min(1.,depth*45.);
        let between=min(side,abs(t-cross_at)*edge_r*select(1.,9.,part(seed,k,n,12u)<0.45));
        var open=1.-smoothstep(gap,gap+soft,between);
        var lip=(1.-smoothstep(gap+soft,gap+0.011+soft,between))*(1.-open);
        var mud=0.;
        // under the heel and ball: crumbs of the skin trodden into mud
        let middle=1.-smoothstep(0.27,0.38,t+0.13*grain(x,8,92u)+0.12*grain(x,3,98u));
        let crumb=grain(x,5,83u)*seen(0.026,px)+0.55*grain(x,13,84u)*seen(0.01,px);
        let bed=-depth*1.05-0.006;
        let lumps=bed+0.024*max(0.,crumb-0.05)*seen(0.02,px);
        y=mix(y,lumps,max(middle,open*(1.-0.25*t)));
        // a gap narrower than a pixel is not a black line drawn
        mud=max(middle*(1.-smoothstep(0.3,0.55,crumb)),open*smoothstep(0.95,0.5,t)*smoothstep(0.3,1.6,gap/px));
        o.h=mix(y,o.h,outside);
        o.mud=mix(max(mud,part(seed,k,n,13u)*0.6*smoothstep(0.2,0.6,grain(x,6,93u)+0.6-t)),o.mud,outside);
        o.lip=mix(max(lip*1.3,middle*smoothstep(0.3,0.5,crumb)),o.lip,outside);
        o.soil=mix(max(o.soil,0.55*(1.-t)*(1.-t)),o.soil,outside);
    }
    // round the hole: cracks outward, and crumbs thrown out
    let on=outside*(1.-smoothstep(run*0.6,run,rr));
    let thin=(1.-smoothstep(0.,crack_w,side))*on*step(0.35,part(seed,k,n,4u));
    o.h-=0.0045*thin*seen(0.008,px);
    o.mud=max(o.mud,0.3*thin*seen(0.004,px));
    let lie=outside*(1.-smoothstep(edge_r*1.02,edge_r*1.45,rr));
    let chip=smoothstep(0.46,0.62,grain(x,5,94u)+0.3*grain(x,13,95u))*lie*seen(0.022,px);
    o.h+=0.013*chip;
    o.lip=max(o.lip,chip*0.8);
    return o;
}
fn trodden(x:vec2f,c:Crust,px:f32)->Crust {
    var o=c;
    let i=u.cells.zw+vec2i(floor(u.cellpart.zw+x/BASE_CELL));
    var four=at_cell[wrap(i,BASE_N)];
    for(var j=0;j<4;j++) {
        if four[j]>0u {o=give(x,o,px,four[j]-1u);}
    }
    return o;
}
fn crust(x:vec2f,px:f32)->Crust {
    var q=u.part.xy+x/FRAG;
    q+=0.24*vec2f(grain(x,3,21u),grain(x,3,22u))+0.07*vec2f(grain(x,11,23u),grain(x,11,24u))*seen(0.012,px);
    let k=vec2i(floor(q));
    let f=fract(q);
    var a=10.;
    var b=10.;
    var cell=vec2i(0);
    var next_cell=vec2i(0);
    var site=vec2f(0.);
    for(var z=-1;z<=1;z++){for(var i=-1;i<=1;i++){
        let c=u.lattice.xy+k+vec2i(i,z);
        let o=vec2f(f32(i),f32(z))+0.15+unit2(lh(c,bitcast<u32>(u.snap.z)+3u))*0.7;
        let d=o-f;
        let r=dot(d,d);
        if r<a {b=a;next_cell=cell;a=r;cell=c;site=o;} else if r<b {b=r;next_cell=c;}
    }}
    let edge=(sqrt(b)-sqrt(a))*0.5*FRAG;
    let mid=(vec2f(k)+site-u.part.xy)*FRAG;
    let h=lh(cell,9u);
    let p=polygon(x);
    // along the seams of the polygons the crust has buckled into plates
    // that lean on one another
    let there=polygon(mid);
    var lift=0.;
    var lean=vec2f(0.);
    var old=0.;
    if there.x<0.11 && unit1(h)<0.55*smoothstep(0.1,0.6,there.y+0.25) {
        old=1.;
        lift=0.006+0.026*unit1(h*7919u);
        lean=(unit2(h*104729u)-0.5)*0.75;
    } else if unit1(h*31u)<0.015 {
        old=0.7;
        lean=(unit2(h*104729u)-0.5)*0.2;
        lift=-0.002;
    }
    // a wide pixel sees a wider, lower rim of the same bulk
    let wide=max(0.033,px*0.8);
    let ridge=exp(-p.x*p.x/(wide*wide));
    let crease=(1.-smoothstep(0.002,0.016,p.x))*seen(0.02,px);
    let tall=(0.014+0.042*p.y)*(0.75+0.5*grain(x,2,31u))*(0.033/wide);
    var y=tall*ridge*(1.-0.22*crease*grain(x,2,41u))
        +0.006*grain(x,1,32u)+0.0034*grain(x,4,33u)*seen(0.03,px)+0.0013*grain(x,9,34u)*seen(0.018,px);
    // a raised piece runs out to its edges, never a step a pixel can fall on
    let inward=smoothstep(0.,0.016+px*1.5,edge);
    y+=(lift+dot(lean,x-mid))*inward*seen(0.09,px);
    // fresh salt has grown over the crevices between old plates: a pale seam,
    // gone at the very joint so that nothing steps there
    let lip=old*0.45*inward*(1.-smoothstep(0.005,0.02+px,edge))*seen(0.02,px);
    return trodden(x,Crust(y,0.,ridge*(0.033/wide),lip,0.),px);
}
// thickness of the sand over what it was laid at, metres
fn sand_at(x:vec2f)->f32 {
    // a quadratic spline over 3 by 3 cells: its slope has no corners
    let q=u.cellpart.xy+x/SAND_CELL-0.5;
    let n=floor(q+0.5);
    let i=u.cells.xy+vec2i(n);
    let d=i-u.window.xy;
    if any(d<vec2i(1)) || any(d>=vec2i(SAND_N-1)) {return 0.;}
    let f=q-n;
    let wx=vec3f(0.5*(0.5-f.x)*(0.5-f.x),0.75-f.x*f.x,0.5*(0.5+f.x)*(0.5+f.x));
    let wy=vec3f(0.5*(0.5-f.y)*(0.5-f.y),0.75-f.y*f.y,0.5*(0.5+f.y)*(0.5+f.y));
    var sum=0.;
    for(var z=0;z<3;z++){
        let row=vec3f(f32(sand[wrap(i+vec2i(-1,z-1),SAND_N)]),f32(sand[wrap(i+vec2i(0,z-1),SAND_N)]),f32(sand[wrap(i+vec2i(1,z-1),SAND_N)]));
        sum+=dot(row,wx)*wy[z];
    }
    return (sum-REST)*1e-6;
}
struct Top {y:f32,salt:f32,drift:f32,c:Crust}
fn top(x:vec2f,px:f32)->Top {
    let g=ground_at(x);
    // the sand lies on the crust in tongues at its edge
    let salt=smoothstep(0.15,0.6,g.y);
    var drift=smoothstep(0.08,0.7,g.z+0.16*grain(x,1,51u)+0.06*grain(x,5,52u));
    var y=g.x;
    var c=Crust(0.,0.,0.,0.,0.);
    let s=sand_at(x);
    if salt>0. && drift<0.999 {
        c=crust(x,px);
        y+=salt*(1.-drift*0.8)*c.h;
    }
    // toward its edge the near sand calms to what lies beyond
    let far=smoothstep(NEAR*0.5,NEAR*0.97,length(x-u.eye.xz));
    y+=drift*(s*(1.-0.75*far)+0.0035);
    return Top(y,salt,drift,c);
}

// where a stair goes down into the ground there is none
fn cut(x:vec2f)->bool {
    for(var j=0u;j<8u;j++){
        let a=u.cuts[2u*j];
        let q=x-a.xz;
        if a.w>0. && abs(q.x)<a.w+0.045 && q.y<0. && q.y> -u.cuts[2u*j+1u].x-0.04 {return true;}
    }
    return false;
}
fn project(p:vec3f)->vec4f {
    return vec4f(dot(p,u.right.xyz)*u.right.w,dot(p,u.up.xyz)*u.up.w,0.035,dot(p,u.forward.xyz));
}
fn corner(k:u32,i:u32)->vec2f {
    // 1.5 cm over 7.68 m, 6 cm over 15.36 m, 24 cm over 61.44 m
    let n=select(256u,512u,i==0u);
    let step=array<f32,3>(0.015,0.06,0.24)[i];
    var first=u.snap.xy;
    if i==1u {first-=vec2f(3.84);}
    if i==2u {first=u.gust.zw;}
    return first+vec2f(f32(k%(n+1u)),f32(k/(n+1u)))*step;
}
struct V {@builtin(position) pos:vec4f,@location(0) x:vec2f,@location(1) p:vec3f}
fn lift(k:u32,i:u32)->V {
    let x=corner(k,i);
    let away=length(x-u.eye.xz);
    var y=ground_at(x).x;
    // the far ring's cells are too wide to carry the relief: light does
    if i<2u && away<NEAR+1.3 {y=top(x,max(0.004,away/u.forward.w)).y;}
    // the coarse ring lies a hair under the fine one where they overlap
    let p=vec3f(x.x-u.eye.x,y-u.eye.y-0.003*f32(i),x.y-u.eye.z);
    return V(project(p),x,p);
}
@vertex fn ground(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->V {return lift(k,i);}
@vertex fn shade_cast(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->@builtin(position) vec4f {
    let v=lift(k,i);
    // no shadow from over an opening
    // cast from a little under: its coarser grid must not shade itself
    let p=select(v.p-vec3f(0.,0.018,0.),v.p-vec3f(0.,40.,0.),cut(v.x));
    let r=normalize(cross(u.sun.xyz,vec3f(0.,1.,0.)));
    let q=cross(r,u.sun.xyz);
    let m=u.cascade;
    return vec4f((vec2f(dot(p,r),dot(p,q))+m.xy)/m.z,0.5+dot(p,u.sun.xyz)/50000.,1.);
}
@fragment fn blank(){}
struct Output {@location(0) a:vec4f,@location(1) b:vec4f,@location(2) c:vec4f,@location(3) d:vec4f}
@fragment fn solid(v:V)->Output {
    let g=ground_at(v.x);
    let out=length(v.p.xz);
    // sand is the near patch's alone; the crust goes on far out
    if out>u.eye.w || (out>NEAR && g.y<0.65) || g.w>0.55 || cut(v.x) {discard;}
    let dist=length(v.p);
    let slant=max(0.12,abs(v.p.y)/dist);
    let px=dist/u.forward.w/sqrt(slant);
    let t=top(v.x,px);
    // the slope from the neighbouring pixels: one look at the ground each
    let q=vec3f(v.x.x,t.y,v.x.y);
    var n=cross(dpdxFine(q),dpdyFine(q));
    n=normalize(n*select(-1.,1.,n.y>=0.)+vec3f(0.,1e-9,0.));
    let c=t.c;
    // dry crust: a dull, pale skin with dust in its hollows
    let broad=vn(u.lattice.zw,u.part.zw+v.x/POLY,61u);
    let dust=smoothstep(-0.25,0.55,grain(v.x,1,62u)+0.6*broad+0.45*grain(v.x,6,63u))*(1.-c.rim);
    var salt=mix(vec3f(0.50,0.485,0.455),vec3f(0.385,0.315,0.225),dust*0.8);
    salt=mix(salt,vec3f(0.70,0.69,0.66),c.rim*(0.55+0.45*grain(v.x,5,64u)));
    let knot=grain(v.x,13,65u)*seen(0.01,px);
    let crystal=grain(v.x,40,66u)*seen(0.0033,px);
    salt*=1.+0.12*knot+0.17*crystal+0.07*broad;
    salt+=smoothstep(0.55,0.85,crystal)*0.22*(0.3+c.rim);
    salt=mix(salt,vec3f(0.74,0.71,0.64),c.lip*0.7);
    salt=mix(salt,vec3f(0.27,0.215,0.15),c.soil*0.45);
    let mud=vec3f(0.125,0.103,0.08)*(1.+0.35*grain(v.x,8,67u)+0.25*crystal);
    var color=mix(salt,mud,c.mud);
    var rough=mix(0.74,0.6,c.mud);
    // sand: finer and paler in the troughs, coarse dark grains on the crests
    let calm=1.-smoothstep(NEAR*0.5,NEAR*0.97,out);
    let high=sand_at(v.x)/0.009*calm;
    let speck=unit1(lh(u.lattice.xy*52+vec2i(floor((u.part.xy+v.x/FRAG)*52.)),71u));
    var fine=vec3f(0.515,0.272,0.132)*(1.+0.05*grain(v.x,2,72u)+0.04*broad);
    fine*=mix(1.04,0.90,smoothstep(-0.5,0.9,high));
    let near=seen(0.0027,px);
    fine*=1.+near*(0.55*(speck-0.5)*(0.6+0.4*smoothstep(-0.2,0.8,high)));
    fine=mix(fine,vec3f(0.09,0.055,0.04),near*step(0.955-0.03*smoothstep(0.,1.,high),speck));
    fine=mix(fine,vec3f(0.80,0.62,0.44),near*step(speck,0.02));
    color=mix(color,fine,t.drift);
    rough=mix(rough,0.82,t.drift);
    // bare floor without either
    let pure=max(t.salt,t.drift);
    color=mix(vec3f(0.23,0.155,0.095)*(1.+0.4*knot),color,pure);
    color*=1.-0.35*c.mud*(1.-t.drift);
    // toward the end of the patch, the far ground's own flat look
    let end=smoothstep(u.eye.w*0.7,u.eye.w-0.5,out);
    n=normalize(mix(n,vec3f(0.,1.,0.),end*0.8));
    let rock=g.w;
    return Output(vec4f(color,1.),vec4f(n,rough),vec4f(0.,0.,7.,0.),vec4f(0.,0.5,rock,g.y));
}

// What flies. Grains hop low along the ground in streamers; a breaking crust
// throws up a little pale dust. Neither is remembered: each is a function of
// the clock.
struct Blow {
    // the eye in the wrapping box (x,z); how far the wind has run in it
    box:vec4f,
    // where the streamers are (along, across), clock
    gust:vec4f,
    light:vec4f, ambient:vec4f,
}
@group(2) @binding(0) var<uniform> blow:Blow;
const BOX=14.;
const GRAINS=150000u;
struct G {@builtin(position) pos:vec4f,@location(0) c:vec4f,@location(1) q:vec2f}
const QUAD=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(1.,1.),vec2f(-1.,-1.),vec2f(1.,1.),vec2f(-1.,1.));
fn none()->G {return G(vec4f(2.,2.,2.,1.),vec4f(0.),vec2f(0.));}
// a short bright thread from a to b (eye-relative), wide metres
fn thread(a:vec3f,b:vec3f,wide:f32,colour:vec3f,alpha:f32,v:u32)->G {
    var p=project(a);
    var q=project(b);
    if p.w<0.08 || q.w<0.08 {return none();}
    let height=u.forward.w*2./u.up.w;
    let size=vec2f(height*u.up.w/u.right.w,height);
    let d=(q.xy/q.w-p.xy/p.w)*size*0.5;
    let along=d/max(length(d),1e-4);
    let across=vec2f(-along.y,along.x);
    let true_px=wide*u.forward.w/p.w;
    let px=max(1.1,true_px);
    let c=QUAD[v];
    var o=mix(p,q,c.x*0.5+0.5);
    let off=across*c.y*px*0.5+along*c.x*px*0.5;
    o=vec4f(o.xy+off*2./size*o.w,o.zw);
    return G(o,vec4f(colour,alpha*sqrt(min(1.,true_px/px))),c);
}
@vertex fn grains(@builtin(vertex_index) v:u32,@builtin(instance_index) i:u32)->G {
    if i>=GRAINS {return puff(v,i-GRAINS);}
    let wind=u.wind.z;
    if wind<0.05 {return none();}
    let dir=u.wind.xy;
    let r=unit2(lh(vec2i(i32(i),1),201u));
    let s=unit2(lh(vec2i(i32(i),2),202u));
    let period=0.13+0.2*r.x*r.x;
    let turn=blow.gust.z/period+s.y;
    let f=fract(turn);
    let w=unit2(lh(vec2i(i32(i),i32(floor(turn))),203u));
    let speed=(1.9+1.3*s.x)*wind;

    // one run of the wind for all: each hop sets down a little to the side
    let at=fract(r*7.31+w*0.02+blow.box.zw-blow.box.xy+0.5)*BOX-0.5*BOX;
    let x=u.eye.xz+at;
    let g=ground_at(x);
    let supply=smoothstep(0.02,0.5,g.z)+0.22*g.y;
    let here=wind*wind_at(x);
    if s.x*0.9+0.1*r.y>supply*smoothstep(0.35,0.95,here) || g.w>0.6 {return none();}
    let tall=0.008+0.13*w.x*w.x*w.x;
    let y=g.x+tall*4.*f*(1.-f)+0.006;
    let p=vec3f(at.x,y-u.eye.y,at.y);
    let vel=vec3f(dir.x*speed,tall*4.*(1.-2.*f)/period,dir.y*speed);
    let colour=vec3f(0.72,0.49,0.30)*(1.05*blow.light.xyz+blow.ambient.xyz)*(0.8+0.5*w.y);
    // the box ends softly
    let fade=1.-smoothstep(3.8,6.9,length(at));
    // one in sixteen stands for the finer dust of its streamer: a soft wisp
    if i%16u==0u {return thread(p,p-vec3f(vel.x,0.,vel.z)*0.13,0.035+0.05*r.y,colour,0.09*fade,v);}
    return thread(p,p-vel*0.015,0.0014+0.0016*r.y,colour,0.7*fade,v);
}
fn puff(v:u32,i:u32)->G {
    let k=i/220u;
    let at=u.puffs[k];
    let age=u.wind.w-at.w;
    if age<0. || age>2.2 {return none();}
    let a=unit2(lh(vec2i(i32(i),3),204u));
    let b=unit2(lh(vec2i(i32(i),4),205u));
    let turn=a.x*6.2831853;
    let out=vec3f(cos(turn),0.,sin(turn))*(0.12+0.55*a.y*a.y);
    let gone=(1.-exp(-3.5*age))/3.5;
    let drift=vec3f(u.wind.x,0.,u.wind.y)*u.wind.z*age*age*0.35;
    // chips fly and fall back, the finest hangs
    let chip=step(0.8,b.x);
    let y=max(0.004,(0.25+0.9*b.y)*gone-chip*2.4*age*age+0.01);
    let p=at.xyz+out*gone*2.+drift*(1.-chip)+vec3f(0.,y,0.)-u.eye.xyz;
    let colour=mix(vec3f(0.42,0.36,0.27),vec3f(0.6,0.58,0.53),b.y)*(blow.light.xyz+blow.ambient.xyz);
    let size=mix(0.009+0.05*age,0.004+0.006*a.y,chip);
    let alpha=mix(0.13*(1.-age/2.2),0.9*(1.-smoothstep(0.5,0.8,age)),chip);
    return thread(p,p+vec3f(0.,0.002,0.),size,colour,alpha,v);
}
@fragment fn mote(v:G)->@location(0) vec4f {
    let r=abs(v.q.y);
    return vec4f(v.c.rgb,v.c.a*(1.-r*r)*(1.-0.5*abs(v.q.x)));
}

// Dust that hangs: thin over the ground where a gust runs, and streaming off
// the crests. Soft round clouds, lit by the sun, strongest against it.
@group(2) @binding(1) var<storage,read> crests:array<vec4f>;
const HAZE=420u;
const PLUME=110u;
struct D {@builtin(position) pos:vec4f,@location(0) c:vec4f,@location(1) q:vec2f,@location(2) rise:f32,@location(3) soft:f32}
fn nothing()->D {return D(vec4f(2.,2.,2.,1.),vec4f(0.),vec2f(0.),0.,1.);}
// a cloud at p (from the anchor), size metres, over ground at `floor_y`
fn cloud(p:vec3f,size:f32,stretch:f32,colour:vec3f,alpha:f32,floor_y:f32,v:u32)->D {
    let rel=p-u.eye.xyz;
    let dist=length(rel);
    if alpha<0.002 || dot(rel,u.forward.xyz)<0.3 {return nothing();}
    let toward=rel/dist;
    // drawn out along the wind
    var wind=vec3f(u.wind.x,0.,u.wind.y);
    wind-=toward*dot(wind,toward);
    var a=cross(toward,vec3f(0.,1.,0.));
    a=normalize(a+vec3f(1e-6,0.,0.));
    if length(wind)>0.2 {a=normalize(wind);}
    let b=normalize(cross(a,toward));
    let c=QUAD[v];
    let at=rel+a*c.x*size*stretch+b*c.y*size;
    // dust scatters forward: bright against the sun, dull with it behind
    let ahead=max(0.,dot(toward,u.sun.xyz));
    let lit=colour*(blow.light.xyz*(1.0+2.6*pow(ahead,5.))+blow.ambient.xyz*1.3);
    // not in one's face
    let fade=smoothstep(1.5,6.,dist);
    return D(project(at),vec4f(lit,alpha*fade),c,u.eye.y+at.y-floor_y,size*0.45);
}
@vertex fn dust(@builtin(vertex_index) v:u32,@builtin(instance_index) i:u32)->D {
    let wind=u.wind.z;
    if wind<0.05 {return nothing();}
    let dir=u.wind.xy;
    let across=vec2f(-dir.y,dir.x);
    let r=unit2(lh(vec2i(i32(i),5),211u));
    let s=unit2(lh(vec2i(i32(i),6),212u));
    if i<HAZE {
        let at=(fract(r*5.77+blow.box.zw*0.35-blow.box.xy*0.35+0.5)-0.5)*40.;
        let x=u.eye.xz+at;
        let g=ground_at(x);
        let here=wind*wind_at(x);
        let supply=smoothstep(0.1,0.6,g.z)+0.45*g.y;
        let size=0.35+1.1*s.x;
        let y=g.x+0.1+s.y*s.y*1.3;
        let colour=mix(vec3f(0.62,0.43,0.27),vec3f(0.66,0.62,0.54),g.y);
        let edge=1.-smoothstep(13.,20.,length(at));
        let alpha=0.085*supply*smoothstep(0.55,1.25,here)*edge;
        return cloud(vec3f(x.x,y,x.y),size,1.8,colour,alpha,g.x,v);
    }
    let k=(i-HAZE)/PLUME;
    // place from the anchor and the crest's strength; its own number
    let c=crests[k*2u];
    let n=crests[k*2u+1u];
    if c.w<=0. {return nothing();}
    let life=2.6+2.4*r.x;
    let turn=blow.gust.z/life+r.y;
    let age=fract(turn);
    let w=unit2(lh(vec2i(i32(i),i32(floor(turn))),213u));
    // the gust as it was at the crest when this cloud left it
    let t=age*life;
    let gusts=u.gust.x+vec2f(dot(c.xz,dir),dot(c.xz,across)).x/7.+t*3./7.;
    let gust=vn(vec2i(0),vec2f(gusts,n.x*7.3),33u);
    let power=c.w*wind*smoothstep(-0.35,0.45,gust);
    let start=c.xz+across*(w.x-0.5)*n.y+dir*(w.y-0.5)*0.8;
    let run=t*(4.+2.*s.x)*wind;
    let x=start+dir*run+across*sin(age*5.+s.y*6.)*0.25*age;
    let y=c.y+0.1+t*(0.3+0.9*s.y)-t*t*0.14;
    let size=0.18+t*(0.35+0.4*w.x);
    let alpha=0.17*power*smoothstep(0.,0.05,age)*(1.-age)*(1.-age);
    return cloud(vec3f(x.x,y,x.y),size,2.2,vec3f(0.68,0.47,0.29),alpha,c.y-1.5-run*0.45,v);
}
@fragment fn haze(v:D)->@location(0) vec4f {
    let r=dot(v.q,v.q);
    if r>=1. {discard;}
    let body=(1.-r)*(1.-r);
    // soft where it meets the ground
    return vec4f(v.c.rgb,v.c.a*body*smoothstep(0.,v.soft,v.rise));
}
