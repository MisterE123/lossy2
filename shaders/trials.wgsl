// View prefix shared with the hall. The geometry pass owns the depth buffer.
struct View {
    vp: mat4x4f, eye: vec4f, right: vec4f, up: vec4f, fwd: vec4f,
    px: vec4f, torch: vec4f, tpos: vec4f, tvp: mat4x4f,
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

fn planted() -> bool { return obj.sizes.w==0xffffffffu; }
fn canopyCell(p: vec3f) -> u32 {
    let uv = (p.xz-obj.center.xz)/(2.*obj.extent.xz)+0.5;
    let a = vec2u(clamp(uv*768.,vec2f(0.),vec2f(767.)));
    return 2u*(a.y*768u+a.x);
}

// Cut bindings
// Five consecutive words of four scalars each. Preserve the raw file layout.
struct Knot { a: vec4f, b: vec4f, c: vec4f, d: vec4f, e: vec3f, links: u32 }
struct State { down: f32, share: f32, slot: u32, rank: u32 }
struct Totals { draw: vec4u, bins: array<u32,256> }
@group(0) @binding(2) var<storage,read> tree: array<u32>;
@group(0) @binding(3) var<storage,read_write> state: array<State>;
@group(0) @binding(4) var<storage,read_write> hist: array<u32>;
@group(0) @binding(5) var<storage,read_write> totals: Totals;
@group(0) @binding(6) var<storage,read_write> output: array<Ellipse>;
@group(0) @binding(7) var<storage,read> density: array<f32>;
@group(1) @binding(0) var<uniform> level: vec4u;

// Packed stand and full LVT1 both begin with an unquantized centre.
fn centre(b:u32) -> vec3f {
    return bitcast<vec3f>(vec3u(tree[b],tree[b+1u],tree[b+2u]));
}
fn spans(b:u32) -> vec3f {
    if (planted()) { return vec3f(unpack2x16unorm(tree[b+3u]),unpack2x16unorm(tree[b+4u]).x); }
    return centre(b+3u);
}
fn readKnot(i:u32) -> Knot {
    if (planted()) {
        let b=i*10u;
        let q=normalize(vec4f(unpack2x16unorm(tree[b+5u]),unpack2x16unorm(tree[b+6u]))*2.-1.);
        let c=unpack4x8unorm(tree[b+7u]);
        let m=unpack4x8unorm(tree[b+8u]);
        let n=normalize(m.xyz*2.-1.);
        let a=spans(b);
        let rgb=c.xyz*c.xyz;
        return Knot(vec4f(centre(b),a.x),vec4f(a.yz,q.xy),vec4f(q.zw,rgb.xy),
            vec4f(rgb.z,unpack2x16unorm(tree[b+4u]).y,n.xy),vec3f(n.z,c.w,m.w),tree[b+9u]);
    }
    let b=i*20u;
    return Knot(vec4f(centre(b),bitcast<f32>(tree[b+3u])),
        vec4f(centre(b+4u),bitcast<f32>(tree[b+7u])),
        vec4f(centre(b+8u),bitcast<f32>(tree[b+11u])),
        vec4f(centre(b+12u),bitcast<f32>(tree[b+15u])),centre(b+16u),tree[b+19u]);
}

// Stable ranks within one block, independent of the order lanes arrive in.
@group(2) @binding(0) var shadowMap: texture_depth_2d;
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
        let stride=select(20u,10u,planted());
        let b=i*stride;
        let links=tree[b+stride-1u];
        var weight = 1.;
        if (level.w != 0u) { weight = state[links & 0x1fffffffu].down; }
        if (weight > 0.) {
            let p = obj.origin.xyz + centre(b) * obj.origin.w - v.eye.xyz;
            let z = dot(p,v.fwd.xyz);
            let extent = spans(b);
            let radius = max(extent.x,max(extent.y,extent.z))*obj.origin.w;
            let pixels = radius / (v.px.z * max(0.001,z));
            let open = select(smoothstep(1.2,1.8,pixels),0.,(links & 0x80000000u)!=0u);
            down = weight * open;
            if (z > 0.001 && abs(dot(p,v.right.xyz)) < z*v.right.w+4.*radius && abs(dot(p,v.up.xyz)) < z*v.up.w+4.*radius) {
                share = weight * (1.-open);
                if (planted()) { share *= 1.-smoothstep(17.,25.,length(p)); }
                if (share>0.) {
                    let span = max(0.0001,dot(abs(v.fwd.xyz),obj.extent.xyz));
                    bin = u32(clamp(128. + 128.*(obj.center.w-z)/span,0.,255.));
                    if (planted()) { bin = u32(255./(1.+0.46*z)); }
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
fn torchShadow(p: vec3f) -> f32 {
    let c = v.tvp * vec4f(p,1.);
    if (c.w <= 0.05) { return 1.; }
    let uv = c.xy/c.w * vec2f(0.5,-0.5) + 0.5;
    if (any(uv<=vec2f(0.)) || any(uv>=vec2f(1.))) { return 1.; }
    let depth = textureLoad(shadowMap, vec2i(uv*vec2f(textureDimensions(shadowMap))),0);
    return 1.-0.94*smoothstep(0.009,0.048,c.w-0.05/max(depth,0.00001));
}

// A pale yellow-green belongs to a blade seen against the light.
// The two-sided normal already faces the eye.
fn transmitted(cosine: f32, through: f32) -> vec3f {
    let leaf=smoothstep(0.20,0.34,through);
    let pigment=mix(vec3f(1.),vec3f(1.23,1.74,0.47),leaf);
    return vec3f(max(cosine,0.))+pigment*(1.55*through*max(-cosine,0.));
}
fn daylight(l: Light, p: vec3f, n: vec3f, through: f32) -> vec3f {
    let delta = l.pos + vec3f(0.,1.4,0.) - p;
    let d = max(length(delta),0.01);
    let r = l.radius/0.6;
    let down = max(delta.y,0.);
    let rim = (length(delta.xz)-0.65*r)/(0.28*down+0.6*r);
    let sky = (1.-smoothstep(0.12,1.28,rim))*(1.-smoothstep(l.reach-4.,l.reach,distance(l.pos,p)));
    let disc = r*r/(d*d+r*r)*min(1.,(down+0.28*r)/d);
    let cosA = dot(n,delta)/d;
    let f = sky*disc*smoothstep(0.,0.6,down)*min(vec3f(1.),0.12+transmitted(cosA,through));
    return vec3f(5.1,6.3,7.6)*f*(1.+2.6*smoothstep(vec3f(0.025),vec3f(0.24),f));
}
fn irradiance(p: vec3f, n: vec3f, through: f32, rough: f32, toward: vec3f) -> vec3f {
    var light = vec3f(obj.extent.w);
    for (var j=0u; j<obj.sizes.z; j++) {
        let lamp = obj.lights[j];
        if (planted() && lamp.seed==0x534b5900u) {
            light += daylight(lamp,p,n,through);
        }
        let d = lamp.pos-p;
        if (planted() && length(d)>lamp.reach) { continue; }
        let r2 = max(dot(d,d),0.0001);
        var l = d*inverseSqrt(r2);
        var e = 1./(r2+lamp.radius*lamp.radius);
        if (lamp.kind==3u) { l = -lamp.dir; e=1.; }
        else if (lamp.kind==1u) { e*=smoothstep(lamp.cone,mix(lamp.cone,1.,0.5),dot(-l,lamp.dir)); }
        else if (lamp.kind==2u) { l = -lamp.dir; e=1.-smoothstep(0.75,1.,length(d-l*dot(d,l))/lamp.radius); }
        let cosine = dot(n,l);
        let response=select(vec3f(max(cosine,0.)+through*max(-cosine,0.)),
            transmitted(cosine,through),planted());
        light += lamp.color*e*response;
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
    var visibility = 1.;
    if (planted()) { visibility = torchShadow(p); }
    var direct = visibility*v.torch.w*beam/(r2+0.02);
    if (planted()) {
        // Compress the hot centre of the beam on living tissue. Leave
        // the penumbra, earth and rock at the scene exposure.
        direct /= 1.+1.05*direct*smoothstep(0.19,0.25,through);
    }
    light += v.torch.rgb*direct*(max(c,0.)+through*max(-c,0.)+select(0.12,0.036,planted())*(1.-rough)*pow(gloss,24.));
    if (planted()) {
        let cell = canopyCell(p);
        let mass = density[cell];
        let above = density[cell+1u]-p.y;
        let shade = exp(-0.50*mass*smoothstep(-0.018,0.038,above));
        return (0.21+0.79*shade)*light*(0.27/(1.+1.36*through));
    }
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
    let k = readKnot(i);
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
    let variance = select(0.16,0.075,planted());
    let xx = sqrt(a+variance);
    let yx = b/xx;
    let yy = sqrt(max(0.001,c+variance-yx*yx));
    let alpha = min(1.,k.d.y*sqrt(det)/(xx*yy))*state[i].share;
    let toward = normalize(-delta);
    let normal = vec3f(k.d.zw,k.e.x);
    let n = select(-normal,normal,dot(normal,toward)>=0.);
    var rgb = vec3f(k.c.zw,k.d.x)*irradiance(p,n,k.e.y,k.e.z,toward);
    if (planted()) {
        let thick = smoothstep(0.065,0.42,axes.z/max(axes.x,0.001));
        let mineral = 1.-smoothstep(0.01,0.12,k.e.y);
        rgb *= (1.-0.33*mineral)*(1.-0.18*thick);
    }
    let slot = state[i].slot;
    let j = totals.bins[slot/obj.sizes.y]+hist[slot]+state[i].rank;
    let radius = 2.0+0.45*alpha;
    var profile = radius;
    if (planted()) {
        // Resolve the incident direction along the two projected axes.
        // Three unorm bytes fit exactly in the spare float of the basis.
        let ex = dx/xx;
        let ey = (dy-yx*ex)/yy;
        let t = v.tpos.xyz-p;
        let sky = normalize(obj.lights[0].pos-p);
        let l = turn(q,mix(sky,normalize(t),v.torch.w/(v.torch.w+dot(t,t)+0.001)));
        let relief = smoothstep(0.04,0.49,axes.z/max(axes.y,0.0001));
        profile = f32(pack4x8unorm(vec4f(0.5+0.5*vec2f(dot(l,ex),dot(l,ey)),relief,0.)));
        if ((k.links & 0x20000000u)!=0u) {
            // The spare float carries the outward direction in screen
            // ellipse coordinates for a terminal leaf margin.
            profile = -1.-f32(pack4x8unorm(vec4f(0.5+0.5*vec2f(ex.y,ey.y),0.,0.)));
        }
    }
    output[j] = Ellipse(v.vp*vec4f(p,1.),vec4f(xx,yx,yy,profile),vec4f(rgb,alpha));
}
