//! Ranks of up to three, with an aisle behind the plinths as well as in front.
use super::*;
use crate::lvt::{ Instance, Spec };
use std::sync::Arc;
pub(super) const X: f32 = Room::Trials as usize as f32 * WING;
struct Case { at: Vec3, spec: Option<Arc<Spec>> }
impl Case {
    fn view(&self) -> (String, Vec3, f32, f32) {
        let Some(s) = &self.spec else { return ("Trials".into(), self.at + vec3(0., 1.5, 2.3), 0., -0.51) };
        let h = s.size().y * s.scale();
        let d = (s.size().max_element() * s.scale() * 1.24).max(0.72);
        (s.name.clone(), self.at + vec3(0., TOP + 0.16 + h * 0.5 + d * 0.59, d), 0., -0.53)
    }
    fn page(&self) -> Vec<u32> {
        let Some(s) = &self.spec else { return crate::menu::plate(&["Trials", "No trials found.", "Place list.json and the LVT trees in trials/.", "", ""]) };
        let d = s.size() * 1000.;
        let size = format!("{:.1} x {:.1} x {:.1} mm   /   {} splats", d.x, d.y, d.z, s.count());
        let mut title = s.name.clone();
        if s.scale() != 1. { title+=&format!("     x {:.2}", s.scale()); }
        let mut sentence = String::new();
        let mut split = 0;
        for word in s.description.split_whitespace() {
            if split == 0 && sentence.len() + word.len()>45 { split = sentence.len(); }
            if !sentence.is_empty() { sentence.push(' ') }
            sentence.push_str(word);
        }
        if split == 0 { split = sentence.len(); }
        crate::menu::plate(&[&title, &sentence[..split], sentence[split..].trim(), &size, "Trials"])
    }
}
fn layout(entries: &[Arc<Spec>]) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut z = 0.;
    for family in entries.chunk_by(|a, b|a.family == b.family) {
        for rank in family.chunks(3) {
            for (i, s) in rank.iter().enumerate() {
                let dx = (i as f32 - (rank.len() - 1) as f32 * 0.5) * PITCH;
                cases.push(Case { at: vec3(X + dx, 0., z), spec: Some(s.clone()) });
            }
            z-=STEP;
        }
    }
    if cases.is_empty() { cases.push(Case { at: vec3(X, 0., 0.), spec: None }); }
    cases
}
impl Museum {
    fn cases(&self) -> Vec<Case> {
        let mut d = self.directory.lock().unwrap();
        d.refresh();
        layout(&d.entries)
    }
    pub(super) fn trial_views(&self) -> Vec<(String, Vec3, f32, f32)> {
        self.cases().iter().map(Case::view).collect()
    }
    pub(super) fn gallery(&self, a: &Aabb, o: &mut Plan) {
        if a.hi.x<X - 7. || a.lo.x>X + 7. || a.lo.z>10. { return }
        let cases = self.cases();
        let last = cases.last().unwrap().at.z;
        if a.hi.z<last - 3.5 { return }
        let mid = vec3(X, 0., 0.);
        cut(o, mid + vec3(0., H * 0.5, 2. + last * 0.5), vec3(7., H * 0.5, 5.4 - last * 0.5));
        cut(o, mid + vec3(0., 1.6, 8.), vec3(1.9, 1.6, 1.2));
        for x in [-1.91, 1.91] { block(o, mid + vec3(x, 1.65, 8.), vec3(0.086, 1.65, 0.71), OAK) }
        block(o, mid + vec3(0., 3.18, 8.), vec3(1.96, 0.095, 0.72), OAK);
        let base = 5 + 2 * COLS + LIST.len();
        o.geology.resize(base + cases.len(), 0);
        let mut previous = None;
        for (i, case) in cases.iter().enumerate() {
            let p = case.at;
            let c = vec3(X, 0., p.z);
            if !a.hits(c - vec3(7., 0., 3.4), c + vec3(7., 5.2, 5.5)) { continue }
            if previous != Some(p.z) {
                previous = Some(p.z);
                if p.z != last {
                    block(o, c + vec3(0., 2.30, -3.1), vec3(5.1, 2.30, 0.113), SHELL);
                    for x in [-5.1, 5.1] { block(o, c + vec3(x, 2.3, -3.1), vec3(0.095, 2.3, 0.16), OAK) }
                }
                for x in [-6.91, 6.91] { block(o, c + vec3(x, 0.12, 1.), vec3(0.09, 0.12, 4.25), OAK); }
                block(o, c + vec3(0., 4.44, 3.5), vec3(7., 0.16, 0.115), OAK);
                for x in [-4., 4.] {
                    let b = c + vec3(x, 4.2, 3.5);
                    block(o, b, vec3(0.76, 0.077, 0.09), ON);
                    light(o, b - Vec3::Y * 0.2, 8.);
                }
            }
            if !a.hits(p - vec3(1., 0., 1.), p + vec3(1., 5.2, 1.5)) { continue }
            o.geology[base + i] = o.geology.len() as u32;
            o.geology.extend(case.page());
            let w = case.spec.as_ref().map_or(0.6, |s|(s.scale() * s.size().x * 0.74).clamp(0.55, 0.9));
            plinth(o, p, w, LIST.len() + i, None);
            if let Some(s) = &case.spec {
                skylight(o, p);
                // A broad sample needs a shallow recess. Otherwise the
                // bottom of the pebble bed hangs above its shadow.
                let sink = if matches!(s.family.as_str(), "earth"|"moss") { 0.022 } else { 0. };
                let size = s.size() * s.scale();
                let r = vec3((size.x * 0.74).clamp(0.19, w), 0.08, (size.z * 0.74).clamp(0.19, 0.9));
                block(o, p + Vec3::Y * (TOP + r.y), r, BASE);
                o.trials.push(Instance { spec: s.clone(), aisle: X, sink, foot: p + Vec3::Y * (TOP + 2. * r.y - sink) });
            }
        }
    }
}
