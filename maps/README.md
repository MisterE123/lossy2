# Interwar surveys

Run `lossy2 complexmap --seed 7 --x 0 --z 0 --size 1500 --out maps/7-1500.png`.
X increases rightward, Z downward. Width is in metres. The 300 m sheets
are centred on receiving stairs found in the survey. For an isolated
work use `--single`. For a longitudinal projection use `--side`. Both
choose the nearest receiving stair and centre the sheet on the plot.
The section vertical scale is 8 pixels per metre. It folds all wings
onto the axis, so apparent contacts need not be doors.

| Plate | Seed | X | Z | Width | View |
|---|---:|---:|---:|---:|---|
| 7-1500 | 7 | 0 | 0 | 1500 | plan |
| 18-1500 | 18 | 0 | 0 | 1500 | plan |
| 7-300 | 7 | 155.31 | 179.74 | 300 | plan |
| 18-300 | 18 | -35.76 | 351.03 | 300 | plan |
| outpost | 7 | -627.51 | 419.71 | 130 | single and side |
| guard | 7 | -515 | 180.66 | 190 | single |
| fort | 18 | -35.76 | 351.03 | 470 | single and side |
| regiment | 7 | 155.31 | 179.74 | 700 | single |
| district | 7 | -3079.11 | -1686.22 | 1260 | single |

## Reading the data

A window returns whole parcels whose space bounds touch it. Deduplicate
by owner and ordinal within the seed. Subtract integer regions before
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
outside the stair and hoist. Empty junctions are through rooms where a
proposed work lost its plot. Surface approaches and escape headings end
in rock. No exterior passage is implied.

The data do not yet specify wall thickness, turnout curves, machinery,
drain plumbing beyond the sump, surface topography or moving door leaves.
The survey checks clear dimensions and graph access before any of those
are added. Recheck those clearances when building solids.
