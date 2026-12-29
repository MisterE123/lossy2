// The roof comes down before the dripstone grows. Work in metres relative
// to the strike, so that a millimetre gap means the same in every region.
#[derive(Clone, Copy)]
struct Rockfall {
    base: Vec3,
    turn: Quat,
    radii: Vec3,
    law: Fracture,
}

// Uniform density within a bed. Add the first moments of tetrahedra
// from an interior point, so fractured corners carry no load.
fn falling_shape(p: &Prim) -> (Shape,f32) {
    let mut sh = shape(p);
    let mut moment = Vec3::ZERO;
    let mut volume = 0.0;
    for (_,polygon,_) in &sh.faces {
        let a = polygon[0]-sh.mid;
        for edge in polygon[1..].windows(2) {
            let b = edge[0]-sh.mid;
            let c = edge[1]-sh.mid;
            let v = a.dot(b.cross(c)).abs();
            moment += (a+b+c)*v;
            volume += v;
        }
    }
    if volume>0.0 { sh.mid += moment/(4.0*volume); }
    (sh,volume/6.0)
}

struct Hull {
    points: Vec<Vec3>,
    edges: Vec<(Vec3, Vec3)>,
    planes: Vec<(Vec3, f32)>,
    lo: Vec3,
    hi: Vec3,
}

impl Hull {
    fn at(sh: &Shape, q: Quat, c: Vec3) -> Self {
        let world = |v: Vec3| c + q * (v - sh.mid);
        let points: Vec<_> = sh.corners.iter().copied().map(world).collect();
        let lo = points.iter().copied().fold(Vec3::splat(f32::INFINITY), Vec3::min);
        let hi = points.iter().copied().fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
        let mut edges = Vec::with_capacity(points.len()*2);
        let mut planes = Vec::with_capacity(sh.faces.len());
        for (n, vs, _) in &sh.faces {
            let n = q * *n;
            planes.push((n, n.dot(world(vs[0]))));
            let mut a = vs[vs.len()-1];
            for &b in vs {
                if a.to_array() < b.to_array() { edges.push((world(a), q * (b-a))); }
                a = b;
            }
        }
        Self { points, edges, planes, lo, hi }
    }

    // Top or underside at this horizontal coordinate.
    fn skin(&self, p: Vec3, top: bool) -> Option<f32> {
        if p.x < self.lo.x || p.x > self.hi.x || p.z < self.lo.z || p.z > self.hi.z { return None; }
        let (mut l,mut h) = (self.lo.y,self.hi.y);
        for &(n, k) in &self.planes {
            let d = k - n.dot(flat(p));
            if n.y > 1e-5 { h = h.min(d/n.y); }
            else if n.y < -1e-5 { l = l.max(d/n.y); }
            else if d < 0.0 { return None; }
            if l > h + 0.0001 { return None; }
        }
        Some(if top { h } else { l })
    }

    // Extremes of the vertical gap of two polyhedra occur at a vertex
    // of either one, or at a crossing of projected edges (a prop).
    fn props(&self, lower: &Hull, v: &mut Vec<Vec3>) {
        if self.hi.x < lower.lo.x || self.lo.x > lower.hi.x ||
            self.hi.z < lower.lo.z || self.lo.z > lower.hi.z { return; }
        for &a in &self.points {
            if let Some(y) = lower.skin(a,true) { v.push(a.with_y(y-a.y)); }
        }
        for &b in &lower.points {
            if let Some(y) = self.skin(b,false) { v.push(b.with_y(b.y-y)); }
        }
        for &(a,u) in &self.edges {
            for &(b,w) in &lower.edges {
                let d = u.cross(w).y;
                if d.abs() < 1e-7 { continue; }
                let s = (b-a).cross(w).y/d;
                if !(0.0..=1.0).contains(&s) { continue; }
                let t = (b-a).cross(u).y/d;
                if (0.0..=1.0).contains(&t) {
                    let p = a+u*s;
                    v.push(p.with_y(b.y+w.y*t-p.y));
                }
            }
        }
    }
}

// Lowest supporting plane over the offsets, evaluated at the centre of
// mass. Three reactions must carry positive weight. Pivot the loaded
// triangle onto the most deeply penetrating contact until none is left.
fn balance(v: &[Vec3], c: Vec3) -> Option<([Vec3;3],Vec3)> {
    let weights = |[a,b,d]: [Vec3;3], p: Vec3| {
        let k = (b-a).cross(d-a).y;
        let u = (p-a).cross(d-a).y/k;
        let w = (b-a).cross(p-a).y/k;
        vec3(1.0-u-w,u,w)
    };
    let mut tri = None;
    let a = *v.first()?;
    'outer: for (i,&b) in v.iter().enumerate().skip(1) {
        for &d in &v[i+1..] {
            let t = [a,b,d];
            let w = weights(t,c);
            if w.is_finite() && w.min_element() >= -0.000001 { tri = Some(t); break 'outer; }
        }
    }
    let mut t = tri?;
    for _ in 0..32 {
        let n = (t[1]-t[0]).cross(t[2]-t[0]);
        if n.y.abs() < 1e-8 { return None; }
        let n = n/n.y;
        let mut err = 0.0003;
        let mut hit = None;
        for &p in v {
            let h = n.dot(p-t[0]);
            if h > err { err = h; hit = Some(p); }
        }
        let Some(p) = hit else { return Some((t,n)); };
        let w = weights(t,c);
        let m = weights(t,p);
        let mut best = f32::INFINITY;
        let mut j = 0;
        for k in 0..3 {
            if m[k] > 0.0 && w[k]/m[k] < best { j = k; best = w[k]/m[k]; }
        }
        t[j] = p;
    }
    None
}

struct Scree {
    base: Vec3,
    pitch: f32,
    side: usize,
    bed: Vec<f32>,
    ceiling: f32,
}

impl Scree {
    fn survey(f: &Field, event: &Rockfall) -> Self {
        let reach = event.radii.x.max(event.radii.z).min(4.0)+0.65;
        let half = (reach/0.32).ceil() as i32;
        let pitch = reach/half as f32;
        let base = event.base;
        let ceiling = event.radii.y.max(0.42);
        let mut bed = vec![];
        for z in -half..=half {
            for x in -half..=half {
                let p = base + vec3(x as f32*pitch, ceiling.min(1.5)+0.38, z as f32*pitch);
                bed.push(f.floor(p).map_or(-100.0, |q| q.y-base.y));
            }
        }
        Self { base, pitch, side: (2*half+1) as usize, bed, ceiling }
    }
    fn ground(&self, p: Vec3) -> f32 {
        let a = p/self.pitch + (self.side/2) as f32;
        if a.x.min(a.z)<0.0 || a.x.max(a.z)>=(self.side-1) as f32 { return -100.0; }
        let i = a.x as usize + self.side*a.z as usize;
        let line = |j:usize| self.bed[j]+(self.bed[j+1]-self.bed[j])*a.x.fract();
        let y = line(i);
        y+(line(i+self.side)-y)*a.z.fract()
    }

    fn drop(&self, sh: &Shape, mut q: Quat, c: Vec3, settled: &[Hull], field: &Field) -> Option<(Vec3,Quat,Hull)> {
        let mut v = Vec::with_capacity(80);
        let mut exact = false;
        for _ in 0..10 {
            let body = Hull::at(sh,q,c);
            v.clear();
            for &p in &body.points { v.push(p.with_y(self.ground(p)-p.y)); }
            for &(a,u) in &body.edges {
                if u.length_squared() > self.pitch*self.pitch {
                    let p = a+u*0.5;
                    v.push(p.with_y(self.ground(p)-p.y));
                }
            }
            // The survey guides travel only. Recast near the contact
            // patch on the real floor before accepting a bearing.
            if exact {
                let high = v.iter().map(|p| p.y).fold(f32::NEG_INFINITY,f32::max);
                for p in &mut v {
                    if p.y >= high-0.095 {
                        let bed = self.ground(*p);
                        let above = self.base + p.with_y(bed+0.15);
                        let hit = field.floor(above)?;
                        p.y += (hit.y-self.base.y)-bed;
                    }
                }
            }
            let ground_count = v.len();
            for lower in settled { body.props(lower,&mut v); }
            let (support,n) = balance(&v,c)?;
            if n.length_squared() > 6.0 { return None; }
            let y = v.iter().map(|p| p.y).fold(f32::NEG_INFINITY,f32::max);
            if y+body.lo.y > self.ceiling || y < -1.4 { return None; }
            if support.iter().all(|p| y-p.y < 0.006) {
                if !exact && v[..ground_count].iter().any(|p| y-p.y<0.10) {
                    exact=true;
                    continue;
                }
                let centre = c.with_y(y-0.010);
                let hull = Hull::at(sh,q,centre);
                if hull.hi.y > self.ceiling+0.32 { return None; }
                let sink = (sh.corners[0].distance(sh.mid)*0.10).clamp(0.016,0.043);
                if hull.points.iter().any(|p| field.d(*p+self.base) < -sink) { return None; }
                return Some((centre-q*sh.mid,q,hull));
            }
            // A high support tips the fragment away from it. Recompute
            // contacts after every rigid rotation, including edge contacts.
            let turn = Quat::from_rotation_arc(Vec3::Y,n.normalize());
            q = (turn*q).normalize();
        }
        None
    }
}

// The release is the union of cuts in previously solid roof. Integrate
// in bed coordinates (world voxels would miss thin partings). Charge an
// overlapping sample to the first cut only, never to every bend below.
fn released(ps: &[Prim], field: &Field) -> Option<f32> {
    let scar = |p: &Prim| p.kind == 7 && p.op == 1 && p.par.y < 0.0 && p.par.z > 0.0;
    let cuts: Vec<_> = ps.iter().filter(|p| scar(p)).collect();
    if cuts.is_empty() { return None; }
    let mut volume = 0.0;
    for (i,&p) in cuts.iter().enumerate() {
        let turn = Quat::from_vec4(p.rot);
        let mut hits = 0;
        for k in 0..125 {
            let u = vec3((k%5) as f32,((k/5)%5) as f32,(k/25) as f32)*0.4-0.8;
            let at = p.pos + turn*(u*p.size);
            if crate::sdf::prim(p,at)>0.0 { continue; }
            if cuts[..i].iter().any(|q| at.cmpge(q.lo).all() && at.cmple(q.hi).all()
                && crate::sdf::prim(q,at)<=0.0) { continue; }
            if field.but(at,&|j| scar(&field.ps[j])) < 0.0 { hits += 1; }
        }
        volume += p.size.element_product()*8.0*(hits as f32/125.0);
    }
    Some(volume)
}

const SCREE_STEP: f32 = 0.48;
struct Pocket {
    ground: f32,
    cap: f32,
    weight: f32,
    source: usize,
}
type Apron = std::collections::BTreeMap<(i32,i32),Pocket>;

// Four rows of four 7-bit heights. Bit 28 keeps every word a normal
// finite float. Both sides of a patch share the same world height datum.
fn talus_patch(at: Vec3, low: [f32;16], high: [f32;16], law: Fracture) -> Prim {
    let pack = |h:[f32;16]| Vec4::from_array(std::array::from_fn(|j| {
        let mut row = 1u32<<28;
        for i in 0..4 {
            let v = ((h[j*4+i]-at.y)/0.03).round()+64.0;
            row |= (v.clamp(0.0,127.0) as u32)<<(7*i);
        }
        f32::from_bits(row)
    }));
    let bottom = low.into_iter().fold(f32::INFINITY,f32::min);
    let top = high.into_iter().fold(f32::NEG_INFINITY,f32::max);
    let h = (at.y-bottom).max(top-at.y+0.23);
    let mut p = Prim::cuboid(at,Q,vec3(1.5*SCREE_STEP,h,1.5*SCREE_STEP),0.0)
        .mat(RUBBLE).layer(L_GROWN).blend(0.013);
    p.kind = crate::plan::Kind::Talus as u32;
    p.rot = pack(high);
    p.par = pack(low);
    p.round = law.source+4096.0;
    let soft = match law.mode { 1 => 0.14, 5 => 0.19, _ => 0.0 };
    p.seed = (((law.wear-soft-0.012)/0.105).clamp(0.0,1.0)*255.0) as u32;
    p.fit()
}

// Spend the loose fraction once across all the strikes. Water and the
// crawl line have first claim. A lower neighbour catches more than a
// ridge, and a slab shelters the grains beside it, never on its back.
fn spread_fines(mut cells: Apron, events: &[Rockfall], volume: f32, out: &mut Vec<Prim>) -> f32 {
    if volume<=0.0 || cells.is_empty() { return 0.0; }
    // The apron thins to nothing before a cliff or a protected bed.
    // Limit the surface gradient before allocating, so material that
    // runs off a steep lip is available in the next hollow.
    let mut caps = Vec::with_capacity(cells.len());
    for _ in 0..5 {
        caps.clear();
        for (&(x,z),v) in &cells {
            let mut cap = v.cap;
            for k in [(x+1,z),(x-1,z),(x,z+1),(x,z-1)] {
                cap = cap.min(cells.get(&k).map_or(0.075,|q| {
                    (q.ground+q.cap+0.29-v.ground).max(0.04)
                }));
            }
            caps.push(cap);
        }
        for (v,h) in cells.values_mut().zip(&caps) { v.cap = *h; }
    }
    let mut scale = 0.0;
    let mut upper = 32.0;
    for _ in 0..16 {
        let mid = (scale+upper)*0.5;
        let used: f32 = cells.values().map(|v| v.cap.min(v.weight*mid)).sum();
        if used*SCREE_STEP*SCREE_STEP <= volume { scale = mid; } else { upper = mid; }
    }
    let mut tiles = std::collections::BTreeSet::new();
    let mut used = 0.0;
    for (&(x,z),v) in &mut cells {
        v.cap = v.cap.min(v.weight*scale);
        used += v.cap*SCREE_STEP*SCREE_STEP;
        if v.cap<0.026 { continue; }
        for a in [(x-1).div_euclid(3),x.div_euclid(3)] {
            for b in [(z-1).div_euclid(3),z.div_euclid(3)] { tiles.insert((a*3,b*3)); }
        }
    }
    for (x,z) in tiles {
        let nodes = (0..16).map(|k| cells.get(&(x+k%4,z+k/4)));
        let Some(best) = nodes.clone().flatten().max_by(|a,b| a.cap.total_cmp(&b.cap)) else {continue};
        let mut low = [best.ground;16];
        let mut high = [best.ground-0.30;16];
        for (i,v) in nodes.enumerate() {
            if let Some(v) = v {
                low[i] = v.ground-0.16;
                high[i] = v.ground+v.cap-0.031;
            }
        }
        let min = low.into_iter().fold(f32::INFINITY,f32::min);
        let max = high.into_iter().fold(f32::NEG_INFINITY,f32::max);
        if max-min>3.65 { continue; }
        let y = ((min+max)/0.06).round()*0.03;
        let c = vec3((x as f32+1.5)*SCREE_STEP,y,(z as f32+1.5)*SCREE_STEP);
        out.push(talus_patch(c,low,high,events[best.source].law));
    }
    used
}

fn rockfall(seed:u32, f:&Feat, field:&Field, keep:&[(Vec3,f32)], contacts:&mut Vec<Prim>) -> Vec<Prim> {
    let mut out = vec![];
    if f.events.is_empty() { return out; }
    // Separate planning jobs cannot depend on each other's finished
    // piles. Use the bisectors of their strikes as shared boundaries.
    let neighbours: Vec<_> = feats(seed, &Aabb { lo:f.lo, hi:f.hi }.grow(8.0))
        .into_iter().filter(|q| q.id()!=f.id())
        .flat_map(|q| q.events.clone()).collect();
    let mut previous: Vec<(Vec3,Shape,Quat,bool)> = vec![];
    let mut cells = Apron::new();
    // Some collapses (sink throats and peeled linings) have no separate
    // roof cutter. Use the footprint and depth of that release instead.
    let weight = |e:&Rockfall| e.radii.x.min(4.0)*e.radii.z.min(4.0)*e.radii.y;
    let total: f32 = f.events.iter().map(weight).sum();
    let volume = released(&f.body.prims,field).unwrap_or_else(|| {
        f.events.iter().map(|e| {
            if matches!(e.law.mode,3|4) {
                // Only a sheet at the intrados detaches, not the
                // whole thickness of the solidified stream beneath it.
                1.6*e.radii.x*e.radii.z*e.law.leaf.min(0.088)
            } else { weight(e)*0.58 }
        }).sum()
    })*4.0/3.0;
    let mut stone = 0.0;
    let mut share = 0.0;
    for (index,e) in f.events.iter().enumerate() {
        // The joint-cell envelope is only the coarse tail of the fall.
        // Reserve the rest before the solver can spend it on whole slabs.
        let coarse = (0.73-0.17*e.law.split)*if e.law.mode==1 {0.67} else {1.0};
        share += coarse*volume*weight(e)/total.max(0.001);
        let clock = std::time::Instant::now();
        let mut r = Rng::new(&[seed, f.key, e.base.x.to_bits(),e.base.z.to_bits(),0xba57]);
        let limits: Vec<_> = neighbours.iter().filter_map(|other| {
            let d = other.base-e.base;
            if d.y.abs()>3.5 || d.length_squared()>100.0 { return None; }
            Some((flat(d),0.5*flat(d).length_squared()))
        }).collect();
        let mut bed = Scree::survey(field,e);
        let mut crawl = Vec::new();
        if let What::P(pc) = &f.what {
            if let Some(q) = pc.pts.iter().min_by(|a,b| a.p.distance_squared(e.base).total_cmp(&b.p.distance_squared(e.base))) {
                bed.ceiling = bed.ceiling.min(q.p.y-e.base.y+q.h-1.18);
                if bed.ceiling<0.0 { continue; }
                // Leave a continuous shoulder for a crawler. The low chips
                // underfoot may stay. A high slab must clear the shoulder.
                for pair in pc.pts.windows(2) {
                    let a = pair[0].p;
                    let d = pair[1].p-a;
                    let side = flat(d).normalize_or(Vec3::Z).cross(Vec3::Y);
                    let steps = (d.length()/0.40).ceil().max(1.0) as usize;
                    for i in 0..=steps {
                        let u = i as f32/steps as f32;
                        let w = pair[0].w+(pair[1].w-pair[0].w)*u;
                        let p = a+d*u-e.base+side*(w*0.42);
                        let floor = bed.ground(p);
                        if floor < -1.3 { continue; }
                        let start = e.base+p.with_y(floor+0.36);
                        if field.d(start)<0.13 { continue; }
                        let free = field.cast(start,Vec3::Y,1.8).map_or(2.16,|v| v.y-e.base.y-floor);
                        crawl.push(p.with_y(floor+(free-0.90).clamp(0.0,0.64)));
                    }
                }
            }
        }
        let (mut pile,mut retained): (Vec<Hull>,Vec<bool>) = previous.iter()
            .filter(|(p,_,_,_)| p.distance(e.base)<9.0)
            .map(|(p,sh,q,shown)| (Hull::at(sh,*q,*p-e.base),*shown)).unzip();
        let peel = matches!(&f.what,What::P(pc) if pc.prov==Prov::Lava);
        let mut gaps = vec![];
        let start = out.len();
        let span = e.radii.min(Vec3::splat(5.0));
        let breadth = (e.law.spacing.y*0.60).min(span.z*0.56).min(span.y*0.85).clamp(0.22,1.24);
        let budget = (13.0+span.x*span.z*3.9)*span.y.clamp(0.55,1.3);
        let many = budget.clamp(12.0,76.0) as usize;
        let area = Aabb::around(e.base,Vec3::splat(span.max_element()+2.0));
        let water = dew_in(seed,area.lo,area.hi,false);
        let mouths = if water.iter().any(|w| flat(w.s.p-e.base).length()<span.max_element()+6.0) {
            mouths_at(seed,&area)
        } else { vec![] };
        let dry = |c:Vec3,size:f32| {
            let free = limits.iter().all(|(n,h)| n.dot(c)+size*n.length()<*h);
            free && keep.iter().all(|(x,w)| (x.y-e.base.y).abs()>3.0 || flat(*x-e.base-c).length()>w+size)
                    && mouths.iter().all(|m| {
                        let m=m.get();
                        let line=m.land-m.p;
                        let along=((e.base+c-m.p).dot(line)/line.length_squared().max(0.001)).clamp(0.0,1.0);
                        (m.p+line*along).distance(e.base+c) > size+m.w+1.25
                    })
                    && water.iter().all(|m| (m.s.p.y-e.base.y).abs()>3.0 || flat(m.s.p-e.base-c).length()>size+m.half+0.40)
        };
        // Continue the size distribution in the shared surface below
        // hand size, where a separate set of cut planes costs most.
        let allowance = share-stone;
        for (mut p, mut c, q) in shower(e,&mut r,many,breadth) {
            let (sh,cube) = falling_shape(&p);
            if sh.corners.len()<4 { continue; }
            let size = p.size.z;
            let mut down = r.dir2();
            for _ in 0..4 {
                let y = bed.ground(c);
                if y > -1.3 && dry(c,size) {
                    if let Some((pos,turn,hull)) = bed.drop(&sh,q,c,&pile,field) {
                        if limits.iter().any(|(n,h)| hull.points.iter().any(|v| n.dot(*v)>*h)) { break; }
                        if crawl.iter().any(|w| {
                            let gap = (hull.lo-*w).max(*w-hull.hi).max(Vec3::ZERO);
                            hull.hi.y>w.y && flat(gap).length_squared()<0.38*0.38
                        }) {
                            c += down*size.max(0.25);
                            continue;
                        }
                        p.pos = pos+e.base;
                        p.rot = Vec4::from_array(turn.to_array());
                        // Never coarsen a slab independently of its props.
                        // A contact on a grain sent to the apron sends the
                        // whole supported cluster there with it.
                        let shown = size>=0.145 && stone+cube<=share &&
                            pile.iter().zip(&retained).all(|(lower,solid)| {
                                if *solid || lower.hi.y<hull.lo.y-0.02 { return true; }
                                gaps.clear();
                                hull.props(lower,&mut gaps);
                                gaps.iter().all(|g| g.y < -0.02)
                            });
                        retained.push(shown);
                        previous.push((p.pos+turn*sh.mid,sh,turn,shown));
                        // The envelope already includes rounding. Bound
                        // the cut hull, including the fillet and relief.
                        let margin = p.blend+0.02+p.par.z*0.14;
                        p.lo = e.base+hull.lo-margin;
                        p.hi = e.base+hull.hi+margin;
                        if !peel { contacts.push(p); }
                        if shown {
                            stone += cube;
                            out.push(p);
                        }
                        pile.push(hull);
                        break;
                    }
                }
                // Run off the high side of a prop toward the lowest gap.
                let mut best = f32::INFINITY;
                let old = c;
                for _ in 0..5 {
                    let at = old+down*size.max(0.19)*1.18;
                    down = vec3(0.309*down.x+0.951*down.z,0.0,0.309*down.z-0.951*down.x);
                    let mut h = bed.ground(at);
                    if h < -1.3 {continue;}
                    for b in &pile { if let Some(y) = b.skin(at,true) { h = h.max(y); } }
                    h += at.length()*0.085;
                    if h<best { best=h; c=at; }
                }
            }
        }
        // When the strike is on a raised path, spill to its foot
        // within the surveyed ground, still respecting all keep-outs.
        let spill = if start==out.len() { 1.65 } else { 1.0 };
        let radius = (span.x.max(span.z)+0.46).min(4.0);
        let reach = (radius/SCREE_STEP).ceil() as i32;
        let ix = (e.base.x/SCREE_STEP).round() as i32;
        let iz = (e.base.z/SCREE_STEP).round() as i32;
        for z in iz-reach..=iz+reach {
            for x in ix-reach..=ix+reach {
                let at = flat(vec3(x as f32*SCREE_STEP,0.0,z as f32*SCREE_STEP)-e.base);
                let u = e.turn.conjugate()*at;
                let r2 = (u.x/(span.x*spill).min(radius)).powi(2)+(u.z/(span.z*spill).min(radius)).powi(2);
                if r2>1.0 {continue;}
                let floor = bed.ground(at);
                if floor < -1.28 || floor>bed.ceiling || !dry(at,0.34) {continue;}
                let mut cap = (bed.ceiling-floor+0.12).min(1.48);
                for w in &crawl {
                    if flat(at-*w).length()<0.92 { cap = cap.min(w.y-floor-0.19); }
                }
                if cap<0.03 {continue;}
                let mut lee = 0.0f32;
                for (h,shown) in pile.iter().zip(&retained) {
                    if !shown {continue;}
                    let d = flat((h.lo-at).max(at-h.hi).max(Vec3::ZERO)).length();
                    if d>0.83 {continue;}
                    lee = lee.max(0.83-d);
                    if let Some(y) = h.skin(at,true) {
                        cap = cap.min((y-floor)*0.46);
                    }
                }
                let grain = hash3_(at);
                let depth = (1.0-r2).powi(2)*(0.09+lee+0.23*grain.x)
                    *(1.0-0.55*floor).clamp(0.35,1.6);
                let cell = Pocket {ground:floor+e.base.y,weight:depth,cap:cap.max(0.0),source:index};
                cells.entry((x,z)).and_modify(|old| {
                    if depth>old.weight { old.weight=depth; old.source=index; }
                    old.cap = old.cap.min(cap.max(0.0));
                }).or_insert(cell);
            }
        }
        if std::env::var_os("PROF").is_some() { eprintln!("settle {:?} {:?} {:?} budget {allowance:.2}m3 rock {stone:.2} breadth {breadth} count {} of {many} {:?}",e.base,e.radii,e.law,out.len()-start,clock.elapsed()); }
    }
    let blocks = out.len();
    let fine = spread_fines(cells,&f.events,volume-stone,&mut out);
    if std::env::var_os("PROF").is_some() {
        eprintln!("bulk {:?} need {volume:.2} stone {stone:.2} fine {fine:.2} {blocks} bodies {} patches",f.events[0].base,out.len()-blocks);
    }
    out
}

// A slab arrives with two families of through-going joints. Its neighbours
// start a joint spacing apart, with a small differential impulse. Spalls
// start at the strikes, and can travel farther downhill than the slab.
fn shower(e:&Rockfall, r:&mut Rng, count:usize, breadth:f32) -> Vec<(Prim,Vec3,Quat)> {
    let mut pieces = Vec::with_capacity(count);
    let span = e.radii.min(Vec3::splat(4.5));
    let centre = flat(e.turn * (Vec3::X*r.range(-0.28,0.28)*span.x));
    let mut at = centre;
    let mut turn = Quat::IDENTITY;
    let mut axis = Vec3::ZERO;

    let mut parent = None;
    for i in 0..count {
        let u = i as f32/count as f32;
        let size = breadth*fall_size(1.0-u.powf(2.30)).max(0.085/breadth);
        let whole = i%4==0;
        if whole {
            let spread = (1.14*breadth).clamp(0.36,span.z.max(0.36)*0.85+0.1);
            at = centre+r.dir2()*r.range(0.04,spread);
            turn = yawq(facing(J1)+r.range(-0.42,0.42));
            axis = turn*vec3(1.0,0.0,-1.0/e.law.angle.tan());
        }
        let mut law = e.law;
        // A cooled tube sheds part of its thin skin with the clinker.
        if matches!(law.mode,3|4) {
            law.mode = if (i/4)%3==1 { 4 } else { 3 };
            law.leaf = if law.mode==3 { law.leaf.min(0.13) } else { law.bed*0.72 };
        }
        let mut p = law.fragment(r.u(),e.base,turn,size);
        if whole {
            // A joint may end inside the bed. A low-energy strike can
            // leave two or three cells attached across those blind cracks.
            // The next piece parts at the first through joint. Keep the
            // bedding planes common to both, even after they rotate apart.
            if e.law.mode == 0 && u < 0.27 {
                let available = (1.16*span.y).min(0.88*span.z).min(1.7);
                let cells = (available/e.law.spacing.y).floor().min(3.0);
                if cells >= 2.0 && e.law.bed < available {
                    p.size = vec3(e.law.spacing.x*(cells-1.0).max(1.0),
                        e.law.bed, e.law.spacing.y*cells)*0.5;
                    p.round = e.law.wear*p.size.min_element();
                    p.par.z = chips(p.size);
                }
            }
            if u < 0.45 { p.seed |= 2; }
            parent = Some(p);
        } else if i%4==1 && u<0.45 {
            let slab: Prim = parent.unwrap();
            // Opposite sides of the same through joint, sharing both
            // bedding planes. Leave the new joint face on each half.
            p.seed = (p.seed & !2) | (slab.seed ^ 2) & 2;
            p.size = slab.size;
            p.round = slab.round;
            p.par.z = slab.par.z;
            at += axis*(slab.size.x+p.size.x+0.014);
        } else {
            at += r.dir2()*size.max(0.21)*r.range(0.55,2.65);
        }
        let tilt = if r.chance(0.19) { r.range(0.92,1.54) } else { r.range(-0.43,0.43) };
        let q = Quat::from_axis_angle(r.dir2(),tilt)*turn;
        impact(std::slice::from_mut(&mut p));
        pieces.push((p,at,q));
    }
    pieces
}

#[cfg(test)]
mod rockfall_tests {
    use super::*;

    #[test]
    fn release_counts_only_new_void() {
        let at = Vec3::Y*5.0;
        let mut p = Prim::block(at,Q,vec3(1.1,0.25,1.0),1,8123,0.004)
            .mat(LIME).carve().tag(-256.0,4100.0);
        p.par.z = chips(p.size);
        let air = Prim::cuboid(Vec3::Y*3.0,Q,vec3(6.0,3.0,6.0),0.0).carve();
        let f = Field::new(vec![p]);
        let cube = released(&[p],&f).unwrap();
        assert!(cube > 0.5 && cube < 2.21);
        assert_eq!(released(&[p,p],&f),Some(cube));
        assert_eq!(released(&[p],&Field::new(vec![air,p])),Some(0.0));
    }

    #[test]
    fn fines_share_a_budget_and_stop_at_clearance() {
        let events = [Rockfall { base:Vec3::ZERO, turn:Q, radii:Vec3::ONE,
            law:breaking(Vec3::Y*3.0,LIME,0.8) }];
        let trial = |amount| {
            let mut cells = Apron::new();
            for x in -3..=3 {
                for z in -3..=3 {
                    cells.insert((x,z),Pocket {ground:0.0,cap:0.25,
                        weight:if x<0 {1.0} else {0.5},source:0});
                }
            }
            let mut pieces = vec![];
            let v = spread_fines(cells,&events,amount,&mut pieces);
            for p in &pieces {
                assert!(p.rot.is_finite() && p.par.is_finite());
                assert!(crate::sdf::prim(p,p.pos.with_y(0.48))>0.0);
                assert!(crate::sdf::prim(p,p.pos.with_y(-0.25))>0.0);
            }
            (v,pieces)
        };
        let (v,a) = trial(1.25);
        assert!((v-1.25).abs()<0.005);
        let (v,b) = trial(10.0);
        // The 5 x 5 interior can fill to the clearance. The outer
        // ring has an open side and can only retain a shallow toe.
        let capacity = (25.0*0.25+24.0*0.075)*SCREE_STEP*SCREE_STEP;
        assert!((v-capacity).abs()<0.001);
        assert!(a.len()>1 && a.len()==b.len());
        let (_,c) = trial(1.25);
        for (p,q) in a.iter().zip(c) {
            assert_eq!((p.rot,p.par,p.pos),(q.rot,q.par,q.pos));
        }
    }

    #[test]
    fn supported_across_two_edges() {
        let beam = shape(&Prim::cuboid(Vec3::ZERO,Q,vec3(0.10,0.10,1.0),0.0));
        let bottom = Hull::at(&beam,Q,Vec3::ZERO);
        let top = Hull::at(&beam,yawq(1.31),Vec3::Y*0.18);
        let mut gaps = vec![];
        top.props(&bottom,&mut gaps);
        let (t,n) = balance(&gaps, Vec3::ZERO).expect("crossed edges support the load");
        assert!(t.iter().all(|p| (p.y-0.02).abs()<0.0002));
        assert!(n.distance(Vec3::Y)<0.001);
        assert!(balance(&gaps,Vec3::X).is_none());
    }

    #[test]
    fn joint_pairs_come_from_one_slab() {
        let law = (0..100).map(|i| breaking(Vec3::Y*i as f32,LIME,0.2))
            .find(|b| b.spacing.y < 0.55).unwrap();
        let event = Rockfall { base: Vec3::ZERO, turn: Q, radii: vec3(3.0,2.1,2.6), law };
        let parts = shower(&event,&mut Rng::new(&[5]),32,0.40);
        let (a,b) = (parts[0],parts[1]);
        assert!((a.0.size.y*2.0-law.bed).abs()<1e-5);
        assert!(a.0.size.z*2.0 >= law.spacing.y*2.0);
        assert_eq!(a.0.size,b.0.size);
        assert_eq!(a.0.par.w,b.0.par.w);
        assert_ne!(a.0.seed&2,b.0.seed&2);
        assert!(((a.1-b.1).length()*law.angle.sin()-a.0.size.x-b.0.size.x-0.014).abs()<0.001);
    }

    #[test]
    fn repeated_falls_rest_without_intersection() {
        let field = Field::new(vec![Prim::cuboid(Vec3::Y*3.0,Q,vec3(8.0,3.0,8.0),0.0).carve().mat(MUD)]);
        for family in [LIME,GYPR,MARB] {
            let event = Rockfall { base: Vec3::ZERO, turn: Q, radii:vec3(3.0,2.1,2.6), law: breaking(Vec3::Y*5.0,family,0.23) };
            let bed = Scree::survey(&field, &event);
            let run = || {
                let mut pile = vec![];
                let mut placed = vec![];
                for (p,c,q) in shower(&event,&mut Rng::new(&[11,42]),60,0.52) {
                    let (sh,_) = falling_shape(&p);
                    let Some((pos,rot,body)) = bed.drop(&sh,q,c,&pile,&field) else {continue};
                    let mut gaps = vec![];
                    for a in &body.points { gaps.push(a.with_y(-a.y)); }
                    for other in &pile { body.props(other,&mut gaps); }
                    let (t,_) = balance(&gaps,c).expect("centre inside contacts");
                    assert!(t.iter().all(|a| a.y.abs()<0.023),"{t:?}");
                    assert!(gaps.iter().all(|a| a.y<0.024));
                    pile.push(body);
                    placed.push((pos,rot));
                }
                assert!(placed.len()>=5,"{family}: {}",placed.len());
                assert!(pile.iter().any(|h| h.lo.y>0.02),"no piece carried by a neighbour");
                placed
            };
            assert_eq!(run(),run());
        }
    }
}
