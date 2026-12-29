//! A rectangular, closed tank for the picture queue. Seed in litres/s.
use super::*;

pub struct Basin;
impl Scene for Basin {
    fn pump_gauges(&self) -> bool { true }
    fn id(&self) -> &'static str { "pumpbench" }
    fn title(&self) -> &'static str { "Circulation test" }
    fn shader(&self) -> &'static str { "proof.wgsl" }
    fn spawn(&self, _:u32) -> (Vec3,f32) { (vec3(0.,2.5,5.6),0.) }
    fn plan(&self,seed:u32,_:&Aabb,o:&mut Plan) {
        let q=Quat::IDENTITY;
        o.add(Prim::cuboid(vec3(0.,2.6,0.),q,vec3(4.4,2.6,7.6),0.).mat(1).carve());
        o.add(Prim::cuboid(vec3(0.,-1.4,0.),q,vec3(2.5,1.6,6.),0.).mat(3).carve());
        o.waters.push(Water{lo:vec3(-2.5,-3.,-6.),hi:vec3(2.5,0.02,6.),level:0.,
            flow:0.,tint:vec3(0.1,0.48,0.54),murk:0.055,mask:[0;4]});
        let mouth=vec3(-0.76,0.46,-5.18);
        o.add(Prim::cuboid(mouth+vec3(0.,-0.045,-0.41),q,vec3(0.21,0.035,0.41),0.01).mat(3));
        for x in [-0.215,0.215] {
            o.add(Prim::cuboid(mouth+vec3(x,0.052,-0.41),q,vec3(0.015,0.115,0.41),0.005).mat(3));
        }
        o.add(Prim::cuboid(vec3(0.76,-1.25,5.89),q,vec3(0.25,0.25,0.11),0.02).mat(3));
        if seed>0 {
            o.pumps.push(Pump{intake:vec3(0.76,-1.25,5.54),reach:0.30,mouth,
                dir:Vec3::Z,width:0.40,flow:0.001*seed.min(100) as f32});
        }
        for z in [-4.,0.,4.] {
            let mut lamp=Light::spot(vec3(0.,4.,z),Vec3::NEG_Y,64.,0.4,vec3(53.,62.,68.));
            lamp.seed=Light::CANOPY;
            lamp.reach=11.;
            o.lights.push(lamp);
        }
    }
}
