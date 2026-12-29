//! Append a row to any family. The slug is the public --view name.
//! References point to the entry of the same name in the indicated note.
//! Empty fields are deliberate. No scan is known to have taught these pieces.
use super::*;
use Room::*;
use Piece::*;
use Hold::*;
use loans::Section::*;

const DRIP: &str = "refs/speleothems/1_drip_and_flow.md";
const AIR: &str = "refs/speleothems/3_air_and_minerals.md";
const CUT: &str = "refs/speleothems/4_other_caves_and_carved.md";
const GREEN: &str = "docs/FERNS.md";
const SKY: &str = "docs/DAYLIGHT.md";

#[derive(Clone, Copy)]
pub(super) struct Entry {
    pub slug: &'static str, pub name: &'static str, pub room: Room, pub piece: Piece,
    pub note: &'static str, pub made: &'static str, pub fact: &'static str,
    pub measure: &'static str, pub capture: &'static str,
}
const fn item(slug: &'static str, name: &'static str, room: Room, piece: Piece, note: &'static str, made: &'static str, fact: &'static str, measure: &'static str) -> Entry {
    Entry { slug, name, room, piece, note, made, fact, measure, capture: "" }
}

// A form's name is also its library key. The view aims this far
// beyond the rooting plane, in metres. Causes follow caverns_forms.txt.
#[rustfmt::skip]
pub(super) const LIST: &[Entry] = &[
    item("carrot", "Carrot stalactite", Formations, Form(Hang, 0.16, "q=-1.3 a=115"), DRIP, "Water spills over a straw and runs down its sides.", "A blocked tube can start the taper.", ""),
    item("soda-straw", "Soda straw", Formations, Form(Hang, 0.06, "q=-2.4 a=120"), DRIP, "Each drop leaves a ring of calcite at its rim.", "The hanging drop sets the width of the tube.", "About 5 mm wide. One at Mulu reached 9.13 m."),
    item("ribbed", "Ribbed stalactite", Formations, Form(Hang, 0.17, "q=-0.85 j=0.7 a=80"), DRIP, "A moving film builds ripples around the stone.", "The ripples creep upwards.", "Crests can be 5 to 10 mm apart."),
    item("thick-rooted", "Thick-rooted stalactite", Formations, Form(Hang, 0.19, "q=-1.8 a=180"), DRIP, "A slow seep leaves most of its lime near the roof.", "A faster flow can make a slimmer stone.", ""),
    item("deflected", "Deflected stalactite", Formations, Form(Hang, 0.09, "q=-1.8 w=0.53"), DRIP, "A draught can push the drop to one side.", "In Wales a whole group bent along the passage.", ""),
    item("compound", "Compound stalactite", Formations, Form(Hang, 0.14, "q=-1.4 x=0.8 a=95"), DRIP, "Several close drips grow into one body.", "A strong feeder can starve its neighbours.", ""),
    item("regrown", "Broken and regrown stalactite", Formations, Form(Hang, 0.14, "q=-1.7 Z=0.25 a=115"), DRIP, "A returning drip starts a straw on the broken end.", "The new tube may start at the rim.", "At Lehman many grew under 25 mm in a century."),
    item("columnar", "Columnar stalagmite", Formations, Form(Stand, 0.135, "q=-1.4 a=60"), DRIP, "A steady drip hits the same spot for centuries.", "Very different widths share one outline.", "Examples range from 5 cm to 20 m across."),
    item("conical", "Conical stalagmite", Formations, Form(Stand, 0.12, "q=-0.9 a=45 h=3"), DRIP, "Drops from a low roof land close together.", "A dwindling drip can also leave a cone.", ""),
    item("flat-topped", "Flat-topped stalagmite", Formations, Form(Stand, 0.14, "q=-1.4 a=60 h=12"), DRIP, "Drops scatter as they fall from a high roof.", "At Postojna short ones tend to be flatter.", "One 13 cm across had a flat top of 6 cm."),
    item("splash-cup", "Splash cup", Formations, Form(Stand, 0.125, "q=-1.05 a=65 h=16"), DRIP, "A hard splash throws lime out towards the rim.", "The centre stays hollow.", "At Orgnac the drops fall 25 m."),
    item("bent-axis", "Bent-axis stalagmite", Formations, Form(Stand, 0.14, "q=-1.32 a=70 y=6 c=0.51"), DRIP, "The drip shifts and growth follows it.", "The layers can stay level through the bend.", ""),
    item("drapery", "Drapery", Formations, Form(Hang, 0.13, "q=-1.3 j=0.48 a=95"), DRIP, "A thread of water runs along a sloping roof.", "Its own rim guides the next thread.", ""),
    item("bacon", "Bacon", Formations, Form(Hang, 0.1, "q=-1.2 j=0.45 V=0.8 a=100"), DRIP, "Changes in the water leave stripes in a curtain.", "Iron can colour a band.", "A ribbon at Jewel Cave is about 6 m long."),
    item("worm", "Vermiform helictite", Formations, Form(Wall, 0.03, "q=-3 p=0.8"), AIR, "A narrow canal carries water to the tip.", "The bead never grows heavy enough to fall.", "Often less than 6 mm thick."),
    item("thread", "Filiform helictite", Formations, Form(Hang, 0.022, "q=-3.5 w=0.01 p=0.9"), AIR, "Water seeps through the finest pores.", "Even a slight draught can dry the thread.", ""),
    item("beaded", "Beaded helictite", Formations, Form(Wall, 0.025, "q=-3 m=1.4 V=0.6 d=0.13"), AIR, "The water dries in pulses around the stem.", "Aragonite beads grow on a calcite stem.", ""),
    item("coral", "Air-stalk coral", Formations, Form(Wall, 0.035, "q=-3.1 d=0.18 w=0.06"), AIR, "Only the tips get enough water to grow.", "The branches divide without touching.", ""),
    item("tray", "Tray", Formations, Form(Wall, 0.05, "q=-2.9 d=0.55 w=0.4"), AIR, "Popcorn grows upwards and sideways.", "Its lower face can be level.", ""),
    item("frostwork", "Needle frostwork", Formations, Form(Wall, 0.05, "q=-3 d=0.4 m=1.5 w=0.18"), AIR, "A thin film dries over mineral needles.", "The needles can grow on cave popcorn.", ""),
    item("quill", "Quill anthodite", Formations, Form(Hang, 0.026, "q=-3.1 m=1.7 w=0.01 W=2"), AIR, "Water rich in magnesium dries slowly.", "Some aragonite quills have turned to calcite.", ""),
    item("flower", "Gypsum flower", Formations, Form(Wall, 0.03, "g=0.8 q=-3.4 d=0.5 p=0.8"), AIR, "One side grows faster and the fibres curl.", "The petals grow from the root.", ""),
    item("blister", "Gypsum blister", Formations, Form(Wall, 0.02, "g=0.8 q=-3.6 d=0.6 V=0.6"), AIR, "Uneven growth buckles the crust.", "The bulge is hollow.", ""),
    item("hair", "Gypsum hair", Formations, Form(Hang, 0.04, "g=0.75 q=-3.3 d=0.48 w=0.01"), AIR, "Crystal fibres emerge from very fine pores.", "Each hair is a single crystal.", "About 5 cm is common at Carlsbad."),

    item("flowstone", "Flowstone sheet", Coverings, Coat("Flowstone sheet"), DRIP, "A film loses carbon dioxide and leaves calcite.", "The coat rounds the rock as it thickens.", ""),
    item("scallops", "Scallops", Coverings, Coat("Scallops"), CUT, "Water swirls back and eats into the wall.", "The hollows overlap like scales.", ""),
    item("popcorn", "Evaporative popcorn", Coverings, Coat("Evaporative popcorn"), AIR, "Water creeps onto bumps and dries there.", "Each layer is thicker on the bumps.", ""),
    item("gypsum", "Gypsum crust", Coverings, Coat("Gypsum crust"), AIR, "A seep dries at the rock face.", "The crust can peel away in sheets.", "Some tablets reach 5 cm."),
    item("moonmilk", "Calcite moonmilk", Coverings, Coat("Calcite moonmilk"), AIR, "Fine calcite needles gather on cool wet walls.", "Up to 95 percent may be water.", "Needles 1 to 2 micrometres thick."),
    item("chert", "Chert ledges", Coverings, Coat("Petromorph"), CUT, "Limestone dissolves faster than chert.", "Shells can stand out in the same way.", ""),
    item("spongework", "Spongework", Coverings, Coat("Spongework"), CUT, "Water widens pores in all directions.", "Small holes open into larger ones.", ""),
    item("boxwork", "Boxwork", Coverings, Coat("Boxwork"), AIR, "Rock dissolves between old calcite veins.", "The blades trace cracks in the vanished rock.", "Blades can reach 60 cm."),

    item("sand", "Sand", Grounds, Bed(Sand), CUT, "Loose grains fall from cracks in soft rock.", "One drip can hollow the top of a cone.", ""),
    item("mud", "Mud", Grounds, Bed(Mud), "", "", "", ""),
    item("cracked-mud", "Cracked mud", Grounds, Bed(Cracked), CUT, "A layer of mud shrinks as it dries.", "Later cracks stop at the first ones.", ""),
    item("cobbles", "Cobbles", Grounds, Bed(Cobbles), "", "", "", ""),
    item("breakdown", "Breakdown", Grounds, Bed(Breakdown), "", "", "", ""),
    item("litter", "Earth and litter", Grounds, Bed(Litter), GREEN, "Leaves settle on gentler slopes.", "They lodge behind the bases of fern stalks.", ""),

    item("wood-fern", "Wood fern", Plants, Plant(0), GREEN, "A crown takes root in damp soil under daylight.", "Older fronds collapse around the crown.", "Fronds 30 to 70 cm long."),
    item("bladder-fern", "Bladder fern", Plants, Plant(2), GREEN, "Fronds arch out of wet cracks and turn down.", "The lobes let light through.", "Fronds 20 to 50 cm long."),
    item("spleenwort", "Spleenwort", Plants, Plant(3), GREEN, "Short fronds spread over the rock face.", "The stalks are almost black.", "Usually 8 to 20 cm across."),
    item("moss", "Moss cushions", Plants, Plant(6), SKY, "Moss gathers where damp rock catches light.", "Rain is strongest below the rim.", ""),
    item("thallus", "Low lobes and film", Plants, Film, SKY, "Damp patches form along narrow seep lines.", "", ""),

    item("glacier", "Glacier ice", Ice, Glacier, "docs/ICE.md", "Freezing at the bed traps grit and stones.", "Clear ice absorbs red light faster than blue.", "Clear lenses can be metres wide."),

    item("walkway", "Walkway", Show, Path(Walkway), "", "", "", ""),
    item("rail", "Rail", Show, Path(Rail), "", "", "", ""),
    item("lamp", "Path lamp", Show, Path(Lamp), "", "", "", ""),
    item("sign", "Direction arrow", Show, Arrow, "", "", "", ""),
];
