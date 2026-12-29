// The existing netwipe pass finds the sky once per 4x4 launch cells.
// Keep the first underwater blocker as well, so a submerged overhang
// shadows receivers without having to trace from every screen pixel.
fn seaVisibility(g:vec2u) {
  let q = wu.net.xy+(vec2f(g)+2.)*wu.net.z;
  let p = vec3f(q.x,waters[0].level+seaHeight(q),q.y);
  let id = SHADE_BASE+(g.x+384u*g.y)/4u;
  var light = 1.-smoothstep(-0.9,0.5,seaOff(waters[0],q));
  var t = 0.06;
  for (var i=0; i<22 && t<31. && light>0.; i++) {
    let x=p+t*SKY_DIR;
    var r=airAt(x);
    // A missing brick is not solid rock. Above the local overhangs
    // the basin outline bounds the cliff until its crown.
    if (r == -1.) {
      if (t<6.) { light=0.; break; }
      r=clamp(-seaOff(waters[0],x.xz),0.,4.);
    }
    if (r<0.01) { light=0.; break; }
    light=min(light,smoothstep(0.,SKY_RADIUS*t,r));
    t+=clamp(r,0.12,5.);
  }
  if (t<31.) {light=0.;}
  var reach=0.;
  for (var i=0; i<14 && reach<8. && light>0.; i++) {
    let x=p-reach*SKY_UNDER;
    var r=airAt(x);
    // The conservative distance used for stepping is short by as much
    // as a voxel diagonal. Refine the last hit before shadowing sand.
    if (r<0.14) {r=airSoft(x);}
    if (r<0.015) {break;}
    reach+=max(r,0.06);
  }
  atomicStore(&wcs[id],pack2x16float(vec2f(light,reach*SKY_UNDER.y)));
}
fn seaCast(g:vec2u,q:vec2f,w:Wave) {
  let id=SHADE_BASE+((g.x&~3u)+384u*(g.y&~3u))/4u;
  let sky=unpack2x16float(atomicLoad(&wcs[id]));
  if (sky.x<=0. && wu.torch.w<=0.) { return; }
  let sea=basinSwell(q);
  let y=waters[0].level+sea.x;
  let s=seaSlope(q,wu.at.z,vec3f(0.,-1.,0.),wu.net.z*1.4,sea,w);
  let n=normalize(vec3f(-s.x,1.,-s.y));
  if (sky.x>0.) {
    let ray=refract(-SKY_DIR,n,0.75);
    let drift=ray.xz/max(-ray.y,0.2)+SKY_UNDER.xz/SKY_UNDER.y;
    let flux=sky.x*clamp(dot(SKY_DIR,n)/(SKY_DIR.y*n.y),0.,1.6);
    for (var i=0;i<4;i++) {
      let scale=dayScale(i);
      // Each ray carries the area of one launch cell. More of them
      // land on a large receiver in exactly the ratio of the areas.
      netput(DAY_FIRST+i,dayPoint(q+drift*DAY_H[i],scale),256.*flux/(scale*scale));
    }
  }
  if (wu.torch.w<=0.) {return;}
  let a=wu.torch.y-y;
  if (abs(a)<0.04) {return;}
  let d=normalize(vec3f(q.x,y,q.y)-wu.torch.xyz);
  let r=reflect(d,n);
  // A submerged lamp reflects back into the water and transmits up
  // through the window. Outside the critical angle refract gives zero.
  let eta=select(1.333333,0.75,a>0.);
  let v=refract(d,sign(a)*n,eta);
  let flat=refract(d,vec3f(0.,sign(a),0.),eta);
  for (var i=0;i<7;i++) {
    let h=HIGH[i];
    let side=select(-1.,1.,i<4);
    if (side*a>0.) {
      if (r.y*side>0.03) {
        let x=q+r.xz*(h/abs(r.y));
        netput(i,mix(wu.torch.xz,x,abs(a)/(abs(a)+h)),256.);
      }
    } else if (v.y*side>0.03 && flat.y*side>0.03) {
      let drift=v.xz/abs(v.y)-flat.xz/abs(flat.y);
      netput(i,q+drift*h*abs(a)/(abs(a)+h*eta),256.);
    }
  }
}
