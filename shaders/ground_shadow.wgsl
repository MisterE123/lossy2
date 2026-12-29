// The intermediate cut casts into the same reverse-depth map as rock.
struct View {
    vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f,
    px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f,
}

@group(0) @binding(0) var<uniform> v: View;
@group(0) @binding(1) var<storage,read> tree: array<u32>;
struct Vertex { @builtin(position) pos: vec4f, @location(0) xy: vec2f }
fn rotate(q: vec4f, a: vec3f) -> vec3f {
    return a+2.*cross(q.xyz,cross(q.xyz,a)+q.w*a);
}
@vertex
fn vertex(@builtin(vertex_index) i:u32, @builtin(instance_index) j:u32) -> Vertex {
    let b=10u*j;
    let p=bitcast<vec3f>(vec3u(tree[b],tree[b+1u],tree[b+2u]));
    let h=v.tvp*vec4f(p,1.);
    let range=distance(v.eye.xyz,p);
    if (tree[b+9u]==0x40000000u || h.w<0.02 || range>=10. || any(abs(h.xy)>vec2f(h.w+0.15)) || unpack2x16unorm(tree[b+4u]).y<0.27) {
        return Vertex(vec4f(0.,0.,0.,1.),vec2f(2.));
    }
    let xy=vec2f(f32(i&1u),f32(i>>1u))*2.-1.;
    let q=normalize(vec4f(unpack2x16unorm(tree[b+5u]),unpack2x16unorm(tree[b+6u]))*2.-1.);
    let d=rotate(q,vec3f(unpack2x16unorm(tree[b+3u])*xy,0.));
    return Vertex(v.tvp*vec4f(p+d*(1.41*(1.-smoothstep(7.,10.,range))),1.),xy);
}
@fragment
fn fragment(f: Vertex) -> @builtin(frag_depth) f32 {
    if (dot(f.xy,f.xy)>1.) { discard; }
    // The receiver must keep this filtered shadow. A second march through
    // the solid field cannot find a stem or a leaf (see shade.wgsl).
    return bitcast<f32>((bitcast<u32>(f.pos.z) & 0xfffff800u) | 0x435u);
}
