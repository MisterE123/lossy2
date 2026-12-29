//! CPU survey plates. Section collapses lateral distance onto the work axis.
use super::*;
use ab_glyph::{ Font, FontRef, ScaleFont, point };
type Ink = [u8; 3];
const PAPER: Ink = [248, 246, 237];
const PEN: Ink = [40, 54, 58];
const W: usize = 1600;

fn colour(name: &str) -> Ink { match name {
        "Freight"|"Junction"|"Transfer"|"Passing place" => [138, 161, 180], "Drift"|"Squeeze" => [169, 146, 117],
        "Hoist"|"Post"|"Guard"|"Command" => [205, 111, 79],
        "Chord"|"Goods drive"|"Points"|"Siding"|"Gallery"|"Halt"|"Receiving"|"Goods" => [223, 180, 94],
        "Pumps"|"Flood basin"|"Water gallery"|"Cooling"|"Water"|"Wash"|"Reservoir"|"Filter" => [108, 181, 185],
        "Engines"|"Fuel"|"Workshop"|"Battery"|"Tools" => [180, 145, 187],
        "Powder store"|"Magazine"|"Shells"|"Racks" => [199, 122, 126],
        "Passage"|"Branch"|"Block"|"Approach"|"Escape"|"Heading" => [211, 205, 184],
        _ => [154, 192, 153] } }
struct Sheet { rgb: Vec<u8>, h: usize, font: FontRef<'static>, labels: Vec<(V, V)> }

impl Sheet {

    fn pixel(&mut self, x: i32, y: i32, c: Ink) {
        if x>=0&&x<W as i32&&y>=0&&y<self.h as i32 {
            let i = 3*(y as usize*W+x as usize);
            self.rgb[i..i+3].copy_from_slice(&c)
        } }

    fn line(&mut self, a: V, b: V, c: Ink) {
        let n = (b-a).abs().max_element().ceil().max(1.) as usize;
        for i in 0..=n { let p = a.lerp(b, i as f64/n as f64).round();
            self.pixel(p.x as i32, p.y as i32, c) }
    }

    fn poly(&mut self, q: [V; 4], c: Ink) {
        let lo = q.iter().map(|p|p.y).fold(f64::INFINITY, f64::min).ceil() as i32;
        let hi = q.iter().map(|p|p.y).fold(f64::NEG_INFINITY, f64::max).ceil() as i32;
        for y in lo.max(0)..hi.min(self.h as i32) {
            let mut l = W as i32; let mut r = 0;
            for i in 0..4 { let a = q[i]; let b = q[(i+1)%4];
                if (a.y>y as f64)!=(b.y>y as f64) {
                    let x = (a.x+(b.x-a.x)*(y as f64-a.y)/(b.y-a.y)).round() as i32;
                    l = l.min(x);
                    r = r.max(x)
                } }
            for x in l.max(0)..r.min(W as i32) { self.pixel(x, y, c) }
        }
        for i in 0..4 { self.line(q[i], q[(i+1)%4], PEN) }
    }

    fn text(&mut self, p: V, s: &str, size: f32) {
        let font = self.font.clone(); let f = font.as_scaled(size);
        let mut x = p.x as f32;
        for ch in s.chars() { let mut g = f.scaled_glyph(ch);
            g.position = point(x, p.y as f32);
            x+=f.h_advance(g.id);
            if let Some(o) = font.outline_glyph(g) {
                let b = o.px_bounds();
                o.draw(|i, j, c|if c>0.32 { self.pixel(b.min.x as i32+i as i32, b.min.y as i32+j as i32, PEN) })
            } }
    }

    fn label(&mut self, p: V, s: &str) {
        let width = s.chars().map(|ch|self.font.as_scaled(17.).h_advance(self.font.glyph_id(ch))).sum::<f32>() as f64;
        let half = v(width/2.+5., 10.);
        if p.x<half.x||p.x>W as f64-half.x||p.y<85.||p.y>self.h as f64-65. { return }
        for dy in [0., -23., 23., -46., 46., -69., 69.] {
            let at = p+v(0., dy);
            if at.y<80.||at.y>self.h as f64-54.||self.labels.iter().any(|(a, b)|(*a-at).abs().cmplt(half+*b).all()) { continue }
            if dy!=0. { self.line(p, at, [95, 99, 89]) }
            let start = at-v(width/2., -5.);
            for y in -14..4 { for x in -2..width.ceil() as i32+2 { let (x, y) = (start.x as i32+x, start.y as i32+y);
                    let i = 3*(y as usize*W+x as usize);
                    for j in 0..3 { self.rgb[i+j] = ((self.rgb[i+j] as u16+2*PAPER[j] as u16)/3) as u8 }
                } }
            self.text(start, s, 17.); self.labels.push((at, half)); break
        } }
}

pub fn command(seed: u32, args: &[String], get: impl Fn(&str) -> Option<String>) {
    let num = |k, d| get(k).map_or(d, |s|s.parse::<f64>().expect("number"));
    if args.iter().any(|a|a=="--charters") {return charters(seed)}
    let size = num("size", 300.);
    assert!(size.is_finite()&&size>=10.);
    let centre = Point::metres(v(num("x", 0.), num("z", 0.)));
    if args.iter().any(|a|a=="--draw") {
        let mut r=Rng::new(&[seed,num("draw",0.) as u32,644]);
        let data=query(seed,Window{centre,half:V::splat(1800.),low:-310.,high:12.});
        let spaces:Vec<_>=data.iter().flat_map(|p|p.spaces.iter().map(move |s|(p,s))).collect();
        println!("scene complex\nseed {seed}");
        for _ in 0..num("count",3.) as usize{
            let &(p,s)=r.pick(&spaces);
            let mut at=p.origin.delta(Point::metres(V::ZERO))+s.plan.centre;
            let t=r.range(-0.62,0.62) as f64;
            at+=s.plan.axis*s.plan.half.x*t;
            let mut y=s.floor[0]+(s.floor[1]-s.floor[0])*(0.5+t*0.5);
            if matches!(s.shape,Shape::Stair{..}) {
                at=p.origin.delta(Point::metres(V::ZERO))+s.plan.centre-s.plan.axis*(s.plan.half.x-0.86);
                y=s.floor[0];
            }
            let dir=s.plan.axis*if t<0. {1.}else{-1.};
            let yaw=(-dir.x).atan2(-dir.y)+r.range(-0.48,0.48) as f64;
            println!("{:.4},{:.4},{:.4} {:.5} {:.4}",at.x,y+1.61f64.min(s.height-0.42),at.y,yaw,r.range(-0.24,0.06));
        }
        return
    }
    let side = args.iter().any(|a|a=="--side");
    if args.iter().any(|a|a=="--sheet") {
        return comparison(seed,centre,&get("out").unwrap_or("sheet.png".into()));
    }
    let single = side||args.iter().any(|a|a=="--single");
    let mut data = query(seed, Window { centre, half: V::splat(if single { size.max(650.) } else { size/2. }), low: -310., high: 0. });
    data.sort_by_key(|p|p.work.is_some());
    if single {
        data.retain(|p|p.work.is_some());
        data.sort_by(|a, b|a.origin.delta(centre).length_squared().total_cmp(&b.origin.delta(centre).length_squared()));
        if side {
            if let Some(anchor)=data.first().map(|p|p.origin) {data.retain(|p|p.origin==anchor)}
        }else {
            data.sort_by_key(|p|usize::from(p.spaces.iter().any(|s|matches!(s.shape,Shape::Stair{..}))));
            data.truncate(1);
        }
        assert!(!data.is_empty(), "no institution nearby");
    }
    let h = if side { 620 } else { 1720 };
    let mut sheet = Sheet { rgb: PAPER.repeat(W*h), h, font: FontRef::try_from_slice(include_bytes!("../../../assets/DejaVuSerifCondensed.ttf")).unwrap(), labels: vec![] };
    let scale = W as f64/size;
    let mut names = vec![];
    for p in &data {
        let d = p.origin.delta(centre);
        let axis = p.work.map_or(V::X, |a|a.axis);
        let focus = if side {V::ZERO} else if single { bounds(p).0 } else { -d };
        let map = |a: V|v(800., 860.)+(a-focus)*scale;
        let section = |x: f64, y: f64|v(800.+x*scale, 167.-y*1.18);
        if let Some(a) = p.work {
            let pos = p.origin.delta(Point::metres(V::ZERO));
            println!("{} {} rooms  --x {:.2} --z {:.2}  span {:.0}", a.purpose, p.spaces.iter().filter(|s|s.shape==Shape::Room).count(), pos.x, pos.y, a.plot.half.x*2.);
            if size>550.&&!single { names.push((map(V::ZERO)-v(0., 19.), format!("{}  {}", a.purpose, a.year))) }
        }
        if size>550. && !single && p.work.is_none() && matches!(p.owner,Owner::Site(_)) {
            names.push((map(V::ZERO)+v(0.,20.),p.spaces[0].usage.to_string()));
        }
        let mut layers:Vec<_>=p.spaces.iter().collect();
        if side { layers.sort_by_key(|s|s.shape==Shape::Room); }
        for s in layers {
            let a = s.plan; let c = colour(s.usage);
            if side {
                let x = (a.centre-focus).dot(axis); let e = a.extent(axis);
                let [l, r] = s.floor; let top = s.height;
                let stair = matches!(s.shape, Shape::Stair { .. });
                if !p.spaces[0].landings.is_empty() && matches!(s.usage,"Bunks"|"Exchange"|"Kitchen"|"Post"|"Pumps"|"Magazine"|"Guard"|"Barracks"|"Infirmary"|"Command"|"Signals") {
                    names.push((section(x,l)-v(0.,40.),s.usage.into()))
                }
                let b = if stair { l } else { r };
                let t = if stair { r } else { l };
                sheet.poly([section(x-e, l), section(x+e, b), section(x+e, r+top), section(x-e, t+top)], c);
                if let Shape::Stair { turns, well, flight_width, .. } = s.shape {
                    let e = well/2.+flight_width;
                    for dx in [-well/2., well/2.] { sheet.line(section(x+dx, l), section(x+dx, r), PEN) }
                    for i in 0..turns*2 { let k = (r-l)/(turns*2) as f64;
                        let z = l+i as f64*k;
                        let dx = if i%2==0 { e } else { -e };
                        sheet.line(section(x-dx, z), section(x+dx, z+k), PEN) }
                    names.push((section(x, r)-v(0., 35.), "Hoist".into()))
                }
            } else {
                sheet.poly(a.corners().map(map), c);
                for f in &s.fittings {
                    if scale<2. && f.kind=="Timber frame" {continue}
                    let ink=match f.kind{
                        "Water"|"Grated sump"|"Failed drain"=>[67,137,168],
                        "Timber frame"=>[132,88,54],"Pillar"=>PAPER,_=>[121,110,86]
                    };
                    sheet.poly(f.plan.corners().map(map),ink);
                }
                if matches!(s.shape, Shape::Stair { .. }) { sheet.poly(Rect { half: V::splat(1.1), ..a }.corners().map(map), PAPER) }
                if let Some(g) = s.gauge { if scale>2. { for sign in [-1., 1.] { let t = a.centre+a.axis.perp()*g*sign/2.;
                            sheet.line(map(t-a.axis*a.half.x), map(t+a.axis*a.half.x), [114, 82, 48]) } } }
                if size>550. && matches!(s.usage,"Telephone"|"Water gallery"|"Shelter"|"Powder store"|"Post") && matches!(p.owner,Owner::Way(..)) {
                    names.push((map(a.centre)-v(0.,17.),s.usage.into()))
                }
                if single && size>550. && matches!(s.usage,"Receiving"|"Engines"|"Infirmary"|"Siding"|"Magazine"|"Post"|"Escape"|"Command") {
                    let pos=map(a.centre);
                    let to=pos+v(0.,if axis.perp_dot(a.centre)>0. { -34. } else { 34. });
                    sheet.line(pos,to,[110,104,93]);
                    names.push((to,s.usage.to_string()));
                }
                if size<=550.&&(s.shape==Shape::Room||matches!(s.usage, "Men"|"Goods"|"Lock"|"Siding"|"Heading"|"Hoist"|"Escape")) { names.push((map(a.centre), s.usage.to_string())) }
            } }
        if !side&&scale>3. { for o in &p.openings { let r = o.normal.perp()*o.width/2.;
                sheet.line(map(o.at-r), map(o.at+r), match o.door { Door::Bricked => [164, 39, 30], Door::Steel|Door::Sealed => PEN, _ => PAPER }) } }
    }
    if side { for depth in (0..=320).step_by(40) { let y = 167.+depth as f64*1.18;
            sheet.text(v(10., y+5.), &format!("{} m", -depth), 16.);
            if depth==0 { sheet.line(v(70., y), v(1599., y), PEN) } } }
    for (p, s) in names { sheet.label(p, &s) }
    for y in (0..60).chain(h-48..h) { for x in 0..W { sheet.pixel(x as i32, y as i32, PAPER) } }
    let title = if side { "LONGITUDINAL PROJECTION" } else if single { "INSTITUTION" } else { "PLAN   /   +Z DOWN" };
    sheet.text(v(24., 39.), &format!("THE COMPLEX     /     {title}       ·       SEED {seed}       /       {size:.0} m"), 21.);
    let pos = centre.delta(Point::metres(V::ZERO));
    sheet.text(v(970., 37.), &format!("X {:.1}    Z {:.1}", pos.x, pos.y), 19.);
    let bar = 10f64.powf((size/5.).log10().floor());
    let x = 1565.-bar*scale;
    sheet.line(v(x, 36.), v(1565., 36.), PEN);
    sheet.text(v(x, 28.), &format!("{bar} m"), 16.);
    for (i, s) in ["Gallery", "Freight", "Drift", "Hoist", "Engines", "Water", "Magazine", "Barracks", "Passage"].into_iter().enumerate() {
        let a = v(32.+i as f64*174., h as f64-24.);
        sheet.poly(Rect { centre: a, axis: V::X, half: v(11., 7.) }.corners(), colour(s));
        sheet.text(a+v(20., 6.), s, 19.)
    }
    crate::trace::save(&get("out").unwrap_or("complex.png".into()), W as u32, h as u32, &sheet.rgb)
}

fn bounds(p:&Parcel)->(V,V) {
    let mut lo=V::splat(f64::INFINITY);
    let mut hi=-lo;
    for s in &p.spaces {for c in s.plan.corners(){lo=lo.min(c);hi=hi.max(c)}}
    ((lo+hi)*0.5,hi-lo)
}

fn comparison(seed:u32,centre:Point,out:&str) {
    let data=query(seed,Window{centre,half:V::splat(2650.),low:-310.,high:0.});
    let mut works:Vec<_>=data.iter().filter(|p|p.work.is_some()).collect();
    // Stratify by the brief, then use address hashes within each stratum.
    // No inspection coordinates or handpicked drawings.
    works.sort_by_key(|p|{
        let Owner::Site(k)=p.owner else {unreachable!()};
        salt(seed,k,304)
    });
    let h=1730;
    let mut page=Sheet{rgb:PAPER.repeat(W*h),h,font:FontRef::try_from_slice(include_bytes!("../../../assets/DejaVuSerifCondensed.ttf")).unwrap(),labels:vec![]};
    page.text(v(32.,46.),&format!("THE COMPLEX    /    TWELVE WORKS                                     SEED {seed}"),30.);
    page.text(v(32.,81.),"North up (+Z down). Each plan has its own scale. The shaft plans superimpose all landings.",20.);
    let mut count=[0;5];
    let mut selected=vec![];
    for &p in &works {
        let class=match p.work.unwrap().year {0..=1910=>0,1911..=1925=>1,1926..=1939=>2,1940..=1949=>3,_=>4};
        if count[class]<[2,2,3,3,2][class] {count[class]+=1;selected.push(p)}
    }
    for &p in &works {
        if selected.len()>=12{break}
        if !selected.iter().any(|a|a.owner==p.owner){selected.push(p)}
    }
    for (i,p) in selected.into_iter().enumerate() {
        let at=p.origin.delta(Point::metres(V::ZERO));
        let a=p.work.unwrap();
        let count=|name:&str|p.spaces.iter().filter(|s|s.usage==name).count();
        let raw=p.spaces.iter().filter(|s|s.lining=="Raw rock").count();
        let name=a.purpose;
        let (focus,span)=bounds(p);
        let size=span.max_element();
        let number=i+1;
        let chord=count("Chord");
        let blocks=count("Post");
        let vaults=p.spaces.iter().filter(|s|s.usage=="Barracks"&&s.vaulted).count();
        let ring=count("Bypass");
        let land=crate::scenes::desert::Desert(seed).ground(at);
        println!("{number:02}  {name:14}  x {:+8.2} z {:+8.2} | {}  rock {:.2} sand {:.2} | {:.0} m, {blocks} posts, {vaults} vaults, {ring} rings, {chord} chords, {raw} raw headings, {} spaces",at.x,at.y,a.year,land.rock,land.sand,size,p.spaces.len());
        if i>=12{continue}
        let origin=v((i%4) as f64*400.,110.+(i/4) as f64*535.);
        let scale=347./size;
        page.line(origin+v(20.,0.),origin+v(380.,0.),PEN);
        page.text(origin+v(24.,36.),&format!("{number:02}    {name}"),25.);
        page.text(origin+v(24.,65.),&format!("{}    /    {} rooms    /    {} ways",a.year,p.spaces.iter().filter(|s|s.shape==Shape::Room).count(),p.ways.len()),18.);
        let map=|q:V|origin+v(200.,263.)+(q-focus)*scale;
        for s in &p.spaces{
            page.poly(s.plan.corners().map(map),if s.lining=="Raw rock"{[167,143,113]}else{colour(s.usage)});
            if matches!(s.shape,Shape::Stair{..}) {
                page.poly(Rect{half:V::splat(1.1),..s.plan}.corners().map(map),PAPER)
            }
        }
        for o in &p.openings {
            let d=o.normal.perp()*o.width*0.45;
            page.line(map(o.at-d),map(o.at+d),PAPER);
        }
        for e in &p.ends{
            let q=map(e.at);
            let c=match e.kind {End::Door=>[182,41,19],End::Intake=>[4,136,152],End::Spoil=>[140,95,50],_=>PEN};
            page.poly(Rect{centre:q,axis:V::X,half:V::splat(3.2)}.corners(),c);
        }
        let bar=10f64.powf((size/3.).log10().floor());
        let left=origin+v(25.,466.);
        page.line(left,left+V::X*bar*scale,PEN);
        page.text(left+v(0.,21.),&format!("{bar} m"),17.);
        page.text(left+v(148.,20.),&format!("X {:.0}   Z {:.0}",at.x,at.y),17.);
    }
    crate::trace::save(out,W as u32,h as u32,&page.rgb);
    if std::env::var_os("WALK_SURVEY").is_some(){walks(seed,&query(seed,Window{centre,half:V::splat(4000.),low:-310.,high:0.}),centre)}
}

// Depart a random receiving landing, pick a random exit and continue
// without revisiting a site. Count centreline metres up to the first
// destination, including the two hall aprons. Report minor stops separately.
fn walks(seed:u32,data:&[Parcel],centre:Point) {
    use std::collections::HashMap;
    let mut sites=HashMap::new();
    let mut edges:HashMap<Cell,Vec<(Cell,f64,Option<f64>)>>=HashMap::new();
    let mut starts=vec![];
    for p in data {
        match p.owner {
            Owner::Site(k)=>{
                sites.insert(k,p);
                if p.work.is_some() && p.origin.delta(centre).abs().max_element()<3050.{starts.push(k)}
            }
            Owner::Way(a,b)=>{
                let mut length=6.;
                let mut stop=None;
                let mouth=p.openings.iter().find(|o|o.pair[1].0==p.owner && o.pair[1].1>=256 && p.spaces.iter().any(|s|s.key==o.pair[1]&&s.usage=="Passage"));
                for s in p.spaces.iter().take_while(|s|s.key.1<256) {
                    if mouth.is_some_and(|o|o.pair[0]==s.key){stop=Some(length+s.plan.half.x)}
                    length+=(s.plan.half.x*2.).hypot(s.floor[1]-s.floor[0]);
                }
                length+=6.;
                edges.entry(a).or_default().push((b,length,stop));
                edges.entry(b).or_default().push((a,length,stop.map(|q|length-q)));
            }
        }
    }
    let mut rng=Rng::new(&[seed,712]);
    let mut times=vec![];
    let mut first=vec![];
    while !starts.is_empty() {
        if times.len()==200{break}
        let mut k=starts.swap_remove(rng.int(0,starts.len() as i32-1) as usize);
        let mut prev=None;
        let mut visited=std::collections::HashSet::new();
        let mut distance=0.;
        let mut nearest=0.;
        for _ in 0..100 {
            let Some(options)=edges.get(&k) else{break};
            visited.insert(k);
            let exits:Vec<_>=options.iter().copied().filter(|q|!visited.contains(&q.0)).collect();
            if exits.is_empty(){break}
            let (next,len,stop)=*rng.pick(&exits);
            let Some(dest)=sites.get(&next) else{break};
            if prev.is_none(){nearest=stop.unwrap_or(len)}
            distance+=stop.unwrap_or(len);
            if stop.is_some() || dest.work.is_some() || matches!(dest.spaces[0].usage,"Cavern"|"Chapel"|"Quarry"|"Pumps"|"Flood basin"|"Transfer") {
                times.push(distance/1.4);first.push(nearest/1.4);break
            }
            prev=Some(k);k=next
        }
    }
    for (label,mut v) in [("First junction or side work",first),("Destination beyond minor service rooms",times)]{
        assert_eq!(v.len(),200);
        v.sort_by(f64::total_cmp);
        let mut bins=[0;6];
        for t in &v{bins[[60.,120.,180.,300.,600.].partition_point(|b|t>=b)]+=1}
        println!("{label}, 200 random departures, 1.4 m/s. Seconds min {:.0} p50 {:.0} p90 {:.0} max {:.0}. Minutes <1 / 1-2 / 2-3 / 3-5 / 5-10 / 10+  {bins:?}",v[0],v[100],v[180],v[199]);
    }
}

// Text survey for tools/complex_atlas.py. All positions and edges come
// from the streaming generator. No room expansion or graphics device.
fn charters(seed:u32) {
 use super::basin::*;
 use crate::scenes::desert;
 use glam::I64Vec2 as C;
 for z in -4..=4 {for x in -4..=4 {
    let c=C::new(x,z);
    let q=survey(seed,c);
    println!("C {x} {z} {}",DUTIES[q.purpose]);
    for (a,b,l) in q.links{
        let p=q.nodes[a].at;let t=q.nodes[b].at;
        println!("T {:.1} {:.1} {:.1} {:.1} {l}",p.x,p.y,t.x,t.y);
    }
    for d in q.nodes.into_iter().filter(|d|d.levels!=0){
        let y=desert::Desert(seed).land(d.lip(),0.03125).h;
        println!("H {:.1} {:.1} {} {} {} {:.1} {}",d.at.x,d.at.y,d.duty,d.levels,d.entrance as u8,y,d.start);
        for i in -6..=4 {if d.active(i) && i!=0 {
            let g=deck(d,i);
            for e in g.edges{
                let a=g.pts[e.a]+d.at;
                let b=g.pts[e.b]+d.at;
                println!("L {:.1} {:.1} {:.1} {:.1} {} {:.1} {:.1} {} {}",a.x,a.y,b.x,b.y,g.floor,e.width,e.high,e.cut as u8,e.born);
            }
        }}
    }
 }}
 for n in 0..=500{
   let x=n as f64*10.-900.;
   let h=|p|desert::Desert(seed).land(p,0.125).h;
   println!("G {x} {} {}",h(glam::DVec2::new(x,1600.)),h(glam::DVec2::new(1600.,x)));
 }
}
