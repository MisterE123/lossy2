//! The sea among the caves, as it is heard: a coast all round one, under cliffs. It slaps into the notch at their foot where the swell stands high, runs up and down on the few beaches, and laps at the walls inside its caves. Far in one hears it round the corners, as everything else there.
use super::*;
/// one stretch of that coast, or what the whole sea sounds like (n < 0)
pub(super) struct Bay { n: i32, at: Vec3, sand: bool, slot: Option<u8>, via: Option<u32>, way: Way, loud: f32 }
/// so long is a stretch, so far off it is still listened to, so far inland the sea is heard at all (m)
const LONG: f32 = 13.0; const NEAR: f32 = 42.0; const INLAND: f32 = 75.0;
impl Hearing {
    pub(super) fn round_shore(&mut self, w: &World, me: &Me, time: f32, dt: f32) {
        let eye = me.eye; let marks = &w.plan.marks; let sea = w.plan.open_sea().filter(|q| q.off(marks, eye.x, eye.z) < INLAND && (eye.y - q.level).abs() < 45.0); let Some(q) = sea else { for b in std::mem::take(&mut self.bays) { if let Some(s) = b.slot { self.end(s, 1.5); } } return };
        let c = q.middle(marks); let off = q.off(marks, eye.x, eye.z); let edge = |a: f32| { let d = vec3(a.cos(), 0.0, a.sin()); let f = c + d * 900.0; (vec3(c.x, q.level, c.z) + d * (900.0 - q.off(marks, f.x, f.z)), d) }; let a0 = (eye.z - c.z).atan2(eye.x - c.x); /* the stretches belong to the sea, not to where one stands: each keeps its number while one walks */ let many = (q.coast(marks) / LONG).round().max(12.0); let at = |n: i32| { let mut r = Rng::new(&[n as u32, 71]); let u = r.f(); (edge((n as f32 + 0.3 * (u - 0.5)) / many * TAU), r) };
        if self.turn % 9 == 0 { /* one that is not there yet, a picture */ let i0 = (a0 / TAU * many).round() as i32; /* only what can be heard from here may stand first in the row: else one that is too far off keeps all others waiting */ let want = (-3..=3).map(|k| (i0 + k).rem_euclid(many as i32)).filter(|n| at(*n).0.0.distance(eye) < NEAR).chain([-1, -2, -3]).find(|n| !self.bays.iter().any(|b| b.n == *n)); if let Some(n) = want {
            let ((at, d), mut r) = if n < 0 { ((Vec3::ZERO, Vec3::X), Rng::new(&[n as u32, 71])) } else { at(n) }; { let sand = n >= 0 && w.floor(at - d * 1.5 + Vec3::Y * 2.2, 6.0).is_some_and(|y| y > q.level - 0.9); let kind = match n { -1 | -2 => Live::Sea, -3 => Live::Lap, _ if sand => Live::Wash, _ => Live::Legs }; let way = Way { pos: eye - Vec3::Y * 3.0, gain: 0.0, cut: 900.0, size: width(kind) }; let slot = self.going(live(kind, &mut r), &way, 0.0, eye); if slot.is_some() { self.bays.push(Bay { n, at: at - d * 0.6 + Vec3::Y * 0.3, sand, slot, via: None, way, loud: 0.0 }); } } } }
        let mut all = std::mem::take(&mut self.bays); for (k, b) in all.iter_mut().enumerate() { let Some(s) = b.slot else { continue }; if b.n >= 0 && b.at.distance(eye) > NEAR + 8.0 { self.end(s, 1.0); b.slot = None; continue; }
            if b.n >= 0 { /* the waves are heard where they are seen (plan.rs, swell) */ // The centre of a raised beach can be dry. Listen where the
                // incoming set reaches the bank, on its wet side.
                let mut p = b.at;
                if b.sand {
                    let out = vec3(p.x-c.x,0.,p.z-c.z).normalize_or_zero();
                    if let Some(chart)=&w.plan.waves {
                        for _ in 0..8 {
                            if chart.crest(vec2(p.x,p.z))>0.45 { break; }
                            p -= out*1.5;
                        }
                    }
                }
                let h = w.plan.swell(p, time).unwrap_or(0.0) / q.amp().max(0.05);
                let hit = smooth(0.04, if b.sand { 0.52 } else { 0.9 }, h);
                b.loud += (hit - b.loud) * (1.0 - (-dt / if hit > b.loud { 0.12 } else { 0.55 }).exp()); let l = b.loud; self.ring.put(Msg::Hands(s, if b.sand { [0.10 + 1.0 * l, 0.75 + 0.35 * l, 0.6 + 0.6 * l, 0.25 + l] } else { [0.16 + 0.75 * l, 0.6 + 0.5 * l, 0.35 + 0.8 * l, 0.25 + 0.9 * l] })); }
            if (self.turn + k * 5) % 20 == 0 { let (pos, gain, cut) = match b.n { -1 | -2 => { /* the whole of it: out on the water it is on every side, inland it comes in by the mouths of the caves */ let a = a0 + if b.n == -1 { 0.7 } else { -0.7 }; let (p, d) = edge(a); (p - d * 14.0 + Vec3::Y * 2.0, 0.55, 1500.0) } -3 => { /* at the walls close by, in the caves */ let wet = w.plan.wet_at(vec3(eye.x, q.level - 0.1, eye.z), 0.6).is_some_and(|v| v.0.flow > 1.0); (vec3(eye.x + 2.5 * (self.now * 0.05).sin(), q.level, eye.z + 2.5 * (self.now * 0.05).cos()), if wet { smooth(-3.0, 4.0, off) * (0.35 + 1.1 * crate::plan::Water::calmed(off)) } else { 0.0 }, 5000.0) } _ => (b.at, 0.55, 14000.0) };
                let size = b.way.size; b.way = if b.n == -3 { Way { pos, gain, cut, size } } else { let v = self.way(w, eye, pos, &mut b.via); Way { gain: v.gain * gain, cut: v.cut.min(cut), size, ..v } }; let at = self.place(&b.way, eye, 1.0); self.ring.put(Msg::Move(s, at)); } }
        all.retain(|b| b.slot.is_some()); all.append(&mut self.bays); self.bays = all;
    }
}
