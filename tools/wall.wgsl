fn cubeIndex(v: vec3u) -> u32 { return v.x + 256u*(v.y+256u*v.z); }
fn brickIndex(v: vec3u) -> u32 { let b=v/8u; return 16777216u+b.x+32u*(b.y+32u*b.z); }
fn markCube(d: f32, stage: u32) -> u32 { return (bitcast<u32>(d) & ~7u) | stage; }

// Bracket the first sign change independently of splat depth and candidate lists.
@compute @workgroup_size(64) fn wallRays(@builtin(global_invocation_id) g: vec3u) {
  if (g.x >= ch.first) { return; }
  let at = 8u*g.x;
  let dir = bitcast<vec3f>(vec3u(probe[at],probe[at+1u],probe[at+2u]));
  // Nonzero modes sample one world point instead of tracing a ray.
  // Vary the list and the voxel early-out independently at 6 mm spacing.
  let mode = u32(bitcast<f32>(probe[at+7u]));
  if (mode != 0u) {
    let p = dir;
    nn = -1;
    care_ = 1e9;
    if (mode == 2u || mode == 3u || mode == 6u) {
      gather(p, 0.05 + REACH_ + 0.30 + 0.006 * 3.5);
    }
    if (mode == 2u || mode == 3u || mode == 5u) { care_ = 0.006 * 2.6; }
    let h = map(p);
    var a = array<f32,8>(h.d, liftT_, covR_, 0.0, f32(covW_), f32(covO_), covB_, covF_[0]);
    if (mode == 3u || mode == 4u) {
      a = array<f32,8>(covD_[0].x,covD_[0].y,covD_[0].z,0.0, f32(covK_[0]),f32(covN_),f32(bitcast<u32>(h.lp.x)),f32(nn));
    }
    let win = bitcast<u32>(h.lp.x);
    if (mode == 7u) {
      a = array<f32,8>(covH[covK_[0]].lo, covH[covK_[0]].top, covH[covK_[0]].slope,0.0,prims[win].blend, f32(prims[win].op), f32(prims[win].layer), liftM_);
    }
    if (mode == 8u) {
      a = array<f32,8>(sdPrim(prims[win],p),sdPrim(prims[max(0,covO_)],p),sdPrim(prims[max(0,covW_)],p),0.0,prims[max(0,covO_)].blend,prims[max(0,covW_)].blend,prims[max(0,covO_)].par.y,prims[max(0,covW_)].par.y);
    }
    for (var j=0u;j<8u;j++) { probe[at+j]=bitcast<u32>(a[j]); }
    return;
  }
  var lo = 0.0;
  var t = 0.01;
  var hi = 0.0;
  var mat = 0u;
  var k = 0u;
  var id = 0u;
  var residual = 0.0;
  nn = -1;
  for (var i = 0; i < 100; i++) {
    let p = ch.lo + dir*t;
    let h = map(p);
    mat = h.mat;
    k = bitcast<u32>(h.lp.x);
    id = u32(covN_);
    residual = h.d;
    if (h.d <= 0.0) { hi = t; } else { lo = t; }
    if (hi > 0.0) {
      if (hi-lo < 0.000035) { break; }
      t = (lo+hi)*0.5;
    } else {
      t += clamp(h.d*0.75,0.001,0.6);
      if (t > 8.0) { break; }
    }
  }
  let p = ch.lo + dir*t;
  probe[at] = bitcast<u32>(p.x);
  probe[at+1u] = bitcast<u32>(p.y);
  probe[at+2u] = bitcast<u32>(p.z);
  probe[at+3u] = bitcast<u32>(hi);
  probe[at+4u] = bitcast<u32>(f32(mat));
  probe[at+5u] = bitcast<u32>(f32(k));
  probe[at+6u] = bitcast<u32>(f32(id));
  probe[at+7u] = bitcast<u32>(residual);
}
