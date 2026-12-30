// The hard bands stick out across the steeply dipping part of a chart.
// Nothing moves on the walkable cap, nor on the floor of a wash.
fn overhang(y:f32,n:vec3f,cliff:f32,pitch:f32)->vec3f {
    let steep=cliff*(1.-smoothstep(0.12,0.53,n.y))*(1.-smoothstep(0.8,6.,pitch));
    if steep<=0. {return vec3f(0.);}
    let bed=gn(vec3f(y*0.17,2.5,7.2))+0.38*gn(vec3f(2.4,5.2,y*0.61));
    return vec3f(n.x,0.,n.z)*steep*(1.85*smoothstep(-0.08,0.29,bed)-0.62);
}

// Keep the fraction separate even for the finest grain. The scale is a
// binary fraction, so crossing an 8 m address boundary changes no hash.
fn grit(p:vec3f,f:f32)->vec3f {
    let base=cam.region.xyz*(8.*f);
    let q=(cam.local.xyz+p)*f+fract(base);
    let i=vec3f((vec3i(floor(base))+vec3i(floor(q)))&vec3i(0x7fffff));
    let t=fract(q);
    let u=t*t*(3.-2.*t);
    let x=vec3f(1.,0.,0.);
    let z=vec3f(0.,0.,1.);
    let y=vec3f(0.,1.,0.);
    let a=mix(mix(cp(i),cp(i+x),u.x),mix(cp(i+z),cp(i+x+z),u.x),u.z);
    let b=mix(mix(cp(i+y),cp(i+x+y),u.x),mix(cp(i+z+y),cp(i+x+y+z),u.x),u.z);
    return mix(a,b,u.y)-0.5;
}
// The normal game's saved contacts. A local boot frame gives one displaced
// sole on loose ground and a brittle web extending past its edge on salt.
fn footprint(p:vec3f,salt:f32,foot:f32)->vec4f {
    if foot>0.052 || feet[1].x<0.5 {return vec4f(0.);}
    let base=cam.region.xyz*8.;
    let v=cam.local.xyz+p;
    if length(v-(feet[0].xyz-base))>feet[0].w+0.5 {return vec4f(0.);}
    var result=vec4f(0.);
    for(var j=0u;j<u32(feet[1].x);j++) {
        let i=j*4u+2u;
        let q=v-(feet[i].xyz-base);
        if dot(q,q)>0.104 {continue;}
        let ahead=feet[i+1u].xyz;
        let up=feet[i+2u].xyz;
        let right=cross(ahead,up);
        let seed=feet[i+3u].x;
        let dx=dot(q,right);
        let dz=dot(q,ahead);
        let width=0.061+0.009*sin(dz*27.);
        let uv=vec2f(dx/width,dz/0.142);
        let rim=length(vec2f(uv.x,max(0.,abs(uv.y)-0.52)*2.05))-1.;
        let depth=feet[i+1u].w;
        let strength=feet[i+3u].y*(1.-smoothstep(0.014,0.052,foot));
        if salt>0.5 {
            let fault=cells(q*vec3f(14.,7.,12.)+seed+gn(q*57.)*0.059);
            let crack=(1.-smoothstep(0.003,0.019+foot*7.,fault.y))*
                (1.-smoothstep(-0.1,0.9,rim+gn(q*30.)*0.46));
            let edge=1.-smoothstep(0.01,0.11+foot*15.,abs(rim+0.13*gn(q*62.)));
            result.w+=strength*(0.74*crack+edge*0.59+0.17*(1.-smoothstep(-0.2,0.1,rim)));
        } else {
            let mask=1.-smoothstep(-0.31,0.18,rim);
            let tread=cos(240.*dz+abs(dx)*84.)*(1.-smoothstep(0.002,0.011,foot));
            let side=exp(-12.*rim*rim);
            let ridge=(right*uv.x+ahead*uv.y)*side;
            let lift=strength*depth*47.;
            result+=vec4f(-ridge*0.84,mask*(0.46+0.14*tread)-0.19*side)*lift;
        }
    }
    return result;
}

// Integrate a few metres of wind-blown sand just above the upwind bed.
// Look up the resident octave at each step. The scene depth ends the ray.
fn drift(ray:vec3f,r:f32,color:vec3f,day:f32)->vec3f {
    let wind=cam.weather.y;
    if wind<0.02 || r<1. || ray.y>0.3 {return color;}
    let time=cam.weather.x;
    // Fixed intervals along the sight line. Scaling every step to the
    // hit distance projected a copy of each wisp onto the opposite dune.
    let pixel=floor(vec2f(dot(ray,cam.right.xyz),-dot(ray,cam.up.xyz))*
        (cam.forward.w/dot(ray,cam.forward.xyz))+cam.settings.zw*0.5);
    let jitter=fract(52.982*fract(dot(pixel,vec2f(0.06711056,0.00583715))));
    var optical=0.;
    for(var i=0;i<12;i++){
        let t=f32(i)+fract(jitter+0.618034*f32(i));
        let dist=t*t;
        if dist>=r {break;}
        let p=ray*dist;
        let l=min(15u,max(u32(cam.mode.y),u32(ceil(log2(1.+dist*0.61)))));
        let a=cam.rings[l].origin;
        let q=(p.xz-a.xz)/a.w;
        let cell0=vec2i(floor(q));
        let s=samples[idx(l,cell0)];
        let cover=unpack4x8unorm(s.pigment);
        if cover.w>0.56 || unpack4x8unorm(s.key).z>0.4 {continue;}
        let h0=s.elevation;
        let h1=samples[idx(l,cell0+vec2i(1,0))].elevation;
        let h2=samples[idx(l,cell0+vec2i(0,1))].elevation;
        let h3=samples[idx(l,cell0+vec2i(1,1))].elevation;
        let ground=mix(mix(h0,h1,fract(q.x)),mix(h2,h3,fract(q.x)),fract(q.y));
        let ridge=max(0.,samples[idx(l,cell0-vec2i(3,2))].elevation-ground);
        let height=p.y-a.y-ground;
        let layer=0.22+min(2.,ridge)*0.9;
        if height< -0.4 || height>layer*3.5 {continue;}
        let x=cam.local.xz+p.xz+cam.region.xz*8.;
        let u=dot(x,vec2f(0.87,0.493))-time*wind*4.;
        let v=dot(x,vec2f(-0.493,0.87));
        let wisps=gn(vec3f(u*0.082,v*0.55+gn(vec3f(x*0.21,0.)),time*0.13))
            +0.27*gn(vec3f(u*0.65,v*1.5,time*0.44));
        let tendril=smoothstep(-0.13,0.52,wisps);
        let density=smoothstep(-0.4,0.08,height)*(1.-smoothstep(1.1,3.5,height/layer));
        optical+=wind*wind*tendril*density*exp(-max(0.,height)/layer)*min(0.078,t*0.019);
    }
    return mix(color,vec3f(0.95,0.56,0.34)*day,(1.-exp(-optical))*(1.-smoothstep(0.12,0.30,ray.y)));
}
fn surface(p:vec3f,n:vec3f,c:vec3f,rough:f32,info:vec3f,cover:vec2f,size:f32)->Finish {
    // loose ground near the eye (loose.wgsl) brings its own grain
    if info.z>6.5 {
        var own=c;
        if cam.mode.x>0. {
            // the road's dust, as on the far ground
            let v=cam.road.zw-cam.road.xy;
            let q=p.xz-cam.road.xy;
            let weight=1.-smoothstep(cam.mode.x-0.1,cam.mode.x+0.1,length(q-v*sat(dot(q,v)/dot(v,v))));
            own=mix(c,vec3f(0.37,0.254,0.166),weight*0.85);
        }
        return Finish(own,normalize(n),rough,1.);
    }
    let rock=cover.x;
    let salt=cover.y;
    let sand=sat(1.-salt-rock);
    let kind=info.z;
    let foot=size/max(0.12,abs(dot(n,normalize(p))));
    let a=grit(p,0.125);
    let b=grit(p,1.)*(1.-smoothstep(0.31,1.1,size));
    let d=grit(p,8.)*(1.-smoothstep(0.036,0.14,size));
    let e=grit(p,32.)*(1.-smoothstep(0.011,0.036,size));
    let g=grit(p,128.)*(1.-smoothstep(0.003,0.011,size));
    var color=c*(1.+dot(a+b*0.62,vec3f(0.16,0.13,0.06)));
    var tilt=vec3f(0.);
    var ao=1.;
    var gloss=rough;
    let world=cam.local.xyz+p;
    if (kind>1.5 && kind<2.5) || (kind>3.5 && kind<4.2) {
        // What people poured or bolted together and left in this wind.
        let at=world+cam.region.xyz*8.;
        let wall=1.-smoothstep(0.45,0.85,abs(n.y));
        let runs=gn(vec3f(at.x*9.,at.y*0.45,at.z*9.))+0.45*gn(vec3f(at.x*27.,at.y*1.7,at.z*27.));
        if kind<2.5 && c.r>c.b*2.5 {
            // Painted steel: the paint hangs on in patches, the rest is rust.
            let paint=smoothstep(-0.05,0.12,b.y+0.6*d.x+0.3*a.z);
            color=mix(vec3f(0.19,0.072,0.028)*(1.+0.7*d.z+0.5*e.y),vec3f(0.16,0.17,0.14),paint*0.8);
            color=mix(color,vec3f(0.085,0.032,0.012),smoothstep(0.15,0.6,runs)*wall*0.7);
            return Finish(color,normalize(n+0.11*e+0.06*g),mix(0.8,0.55,paint),1.);
        }
        // Board marks, coarse aggregate, scabs where the face has burst off.
        let lift=fract(at.y*2.9+0.02*d.x);
        let joint=(1.-smoothstep(0.004,0.022+size*1.5,min(lift,1.-lift)))*wall;
        let spall=smoothstep(0.24,0.33,a.y*0.7+b.x+0.55*d.z);
        let crack=(1.-smoothstep(0.004,0.016+size,cells(at*vec3f(1.3,0.8,1.3)+b*0.35).y))*smoothstep(0.0,0.3,a.x);
        color=mix(vec3f(0.33,0.285,0.225),c,0.35)*(1.+0.20*b.z+0.16*d.y+0.22*e.x+0.12*g.z);
        color=mix(color,vec3f(0.20,0.145,0.095)*(1.+0.9*e.y+0.6*d.x),spall);
        color*=1.-0.30*joint-0.55*crack;
        color=mix(color,vec3f(0.17,0.066,0.022),smoothstep(0.22,0.62,runs)*smoothstep(-0.1,0.35,a.z+0.4*b.y)*wall*0.8);
        // Dust lies on every ledge.
        color=mix(color,vec3f(0.47,0.265,0.135),smoothstep(0.6,0.95,n.y)*smoothstep(-0.2,0.25,b.x+0.6*a.z));
        tilt=0.10*e+0.07*g+0.05*d+spall*(0.45*d+0.30*e);
        return Finish(max(color,vec3f(0.)),normalize(n+tilt),0.86,1.-0.25*spall-0.3*crack-0.2*joint);
    }
    if kind>3.5 && kind<5.5 {
        let absolute=world+cam.region.xyz*8.;
        let boards=fract((absolute.y+absolute.z*abs(n.y))*1.74+0.007*d.x);
        let shutter=1.-smoothstep(0.002,0.012+size*1.8,min(boards,1.-boards));
        let pores=smoothstep(0.30,0.47,e.x+0.28*g.x);
        let rust=smoothstep(-0.27,0.22,d.z+0.5*e.x);
        if kind>4.5 {
            color=mix(vec3f(0.043,0.029,0.023),vec3f(0.355,0.139,0.053),rust);
        } else {
            color*=1.+0.26*b.x+0.15*d.z+0.19*e.y-0.42*pores-0.22*shutter/(1.+size*140.);
        }
        return Finish(color,normalize(n+0.14*e+0.09*g+0.044*d),rough,1.-pores*0.26);
    }
    if sand>0. {
        let across=vec2f(0.875,0.5);
        let wind=grit(p,0.5);
        let u=dot(world.xz,across);
        let phase=u*6.+a.x*4.7+wind.x*2.4+b.z*0.83+0.145*d.x;
        let broken=u*4.+wind.z*2.1+b.x+0.13*d.z;
        let lee=dot(n.xz,across);
        let split=smoothstep(-0.16,0.23,a.y+wind.y*0.8+0.58*lee+0.18*cam.weather.y+b.x*0.14);
        let vis=sand*(0.88+0.28*cam.weather.y)*(1.-smoothstep(0.28,0.56,lee))*(1.-smoothstep(0.026,0.115,foot))*(0.62+a.z*0.65+b.x*0.41+d.z*0.22);
        let angle=phase*(2.*PI);
        let slope=mix(sin(angle)+0.42*sin(2.*angle-0.62),sin(broken*2.*PI),split);
        tilt+=vec3f(across.x,0.,across.y)*(slope*vis*0.143);
        color*=1.+sand*(d.y*0.054+g.z*0.46+e.y*0.17)+vis*0.055*cos(angle);
        gloss-=0.044*sand;
        tilt+=sand*(g*0.095+e*0.034);
    }
    if rock+salt>0. {
        let near=d+0.78*e+0.63*g;
        // The CPU sample carries the rim weight in the crust's reflectance.
        // Salt crystals on the lip are cleaner than the flatter, dusty infill.
        if salt>0.97 {
            let rim=sat((0.676-c.r)*8.2);
            // as the crust underfoot (loose.wgsl): pale skin, dust in the
            // hollows, whiter seams
            let dust=smoothstep(-0.25,0.45,a.y+b.x*1.3+d.z*0.4)*(1.-rim);
            color=mix(mix(vec3f(0.50,0.485,0.455),vec3f(0.385,0.315,0.225),dust*0.5),vec3f(0.69,0.68,0.65),rim*0.85);
            tilt+=rim*(0.39*e+0.47*g);
            gloss+=0.12*rim;
        }
        let fissures=smoothstep(0.14,0.44,-near.x+b.x*0.31)*select(1.,0.25,abs(kind-2.)<0.3);
        color*=1.+(rock+salt*0.53)*(0.29*near.y+0.17*near.z-0.28*fissures);
        tilt+=(rock*0.41+salt*0.22)*near;
        ao-=0.35*fissures*rock;
        gloss-=salt*0.15;
        let wall=max(info.y,step(2.5,kind))*(1.-smoothstep(0.40,0.89,n.y));
        if wall>0. {
            // Long vertical joints break at changes of bed. Offset the beds
            // across each fracture, then feather the exposed, friable edges.
            let at=world+cam.region.xyz*8.;
            let fault=grit(p,0.0625);
            let cut=cells(at*vec3f(0.117,0.033,0.215)+fault*1.27+a*0.36+b*0.075);
            let split=cells(at*vec3f(0.36,0.128,0.31)+a*0.34+b*0.046);
            let fissure=(1.-smoothstep(0.,0.026+size*0.05,cut.y))*smoothstep(-0.35,0.11,a.z+b.y*0.38)
                +0.5*(1.-smoothstep(0.,0.039,split.y))*smoothstep(-0.09,0.31,fault.x+b.z);
            let height=at.y+0.83*a.y+0.31*b.x+0.034*d.y+cut.z*1.3;
            let bed=gn(vec3f(height*0.24,0.25,1.3))+0.25*gn(vec3f(height*0.86,0.17,7.));
            let eroded=grit(p,0.5);
            let seam=1.-smoothstep(0.,0.15,abs(bed+0.16+0.2*eroded.x));
            let w=wall*(1.-smoothstep(0.18,2.8,size));
            color*=1.+w*(0.37*bed-0.23*seam+0.22*b.z+0.28*(cut.z-0.5)-0.39*fissure+0.22*eroded.z);
            ao*=1.-w*(0.33*fissure+0.13*seam);
            tilt+=w*(0.44*eroded+0.28*b+vec3f((cut.z-0.5)*0.51,bed*0.54-0.26*seam,0.22*a.y));
        }
    }
    if cam.mode.x>0. && kind<0.5 {
        let v=cam.road.zw-cam.road.xy;
        let q=p.xz-cam.road.xy;
        let r=length(q-v*sat(dot(q,v)/dot(v,v)));
        let w=max(0.085,size*0.74);
        let weight=1.-smoothstep(cam.mode.x-w,cam.mode.x+w,r+0.28*b.x+0.12*d.z);
        let tyre=1.-smoothstep(0.06,0.33+w,abs(abs(r-1.36)-0.75));
        let dust=vec3f(0.37,0.254,0.166)*(1.+0.14*a.y+0.18*b.z+0.21*e.z-0.22*tyre/(1.+w*3.));
        color=mix(color,dust,weight);
        tilt*=1.-weight*0.72;
    }
    if kind<0.5 && sand+salt>0.2 && size<0.032 {
        let mark=footprint(p,salt,foot);
        tilt+=mark.xyz;
        color*=1.-clamp(mark.w,-0.12,0.93);
    }
    return Finish(max(color,vec3f(0.)),normalize(n+tilt),gloss,ao);
}
