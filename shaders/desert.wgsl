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
fn surface(p:vec3f,n:vec3f,c:vec3f,rough:f32,info:vec3f,cover:vec2f,size:f32)->Finish {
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
    if sand>0. {
        let across=vec2f(0.875,0.5);
        let wind=grit(p,0.5);
        let u=dot(world.xz,across);
        let phase=u*6.+a.x*4.7+wind.x*2.4+b.z*0.83+0.145*d.x;
        let broken=u*4.+wind.z*2.1+b.x+0.13*d.z;
        let split=smoothstep(-0.19,0.21,a.y+wind.y*0.8);
        let vis=sand*(1.-smoothstep(0.026,0.115,foot))*(0.62+a.z*0.65+b.x*0.41+d.z*0.22);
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
            color*=mix(vec3f(0.78,0.86,1.08),vec3f(1.58,1.53,1.51),rim);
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
            let cut=cells(at*vec3f(0.16,0.054,0.16)+a*0.36+b*0.075);
            let fissure=1.-smoothstep(0.,0.054+size*0.08,cut.y);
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
    return Finish(max(color,vec3f(0.)),normalize(n+tilt),gloss,ao);
}
