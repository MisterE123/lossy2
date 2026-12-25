//! Grown formations, one family to a file. The bench is src/main.rs; the game may use this as a library.
pub mod base; pub mod look;
#[cfg(feature = "drip")] pub mod drip; #[cfg(feature = "sheet")] pub mod sheet; #[cfg(feature = "pool")] pub mod pool; #[cfg(feature = "air")] pub mod air; #[cfg(feature = "cold")] pub mod cold; #[cfg(feature = "lava")] pub mod lava; #[cfg(feature = "under")] pub mod under; #[cfg(feature = "carved")] pub mod carved;
use base::*;
pub type Grow = fn(&str, &Why, u32) -> Option<Cast>;
pub fn families() -> Vec<(&'static str, &'static [&'static str], Grow)> { #[allow(unused_mut)] let mut v: Vec<(&'static str, &'static [&'static str], Grow)> = vec![];
    #[cfg(feature = "drip")] v.push(("drip", drip::NAMES, drip::grow)); #[cfg(feature = "sheet")] v.push(("sheet", sheet::NAMES, sheet::grow)); #[cfg(feature = "pool")] v.push(("pool", pool::NAMES, pool::grow)); #[cfg(feature = "air")] v.push(("air", air::NAMES, air::grow)); #[cfg(feature = "cold")] v.push(("cold", cold::NAMES, cold::grow)); #[cfg(feature = "lava")] v.push(("lava", lava::NAMES, lava::grow)); #[cfg(feature = "under")] v.push(("under", under::NAMES, under::grow)); #[cfg(feature = "carved")] v.push(("carved", carved::NAMES, carved::grow)); v }
