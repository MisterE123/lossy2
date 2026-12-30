//! Door leaves as a joiner or a fitter put them together. This list of
//! parts is the only description of a leaf: the swinging draw and the
//! leaves that stand fixed both come from it.
//!
//! Leaf coordinates: x from the hinge stile, y from the bottom edge,
//! z through the thickness, 0 in the middle. +z is the face the leaf
//! swings toward, where the knuckles are.
use glam::{vec3, Vec3};

pub const PLANK:u8=0;
pub const PANEL:u8=1;
pub const RIVET:u8=2;
pub const FLUSH:u8=3;
pub const BLAST:u8=4;

// Materials of the parts.
pub const TIMBER:u32=0;
pub const PLATE:u32=1;
pub const IRON:u32=2;
pub const BRIGHT:u32=3;
pub const GLASS:u32=4;
pub const RUBBER:u32=5;
pub const ZINC:u32=6;

#[derive(Clone,Copy,Debug)]
pub struct Part { pub c:Vec3, pub h:Vec3, pub roll:f32, pub mat:u32 }

pub fn thickness(style:u8)->f32{
    match style {PLANK=>0.030,PANEL=>0.044,RIVET=>0.016,FLUSH=>0.044,_=>0.10}
}

/// Paint as it left the store, linear colour.
pub fn paint(i:u8)->Vec3{
    [vec3(0.105,0.150,0.112),vec3(0.105,0.155,0.172),vec3(0.135,0.062,0.040),
     vec3(0.34,0.29,0.18),vec3(0.165,0.052,0.030),vec3(0.135,0.145,0.138)][i as usize%6]
}

struct List(Vec<Part>);
impl List{
    fn bx(&mut self,c:[f32;3],h:[f32;3],mat:u32){
        self.0.push(Part{c:c.into(),h:h.into(),roll:0.,mat});
    }
    /// a flat bar from a to b in the plane of the face
    fn bar(&mut self,a:[f32;2],b:[f32;2],z:f32,half:f32,t:f32,mat:u32){
        let d=glam::vec2(b[0]-a[0],b[1]-a[1]);
        self.0.push(Part{c:vec3((a[0]+b[0])*0.5,(a[1]+b[1])*0.5,z),h:vec3(d.length()*0.5,half,t*0.5),roll:d.y.atan2(d.x),mat});
    }
}

/// Heights of the hinges above the bottom of the leaf.
pub fn hinges(style:u8,h:f32)->Vec<f32>{
    match style {
        PLANK|RIVET=>vec![0.27,h-0.27],
        BLAST=>vec![0.36,h-0.36],
        _=>vec![0.24,h-0.78,h-0.21],
    }
}

pub fn leaf(style:u8,w:f32,h:f32)->Vec<Part>{
    let mut p=List(vec![]);
    let t=thickness(style);
    let f=t*0.5;
    // Lever height above the sill.
    let y=0.99_f32;
    match style {
        PLANK=>{
            let n=(w/0.142).round().max(4.);
            let bw=w/n;
            for i in 0..n as u32 {
                // Boards shrink unevenly and leave narrow dark joints.
                let gap=[0.0026,0.0045,0.0032,0.0051][i as usize%4];
                let drop=[0.,0.006,0.002,0.009][(i as usize*3)%4];
                p.bx([(i as f32+0.5)*bw,h*0.5+drop*0.5,0.],[bw*0.5-gap*0.5,h*0.5-drop*0.5,f],TIMBER);
            }
            let ledges=[0.27,y-0.02,h-0.27];
            for yy in ledges {p.bx([w*0.5,yy,f+0.011],[w*0.5-0.022,0.072,0.011],TIMBER)}
            // Braces run up and away from the hinge side, in compression.
            for i in 0..2 {
                p.bar([0.07,ledges[i]+0.10],[w-0.09,ledges[i+1]-0.10],f+0.010,0.052,0.020,TIMBER);
            }
            for yy in [ledges[0],ledges[2]] {
                p.bx([w*0.33,yy,f+0.025],[w*0.33,0.024,0.003],IRON);
                p.bx([w*0.69,yy,f+0.025],[w*0.04,0.016,0.003],IRON);
                p.bx([0.0,yy,f+0.014],[0.012,0.040,0.012],IRON);
                for x in [0.07,0.22,0.40,0.58] {p.bx([w*x,yy,f+0.030],[0.009,0.009,0.003],IRON)}
            }
            // Clenched nails through each ledge.
            for i in 0..n as u32 {p.bx([(i as f32+0.5)*bw,y-0.02,f+0.024],[0.0055,0.0055,0.002],IRON)}
            // Thumb latch: plate and bow outside, sneck and bar inside.
            p.bx([w-0.085,y+0.03,-f-0.002],[0.022,0.135,0.002],IRON);
            for yy in [y-0.055,y+0.085] {p.bx([w-0.085,yy,-f-0.022],[0.008,0.008,0.022],IRON)}
            p.bx([w-0.085,y+0.015,-f-0.043],[0.009,0.078,0.007],BRIGHT);
            p.bx([w-0.085,y+0.135,-f-0.012],[0.017,0.006,0.012],BRIGHT);
            p.bx([w-0.095,y+0.088,f+0.031],[0.108,0.013,0.004],IRON);
            p.bx([w-0.19,y+0.088,f+0.031],[0.012,0.022,0.006],IRON);
            p.bx([w-0.038,y+0.078,f+0.027],[0.010,0.030,0.006],IRON);
        }
        PANEL=>{
            let stile=0.108;
            let rails=[(0.115,0.115),(1.0,0.092),(h-0.056,0.056)];
            for x in [stile*0.5,w-stile*0.5] {p.bx([x,h*0.5,0.],[stile*0.5,h*0.5,f],TIMBER)}
            for (yy,half) in rails {p.bx([w*0.5,yy,0.],[w*0.5-stile,half,f],TIMBER)}
            let spans=[(rails[0].0+rails[0].1,rails[1].0-rails[1].1),(rails[1].0+rails[1].1,rails[2].0-rails[2].1)];
            let pw=(w-2.*stile-0.085)*0.5;
            for (lo,hi) in spans {
                p.bx([w*0.5,(lo+hi)*0.5,0.],[0.0425,(hi-lo)*0.5,f],TIMBER);
                for side in [0.,1.] {
                    let x=stile+pw*0.5+side*(pw+0.085);
                    let ym=(lo+hi)*0.5;
                    let hh=(hi-lo)*0.5;
                    p.bx([x,ym,0.],[pw*0.5,hh,0.007],TIMBER);
                    // Raised field, and the planted mouldings round it.
                    p.bx([x,ym,0.],[pw*0.5-0.052,hh-0.052,0.014],TIMBER);
                    for k in [-1.,1.] {
                        p.bx([x+k*(pw*0.5-0.009),ym,0.],[0.009,hh,f-0.006],TIMBER);
                        p.bx([x,ym+k*(hh-0.009),0.],[pw*0.5-0.018,0.009,f-0.006],TIMBER);
                    }
                }
            }
            for z in [-1.,1.] {
                let x=w-0.062;
                p.bx([x,y-0.035,z*(f+0.002)],[0.025,0.092,0.002],BRIGHT);
                p.bx([x,y,z*(f+0.022)],[0.010,0.010,0.022],BRIGHT);
                p.bx([x,y,z*(f+0.050)],[0.026,0.026,0.014],BRIGHT);
                p.bx([x,y-0.082,z*(f+0.0045)],[0.0045,0.012,0.001],RUBBER);
            }
            // Mortice lock: the fore end and both bolts show on the edge.
            p.bx([w+0.0005,y-0.02,0.],[0.001,0.10,0.012],BRIGHT);
            p.bx([w+0.006,y,0.],[0.006,0.012,0.008],BRIGHT);
            for yy in hinges(style,h) {
                p.bx([-0.004,yy,f+0.006],[0.008,0.050,0.008],IRON);
                p.bx([0.012,yy,f+0.001],[0.014,0.048,0.001],IRON);
            }
        }
        RIVET=>{
            p.bx([w*0.5,h*0.5,0.],[w*0.5,h*0.5,f*0.55],PLATE);
            // Angle frame riveted round the plate, with two cross bars.
            let z=f+0.003;
            for x in [0.030,w-0.030] {p.bx([x,h*0.5,z],[0.030,h*0.5,0.006],PLATE)}
            let rails=[0.030,0.27,y+0.14,h-0.27,h-0.030];
            for yy in rails {p.bx([w*0.5,yy,z],[w*0.5-0.060,0.030,0.006],PLATE)}
            for x in [0.030,w-0.030] {
                let n=(h/0.125) as u32;
                for i in 0..n {p.bx([x,(i as f32+0.5)*h/n as f32,f+0.012],[0.0095,0.0095,0.004],PLATE)}
            }
            for yy in rails {
                let n=((w-0.12)/0.12).max(1.) as u32;
                for i in 0..n {p.bx([0.06+(i as f32+0.5)*(w-0.12)/n as f32,yy,f+0.012],[0.0095,0.0095,0.004],PLATE)}
            }
            // The plain face carries the same rivet heads.
            for yy in rails {
                for i in 0..4 {p.bx([0.09+(w-0.18)*i as f32/3.,yy,-f-0.002],[0.0095,0.0095,0.004],PLATE)}
            }
            for yy in hinges(style,h) {
                p.bx([w*0.21,yy,f+0.019],[w*0.21,0.027,0.008],IRON);
                p.bx([w*0.46,yy,f+0.019],[w*0.05,0.018,0.008],IRON);
                p.bx([0.0,yy,f+0.016],[0.018,0.060,0.018],IRON);
            }
            // Two wedge dogs with their bosses, and a bow handle.
            for yy in [0.54,h-0.54] {
                p.bx([w-0.095,yy,f+0.018],[0.030,0.030,0.012],IRON);
                p.bar([w-0.205,yy-0.012],[w-0.012,yy],f+0.036,0.015,0.014,IRON);
                p.bx([w-0.205,yy-0.012,f+0.060],[0.012,0.012,0.026],BRIGHT);
            }
            for z in [-1.,1.] {
                for yy in [y-0.10,y+0.08] {p.bx([w-0.11,yy,z*(f+0.030)],[0.009,0.009,0.028],IRON)}
                p.bx([w-0.11,y-0.01,z*(f+0.058)],[0.011,0.105,0.008],BRIGHT);
            }
        }
        FLUSH=>{
            // Pressed skins folded round a core; a light in the upper part.
            let (x0,x1,y0,y1)=(w*0.5-0.02,w*0.5+0.21,1.34,(h-0.22).min(1.74));
            p.bx([w*0.5,y0*0.5,0.],[w*0.5,y0*0.5,f],PLATE);
            p.bx([w*0.5,(y1+h)*0.5,0.],[w*0.5,(h-y1)*0.5,f],PLATE);
            p.bx([x0*0.5,(y0+y1)*0.5,0.],[x0*0.5,(y1-y0)*0.5,f],PLATE);
            p.bx([(x1+w)*0.5,(y0+y1)*0.5,0.],[(w-x1)*0.5,(y1-y0)*0.5,f],PLATE);
            p.bx([(x0+x1)*0.5,(y0+y1)*0.5,0.],[(x1-x0)*0.5,(y1-y0)*0.5,0.004],GLASS);
            for z in [-1.,1.] {
                for x in [x0-0.008,x1+0.008] {p.bx([x,(y0+y1)*0.5,z*(f+0.003)],[0.012,(y1-y0)*0.5+0.02,0.003],PLATE)}
                for yy in [y0-0.008,y1+0.008] {p.bx([(x0+x1)*0.5,yy,z*(f+0.003)],[(x1-x0)*0.5-0.004,0.012,0.003],PLATE)}
                // Lever on a round rose, escutcheon below.
                let x=w-0.07;
                p.bx([x,y,z*(f+0.004)],[0.027,0.027,0.004],ZINC);
                p.bx([x,y,z*(f+0.030)],[0.010,0.010,0.024],BRIGHT);
                p.bx([x-0.058,y,z*(f+0.052)],[0.068,0.0105,0.0095],BRIGHT);
                p.bx([x,y-0.10,z*(f+0.003)],[0.018,0.018,0.003],ZINC);
                p.bx([w*0.5,0.14,z*(f+0.0012)],[w*0.5-0.025,0.11,0.0012],ZINC);
            }
            for yy in hinges(style,h) {p.bx([-0.004,yy,f+0.007],[0.009,0.052,0.009],ZINC)}
            // Closer body on the leaf, its arm folded back to the head.
            p.bx([0.235,h-0.085,f+0.030],[0.135,0.033,0.030],ZINC);
            p.bx([0.17,h-0.045,f+0.066],[0.015,0.015,0.015],IRON);
            p.bar([0.17,h-0.045],[0.39,h+0.004],f+0.074,0.009,0.007,IRON);
            p.bx([w+0.0005,y-0.02,0.],[0.001,0.09,0.014],ZINC);
            p.bx([w+0.005,y,0.],[0.005,0.012,0.008],BRIGHT);
        }
        _=>{
            p.bx([w*0.5,h*0.5,0.],[w*0.5,h*0.5,f],PLATE);
            // Rubber seal on the bearing face.
            for x in [0.040,w-0.040] {p.bx([x,h*0.5,-f-0.006],[0.014,h*0.5-0.03,0.006],RUBBER)}
            for yy in [0.040,h-0.040] {p.bx([w*0.5,yy,-f-0.006],[w*0.5-0.055,0.014,0.006],RUBBER)}
            // Channel stiffeners welded on the outer face.
            for x in [0.055,w-0.055] {p.bx([x,h*0.5,f+0.016],[0.040,h*0.5-0.015,0.016],PLATE)}
            for yy in [0.055,0.66,h-0.66,h-0.055] {p.bx([w*0.5,yy,f+0.016],[w*0.5-0.095,0.040,0.016],PLATE)}
            // Heavy strap hinges, thick pins.
            for yy in hinges(style,h) {
                p.bx([w*0.17,yy,f+0.046],[w*0.19,0.050,0.014],IRON);
                p.bx([-0.008,yy,f+0.036],[0.034,0.105,0.034],IRON);
                p.bx([-0.008,yy+0.122,f+0.036],[0.015,0.017,0.015],BRIGHT);
            }
            let z=f+0.052;
            let (cx,cy)=(w*0.54,h*0.5);
            // Handwheel on its boss: octagonal rim and four spokes.
            p.bx([cx,cy,f+0.030],[0.052,0.052,0.030],IRON);
            p.bx([cx,cy,z+0.040],[0.016,0.016,0.038],BRIGHT);
            let r=0.165;
            for i in 0..8 {
                let a=i as f32*std::f32::consts::FRAC_PI_4;
                let b=a+std::f32::consts::FRAC_PI_4;
                p.bar([cx+r*a.cos(),cy+r*a.sin()],[cx+r*b.cos(),cy+r*b.sin()],z+0.074,0.013,0.022,IRON);
                if i%2==0 {p.bar([cx,cy],[cx+r*a.cos(),cy+r*a.sin()],z+0.070,0.009,0.012,IRON)}
            }
            // Rods from the wheel's pinion to a dog at each latch point.
            for yy in [0.34,h*0.5,h-0.34] {
                p.bx([w-0.10,yy,f+0.050],[0.038,0.038,0.022],IRON);
                p.bar([w-0.17,yy-0.02],[w+0.022,yy+0.004],f+0.080,0.022,0.020,IRON);
                if (yy-cy).abs()>0.1 {p.bar([cx,cy],[w-0.165,yy-0.02],f+0.040,0.008,0.010,ZINC)}
                else {p.bar([cx+0.05,cy],[w-0.14,cy],f+0.040,0.008,0.010,ZINC)}
                // The inside lever turns the same spindle.
                p.bx([w-0.10,yy,-f-0.030],[0.014,0.014,0.030],IRON);
                p.bar([w-0.10,yy],[w-0.27,yy-0.03],-f-0.058,0.014,0.014,BRIGHT);
            }
        }
    }
    p.0
}
