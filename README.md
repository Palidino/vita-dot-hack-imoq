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
- Much of the game past the first town has not been played on the Vita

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
