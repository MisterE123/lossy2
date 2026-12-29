use super::*;

impl Build<'_> {
    pub(super) fn gantry(&mut self, a: Frame, w: f32, h: f32, loss: f32, side: f32) {
        // Two risers to the switch gallery. The motor skids stop short of it.
        let step = side*(w*0.22).min(0.71);
        let cabinet = -side*w*0.32;
        let edge = -side*(w-0.38);
        let return_end = step+side*0.84;
        let x = (edge+return_end)*0.5;
        self.bx(a,[x,0.164,0.482],[(edge-return_end).abs()*0.5,0.17,0.483],CONC);
        self.bx(a,[step,0.081,1.095],[0.536,0.086,0.136],CONC);
        self.board(a.on(cabinet,0.334,0.,0.),w*0.37,false,loss);
        // The header is let into the wall at the short end.
        self.bx(a,[edge,h*0.5,0.42],[0.145,h*0.5,0.19],CONC);
        self.bx(a,[edge,h-0.56,0.42],[0.214,0.123,0.233],CONC);
        let end = step-side*0.595;
        for u in [edge,(edge+end)*0.5,end] {
            self.bar(a,[u,0.32,0.91],[u,1.29,0.91],0.024,5);
        }
        for y in [0.81,1.29] {self.bar(a,[end,y,0.91],[edge,y,0.91],0.023,GRIP)}
        for i in 0..3 {
            let u = cabinet+side*(0.19+i as f32*0.094);
            self.bar(a,[u,2.29,0.12],[u,h,0.12],0.031,8);
        }
        self.bx(a,[0.,h-0.38,0.42],[w,0.136,0.081],5);
    }

    fn casting(&mut self, a: Frame, z: f32, r: f32, half: f32, mat: u32) {
        self.add(Prim::pipe(a.at(0.,0.,z-half),a.at(0.,0.,z+half),r,0.,0.009),mat);
    }

    pub(super) fn motor(&mut self, a: Frame, radius: f32, length: f32, h: f32, loss: f32, reserve: bool) {
        let l = length*0.5;
        let r = (radius*0.71).min(l*0.49);
        self.bx(a,[0.,0.112,0.],[radius,0.128,l],CONC);
        for x in [-r,r] {
            self.bx(a,[x,0.264,0.],[0.082,0.024,l*0.94],IRON);
            for z in [-0.86,0.,0.86] {self.bar(a,[x,0.24,z*l],[x,0.335,z*l],0.019,IRON)}
        }
        self.deposit(a.on(radius,0.,l*0.31,0.),0.32,l*0.61,DUST);
        // Small motors were worth taking. Keep the footprint, cut cable and cap.
        if reserve && (loss>0.27 || self.r.chance(0.31+loss)) {
            self.bx(a,[0.,0.24,0.],[(r-0.045).max(0.025),0.004,l*0.68],11);
            let z = -l*0.62;
            self.bar(a,[0.,0.21,z],[0.,0.51,z],0.074,CAST);
            self.add(Prim::pipe(a.at(0.,0.48,z),a.at(0.,0.56,z),0.127,0.,0.004),IRON);
            self.bar(a,[0.,h,l*0.38],[0.,h-0.64,l*0.38],0.029,8);
            self.bar(a,[0.,h-0.64,l*0.38],[0.096,h-0.84,l*0.38],0.016,8);
            self.deposit(a.on(0.,0.,-l-0.59,0.18),0.32,0.72,TRACE);
            return
        }
        self.deposit(a.on(-radius,0.,-l*0.62,0.),0.26,0.38,LIME);
        let axis = a.on(0.,r+0.375,0.,0.);
        // Only the coupling and the tail project beyond the castings.
        self.casting(axis,-0.356*l,0.11,l*0.142,IRON);
        self.casting(axis,0.822*l,0.11,l*0.048,IRON);
        // Two load-bearing bands stand proud of the shallow cast cooling ribs.
        let drum = axis.on(0.,0.,l*0.28,0.);
        let ribs = if reserve {4.} else {7.};
        self.add(Prim::pipe(drum.at(0.,0.,-l*0.5),drum.at(0.,0.,l*0.5),r,0.,0.009)
            .tag(ribs,0.),BARREL);
        for k in [-1.,1.] {
            self.casting(drum,l*k*0.445,r+0.03,0.019,CAST);
        }
        for z in [-0.62,0.04,0.62] {
            self.bx(a,[0.,0.355,z*l],[r,0.072,0.082],CAST);
            self.bx(a,[0.,0.43,z*l],[r*0.59,0.165,0.071],CAST);
        }
        self.casting(axis,-l*0.62,r*1.07,l*0.128,CAST);
        self.casting(axis,-l*0.77,r*0.72,l*0.06,IRON);
        self.casting(axis,-l*0.88,r*0.35,l*0.07,CAST);
        let y = r+0.375;
        for (z,rad) in [(-0.62,if reserve {0.051} else {0.085}),(0.38,0.028)] {
            self.bar(a,[0.,y+r-0.03,z*l],[0.,h,z*l],rad,5);
            for u in [y+r+0.18,h-0.4] {
                self.add(Prim::pipe(a.at(0.,u-0.024,z*l),a.at(0.,u+0.024,z*l),rad*1.57,0.,0.003),IRON);
            }
        }
        self.bx(a,[0.,y+r,l*0.38],[0.141,0.097,0.115],CAST);
    }

    pub(super) fn vessel(&mut self, a: Frame, r: f32, h: f32, filter: bool) {
        let top = (h-0.54).min(self.r.range(1.95,2.94));
        let mat = if filter {10} else {5};
        self.add(Prim::pipe(a.at(0.,0.23,0.),a.at(0.,top,0.),r,0.,0.068),mat);
        self.add(Prim::ellipsoid(a.at(0.,top-0.065,0.),a.q,vec3(r,0.215,r)),mat);
        for y in [0.32,top*0.61,top-0.09] {
            self.add(Prim::torus(a.at(0.,y,0.),a.q,r,0.026,PI),IRON);
        }
        for k in [-1.,1.] {
            self.bx(a,[0.58*r*k,0.148,0.],[0.08,0.16,r*0.74],IRON);
        }
        let cover = a.on(0.,0.85,-r,0.);
        self.casting(cover,0.,0.229,0.084,IRON);
        self.casting(cover,-0.081,0.184,0.022,5);
        for j in 0..8 {
            let (u,v) = (j as f32*PI*0.25).sin_cos();
            self.bar(cover,[u*0.2,v*0.2,-0.076],[u*0.2,v*0.2,-0.105],0.015,IRON);
        }
        self.bar(a,[0.,top,0.],[0.,h,0.],0.075,5);
    }

    pub(super) fn drum(&mut self, f: Frame, r: f32) {
        let a = f.on(0.,r,0.,0.);
        let l = r*0.61;
        self.casting(a,0.,r*0.46,l,WOOD);
        let coil = self.r.range(0.49,0.86)*r;
        for k in [-1.,1.] {
            self.casting(a,k*l,r,0.035,WOOD);
            self.casting(a,k*l,r*0.21,0.055,IRON);
            self.bx(f,[k*r*0.48,0.052,0.],[0.072,0.052,l+0.061],WOOD);
        }
        for i in -6..=6 {self.casting(a,i as f32*l/7.,coil,l*0.068,8)}
    }

    pub(super) fn sink(&mut self, a: Frame, x: f32) {
        let y = self.r.range(0.78,0.89);
        // One enamel casting, hollowed to the rim.
        self.bx(a,[0.,y-0.109,0.],[x+0.02,0.13,0.33],10);
        self.out.add(Prim::cuboid(a.at(0.,y-0.064,0.),a.q,vec3(x-0.02,0.142,0.29),0.044)
            .carve().layer(9).mat(10).seed(self.key));
        self.bx(a,[0.,y+0.085,-0.338],[x,0.256,0.029],10);
        for k in [-1.,1.] {
            self.bar(a,[k*x*0.79,0.,0.21],[k*x*0.79,y-0.22,0.21],0.027,IRON);
            let px = k*x*0.58;
            // A wall union feeds the tap through the upstand.
            self.bar(a,[px,y+0.207,-0.49],[px,y+0.207,-0.354],0.028,5);
            self.bar(a,[px,y+0.207,-0.385],[px,y+0.207,-0.087],0.02,19);
            self.bar(a,[px,y+0.207,-0.087],[px,y+0.131,-0.087],0.02,19);
            self.bar(a,[px-0.066,y+0.265,-0.24],[px+0.066,y+0.265,-0.24],0.012,19);
            self.bar(a,[px,y+0.265,-0.24],[px,y+0.207,-0.24],0.014,19);
        }
        self.bar(a,[0.,0.,0.],[0.,y-0.2,0.],0.045,IRON);
    }

    pub(super) fn stove(&mut self, a: Frame, h: f32) {
        let y = self.r.range(0.64,0.81);
        self.bx(a,[0.,0.051,0.],[0.369,0.051,0.368],CONC);
        self.bx(a,[0.,y*0.5+0.048,0.],[0.309,y*0.5-0.044,0.292],STOVE);
        self.bx(a,[0.,y,0.],[0.342,0.028,0.331],8);
        for u in [0.22,y-0.18] {
            self.bx(a,[0.,u,0.309],[0.221,0.097,0.029],STOVE);
            self.bar(a,[0.147,u,0.335],[0.255,u,0.369],0.016,GRIP);
        }
        self.bar(a,[0.,y,-0.164],[0.,h,-0.164],0.094,STOVE);
        for u in [y+0.063,h-0.72] {
            self.bar(a,[0.,u,-0.164],[0.,u+0.063,-0.164],0.108,STOVE);
        }
    }
}
