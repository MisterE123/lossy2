@group(0) @binding(2) var<storage,read> ellipses: array<Ellipse>;
@group(0) @binding(3) var<storage,read> density: array<f32>;
struct Vertex { @builtin(position) pos: vec4f, @location(0) xy: vec2f, @location(1) tint: vec4f }
@vertex
fn vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) j: u32) -> Vertex {
    let corner = vec2f(f32(i&1u),f32(i>>1u))*2.-1.;
    if (j==0u) {
        let e = obj.extent.xyz;
        let p = obj.center.xyz + vec3f(e.x*corner.x,0.004+bitcast<f32>(obj.sizes.w)-e.y,e.z*corner.y);
        return Vertex(v.vp*vec4f(p,1.),corner*0.5+0.5,vec4f(0.,0.,0.,-1.));
    }
    let s = ellipses[j-1u];
    // Truncate the low-opacity tails sooner for faint, subpixel splats.
    let xy = corner*s.basis.w;
    let shift = vec2f(s.basis.x*xy.x,dot(s.basis.yz,xy));
    let pos = s.clip + vec4f(shift*2.*v.px.xy*s.clip.w,0.,0.);
    return Vertex(pos,xy,s.tint);
}
@fragment
fn fragment(f: Vertex) -> @location(0) vec4f {
    if (f.tint.w<0.) {
        let uv = f.xy*128.-0.5;
        let p = (floor(uv)+0.5)/128.;
        let t = fract(uv);
        let a = mix(density[column(p)],density[column(p+vec2f(1./128.,0.))],t.x);
        let b = mix(density[column(p+vec2f(0.,1./128.))],density[column(p+1./128.)],t.x);
        return vec4f(0.,0.,0.,0.74*(1.-mix(a,b,t.y)));
    }
    let r2 = dot(f.xy,f.xy);
    // Taper the outer fringe to zero before it meets a straight quad edge.
    let radius = 2.0+0.45*f.tint.w;
    let fringe = clamp((radius*radius-r2)*0.8,0.,1.);
    let alpha = min(1.,1.08*f.tint.w)*exp(-0.5*r2)*fringe;
    return vec4f(f.tint.xyz*alpha,alpha);
}
