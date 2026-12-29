use super::*;

impl Build<'_>{
    pub(super) fn buffer(&mut self,f:Frame,g:f32){
        // A bolted stop, braced into the rail behind the beam.
        for k in [-1.,1.]{
            let x=k*(0.5*g+0.024);
            self.bar(f,[x,0.104,0.58],[x,0.49,0.],0.052,5);
            self.bar(f,[x,0.088,0.],[x,0.51,0.],0.047,5);
            self.bx(f,[x,0.104,0.24],[0.076,0.033,0.36],IRON);
            self.bar(f,[x,0.49,-0.12],[x,0.49,0.11],0.024,IRON);
        }
        self.bx(f,[0.,0.49,0.],[g*0.5+0.19,0.106,0.096],WOOD);
    }

    pub(super) fn turnout(&mut self,f:Frame,l:f32){
        // Tangent at both toes. The outer running rail stays straight,
        // the inner blade tapers from its stock rail to the frog.
        let begin=0.62-l;
        let run=11.8;
        let gauge=0.648;
        let path=|t:f32|2.42*t*t*(3.-2.*t);
        let mut frog=0.;
        for i in 0..36{
            let a=i as f32/36.;
            let b=(i+1) as f32/36.;
            let x=path(a);
            let z=begin+a*run;
            if x<gauge && path(b)>=gauge {frog=z+run/72.}
            if i%2==0 && x>0.2 {
                self.bx(f,[x*0.5+0.22,-0.012,z],[x*0.5+0.43,0.037,0.082],WOOD);
            }
            for k in [-1.,1.]{
                let x0=x+k*gauge*0.5;
                let x1=path(b)+k*gauge*0.5;
                let toe=(a*6.).clamp(0.08,1.);
                let heel=(b*6.).clamp(0.08,1.);
                for (y,r) in [(0.104,0.024),(0.061,0.015),(0.036,0.038)]{
                    self.add(Prim::rod(f.at(x0,y,z),f.at(x1,y,z+run/36.),r*toe,r*heel),IRON);
                }
            }
        }
        for k in [-1.,1.]{
            self.bx(f,[k*0.24,0.079,frog],[0.016,0.034,0.77],5);
            self.bx(f,[k*0.26,0.07,begin+1.],[0.017,0.025,0.83],GRIP);
        }
        self.bx(f,[0.32,0.036,frog],[0.26,0.024,0.53],5);
        let q=f.on(0.,0.,begin+1.25,0.);
        self.bar(q,[-1.5,0.046,0.],[0.37,0.046,0.],0.018,5);
        self.bx(q,[-1.46,0.12,0.],[0.13,0.12,0.19],CAST);
        self.bar(q,[-1.46,0.17,0.],[-1.46,0.89,0.29],0.024,5);
        self.bar(q,[-1.46,0.8,0.25],[-1.46,0.96,0.32],0.036,GRIP);
        let start=begin+run;
        let length=l-start-0.58;
        self.track(f.on(2.42,0.,start+length*0.5,0.),0.6,length*0.5);
        self.buffer(f.on(2.42,0.,l-1.34,0.),0.6);
        self.wagon(f.on(2.42,0.,start+2.17,0.),0.6);
    }

    pub(super) fn wagon(&mut self,q:Frame,g:f32){
        let half=g*0.5+0.024;
        for z in [-0.74,0.74]{
            self.bar(q,[-half,0.317,z],[half,0.317,z],0.052,5);
            for k in [-1.,1.]{
                let x=k*half;
                self.bar(q,[x-0.047,0.317,z],[x+0.047,0.317,z],0.198,CAST);
                self.bar(q,[x-k*0.047,0.317,z],[x-k*0.064,0.317,z],0.222,IRON);
                self.bx(q,[x+k*0.08,0.413,z],[0.054,0.138,0.097],5);
                self.bar(q,[x,0.317,z],[x+k*0.156,0.317,z],0.061,IRON);
            }
        }
        for k in [-1.,1.]{
            self.bx(q,[k*(half+0.081),0.554,0.],[0.058,0.071,1.36],5);
            self.bx(q,[0.,0.568,k*1.32],[half+0.17,0.073,0.054],5);
            self.bar(q,[0.,0.56,k*1.32],[0.,0.56,k*1.58],0.064,IRON);
        }
        for i in -6..=6 {self.bx(q,[0.,0.659,i as f32*0.2],[half+0.224,0.034,0.097],WOOD)}
        self.case(q.on(0.,0.69,0.2,0.04),0.39,0.63,0.87);
    }

    pub(super) fn case(&mut self,f:Frame,x:f32,z:f32,h:f32){
        self.bx(f,[0.,0.5*h,0.],[x,h*0.5,z],WOOD);
        for k in [-1.,1.]{
            for t in [-1.,1.]{
                self.bx(f,[t*(x-0.047),h*0.5,k*z],[0.034,h*0.5,0.026],5);
                self.bx(f,[t*x,h*0.5,k*(z-0.07)],[0.025,h*0.51,0.047],WOOD);
            }
            self.bx(f,[k*(x-0.047),h,0.],[0.034,0.016,z],5);
            self.bx(f,[0.,0.64*h,k*(z+0.021)],[x*0.36,0.035,0.022],GRIP);
        }
    }

    pub(super) fn loading(&mut self,f:Frame,w:f32,l:f32,h:f32){
        let z= -l*0.32;
        for k in [-1.,1.]{
            let x=k*(w-0.82);
            self.bx(f,[x,h*0.54,0.],[0.096,0.151,l],5);
            for j in -2..=2 {
                let z=l*j as f32*0.42;
                if (z-0.32*l).abs()<1.56 {continue}
                self.bx(f,[x,h*0.27,z],[0.093,h*0.27,0.087],5);
                self.bx(f,[x,0.073,z],[0.18,0.073,0.18],IRON);
            }
            self.bx(f,[0.,h*0.54+0.19,z+k*0.34],[w-0.46,0.16,0.065],5);
        }
        self.bx(f,[0.,h*0.54+0.14,z],[0.52,0.24,0.55],CAST);
        for x in [-0.12,0.12] {
            self.bar(f,[x,h*0.54,z],[x,2.35,z],0.011,8);
            self.bar(f,[x,2.35,z],[x.signum()*0.36,1.55,z],0.014,5);
        }
        self.add(Prim::torus(f.at(0.,2.3,z),f.q*Quat::from_rotation_x(FRAC_PI_2),0.12,0.032,PI),GRIP);
        self.wagon(f.on(0.,0.,z-0.2,0.),0.6);
        for k in [-1.,1.]{
            let q=f.on(k*2.42,0.,z,0.);
            self.bx(q,[0.,0.082,0.],[1.38,0.091,2.44],CONC);
            for i in 0..2 {
                self.case(q.on(0.26,0.173,-1.16+1.53*i as f32,0.),0.58,0.57,0.78);
            }
        }
    }
}
