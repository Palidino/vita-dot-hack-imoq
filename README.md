# vita-dothack

PS Vita homebrew setup on this Mac. The toolchain lives outside this tree. The big checkouts, and the game disc, are gitignored.

## .hack//Infection

The North American PS2 disc is `/Users/palidino/Home/vita-dothack/disc/infection.iso` (moved off the repo root). It is 2598567936 bytes. The volume was created `2002082813000000` (+09:00), and `SYSTEM.CNF` is:

```
BOOT2 = cdrom0:\SLUS_202.67;1
VER = 1.00
VMODE = NTSC
```

That is .hack//Infection, serial SLUS-20267, version 1.00. The boot ELF is `SLUS_202.67` (19223388 bytes). Game data is the usual layout: `DATA/DATA.BIN`, `STREAM/`, `PSS/`, `VOICE/`, `VOICE_E/`, and `MODULES/`.

The Vita cannot run that ELF. There is no PS2 emulator on this port. The game logic to retarget is [piney_apples](https://github.com/Toyz/piney_apples) (MIT OR Apache-2.0), which already plays this disc through to the staff roll. Its `piney-draw` crate is only the frame the game hands the GS: a 512×448 buffer, uploads, and draw commands, with no GPU library. `piney-gs` is the piece that turns those frames into pixels, and it is the piece that uses wgpu. The Vita presenter replaces `piney-gs`, not the game. wgpu stays on the desktop. [vkvita](https://github.com/DrDecki/vkvita) is a poor fit for that crate: it is a Vulkan 1.0 subset, GPL-3.0, with no compute shaders, and wgpu 30 wants more than that.

The Vita build is `vita-step`, the crate `crates/vita-step` in the piney_apples checkout (`.src/piney_apples`). It runs piney-game's own `Session` from power-on, the same mother task the desktop game runs: the logos, the title, and on New Game or Load the desktop's setup (the ALTIMIT boot stream, event 1, name entry), then the desktop, the board and The World. piney-game, piney-gs and piney-audio build without wgpu, winit, cpal or the pad libraries when their `window` / `gpu` / `output` features are off, which is how `vita-step` depends on them; the desktop program builds as before with the defaults. Each game frame is turned on the CPU into clip-space triangles with their GS state (`piney_desktop::soft::batch`: texture, blend as GL factors, alpha test with its fail mode as one or two passes, Z test and write, scissor) and drawn by the GPU through vitaGL (`crates/vita-step/src/gl_draw.rs`, plain fixed-function GL). Textures are uploaded once and kept on the GPU. Not drawn yet: effects that sample the frame buffer (blurs, screen transitions), the shadow pass, and fog. There is no sound yet. The game keeps its own clock: one game frame per vblank on the title and desktop (`frameRate` 1), one every two in the field. Every 300 frames `vita-step` prints its step, batch and GL times to stdout.

On the memory card, under `ux0:data/dothack/`: `infection.iso` (the whole disc, copied once), `piney/` (the port data piney-build makes from the disc: the event scripts as `EVENTS.EVS`, read through `PINEY_HOME`), and `card/` (memory card slot 1, made at start). L + R + SELECT + START quits; START alone is the game's.

`sh port/vita-step/build.sh` builds `port/vita-step/build/infection-step.vpk` (nightly Rust with `-Z build-std` for `armv7-sony-vita-newlibeabihf`, then `use-ur0-shacc.py`, `vita-elf-create`, `vita-make-fself`, `vita-mksfoex`, `vita-pack-vpk`) and the card folder `port/vita-step/build/ux0/data/dothack/`. `param.sfo` title id is `DHACK0003`, version `00.04`. `--probe` first runs the same loop on the Mac (`cargo run --release -p vita-step --example new_game_probe`), which steps through New Game into name entry and writes PNGs. `examples/gl_probe.rs` draws the same batches through Mesa's OSMesa beside the CPU GS's picture (`--features osmesa`, Linux). `tools/subset_iso.py` makes a disc image of chosen files, for checks where the whole disc cannot go. vitaGL in this SDK opens `ur0:data/external/libshacccg.suprx`; `use-ur0-shacc.py` points the ELF at `ur0:data/libshacccg.suprx`, which must be on the console. The files left in `port/vita-step` from the title-only stepper (`src/`, `Cargo.toml`, the patches and `game.iso`) are not used by the build.

`tools/discinfo.py` reprints the boot file and the directory tree. `tools/databin_scan.py` counts the gzip members in `DATA.BIN`. Neither writes assets out.

```sh
python3 tools/discinfo.py "$HOME/Home/vita-dothack/disc/infection.iso"
python3 tools/databin_scan.py "$HOME/Home/vita-dothack/disc/infection.iso"
. "$HOME/Home/vita-dothack/env.sh"
cmake -S "$HOME/Home/vita-dothack/port/presenter" -B "$HOME/Home/vita-dothack/port/presenter/build"
cmake --build "$HOME/Home/vita-dothack/port/presenter/build"
```

The console is not needed yet. When a VPK actually loads game data, the Vita side is: firmware 3.65 with taiHEN, VitaShell on the same Wi-Fi as this Mac, and FTP (Select in VitaShell shows the address). The vita-agent plugins already built in this tree are optional and only matter once that bridge is worth pairing.

## VitaSDK

Installed with [vdpm](https://github.com/vitasdk/vdpm) into `/Users/palidino/vitasdk`. `/usr/local` is not writable here, so the SDK is not under `/usr/local/vitasdk`.

`vdpm status`:

- Release 2026.08, sequence 2026111891
- Toolchain `sdk-snapshot-20260825.611.1` (built 2026-08-25)
- `arm-vita-eabi-gcc` 15.2.0
- vita-toolchain `c527abce028df33f5281e9ed4994c25fcef53c7d` (from `$VITASDK/version_info.txt`)
- Installed packages: `vitasdk-core` 2026.08.1-1, `vdpm` 0.1.3-1, `taihen` 0.11-1, `zlib` 1.4-1, `libk` 0.0.0.r8.gcb74521-1, `vitaGL` 0.0.0.r1539.gee07531-1 (plus `vitaShaRK`, `SceShaccCgExt`, `libmathneon`)

`taihen`, `zlib`, and `libk` were added so psp2-tooling and vita-agent-use can link. The vdpm checkout used for bootstrap is `/Users/palidino/Home/vita-dothack/.src/vdpm`.

Login shells pick this up from a marked block at the end of `~/.zprofile`. It only sources the env file:

```sh
. "$HOME/Home/vita-dothack/env.sh"
```

That exports `VITASDK=$HOME/vitasdk` and prepends `$VITASDK/bin` to `PATH`. Open a new terminal, or source that file in the current one.

Host packages installed with Homebrew for this setup: `wget` (the macOS package named in the VitaSDK install docs; `cmake`, `git`, and `make` were already present) and `libusb` (for pyusb). Installing `wget` also upgraded a few Homebrew dependencies and pointed `/opt/homebrew/opt/openssl` at openssl@4. openssl@3 is still installed beside it.

## Hello sample

Upstream `hello_world` from [vitasdk/samples](https://github.com/vitasdk/samples), copied to:

- `/Users/palidino/Home/vita-dothack/samples/hello`
- `/Users/palidino/Home/vita-dothack/samples/common` (debug screen used by that sample)

Built package:

`/Users/palidino/Home/vita-dothack/samples/hello/build/hello_world.vpk` (52994 bytes)

Rebuild:

```sh
. "$HOME/Home/vita-dothack/env.sh"
cmake -S "$HOME/Home/vita-dothack/samples/hello" -B "$HOME/Home/vita-dothack/samples/hello/build"
cmake --build "$HOME/Home/vita-dothack/samples/hello/build"
```

Copy the VPK to the Vita with VitaShell and install it. Nothing was copied to a console.

## psp2-tooling

`/Users/palidino/Home/vita-dothack/psp2-tooling` (https://github.com/Grarak/psp2-tooling)

The README's build steps were run:

- `psp2-tooling/build/retail-cp/retail-cp.skprx` (23869 bytes)
- `psp2-tooling/build/retail-modules/` (`*-retail.skprx` plus `manifest.json`)

`port_modules.py` expects `dbgusb.elf` and the other names in its table. This dump names them `dbgusb.skprx.elf`. Symlinks with the names the script wants are in `psp2-tooling/build/kd-names`, pointing at `/Users/palidino/Home/vita-dothack/modules/365-kd`.

Rebuild (the output directory must not already exist):

```sh
. "$HOME/Home/vita-dothack/env.sh"
cmake -S "$HOME/Home/vita-dothack/psp2-tooling/retail-cp" -B "$HOME/Home/vita-dothack/psp2-tooling/build/retail-cp"
cmake --build "$HOME/Home/vita-dothack/psp2-tooling/build/retail-cp"
rm -rf "$HOME/Home/vita-dothack/psp2-tooling/build/retail-modules"
python3 "$HOME/Home/vita-dothack/psp2-tooling/retail-cp/port_modules.py" \
  --modules "$HOME/Home/vita-dothack/psp2-tooling/build/kd-names" \
  --out "$HOME/Home/vita-dothack/psp2-tooling/build/retail-modules"
```

`pyusb` 1.3.1 is installed for `/Library/Frameworks/Python.framework/Versions/3.13/bin/python3`, which is the `python3` login shells run. That covers `devkit_console.py` and `deci4p_host.py`. They still need the Vita on USB. `unwind_snapshots.py` imports libdw from elfutils; that library was not installed. The rest of the Python tools use the standard library.

Putting `retail-cp.skprx` and the `*-retail.skprx` files on the Vita (`ur0:tai/`, `*KERNEL` in `config.txt`, reboot) is still manual. The upstream README describes what that plugin changes, including development-mode switches.

## 3.65 modules

`/Users/palidino/Home/vita-dothack/modules/365-kd`

Files from https://github.com/LiEnby/psvita-elfs branch `365-TOOL`, path `os0/kd`, taken with a shallow sparse checkout and copied here. 132 files, about 8.3 MB. They are decrypted DevKit ELFs (`*.skprx.elf`), not a second git checkout.

## vita-agent-use

`/Users/palidino/Home/vita-dothack/vita-agent-use` (https://github.com/shoui520/vita-agent-use)

This checkout has no MCP server and no MCP config. The bridge is the Vita plugins plus a long-lived PC process. `serve` holds the TLS connection and a Unix socket under the config directory's `pc/server/`. The CLI talks to that socket while `serve` is running, and talks to the Vita directly when it is not. Upstream `AGENTS.md` says to start every session by running `serve` and checking `server status`. The same `./vita-agent` commands are what an agent in Cursor, Claude, Codex, or Gemini is expected to call. There is nothing to register as an MCP tool.

PC-side dependencies: Python 3 and `cryptography` 51.0.1, installed for the same Framework Python as pyusb. Homebrew's `/opt/homebrew/bin/python3` is externally managed and does not have these packages.

One-time setup, after the plugins are on a 3.65 Vita with VitaShell:

```sh
cd "$HOME/Home/vita-dothack/vita-agent-use"
python3 client/vita_agent.py bootstrap
export VITA_AGENT_CONFIG_DIR="/absolute/path/chosen-in-bootstrap"
python3 client/vita_agent.py session pair   # tap OK on the Vita
python3 client/vita_agent.py serve
```

`bootstrap` is interactive. It asks for a directory (that directory holds `config.json` and `pc/`), the Vita's IP, and a display name. It can read `ur0:tai/config.txt` over VitaShell FTP. It does not write to the Vita. `VITA_AGENT_CONFIG_DIR` must be that directory, not the JSON file. `./vita-agent serve` is the same as `python3 client/vita_agent.py serve`. Leave `serve` running. Stop it with Ctrl+C after any dump or run has finished. There is no `server stop` command.

Plugins produced by the build:

- `vita-agent-use/build/vita_agent_kernel.skprx` (25366 bytes)
- `vita-agent-use/build/vita_agent_loader.suprx` (8881 bytes)
- `vita-agent-use/build/vita_agent_shell.suprx` (313097 bytes)

Copy those three to `ur0:tai/`, add `ur0:tai/vita_agent_kernel.skprx` under `*KERNEL` and `ur0:tai/vita_agent_loader.suprx` under `*main`, and reboot. The loader starts the shell runtime, so `vita_agent_shell.suprx` is not listed in `config.txt`.

The upstream `cmake -S . -B build` line does not select the Vita toolchain, and the TLS code is compiled only when `VAU_MBEDTLS_SOURCE` is set. This build used Mbed TLS 3.6.7 at `/Users/palidino/Home/vita-dothack/.src/mbedtls-3.6.7`. `vita-elf-create` in this SDK refused to pack `vita_agent_shell` until the first LOAD segment had a gap before the next one (`Cannot allocate 3452 bytes for SCE data`). `src/link_pad.c` is a local file of `0x5e0` rodata bytes, and `CMakeLists.txt` adds it to `vita_agent_shell`. Both changes are only in this clone.

Rebuild:

```sh
. "$HOME/Home/vita-dothack/env.sh"
cmake -S "$HOME/Home/vita-dothack/vita-agent-use" -B "$HOME/Home/vita-dothack/vita-agent-use/build" \
  -DCMAKE_TOOLCHAIN_FILE="$VITASDK/share/vita.toolchain.cmake" \
  -DVAU_MBEDTLS_SOURCE="$HOME/Home/vita-dothack/.src/mbedtls-3.6.7" \
  -DCMAKE_BUILD_TYPE=Release
cmake --build "$HOME/Home/vita-dothack/vita-agent-use/build" --parallel
```

## Still on you

- A 3.65 Vita with Ensō and taiHEN, for retail-cp and vita-agent-use. No plugin or VPK was installed on a device.
- VitaShell, for FTP during `bootstrap` and for the first copy of plugins and the hello VPK.
- USB attached for the psp2 host tools. macOS may prompt for the device.
- elfutils libdw if you need `unwind_snapshots.py`. The psp2 README treats that as a Linux host library.
- No password prompt came up. Xcode Command Line Tools were already installed.
