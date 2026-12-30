# Issues to open. The workflow `issues.yml` opens each heading below that has no issue of that title yet, open or closed. The issues at GitHub are the list that counts; this file is only the way in. A heading `## #48` adds what stands below it to issue 48, once. A heading `## done: TITLE` closes the issue of that title. Places are "eye yaw pitch", scene caves, seed 7: `--pos x,y,z --yaw --pitch`.

## Holes to the open air are not photoreal [caves, realism, look first]
Seen in BB at 116.42,28.31,56.91 5.858 -0.062 (the bottom of a shaft with daylight).
- The lawn is one flat, bright green; ferns lie on it like stickers, all alike and all flat.
- Rock walls are blurred and evenly lit: no shadow side, no wet streaks, no bedding.
- Pale rock ends in ragged paint strokes; stones are cut off dark crescents.

What it should be: a skylight falls steeply and dims fast with depth; ferns stand up as rosettes, then liverwort and moss, then algae, then bare rock, in rings that follow the light; a cone of fallen soil, leaves, branches and stones under the opening. The opening stays out of reach: there is no way out.

## True plants: ferns, soft moss, liverwort, lichen [caves, realism, feature]
Every plant is a true kind, grown by rule from its own number, and stands where its light, water and rock are.
- Ferns: wood fern on soil, bladder fern from ledges, maidenhair spleenwort in cracks of the wall, walking fern on mossy blocks. Leaflets with teeth, fronds that arch and hang.
- Moss is soft: cushions and carpets of single shoots a few millimetres to centimetres high, bright tips over dark depth, light through the edges, drops in it, flattened and slowly rising where somebody stepped. Not a green colour on stone.
- Liverwort: flat, forked, shining lobes on dripping rock.
- Lichen: thin crusts and small leaves on dry, bright rock near the lip only: grey, ochre, sulphur yellow, with rims, cracks and old rings that grow into each other. None in the dark, none where it is always wet.
- Lamp plants: in show caves green algae, moss and small ferns grow round lamps that burned for years, dying off now that the lights are out.
- Later the same generator serves the open levels (High Meadow, More Forest Than Fits, the weeds of the car parks).

## Daylight halls are slow while they load [caves, speed]
A hall under a sinkhole runs at about ten pictures a second until its detail has come.

## Rings from a splash spread too fast [water]
Ripples run at the speed of a long wave whatever their length. Short ones should be slower, by depth and length. Being worked on (branch `rings`).

## Water run up on rocks laps back too fast [water]
After somebody has thrown water on a bank or on stones, it runs and laps quicker than real water does.

## Seed 18: water ends in the air at some falls when it floods [water]
The test `edges_18` fails since steep water is a film: 652 of 504027 cells at a rise of 0.75 m and 606 of 524584 at 1 m, the limit is one in a thousand (before: 353 and 543). No single cause: runs of 5 to 40 cells, most of them within 2 to 4 m of a fall, for example at -157.62,17.51,-167.12 and -175.12,9.88,-132.12. Seeds 3 and 7 pass.

## Springs that fall from a wall look broken [water, realism]
A spring that comes out of a wall should be a sheet, a rill or drops, with the wet wall, the lime it left and a pool below. Slivers of water hang beside it.

## Sinks and springs in ice caves are cut in brown limestone [ice, water, realism, look first]
Seen in BB at 98.09,4.98,-114.69 5.643 -0.517 (sink) and 90.39,5.45,-127.83 2.772 -0.391 (spring). Cause: they ask what lies under the stream, that is always cobbles, and then take limestone. The same in lava, marble and gypsum. They must take the rock they stand in; in a glacier a sink is a moulin, melted smooth and round.

## A spring gives much less water than its stream carries off [water, look first]
Seen in BB at 90.39,5.45,-127.83 2.772 -0.391. The map knows how much every stream carries, the spring throws its own amount by dice. One number for both; what a trickle cannot bring wells up in the pool.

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

## Thin slivers of rock stand between the hollows dug at a spring [caves, water]
Where the diggings of a spring or a sink nearly meet, a sheet of mud or rock a few centimetres thick stays between them. A pool should be one hollow. Places (x, y, z): seed 18: -677.62,8.85,438.38; -680.38,8.76,449.62; 29.62,24.83,-531.62; seed 7: 8.12,36.22,-478.12; 45.88,18.89,-463.62; -10.38,26.34,-505.12; -690.88,25.03,451.62; -674.78,1.17,524.72. Test: `nothing_thin_is_left`. On 28 December it counted 285 thin places at 78 openings (seeds 7, 18, 3); it was 207 before springs got a hollow where the water wells up and before their bed took the rock of its place. Worst: seed 7, -697.88,24.49,468.12.

## Rimstone dams are written and switched off [caves, water, realism]
Low dams of flowstone along the edges of pools (caverns_dams.rs, `DAMS`). The one picture taken so far, at 59.28,4.00,-75.59 1.571 -0.714, shows white lobes with hard dark lines and no water behind them. They stay off until pictures speak for them; otherwise take them out.

## Ice is never clear as glass [ice, realism]
Some cave ice is transparent. Here it is white and blue everywhere, with dark lines along cracks, square hollows and corners that are too clean.

Wanted: a look into the ice, with things frozen in at several depths: grit bands, stones, planes of bubbles, ash, rarely a branch, a leaf or an old bone, all shifting against each other as one walks past. Clear are healed crevasses, leaves between bubbly ice, lenses near the bed, refrozen water, thin crests. Being worked on (branch `ice2`).

## Ice stalagmites look like concrete [ice, realism]

## Sharp border between ice and stone [ice, realism]

## Sharp border between mud or sand and rock [caves, realism]
In places a ruled line, where silt should thin out, fill the pits and leave a stain.

## Scraps of flowstone hang in the air [caves]
Thin leftovers of a sheet with nothing behind them.

## Dark specks on far rock, ragged rims at streams [caves, picture]
Specks of missing surface under ledges and at the rim of a stream; the floor smears for a moment while one walks.

## Rimstone dams and waterfalls are hardly ever built [caves, water, feature]
Dams that follow from the flow of water are switched off (caverns_dams.rs `DAMS`), only decorative ones are drawn, rarely. Waterfalls exist, but the finder reads names that never reach it. See docs/CAUSES.md.

## White water on steep streams looks fake [water, realism, look first]
Seen in BB at 732.56,28.55,-363.02 0.867 -0.907. Flat white flakes on an even slope. It should be steps and pools: smooth dark tongues, a churning mound of bubbles where the water strikes, streaks that clear within a few decimetres. Air becomes something the water carries, the same for brooks, springs, floods and breakers.

At the same place the brown rock of the stream's trench lies on the marble in patches, some with edges in square steps: a solid seems to be known in one block and not in the next.

## Flowstone in marble looks sprayed on [caves, realism, look first]
Seen in BB at 546.82,50.87,-104.11 1.860 0.311. One orange arch covers wall and roof and ends along a smooth curve; shaft, cone and stalactites beside each other have colours that do not belong together; the bands of the marble are too even. A sheet of calcite is painted as an ellipsoid round a group of dripstone (caverns_dress.rs `skin`, `coat`). It must lie where water ran, below its source, and take its colour from that water. Being worked on (branch `film`).

## Square black holes in ice walls [ice, picture, look first]
Seen in BB at 98.19,10.07,-142.28 0.587 0.334: whole blocks of a wall are missing, with one piece still waiting. Either a block was thought empty by the generator (gen.wgsl `bricks`, `voxels`: a distance that promises too much there) or a finer piece was never asked for.

## Rock plates on the walls of glacier caves [ice, realism, look first]
Seen in BB at 103.55,5.33,-128.12 0.416 -0.141. A trench dug for a stream wears the stones of its bed all the way up. What rock lies at a place must follow from the place, not from what dug the hollow. Being worked on (branch `ice2`).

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

## A boat left at a show cave dock [caves, water, movement, feature]
A kayak or a rowing boat, old and scuffed, tied up where a show path meets a river: get in, push off, drift with the current or paddle.
- It floats on the water that is there: lift and tilt from the heights under its hull, pushed by the current, slowed by the water, knocked round by rock.
- A true cause: some show caves ran boat trips, so a dock, a rope, an oar, a landing farther on. Rare, and only on water that is long, deep and high enough under the roof.
- Under a low roof one lies forward in it, with the key for crawling (Z); where the roof meets the water the boat stays behind and the swimmer goes on, or not.
- It stays where one leaves it. A flood lifts it and may carry it off.
- It leaves a wake, and the lamp throws its shadow and the glitter of the water on the walls.

Needs first: things that move (doors, hatches) and the body.

## Geodes [caves, feature]

## Dry, dusty districts [caves, feature]
Matt rock, dust on the ledges, footprints that stay, no drip, no mist.

## Shafts under shafts, folded beds [caves, feature]
Systems hundreds of metres deep, with short meanders between the shafts; beds that stand steep after folding; floors and formations that were tilted with them and younger ones that hang plumb. Needs the new movement.

## Sandstone caves [caves, feature]

## A body with weight, arms and legs [movement, feature]
Squeezing sideways, crawling over blocks, climbing by real holds, swimming, feet that splash one at a time, mud tracks, gear that changes how one moves. On branch `body`.

## Expeditions for two on one network [multiplayer, engine, feature]
One hosts, one joins on the same local network; each on a computer and a graphics card of their own. Two and no more: the place stays lonely, and only one more lamp with a live shadow has to be drawn.
- The world needs no sending: the same seed and the same version give the same cave to both. The host says seed, version and place; whoever has another version is told so.
- What has to be sent: where each body is and what it does, lamps, what has been changed (doors, boats, broken boards, chalk marks, footprints), the clock and the flood.
- Water is worked out on each card for itself. The host decides what matters to all (level, flood, current, what floats); small waves may differ.
- To see the other: a whole body with clothes and gear, its lamp and its shadow, sound from where it is.
- Each may walk off alone: every computer builds only what its own player is near.
- Doors between levels wait until both are in and both computers are ready.

For everything built from now on that changes the world: state with keys, kept apart from the drawing, changed only through events in order. That is what saving needs as well.

## A main menu, and a way to choose the seed [menu, feature]
For version BC. Today every world is seed 7.
- Go on: where one was last. New world: level, seed (a number or a word, or left to chance), survival or creative. Worlds: those one has been in. Settings, credits, leave.
- Picture: presets low, medium, high; pictures a second to aim for; least sharpness; reach of fine detail; memory on the card; shadows; angle of view; full screen. Only what truly does something, with what it costs. A card that is too small for a preset gets the next lower one instead of an error.
- The seed can be read and copied at any time, so that somebody else can walk the same cave.

## Ask to be brought to the partner [multiplayer, feature]
Whoever is stuck or lost asks; the other says yes or no; on yes the one who asked stands beside the other.
- The way there is the game's own for jumping: dark until the new place is built, then a stand that is free: on dry ground if there is any, never in rock, in deep water or over a drop. If the other hangs, swims or squeezes, wait for the first good place or offer the last one they had.
- Gear comes along; what was carried in both hands or a boat stays behind.
- Also for a partner who has drowned, instead of their own checkpoint.
- Works between levels too: the level loads first.
- The request is quiet: a line at the edge of the picture and a key, gone by itself after a while. After a no, a short wait before the next.
- Survival: an open question whether it should cost something. Being stuck must never be the end of a walk.

## A voice that sounds through the cave [multiplayer, sound, feature]
Two players talk, and the cave carries it: from where the other stands, fainter with the way it has to go round corners, with the echo of the room, dull through rock and from behind a squeeze, lost beside a waterfall and gone under water.
- Uses what the game's own sounds use (way, room, obstruction), so nothing special for voices.
- Held key or open microphone, off until one switches it on, mute always at hand. Never recorded or kept.
- Needs cancelling of one's own loudspeakers, or headphones.
- Later perhaps: a cave telephone or a pair of radios as things one carries, which fail as such things do.

## Expeditions for two over the internet, by invitation, without any server [multiplayer, engine, feature]
Comes after the local network and uses the same messages. Nobody runs, pays for or looks after anything, and it works as long as the program does.
- The host's program asks its own router to open a way in (UPnP, NAT-PMP, PCP) and learns its address from it, or uses an address of the newer kind (IPv6). The code holds address, port and a key made for this one meeting. The host sends it by whatever the two use to talk; the guest pastes it in.
- If the host's router does not play along, the guest sends a code back, and both knock at the same time; that opens most home routers for IPv6.
- Good for one guest, dead when the room closes. All that is sent is encrypted with the key from the code, voices too.
- Each sees the other's internet address: say so before the first code is made. The code itself holds an address: only for people one trusts.
- Where neither works (some mobile and shared connections), say plainly why, and point to the other two ways: open a port by hand, or a private network of one's own between the two computers, over which the game for one local network runs as it is.
- Late or lost messages: each moves without waiting; the other is drawn a little behind and smoothly; the host decides about doors, boats and floods.

## A build for the Mac [engine, feature]
Looked at 28 Dec 2026: nothing in the code forbids it, nothing was tried. Not before the content.
- wgpu is built here for Vulkan and DirectX 12 only: add Metal. Every card feature is asked for only where the card has it.
- Sound goes out on Windows only (cpal is a Windows dependency, src/sound.rs, src/sound/hear.rs); src/casts.rs has Windows parts.
- One buffer of 1.3 GB for the splats, about 2.6 GB in all: a Mac with 16 GB or more of shared memory.
- First step: a job at GitHub that only builds on macOS and runs the tests that need no card. Then somebody with a Mac has to look: pictures, driver traps, milliseconds.
- Giving it away: macOS blocks programs that are not signed by Apple's paid programme; without that the player must allow it by hand.

## A headset on the PC [vr, engine, speed, feature]
Fits the game as few others: dark, close, a lamp on the head, hands that look for holds. Not possible at today's speed.
- Today one picture of about 0.5 to 1.4 million pixels takes 15 to 40 ms in dense places. A headset wants two pictures, together some 5 to 9 million, in 11 ms, or in 22 ms with every second one made up by the headset.
- What helps: full detail only where the eye looks; what is outside the lamp's cone is black and nearly free; both eyes share pieces, shadows, water and most of what the exact search found.
- A first trial needs no headset: draw two eyes, sharp only in the middle, and read the milliseconds.
- Then OpenXR beside wgpu (Vulkan), the body following head and hands, a way to move that does not make one sick, menu and text in the room.
- First target: Quest 3 through SteamVR, by OpenXR. Panels of 2064 x 2208 for each eye, 72 pictures a second at the least: 13.9 ms, or 27.8 ms with every second one made up. It does not follow the eyes, so the sharp part stays fixed in the middle, and its lenses are clear to the edge, so the fall in detail must be gentle. Compressing and sending the picture also costs time.
- Measure at about 1450 x 1550 for each eye first (4.5 million pixels together), sharp middle, coarser rim.
- Its screens are LCD: black is a dark grey. Darkness in the cave has to be judged in the headset, not on the monitor.
- Not yet: content first (decided 28 Dec 2026). Then speed, the body, and only then this.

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
Nine ways between caves, beach, rig, aquarium and The Complex are planned in docs/WAYS.md; the mine between caves and Complex comes first.

## Holes to the sky and sea caves as ways between levels [engine, caves, sea, feature]
An idea to think through, not decided. Some openings may be climbed after all: a long, hard climb that comes out in another level, never in an outside that is an end. No way out stays true: every way leads into another endless place.
- Each opening belongs to one level and one spot in it, for good: a sinkhole in the forest, in the high meadow, in the jungle behind the shore, a hole broken through the asphalt of the car park, a dug shaft in the desert over The Complex. From up there the same hole is a black mouth in the ground, and climbing down leads back.
- What hangs, falls and grows in the shaft tells where it goes: jungle roots and warm mist, pine needles and cold air, sand trickling, lumps of asphalt.
- Sea caves join the open sea of the caves to the jungle shore: one swims or wades in on one side and comes out in a sea cave on the other beach.
- By boat (an idea of the player): board a rowboat and row out to sea; the fog closes behind it, no shore is in sight while the next place loads, and another coast comes out of the fog: sea caves, The Shore, the jungle beach, The Rig. The same boat at the same mooring leads back.
- The climb is the time to load. Somewhere on it both worlds must be out of sight: a bend, a ledge under an overhang, a thick layer of mist, an old grating or a hatch in a well ring that has to be opened. That keeps to the rule of the airlocks: something made by people, a wait with something going on in it, and the same two places for good.
- Most openings stay out of reach. Those that can be climbed show it by what somebody left: a rusted ladder that begins too high, a rope, cut steps, iron pins.
- Needs first: climbing by true holds and strength, trees and true plants, two levels loaded at once.

## One system for all animals [engine, feature, realism]
Caves, sea, shore, jungle, forest and the Night Aquarium share it, as they share the water: the place says who can live there, each kind has its rules, every way of moving is written once. Plan: docs/LIFE.md.

## Life in the caves [caves, realism, feature]
True kinds only, each where its food, damp and dark allow it, few and easily missed. Where one is, how it moves and what frightens it follow from place, time and seed; none from a list of set places.
- Near openings: bats in clusters, their droppings below and stains on the roof, cave crickets on the ceiling, spiders and their egg sacs, harvestmen, moths, salamanders on wet rock.
- Deep: white millipedes, springtails on pools, blind beetles, bristletails; hardly anything where no food comes in.
- In streams: blind fish, blind crayfish, amphipods, isopods, shrimp. They feel the water move and drift off from feet.
- Fish in the rivers above all: pale, eyeless cavefish of a finger's length, single ones, in slow deep pools and under ledges, steering by touch; they hold still in calm water and give way before a wave, not before a lamp. Near sinks and openings also fish from outside with eyes and colour, washed in: sculpins on the gravel, a thin trout. They swim in the real current of the common water, rest behind stones, and a flood moves them.
- What feeds them: leaves and twigs brought by floods, droppings, crickets, mould on old wood.
- Which kinds live together follows the region a cave is like: the Virginias, Kentucky, the Dinaric karst with its olm, Mexico. Ice caves, lava tubes and sea caves have their own few.
- Bats asleep in winter should be left alone: light and noise wake them, and that costs them. Understated, no lecture.
- The dead belong to it: a bat under its roost with white mould, a cricket shell, a deer or raccoon that fell down a shaft, whole at the foot of it and scattered by water and gnawers further in. Fresh ones feed beetles and flies.
- Old bones: heaps on the cone below a pit where animals fell in for thousands of years, bones brown and half in the clay, some washed together at a bend, some under flowstone or grown fast in it. Rarely an animal that no longer lives: a cave bear's hollow where it slept through winters, claw marks on the wall, a peccary skull. In deep caves without openings: none.
- One system for everything alive in the whole game, see docs/LIFE.md.

## Bat swarms as an event [caves, sound, feature]
At dusk a colony streams out through its opening and past whoever stands on its way; a lamp held on a roost, noise or touching sets it off too. They follow the passages, brush past and attack nobody. Signs come first: stains, droppings, a hum. Winter sleepers pay for being woken. Rules in docs/LIFE.md, 8.

## True trees [open levels, realism, feature]
Grown by rule from seed, kind, age, light and wind: trunk, bark, branches, roots over rock at the lip of a sinkhole, fallen trunks and branches on the cone below. The same generator as for ferns and moss; far trees merge into fewer, larger splats. First ones at sinkholes, then the forest and the jungle behind the shore.

## The Complex: an endless map of works below ground [the complex, feature]
Layers country, institutions, rooms, ways, state, furnishings, each worked out from seed and place alone. First kind: an interwar fortress under a hill.

## The Complex: ways blocked at chest height [the complex]
The test `scenes::bunker::tests::walkable` fails: 4 of 92 ways. Seed 7: -25.9,-2.7,-246.1; -19.6,-2.7,-244.7; -82.0,2.2,-109.5. Seed 21: -10.1,2.3,123.0. Goes away with the new map.

## One water for the whole game, proved in every use [water, sea, the night aquarium, tidy]
Caves, sea, tanks and flooded works share one system. Where it does not suffice it is widened, not doubled, and a change is done only when all uses hold: brook, steep sheet, pool, flood, drowned passage, ice water, sea, later tank and flooded room. Wanted: one short list of checks and pictures, a place by lot for each use, run before every version that touches water.

## The sea after the prototype [sea, caves, realism, feature]
The player, after a long walk through it: "Much better ocean waves. Sea life and deco. much better terrain. much better sea cave formation and formations. A review of water physics as cave and sea water meet. Some consideration of transfer to other levels even though that isnt implemented yet." Design: docs/SEA.md.
- Waves: a true spectrum from all sides of the wind, fine ripples that stay sharp, foam and wash where water strikes rock.
- Terrain: stacks and cliffs out of one frame of joints and beds, blocks fallen at the foot, ledges, notches.
- Sea caves: dug by the sea along cracks, boulder beaches, blowholes, old tubes cut open; what grows in them and what salt does to it.
- Life and what lies about: zones of growth from the cliff top to the deep and from the mouth into the dark, driftwood, wrack, shells, birds, fish.
- Where the river of a cave meets the sea: fresh water over salt, the shimmer between, plume, tide.
- Places kept free where a way to another level can come later (the jungle shore first).
- Life and water are made for all their users at once: aquariums, beach, rig, ocean, sea caves.

## The first start of a new version takes minutes [engine, speed]
All shaders are prepared once per version and then kept in `coverings` (`wgpu_pipeline_cache_*.shaders`). Measured 28 Dec 2026 with a busy processor: 325 s of black screen with a title before the first picture, 17 s when they are kept. Longest: `main` 292 s, `bricks` 219 s, `airmap` 161 s, `dress` 112 s, `voxels` 110 s, `bake` 106 s (they run side by side). Not yet measured on a quiet computer.
Wanted: say on the screen what is being done and how far it is; prepare the caves first and let the walker in as soon as the needed ones are there; find out why `main` and `bricks` take so long (loops unrolled by the driver); keep what did not change between versions.
It is the same for each level the first time it is entered: 150 s for the Museum on a busy computer. Four programs take nearly all of it (dress, main, sought, light: about 100 s each, side by side); the others take half a second. A way to look at: begin with plain versions of these four, and change over when the full ones are ready.

## A sea cave that halves the frame rate [sea, caves, speed]
In the second cave of the walk (about 194,-3,1182, seed 7) the card needs 46 to 52 ms a picture, 25 everywhere else round this sea: 14 to 20 pictures a second.

## The Night Aquarium: buildings round an endless car park [the night aquarium, feature]
Bright courts, tanks seen from several sides and from the works behind them, shy animals, crossings to the caves, The Lot and The Shore.

## The Rig: its shaders do not compile [other places]
Two functions are named `coat`. Last checked on 25 December.

## #48
Cause found of a second fault that belongs here: at 117.00,21.04,40.64 4.347 -0.261, sixteen metres from the shaft, bedded and stained rock ends along a ruled diagonal, beyond it is a blurred grey without beds. Around every opening the true rock is swapped for a plain one inside an egg-shaped zone (`MOSS` in `caverns_new.rs`). The green fades out towards the border of the zone, the plain rock does not. The zone has to go; light and wet should work on the rock that is there.

## Dying again soon wakes one at the checkpoint before, and a rescue key with a price [all levels, feature]
Dying wakes one at the newest checkpoint. Dying again within about two minutes leads to the one before it, and so on backwards, so that nobody is caught in a place that kills.
- Today drowning already leads to the newest safe checkpoint, but always to the same one.
- The rescue key: R held for a second sets one back to the last edge, as now, at no cost. Held on, it offers the last few checkpoints, at a price: one wakes cold and tired, with less in the lamp.
- Dying has the same price, so that nobody drowns on purpose to be rescued.
- Survival only. In creative all checkpoints stay free.

## done: Rings from a splash spread too fast
In BC rings run as fast as they do in water of that depth.

## done: Seed 18: water ends in the air at some falls when it floods
In BC the test `edges_18` passes: a film of water goes on over its ledge and bends down into the water below.

## done: Sinks and springs in ice caves are cut in brown limestone
In BC every spring and every sink is dug in the rock of its place; in a glacier a sink is melted into the ice.

## done: A spring gives much less water than its stream carries off
In BC the test `mouths_give_what_the_map_carries` holds all 189 springs, sinks and falls of its regions against the map: none gives something else. Water of a strand that rock blocks goes over with the others.

## done: Rock plates on the walls of glacier caves
In BC walls and bed ask one map of the rock: a glacier is ice down to its bed.

## done: A main menu, and a way to choose the seed
In BC, with settings for the picture.

## done: The open sea, ringed by sea caves
A first version is in BC. What it still lacks stands in "The sea after the prototype".

## done: Ice is never clear as glass
In BD glaciers have windows of clear ice with bubbles, cracks and stones at their true depth. Branches, leaves and bones are still to come.

## done: Ice is never clear as glass
Glaciers have windows of clear ice since BD, with bubbles, cracks and stones at their true depth.

## done: Square black holes in ice walls
A covering was left out where rock lay deep under a later smooth cut. In the measured view 423 uncovered rays of 10,000 became none (BD).

## Fallen blocks are cubes, whatever rock they fell from [caves, realism]
Since BD the blocks have the stone of their own cave. Their shape does not follow its beds and cracks yet.

## A ledge of rubble in the gypsum maze is drawn hollow [caves, picture, look first]
821.24,1.54,455.72 1.186 0.454 in seed 7: the rock is there and can be stood on, pieces of its surface are not drawn. Not the cause that made holes in ice.

## A brook with a gap of one and a half metres [water, caves]
Seed 18 at -15.6,66.5,-494.2: the water ends above a step in the bed and begins again below it, 32 cm lower. The steps came with BD's steep beds (`riffle` in caverns_new.rs). The test `every_stream_goes_somewhere_18` fails because of this one place (6.6 % of the cells have no beginning or end, 4 % are allowed).

## Some piles of rubble stick out into another passage [caves, realism]
Where a second way was dug beside a pile, its body can hang out as a shelf, flat below. A rule that moved or left out such piles took the bed from under some springs and falls and left a dry spot below the sea, so it is not in BD. It stands in commit 78569a8 (`seated`): the water has to be asked first.

## done: A ledge of rubble in the gypsum maze is drawn hollow
The distance of a loose pile jumped from outside to inside at its edge, so the surface between was never found. The edge is now a true bound (heap_limits in src/plan.rs).

## done: The Rig: its shaders do not compile
Both names were changed.

## done: White water on steep streams looks fake
Steep streams run as strands of moving water that take in air (BE).

## done: Dry cells inside a sheet of water
Whether a cell is wet was decided by its own height, whether it is shore by the height of its neighbour. A skin of water a few millimetres lower than its neighbour was neither. Both ask the same height now, and a test counts such holes (BF).

## done: Flowstone in marble looks sprayed on
Marble has no brown coat any more: what water leaves on it is white and thin, and the rock has folded bands (BE).

## done: Fallen blocks are cubes, whatever rock they fell from
Blocks break along the beds and cracks of the roof they come from, fall and come to rest (BF).

## Waves throw no water at the rocks, it is painted on them [sea, water, realism, look first]
Where a swell meets a cliff the rock only turns pale by a formula (`spraySea` in shade.wgsl). Water has to leave the wave, fly, fall back and run down the rock, by the law of docs/ONE_WATER.md section 14. Comes right after the falling water.

## Fog over the sea makes curtains out of headlands [sea, picture, realism]
Two lines of sight side by side get different air when they end on different rocks (`seaAir` in sea.wgsl). The fog must be a sum along the line, of a fog that belongs to the place.

## Pieces of rock hang in the air over the sea [caves]
Seen in BE.

## done: Pieces of rock hang in the air over the sea
Needles left between the round shafts that open the sky over the sea (BF).

## Drips in The Complex are only heard [complex, water]
They are sounds without a drop, so nothing ripples. They should be drips of the plan (`Drip`), as in the caves. Nothing flows there either: pipes, gutters and drains are dry.

## Caves lie dry below the sea beside them [caves]
Seen in BE.

## done: Caves lie dry below the sea beside them
One sea level for all seas, and ground water that comes down to it (BF).

## A karst spring comes out of a sea cliff [caves]
Seen in BE.

## done: A karst spring comes out of a sea cliff
Limestone passages keep their distance from the sea (BF).

## Water stands still outside the caves [caves]
Seen in BE.

## done: Water stands still outside the caves
The simulation is built for every level (BF).

## Surf is painted on the rock and on the water [sea, water]
White on the rock and streaks on the water come from formulas; the swell does not meet the rock. To be replaced by the one water simulation (docs/ONE_WATER.md, stage 5): waves driven from the deep, water that leaves at the rock, air only from breaking.

## White strips along the walls in sea caves [sea, light]
Where the water's mirror finds nothing in the picture it looks through the rock into the bright fog outside.

## Square patches under calm shallow water [water]
The bed under water is read from a map with squares of 25 cm, so it jumps from one to the next, and where two pools lie above one another only one is simulated. To be replaced by water in pages that ask the real ground and are fine where something happens (docs/ONE_WATER.md, stage 2).

## Rooms behind the rock are made, lit and drawn [caves, performance]
Detail goes by distance alone, through walls, lamps included. Nobody sees these rooms; they should cost nothing.


## Falling water hardly moves the pool below it [water, caves]
Seen in BE and BF.

## done: Falling water hardly moves the pool below it
In BG. At some falls more than half of the water ended on a ledge above the pool. All of it lands now, and its push makes the waves.

## The sea is too calm, and the light on its floor is a pattern [sea, water, realism]
Seen in BE.

## done: The sea is too calm, and the light on its floor is a pattern
In BG: one law of waves gives the surface, the light on the floor and the sound.

## done: Fog over the sea makes curtains out of headlands
In BH. The fog adds up along the line of sight.

## done: White strips along the walls in sea caves
In BH. The mirror in the water asks the rock now, not the open sea.

## All buildings of the Night Aquarium are the same strip of rooms [the night aquarium, realism]
Foyer, gallery with tanks, service rooms, module beside module, on an even grid. In work.

## Holes to the outside are geometric, with a crust across them and no sky [caves, daylight, realism]
Caves, seed 265212985, eye 29.15,20.40,88.93, yaw 3.422, pitch 1.348 (BX trial). Flying up, one passes through a lid of rock, and the sky cannot be seen from below. Cause: the shaft was stacked from rounded boxes whose joins made false surfaces; the plan ended 40 m above the eye while the rim was at 60 m; a glowing body closed the opening. State: one continuous shaft with a real sky is written and tested without the card (branch shafts); review and pictures are open.

## The body gets stuck, and crawling hardly works [body, caves]
Same seed, stood still while turning near 147.8,18.7,160.9 and 254,12.6,83.5, also at 249.8,-2.3,86.9. One cause seen: the body turns over when it crawls in water 34 to 47 cm deep. State: in work (branch unstuck), 48 of 48 directions clear in the last replay, one of eight still caught at the shoulder at 60 pictures a second.

## Swimming is poor and one cannot climb [body, water, feature]
Asked for with the crawling fix; it builds on the same body. State: not begun, waits for the branch unstuck.

## A camera behind the walker [body, feature]
Third person as an option. State: in work (branch behind).

## Fallen blocks stand in stacks no rockfall would leave [caves, realism]
Caves, seed 265212985: 38.91,20.03,93.77 yaw 4.317; 190.89,20.37,134.42 yaw 5.315; 476.33,6.41,226.04 yaw 2.830. Common, not a single place. Cause: each block is dropped straight down and checks only its own balance; nothing presses on the ones below, there is no friction and nothing topples. State: in work (branch blocks).

## Sand and mud no longer cover old fallen heaps [caves, realism]
Seed 7, walk from 9.5,9.33,-1.95 by -7.9,9.5,17 to -18.7,9.2,44.5. The mounds with mud washed over them were good; since 29 December blocks lie bare or in mid-air there. Cause: the new rockfall (commits 5fe4ad1 and 68c790b) replaced the mounds, and the step in which sediment comes later was never built. Wanted: one history (the roof falls, blocks rest, small stones run into gaps, floods bring and cut sediment, dripstone), which keeps what the rockfall gained and has at least the old mounds' quality. State: stopped before it began; the brief is written (branch stones).

## Rubble is one stone repeated on a grid [caves, realism]
Caves, seed 265212985, 489.68,4.99,230.84 yaw 4.815 pitch -0.628, under water. Cause: talusChip in prim.wgsl and its twin in sdf.rs draw one stone per cell of a skewed grid of 41 by 33 cm and one of half that size. State: stopped before it began, one task with the sediment above.

## Rock surfaces repeat, ledges are oval blobs, triangles at the waterline [caves, realism]
Caves, seed 265212985: ledges 200.63,20.17,114.90 yaw 5.959 pitch -0.694 and 198.20,17.82,109.00 yaw 6.187; triangles 249.75,-0.71,86.88 yaw 2.573; dashes 180.86,19.98,151.89 yaw 4.836; flakes 94.61,20.76,138.16 yaw 4.610 pitch 0.269. Also formations that look unnatural in general. State: not begun (branch walls), the brief is written.

## Water at rest is full of crossing ripples and ends in an unnatural edge [water, realism]
Caves, seed 265212985, 219.92,0.20,169.11 yaw 6.147 pitch -0.749. State: in work (branch calm).

## Springs have deep holes, but the water does not come out of them [water, caves]
Caves, seed 265212985, 218.02,0.06,179.18 yaw 4.700. Cause: the water is born at the lip below, and the hole stays dry. State: not begun (branch mouths), the brief is written.

## Waves appear in a tank because one walks up to it [water, the night aquarium]
Aquarium, seed 265212985, walk 79.1,1.63,10.1 to 81.4,1.63,10.2 yaw 4.65. Cause: the filter pump runs only while the eye is within 10 m (Circuit::near), and water that comes into view starts at rest. State: not begun, waits for the branch calm. Streams and tanks shall be running already when they come into view.

## False lights move with the camera in the aquarium [light, the night aquarium]
Aquarium, seed 265212985, 73.77,1.64,0.62, yaw 2.24 to 2.65. Cause not known yet. State: not begun (branch gleams), the brief is written.

## Water behind walls is worked out and drawn [water, performance]
Sheets of water are sorted by boxes only, never against walls. State: not begun (branch hidden), the brief is written.

## Lamplit halls take too long to load [performance, light]
Shadow rays to many lamps: 42 s in a tiled hall with lamps, under 7 s without. State: a branch (filling) looks at a tenth of the candidates for each ray; times on the card are open. Even surfaces that stay coarser are in work (branch flat).

## The first start of a new version takes minutes, and a new level can lose the card [performance]
The driver translates every shader from the start, one of them for 312 s in the first part of the new Complex; then the card stopped answering. State: in work.

## A hole in the floor at the landing of The Complex [complex, picture]
Seed 593250511, -314.301,-238.8,340.866, by the strip at the pillar. Not solved by the new shadow rays.

## Foam and spray as splats [water, feature]
A trial for falls and breaking waves. State: put off until after the next release.
