# Lossy 2

A first-person walk through endless places that a half-forgotten memory kept. It is a native program written in Rust, and everything you see is drawn as Gaussian splats.

![The Poolrooms](pictures/poolrooms.jpg)

| | |
|---|---|
| ![The Library](pictures/library.jpg) | ![The House of Stairs](pictures/house-of-stairs.jpg) |
| ![The Undercity](pictures/undercity.jpg) | ![The Complex](pictures/bunker.jpg) |
| ![The Rig](pictures/rig.jpg) | ![The Night Aquarium](pictures/aquarium.jpg) |

**No captured splats, photographs, 3D models or recordings are in this program** (the only pictures are public-domain paintings on the walls of one house). Every place is described by rules in the source. The program turns those rules into solid shapes and then into splats, on your graphics card, while you walk. That is why the places do not end.

This is work in progress. Expect rough edges.

## The places

The Caverns, The Complex, The Undercity, Rooms of Darkness, The Night Aquarium, The Poolrooms, The Shore, The Rig, The Lot, The High Meadow, More Forest Than Fits, The Trailer Park, The School, The Play Castle, The Library, The House of Stairs.

## Building it

You need a recent Rust toolchain and a graphics card with Vulkan or Direct3D 12. It is developed on an RTX 3090 under Windows. Smaller cards have not been tested.

```
cargo run --release
```

The first start of each place takes a while, because its shaders are compiled. Some checks can be run without opening a window: `lossy2 check`, and `cargo test --release`.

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
