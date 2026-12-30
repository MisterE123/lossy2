// Loose matter near the player (src/loose.rs, docs/WIND.md): what both the
// simulation and its drawing read. Lengths are metres. "Local" is measured from
// an anchor near the eye; lattices are addressed in whole world cells.
struct Loose {
    right:vec4f, up:vec4f, forward:vec4f, sun:vec4f,
    // eye from the anchor (y is the eye's own height), w: radius of the patch
    eye:vec4f,
    cascade:vec4f,
    // direction of the wind (x,z), strength 0..1, clock
    wind:vec4f,
    // where the gusts stand now (along the wind, across it); far ring's corner
    gust:vec4f,
    // sand window: its first world cell now and before; w of before: 1 all is new
    window:vec4i,
    // world cell of the anchor in the lattices of fragments and polygons
    lattice:vec4i,
    part:vec4f,
    // the same for sand cells and base cells
    cells:vec4i,
    cellpart:vec4f,
    // near grid's first corner from the anchor (x,z); seed; marks in this step
    snap:vec4f,
    // where and when: a mark's middle and way; half width, half length, depth
    marks:array<vec4f,16>,
    // little clouds from broken ground: place from the anchor, and the clock then
    puffs:array<vec4f,16>,
    // stairs cut into the ground: lip from the anchor and half width; run
    cuts:array<vec4f,16>,
}
@group(0) @binding(0) var<uniform> u:Loose;
// per base cell: height without crust, salt, sand, rock
@group(0) @binding(1) var<storage,read> base:array<vec4f>;
// per base cell: the wind's strength there over the open wind's, from the land
@group(0) @binding(2) var<storage,read> lee:array<f32>;

const FRAG=0.13;
const POLY=1.52;
const SAND_N=768;
const SAND_CELL=0.02;
const BASE_N=128;
const BASE_CELL=0.5;
// the near patch; crust and breaks are drawn much farther
const NEAR=7.;
// sand lies this thick, in micrometres
const REST=40000.;

fn lh(k:vec2i,salt:u32)->u32 {
    var v=(u32(k.x)*0x8da6b343u)^(u32(k.y)*0xd8163841u)^(salt*0xcb1ab31fu);
    v=(v^(v>>16u))*0x7feb352du;
    v=(v^(v>>15u))*0x846ca68bu;
    return v^(v>>16u);
}
fn unit2(h:u32)->vec2f {return vec2f(f32(h&65535u),f32(h>>16u))/65536.;}
fn unit1(h:u32)->f32 {return f32(h>>8u)/16777216.;}
// value noise, -1..1, on a lattice whose cell base is given
fn vn(origin:vec2i,q:vec2f,salt:u32)->f32 {
    let i=origin+vec2i(floor(q));
    let f=fract(q);
    let t=f*f*(3.-2.*f);
    let a=mix(unit1(lh(i,salt)),unit1(lh(i+vec2i(1,0),salt)),t.x);
    let b=mix(unit1(lh(i+vec2i(0,1),salt)),unit1(lh(i+vec2i(1,1),salt)),t.x);
    return mix(a,b,t.y)*2.-1.;
}
fn wrap(k:vec2i,n:i32)->u32 {
    let w=((k%vec2i(n))+vec2i(n))%vec2i(n);
    return u32(w.y*n+w.x);
}
fn ground_at(x:vec2f)->vec4f {
    let q=u.cellpart.zw+x/BASE_CELL;
    let i=u.cells.zw+vec2i(floor(q));
    let f=fract(q);
    let a=mix(base[wrap(i,BASE_N)],base[wrap(i+vec2i(1,0),BASE_N)],f.x);
    let b=mix(base[wrap(i+vec2i(0,1),BASE_N)],base[wrap(i+vec2i(1,1),BASE_N)],f.x);
    return mix(a,b,f.y);
}
// The wind near the ground, over the open wind: slack behind what stands up
// and fast over it, and in gusts that travel. The sand, the grains in the air
// and the dust all ask here, so they move together.
fn wind_at(x:vec2f)->f32 {
    let q=u.cellpart.zw+x/BASE_CELL;
    let i=u.cells.zw+vec2i(floor(q));
    let f=fract(q);
    let a=mix(lee[wrap(i,BASE_N)],lee[wrap(i+vec2i(1,0),BASE_N)],f.x);
    let b=mix(lee[wrap(i+vec2i(0,1),BASE_N)],lee[wrap(i+vec2i(1,1),BASE_N)],f.x);
    let dir=u.wind.xy;
    let at=u.gust.xy+vec2f(dot(x,dir)/7.,dot(x,vec2f(-dir.y,dir.x))/2.6);
    let gust=vn(vec2i(0),at,31u)+0.45*vn(vec2i(0),at*2.7,32u);
    return mix(a,b,f.y)*max(0.,1.+0.85*gust);
}
