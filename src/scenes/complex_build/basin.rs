use super::*;
use crate::plan::{Water, WET, wet_cell};

impl Build<'_> {
    // Cover the cell edges with the thickness of the coping.
    fn pool(&mut self, f: Frame, x: f32, z: f32, level: f32, depth: f32) {
        let n = (2.*(x.hypot(z)+0.24)/WET).ceil() as usize;
        let r = n as f32*WET*0.5;
        let mut cells = Vec::with_capacity(n*n);
        for j in 0..n {
            for i in 0..n {
                let d = f.q.conjugate()*vec3((i as f32+0.5)*WET-r,0.,(j as f32+0.5)*WET-r);
                let wet = d.x.abs()<x+0.14 && d.z.abs()<z+0.14;
                cells.push(wet_cell(0.,depth,wet,0.54,wet));
            }
        }
        self.out.mark(Water {lo:f.at(0.,level-depth,0.)-vec3(r,0.,r),
            hi:f.at(0.,level+0.022,0.)+vec3(r,0.,r),level:f.p.y+level,murk:0.86,
            tint:vec3(0.26,0.36,0.29), flow:0.035,mask:[0;4]}, n,n,&cells);
    }

    pub(super) fn cistern(&mut self, f: Frame, w: f32, l: f32, h: f32, water: f32, side: f32, doors: &[(Vec3,f32)]) {
        // The inspection walk goes between the door and the near parapet.
        let mut front = 1.22-l;
        for &(p,r) in doors {
            if p.z>0. && p.x.abs()<w-0.35 {return}
            if p.x.abs()>w-0.32 {front=front.max(p.z+r+0.35)}
        }
        // Leave a wider service walk opposite the supply.
        let shift = (w*0.16).min(0.46);
        let x = w-0.44-shift;
        let z = (l-front)*0.5-0.385;
        if z<0.32 {
            // Shallow riveted header tank where a passage crosses the room.
            let d = ((l-front)*0.5-0.185).max(0.175);
            let a = f.on(shift*side,0.,l-d-0.18,0.);
            for k in [-1.,1.] {
                self.bx(a,[k*(x+0.082),0.48,0.],[0.084,0.48,d+0.17],5);
                self.bx(a,[0.,0.48,k*(d+0.082)],[x,0.48,0.084],5);
                self.bx(a,[0.,0.961,k*(d+0.082)],[x+0.17,0.017,0.094],IRON);
                if k==side {
                    self.bar(a,[k*x*0.73,0.06,0.],[k*x*0.73,h,0.],0.079,5);
                } else {
                    self.bar(a,[k*x*0.51,0.71,0.],[k*x*0.51,0.71,d+0.22],0.047,ZINC);
                }
            }
            self.pool(a,x,d,0.81,0.81);
            return
        }
        let a = f.on(shift*side,0.,l-z-0.4,0.);
        let top = self.r.range(0.42,0.64);
        let level = top-0.19+water.min(1.)*0.118;
        for k in [-1.,1.] {
            self.bx(a,[k*(x+0.18),top*0.5,0.],[0.183,top*0.5+0.004,z+0.36],CONC);
            self.bx(a,[0.,top*0.5,k*(z+0.18)],[x,top*0.5+0.004,0.18],CONC);
            self.bx(a,[0.,top,k*(z+0.18)],[x+0.37,0.034,0.197],CONC);
            self.bx(a,[k*(x+0.18),top,0.],[0.19,0.034,z-0.017],CONC);
        }
        let supply = side*(x-0.23);
        self.bar(a,[supply,0.093,z-0.24],[supply,h,z-0.24],0.101,5);
        for y in [top+0.32,h-0.62] {
            self.add(Prim::pipe(a.at(supply,y,z-0.24),a.at(supply,y+0.068,z-0.24),0.151,0.,0.005),CAST);
            self.bx(a,[supply,y+0.032,z+0.092],[0.051,0.02,0.34],IRON);
        }
        // Smaller return to the wall, with a union and immersed strainer.
        let ret = -x*side*0.63;
        let y = top+0.44;
        self.bar(a,[ret,y,z+0.46],[ret,y,z-0.32],0.055,ZINC);
        self.bar(a,[ret,y,z-0.32],[ret,0.11,z-0.32],0.055,ZINC);
        self.add(Prim::pipe(a.at(ret,y,z+0.34),a.at(ret,y,z+0.41),0.136,0.,0.004),CAST);
        self.add(Prim::pipe(a.at(ret,0.09,z-0.32),a.at(ret,top+0.067,z-0.32),0.09,0.,0.006),CAST);
        self.pool(a,x,z,level,level);
        if x*z>0.75 {
            self.source(a.at(0.,level+0.18,0.),"deep water",0.32,51);
        }
        if water>0.12 {
            self.source(a.at(ret,y-0.21,z-0.055),"drip",0.66,52);
        }
        let u = x*0.54*side;
        for dx in [-0.206,0.206] {
            self.bar(a,[u+dx,0.061,0.145-z],[u+dx,top+0.57,0.145-z],0.021,GRIP);
            self.bar(a,[u+dx,top+0.57,0.145-z],[u+dx,top+0.57,-z-0.218],0.021,GRIP);
            self.bar(a,[u+dx,top+0.57,-z-0.218],[u+dx,top,-z-0.218],0.021,GRIP);
        }
        for i in 0..=2 {
            let y = top-0.236*i as f32;
            self.bar(a,[u-0.206,y,0.145-z],[u+0.206,y,0.145-z],0.017,ZINC);
        }
    }

    pub(super) fn puddle(&mut self, a: Frame, r: f32) {
        // The low point is below the slab. The floor clips the water.
        self.out.add(Prim::ellipsoid(a.at(0.,0.036,0.),a.q,vec3(r,0.076,r*0.67))
            .carve().mat(4).layer(7).seed(self.key));
        self.pool(a,r,r*0.67,-0.013,0.032);
    }
}
