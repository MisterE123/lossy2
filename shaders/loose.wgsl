// The loose ground round the eye, as one fine mesh into the land's own targets:
// salt crust in plates and fragments over damp mud, sand as the simulation has
// it, and what flies above both.
@group(1) @binding(0) var<storage,read> state:array<u32>;
@group(1) @binding(1) var<storage,read> sand:array<i32>;
// [0].x soles; then for each: place and way, depth and a number of its own
@group(1) @binding(2) var<storage,read> soles:array<vec4f>;

fn warped(q:vec2f)->vec2f {
    let b=u.lattice.zw*4;
    return q+0.030*vec2f(vn(b,q*4.,11u),vn(b,q*4.,12u));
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

struct Crust {h:f32,mud:f32,rim:f32,lip:f32,soil:f32,hair:f32}
// Where boots went through: a sole-shaped hole with broken walls, crumbs of
// the skin trodden into the mud at its bottom.
fn trodden(x:vec2f,c:Crust,px:f32)->Crust {
    var o=c;
    var jag=0.;
    var made=false;
    for(var j=0u;j<u32(soles[0].x);j++) {
        let a=soles[1u+j*2u];
        let d=x-a.xy;
        if dot(d,d)>0.06 {continue;}
        if !made {made=true;jag=0.16*grain(x,3,81u)+0.11*grain(x,9,82u)*seen(0.014,px);}
        let s=soles[2u+j*2u];
        let q=vec2f(dot(d,vec2f(-a.w,a.z))/0.064,dot(d,a.zw)/0.148);
        let r=length(vec2f(q.x,max(0.,abs(q.y)-0.5)*2.))-1.+jag*min(1.,s.x*45.);
        let through=smoothstep(0.004,0.012,s.x);
        let inside=1.-smoothstep(-0.14,0.05,r);
        let crumb=grain(x,4,83u)+0.5*grain(x,11,84u);
        let tread=cos(dot(d,a.zw)*230.+abs(q.x)*3.)*(1.-through)*0.0012;
        let piece=max(0.,crumb-0.3);
        let floor_y=-s.x+through*(0.022*piece+0.002*grain(x,2,85u))+tread-0.003;
        o.h=mix(o.h,min(o.h,floor_y),inside);
        o.mud=mix(o.mud,through*(1.-smoothstep(0.3,0.55,crumb)),inside);
        o.soil=mix(o.soil,0.35+0.4*through,inside);
        o.hair*=1.-inside;
        o.lip=mix(o.lip,0.,inside);
        // the broken edge of the skin all round
        o.lip=max(o.lip,through*(1.-smoothstep(0.02,0.2,abs(r-0.08))));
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
    let s=state[wrap(cell,STATE_N)];
    let sink=f32(s&255u)/255.*0.06;
    let tip=(vec2f(f32((s>>8u)&255u),f32((s>>16u)&255u))-128.)/127.*0.45;
    let cracked=f32(s>>24u)/255.;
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
    let loose_bit=max(old,max(cracked,min(1.,sink*130.)));
    let ridge=exp(-p.x*p.x/(0.033*0.033));
    let crease=1.-smoothstep(0.002,0.016,p.x);
    let tall=(0.014+0.042*p.y)*(0.75+0.5*grain(x,2,31u));
    var y=tall*ridge*(1.-0.22*crease*grain(x,2,41u))
        +0.006*grain(x,1,32u)+0.0034*grain(x,4,33u)+0.0021*grain(x,9,34u)*seen(0.014,px)
        +0.0012*grain(x,24,35u)*seen(0.0055,px);
    y+=lift+dot(lean+tip,x-mid)-sink;
    var mud=0.;
    var lip=0.;
    var hair=0.;
    let width=0.0003+0.0045*max(cracked,min(1.,sink*130.))*(0.45+grain(x,7,36u)*0.55)+0.0045*old*smoothstep(0.,0.4,grain(x,2,37u));
    if loose_bit>0.05 {
        if edge<width {
            // down between the plates to the damp ground
            let dn=smoothstep(width,width*0.5,edge);
            y=mix(y,0.006*grain(x,5,38u)-sink-0.011,dn);
            mud=dn;
        } else {
            lip=(1.-smoothstep(width,width+0.007,edge))*loose_bit;
        }
    } else if unit1(lh(cell+next_cell,13u))<0.16 {
        hair=1.-smoothstep(0.0004,0.0016+px*0.7,edge);
    }
    // trodden through: mud pressed up in the breaks and smeared over pieces
    let soil=smoothstep(0.004,0.03,sink);
    mud=max(mud,soil*smoothstep(0.05,0.5,grain(x,3,39u)+0.5*grain(x,10,40u)+soil*0.35-0.3));
    return trodden(x,Crust(y,mud,ridge,lip,soil,hair),px);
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
    var c=Crust(0.,0.,0.,0.,0.,0.);
    let s=sand_at(x);
    if salt>0. && drift<0.999 {
        c=crust(x,px);
        y+=salt*(1.-drift*0.8)*c.h;
    }
    y+=drift*(s+0.0035);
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
    let n=select(256u,512u,i==0u);
    let step=select(0.06,0.015,i==0u);
    let first=u.snap.xy-select(vec2f(3.84),vec2f(0.),i==0u);
    return first+vec2f(f32(k%(n+1u)),f32(k/(n+1u)))*step;
}
struct V {@builtin(position) pos:vec4f,@location(0) x:vec2f,@location(1) p:vec3f}
fn lift(k:u32,i:u32)->V {
    let x=corner(k,i);
    let away=length(x-u.eye.xz);
    var y=ground_at(x).x;
    if away<u.eye.w+0.3 {y=top(x,max(0.004,away/u.forward.w)).y;}
    // the coarse ring lies a hair under the fine one where they overlap
    let p=vec3f(x.x-u.eye.x,y-u.eye.y-0.003*f32(i),x.y-u.eye.z);
    return V(project(p),x,p);
}
@vertex fn ground(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->V {return lift(k,i);}
@vertex fn shade_cast(@builtin(vertex_index) k:u32,@builtin(instance_index) i:u32)->@builtin(position) vec4f {
    let v=lift(k,i);
    // no shadow from over an opening
    let p=select(v.p,v.p-vec3f(0.,40.,0.),cut(v.x));
    let r=normalize(cross(u.sun.xyz,vec3f(0.,1.,0.)));
    let q=cross(r,u.sun.xyz);
    let m=u.cascade;
    return vec4f((vec2f(dot(p,r),dot(p,q))+m.xy)/m.z,0.5+dot(p,u.sun.xyz)/50000.,1.);
}
@fragment fn blank(){}
struct Output {@location(0) a:vec4f,@location(1) b:vec4f,@location(2) c:vec4f,@location(3) d:vec4f}
@fragment fn solid(v:V)->Output {
    let g=ground_at(v.x);
    if length(v.p.xz)>u.eye.w || g.w>0.55 || cut(v.x) {discard;}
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
    salt*=1.-0.45*c.hair;
    let mud=vec3f(0.092,0.078,0.062)*(1.+0.35*grain(v.x,8,67u)+0.25*crystal);
    var color=mix(salt,mud,c.mud);
    var rough=mix(0.74,0.6,c.mud);
    // sand: finer and paler in the troughs, coarse dark grains on the crests
    let high=sand_at(v.x)/0.009;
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
    let air=vec2f(dot(x,dir)*0.55+blow.gust.x,dot(x,vec2f(-dir.y,dir.x))*2.3+blow.gust.y);
    let gust=vn(vec2i(0),air,31u)+0.5*vn(vec2i(0),air*2.7,32u);
    let supply=smoothstep(0.02,0.5,g.z)+0.22*g.y;
    if s.x*0.9+0.1*r.y>supply*smoothstep(-0.25,0.55,gust)*min(1.,wind*1.4) || g.w>0.6 {return none();}
    let tall=0.008+0.13*w.x*w.x*w.x;
    let y=g.x+tall*4.*f*(1.-f)+0.006;
    let p=vec3f(at.x,y-u.eye.y,at.y);
    let vel=vec3f(dir.x*speed,tall*4.*(1.-2.*f)/period,dir.y*speed);
    let colour=vec3f(0.85,0.60,0.38)*(1.25*blow.light.xyz+blow.ambient.xyz)*(0.8+0.5*w.y);
    // the box ends softly
    let fade=1.-smoothstep(3.8,6.9,length(at));
    // one in sixteen stands for the finer dust of its streamer: a soft wisp
    if i%16u==0u {return thread(p,p-vec3f(vel.x,0.,vel.z)*0.13,0.035+0.05*r.y,colour,0.09*fade,v);}
    return thread(p,p-vel*0.02,0.0016+0.0018*r.y,colour,0.85*fade,v);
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
