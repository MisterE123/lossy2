// Water-only branches of the drainage tree. Never Runs: the path, survey,
// checkpoint and tour builders must not be offered a way through a bedding slot.
#[derive(Debug)]
struct Conduit {
    run: usize,
    segment: usize,
    // Water levels in downstream order. The first/last reach in a room is open.
    path: Vec<Vec3>,
    sink: bool,
    spring: bool,
    rate: f32,
    width: f32,
    rock: u32,
}

/// how far a stream may run dry on the surface before it is taken to be gone (m)
const SINK_STEP: f32 = 7.0;
/// how far a tunnel keeps from the border of its region (m)
const RIM: f32 = 7.0;
fn conduits(seed: u32, n: &Net, all: &[(Pt, usize, usize)], par: &[usize],
    near: &HashMap<(i32,i32), Vec<usize>>, lands: &Lands, (i,j): (i32,i32)) -> Vec<Conduit> {
    let count = all.len();
    let wet = |a: usize| {
        if a >= count { return a < par.len() && n.pond[a-count].is_some(); }
        let (_,r,k) = all[a];
        n.line[r][k].is_some() || n.stand[r][k].is_some()
    };
    // A stream that only has a short dry step to the next water, over an edge or
    // across a ledge, goes on in the open: it needs no tunnel, neither to leave
    // by nor to come out of again.
    let at = |a: usize| if a < count { all[a].0.p } else { n.halls[a-count].p };
    let mut fed = vec![false; count];
    let mut goes = vec![false; count];
    for a in 0..par.len() {
        if !wet(a) { continue; }
        let (mut from, mut b, mut far) = (a, par[a], 0.0);
        while b != usize::MAX {
            far += at(from).distance(at(b));
            if far > SINK_STEP && from != a { break; }
            if b < count { fed[b] = true; }
            if a < count && wet(b) { goes[a] = true; break; }
            (from, b) = (b, par[b]);
        }
    }
    // Keep the buried reach away from mapped air on this and adjacent storeys.
    let clear = |v: Vec3, width: f32| {
        let c = ((v.x/6.0).floor() as i32,(v.z/6.0).floor() as i32);
        !(-1..=1).any(|i| (-1..=1).any(|j| near.get(&(c.0+i,c.1+j)).is_some_and(|ids|
            ids.iter().any(|&id| {
                let t=all[id].0;
                v.y>t.p.y-0.85 && v.y<t.p.y+t.h+0.7 && flat(v-t.p).length()<t.w*1.18+width+0.45
            })))) && !n.halls.iter().any(|h| v.y>h.p.y-1.0 && v.y<h.p.y+h.h+0.6 &&
                flat(v-h.p).length()<h.r*h.long.max(1.0)+width+0.8)
    };
    // Not even the open first reach may cross ground that lies lower than its
    // water: it would run out there and fall.
    let drains = |v: Vec3, width: f32| {
        let c = ((v.x/6.0).floor() as i32,(v.z/6.0).floor() as i32);
        let under = |floor: f32, h: f32| floor < v.y-0.45 && floor+h+0.7 > v.y;
        (-1..=1).any(|i| (-1..=1).any(|j| near.get(&(c.0+i,c.1+j)).is_some_and(|ids|
            ids.iter().any(|&id| { let t=all[id].0;
                under(t.p.y,t.h) && flat(v-t.p).length()<t.w*1.18+width+0.2 })))) ||
            n.halls.iter().any(|h| under(h.p.y,h.h) && flat(v-h.p).length()<h.r*h.long.max(1.0)+width)
    };
    // A region's map knows only its own ways, and those of the next one come
    // right up to the border: no tunnel goes near it.
    let rim: Vec<Vec3> = (0..192).flat_map(|k| {
        let t=k as f32/192.0;
        [(t,0.0),(1.0,t),(1.0-t,1.0),(0.0,1.0-t)]
            .map(|(x,z)| warp(vec3((i as f32+x)*REG,0.0,(j as f32+z)*REG),seed))
    }).collect();
    let within = |v: Vec3| rim.iter().all(|&q| flat(v-q).length_squared()>RIM*RIM);
    let mut ends = Vec::new();
    for (a,&(_,r,k)) in all.iter().enumerate() {
        let Some(y) = n.line[r][k] else { continue };
        let run = &n.runs[r];
        let p = run.pts[k];
        if run.pts.len()<2 || n.go[r][k].0.length_squared() < 1e-9 { continue; }
        let sink = !goes[a];
        if sink != fed[a] { continue; }
        let before = k.saturating_sub(1);
        let after = (k+1).min(run.pts.len()-1);
        let along = flat(run.pts[after].p-run.pts[before].p).normalize_or(Vec3::X);
        // Leave gates, plunges, through rooms and unsupported floors alone.
        if (par[a] == usize::MAX && (k==0 || k+1==run.pts.len())) ||
            [before,after].iter().any(|&b| steep(p.p,run.pts[b].p).abs()>RAPID) ||
            p.w>6.0 || p.pile>0.5 { continue; }
        let base = vec3(p.p.x,y,p.p.z);
        let rock = walls(&lands.at(base).a);
        if matches!(rock, ICE|LAVA) || lands.shore(base)<18.0 { continue; }
        let mut rng = Rng::new(&[seed,run.key,k as u32,0x6dd]);
        let joint = strike(base,seed);
        let side = along.cross(Vec3::Y);
        let strike = if joint.dot(side).abs()>0.66 { joint } else { joint.cross(Vec3::Y) };
        let dir = (strike * side.dot(strike).signum() + side*0.6).normalize();
        let q = n.go[r][k].0.length().min(FAST/1.3*p.water.max(0.6)*p.lake.max(0.05));
        let bed=strata::strata(base);
        // A thin, recessive bed guides lateral solution. In massive rock the
        // same flow concentrates at the foot of the joint.
        let spread=(0.96+0.18*(0.8-(bed.hi-bed.lo)).clamp(-1.0,0.8)-bed.r).clamp(0.78,1.22);
        let width = ((0.25 + 1.22*q.sqrt())*spread).clamp(0.36,0.98);
        // Search both banks in the original map, including the storey below.
        let first = if rng.chance(0.5) { dir } else { -dir };
        let mut best = None;
        for d in [first,-first] {
            let Some(bank) = (1..=17).map(|i| i as f32*0.5).find(|l| clear(base+d * *l,width)) else { continue };
            let lip = base+d*(bank-width-0.65).max(0.38);
            let elbow = base+d*(bank+rng.range(1.4,2.6));
            for sign in [1.0,-1.0] {
                let turn = (d*0.23+d.cross(Vec3::Y)*sign).normalize();
                let bend = elbow+turn*rng.range(3.1,5.6);
                let tail = bend+d*rng.range(2.6,5.2);
                let path = vec![base,lip,elbow,bend,tail];
                if !path[1..].windows(2).all(|w| (0..=6).all(|s| {
                    let t=w[0].lerp(w[1],s as f32/6.0);
                    (t.distance(base)<bank || clear(t,width)) && !drains(t,width) && within(t)
                })) { continue; }
                best=Some(path); break;
            }
            if best.is_some() { break; }
        }
        let Some(path)=best else { continue };
        if ends.iter().any(|(_,e): &(usize,Conduit)| e.path[0].distance(base)<3.0) { continue; }
        ends.push((a,Conduit {run:r,segment:k.min(run.pts.len()-2),path,sink,spring:!sink,rate:q,width,rock}));
    }
    // Where one stream sinks and another comes out lower down within reach,
    // it is the same water: first the one down the parent chain, else the
    // nearest that a clear way leads to.
    let mut taken = vec![false;ends.len()];
    for i in 0..ends.len() {
        if !ends[i].1.sink { continue; }
        let mut b=par[ends[i].0];
        while b!=usize::MAX && !wet(b) { b=par[b]; }
        let u=&ends[i].1;
        // The same clearance rule applies between the two elbows. Reject
        // shortcuts through a third gallery or the floor of a perched pool.
        let reach=|j:usize| {
            let (a,v)=(ends[j].0,&ends[j].1);
            if !v.spring || v.sink || taken[j] {return None;}
            let drop=u.path[0].y-v.path[0].y;
            let span=flat(u.path[2]-v.path[2]).length();
            if !(3.0..=32.0).contains(&span) || drop<0.015*span || drop*u.width>0.064*span {return None;}
            let steps=(span/0.45).ceil() as usize;
            (0..=steps).all(|k|{let t=u.path[2].lerp(v.path[2],k as f32/steps as f32); within(t) && clear(t,u.width+0.18)})
                .then_some((a!=b,span,j))
        };
        let found=(0..ends.len()).filter_map(reach).min_by(|a,b|a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let Some((_,_,j))=found else {continue};
        let v=&ends[j].1;
        let other=v.path[..3].to_vec();
        let c=&mut ends[i].1;
        c.path.truncate(3);
        c.path.extend(other.into_iter().rev());
        c.spring=true;
        taken[j]=true;
    }
    ends.into_iter().enumerate().filter_map(|(i,(_,mut c))| {
        if taken[i] {return None;}
        let length=c.length();
        let y=c.path[0].y;
        let grade=if c.spring && c.sink {(y-c.path.last()?.y)/length}
            else { (0.024+0.018*gn(c.path[1]*0.2).abs()) * if c.sink {1.0} else {-1.0} };
        let mut distance=0.0;
        for k in 1..c.path.len() {
            distance+=flat(c.path[k]-c.path[k-1]).length();
            c.path[k].y=y-distance*grade;
        }
        if !c.sink { c.path.reverse(); }
        Some(c)
    }).collect()
}

impl Conduit {
    fn length(&self)->f32 { self.path.windows(2).map(|w|flat(w[1]-w[0]).length()).sum() }
    fn cut(&self, plan:&mut Plan) {
        let last=self.path.len()-2;
        for (i,w) in self.path.windows(2).enumerate() {
            let open=i==0 && self.sink || i==last && self.spring;
            let (a,b)=(w[0],w[1]);
            let side=flat(b-a).normalize_or(Vec3::X).cross(Vec3::Y);
            let centre=(a+b)*0.5+side*self.width*0.32;
            // Deep enough to be seen as a stream, and behind the mouth nearly
            // as high as in it, so that one looks into the dark. No body fits.
            let up=Vec3::Y*if open {0.07} else {0.04};
            let h=if open {0.18} else {0.15};
            let w=self.width;
            let radius=|p| w*(0.93-0.52*strata::strata(p).r);
            let (ra,rb)=(radius(a),radius(b));
            // Washed gravel wherever the water runs, never the mud of the
            // room (marks 1, and no flood mark); steep cuts show the rock of the country.
            let mut p=Prim::bezier(a+up,centre+up,b+up,ra,rb,h*2.0/(ra+rb))
                .mat(COBBLE).tag(1.0,0.01).carve().layer(L_DUG).blend(if open {0.14} else {0.008});
            // Not flooded: the current keeps its own bed clean, or heaped
            // stones would shut so low a mouth and hide the water.
            if open {
                let pos=if i==0 {b} else {a};
                // Coarse lag on the shoulders, embedded in the scoured bed.
                // Leave the centre clear even at the narrowest opening.
                let along=flat(b-a).normalize();
                let mut r=Rng::new(&[pos.x.to_bits(),pos.z.to_bits(),0x5aa]);
                for hand in [-1.0,1.0] {
                    let mut inset=0.0;
                    while inset<a.distance(b).min(1.2) {
                        let size=w*r.range(0.06,0.2);
                        let at=pos+side*hand*w*r.range(0.6,1.5)
                            +along*inset*if i==0 {-1.0} else {1.0};
                        let half=vec3(size,size*r.range(0.44,0.78),size*r.range(1.0,1.6));
                        let q=yawq(facing(along)+r.range(-0.6,0.6));
                        let stone=broken(r.u(),at-Vec3::Y*0.095,q,half,self.rock);
                        plan.prims.push(stone.mat(COBBLE).layer(L_GROWN).blend(0.008));
                        inset+=size*r.range(3.0,11.0);
                    }
                }
                // The banks come down to the water: a wide shallow scour that
                // the flood washed, with a gentle slope and no mud left on it.
                let mid=(a+b)*0.5;
                let q=yawq(facing(along));
                let long=a.distance(b)*0.5;
                let lift=Vec3::Y*0.055;
                let bank=Prim::bezier(a+lift,centre+lift,b+lift,w*1.7,w*1.7,0.14/(w*1.7))
                    .mat(COBBLE).tag(1.0,0.01).carve().layer(L_DUG).blend(0.14);
                plan.prims.push(bank);
                // Rock does not break round: it comes away bed by bed, each
                // bed to a joint of its own.
                for k in 0..5 {
                    let lintel=k>=3;
                    let hand=if k%2==0 {1.0} else {-1.0};
                    let half=vec3(w*if lintel {r.range(0.2,0.4)} else {r.range(0.65,1.15)-0.12*k as f32},
                        r.range(0.025,0.042),long*r.range(0.55,0.9));
                    let y=if lintel {r.range(0.19,0.23)} else {0.01+0.068*k as f32};
                    let c=mid+side*hand*w*r.range(0.2,0.55)+Vec3::Y*y;
                    plan.prims.push(Prim::cuboid(c,q,half,0.012).mat(COBBLE).tag(1.0,0.01).carve().layer(L_DUG).blend(0.01));
                }
                plan.sounds.push(Sound {pos,kind:"stream",gain:(self.rate.sqrt()*1.8).min(0.85),seed:hash(&[pos.x.to_bits(),pos.z.to_bits()])});
            }
            plan.prims.push(p);
        }
    }
    fn water(&self,high:bool,out:&mut Vec<Dew>) {
        let last=self.path.len()-2;
        for (i,w) in self.path.windows(2).enumerate() {
            let (a,b)=(w[0],w[1]);
            let dir=flat(b-a).normalize_or(Vec3::X);
            let side=dir.cross(Vec3::Y);
            let steps=(a.distance(b)/0.34).ceil() as usize;
            for k in 0..=steps {
                if k==0 && i>0 {continue;}
                let u=k as f32/steps as f32;
                let p=a.lerp(b,u)+side*(self.width*0.64*u*(1.0-u));
                let t=Tarn {level:p.y+if high {SURGE} else {0.0},murk:0.22,flow:0.25,ice:false};
                let boundary=if i==0 && !self.sink && a.distance(p)<0.8 {Some(Does::Springs)}
                    else if i==last && !self.spring && b.distance(p)<0.8 {Some(Does::Sinks)} else {None};
                out.push(Dew {boundary,s:Seat {p:p-Vec3::Y*0.06,w:self.width,h:0.14,long:1.0,ax:dir,wet:None,room:false},
                    t,half:self.width,end:false,go:dir*(1.3*self.rate/(2.0*self.width*0.06)).min(FAST)});
            }
        }
    }
}

#[cfg(test)]
#[test]
fn conduit_survey() {
    let mut shots=String::from("mine\n");
    for (number, x,z) in [(7,-1,-2),(593250511,-1,-2),(18,-1,-2)] {
        let seed=number|GAME;
        let nets:Vec<_>=(z..z+3).flat_map(|j|(x..x+3).map(move|i|net(seed,i,j))).collect();
        let pipes:Vec<_>=nets.iter().flat_map(|n|n.conduits.iter()).collect();
        let lengths:Vec<_>=pipes.iter().map(|c|c.length()).collect();
        let mut kinds=[0;3];
        for c in &pipes {
            kinds[if c.sink && c.spring {2} else if c.sink {1} else {0}]+=1;
            assert!(c.path.windows(2).all(|w|w[0].y>w[1].y));
        }
        eprintln!("SURVEY {number} spring/sink/through {kinds:?} lengths {:.2} {:.2} {:.2}",
            lengths.iter().copied().fold(f32::INFINITY,f32::min),lengths.iter().sum::<f32>()/lengths.len() as f32,
            lengths.iter().copied().fold(0.0,f32::max));
        if number==18 || std::env::var_os("VIEWS").is_none() {continue;}
        shots+=&format!("seed {number}\n");
        for sink in [false,true] {
            let mut lot:Vec<_>=pipes.iter().filter(|c|if sink {c.sink} else {c.spring}).collect();
            lot.sort_by_key(|c|hash(&[seed,c.path[0].x.to_bits(),c.path[0].z.to_bits(),0x807]));
            let mut got=0;
            for c in lot {
                let mut v=c.path.clone(); if !sink { v.reverse(); }
                let dir=flat(v[1]-v[0]).normalize();
                let fl=rock_at(seed,v[1]-12.0,v[1]+12.0);
                let point=|d:f32| {
                    let i=if d<v[0].distance(v[1]) {0} else {1};
                    let u=((d-v[0].distance(v[i]))/v[i].distance(v[i+1])).clamp(0.0,1.0);
                    v[i].lerp(v[i+1],u)+dir.cross(Vec3::Y)*if sink {1.0} else {-1.0}*(c.width*0.64*u*(1.0-u))
                };
                let Some(i)=(3..(v[0].distance(v[2])*10.0) as i32).find(|i|{
                    let p=point(*i as f32*0.10);
                    fl.d(p+Vec3::Y*0.17)<0.0 && fl.d(p+Vec3::Y*0.42)<0.0
                }) else {continue};
                let lip=point(i as f32*0.10-0.16)+Vec3::Y*0.024;
                if fl.d(lip)<0.012 {continue;}
                let mut pair=String::new();
                for (h,d) in [(1.60,2.15),(0.37,0.95)] {
                    let mut shot=None;
                    for (angle,d) in [d,d*0.76,d*1.23,d*0.55].into_iter().flat_map(|dist|
                        (0..=16).map(move|k| ((k as f32*0.10)*if k%2==0 {1.0} else {-1.0},dist))) {
                        let foot=lip-Quat::from_rotation_y(angle)*dir*d;
                        let eye=foot+Vec3::Y*0.65;
                        if fl.d(eye)<0.10 {continue;}
                        let Some(g)=fl.cast(eye,Vec3::NEG_Y,2.0) else {continue};
                        let eye=g+Vec3::Y*h;
                        let aim=lip-eye;
                        if fl.d(eye)<0.135 || eye.y<lip.y+0.10 ||
                            (1..20).any(|k|fl.d(eye+aim*(k as f32/20.0))<0.008) {continue;}
                        shot=Some(format!("{:.3},{:.3},{:.3} {:.4} {:.4}\n",eye.x,eye.y,eye.z,(-aim.x).atan2(-aim.z),aim.normalize().y.asin())); break;
                    }
                    if let Some(s)=shot {pair+=&s;} else {break;}
                }
                if pair.lines().count()!=2 {continue;}
                let mut dew=vec![];
                c.water(false,&mut dew);
                let water=dew.iter().filter(|d|{
                    let p=d.s.p;
                    let (x,z)=home(p);
                    course(seed,x,z,false).v.iter().any(|b| b.open &&
                        (b.x as f32+0.5-p.x/WS).abs()<1.1 && (b.z as f32+0.5-p.z/WS).abs()<1.1 &&
                        (b.t.level-d.t.level).abs()<0.20 && b.d>FILM)
                }).count();
                let mut gap=0.0f32;
                for d in &dew {
                    let p=d.s.p+Vec3::Y*0.06;
                    if flat(p-v[0]).length()<flat(v[1]-v[0]).length()+1.2 || c.spring && c.sink && p.distance(v[v.len()-2])<1.5 {continue;}
                    if let (Some(g),Some(r))=(fl.cast(p,Vec3::NEG_Y,0.4),fl.cast(p,Vec3::Y,0.4)) {
                        gap=gap.max(r.y-g.y);
                    }
                }
                eprintln!("WET {water}/{} gap {gap:.3}",dew.len());
                shots+=&pair;
                eprintln!("LOT {number} sink={sink} lip={lip:.2} {c:?}");
                got+=1;
                if got==3 {break;}
            }
            eprintln!("DREW {got}");
        }
    }
    if std::env::var_os("VIEWS").is_some(){std::fs::write("target/conduit-final-views",shots).unwrap();}
}
