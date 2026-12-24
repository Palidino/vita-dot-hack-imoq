# .hack//IMOQ for the PS Vita

A native PlayStation Vita port of the four .hack games (PS2, 2002-2003):
**.hack//Infection**, **Mutation**, **Outbreak** and **Quarantine**, played
from your own copies of the games. Infection is the furthest along; the
other three are in early testing.

There is no emulation here. The game runs on
[piney apples](https://github.com/Toyz/piney_apples), a Rust rewrite of the
.hack games' engine that plays the original discs. This project builds that
engine for the Vita, and draws, plays sound and reads input with the
Vita's own hardware. No game data ships with it: the game is read from your
disc images at run time.

## Status

Early and in progress. Working on a real console:

- The logos, the opening movie and the title (movies at 60 fps)
- New Game: the ALTIMIT boot sequence, name entry and the desktop
- The World: the Mac Anu town and its cutscenes at 30 fps, in widescreen
  (the HUD moves to the screen's edges), with fog, the towns' water, the
  characters' shadows and the effects that read back the screen (the
  fields' distance blur, the menu's screen noise)
- Music, sound effects and voices
- Saving and loading

Not done yet:

- The fields hold 30 fps with little to spare; busier ones may not

## What you need

- A PS Vita or PS TV with [HENkaku / Ensō](https://vita.hacks.guide/)
  (taiHEN) and [VitaShell](https://github.com/TheOfficialFloW/VitaShell)
- `libshacccg.suprx` at `ur0:data/libshacccg.suprx`, which vitaGL needs to
  compile shaders. [ShaRKF00D](https://github.com/OsirizX/ShaRKF00D)
  extracts it on the console.
- A disc image (`.iso`) of the North American **.hack//Infection**
  (SLUS-20267), dumped from a disc you own. It is about 2.6 GB.
- Optionally, the later parts, which are in early testing: **.hack//Mutation**
  (SLUS-20562, about 3.7 GB), **.hack//Outbreak** (SLUS-20563, 3.8 GB) and
  **.hack//Quarantine** (SLUS-20564, 4.5 GB). Each needs Infection's disc
  image beside it.
- Free space on the memory card for the images you copy, plus a few MB

## Building

There are no prebuilt releases yet. The build runs on macOS; Linux should
work but has not been tried.

1. Install [VitaSDK](https://vitasdk.org/) and, with its package manager,
   vitaGL: `vdpm vitaGL`.
2. Install [Rust](https://rustup.rs/) with the nightly toolchain and its
   source: `rustup toolchain install nightly --component rust-src`.
3. Install `python3` and `ffmpeg`.
4. Clone this repository, edit `env.sh` so `VITASDK` points at your
   VitaSDK install, then run:

   ```sh
   sh port/vita-step/build.sh
   ```

   This writes `port/vita-step/build/dothack-imoq.vpk`. It contains
   nothing from the game.

## Installing

1. Install `dothack-imoq.vpk` with VitaShell.
2. Copy your disc images into `ux0:data/dothack/` with VitaShell (over USB
   or FTP). Any names ending in `.iso` work: the game reads which game each
   one is from the disc.
3. Start **.hack//IMOQ** from the LiveArea. With more than one disc image
   there, it asks which game to play, after the cross-save screens.

A game's first start takes longer: it makes the data it needs from your
disc image (its event scripts and tables, in `ux0:data/dothack/piney/`),
under a minute.
Saves go in `ux0:data/dothack/card/`.
If no disc image is found, or Infection's is missing for a later game, the
game says so on screen.

## Controls

The game's own controls on the Vita's matching buttons: the face buttons,
the D-pad, both sticks, Start and Select, with L and R as the PS2's L1 and
R1. The rear touch pad stands in for the rest, split into four quarters:

| Rear touch pad | Left half | Right half |
| --- | --- | --- |
| Top half | L2 | R2 |
| Bottom half | L3 | R3 |

Hold **L + R + Select + Start** to quit.

### Added controls

The port adds a few controls the PS2 games don't have. Each one only
takes over a button once you set it up or switch it on; until then the
game plays as it always did. (R3, which the games never used, is the
exception: it is the lock-on from the start.)

- **Lock-on (R3, the rear pad's bottom right):** holds the enemy you have
  targeted, so attacks go to it even with others close by. The target
  cursor turns green while locked. Press again to let go; it lets go too
  when the enemy moves out of reach. To turn the lock-on off, create an
  empty file named `ux0:data/dothack/nolockon`.
- **Items on the D-pad:** in the Items menu, hold **Select** and press a
  direction to put the highlighted item there (healing drinks, antidotes,
  scrolls; press it again to take it off). The face buttons work for this
  too, each standing for the direction in its place: triangle up, circle
  right, cross down, square left. In a field or dungeon, that
  direction then opens the menu to pick who to use it on, and the items
  you have set are listed in the screen's bottom right, each with its
  direction and how many you carry. With any item set, the D-pad no
  longer walks; the left stick still does.
- **Kite's skills on L + a face button:** in the Skills menu, hold
  **Select** and press triangle, circle, cross or square to put the
  highlighted skill there. In a field or dungeon, hold **L** and press
  that button to use it. With any skill set, L no longer turns the camera;
  the right stick still does.
- **Party orders on L + the D-pad:** Up "First Aid!", Right "Attack!",
  Down "Skills!", Left "Magic!", given to the whole party at once. Switch
  them on with **Select** on the Skill Usage page of the CHAT menu
  (square in the field).
- **While L is held**, the orders are listed at the screen's left edge
  and your skill shortcuts at its right, above the items, each with its
  button. The items are greyed out while the D-pad gives orders.
- **Sprint (R):** switch it on with **Select** in the Option menu
  (Start). Then hold **R** out of battle, in towns too, to run 1.5 times
  as fast. Out of battle, R then no longer turns the camera; in battle
  it works as before.

### Learned skills

Like the arts in .hack//G.U., Kite can keep the skills his equipment
teaches instead of having to wear the piece. Every weapon and piece of
armour he carries or wears, and could equip, adds its skills to a list
he keeps for good. That covers pickups, chests, shops and trades, not
just equipping. The list keeps growing whether the option is on or
off. Switch it on with **Start** in the Option menu: the Skills menu then
holds every skill learned so far, each on its own page (Repth under
Recovery and so on), as well as what his equipment gives now. Pages
longer than the window scroll. They are sorted by element, then
single target before area, then level and SP, with each element's
summons last. **Start** in the Skills menu puts the best of each
element's single-target and area skills (the highest level) at the top
of the page, then each element's best summon, then the rest. Off, the Skills menu is the game's. Only
Kite learns this way; the party keeps the game's rules. A new game of
the next volume starts with the previous volume's learned skills.

The shortcuts, switches and learned skills are kept per game, in that
game's save folder (`piney-settings.txt`). With cross saves they travel
with your saves: a change to them goes up with your next save, and comes
down on another console with that save.

### Other changes

- **Fortune Wire at hand:** opening a trapped chest with a Fortune Wire in
  your bag uses the wire first, so the trap never goes off. Without a
  wire, the chest opens as it always did. (From piney apples, where it is
  an option; here it is always on.)
- **A bigger bag:** Kite carries up to 90 items instead of 40, as in the
  .hack//G.U. remaster (party members keep 40). Items past the 40th are
  saved in the file beside the save slot (`dhdataNN.rules`), so the slot
  itself stays as the game writes it. They carry over to the next
  volume. If that file is lost, items 41-90 are lost with it.

To play The World in 4:3 instead of widescreen, create an empty file named
`ux0:data/dothack/narrow`.

## Repository layout

- `piney_apples/`: the game engine (a fork of
  [piney apples](https://github.com/Toyz/piney_apples)). The Vita runner is
  its crate `crates/vita-step`.
- `port/vita-step/`: the Vita build script and the LiveArea art
- `tools/`: small scripts for looking inside the disc image
- `docs/development.md`: setting up, testing on a console and debugging

## Credits

- [piney apples](https://github.com/Toyz/piney_apples) by Toyz: the engine
  this port runs, which does all the work of playing the game
- [vitaGL](https://github.com/Rinnegatamante/vitaGL) by Rinnegatamante:
  OpenGL on the Vita's GPU
- [VitaSDK](https://vitasdk.org/) and its contributors: the toolchain
- [vita-agent-use](https://github.com/shoui520/vita-agent-use): launching
  and debugging the port on a console during development
- The Vita homebrew scene behind HENkaku, Ensō, taiHEN, VitaShell and
  ShaRKF00D

.hack//Infection, Mutation, Outbreak and Quarantine are © CyberConnect2 and
Bandai Namco. This project is not affiliated with or endorsed by them, and
contains none of the games' data.

## License

This repository's own files (everything outside `piney_apples/`) are
released into the public domain under the [Unlicense](LICENSE): use them
for anything, no conditions.

piney apples (`piney_apples/`) is licensed under MIT OR Apache-2.0 (see
`piney_apples/LICENSE-MIT` and `piney_apples/LICENSE-APACHE`).
