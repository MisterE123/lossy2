# Forms of the family `drip` (forms/src/drip.rs): what hangs from the roof and stands under the drip
24 and 25 Dec 2026. Numbers and causes from refs/speleothems/1_drip_and_flow.md (quoted as "file 1", with its own source numbers). Marks: [published] as in file 1, [measured] = read off the pixels of a photograph, [seen] = seen in the pictures named, [own estimate]. Pictures were looked at on Wikimedia Commons for study only; none was saved or shipped. Sizes read off pictures are guesses.

## Pictures looked at (commons.wikimedia.org/wiki/File:...; long titles shortened with ...)
- Tips and drops: Drop_of_crystals.jpg (Andrea massagli, CC BY-SA 4.0) · ComputerHotline - drop (by).jpg (Thomas Bresson, CC BY 2.0) · Stalactite drop.jpg (Herzi Pinki, CC BY-SA 3.0) · Stalactite-drop.jpg (Magister Mathematicae, CC BY-SA 3.0) · Lattice work of calcite rafts on ... straw drop.jpg (Garry K Smith, CC BY-SA 4.0)
- Straws: Travertine soda straw stalactites ... (Crystal Cave, Spring Valley, Wisconsin) 1 to 12 (James St. John, CC BY 2.0) · NARA 551361 (Bill Kuykendall, public domain) · Travertine stalactites in Great Onyx Cave (Flint Ridge, Mammoth Cave National Park, Kentucky, USA) 1 to 13 (James St. John, CC BY 2.0)
- Stalactites: Travertine dripstone (Shenandoah Caverns, Quicksburg, Virginia, USA) 1 to 17 (James St. John, CC BY 2.0) · Ngarua Caves stalactite above stalagmite, Ruakuri Cave popcorn stalactites (Pseudopanax, public domain) · Mammoth Cave stalactite slices 1 to 5, Coralloids & stalactites in Great Onyx (8313138967) (St. John, CC BY 2.0)
- Broken: Broken travertine stalactites (Crystal Onyx Cave, near Cave City, Kentucky, USA) 1 to 5 (St. John, CC BY 2.0) · Helictites and Stalactites Growing out of the Rim of a Broken Stalactite (Wing-Chi Poon, CC BY-SA 2.5)
- Stalagmites: Travertine stalagmites (Crystal Onyx Cave ...) 1 and 2, Travertine flowstone-covered stalagmites in Great Onyx Cave ... 3 (St. John, CC BY 2.0) · Choranche caves img 0940.jpg (Rama, CC BY-SA 2.0 fr) · Sophienhoehle 17 (Holger Uwe Schmitt, CC BY-SA 4.0) · Birthday Candle stalagmite (Paul Rowe, CC BY-SA 4.0)
- Columns: Shenandoah Caverns 12 · Travertine column Great Onyx 1 (St. John, CC BY 2.0)
- Palm trunks: Aven Armand 27042014 03, 04, 08 (Vassil, CC0) · Hures-la-Parade aven Armand (Pere Igor, CC BY-SA 4.0)

## What makes it real [seen]
1. The root of a stalactite is not a cone but a bundle of rounded runnels that come together on the way down; two thirds of the way down one body is left.
2. Ripples run across the runnels, not round the whole body: they end, fork, and fade where the water does not go.
3. The skin of a stalagmite is a pile of tongues that overlap like scales, each thin above and thick and round at its lower end, 1 to 4 cm wide, small ones on great ones.
4. Water of today covers only part of a body. Old, dull, darker stone looks out beside the pale wet way, with an edge.
5. Wide and narrow spells stand on one another: a ledge with a fringe of short points where a wide one stands on a narrow one, a long shoulder the other way round.
6. The living top or tip is pale and wet, the foot is darker and splashed with mud. The change is dragged down in streaks, never a level line.
7. Straws stand in crowds along the crack or in the wet places of the roof, not evenly; most are short, few are three times as long; some have thickened to small carrots; the roof between them has a thin knobby amber skin.
8. The tip is clear for one or two centimetres only, and what is seen in it is flat faces of one crystal in steps, under water that rounds them. The drop is dark with a bright point.
9. Popcorn comes in crowds with bare stone between them, on what stands out and on the side of the air; it has the stain of the body, and pale ends.
10. A break shows a white heart and unlike brown and pale rings; the new growth is much paler and much thinner than the stump.
11. Columns seldom stand alone: thinner ones have grown together with them. They are waisted, and run out wide into roof and floor.

## Colours [measured]
Middle of the light values, sRGB, white flash; quarter from the shadow side to quarter in the light.
| picture | dark | middle | light |
|---|---|---|---|
| Crystal Onyx 2 (white, wet) | 143,149,153 | 176,174,175 | 194,192,196 |
| the same, foot | 139,127,109 | 150,143,133 | 162,162,164 |
| Crystal Onyx 1 (group) | 112,101,93 | 171,154,137 | 202,191,187 |
| Great Onyx 3 (amber) | 114,75,39 | 198,150,93 | 242,198,135 |
| Great Onyx stalactites 7 | 154,131,89 | 188,164,116 | 240,217,169 |
| Shenandoah 1 (ribbed) | 133,82,47 | 191,131,83 | 212,163,109 |
| broken, dead (Crystal Onyx) | 98,94,93 | 149,142,132 | 192,182,170 |
From this the two scales in `stone()`, one grey and one amber, white to dark brown; each seep lies somewhere between them. The steps between the measured points are [own estimate].

## How the shape is made (no time is played)
Everything is written down at once; the past goes in as numbers. A stem = outline + coat, then the grid is filled once.
1. Outline of a stalactite: z = 3/4 r^(4/3) - r^(2/3) - ln(r)/3 [published, Short and others 2005, as reported in file 1 R5; the ln term is from memory of that work and was not looked up again]. Length and root set the unit. The young end is drawn in to the width of a straw, 5.1 mm [published].
2. Outline of a stalagmite: dz/dr = -tan(acos(Da (1 - r2))) [published, file 1 R4]. Da 0.30 to 0.55 cone, about 0.75 to 1.3 post, 1.7 to 2.6 flat top. Never under about 3 cm across [published].
3. Width of a stalagmite = 0.99 m / root of the seconds between drops [published, R3], with a spread of 1.38 [own estimate; the published scatter is large]. A drop is 0.1 mL [published], so seconds = 6 / (mL a minute).
4. Drops scatter with the height of fall: 3.75 cm after 25.6 m [published], to other heights with the power 0.8 [own estimate]. It flattens the top (Da).
5. Length of a stalactite 0.30 m (a / 120)^0.55, height of a stalagmite 7.5 widths (a / 80)^0.6, both with a spread of 1.35 to 1.6 and at most the room there is (stalactite 4 m, stalagmite 9 m, column 14 m) [own estimate, below the published median pace of 0.09 mm a year, because drips stop and move].
6. Shells on the coat, each on the last: spells (width, stain, hue; stronger with V), broad unevenness, runnels that join (the stronger takes the weaker), tongues in two sizes, ripples (8.2 to 8.8 mm apart; about 1 cm published), grain, today's film (0.6 mm, only where it runs).
7. Rings inside: 15 shells by share of the thickness, white in the heart [published order: clear core, unlike rings, pale rind, R10; thickness of each is dice].
8. Popcorn from drying (d over 0, w), knobs 2 to 5 mm [seen; own estimate].
9. Alive or dead: N against q. N more than 1.3 under q is dead: no film, no drop, no pale tip, chalk and dust on what looks up, open straw ends.
10. Clear tip: rhombs that all lie the same way, faces 44.6 degrees off the axis [published crystal form], cut by a rounded film.

## What a cause does
| cause | shows as |
|---|---|
| q (seep) | width of stalagmites (width of the drip law), longer stalactites, fewer clear tips |
| N (today) | wet, pale tip, drops, or dead and dusty |
| a (age) | length, height, waist and width of columns |
| h (roof) | flatter tops, most height, height of columns |
| w (draught) | lean of deflected stalactites, popcorn on the side of the air |
| d (dry) | popcorn |
| V (changing times) | wider swing of spells in width, stain and hue |
| j, p | number of straws on the crack, on the ceiling |
| x | more tips in a compound body, across as well as along |
| y (slope) | foot longer on one side |
| D, t, i, c | stain: how dark, how amber |

## Notes for the user of the bodies
- Column is given as Hold::Stand and runs up to the height h and 4 cm to 12 % of its width further, because one body cannot hold to both roof and floor. Ask for it with h = the true height of the roof at that place.
- The last drop on a tip is part of the body (clear water); `drops` says where new ones form and how often.
- Bodies are made to stand in one another: feet and roots run out wide and end 3 to 12 cm inside the rock.
- Palm trunk: plates of unlike reach at unlike heights (usual step 0.4 of the width), lobed rims that hang lower where they reach further, cut under [seen on the Aven Armand pictures; numbers own estimate; file 1 has bands 10 to 20 cm apart]. Good from 2 m; from 1 m the rims of the widest plates look frayed, because the cells are 3 to 4 mm.
- Tried with causes far out of the usual (seep 10^-3.2 to 10^0.6, age 3 to 1500, roof 0.4 to 30 m, floor to 40 degrees), 490 bodies: no crash after mending; one flaw left, the edge of the break on a very short broken stalactite is a little pitted.
