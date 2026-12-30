// The sand, a thickness in each cell of 2 cm, in whole micrometres so that
// what is taken in one place lies in another. Grains hop down the wind, farther
// from high ground, and what is steep creeps and slides (Nishimori and Ouchi,
// 1993). Ripples, their crooked crests and the filling of prints come of that.
@group(1) @binding(0) var<storage,read_write> sand:array<i32>;
@group(1) @binding(1) var<storage,read_write> next:array<atomic<i32>>;

// the world cell kept in a slot of the window that begins at `first`
fn kept(slot:vec2i,first:vec2i)->vec2i {
    let m=((slot-first)%vec2i(SAND_N)+vec2i(SAND_N))%vec2i(SAND_N);
    return first+m;
}
fn local_of(k:vec2i)->vec2f {return (vec2f(k-u.cells.xy)-u.cellpart.xy+0.5)*SAND_CELL;}
fn here(k:vec2i)->i32 {return sand[wrap(k,SAND_N)];}
fn inside(k:vec2i)->bool {let d=k-u.window.xy;return all(d>=vec2i(0)) && all(d<vec2i(SAND_N));}

// cells that have just come into the window: rippled as the wind left them
@compute @workgroup_size(8,8) fn seed(@builtin(global_invocation_id) g:vec3u) {
    let k=kept(vec2i(g.xy),u.window.xy);
    let d=k-u.window.zw;
    if u.cells.x!=0x7fffffff && u.window.z!=0x7fffffff && all(d>=vec2i(0)) && all(d<vec2i(SAND_N)) {return;}
    var t=REST;
    let x=local_of(k);
    if ground_at(x).z>0.05 {
        // whole cells, so that far from the start of the world nothing is lost
        let across=vec2f(u.wind.x,u.wind.y);
        let along=vec2f(-u.wind.y,u.wind.x);
        let c=vec2f(k%vec2i(65536));
        let bend=vn(vec2i(0),vec2f(dot(c,across)*0.02,dot(c,along)*0.035),77u)*1.3
            +vn(vec2i(0),vec2f(dot(c,across)*0.07,dot(c,along)*0.11),78u)*0.45;
        let ph=6.2831853*(dot(c,across)/6.6+bend);
        t+=5500.*(sin(ph)+0.3*sin(2.*ph-0.9))+500.*(unit1(lh(k,5u))-0.5);
    }
    sand[wrap(k,SAND_N)]=i32(t);
}

// what leaves a cell in this step, and how far it flies
struct Gone {n:i32,hop:f32,to:vec2f}
fn gone(k:vec2i)->Gone {
    let t=here(k);
    let x=local_of(k);
    // a mark: a sole presses the sand out from under itself
    for(var j=0u;j<u32(u.snap.w);j++) {
        let a=u.marks[j*2u];
        let b=u.marks[j*2u+1u];
        let d=x-a.xy;
        let q=vec2f(dot(d,vec2f(-a.w,a.z))/b.x,dot(d,a.zw)/b.y);
        let r=length(q);
        if r<1. {
            let want=i32(b.z*1e6*(1.-smoothstep(0.72,1.,r)));
            let n=clamp(want,0,max(0,t-6000));
            // to the rim, a little beyond the sole, mostly ahead
            let out=q/max(r,0.05)*(1.08+0.26*unit1(lh(k,91u)));
            let p=a.xy+vec2f(-a.w,a.z)*out.x*b.x+a.zw*out.y*b.y;
            return Gone(n,0.,(p-x)/SAND_CELL);
        }
    }
    let wind=u.wind.z*wind_at(x);
    // under the speed that lifts a grain nothing goes
    if wind<=0.3 || ground_at(x).z<0.3 {return Gone(0,0.,vec2f(0.));}
    let dir=u.wind.xy;
    // in the lee of higher sand nothing is picked up
    let up=vec2i(round(-dir*3.));
    if inside(k+up) && here(k+up)-t>6000 {return Gone(0,0.,vec2f(0.));}
    let n=min(t,i32(600.*(wind-0.2)*(0.8+0.4*unit1(lh(k,u32(u.wind.w*97.))))));
    let hop=clamp(5.+4.*(f32(t)-REST)/10000.,1.,15.);
    return Gone(n,hop,dir*hop);
}

@compute @workgroup_size(8,8) fn lift(@builtin(global_invocation_id) g:vec3u) {
    let k=kept(vec2i(g.xy),u.window.xy);
    atomicStore(&next[wrap(k,SAND_N)],here(k)-gone(k).n);
}
@compute @workgroup_size(8,8) fn land(@builtin(global_invocation_id) g:vec3u) {
    let k=kept(vec2i(g.xy),u.window.xy);
    let a=gone(k);
    if a.n<=0 {return;}
    let p=vec2f(k)-vec2f(u.window.xy)+a.to;
    let i=u.window.xy+vec2i(floor(p));
    let f=fract(p);
    var left=a.n;
    for(var c=1;c<4;c++) {
        let at=i+vec2i(c&1,c>>1);
        let w=select(1.-f.x,f.x,(c&1)==1)*select(1.-f.y,f.y,(c>>1)==1);
        let share=min(left,i32(f32(a.n)*w));
        // beyond the window it stays where it came from
        if inside(at) {atomicAdd(&next[wrap(at,SAND_N)],share);left-=share;}
    }
    let first=select(k,i,inside(i));
    atomicAdd(&next[wrap(first,SAND_N)],left);
}
// creep and sliding, as equal and opposite flows between neighbours
fn flux(a:i32,b:i32)->i32 {
    let d=a-b;
    var f=d*9/200;
    // 33 degrees over 2 cm is 13 mm
    let steep=abs(d)-13000;
    if steep>0 {f+=sign(d)*steep/5;}
    return f;
}
@compute @workgroup_size(8,8) fn creep(@builtin(global_invocation_id) g:vec3u) {
    let k=kept(vec2i(g.xy),u.window.xy);
    let s=wrap(k,SAND_N);
    let t=atomicLoad(&next[s]);
    var v=t;
    let on=ground_at(local_of(k)).z>0.05;
    for(var j=0;j<4;j++) {
        let n=k+array<vec2i,4>(vec2i(1,0),vec2i(-1,0),vec2i(0,1),vec2i(0,-1))[j];
        if on && inside(n) && ground_at(local_of(n)).z>0.05 {v-=flux(t,atomicLoad(&next[wrap(n,SAND_N)]));}
    }
    sand[s]=v;
}
