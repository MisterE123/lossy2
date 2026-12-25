# Forms of the family `lava` (forms/src/lava.rs): what molten rock leaves in a tube
25 Dec 2026. Numbers from refs/caves/lava_tubes.md ("file L", its letters name the sources: [T] Allred and Allred 1998, [K] same 1997, [V] caves.org virtual tube, [U2], [U3] USGS). Marks: [published] as there, [own estimate], [seen] in the pictures named here. Pictures were looked at only, for study; nothing was saved or shipped.

## Pictures looked at (commons.wikimedia.org/wiki/File:...)
- Teeth and drips: Lava_Stalactites_in_Maui.jpg, Shark_tooth_stalactites.jpg, Dripstone_in_Skull_Cave_in_Lava_Beds_NM-750px.jpg, Tubular_lava_stalactites.jpg (licences not noted: looked at only) · "Lava stalactites form when lava is still flowing ....jpg" (National Park Service) · "ETH-BIB-Friedlaender-Kilanea, Lavastalaktiten" (licence not noted)
- Runs and linings: A115,_Lava_Beds_National_Monument,_..._Hopkins_Chocolate_Lava_Tube_Cave,_2004.jpg Free Art License (Brian W. Schaller) · A114, same series, Golden Dome · Manjanggul_caves_37.jpg and _32.jpg CC BY-SA 4.0 (AhmadElq) · Valentine_Cave.JPG CC BY-SA 2.5 (Dave Bunnell) · "Lava tube (Bonito Lava Flow ...)" CC BY 2.0 (James St. John)
- Floors: Ropy_pahoehoe.jpg public domain (USGS) · Pahoehoe_lava_(Blue_Dragon_Flow ...)_3, 9, 10, 12.jpg and Pahoehoe_basalt_lava_(North_Crater_Flow)_2.jpg CC BY 2.0 (James St. John) · Lava_flow_Mt_CameroonMS_3575.jpg CC BY-SA 2.5 · "ʻAʻā Lava, Thomas A. Jaggar Museum" CC BY-SA 2.0
- caves.org virtual lava tube, pages tubular_stal, dripstal, linings 1 to 3, pahoehoe, dendritic_pahoehoe, flow_lines, gutters, cauliflower (Dave Bunnell, all rights reserved: looked at, nothing taken)

## What makes it lava and not dripstone [seen]
1. No growth rings, no wet white, no straws in rows: a thin glaze over dull rock, drawn out while it was soft.
2. Teeth are broad and flat at the root, sit on ridges, and all lean one way; hundreds to a square metre.
3. The ridges join like the twigs of a tree, always downward.
4. Runs are threads 3 to 20 mm wide, each with its own length; most end in a bead, some ran out to a point; no two begin at one height.
5. The skin has small blisters, 3 to 10 mm, in crowds and not everywhere; some have burst.
6. Linings are shells: where one fell you see its broken edge, then the next one, then rough brown rock. The edge is torn in arcs.
7. Flow lines are dead level, in packets, and run on through everything; runs hang down from them.
8. Tubes are thin and nearly even in width, crooked like worms, with knots; below them a heap of drops stuck together like grapes.
9. Ropes are bowed folds pressed against the front of a tongue, of unequal thickness, some ridden over; tongues lie over tongues.
10. Colour is grey to brown with a dull silver gleam, red where air came in; never one even tone.

## How the shapes are made
Direct: no flow is played. The past goes in as generations: linings over linings, packets of lines from each lower stand of the melt, runs that began at one of those stands.
| Form | How it is built | Numbers |
|---|---|---|
| Shark-tooth | ridges across the roof, teeth on them, leaning with the stream; longer after more linings | 1 to 10 cm [published T, V]; over 100 to the square metre [file L] |
| Dripstone wall | three sizes of runs that join downward over a swelling wall, more under each stand | runs 4 to 40 mm wide, to 0.7 m [own estimate] |
| Runners | the same, finer, some with a sunk channel | to 20 mm wide, 5 mm deep, 1 m long [published T] |
| Peeling lining | 2 to 4 shells, each with its own torn edge, the free lip curled; rough rock behind | 0.5 to 25 cm thick [file L]; here 8 to 28 mm |
| Floor | ropes, froth crust or clinker by y (flow speed), W (width of the passage) and seed; the body gets a second tearing in three directions where it is clinker | ropes 1 to 5 cm, tongues 0.3 to 1.5 m, knobs 3 to 15 cm [published V] |
| Flow lines | packets of 3 to 10 level ribs, one of them toothed, runs hanging from them | ribs 1 to 3 cm apart [seen, own estimate]; more linings (F), closer stands |
| Tubular | crooked thin pipes in groups from a common root, forks, knots, side drips | 4 to 10 mm thick, mean 7, to 1 m and more [published T]; here to 0.6 m |
| Driblet spire | drops dropped on drops, larger from a higher roof, the last ones runnier | to 0.4 m [own estimate] |
| Splash | clots thrown from one point, longer away from it, the large ones drip | 4 to 28 mm [own estimate] |
| Coralloid | nets of ridges with a pulled, broken cone at each meeting, smooth glaze between | net 13 mm, cones to 16 mm [own estimate] |

## Colours [measured in file L]
Silver-grey glaze (160,152,145), brown skin (108,99,86), weathered blue-grey (101,109,117), oxidised red (98,77,73) and (104,76,70), fresh rock under a lining (77,61,45). They are measured on lit photographs, so the paint in the code is darker: glaze (126,123,119) and (96,98,102), thick runs (58,54,52) to (74,55,44) [own estimate, set by eye against the pictures]. Glow is 0: nothing shines through basalt.

## Causes in the code
F (number of linings: longer teeth, more shells, closer flow lines, more runners), V (changing level: more runs on the dripstone wall, more broken lining), y (speed: ropes, then froth, then clinker; teeth lean more, splashes throw farther), W (wide passage: calm ropes), h (roof height: larger spire drops, longer tubes), G (how much: tubes, spires, coralloid), o and w (air: redder glaze; w also makes the tubes shorter). The other causes change nothing here. Looked at in pictures: y on the floor, V and F on the dripstone wall and the lining; the others only run without faults.

## Coverings: `cover(name, p, n, down, &Why, seed)`
Dripstone wall, Runners, Lining, Flow lines, Lava floor, Shark-tooth, Coralloid: from the place alone, nothing stored, no seams. `down` must be ONE direction (the way of the stream) for a whole passage on floors and roofs. The stands of the melt are world heights, so flow lines, runs and the breaks in the lining agree along the passage, and a later flood line can use the same heights.
Teeth as a covering lean and overhang less than the bodies: a height over the rock cannot overhang.

## Left out
Lava bench, curb and gutter: `bench` is in the file but not in NAMES. It looked like a stack of towels, 0.8 s. Lava blades, lava roses, squeeze-ups: not made.
