// ---- a finer block of the field close about the walker's body (near.rs says the same side): only with BODY=1
const NSIDE = 48u;
@compute @workgroup_size(4, 4, 4) fn near(@builtin(global_invocation_id) g: vec3u) { probe[g.x + NSIDE * (g.y + NSIDE * g.z)] = bitcast<u32>(dist(ch.lo + vec3f(g) * ch.delta)); }
