//! The moving part of a round sea. A metre lattice belongs to the place,
//! not the view. Evaluate the same four nodes for a foot, a keel or an ear
//! as for a ray. Send just the visible square in the tail of the light net.
use glam::*;

pub const NORMAL: f32 = 0.64;
pub const STORM: f32 = 1.72;
pub const LIMIT: f32 = 2.04;
// Reserve the upper half of the planned 30 cm tidal range for safety.
// The drainage still prescribes a constant mean head.
pub const HIGH: f32 = LIMIT + 0.15;
pub const SIDE: usize = 192;
pub const WORDS: usize = 2 * SIDE * SIDE + 4;
const WIND: Vec2 = vec2(0.933, 0.36);

#[derive(Clone, Copy, Default)]
struct Strip {
    // Four adjacent metres. Store each band across the four points,
    // so the time update needs no horizontal reductions.
    sin: [Vec4;4],
    cos: [Vec4;4],
    gain: Vec4,
    sharp: Vec4,
    cap: Vec4,
    wind: Vec4,
}

pub struct Chart {
    origin: IVec2,
    side: usize,
    strips: Vec<Strip>,
    seed: u32,
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x*x*(3.-2.*x)
}

#[derive(Clone, Copy)]
struct State {
    sin: Vec4,
    cos: Vec4,
    amplitude: f32,
}

impl State {
    fn at(seed: u32, t: f32) -> Self {
        // Integral cycles in the engine's 65536 s fold. A slow front
        // takes minutes to pass. The place determines when it arrives.
        let turn = t.rem_euclid(65536.) / 65536.;
        let front = (turn * 16. + (seed % 293) as f32 / 2048.).fract();
        let storm = ease((front-0.29)/0.11) * ease((0.55-front)/0.10);
        let calm = ease((front-0.63)/0.10) * ease((0.98-front)/0.12);
        let amplitude = NORMAL + storm*(STORM-NORMAL) - calm*(NORMAL-0.035);
        // 8.36, 9.48 and 7.31 seconds beat against one another. The
        // fourth band fills the gap down to the optically short waves.
        let phase = (vec4(7840.,6913.,8965.,21811.)*turn).fract()*std::f32::consts::TAU;
        let a = vec4(1.,0.205,0.132,0.071);
        Self {sin:phase.map(f32::sin)*a, cos:phase.map(f32::cos)*a, amplitude}
    }
    fn height(self, n: &Strip) -> Vec4 {
        let mut s = Vec4::ZERO;
        for i in 0..4 {
            s += n.sin[i]*self.cos[i] - n.cos[i]*self.sin[i];
        }
        // The bound harmonic is part of the same breaking limit.
        let wave = s + n.sharp*(2.*s*s-Vec4::splat(1.065));
        (self.amplitude*n.gain*wave).clamp(-n.cap,n.cap)
    }
}

impl Chart {
    pub fn new(c: Vec2, radius: f32, seed: u32, bed: impl Fn(Vec2)->(f32,f32)) -> Self {
        let half = radius.ceil() as i32 + 2;
        let origin = c.floor().as_ivec2() - half;
        let side = (half*2+1) as usize;
        let mut strips = vec![Strip::default();side.div_ceil(4)*side];
        // k at seven metres from the finite depth dispersion relation.
        // Integrate excess travel time towards each bank, away from the
        // centre. Interpolate the upwind row along the incident heading.
        let mut delay = vec![0.;side*side];
        for dir in [-1,1] {
            for i in 0..=half {
                let x = half + dir*i;
                for z in 1..side-1 {
                    let j = z*side+x as usize;
                    let p = (origin + ivec2(x,z as i32)).as_vec2();
                    let (depth,exposure) = bed(p);
                    let extra = ((7./depth.max(1.5)).sqrt()-1.).max(0.) / (7.73*WIND.x);
                    if i>0 {
                        let k = (j as i32-dir) as usize;
                        let prev = delay[k] + (delay[(k as i32-dir*side as i32) as usize]-delay[k])*(WIND.y/WIND.x);
                        delay[j] = prev + dir as f32 * extra;
                    }
                    if exposure<=0. || depth<=0. {continue;}
                    let q = p-c;
                    let phase = vec4(q.dot(WIND)*0.0973, q.dot(vec2(0.994,0.11))*0.0844,
                        q.dot(vec2(0.80,0.60))*0.1135, q.dot(vec2(0.98,-0.199))*0.448)
                        + vec4(0.752,0.663,0.86,0.0)*delay[j]
                        + vec4(0.,1.7,3.4,5.1) + Vec4::splat((seed%991) as f32*0.031);
                    let strip = &mut strips[z*side.div_ceil(4)+x as usize/4];
                    let k = x as usize%4;
                    for i in 0..4 {
                        (strip.sin[i][k],strip.cos[i][k])=phase[i].sin_cos();
                    }
                    let shoal = ease((7.-depth)/5.);
                    strip.gain[k] = exposure*(1.+0.09*shoal);
                    strip.sharp[k] = 0.052+0.083*shoal;
                    strip.cap[k] = (0.38*depth).min(LIMIT).min(STORM*1.99*exposure);
                    strip.wind[k] = exposure*ease(depth/1.25);
                }
            }
        }
        Self {origin,side,strips,seed}
    }
    fn sample(&self, p: Vec2, value: impl Fn(&Strip)->Vec4) -> f32 {
        let a = p.floor().as_ivec2()-self.origin;
        let f = p-p.floor();
        let h = |p: IVec2| {
            let q = p.as_uvec2();
            if q.max_element()>=self.side as u32 {return 0.;}
            let n = &self.strips[q.y as usize*self.side.div_ceil(4)+q.x as usize/4];
            value(n)[q.x as usize%4]
        };
        let row = |q| h(q)*(1.-f.x)+h(q+IVec2::X)*f.x;
        row(a)*(1.-f.y)+row(a+IVec2::Y)*f.y
    }
    pub fn height(&self, p: Vec2, t: f32) -> f32 {
        let state = State::at(self.seed,t);
        self.sample(p, |n| state.height(n))
    }
    pub fn crest(&self, p: Vec2) -> f32 {
        // The four interpolants are nonnegative. Bound each sample before
        // interpolating, just as for the actual wave, even across a shoal.
        self.sample(p, |n| n.cap)
    }
    pub fn patch(&self, eye: Vec2, time: f32) -> Vec<f32> {
        let state = State::at(self.seed,time);
        let mut start = eye.floor().as_ivec2() - self.origin - SIDE as i32/2;
        start.x &= !3;
        let origin = self.origin+start;
        let mut v = vec![0.;WORDS];
        v[..4].copy_from_slice(&[origin.x as f32,origin.y as f32,state.amplitude,(state.amplitude*1.99).min(LIMIT)]);
        let stride = self.side.div_ceil(4);
        let x = (start.x/4).max(0) as usize;
        let left = (-start.x/4).max(0) as usize;
        let count = stride.saturating_sub(x).min((SIDE/4).saturating_sub(left));
        if count==0 {return v;}
        for (z,row) in v[4..].chunks_exact_mut(2*SIDE).enumerate() {
            let j = (start.y+z as i32) as usize;
            if j>=self.side {continue;}
            let i = j*stride+x;
            for (n,out) in self.strips[i..i+count].iter().zip(row[8*left..].chunks_exact_mut(8)) {
                let h = state.height(n);
                let w = n.wind;
                out.copy_from_slice(&[h.x,w.x,h.y,w.y,h.z,w.z,h.w,w.w]);
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wave_patch_follows_the_place() {
        let c=Chart::new(vec2(-17.,14.),48.,19,|p| (7.,ease((p.x+43.)/14.)));
        let p=vec2(-27.4,8.8);
        for t in [0., 32., 1552., 65535.99] {
            for eye in [p,p+vec2(25.,-41.)] {
                let v=c.patch(eye,t);
                assert_eq!(v.len(),WORDS);
                let x=p-vec2(v[0],v[1]);
                let ix=4+2*(x.x as usize+SIDE*x.y as usize);
                let dx=p.x-p.x.floor();
                let dz=p.y-p.y.floor();
                let row=|j:usize| v[j]*(1.-dx)+v[j+2]*dx;
                let y=row(ix)*(1.-dz)+row(ix+2*SIDE)*dz;
                assert!((y-c.height(p,t)).abs()<0.0001 && y.abs()<=v[3]);
                assert!(y.abs()<=c.crest(p));
            }
        }
        assert!((c.height(p,65535.99)-c.height(p,0.)).abs()<0.03);
        assert_eq!(c.crest(vec2(-45.,14.)),0.);
    }
}
