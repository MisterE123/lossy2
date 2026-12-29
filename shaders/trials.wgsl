// View prefix shared with the hall. The geometry pass owns the depth buffer.
struct View {
    vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f,
    px: vec4f, torch: vec4f, tpos: vec4f,
}
struct Light {
    pos: vec3f, radius: f32, color: vec3f, kind: u32, dir: vec3f, cone: f32,
    reach: f32, flicker: f32, seed: u32, pad: u32,
}
struct Object {
    origin: vec4f, center: vec4f, extent: vec4f, sizes: vec4u, lights: array<Light,4>,
}
struct Ellipse { clip: vec4f, basis: vec4f, tint: vec4f }
@group(0) @binding(0) var<uniform> v: View;
@group(0) @binding(1) var<uniform> obj: Object;

fn column(xz: vec2f) -> u32 {
    let cell = vec2u(clamp(xz * 128., vec2f(0.), vec2f(127.)));
    return cell.x + 128u * cell.y;
}

// Cut bindings
// Five consecutive words of four scalars each. Preserve the raw file layout.
struct Knot { a: vec4f, b: vec4f, c: vec4f, d: vec4f, e: vec3f, links: u32 }
struct State { down: f32, share: f32, slot: u32, rank: u32 }
struct Totals { draw: vec4u, bins: array<u32,256> }
@group(0) @binding(2) var<storage,read> tree: array<Knot>;
@group(0) @binding(3) var<storage,read_write> state: array<State>;
@group(0) @binding(4) var<storage,read_write> hist: array<u32>;
@group(0) @binding(5) var<storage,read_write> totals: Totals;
@group(0) @binding(6) var<storage,read_write> output: array<Ellipse>;
@group(0) @binding(7) var<storage,read> density: array<f32>;
@group(1) @binding(0) var<uniform> level: vec4u;

// Stable ranks within one block, independent of the order lanes arrive in.
var<workgroup> mask: array<atomic<u32>,2048>;
@compute @workgroup_size(256)
fn cut(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
    for (var k=0u; k<8u; k++) { atomicStore(&mask[k*256u+lane],0u); }
    workgroupBarrier();
    let local = group.x*256u + lane;
    let i = level.x + local;
    var down = 0.;
    var share = 0.;
    var bin = 0u;
    let bit = 1u << (lane & 31u);
    let word = lane >> 5u;
    if (local < level.y) {
        let links = tree[i].links;
        var weight = 1.;
        if (level.w != 0u) { weight = state[links & 0x7fffffffu].down; }
        if (weight > 0.) {
            let p = obj.origin.xyz + tree[i].a.xyz * obj.origin.w - v.eye.xyz;
            let z = dot(p,v.fwd.xyz);
            let extent = vec3f(tree[i].a.w,tree[i].b.xy);
            let radius = max(extent.x,max(extent.y,extent.z))*obj.origin.w;
            let pixels = radius / (v.px.z * max(0.001,z));
            let open = select(smoothstep(1.2,1.8,pixels),0.,(links & 0x80000000u)!=0u);
            down = weight * open;
            if (z > 0.001 && abs(dot(p,v.right.xyz)) < z*v.right.w+4.*radius && abs(dot(p,v.up.xyz)) < z*v.up.w+4.*radius) {
                share = weight * (1.-open);
                if (share>0.) {
                    let span = max(0.0001,dot(abs(v.fwd.xyz),obj.extent.xyz));
                    bin = u32(clamp(128. + 128.*(obj.center.w-z)/span,0.,255.));
                    atomicOr(&mask[bin*8u + word],bit);
                }
            }
        }
    }
    workgroupBarrier();
    var count = 0u;
    for (var w=0u; w<8u; w++) { count += countOneBits(atomicLoad(&mask[lane*8u+w])); }
    let block = level.z + group.x;
    hist[lane*obj.sizes.y + block] = count;
    if (local < level.y) {
        var rank = 0u;
        if (share>0.) {
            for (var w=0u; w<word; w++) { rank += countOneBits(atomicLoad(&mask[bin*8u+w])); }
            rank += countOneBits(atomicLoad(&mask[bin*8u+word]) & (bit-1u));
        }
        state[i] = State(down,share,bin*obj.sizes.y+block,rank);
    }
}

var<workgroup> sums: array<u32,256>;
fn prefix(lane: u32, value: u32) -> u32 {
    var acc = value;
    sums[lane] = acc;
    for (var step=1u; step<256u; step*=2u) {
        workgroupBarrier();
        if (lane>=step) { acc += sums[lane-step]; }
        workgroupBarrier();
        sums[lane] = acc;
    }
    return acc-value;
}
@compute @workgroup_size(256)
fn scan(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
    let n = obj.sizes.y;
    let stride = (n+255u)/256u;
    let first = n*group.x + stride*lane;
    let end = min(first+stride,n*(group.x+1u));
    var count = 0u;
    for (var i=first; i<end; i++) { count+=hist[i]; }
    var before = prefix(lane,count);
    if (lane==255u) { totals.bins[group.x] = before+count; }
    for (var i=first; i<end; i++) {
        let old = hist[i];
        hist[i] = before;
        before+=old;
    }
}
@compute @workgroup_size(256)
fn base(@builtin(local_invocation_index) lane: u32) {
    let n = totals.bins[lane];
    let before = prefix(lane,n);
    totals.bins[lane] = before;
    if (lane==255u) { totals.draw = vec4u(4u,before+n+1u,0u,0u); }
}

fn turn(q: vec4f, a: vec3f) -> vec3f {
    return a+2.*cross(q.xyz,cross(q.xyz,a)+q.w*a);
}
fn irradiance(p: vec3f, n: vec3f, through: f32, rough: f32, toward: vec3f) -> vec3f {
    var light = vec3f(obj.extent.w);
    for (var j=0u; j<obj.sizes.z; j++) {
        let lamp = obj.lights[j];
        let d = lamp.pos-p;
        let r2 = max(dot(d,d),0.0001);
        var l = d*inverseSqrt(r2);
        var e = 1./(r2+lamp.radius*lamp.radius);
        if (lamp.kind==3u) { l = -lamp.dir; e=1.; }
        else if (lamp.kind==1u) { e*=smoothstep(lamp.cone,mix(lamp.cone,1.,0.5),dot(-l,lamp.dir)); }
        else if (lamp.kind==2u) { l = -lamp.dir; e=1.-smoothstep(0.75,1.,length(d-l*dot(d,l))/lamp.radius); }
        let cosine = dot(n,l);
        light += lamp.color*e*(max(cosine,0.)+through*max(-cosine,0.));
    }
    let d = v.tpos.xyz-p;
    let r2 = max(dot(d,d),0.0001);
    let l = d*inverseSqrt(r2);
    let ax = normalize(v.fwd.xyz*8.-(v.tpos.xyz-v.eye.xyz));
    let q = acos(clamp(dot(-l,ax),-1.,1.));
    let ring = (q-0.21)*13.;
    let beam = exp(-90.*q*q)+0.34*exp(-ring*ring)+0.26*(1.-smoothstep(0.25,0.42,q))+0.03*(1.-smoothstep(0.4,1.15,q));
    let c = dot(n,l);
    let gloss = max(dot(n,normalize(toward+l)),0.);
    light += v.torch.rgb*(v.torch.w*beam/(r2+0.02))*(max(c,0.)+through*max(-c,0.)+0.12*(1.-rough)*pow(gloss,24.));
    let uvw = (p-obj.center.xyz)/(2.*obj.extent.xyz)+0.5;
    let y = u32(clamp(32.*uvw.y+0.36,0.,31.));
    let trans = density[column(uvw.xz)+16384u*y];
    // Account for the diffuse share lost to absorption and transmission
    // before it can return through the front face of a blade.
    let albedo = 1./(1.+through);
    return (0.07+0.93*trans)*light*(0.31831*albedo);
}

// Project the full 3D covariance with the perspective Jacobian. A pixel
// filter adds variance but preserves integrated coverage.
@compute @workgroup_size(256)
fn scatter(@builtin(global_invocation_id) id: vec3u) {
    let i = id.x;
    if (i>=obj.sizes.x || state[i].share<=0.) { return; }
    let k = tree[i];
    let p = obj.origin.xyz+k.a.xyz*obj.origin.w;
    let delta = p-v.eye.xyz;
    let z = dot(delta,v.fwd.xyz);
    let q = vec4f(-k.b.zw,-k.c.x,k.c.y);
    let axes = vec3f(k.a.w,k.b.xy)*obj.origin.w/(v.px.z*z);
    let dx = turn(q,v.right.xyz-v.fwd.xyz*(dot(delta,v.right.xyz)/z))*axes;
    let dy = turn(q,v.up.xyz-v.fwd.xyz*(dot(delta,v.up.xyz)/z))*axes;
    let a = dot(dx,dx);
    let b = dot(dx,dy);
    let c = dot(dy,dy);
    let det = max(0.,a*c-b*b);
    let xx = sqrt(a+0.16);
    let yx = b/xx;
    let yy = sqrt(max(0.001,c+0.16-yx*yx));
    let alpha = min(1.,k.d.y*sqrt(det)/(xx*yy))*state[i].share;
    let toward = normalize(-delta);
    let normal = vec3f(k.d.zw,k.e.x);
    let n = select(-normal,normal,dot(normal,toward)>=0.);
    let rgb = vec3f(k.c.zw,k.d.x)*irradiance(p,n,k.e.y,k.e.z,toward);
    let slot = state[i].slot;
    let j = totals.bins[slot/obj.sizes.y]+hist[slot]+state[i].rank;
    output[j] = Ellipse(v.vp*vec4f(p,1.),vec4f(xx,yx,yy,2.0+0.45*alpha),vec4f(rgb,alpha));
}
