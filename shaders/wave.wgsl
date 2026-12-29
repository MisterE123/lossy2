// Linked 16 by 16 pages. The last 16 KiB of wbd name the beds and their neighbours.
// Each step of the water has its own time, age of the splash and place of the feet (flow.rs, `moment`); what is not a step, the light among them, has those of the picture.
struct Wu { org: vec4i, /* cell at the corner; pictures so far; 1: dense fixture, 2: linked pages */ at: vec4f, /* reference height for contact packing, length of a step, time, how strongly it goes back to rest */ body: vec4f, /* the walker's feet, how wide they are */ bvel: vec4f, /* how they move; 1: in the water */ torch: vec4f, /* where the lamp is; its power */ net: vec4f, /* the lamp's mirror image in the water looks up out of it: what it sees gets the light that the water throws */ splash: vec4f, /* where someone jumped in (x, z), seconds since, how hard */ mir: mat4x4f, rain: vec4f, /* 0 idle, else 1 + drops due, step number, fraction, wet contacts */ drops: array<vec4f,16>, entry: array<vec4f,4>, impacts: array<vec4f, 12>, eye: vec4f, pads: array<vec4f,14> }
const WN = 256;
const WD = 0.08;
// Behind these cells in wsa, for each: mud and sand that are stirred up in it (how much light they take away on the way straight down), how much water stands in it (m: from its ground to its surface, or under rock to the roof of the passage), what its ground is made of (scene_bed) and how much of its skin of loose dirt is left
const SILT = 65536u;
// and behind those the current that the plan has worked out for each (the map's water on its way from spring to outlet): along x and z (m/s), and 1 where the rock lies on the water, so that no slope of the surface can drive it; and a spare word.
const DRIFT = 131072u;
// After pressure, the last wet contact in
// each vertical line. Height, time, film depth and world key.
const SKIN_AT = 327680u;
// First depth moments of entrainment and turbulence, and the two
// pairs of directional short-wave energies, per unit density and area.
const MIX = 393216u;
// So much water clings to rough rock and does not flow (m)
const FILM = 0.0005;
const CN = 384;
const CL = 7;
struct Wave { ok: bool, rest: f32, e: f32, g: vec2f, v: vec2f, gas: vec2f, deep: f32, moment: f32, short: vec4f }
// Two depths in metres. Bias the high half into the normal range
// of the containing float. Empty cells always have the all-zero word.
fn airOf(x: f32) -> vec2f {
  return max(unpack2x16float(bitcast<u32>(x)) - vec2f(0.0, 1.0), vec2f(0.0)) * 0.0625;
}
fn airWord(gas: vec2f) -> f32 {
  if (gas.x + gas.y <= 0.00001) { return 0.0; }
  return bitcast<f32>(pack2x16float(gas * 16.0 + vec2f(0.0, 1.0)));
}
// Apparent elevation is gas volume. It never enters pressure or flux.
// Only air that has reached the top raises the visible interface.
// Most of a plume is submerged. Keep the same emergence law for
// the intersection and for its derivative in waveAt.
fn bubbleLift(gas: vec2f, depth: f32) -> f32 {
  return min(0.12 * gas.x + gas.y, 0.18 * max(depth, 0.0));
}
// The bed buffer ends in one directory, four vec4s per page (pages.rs).
// A stack belongs to a horizontal tile. Only spatial queries walk it.
// A stencil already knows its page and follows fixed neighbour links.
var<private> waterSlot: i32 = -1;
var<private> waterCorner: vec2i;
var<private> waterPrev: vec4i;
var<private> waterNext: vec4i;
fn pageWord(slot: i32, row: u32) -> vec4i {
  return bitcast<vec4i>(wbd[SILT + 4u*u32(slot) + row]);
}
fn useWaterPage(slot: i32) {
  waterSlot = slot;
  waterPrev=vec4i(-1); waterNext=vec4i(-1);
  if (slot >= 0) {
    waterCorner=pageWord(slot,0u).xy;
    waterPrev=pageWord(slot,1u);
    waterNext=pageWord(slot,2u);
  }
}
fn pageLocal(c: vec2i) -> u32 { return u32((c.x&15) + (c.y&15)*16); }
fn wvIn(c: vec2i) -> bool {return all(c>=wu.org.xy) && all(c<wu.org.xy+WN);}
fn pageHead(c: vec2i) -> i32 {
  let tile = ((c-wu.org.xy)>>vec2u(4))&vec2i(15);
  return pageWord(tile.x+16*tile.y,3u).x;
}
// The contact being queried supplies the height. An explicit sheet
// number takes precedence for the sight line, even under another pool.
// Light travels down to the first exposed surface below its source.
// A second storey above the lamp cannot receive this ray.
const BELOW_LIGHT = -2;
const ON_BED = -3;
const ON_FACE = -4;
fn waterPage(c: vec2i, y: f32, sheet: i32) -> i32 {
  var best = -1;
  var distanceToWater = 1e9;
  var slot = pageHead(c);
  for (var layer=0; slot>=0 && layer<256; layer++) {
    let address=pageWord(slot,0u);
    if (any(address.xy!=(c&vec2i(-16)))) {
      slot=pageWord(slot,3u).y;
      continue;
    }
    if (sheet>=0) {
      if (address.z==sheet) {return slot;}
    } else {
      let at=256u*u32(slot)+pageLocal(c);
      let b=wbd[at];
      if (b.w>0.5 && (sheet!=BELOW_LIGHT ||
          (b.y<y-0.05 && b.x<b.y && wsa[at+DRIFT].z<0.5))) {
        // The dry continuation of an upper course must not steal
        // light or a landing from the exposed water underneath.
        let dry=select(0.0,16.0,b.w<0.9 || b.x>=b.y);
        var gap = dry+max(0.0,max(b.x-y,y-b.y))+0.002*abs(b.y-y);
        if (sheet==ON_FACE || sheet==ON_BED) {
          // Within one cell of the same interface, use the incoming
          // discharge. A dry continuation has no claim on the contact.
          let a=wsa[at];
          let off=abs(select(b.y+a.x,b.x,sheet==ON_BED)-y);
          let h=wsa[at+SILT].z;
          let flux=min(h,0.12)*length(a.yz);
          gap=off-0.08*min(1.0,flux*12.0)+select(0.,16.,h<=FILM || wsa[at+DRIFT].z>0.5 || b.w<0.9);
        }
        if (gap<distanceToWater) {best=slot; distanceToWater=gap;}
      }
    }
    slot = pageWord(slot,3u).y;
  }
  return best;
}
fn waterQuery(c: vec2i,y: f32,sheet:i32) {
  if (wu.org.w==2) {useWaterPage(waterPage(c,y,sheet));}
}
// Rock contact has a separate world key. Dense solver fixtures also
// use this ordering when they supply a bed without a page directory.
fn rockIndex(c: vec2i) -> u32 {return u32(c.x&255)+256u*u32(c.y&255);}
fn rockKey(c: vec2i) -> f32 {
  let b = (c >> vec2u(8u)) & vec2i(4095);
  return f32(b.x + 4096*b.y + 1);
}
fn wvKey(c: vec2i) -> f32 {
  if (wu.org.w!=2) {return rockKey(c);}
  return f32(pageWord(waterSlot,0u).w);
}
fn wvAt(c: vec2i) -> u32 {
  // The stencil reaches at most two cells. The centre and its eight
  // neighbours fit in two link words and the current slot.
  let d=(c-waterCorner)>>vec2u(4);
  let i=dot(d,vec2i(1,3));
  let ix=u32(select(i+4,i-1,i>0))&3u;
  let other=select(waterPrev,waterNext,i>0)[ix];
  let slot=select(other,waterSlot,i==0);
  let k=select(SILT,u32(slot)*256u+pageLocal(c),slot>=0);
  return select(rockIndex(c),k,wu.org.w==2);
}
fn wvInside(c: vec2i) -> vec4f {
  let k=wvAt(c);
  if (k==SILT) {return vec4f(0);}
  let b=wbd[k];
  if (wu.org.w!=2 && b.z!=rockKey(c)) {return vec4f(0);}
  return b;
}
fn wvBed(c: vec2i) -> vec4f {
  if (wu.org.w!=2 && !wvIn(c)) {return vec4f(0);}
  return wvInside(c);
}
fn litBed(c:vec2i) -> vec4f {
  waterQuery(c,wu.torch.y,BELOW_LIGHT);
  return wvBed(c);
}
fn bedNear(c:vec2i,y:f32) -> vec4f {
  waterQuery(c,y,-1);
  return wvBed(c);
}
// how murky what is stirred up makes the water at a place, per metre: by mud, by sand. Both are weighed by how much water there is, so that at the shore, where it ends, nothing stands out. A ray asks on its own storey.
fn siltAt(at: vec3f) -> vec2f { let q = at.xz; let p = q / WD - 0.5; let c = vec2i(floor(p + 0.5)); if (wu.org.w == 0 || any(c <= wu.org.xy) || any(c >= wu.org.xy + WN - 1)) { return vec2f(0.0); } waterQuery(c,at.y,-1); let f = p - vec2f(c); let wx = vec3f(0.5 * (0.5 - f.x) * (0.5 - f.x), 0.75 - f.x * f.x, 0.5 * (0.5 + f.x) * (0.5 + f.x)); let wz = vec3f(0.5 * (0.5 - f.y) * (0.5 - f.y), 0.75 - f.y * f.y, 0.5 * (0.5 + f.y) * (0.5 + f.y)); var o = vec3f(0.0);
  for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) { let k = c + vec2i(i, j); let b = wvBed(k); if (b.w > 0.5) { let m = wsa[wvAt(k) + SILT].xyz; let off = max(b.x - at.y, at.y - b.x - m.z); o += clamp((0.40 - off) * 4.0, 0.0, 1.0) * wx[i + 1] * wz[j + 1] * m; } } } return o.xy / max(o.z, 0.01); }
// Short gravity-capillary waves. Two positive half floats per axis.
// Scale for the energy of a drop. No energy is stored in a dry word.
fn bands(x: vec2f) -> vec4f {
  return vec4f(unpack2x16float(bitcast<u32>(x.x)),unpack2x16float(bitcast<u32>(x.y)))/65536.0;
}
fn shortWord(x: vec4f) -> vec2f {
  let q = min(max(x,vec4f(0.0))*65536.0,vec4f(1024.0));
  return bitcast<vec2f>(vec2u(pack2x16float(q.xy),pack2x16float(q.zw)));
}
// the water over a place, smooth from cell to cell; g: how its whole surface slopes
fn waveAt(q: vec2f) -> Wave {return waveOn(q,wu.eye.y,-1);}
fn waveOn(q: vec2f,y:f32,sheet:i32) -> Wave { var o: Wave; o.ok = false; if (wu.org.w == 0) { return o; } let p = q / WD - 0.5; let c = vec2i(floor(p + 0.5)); if (any(c <= wu.org.xy) || any(c >= wu.org.xy + WN - 1)) { return o; } let f = p - vec2f(c);
  waterQuery(c,y,sheet);
  let mid = wvInside(c); if (mid.w < 0.5) { return o; }
  let centre=wvAt(c);
  let inside=wu.org.w==2 && all((c&vec2i(15))<vec2i(15)) && all((c&vec2i(15))>vec2i(0));
  let m = wsa[centre];
  let wx = vec3f(0.5 * (0.5 - f.x) * (0.5 - f.x), 0.75 - f.x * f.x, 0.5 * (0.5 + f.x) * (0.5 + f.x)); let wz = vec3f(0.5 * (0.5 - f.y) * (0.5 - f.y), 0.75 - f.y * f.y, 0.5 * (0.5 + f.y) * (0.5 + f.y)); let dx = vec3f(f.x - 0.5, -2.0 * f.x, f.x + 0.5); let dz = vec3f(f.y - 0.5, -2.0 * f.y, f.y + 0.5);
  o.ok=true;
  for (var j=-1;j<=1;j++) {for (var i=-1;i<=1;i++) {
    let k=c+vec2i(i,j);
    var at=u32(i32(centre)+j*16+i);
    if (!inside) {at=wvAt(k);}
    var b=wbd[at];
    if (at==SILT || (wu.org.w!=2 && b.z!=rockKey(k))) {b=vec4f(0);}
    var s=m;
    var r=mid.y;
    var d=mid.x;
    let w=wx[i+1]*wz[j+1];
    if (b.w>0.5 && abs(b.y-mid.y)<0.3) {
      s=wsa[at]; r=b.y; d=b.x;
      if (wu.rain.x>0.0) {
        let mix_=wsa[at+MIX];
        o.moment+=w*mix_.x;
        o.short+=w*bands(mix_.zw);
      }
    }
    o.e += w * s.x; o.rest += w * r; o.v += w * s.yz; var lift = 0.0;
    if (s.w != 0.0) {
      let gas = airOf(s.w);
      o.gas += w * gas;
      lift = bubbleLift(gas, r + s.x - d);
    }
    o.deep += w * max(r + s.x - d, 0.0); o.g += vec2f(dx[i + 1] * wz[j + 1], wx[i + 1] * dz[j + 1]) * ((r-mid.y) + s.x + lift) / WD; } } return o; }
// The variance of unresolved slope is k² E / (g + sigma k²/rho).
// Reconstruct the four directional energies in local packets. Each
// vertex owns a bearing within its quadrant and a wavelength near 10 cm.
// Use a partition of energy (squared amplitude), including across the
// two overlapping current histories. The light net sees the same slopes.
fn roughWater(w: Wave) -> f32 {
  return min(0.18,sqrt(370.0*dot(w.short,vec4f(1.0))));
}
fn waterSlope(w: Wave, q: vec2f) -> vec2f {
  let power=dot(w.short,vec4f(1.0));
  if (power<1e-9) {return w.g;}
  let t=wu.at.z;
  var slope=vec2f(0);
  for(var j=0;j<2;j++) {
    let u=fract(t*1.6+0.5*f32(j))-0.5;
    let p=(q-w.v*(u*0.625))*3.2;
    let base=floor(p);
    for (var i=0;i<4;i++) {
      let site=base+vec2f(f32(i&1),f32(i>>1));
      let r=h33(vec3f(site,f32(j)+9.7));
      let d=p-site;
      let weight=(1.0-abs(d.x))*(1.0-abs(d.y))*(1.0-2.0*abs(u));
      let bin=(i32(site.x)&1)+2*(i32(site.y)&1);
      let a=1.50*(r.x-0.5);
      let axis=vec2f(cos(a),sin(a))*select(1.0,-1.0,(bin&1)!=0);
      let dir=select(axis,vec2f(-axis.y,axis.x),bin>1);
      let k=51.0+23.0*r.y;
      let phase=k*dot(dir,d)/3.2-sqrt(k*(9.81+0.000072*k*k))*t+6.283*r.z;
      slope+=dir*cos(phase)*sqrt(weight*w.short[bin]);
    }
  }
  return w.g+slope*sqrt(min(2680.0,0.235/power));
}
