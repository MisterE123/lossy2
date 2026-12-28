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

The other places in the list (The Undercity, Rooms of Darkness, The Poolrooms, The Shore, The Rig, The Lot, The High Meadow, More Forest Than Fits, The Trailer Park, The School, The Play Castle, The Library, The House of Stairs) are early sketches and will be made anew.

This is work in progress. Expect rough edges. What is known to be wrong stands in the [issues](https://github.com/MisterE123/lossy2/issues), what is new in [CHANGES.md](CHANGES.md).

## The plan

*Everything in this section is planned, not built, unless it says otherwise. It is written down so that you can see where this is going.*

**You are walking through a memory.** Whose it is, nobody says. There is no way out through the world, however far you go. But there is something to find, and there is an end.

### Levels that lead into each other

Each level is endless and made by rule. Between them there are ways that go to the same two spots every time, and you can always come back. There are no loading screens: a way is something you *do*, and the next level loads meanwhile. You row out into the fog, climb down a well, ride a freight lift, follow a fence through a dark mist until its posts turn into lampposts, or lose your footing in a tiled hall that tips a little more with every step. Things from the other side lie around near each way, if you look.

| Level | Leads to |
|---|---|
| **The Caves** | The Shore, The Complex, The Night Aquarium, The Rig, The Undercity, More Forest Than Fits, The High Meadow, The House of Stairs, The Library, Rooms of Darkness |
| **The Shore** | The Caves, The Night Aquarium, The Rig, The Undercity |
| **The Complex** | The Caves, The Rig, The Poolrooms, The Lot, More Forest Than Fits, The School, The Library |
| **The Night Aquarium** | The Caves, The Shore, The Rig, The Poolrooms, The Play Castle, The School |
| **The Rig** | The Caves, The Shore, The Complex, The Night Aquarium |
| **The Poolrooms** | The Complex, The Night Aquarium, The Undercity, The House of Stairs, The Play Castle |
| **The Undercity** | The Caves, The Shore, The Poolrooms, The Lot, The High Meadow |
| **The Lot** | The Complex, The Undercity, The High Meadow, The Play Castle, The Trailer Park |
| **More Forest Than Fits** | The Caves, The Complex, The Library, The Trailer Park |
| **The High Meadow** | The Caves, The Undercity, The Lot, The Trailer Park |
| **The House of Stairs** | The Caves, The Poolrooms, The Library, Rooms of Darkness |
| **The Play Castle** | The Night Aquarium, The Poolrooms, The Lot, The School |
| **The School** | The Complex, The Night Aquarium, The Play Castle, The Library, Rooms of Darkness |
| **The Library** | The Caves, The Complex, More Forest Than Fits, The House of Stairs, The School |
| **The Trailer Park** | The Lot, More Forest Than Fits, The High Meadow |
| **Rooms of Darkness** | The Caves, The House of Stairs, The School |

### Dangers that belong to the place

Most levels have no monsters, and nothing hunts you. A place has its rules, and you learn to read them: silt that starts to move before high water, crickets that fall silent, machines that keep to their timetable, a gust that comes in a rhythm on a rusted walkway, the giant webs in the forest. There are no bars on the screen. When you are cold, your breath smokes and your lamp trembles.

**When you die,** you are back at your last checkpoint. Die again soon after, and it is the one before that. A rescue key takes you back to a recent checkpoint too, at a price.

### What the whole game shares

- **One water:** the same physics for cave rivers, floods, the open sea, pools and tanks.
- **A real body:** it squeezes, gets stuck, swims, slips, and wears and carries things that change how it moves.
- **Life:** bats, salamanders, spiders and blind fish in the caves, then the sea, the jungle and the aquarium.
- **Two people at most:** an expedition with one friend, by invite code, without a server, with voice.
- **Quiet learning:** what you see is formed the way it is in nature, and nobody lectures you about it.

### In this order

1. **The Caves** (playable now), with the open sea ringed by sea caves coming in the next version.
2. Better springs, white water, ice, flowstone, plants and cave life; the new body and climbing.
3. **The Complex** and **The Night Aquarium**, both begun, and the first way between levels: a mine.
4. The other levels, one after the other, and with them what there is to find.

### Spoilers

<details>
<summary>What it is all about, and how it ends. Open this only if you want to know.</summary>

**The memory is a dream,** and what you can do is wake up. The game itself never says so.

**Ordinary things from one bedroom** lie scattered through the levels: an alarm clock, a pair of reading glasses, a house key, a mug. Each is just where you would expect it, and yet it stands out: everything around it is old, and it is from this morning. No list, no counter and no marker leads you to them.

**The bedroom keeps coming back.** You find the same room again and again, made from whatever the level is made of. What you have found stands in its place there. A child's drawings show what still belongs where.

**The end:** when the room is complete, you can lie down in the bed, and you wake up. Nobody has to take it. You can also get up and walk on, and the world stays in your list afterwards.

</details>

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
