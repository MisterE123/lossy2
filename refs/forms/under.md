# Forms of the family `under` (forms/src/under.rs): what grows below water
24 and 25 Dec 2026. Numbers and causes from refs/speleothems/2_pools.md (quoted as "file 2"). Marks: [published] as in file 2 or in the paper named, [own estimate], [seen] = seen in the pictures named. Pictures were looked at for study only; nothing was saved or shipped. Sizes read off pictures are guesses.

## Pictures looked at
- The Virtual Cave (caves.org/virtualcave), Dave Bunnell, ALL RIGHTS RESERVED, study only: cave clouds (4 pictures, one a cut through the crust), folia, pool fingers, orange spar, pool spar.
- Hells Bells: Ritter and others 2019, figure 2, https://bg.copernicus.org/articles/16/2285/2019/ , CC BY 4.0.
- Dogtooth spar: National Park Service picture on Wikimedia Commons, public domain; Calcite, Knight Mine, 1 to 6, CC BY 2.0.
- Nailhead spar: "The jewels of Jewel Cave", National Park Service, public domain.
- Drowned dripstone: Cenote Dos Ojos, DD 28 to 45, Diego Delso, CC BY-SA 4.0.
- Tube worms for the sea crust: Ifremer 00553-66439 CC BY 4.0; a serpulid from Cape Cod CC0; an aggregation of Hydroides elegans CC BY-SA 4.0. These are worms on other ground.
- NOT found as pictures: microbial curtains; worm crust on a drowned stalactite in its place (made from the worms above and from text).

## What makes them real [seen]
1. Clouds: swellings overlap like cumulus and are lobed, never balls; large, middle and small ones on each other. 2. Sharp valleys between them. 3. White above, ochre below an old water level. 4. Where a piece fell off, fine rings like a tree's; dull satin skin.
5. Spar: points crowd each other, sizes very unequal, small ones fill the feet of the large; large faces flat, some frosted by a younger sugar; honey to white. 6. Nailheads: blunt three-faced ends, packed.
7. Hells Bells: finger-wide upright knobs in level rings, skirts that flare, level rims with sugary white crystals, hollow, many small bells between; yellow-brown to white.
8. Folia: stacked wavy ribs that join and part, with thick, rounded, grainy lips; cream. 9. Pool fingers: bundles of knobbed orange fingers of one thickness, blunt, some forked, under lobes of cloud.
10. Drowned dripstone: old ribs still to be seen, eaten into pits, patchy brown and cream. Sea crust: tubes on tubes, white and pink-brown, no smooth place left.

## Shape and numbers in the code
The finished shape is made at once; the past goes in as a few generations, each a formula on the one before.
| Form | How it is built | Numbers |
|---|---|---|
| Mammillary crust (covering) | swellings in cells that shoulder each other, a second crowd of 0.57 the size, smaller ones on their backs, knobs on those; what stands free gets more, valleys go short; windows where outer coats fell off, with rings; ochre below old levels | thickness = age in thousand years x 0.75 mm [published 0.3 to 1.3], 1.2 to 26 cm; domes 9 to 62 cm [own estimate] |
| Dogtooth spar (covering) | crystals as true solids: twelve faces of the form {21-31}, c/a 0.8543 [textbook]; axes lean to the wall's normal; 2 to 3 generations; sugar on the faces new water met; knocked-off points | 0.8 to 16 cm long [published: centimetres usual, 55 cm the most] |
| Nailhead spar (covering) | the same with the blunt faces {01-12} and a prism | 0.8 to 16 cm, usual 3 cm [own estimate] |
| Hells Bells | rings of upright knobs, wider with depth, level rims, hollow, small bells between | to about 0.35 m here [published: to 2 m, so only small ones are made] |
| Drowned dripstone, fresh | ribbed stalactite, then pits in two sizes, each with its own speed; grains | 0.14 to 0.85 m; pits to about 1.5 cm [own estimate] |
| Drowned dripstone, sea crust | the same, then a lumpy crust and worm tubes over each other | 0.14 to 0.46 m; crust to 1 cm + tubes [own estimate] |
| Pool fingers | rods along wandering lines, knobs, forks, under lobes | thickness hardly changes with length [seen] |
| Calcite folia | ribs as sheets by height, that lean out and down, thick lip, joining and parting | [published: ribs 5.0 to 7.5 cm, about 20 degrees down]; ours are 2 to 6 cm apart [own estimate in file 2] |

## Coverings: `cover(name, p, n, down, &Why, seed)`
Mammillary crust, Dogtooth spar, Nailhead spar. Thickness over the smooth wall in metres, colour (sRGB 0 to 1), clearness, wetness. n must be the normal of the SMOOTH wall. The place is measured along the axes of the world only, never along axes that turn with the wall (far from the origin that tears every pattern into stripes).
Left out: Microbial curtains (drawn from text alone, looked like glass; the code is still there as `slime`, without a name). Gypsum sails: not begun.
