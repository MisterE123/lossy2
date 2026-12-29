# Interwar surveys

Run `lossy2 complexmap --seed 7 --x 0 --z 0 --size 1500 --out maps/7-1500.png`.
X increases rightward, Z downward. Width is in metres. The 300 m sheets
are centred on receiving stairs found in the survey. For an isolated
work use `--single`. For a longitudinal projection use `--side`. Both
choose the nearest receiving stair and centre the sheet on its excavated bounds.
The section vertical scale is 8 pixels per metre. It folds all wings
onto the axis, so apparent contacts need not be doors.

| Plate | Seed | X | Z | Width | View |
|---|---:|---:|---:|---:|---|
| 7-1500 | 7 | 0 | 0 | 1500 | plan |
| 18-1500 | 18 | 0 | 0 | 1500 | plan |
| 7-300 | 7 | 155.31 | 179.74 | 300 | plan |
| 18-300 | 18 | -35.76 | 351.03 | 300 | plan |
| outpost | 7 | -627.51 | 419.71 | 145 | single and side |
| guard | 7 | -515 | 180.66 | 210 | single |
| fort | 18 | -35.76 | 351.03 | 470 | single and side |
| regiment | 7 | 155.31 | 179.74 | 725 | single |
| district | 7 | 1173.14 | -1527.36 | 1200 | single |
| shaft-side | 7 | 928.86 | 2538.75 | 75 | side |

## Comparing works

Run `lossy2 complexmap --seed 7 --sheet --out maps/twelve.png` and save
stdout as `maps/survey.txt`. The first twelve entries correspond to the
drawing. The sampler orders sites by a seeded hash and takes one stoppage,
two shaft works, two outposts and seven larger horizontal works, then fills
the 60-entry report from the remaining sites. These are comparative
examples. Their proportions do not estimate the biome mix.

Slope is signed crossfall relative to the site's axis. Rock competence
and funding run from zero to one. Sectors give desired transverse offsets
per metre forward. The number of changes counts campaigns, including
abandoned attempts. Counts on the right measure what fit. A rejected
extension leaves no parts behind. Levels count occupied decks, excluding
the railway apron and separate combat blocks. A span is the larger X or
Z extent of the built work. It can be shorter than the rail distance.

The walking sample uses 200 distinct receiving landings within 3,050 m
on each axis and a surrounding 4 km half-width survey. A random exit
leads to a random unvisited neighbour at each step. Incomplete paths
that run out of survey or exits are resampled. The first interval ends
at any junction or side work. The second passes ordinary shelters,
switch rooms and tool stores and stops at a work, quarry, cavern,
chapel, transfer, pump station or flood basin. Both use 1.4 m/s along
the constructed centreline, including the approach across each apron.
Neither includes stops, door delays or the climb out of a work.

## Reading the data

A window returns whole parcels whose space bounds touch it. Deduplicate
by owner and key within the seed. Ordinals are sparse. Do not index the space vector with one. Each operation has a separate 256-key range, with zero reserved for the site interchange. Subtract integer regions before
adding local displacements. Plan centres and opening positions are XZ
offsets from the parcel origin, including both end openings of a way.
Floors and sills use a common vertical datum with the surface at zero.
Use axis and its positive perpendicular as the plan frame.

The rectangles describe clear cuts. Join adjacent runs across their full
common opening and mitre the joint. At a bend or turnout the cuts can
overlap. Keep the larger clear volume there. Keep ordinary walls between
rooms except at the specified openings. A bricked opening records a former
connection. The stated gauge is the distance between rails, centred on the
run. A turnout branches at the opening. The main gutter drains toward
the transfer sump. The lower tracks terminate in the receiving hall apron,
outside the stair and hoist. Junction equipment occupies the lower hall where a
proposed work lost its plot. Surface approaches and escape headings end
in rock. No exterior passage is implied.

Fitting rectangles use the parcel frame. A timber frame surrounds the clear opening, with posts outside its width. A sight line records the defended bearing. Extra shaft landings coincide with whole revolutions. A through room in the lower network retains its apron around the machinery.

The data do not yet specify wall thickness, turnout curves, machinery,
drain plumbing beyond the sump, surface topography or moving door leaves.
The survey checks clear dimensions and graph access before any of those
are added. Recheck those clearances when building solids.
