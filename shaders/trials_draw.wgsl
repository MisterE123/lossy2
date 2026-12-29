@group(1) @binding(0) var rock: texture_2d<u32>;
@group(0) @binding(2) var<storage,read> ellipses: array<Ellipse>;
@group(0) @binding(3) var<storage,read> density: array<f32>;
struct Vertex { @builtin(position) pos: vec4f, @location(0) xy: vec2f, @location(1) tint: vec4f, @location(2) @interpolate(flat) relief: f32 }
@vertex
fn vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) j: u32) -> Vertex {
    let corner = vec2f(f32(i&1u),f32(i>>1u))*2.-1.;
    if (j==0u) {
        if (planted()) {
            return Vertex(vec4f(corner,1.,1.),corner,vec4f(0.,0.,0.,-2.),0.);
        }
        let e = obj.extent.xyz;
        let p = obj.center.xyz + vec3f(e.x*corner.x,0.004+bitcast<f32>(obj.sizes.w)-e.y,e.z*corner.y);
        return Vertex(v.vp*vec4f(p,1.),corner*0.5+0.5,vec4f(0.,0.,0.,-1.),0.);
    }
    let s = ellipses[j-1u];
    // Truncate the low-opacity tails sooner for faint, subpixel splats.
    let xy = corner*select(s.basis.w,2.+0.45*s.tint.w,planted());
    let shift = vec2f(s.basis.x*xy.x,dot(s.basis.yz,xy));
    let pos = s.clip + vec4f(shift*2.*v.px.xy*s.clip.w,0.,0.);
    return Vertex(pos,xy,s.tint,s.basis.w);
}
@fragment
fn fragment(f: Vertex) -> @location(0) vec4f {
    let r2 = dot(f.xy,f.xy);
    let filterWidth = clamp(fwidth(r2)*0.36,0.08,0.96);
    if (f.tint.w< -1.5) {
        let r = bitcast<f32>(textureLoad(rock,vec2i(f.pos.xy),0).x);
        let p = v.eye.xyz + r*normalize(v.fwd.xyz+v.right.xyz*v.right.w*f.xy.x+v.up.xyz*v.up.w*f.xy.y);
        if (r<=0. || r>=25. || any(abs(p-obj.center.xyz)>obj.extent.xyz+0.12)) { discard; }
        let cell = canopyCell(p);
        let dy = density[cell+1u]-p.y;
        let contact = smoothstep(-0.03,0.025,dy)*(1.-smoothstep(0.45,1.15,dy));
        let shade = (1.-exp(-density[cell]*0.64))*contact;
        return vec4f(0.,0.,0.,0.57*shade*(1.-smoothstep(17.,25.,r)));
    }
    if (f.tint.w<0.) {
        let uv = f.xy*128.-0.5;
        let p = (floor(uv)+0.5)/128.;
        let t = fract(uv);
        let a = mix(density[column(p)],density[column(p+vec2f(1./128.,0.))],t.x);
        let b = mix(density[column(p+vec2f(0.,1./128.))],density[column(p+1./128.)],t.x);
        return vec4f(0.,0.,0.,0.74*(1.-mix(a,b,t.y)));
    }
    // Taper the outer fringe to zero before it meets a straight quad edge.
    let radius = 2.0+0.45*f.tint.w;
    let fringe = clamp((radius*radius-r2)*0.8,0.,1.);
    var alpha = min(1.,1.08*f.tint.w)*exp(-0.5*r2)*fringe;
    if (planted()) {
        // Tight margins on resolved grains. Blend back to a Gaussian
        // footprint as a pinnule approaches the size of a pixel.
        let thick = unpack4x8unorm(u32(max(0.,f.relief))).z;
        let width = mix(max(0.29,filterWidth),max(0.57,filterWidth),thick);
        let core = 1.-smoothstep(1.62-width,1.62+width,r2);
        alpha = mix(alpha,min(1.,1.15*f.tint.w)*core,0.93-0.30*width-0.24*thick);
    }
    // Roll the normal away from the light on the flanks of thick
    // grains. A thin lamina gets very little of this change.
    var lit = f.tint.xyz;
    if (planted() && f.relief<0.) {
        let outward=unpack4x8unorm(u32(-1.-f.relief)).xy*2.-1.;
        let y=dot(outward,f.xy);
        let width=0.045+filterWidth*0.43;
        alpha*=1.-smoothstep(0.74-width,0.74+width,y);
        lit*=1.-0.24*y;
    } else if (planted()) {
        let roundness = min(1.,0.39*r2);
        let shape = unpack4x8unorm(u32(f.relief));
        let bevel = 1.24 - 0.94*roundness + 0.47*dot(f.xy,shape.xy*2.-1.);
        lit *= mix(1.,max(0.17,bevel),0.44+0.56*shape.z);
    }
    return vec4f(lit*alpha,alpha);
}
