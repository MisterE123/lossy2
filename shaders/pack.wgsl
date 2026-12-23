struct Splat { p: vec3f, n: u32, alb: u32, irr: u32, mr: u32, glow: u32 }
fn octE(n: vec3f) -> u32 { let a = n.xy / (abs(n.x) + abs(n.y) + abs(n.z)); var o = a; if (n.z < 0.0) { o = (1.0 - abs(a.yx)) * select(vec2f(-1.0), vec2f(1.0), a >= vec2f(0.0)); } return pack2x16snorm(o); }
fn octD(u: u32) -> vec3f { let e = unpack2x16snorm(u); var n = vec3f(e, 1.0 - abs(e.x) - abs(e.y)); if (n.z < 0.0) { let q = (1.0 - abs(n.yx)) * select(vec2f(-1.0), vec2f(1.0), n.xy >= vec2f(0.0)); n = vec3f(q, n.z); } return normalize(n); }
fn hdrE(c0: vec3f) -> u32 { let c = clamp(c0, vec3f(0.0), vec3f(65000.0)); let m = max(c.x, max(c.y, c.z)); if (m < 1e-6) { return 0u; } let e = clamp(i32(ceil(log2(m))) + 15, 0, 31); let s = exp2(f32(9 - (e - 15))); let q = vec3u(min(c * s + 0.5, vec3f(511.0))); return q.x | (q.y << 9u) | (q.z << 18u) | (u32(e) << 27u); }
fn hdrD(u: u32) -> vec3f { return vec3f(f32(u & 511u), f32((u >> 9u) & 511u), f32((u >> 18u) & 511u)) * exp2(f32(i32(u >> 27u) - 15 - 9)); }
