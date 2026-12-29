use super::*;

impl Build<'_> {
    pub(super) fn source(&mut self, pos: Vec3, kind: &'static str, gain: f32, circuit: u32) {
        self.out.sounds.push(crate::plan::Sound {
            pos, kind, gain, seed: hash(&[self.key, circuit]),
        });
    }

    // The plant can have mains even when a particular machine is stripped.
    // Listen at its casing, outside the iron, so the source can get out.
    pub(super) fn machinery(&mut self, p: &Parcel, s: &Space, f: Frame, start: usize) {
        let Some(work) = p.work else {return};
        let state = work.state;
        let mut duty = Rng::new(&[self.key, 804]);
        if state.power {
            let parts = &self.out.prims[start..];
            let set = parts.iter().find(|q|q.mat==BARREL)
                .map(|q|q.pos+Vec3::Y*(q.size.x+0.095));
            let panel = parts.iter().find(|q|q.mat==SHEET && q.size.y>0.75)
                .map(|q|q.pos+Quat::from_array(q.rot.to_array())*Vec3::Z*(q.size.z+0.12));
            if let Some(pos) = set.filter(|_|duty.chance(state.upkeep*0.77)) {
                self.source(pos,"motor",0.49,32);
            } else if let Some(pos) = panel.filter(|_|!matches!(s.shape,Shape::Stair{..})) {
                self.source(pos,"winding",0.72,33);
            }
        }
        if matches!(s.shape, Shape::Stair{..}) && duty.chance(0.33+0.54*(1.-state.upkeep)) {
            if let Some(post) = self.out.prims[start..].iter().find(|q|q.mat==IRON && q.size.y>2.) {
                let foot = vec3(post.pos.x,f.p.y+1.32,post.pos.z);
                self.source(foot+(f.p-foot).normalize()*0.23,"iron_tick",0.44,34);
            }
        }
    }

    pub(super) fn air(&mut self, p: &Parcel, pos: Vec3) {
        let Some(work) = p.work else {return};
        let mut r = Rng::new(&[self.key, 805]);
        if work.state.power && r.chance(work.state.upkeep*0.71) {
            self.source(pos,"duct",0.38,41);
            if r.chance((1.-work.state.upkeep)*0.62) {
                self.source(pos,"iron_tick",0.21,42);
            }
        }
    }
}
