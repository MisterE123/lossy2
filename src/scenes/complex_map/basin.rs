//! Permanent addresses stop at the shaft, never at an administrative boundary.
//! A survey does not instantiate a room, a railing or a cubic metre of rock.
use glam::{DVec2 as V,I64Vec2 as C,dvec2 as v};
use super::super::desert::Desert;
pub const PITCH:f64=3200.;
pub const MAIN:f64= -184.;
pub const STEP:f64=20.;
pub const N:i64=5;

pub fn mix(mut x:u64)->u64 {
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    x^(x>>31)
}
pub fn address(seed:u32,k:C)->u64 {mix(mix(k.x as u64)^mix((k.y as u64).wrapping_add(2433))^seed as u64)}
#[derive(Clone,Copy)] struct Draw(u64);
impl Draw {
    fn n(&mut self,n:usize)->usize{self.0=mix(self.0.wrapping_add(98881));(self.0%n as u64) as usize}
    fn f(&mut self)->f64{self.n(100000) as f64/100000.}
}
pub const DUTIES:[&str;8]=["Quarry","Assembly","Rail depot","Waterworks","Dispatch","Settlement","Ore field","Generation"];
#[derive(Clone,Copy,Debug)]
pub struct District{
    pub k:C,pub at:V,pub key:u64,pub duty:usize,pub start:u16,pub budget:usize,
    pub bearing:f64,pub water:f64,pub grade:f64,pub levels:u16,pub entrance:bool,
}
impl District {
    pub fn active(self,i:i32)->bool{i==0 || self.levels&(1<<(i+6))!=0}
    pub fn lip(self)->V{self.at+V::Y*35.4}
}
pub struct Charter {pub nodes:Vec<District>,pub links:Vec<(usize,usize,u16)>,pub purpose:usize,pub key:u64}
fn centre(seed:u32,k:C)->V{
    let mut r=Draw(address(seed,k));
    let d=v(r.f(),r.f())*2.-1.;
    (k.as_dvec2()+0.5)*640.+d*71.
}
pub fn site(seed:u32,k:C)->V{centre(seed,k)}
pub fn survey(seed:u32,county:C)->Charter{
    let key=address(seed^79355,county);
    let mut r=Draw(key);
    let mut nodes=vec![];
    let mut links=vec![];
    let base=county*N;
    let centre=centre(seed,base+C::splat(2));
    let substrate=Desert(seed).land(centre,8.);
    let capital=r.n(7)+2;
    let border=r.f();
    let market=r.n(8);
    let purpose=if substrate.salt>0.5 && r.n(2)==0 {3}
        else if substrate.cliff>0.22 {6}else if border>0.84 {4}else{market};
    let strike=r.f()*std::f64::consts::PI;
    // Titles to the same rail crossing are shared across the county line.
    // The east/west concession is continuous. Northbound shipments use
    // only the passes whose owners paid for the second bore.
    let port=|b:C| (address(seed^2359,b)%5) as i64;
    let pass=|b:C| address(seed^2791,b)%5<2;
    let mut paid=vec![C::new(0,port(county-C::X)),C::new(4,port(county))];
    if pass(county-C::Y){paid.push(C::new(port(county-C::Y),0))}
    if pass(county){paid.push(C::new(port(county),4))}
    let num=if r.n(21)==0 {3}else{5+capital+r.n(7)};
    let centreline=V::from_angle(strike);
    let mut lots=vec![];
    for z in 0..N {for x in 0..N{
        let a=C::new(x,z);
        let at=site(seed,base+a);
        let land=Desert(seed).land(at,4.);
        let d=at-centre;
        let seam=d.perp_dot(centreline).abs()/1100.;
        let score=match purpose{
            0|6=>seam-land.rock*0.42,
            1|2=>d.y.abs()/1300.+land.cliff,
            3|7=>land.h/180.-land.wash,
            4=> -land.h/180.+d.length()/2300.,
            _=>d.length()/1700.+land.sand*0.1
        };
        lots.push((score+r.f()*1.65,a,land));
    }}
    lots.sort_by(|a,b|a.0.total_cmp(&b.0));
    for (_,local,land) in lots{
        if nodes.len()>=num && !paid.contains(&local){continue}
        let k=base+local;
        let id=address(seed,k);
        let at=site(seed,k);
        let mut q=Draw(id);
        let cost=capital+q.n(4);
        let duty=if nodes.is_empty(){purpose}else if paid.contains(&local){2}
            else if q.n(5)<2{purpose}else if land.wash>0.75{3}else{q.n(8)};
        let start=1846+q.n(96) as u16;
        let mut levels=1<<6;
        let shift=if matches!(duty,0|6){-3}else{2};
        for _ in 0..cost+2{
            let step=(q.n(9) as i32-4+shift).clamp(-6,4);
            levels|=1<<(step+6);
        }
        if nodes.is_empty(){levels=2047}
        let bearing=if duty==6 || duty==0 {strike+0.24*q.f()}else if duty==2 {0.}
            else{(q.n(12) as f64)*std::f64::consts::PI/12.};
        nodes.push(District{k,at,key:id,duty,start,budget:cost,bearing,levels,
            entrance:nodes.is_empty()||q.n(4)==0,water:(land.wash+land.salt+q.f()*0.61).min(1.),
            grade:(land.rock+0.23+q.f()*0.6).min(1.)});
    }
    // Build to users, in order of the cheapest next connection. An already
    // sunk shaft is cheaper than a parallel main. Reject crossing chords.
    let mut tree=vec![0usize];
    let mut built=vec![false;nodes.len()]; built[0]=true;
    let mut possible=vec![];
    for i in 0..nodes.len(){for j in 0..i{
        let d=nodes[j].at-nodes[i].at;
        if nodes.iter().any(|c|{
            let t=(c.at-nodes[i].at).dot(d)/d.length_squared();
            t>0.01&&t<0.99&&(nodes[i].at+d*t).distance(c.at)<237.
        }) {continue}
        let cost=d.length()*(1.+0.34*r.f()+0.32*centreline.perp_dot(d.normalize()).abs());
        possible.push((i,j,cost));
    }}
    possible.sort_by(|a,b|a.2.total_cmp(&b.2));
    let clear=|i:usize,j:usize,edges:&[(usize,usize,u16)]|{
        let a=nodes[i].at;let b=nodes[j].at;
        edges.iter().all(|&(s,t,_)|{
            if (s==i&&t==j)||(s==j&&t==i){return false}
            let c=nodes[s].at;let d=nodes[t].at;
            if [i,j].contains(&s)||[i,j].contains(&t){
                let (x,y)=if s==i||s==j{(c,d)}else{(d,c)};
                return (a+b-2.*x).normalize().dot((y-x).normalize())<0.88
            }
            let side=|a:V,b:V,c:V|(b-a).perp_dot(c-a);
            side(a,b,c)*side(a,b,d)>=0. || side(c,d,a)*side(c,d,b)>=0.
        })
    };
    while tree.len()<nodes.len(){
        let Some(&(i,j,_))=possible.iter().find(|&&(i,j,_)|built[i]!=built[j]&&clear(i,j,&links))
            .or_else(||possible.iter().find(|&&(i,j,_)|built[i]!=built[j])) else{break};
        let (u,v)=if built[i]{(i,j)}else{(j,i)};
        links.push((u,v,1));tree.push(v);built[v]=true;
    }
    let mut demand:Vec<_>=nodes.iter().map(|a|match a.duty{0|1|2|6|7=>4,3=>2,_=>1}).collect();
    for (u,v,load) in links.iter_mut().rev(){*load=demand[*v];demand[*u]+=*load}
    for (i,j,cost) in possible{
        if cost<1460. && r.n(12)<capital && clear(i,j,&links){
            links.push((i,j,if nodes[i].duty==2||nodes[j].duty==2 {7}else{2}));
        }
    }
    // Each cross-border title has exactly one owner.
    let own=nodes.len();
    for (axis,gate) in [(C::X,C::new(4,port(county))),(C::Y,C::new(port(county),4))]{
        if axis==C::Y && !pass(county){continue}
        let i=nodes[..own].iter().position(|d|d.k==base+gate).unwrap();
        let k=nodes[i].k+axis;
        links.push((i,nodes.len(),12));
        nodes.push(District{k,at:site(seed,k),levels:0,entrance:false,key:address(seed,k),..nodes[i]});
    }
    Charter{nodes,links,purpose,key}
}


// A deck is specified by its load-bearing islands and the ways through
// them. A member's end numbers are also the permanent portal owners.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Cut { Street, Vault, Pillars, Extraction, Rail, Engine, Canal, Road }
#[derive(Clone,Copy)]
pub struct Link {pub a:usize,pub b:usize,pub cut:Cut,pub width:f64,pub high:f64,pub born:u16}
pub struct Deck {pub pts:Vec<V>,pub edges:Vec<Link>,pub style:usize,pub floor:f64,pub year:u16}
impl Deck {
    fn point(&mut self,p:V)->usize{self.pts.push(p);self.pts.len()-1}
    fn join(&mut self,a:usize,b:usize,cut:Cut,w:f64,h:f64,year:u16){
        if a!=b { self.edges.push(Link{a,b,cut,width:w,high:h,born:year}) }
    }
}
pub fn deck(d:District,i:i32)->Deck {
    use Cut::*;
    let mut r=Draw(mix(d.key^mix((i+19) as u64)));
    let style=if r.n(5)==0 {r.n(8)}else{d.duty};
    let year=d.start+((i.abs()*7) as u16+r.n(20) as u16).min(1964-d.start);
    let mut g=Deck{pts:vec![V::ZERO],edges:vec![],style,floor:MAIN+i as f64*STEP,year};
    if i==0{return g}
    let angle=d.bearing+if r.n(2)==0 {std::f64::consts::FRAC_PI_2}else{0.};
    let u=V::from_angle(angle);
    let v=u.perp();
    let later=(year+22+r.n(28) as u16).min(1974);
    let reach=118.+d.budget as f64*3.5+r.f()*20.;
    let large=if i==4 {28.}else{13.};
    let n=2+r.n(3);
    match style{
        1|7=>{
            // Bridge cranes impose a clear span. Delivery and return
            // tracks join at the two marshalling yards outside the bays.
            let count=n+1;let spacing=48.+r.f()*11.;
            let middle=count/2;
            let mut prev=None;
            let mut feed=0;
            for j in 0..count {
                let s=spacing*(j as i32-middle as i32) as f64;
                let a=g.point(v*s-u*reach);
                let b=g.point(v*s+u*reach);
                let width=if style==7{30.+r.f()*10.}else{16.+r.f()*11.};
                let use_=if style==7 {Engine}else{Vault};
                if j==middle {
                    for t in [a,b] {g.join(0,t,Road,7.,5.,year)}
                    feed=a;
                }else{
                    g.join(a,b,use_,width,large,if j<middle {year}else{later});
                }
                if let Some((l,h))=prev{
                    g.join(l,a,Street,4.6,4.,year);
                    if j==middle || j==middle+1 || r.n(5)>0 {g.join(h,b,Road,6.,4.4,later)}
                }
                prev=Some((a,b));
            }
            let q=g.point(g.pts[feed]-u*42.);
            g.join(feed,q,Street,3.,3.,later);
        }
        2|4=>{
            // A circuit closes around the magazine or protected command
            // island. Later cut-throughs make unequal arcs and inner yards.
            let count=6+r.n(5);
            let eccentric=0.59+r.f()*0.4;
            let rings=if d.budget>=5 && r.n(3)!=0 {2}else{1};
            for ring in 0..rings {
                let radius=if ring+1==rings{reach}else{reach*0.49};
                let start=g.pts.len();
                let shift=r.n(count);
                for j in 0..count {
                    let t=j as f64*std::f64::consts::TAU/count as f64;
                    let p=(u*t.cos()+v*t.sin()*eccentric)*radius;
                    let b=g.point(p);
                    if (j+shift)%3==0 || j==0 {
                        let a=if ring==0{0}else{b-count};
                        g.join(a,b,Street,3.6,3.4,year);
                    }
                }
                for j in 0..count {
                    let a=start+j;
                    let b=start+(j+1)%count;
                    if style==4 && j==shift {continue}
                    let rail=style==2 && ring+1==rings;
                    g.join(a,b,if rail {Rail}else{Street},if rail{6.6}else{3.1},4.5,later);
                }
            }
        }
        6=>{
            // Follow a dipping vein. The lower levels peel away from
            // the fault into shorter crosscuts at the joints.
            for side in [-1.,1.]{
                let mut a=0;
                let mut shear=0.;
                for j in 1..=n {
                    shear+=(r.f()-0.5)*29.;
                    let p=u*(side*reach*j as f64/n as f64)+v*shear;
                    let b=g.point(p);
                    g.join(a,b,Extraction,4.3,3.7,year);
                    if j<n || r.n(2)>0 {
                        let ray=(v*(if j%2==0 {1.}else{-1.})+u*(r.f()-0.5)*0.35).normalize();
                        let f=g.point(p+ray*(59.+r.f()*64.));
                        g.join(b,f,Extraction,3.2,3.1,later);
                        if r.n(2)==0 {
                            let c=g.point(g.pts[f]+ray*55.+u*side*14.);
                            g.join(f,c,Extraction,3.1,3.,later);
                        }
                    }
                    a=b;
                }
            }
        }
        3=>{
            // A row of intake culverts feeds separate settling cells.
            let mut a=0;
            let side=if r.n(2)==0 {1.}else{-1.};
            let span=reach/(n as f64);
            for j in 0..n {
                let p=v*(side*(j+1) as f64*span);
                let b=g.point(p);
                g.join(a,b,Canal,5.4,4.,year);
                for s in [-1.,1.] {
                    if s<0. && j>0 && r.n(4)==0 {continue}
                    let end=g.point(p+u*s*reach*(0.64+r.f()*0.41));
                    g.join(b,end,Pillars,(span-12.).min(46.),large,if s>0.{year}else{later});
                }
                a=b;
            }
            let f=g.point(-v*side*87.);
            g.join(0,f,Street,3.2,3.,later);
        }
        _=>{
            // Quarry galleries retain pillars. Streets extend unevenly to
            // the property line. A second owner's crossways stitch blocks.
            let nx=if style==0 {2+r.n(2)}else{2};
            let nz=1+r.n(3);
            let mut last=vec![];
            for z in -(nz as i32)..=nz as i32 {
                let mut row=vec![];
                let setback=if style==0 {0}else{r.n(2) as i32};
                let limit=nx as i32-if z==0{0}else{setback};
                for x in -limit..=limit{
                    let p=u*(x as f64*reach/nx as f64)+v*(z as f64*reach/nz as f64);
                    let id=if z==0 && x==0{0}else{g.point(p)};
                    if let Some(&left)=row.last(){
                        let use_=if style==0 {Pillars}else if z==0 {Road}else{Street};
                        g.join(left,id,use_,if style==0{12.+8.*d.grade}else if z==0{7.}else{3.7},if style==0{7.8}else{4.4},year);
                    }
                    if !last.is_empty() && x.abs()<=last.len() as i32/2 && (x==0 || r.n(6)<if style==0{4}else{2}){
                        let a=last[(x+last.len() as i32/2) as usize];
                        g.join(a,id,if style==0{Extraction}else{Street},4.5,4.,later);
                    }
                    row.push(id);
                }
                last=row;
            }
        }
    }
    g
}

