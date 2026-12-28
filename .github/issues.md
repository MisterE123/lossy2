# Issues to open. The workflow `issues.yml` opens each heading below that has no issue of that title yet, open or closed. The issues at GitHub are the list that counts; this file is only the way in. A heading `## #48` adds what stands below it to issue 48, once. Places are "eye yaw pitch", scene caves, seed 7: `--pos x,y,z --yaw --pitch`.

## Holes to the open air are not photoreal [caves, realism, look first]
Seen in BB at 116.42,28.31,56.91 5.858 -0.062 (the bottom of a shaft with daylight).
- The lawn is one flat, bright green; ferns lie on it like stickers, all alike and all flat.
- Rock walls are blurred and evenly lit: no shadow side, no wet streaks, no bedding.
- Pale rock ends in ragged paint strokes; stones are cut off dark crescents.

What it should be: a skylight falls steeply and dims fast with depth; ferns stand up as rosettes, then liverwort and moss, then algae, then bare rock, in rings that follow the light; a cone of fallen soil, leaves, branches and stones under the opening. The opening stays out of reach: there is no way out.

## Daylight halls are slow while they load [caves, speed]
A hall under a sinkhole runs at about ten pictures a second until its detail has come.

## Rings from a splash spread too fast [water]
Ripples run at the speed of a long wave whatever their length. Short ones should be slower, by depth and length. Being worked on (branch `rings`).

## Water run up on rocks laps back too fast [water]
After somebody has thrown water on a bank or on stones, it runs and laps quicker than real water does.

## Steep, fast running water shows holes and shards [water]
On steep sheets the search for the surface finds it too late or not at all for about a quarter of the lines of sight. The cure is written, not finished (branch `springs3`).

## Springs that fall from a wall look broken [water, realism]
A spring that comes out of a wall should be a sheet, a rill or drops, with the wet wall, the lime it left and a pool below. Slivers of water hang beside it.

## The bow wave of a wader is cut flat on top [water]
High humps end at a level edge.

## Dry cells inside a sheet of water [water]
A few single cells stay dry in the middle of water, mostly at the foot of a ledge.

## A pool without its water [water]
151.84,11.66,-475.39: the hollow is there, the water is not.

## Milky water looks milky from inside too evenly [water, realism]
Under the surface of a glacier lake the view is one even grey.

## Where milky and brown water meet, the border has tongues [water, realism]
141.12,9.6,-339.26 2.895 -0.35.

## Jumping into deep water without a key pressed sinks about two metres [water, movement]

## The open sea, ringed by sea caves [sea, feature]
One can go out on the water, but cliffs with sea caves stand all round it. Swell, breakers and wading are the same water as in the caves. On branch `sea`; meant for version BC. Open there: flood water of a river stands too high at the shore; the tops of the stacks are pale.

## The Shore uses a water of its own [water, sea]
Breakers and swell of the scene The Shore are drawn by other rules than cave water. One water for all scenes.

## Waterfalls and rimstone dams are hardly ever built [caves, feature]

## Ice is never clear as glass [ice, realism]
Some cave ice is transparent. Here it is white and blue everywhere, with dark lines along cracks, square hollows and corners that are too clean.

## Ice stalagmites look like concrete [ice, realism]

## Sharp border between ice and stone [ice, realism]

## Sharp border between mud or sand and rock [caves, realism]
In places a ruled line, where silt should thin out, fill the pits and leave a stain.

## Scraps of flowstone hang in the air [caves]
Thin leftovers of a sheet with nothing behind them.

## Dark specks on far rock, ragged rims at streams [caves, picture]
Specks of missing surface under ledges and at the rim of a stream; the floor smears for a moment while one walks.

## Boards of a walkway load as coarse pixels [caves, picture]

## Single pictures differ in brightness by 6 to 13 % [picture]
In films one picture now and then is brighter or darker than its neighbours. Cause unknown.

## Shields have a dark rim, rock under flowstone looks like wood [caves, realism]

## Frostwork and lily pads look made by a machine [caves, realism]

## Draperies and thick bodies look waxy from less than a metre [caves, realism]

## Feet and ears do not know crusts [caves, movement]
One stands some centimetres inside or above a thick crust and hears the rock below it.

## A cut beside a show path is one smooth wall [caves, realism]
It needs a ragged width and slope, pick marks in rock, slumped edges in mud, spoil left beside it. A cut also gathers water: rounded lips, runnels, lime, silt at its lowest place.

## A missing board should lie below its gap [caves, feature]
Broken halves, crumbs of rotten wood and nails; only running water carries them off.

## Rotten boards that give way [caves, feature]
A creak, then the leg goes through or one drops a little. Never over a deep drop without a warning.

## Broken formations along show paths [caves, feature]
Clean slanted breaks within reach of a hand, the pieces below, and here and there a small new tip that grows on the old stump.

## Old mining: vats, barrel staves, a rusted pick head [caves, feature]
Saltpetre works of the 1800s, rare, in dry passages where wood lasts.

## Arrows, smoke marks and names on the walls [caves, feature]
Invented names and dates only, survey stations, arrows to a way out that is not there.

## Geodes [caves, feature]

## Dry, dusty districts [caves, feature]
Matt rock, dust on the ledges, footprints that stay, no drip, no mist.

## Shafts under shafts, folded beds [caves, feature]
Systems hundreds of metres deep, with short meanders between the shafts; beds that stand steep after folding; floors and formations that were tilted with them and younger ones that hang plumb. Needs the new movement.

## Sandstone caves [caves, feature]

## A body with weight, arms and legs [movement, feature]
Squeezing sideways, crawling over blocks, climbing by real holds, swimming, feet that splash one at a time, mud tracks, gear that changes how one moves. On branch `body`.

## Rock can be climbed without an end [movement]
Holding the jump key climbs any wall. Climbing should need a hold and a surface that is not too slick.

## Walks through dense places run at about twenty pictures a second [speed]
Making new pieces and the exact search for surfaces cost the card most.

## Far from the start the numbers get coarse [engine]
Places are kept in 32 bit numbers: beyond about four kilometres fine detail begins to swim. Needs positions of a region and a small distance in it.

## Black holes in a floor that lies on the border of two pieces [engine]
A floor at exactly y = 0 with relief: where the relief dips below the border the surface is missing.

## The shape of the world is written down twice in the shaders [engine, tidy]
`field.wgsl` and `trace.wgsl` hold the same geometry and have drifted apart (order of `strewnOn`).

## Airlocks between the levels [engine, feature]
A room with features of both places: open, enter, close, wait while something mechanical or natural happens and the next level loads. It joins the same two places for good.

## The Complex: an endless map of works below ground [the complex, feature]
Layers country, institutions, rooms, ways, state, furnishings, each worked out from seed and place alone. First kind: an interwar fortress under a hill.

## The Complex: ways blocked at chest height [the complex]
The test `scenes::bunker::tests::walkable` fails: 4 of 92 ways. Seed 7: -25.9,-2.7,-246.1; -19.6,-2.7,-244.7; -82.0,2.2,-109.5. Seed 21: -10.1,2.3,123.0. Goes away with the new map.

## The Night Aquarium: buildings round an endless car park [the night aquarium, feature]
Bright courts, tanks seen from several sides and from the works behind them, shy animals, crossings to the caves, The Lot and The Shore.

## The Rig: its shaders do not compile [other places]
Two functions are named `coat`. Last checked on 25 December.

## #48
Cause found of a second fault that belongs here: at 117.00,21.04,40.64 4.347 -0.261, sixteen metres from the shaft, bedded and stained rock ends along a ruled diagonal, beyond it is a blurred grey without beds. Around every opening the true rock is swapped for a plain one inside an egg-shaped zone (`MOSS` in `caverns_new.rs`). The green fades out towards the border of the zone, the plain rock does not. The zone has to go; light and wet should work on the rock that is there.
