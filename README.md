# Lossy 2

A first-person walk through endless places that a half-forgotten memory kept. It is a native program written in Rust, and everything you see is drawn as Gaussian splats.

![A cave river](pictures/river.jpg)

| | |
|---|---|
| ![A pool between stalagmites](pictures/pool.jpg) | ![Hanging dripstone](pictures/dripstone.jpg) |
| ![A cave in glacier ice](pictures/ice.jpg) | ![A dry passage](pictures/passage.jpg) |
| ![A flooded passage](pictures/flooded.jpg) | ![A forgotten show cave with its lights on](pictures/show-cave.jpg) |

*Pictures from version BB, straight out of the program.*

**No captured splats, photographs, 3D models or recordings are in this program** (the only pictures are public-domain paintings on the walls of one house). Every place is described by rules in the source. The program turns those rules into solid shapes and then into splats, on your graphics card, while you walk. That is why the places do not end.

## Download

**[The newest version for Windows](https://github.com/MisterE123/lossy2/releases/latest)**: unpack the zip into a folder of its own and start the program. It needs a graphics card with Vulkan or Direct3D 12. It is made on an RTX 3090; smaller cards have not been tested. The first start takes some minutes, because the shaders are compiled.

## Going into a real cave

This is a game, and nothing in it teaches caving. Real caving can be very dangerous: **never attempt it alone or with amateurs.** With experienced cavers it is safe and a lot of fun. The way in is a *grotto*, a local caving club that takes beginners along, lends or explains the equipment, and looks after its caves. In the United States, the [National Speleological Society](https://caves.org) lists them; most other countries have clubs of their own.

## Where it stands

At present all work goes into **The Caves**: endless limestone caves with rivers, lakes and springs that flow and flood, mazes, shafts, lava tubes, gypsum and marble caves, ice, forgotten show caves. Everything stands where a cause put it: water, cracks, time.

Next come the open sea ringed by sea caves, then The Complex and The Night Aquarium. The other places in the list (The Undercity, Rooms of Darkness, The Poolrooms, The Shore, The Rig, The Lot, The High Meadow, More Forest Than Fits, The Trailer Park, The School, The Play Castle, The Library, The House of Stairs) are early sketches and will be made anew.

This is work in progress. Expect rough edges. What is known to be wrong stands in the [issues](https://github.com/MisterE123/lossy2/issues), what is new in [CHANGES.md](CHANGES.md).

## Building it

You need a recent Rust toolchain.

```
cargo run --release
```

Every push is built and tested by GitHub. `tools/card_tests.txt` names the tests that need a real graphics card; they are run at home before a version goes out.

## Keys

| Key | What it does |
|---|---|
| W A S D, mouse | walk, look |
| Shift | run |
| Space | jump; hold it against rock to climb |
| C or Ctrl | stoop |
| Z or X | crawl |
| F | torch |
| V | survival (on your own feet) or creative (fly where you look, through rock too; Space up, C down) |
| F5, F9 | set a checkpoint; the list of all of them (also in the Esc menu) |
| Page Up, Page Down, 1 to 9, 0 | go to another place |
| M, minus, equals | sound off, softer, louder |
| Esc or Tab | list of places |

## Licence: noncommercial

- **Code** (`src`, `shaders`, `tools`, `build.rs`): [PolyForm Noncommercial 1.0.0](LICENSE).
- **Everything else** (pictures, texts, notes, and pictures or films made with the program): [CC BY-NC 4.0](LICENSES/CC-BY-NC-4.0.txt).
- **Lettering** in `assets`: DejaVu Serif Condensed, under [its own licence](LICENSES/DejaVu-fonts.txt).

Some of the Gaussian-splat captures we learned from are shared for noncommercial use only. Nothing was copied from any of them: we looked at their preview pictures on SuperSplat to learn about light, wear and proportion. We chose a noncommercial licence for the whole project out of respect for the way they were shared.

## Thanks

To the people who capture real places and share them. Every capture we studied, with its author, link and licence, is listed in [refs/CREDITS.md](refs/CREDITS.md).
