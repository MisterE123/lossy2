//! What a body wears and carries. An item is one line of data in ITEMS; the body's solver (figure.rs) never sees items, only their sum, the `Load`. Creative and survival, the panel and the finding of gear hang on this too (docs/PLAYER.md, chapter 7).
#![allow(dead_code)] // nobody in the game asks for it yet: step 1 of the plan does
/// never used twice: saved games name items by it
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct ItemId(pub u16);
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Slot { Head, Lamp, Under, Suit, Hands, Knees, Feet, Back, HandL, HandR }
/// the five places an effect can sit at: the order of every [f32; 5] here
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(usize)] pub enum Place { Head = 0, Chest = 1, Hips = 2, Arms = 3, Legs = 4 }
/// what an item does to the body that has it. All of it adds up, so nothing is a factor: 0 is always "no effect"
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Effects {
    /// how many cm it stands out from the body, on every side, at head, chest, hips, arms, legs
    pub bulk: [f32; 5],
    /// more area (m2) for the water to pull at
    pub drag: f32,
    /// added to the friction of soles, and of palms
    pub sole: f32, pub grip: f32,
    /// clo; kg of water it takes up; how easily it catches on sharp rock (0..1); how much it scrapes and knocks (0..1); share of a blow it takes; litres of air it holds
    pub warm: f32, pub soaks: f32, pub snag: f32, pub noise: f32, pub guard: f32, pub float: f32 }
pub const NOTHING: Effects = Effects { bulk: [0.0; 5], drag: 0.0, sole: 0.0, grip: 0.0, warm: 0.0, soaks: 0.0, snag: 0.0, noise: 0.0, guard: 0.0, float: 0.0 };
/// one way a lamp can shine: lumens, half its angle in degrees, share that spills round the beam, hours on one charge
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Beam { pub lumens: f32, pub half: f32, pub spill: f32, pub hours: f32 }
#[derive(Debug, PartialEq)] pub struct Lamp { pub modes: &'static [Beam], /// watt hours in the battery
    pub wh: f32 }
#[derive(Debug)] pub struct Item { pub id: ItemId, pub key: &'static str, pub slots: &'static [Slot], /// kg; the room it takes in a bag
    pub mass: f32, pub litres: f32, pub fx: Effects, pub light: Option<&'static Lamp>, /// litres it can hold itself
    pub holds: f32 }
/// Petzl's figures for the Duo S; angles from lumens and reach by the 0.25 lux rule
static HEADLAMP: Lamp = Lamp { modes: &[Beam { lumens: 80.0, half: 58.0, spill: 0.3, hours: 23.0 }, Beam { lumens: 330.0, half: 34.0, spill: 0.2, hours: 6.0 }, Beam { lumens: 450.0, half: 14.0, spill: 0.1, hours: 4.5 }], wh: 23.7 };
static TORCH: Lamp = Lamp { modes: &[Beam { lumens: 1600.0, half: 8.5, spill: 0.2, hours: 2.9 }, Beam { lumens: 150.0, half: 8.5, spill: 0.2, hours: 26.0 }], wh: 18.0 };
/// everything there is. A new thing is a new line, with an id nobody had before
pub static ITEMS: &[Item] = &[
    Item { id: ItemId(1), key: "helmet", slots: &[Slot::Head], mass: 0.40, litres: 6.0, fx: Effects { bulk: [3.0, 0.0, 0.0, 0.0, 0.0], noise: 0.5, guard: 0.8, float: 0.2, ..NOTHING }, light: None, holds: 0.0 },
    Item { id: ItemId(2), key: "headlamp", slots: &[Slot::Lamp], mass: 0.37, litres: 0.6, fx: NOTHING, light: Some(&HEADLAMP), holds: 0.0 },
    Item { id: ItemId(3), key: "torch", slots: &[Slot::HandR, Slot::HandL], mass: 0.17, litres: 0.2, fx: NOTHING, light: Some(&TORCH), holds: 0.0 },
    // what everybody has on from the first day: half a centimetre of cloth all round, and boots
    Item { id: ItemId(4), key: "suit", slots: &[Slot::Suit], mass: 1.60, litres: 5.0, fx: Effects { bulk: [0.0, 0.5, 0.5, 0.5, 0.5], drag: 0.012, warm: 1.0, soaks: 3.0, snag: 0.5, noise: 0.2, float: 2.0, ..NOTHING }, light: None, holds: 0.0 },
    // (their soles hold on rough limestone, 0.88 dry and 0.62 wet: with the 0.7 and 0.5 of smooth stone nobody without hands to help comes up a wet bank of 27 degrees)
    Item { id: ItemId(5), key: "boots", slots: &[Slot::Feet], mass: 1.40, litres: 7.0, fx: Effects { sole: 0.25, drag: 0.008, warm: 0.2, noise: 0.2, ..NOTHING }, light: None, holds: 0.0 },
];
pub fn item(id: ItemId) -> Option<&'static Item> { ITEMS.iter().find(|i| i.id == id) }
pub fn named(key: &str) -> Option<&'static Item> { ITEMS.iter().find(|i| i.key == key) }
/// one real thing somebody has: how worn (0 new, 1 gone), how wet (0..1), how full its battery is, which mode it shines in
#[derive(Clone, Debug, PartialEq)] pub struct Thing { pub id: ItemId, pub wear: f32, pub wet: f32, pub charge: f32, pub mode: u8 }
impl Thing { pub fn new(id: ItemId) -> Thing { Thing { id, wear: 0.0, wet: 0.0, charge: 1.0, mode: 0 } } }
#[derive(Clone, Default, Debug, PartialEq)] pub struct Kit { pub worn: Vec<(Slot, Thing)>, pub bag: Vec<Thing> }
impl Kit {
    /// a kit of these things, each worn in the first of its slots that is still empty
    pub fn of(keys: &[&str]) -> Kit { let mut k = Kit::default(); for n in keys { let i = named(n).unwrap_or_else(|| panic!("no item is called {n}")); k.wear(Thing::new(i.id)); } k }
    /// what one begins with
    pub fn clothed() -> Kit { Kit::of(&["suit", "boots"]) }
    /// put on; what was in its place comes back
    pub fn wear(&mut self, t: Thing) -> Option<Thing> {
        let i = item(t.id)?; let empty = i.slots.iter().find(|s| !self.worn.iter().any(|w| w.0 == **s)); let slot = *empty.or(i.slots.first())?;
        let old = self.worn.iter().position(|w| w.0 == slot).map(|k| self.worn.remove(k).1); self.worn.push((slot, t)); old }
    pub fn off(&mut self, s: Slot) -> Option<Thing> { self.worn.iter().position(|w| w.0 == s).map(|k| self.worn.remove(k).1) }
    pub fn load(&self) -> Load {
        let mut l = Load::default();
        for (slot, t) in &self.worn { let Some(i) = item(t.id) else { continue }; let at = match slot { Slot::Head | Slot::Lamp => Place::Head, Slot::Under | Slot::Suit | Slot::Back => Place::Chest, Slot::Hands | Slot::HandL | Slot::HandR => Place::Arms, Slot::Knees | Slot::Feet => Place::Legs };
            l.mass[at as usize] += i.mass + i.fx.soaks * t.wet; for k in 0..5 { l.bulk[k] += i.fx.bulk[k] * 0.01; }
            l.drag += i.fx.drag; l.sole += i.fx.sole; l.grip += i.fx.grip; l.float += i.fx.float; l.warm += i.fx.warm; l.noise += i.fx.noise; l.snag = l.snag.max(i.fx.snag); l.guard = 1.0 - (1.0 - l.guard) * (1.0 - i.fx.guard);
            if *slot == Slot::HandL { l.busy[0] = true; } if *slot == Slot::HandR { l.busy[1] = true; } }
        for t in &self.bag { if let Some(i) = item(t.id) { l.mass[Place::Chest as usize] += i.mass + i.fx.soaks * t.wet; } }
        l }
}
/// the sum of all that is worn and carried: the only thing the body's solver knows of gear. Metres, kg, litres; the five places as in `Place`
#[derive(Clone, Copy, Default, Debug, PartialEq)] pub struct Load { pub bulk: [f32; 5], pub mass: [f32; 5], pub drag: f32, pub sole: f32, pub grip: f32, pub snag: f32, pub float: f32, pub warm: f32, pub noise: f32, pub guard: f32, /// a hand that holds something neither leans nor carries (left, right)
    pub busy: [bool; 2] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn sums() {
        for (n, a) in ITEMS.iter().enumerate() { assert!(!a.slots.is_empty() && ITEMS[..n].iter().all(|b| a.id != b.id && a.key != b.key), "{} is there twice", a.key); }
        let mut k = Kit::clothed(); let bare = k.load(); assert!((bare.bulk[1] - 0.005).abs() < 1e-6); k.wear(Thing::new(named("helmet").unwrap().id)); let l = k.load(); assert!((l.bulk[0] - 0.03).abs() < 1e-6 && (l.mass[0] - 0.4).abs() < 1e-6);
        assert!(k.off(Slot::Head).is_some() && k.load() == bare); k.wear(Thing::new(ItemId(3))); assert_eq!(k.load().busy, [false, true]); assert!(k.wear(Thing::new(ItemId(4))).is_some(), "one suit at a time"); let dry = k.load().mass[1]; k.worn.iter_mut().for_each(|w| w.1.wet = 1.0); assert!(k.load().mass[1] - dry > 2.9); }
}
