//! A deck consumes a part of the old court. The cut extends all the way
//! through the common floor. The rest of the arcade stays at street level.
use super::*;
use campus::Garage;
pub(super) const RISE:f32=3.64;
pub(super) fn frame(r:Garage,g:F)->F{
    g.sub(r.site.c.x,0.,r.site.c.z,r.axis as f32*RIGHT).sub(0.,0.,-r.depth/2.,0.)
}
impl Build<'_>{
    // On a deep deck the upper aisle can climb half a storey further.
    // Its tail faces the lift, with the return ramp at the other end.
    /// A strip in a garage. Some of its light leaves upward, so that the
    /// ceiling over it is not left to the ragged shadow of its own housing.
    fn hung(&mut self,f:F,c:[f32;3],w:f32,col:Vec3){
        self.strip(f,c,w,col);
        self.lamp(f,[c[0],c[1]+0.27,c[2]],col*0.9,3.5);
    }
    fn split_deck(&mut self,at:F,h:f32,d:f32){
        let rise=RISE*0.5;
        let (lo,hi)=(13.55,d-10.45);
        let z=(lo+hi)*0.5;
        let run=13.6;
        let (l,r)=(8.-h,h-4.-run);
        self.b(at,[(l+r)*0.5,rise*0.5,z],[r-l,rise,hi-lo],CONCRETE);
        self.b(at,[(l+r)*0.5,rise+0.012,z],[r-l,0.037,hi-lo],ASPHALT);
        self.add(Prim::prism(at.at(r+run*0.5,rise*0.5,z),at.q,
            vec3(run*0.5,rise*0.5,(hi-lo)*0.5),0.012),ASPHALT);
        self.climb(at.sub(0.,0.,z,0.),l-3.56,3.56,0.,rise,2.52);
        for edge in [lo+0.14,hi-0.14]{
            self.rail(at,[l,rise,edge],[r,rise,edge],STEEL);
            self.rail(at,[r,rise,edge],[r+run,0.,edge],STEEL);
            let lip=if edge<z{z-1.26}else{z+1.26};
            self.rail(at,[l,rise,edge],[l,rise,lip],STEEL);
        }
        for k in 0..((r-l-2.)/2.68) as usize{
            self.b(at,[l+1.+2.68*k as f32,rise+0.04,hi-2.96],[0.098,0.02,4.69],STRIPE);
        }
    }

    pub(super) fn garage(&mut self,s:&Campus,r:Garage,g:F,a:&Aabb,detail:Detail){
        let f=frame(r,g);
        let (h,d)=(r.half,r.depth);
        if !a.grow(h+d+10.).has(f.o){return}
        let end=d-4.2;
        let run=(h-6.).min(22.);
        let stair=5.9-h;
        let bulk=if s.history.age>0.51{BRICK}else{CONCRETE};
        for j in -r.down..=r.up{
            let y=j as f32*RISE;
            let at=f.sub(0.,y,0.,0.);
            self.key=mix(s.key^j as u32);
            let lip=j> -r.down;
            let deck=Rect{c:pt(0.,d/2.),u:h,v:d/2.};
            let ramps=[Rect{c:pt(0.,end),u:run,v:2.85},
                       Rect{c:pt(stair,6.4),u:3.4,v:1.32}];
            if lip || j<0{
                for p in buildings::subtract(&deck.corners(),ramps.iter().filter(|_|lip).map(|c|c.corners())){
                    self.slab(at,&p,-0.169,0.34,CONCRETE)
                }
            }
            if j<0{
                for (a,b) in campus::edges(&deck.corners()){
                    let (w,l)=at.line(a,b);
                    self.b(w,[0.,RISE/2.,0.],[l+0.19,RISE,0.29],bulk);
                    self.b(w,[0.,0.97,0.15],[l,0.32,0.04],if j== -1{BLUE}else{STRIPE});
                }
            }else if j>0{
                for (a,b) in campus::edges(&deck.corners()){
                    let (w,l)=at.line(a,b);
                    self.b(w,[0.,0.48,0.],[l,0.96,0.31],CONCRETE);
                    self.pipe(w,[-l/2.,1.05,0.],[l/2.,1.05,0.],0.061,STEEL)
                }
            }
            if j<r.up{
                for z in [3.25,d*0.51,end-3.65]{
                    let n=(2.*h/7.9).ceil() as i32;
                    self.b(at,[0.,RISE-0.37,z],[2.*h,0.46,0.48],CONCRETE);
                    for i in 0..=n{
                        let x=(h-0.5)*(2.*i as f32/n as f32-1.);
                        self.b(at,[x,1.64,z],[0.52,3.28,0.48],CONCRETE);
                        self.b(at,[x,0.85,z],[0.56,0.36,0.52],if j==0{STRIPE}else{BLUE});
                        if i<n && (i+j)%2==0{
                            self.hung(at,[x+3.1,RISE-0.71,z],2.51,COLD*1.6)
                        }
                    }
                }
                // Stack runs above one another. Keep the return lane at
                // either end and a full floor of clearance below the slope.
                let slope=RISE.atan2(2.*run);
                let q=at.q*Quat::from_rotation_z(slope);
                self.add(Prim::cuboid(at.at(0.,RISE/2.-0.11,end),q,
                    vec3(run.hypot(RISE/2.)+0.08,0.13,2.86),0.018),ASPHALT);
                for side in [-1.,1.]{
                    self.add(Prim::cuboid(at.at(0.,RISE/2.+0.037,end+2.35*side),q,
                        vec3(run.hypot(RISE/2.),0.015,0.075),0.),STRIPE);
                    self.rail(at,[-run,0.,end+side*2.71],[run,RISE,end+side*2.71],STEEL);
                }
                self.climb(at.sub(stair,0.,6.4,0.),-3.47,6.94,0.025,RISE,2.57);
            }
            if lip{
                for sign in [-1.,1.]{
                    self.b(at,[0.,0.47,end+sign*2.96],[run*2.,0.94,0.22],CONCRETE);
                    self.rail(at,[stair-3.43,0.,6.4+sign*1.39],[stair+3.43,0.,6.4+sign*1.39],STEEL);
                }
                if j==r.up{
                    self.rail(at,[-run,0.,end-2.81],[-run,0.,end+2.81],STEEL);
                    self.rail(at,[stair-3.45,0.,5.03],[stair-3.45,0.,7.77],STEEL)
                }
            }
            // The stair and standing lift share a landing on every floor.
            self.b(at,[stair,1.81,9.73],[4.42,3.62,3.04],bulk);
            self.b(at,[stair,1.3,11.28],[2.35,2.59,0.15],FRAME);
            for sign in [-1.,1.]{
                self.b(at,[stair+sign*0.517,1.2,11.37],[1.017,2.36,0.08],STEEL)
            }
            self.note(at,[stair+1.43,1.43,11.31],"Lift lobby","Lift isolated. Use the adjacent stairs to reach the concourse.");
            if detail!=Detail::Inside{continue}
            self.hung(at,[stair,2.85,11.66],2.12,WHITE*1.5);
            if j<0{
                self.b(at,[h-3.6,1.52,8.],[6.93,3.14,0.24],TILE);
                self.wall(at.sub(h-7.,0.,5.5,RIGHT),-2.6,2.6,3.11,&[(0.,1.47,2.36)],bulk);
                for x in [h-2.,h-4.3]{
                    self.pipe(at,[x,0.34,6.6],[x,0.34,4.82],0.29,ENAMEL);
                    self.pipe(at,[x,0.34,4.86],[x,2.71,4.86],0.095,PIPE);
                    self.pipe(at,[x,2.71,4.86],[h-0.16,2.71,4.86],0.095,PIPE);
                }
                self.b(at,[h-3.15,0.04,6.94],[5.59,0.06,0.63],GRATE);
                self.hung(at,[h-3.25,2.91,6.91],1.39,COLD);
            }
            if j==r.up && r.way{
                self.way(s.key,at.sub(h-6.,0.,2.1,0.),Way::Garage)
            }
            let split=j==r.up && j>0 && !r.way && d>=35.;
            if split{self.split_deck(at,h,d)}
            for i in 0..((2.*h-18.)/2.71) as usize{
                let x=12.-h+i as f32*2.71;
                if x<h-9.{
                    self.b(at,[x,0.052,6.32],[0.108,0.017,4.8],STRIPE);
                    if !split{self.b(at,[x,0.052,d*0.51+2.52],[0.108,0.017,4.77],STRIPE)}
                }
            }
        }
    }
}
