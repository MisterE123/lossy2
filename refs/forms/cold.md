# Forms of the family `cold` (forms/src/cold.rs): ice and frost
25 Dec 2026. Numbers from refs/caves/ice_caves.md ("file I", its letters name the sources) and refs/speleothems/4_other_caves_and_carved.md. Marks: [published] as in those files, [own estimate], [seen] in the pictures named here. Pictures were looked at only, for study; nothing was saved or shipped. Sizes read off pictures are guesses unless a person stood in them.

## Pictures looked at (commons.wikimedia.org/wiki/File:...)
- Stalagmites: Ice_stalagmites_in_Uchimagi-do.jpg CC BY-SA 3.0 (Yasu) · "Ice stalagmites in a cave Askinskaia ... panoramio.jpg" CC BY 3.0 (Николай Максимович)
- Columns, floor, layers: Dobšinská_Ice_Cave,_37.jpg and _48.jpg CC BY-SA 3.0 (Głź) · Dobšinská_ľadová_jaskyňa_Ice_form_well.jpg CC BY-SA 4.0 (Margoz) · Werfen_Eisriesenwelt_Schichteis.jpg CC BY-SA 3.0 (Zairon) · Eisriesenwelt_Ice_Caves.jpg CC BY 2.0 · Исследователь.jpg CC BY 4.0 (Malanink)
- Icicles: Thomas_Bresson_-_Stalactite-3_(by).JPG CC BY 2.0 · Longyearbreen-Icicles.jpg CC BY-SA 4.0 (Bjørn Christian Tørrissen) · Frigid-ice-cave-rocks_-_Virginia_-_ForestWander.jpg CC BY-SA 3.0 us · Closeup_of_icicles_-_geograph_1161009 CC BY-SA 2.0 · Closeup_Icicles_along_the_Creek_(23612899893).jpg public domain (Glacier National Park)
- Hoarfrost: Eiskristalle_in_der_Eishöhle.JPG CC BY-SA 4.0 (Uwe und Lukas) · Hoar_crystals.JPG CC0 (Patrick Becker) · Hoar_crystals_(3217266655).jpg CC BY 2.0 (Ruth Hartnup)
- Glacier: Blue_ice_cave_in_Breidamerkurjokull_-_December_2022.jpg CC BY-SA 4.0 (Tetiana Stepanets) · Ice_Cave_Col14_247.jpg CC BY-SA 3.0 (Gillfoto)
- Cave ice in general: https://legacy.caves.org/virtual/virtcave/ice_formations/iceforms.html (Dave Bunnell, all rights reserved: looked at, nothing taken)
- NOT found as a picture: ice helictite. Built from the text of file 4 and from calcite helictites.

## What makes it ice and not pale stone [seen]
1. Smooth wet skin; the light goes in, the brightest thing is a small sharp gleam, not the body.
2. Clear at the rim, white in the middle: the water shut in last could not lose its air.
3. Bubbles in strings, 1 to 3 mm, upright; a few, never evenly strewn.
4. Stalagmites are clubs: a round clear dome, below it a milky band, a clear neck, and again; each swelling is one cold spell. Never a drip cup, never a sharp cone except where melting made one.
5. They stand in groups and fuse at the foot in a thin sheet that you see the wet rock through.
6. Columns are bundles of strands of unequal width that part and join, never one round shaft.
7. Floor ice is black-grey like deep water: you see what lies in it. White comes in patches, cracks as pale veils that go down into it.
8. Old ice has beds: thin dark or ochre lines, parallel, sagging together, in packets with empty ice between.
9. Glacier ice is hollowed over its whole face; every hollow meets the next in ONE sharp crest; blue only where the way through the ice is long.
10. Hoarfrost is crystal, not snow: six-sided plates with raised rims and stepped faces, hanging edge down, few great ones and many small.

## How the shapes are made
Direct: no freezing is played. Each form is a formula of place, seed and causes; the past goes in as a list of seasons.
| Form | How it is built | Numbers |
|---|---|---|
| Ice stalactite | width from the time the tip came by (fast at first, then slow); fattest under 3 to 6 threads of water; bent by the draught; seasons end in veils of bubbles; broken white core; ripples only with salt | ripple length 8 to 11 mm [published about 1 cm]; clear below about 15 % of the radius [own estimate] |
| Ice stalagmite | list of cold spells: each a swelling and a neck, clear or milky | 4 to 10 cm wide [own estimate, file I]; to about 0.5 m here |
| Ice column bundle | 5 to 18 strands, thickest first, some never reached the floor; foot slope with runs in it; film on the roof | 2 to 10 strands, foot 30 to 45 degrees [file I, own estimate there] |
| Hoarfrost plates | flat hexagons, rim ahead of the face, 3 to 5 shelves; great ones keep others away | 1 to 5 cm [own estimate: no measured figure found] |
| Hoarfrost feathers | rib with barbs at 60 degrees [textbook], barbs as long as neighbours let them; prisms; more against the wind | 1 to 5 cm |
| Floor ice | level sheet that ends in a thin rounded edge; stones, silt beds, cracks, bubbles in it | sheet 10 to 15 cm [published S]; bubbles to 5 mm, upright [published M] |
| Curtain | wall film + pipes side by side, great ones among small, they part and join | folds 5 to 20 cm [own estimate] |
| Ice layers | beds with own thickness and matter: dust, soot (rises with b and o), lime; V makes the years uneven; a scooped cut face; here and there a skin of refrozen melt | lime lines under 3 mm white, to 10 mm ochre [published M]; year 2.5 to 13 mm [published E, S], drawn 17 to 29 mm because the grid is 3.5 mm |
| Glacier wall | lower envelope of bowls, two ages over each other, longer down the wind; a few lines of grit | 5 to 100 cm, smaller where it flows faster [published rule R, scaled by eye] |

## Colours
Ice itself has none; it is told to the renderer as clearness. White of bubbles (234,238,238), milky (228,233,233), glacier teal only by depth, floor ice black-grey (40,45,45) [measured in file I, P1], dust (122,109,92) to (80,75,67) and soot (46,44,42) [own estimate].

## Causes in the code
t (how cold: milkier; above +4 degrees it is taken as -1.5, because the default cave is not cold), q (seep: number and girth), h (room height), w (wind: bent icicles, size of the scoops, slanting feathers, fewer plates), d (dry air: less frost), V (uneven years), b and o (soot lines), s and f (flowing water: small scoops), j (on a crack: more icicles and stalagmites, along it), u (depth of the floor ice). Looked at in pictures: t and q on icicles, d on plates, b and V on the layers; the others only run without faults.

## Coverings: `cover(name, p, n, down, &Why, seed)`
Hoarfrost plates, Floor ice, Ice layers, Scalloped glacier wall: from the place alone, noise and nearest cells, nothing stored, no seams. `down` must be ONE direction for a whole passage on floors and roofs. The beds of the ice layers and the grit in the glacier follow the height in the world, so they run on around a corner.
Hoarfrost as a covering is a relief: right from half a metre on; at the edge of the view real plates must be set as bodies.

## Left out
Ice helictite: `curl` is in the file and `grow` still answers to the name, but it is not in NAMES. From near it is a grey ringed pipe, and no photograph of a real one was found to correct it by. Thin stems that curl and jump, 1.5 to 4 mm thick, to 5 cm [own estimate].
