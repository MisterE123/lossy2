// Material IDs shared with threshold::Work.
fn scene_macro(p:vec3f,h:Hit)->f32 {return 0.;}
fn scene_micro(p:vec3f,n:vec3f,h:Hit)->f32 {return 0.002*gn(p*42.);}
fn scene_material(p:vec3f,n:vec3f,ng:vec3f,h:Hit,c:Ctx)->Mat {
    return mat0(select(vec3f(0.29,0.25,0.22),vec3f(0.17,0.06,0.02),h.mat==3u),0.78);
}
