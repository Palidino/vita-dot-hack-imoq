# Development

How the port is built, tested on a console and debugged. The README
covers building and installing it as a player.

## How it fits together

piney apples is a Cargo workspace. Its game crates (`piney-game`,
`piney-gs`, `piney-audio`) build without wgpu, winit, cpal or the pad
libraries when their default `window` / `gpu` / `output` features are off;
`crates/vita-step` depends on them that way, and the desktop build is
unchanged.

`vita-step` runs piney-game's `Session` from power-on, the same one the
desktop game runs. Each frame:

- the game steps on core 0;
- the frame is turned into clip-space triangles with their GS state
  (`piney_desktop::soft::batch`) and drawn through vitaGL (`gl_draw.rs`);
  models are skinned and lit on the GPU (`gl_models.rs`);
- movies skip the batch: the decoder's Y/Cb/Cr planes are converted on the
  GPU (`movie.rs`), decoded on core 2 with a helper on core 1;
- piney-audio's mixer renders on core 1 into an sceAudioOut port
  (`sound.rs`).

The game logic must stay exact: only work that is drawn and never fed back
into the game may be approximated. The Mac-side probes below check this.

## Toolchain

- [VitaSDK](https://vitasdk.org/), installed with
  [vdpm](https://github.com/vitasdk/vdpm). The port was built against
  release 2026.08 with vitaGL r1539. `env.sh` exports `VITASDK` (default
  `$HOME/vitasdk`) and puts its `bin` on `PATH`; source it in each shell.
- Rust nightly with `rust-src`: the build uses
  `-Z build-std=std,panic_abort` for `armv7-sony-vita-newlibeabihf`.
- `python3` and `ffmpeg` (the build patches the ELF's shader compiler path
  and makes the splash image).

`sh port/vita-step/build.sh` builds the VPK (title id `DHACK0003`).
`--probe` first runs `new_game_probe` on the host: New Game into name
entry, written as PNGs. The port data (event scripts and tables) is made
by piney-build from the disc image on the console at the first boot, into
`ux0:data/dothack/piney/`; delete that folder to have it made again.

vitaGL in this SDK opens `ur0:data/external/libshacccg.suprx`;
`use-ur0-shacc.py` points the ELF at `ur0:data/libshacccg.suprx`, where
ShaRKF00D puts it.

## On the console

To try a new build, copy only `port/vita-step/build/eboot.bin` over
`ux0:app/DHACK0003/eboot.bin`. LiveArea changes (icon, background) need
the VPK installed fresh: delete the bubble first, since an update over the
app copies only the icon into the LiveArea's cache.

[vita-agent-use](https://github.com/shoui520/vita-agent-use) launches the
app, uploads files and reads its stdout over Wi-Fi. Close the app before
uploading over its eboot. Its own `AGENTS.md` covers pairing.

`vita-step` prints its step, batch and GL times every 300 frames, with the
worst frame, the frames over budget and free memory.

### Flag files

Empty files in `ux0:data/dothack/` change how `vita-step` starts. Keep the
ones not in use somewhere else (`ux0:data/dothack/flags/`).

| File | Effect |
| --- | --- |
| `narrow` | The World in 4:3 instead of widescreen |
| `opening` | Boot straight into the Mac Anu opening cutscene |
| `town` | Boot into Mac Anu with Kite running forward (a repeatable walk for timing) |
| `playtown` | Boot into Mac Anu under your own control (for trying the controls); after `town` |
| `field` | Boot into story area 14's field with Kite running forward (the field's distance blur draws every frame); before `town` |
| `shot` | Write the screen as raw 960 x 544 RGBA to `ux0:data/dothack/shot-000300.rgba` and `-000600.rgba` (`screen capture` sees nothing once vitaGL draws); `ffmpeg -f rawvideo -pix_fmt rgba -s 960x544 -i shot-000300.rgba shot.png` |
| `noreads` | Primitives that read back the screen (blurs, the menu's noise) not drawn, for timing them |
| `noshadows` | No shadows (for timing them); `noshadows-skip1`, `-skip2` and `-skip3` keep them but skip drawing the volumes, the darkening, or both |
| `bench` | At boot, time plain operations and 150 opening frames; per-frame profiling lines; draw one frame of each model kind on the GPU and the CPU and print the pixels that differ |

## Checks on the host

The examples in `crates/vita-step/examples/` run the same code on a PC:

| Example | What it checks |
| --- | --- |
| `step_profile` | The town walk's game state, to compare across changes; `FIELD=N` in a field, `batch gpubatch` to time the Vita's batch too. Run it long and profile it with macOS `sample PID 15` |
| `batch_probe` | A digest of the batched frames |
| `bench` | The host side of the console's `bench` run, with the same digests |
| `field_probe` | `gl_draw` beside the wgpu renderer in the town (OSMesa); `FIELD=N` in story area N's field, `OPENING=1` in the opening cutscene; `WHY=N` lists frame N's models and what they carry (edits, morphs) |
| `read_probe` | Primitives that read back the screen (the menu's noise, the fields' depth shades) against the CPU GS (OSMesa) |
| `effects_probe` | Which screen-reading effects, shadows and fog a scene uses (`town`, `opening`, `title`, `field:N`) |
| `gl_probe` | `gl_draw` against the CPU GS (OSMesa, `--features osmesa`) |
| `movie_probe` | Digests of every movie picture and its sound; `STREAM=1` reads as the console does |
| `movie_gl_probe` | The GPU colour conversion against the CPU's (OSMesa) |
| `sound_probe` | The session's sound through the mixer, as a WAV |
| `wide_probe` | How much geometry the game sends past the 4:3 frame |

The OSMesa probes need Mesa (`LIBRARY_PATH=/opt/homebrew/lib` with
Homebrew on macOS).

`vita_view` (Mac only) plays the game live in a window through the Vita's
drawing code (`gl_draw`, `gl_models`, `gl_shadows`, `movie`, the
widescreen rules) on the Mac's GPU, with sound, the keyboard and pads:

```sh
cd piney_apples && cargo run -p vita-step --example vita_view --release -- ../disc/infection.iso
```

`START=town|opening|field|story:N` starts as the flag files do; `Z` turns
widescreen off and on, `P` writes a screenshot, `SHOTS=N,M` at those
frames. The memory card is `piney_apples/work/vita-view/<disc>/card`. It
draws into a 960 x 544 framebuffer (`gl_draw::SCREEN_FRAMEBUFFER`) shown
scaled, in a legacy OpenGL 2.1 context made with AppKit directly (glutin
offers only the core profiles, where GLSL 1.20 and the fixed-function
calls fail). The picture reaches the window as a textured quad, with the
window's own framebuffer bound at the swap: Apple's OpenGL showed nothing
(the window's grey) for a `glBlitFramebuffer` into it, or with another
framebuffer bound when the buffer is flushed. Its speed is the Mac's, not the Vita's, and vitaGL's own
faults don't show in it.

## Things learned the hard way

- newlib's `off_t` is 32-bit: std's seek and metadata wrap past 2 GiB, so
  the disc is read with sceIo's 64-bit calls (`piney_data::disc_file`).
- The newlib heap is set to 192 MB (`_newlib_heap_size_user`); the default
  is 128 MB. Large single allocations fail once the heap has fragmented:
  movies are streamed from the disc rather than read whole.
- newlib's malloc takes a kernel lock (about 1 µs a call): small blocks
  come from `small_alloc.rs`.
- vitaGL's GLSL `int()` rounds rather than truncates: use `int(floor(x))`.
- vitaGL crashed linking a fragment shader that took `floor` of a varying
  for texel coordinates.
- A mid-frame copy of the picture (the towns' water) is a vitaGL
  `glBlitFramebuffer`, which ends the GPU scene. GXM drops the depth
  buffer at a scene's end unless told to store it and load it in the
  next scene (`gl_draw::keep_depth`); without that every depth-tested draw
  after the copy disappeared.
- A fragment shader with `discard` turns off the GPU's hidden-surface
  removal: the model shaders come in a variant without the alpha test.
- vitaGL draws the screen upside down and its `glFrontFace` only changes
  culling, so which winding counts as a front face for the two-sided
  stencil is the reverse of desktop GL's. The shadow volumes test for a
  count that is not 0, not one above 0.
- Moving the shadows' per-object matrix work out of the step and off the
  CPU mattered more than draw calls: merging ~100 volume draws into ~5
  saved nothing measurable; a 16-corner screen box per volume cost 0.9 ms.
- A copy of the screen is a vitaGL blit into a texture's framebuffer.
  The copies the game samples without their alpha are RGB textures, so
  the texture's alpha reads 1 and the blend's weight is the vertex's.
- `sceAudioOutOutput` plays from the buffer it was handed after it
  returns: alternate two buffers.
- Floating-point dependency chains are 50-75x slower than on a desktop
  CPU, and 64-bit integer division is slow on the Vita's 32-bit ARM.

## Tools

`tools/discinfo.py` prints a disc image's boot file and directory tree;
`tools/databin_scan.py` counts the gzip members in `DATA.BIN`;
`tools/subset_iso.py` makes a disc image of chosen files.
