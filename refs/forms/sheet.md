# Forms of the family `sheet` (forms/src/sheet.rs): curtains, shields and flowing sheets
25 Dec 2026. Marks: [published] = as in refs/speleothems/1_drip_and_flow.md and its sources, [seen] = seen in the pictures named, [own estimate]. Pictures were looked at on Wikimedia Commons for study only; none was saved or shipped. Sizes read off pictures are guesses.

## Pictures looked at (commons.wikimedia.org/wiki/File:...; long titles shortened with ...)
- Curtains and bacon: Travertine drapery ("cave bacon") (Shenandoah Caverns, Quicksburg, Virginia, USA) 8, 18, 22 and draperies 5, 19 · Travertine draperies ("cave bacon") (Endless Caverns, Virginia, USA) 2 · Travertine drapery (Luray Caverns, Luray, Virginia, USA) 1 · Travertine drapery (cave bacon) (Crystal Onyx Cave ...) 2 (all James St. John, CC BY 2.0) · Cave Bacon (9940479845).jpg (CC BY 2.0) · Saracen's Tent, Luray Caverns.jpg (CC BY 3.0) · Remouchamps Sintervorhänge Detail.jpg, Sintersaum Remouchamps.jpg (CC BY-SA 4.0) · Stalactite curtain in the Excentriques-Cave in the Hönnetal.jpg (CC BY-SA 3.0) · Draperie Thouzon.JPG (public domain) · Cave Drapery.jpg (CC BY 4.0)
- Shields: Travertine shield (Endless Caverns, Virginia, USA) 4, 13, 19 · Travertine shield (Shenandoah Caverns ...) 4 (CC BY 2.0)
- Flowstone and falls: Flowstone (Onyx Cave, west of Cave City, Kentucky, USA) 2 · Flowstone (Onyx Cave, Cave City ...) 2 · Travertine flowstone (Frozen Niagara, Mammoth Cave ...) 1, 3 · Travertine flowstone (Crystal Onyx Cave ...) 1, 4 · Flowstone (Butterscotch Falls, Mammoth Dome ...) 1 (all CC BY 2.0) · Flowstone on cave wall of Ruakuri Cave.jpg (public domain)

## What makes them real
1. The bands of a curtain run level with its lower edge, not with the floor: each is an old edge [seen].
2. The root is a narrow ribbon along a sloping line in the roof; the sheet hangs from it, lowest where the line is lowest [seen].
3. Fine ribs 3 to 5 mm apart follow the edge [seen]; the edge itself has small teeth, often white [seen].
4. A sheet is 5 to 10 mm thick and lets light through; folds grow deeper downwards [seen, thickness published].
5. A shield is a thick disc with a crack in its rim. Broad gently curved outline, top bare, dusty, knobby; below it close folds 2 to 5 cm apart [seen].
6. Flowstone comes down in tongues; each ends in a rounded lip with parallel flutes 3 to 6 cm apart under it [seen].
7. Warts of 1 to 2 cm in patches, never everywhere [seen].
8. Stain runs down in broad streaks and in thin threads; wet threads shine, dry stone beside them is dull [seen].
9. Old water reached further than today's, so the border is a film through which the rock is seen, and no rim [seen].
10. It takes over: whole walls and floors, not a patch [seen, and asked for by the player].

## How it is made (nothing is simulated in time)
- Curtain: eleven old lower edges, each a formula on the one before. A strip of the sheet belongs to the time between two of them, so bands, fine ribs and thickness are read off between the edges. Thickness 4 to 10 mm, folds 4 to 12 cm, wave deeper with age and flow [own estimate].
- Shield: two plates on the plane of a crack, 1.2 to 2.2 cm thick each, 12 to 75 cm half width, tilt 8 to 62 degrees [own estimate]. Old rims are level lines of the way out. The crack is open 1 to 4 mm at the rim, bridged here and there, and shut further in. Parachute: the same with two to four curtains hung from the rim.
- Coat (`coat`): four spells of water, each with its own border and stain; two sizes of tongues with lips; flutes under the lips; warts, level ripples and threads. On slopes level steps. Thickness in 100 000 years: sheet 4.5 cm, fall 10 cm, pipes 7 cm, floor 3.5 cm [own estimate].
- Bodies are the coat laid over an uneven rock with steps; falls and pipes get a fringe of tips under every lip.

## `cover`: the coat for whole walls and rooms
`cover(name, p, n, down, &why, seed) -> (thickness along n in metres, colour sRGB 0 to 1, clearness, wetness)`. Names in `COVERS`.
- p in metres of the world. No memory, no neighbours, no seams; only world height is stretched, so it fits whichever way a wall turns.
- Clearness is how much of the rock shows through: 1 at the border, 0 from about 1 cm on. Mix the rock's own colour in by it. Then no mask is needed.
- Causes set only amounts, never the pattern, so they may change from place to place if they do so smoothly.
- Seep decides how much is covered. Half a wall at q = -0.55 (sheet), -0.35 (fall, pipes), -0.7 (floor); +0.5 covers nearly all, -0.5 leaves streaks [own estimate].
- Cost on one processor thread about 0.6 to 1 microsecond a sample. In a shader the two small loops over tongues are the dearest part; the smaller size of tongue can go first.
