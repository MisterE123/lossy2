//! Only the first arrival waits. Subsequent requests have one place in the
//! mailbox and can be replaced, never queued behind an old camera route.
use crate::far::*;
use glam::{DVec2,I64Vec2};
use std::{collections::BTreeMap,sync::{Arc,Mutex,mpsc::{self,Receiver,SyncSender}}};

type Request=(WorldPos,usize);
struct Packet {
    anchor:WorldPos, first:usize, rows:Vec<(usize,Vec<Sample>)>,
    count:usize, bodies:Option<Vec<Body>>,
}
pub struct Stream {
    next:Arc<Mutex<Option<Request>>>, wake:SyncSender<()>, done:Receiver<Packet>,
    pub anchor:Option<WorldPos>, pub first:usize, pub bodies:Vec<Body>,
}
impl Stream {
    pub fn new<S:Surface>(place:S)->Self {
        let next=Arc::new(Mutex::new(None::<Request>));
        let (wake,rx)=mpsc::sync_channel(1);
        let (send,done)=mpsc::sync_channel(1);
        let inbox=next.clone();
        std::thread::spawn(move||{
            let mut map=Clipmap::new(place);
            let mut tiles:BTreeMap<(i64,i64),Vec<Body>>=BTreeMap::new();
            let mut last=None;
            let mut previous=LEVELS;
            while rx.recv().is_ok() {
                let Some((anchor,wanted))=inbox.lock().unwrap().take() else{continue};
                // Descend one level at a time after a fast flight.
                let first=if previous==LEVELS {wanted} else {wanted.max(previous.saturating_sub(1))};
                previous=first;
                let mut rows=vec![];
                let count=map.update(anchor,first,|i,q|rows.push((i,q.to_vec())));
                let eye=anchor.metres();
                let tile=(DVec2::new(eye.x,eye.z)/8.).floor().as_i64vec2();
                let key=(tile,first>=3);
                let mut bodies=None;
                if last!=Some(key) {
                    last=Some(key);
                    let mut v=vec![];
                    if first<3 {
                        tiles.retain(|&(x,z),_|(I64Vec2::new(x,z)-tile).abs().max_element()<=2);
                        for z in tile.y-2..=tile.y+2 { for x in tile.x-2..=tile.x+2 {
                            let patch=tiles.entry((x,z)).or_insert_with(||{
                                let mut b=vec![];
                                map.surface.scatter(I64Vec2::new(x,z).as_dvec2()*8.,&mut b);
                                b
                            });
                            v.extend_from_slice(patch);
                        }}
                    }
                    bodies=Some(v);
                }
                if send.send(Packet{anchor,first,rows,count,bodies}).is_err(){break}
            }
        });
        Self{next,wake,done,anchor:None,first:0,bodies:vec![]}
    }
    pub fn update(&mut self,eye:WorldPos,first:usize,initial_wait:bool,mut upload:impl FnMut(usize,&[Sample]))->usize {
        *self.next.lock().unwrap()=Some((eye,first));
        let _=self.wake.try_send(());
        let ready=if initial_wait && self.anchor.is_none(){Some(self.done.recv().expect("initial terrain"))}
                  else{self.done.try_recv().ok()};
        let Some(p)=ready else{return 0};
        for (i,row) in p.rows {upload(i,&row);}
        if let Some(v)=p.bodies {self.bodies=v;}
        self.anchor=Some(p.anchor);
        self.first=p.first;
        p.count
    }
    // Shrink the cut before a lagging window's seam gets near the eye.
    pub fn cut(&self,eye:WorldPos)->usize {
        let a=self.anchor.unwrap();
        let d=(eye.metres()-a.metres()).abs();
        let mut first=self.first;
        while first+1<LEVELS && d.x.max(d.z)>PITCH*(1<<first) as f64*18. {first+=1;}
        first
    }
}
