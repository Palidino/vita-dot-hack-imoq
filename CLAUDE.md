# .hack//IMOQ (repo folder vita-dothack)

Porting the four .hack games (PS2: Infection SLUS-20267, Mutation 20562,
Outbreak 20563, Quarantine 20564) to the PS Vita; Infection first. The game logic is
piney_apples (`piney_apples/`, a Rust reimplementation that plays the disc);
the Vita runner is its crate `crates/vita-step`. README.md is the public
overview; docs/development.md the toolchain, console testing and probes.
Here: VitaSDK in `~/vitasdk` (`env.sh`), psp2-tooling and vita-agent-use
cloned beside the repo (gitignored).

## State (2026-12-07, evening)

- `vita-step` runs piney-game's `Session` (title -> desktop -> The World), not
  just the title. The old build's New Game fade-to-black was the title's
  `ChangeRequest(3, 7)` going unhandled.
- piney-game / piney-gs / piney-audio build without wgpu, winit, cpal and the pad
  libraries when their default `window` / `gpu` / `output` features are off;
  vita-step depends on them that way. The desktop build is unchanged.
- Drawing is on the GPU: `piney_desktop::soft::batch` turns a frame into
  clip-space triangles with GS state; `crates/vita-step/src/gl_draw.rs` draws it
  with fixed-function GL (vitaGL on the Vita). Checked on Linux against the CPU
  GS through OSMesa (`examples/gl_probe.rs`, `--features osmesa`): title,
  ALTIMIT boot stream and name entry match.
- Done since: fog, water, shadows, frame-buffer effects (see below).
- Runs on the console (2026-12-07): logos, opening movie, title, New Game,
  the ALTIMIT stream, name entry, the desktop. Not yet into The World.
  vitaGL r1539 has every GL call gl_draw.rs uses.
- Fixed on the console: newlib's 32-bit `off_t` (std's seek/pread/metadata
  wrap past 2 GiB; `piney_data::disc_file` reads the disc with sceIo 64-bit
  calls); a GPU texture budget (`gl_draw::BUDGET`, LRU); newlib heap 192 MB
  (`_newlib_heap_size_user` in vita-step's main.rs; default is 128 MB); PSS
  demux allocates each stream once (OPENING.PSS is 73 MB, read whole).
- Batch fixes: an upload's hash once a frame, not once a prim; a file's
  texture -> CLUT table made once (`FileData::tex_cluts`; `material_texture`
  had re-read every texel of the file once a model material a frame). Same
  output (`examples/batch_probe.rs` digest), 12-40x faster on the Mac.
  CPU 444 MHz, bus/GPU 222 (`present::init`).
- Vita timings now (step/batch/gl ms): title menu 2.6/2.3/0.7 (59 fps),
  desktop 6.6/15/3.4 (40 fps), boot stream 34/9/2 (18 fps), Mac Anu opening
  cutscene 56/14/2 (12 fps). Next cost: piney-game's step in the field.
  The timing line also prints `loads` (asset reads in the batch) and a warm
  re-batch of the 300th frame.
- Models in the batch now come from `piney_gs::convert::mmat` (the wgpu
  renderer's geometry; `convert` builds without the `gpu` feature): bone and
  skin mmats through their nodes, lighting, near-plane cut, vertex edits.
  The old path drew characters wrong or not at all. Mac Anu is 33-57k model
  triangles a frame. `examples/field_probe.rs` (OSMesa, `LIBRARY_PATH=
  /opt/homebrew/lib`) draws gl_draw beside the wgpu reference in the town.
- `piney_data::field::ee` add/mul/div/from_int on 64-bit integers (were
  i128/u128, very slow on the Vita's 32-bit ARM; over half of the field
  step on the Mac profile). Bit-exact: randomized test against the 128-bit
  forms; `examples/step_profile.rs` gives identical state.
- `screen capture` gives `frame_unavailable` once vitaGL draws; read the TTY.
- 2026-12-08: characters draw in the Mac Anu opening cutscene. There it is
  step 52-68 / batch 120 (convert::mmat 91, to-GL 23) / gl 8-13 ms, ~5 fps.
  `src/bench.rs` runs at boot when `ux0:data/dothack/bench` exists (plain
  ops, then 150 opening frames; `examples/bench.rs` is the Mac's side);
  `ux0:data/dothack/opening` boots straight into that cutscene
  (`Session::new_game_opening`).
- What the bench showed: dependent float chains are ~50-75x slower than the
  Mac (f64 worse), so the batch's CPU vertex work is the cost, not one bad
  call. Fixed on the way: newlib malloc's kernel lock (1 us an alloc/free;
  `small_alloc.rs`, blocks <= 1 KB), compiler_builtins' slow memcpy
  (`aeabi_mem.rs` -> sceClib*), `clip_near`'s Vec a triangle (22k allocs a
  frame), ee add/mul/div/from_int on 32-bit ints only. Batch digest and
  step state unchanged on the Mac. `__sce_headroom` (.cargo/config.toml)
  keeps vita-elf-create from failing when the code ends near a 64 KB line.

- Mutation on the Vita (2026-12-21): a game picker after the cloud
  screens (`main.rs` `pick_disc`: the `GAMES` images beside `infection.iso`;
  one there starts at once; the last pick in `ux0:data/dothack/game.txt`,
  which the test modes play). `piney_data::store` reads a later volume's
  tables from its disc on the Vita (only Infection's are built in). The
  first start's port data shows "Preparing .hack//X" (`dialog::working`).
  Saved locations (`piney-gen/src/saved.rs`, `saved/<module>.txt`, built
  in): the carried symbols (names as Infection symbol indices), carry
  rows, each table entry's address and the statics' scene members, keyed by
  both executables and DATA.BIN's size; other discs search as before.
  `cargo run --release -p piney-build --example save_locations DISC`
  records one (needs that disc, Infection's and, for Outbreak and
  Quarantine, Mutation's: their search uses its placements). All four
  saved (2026-12-21); with them only Infection's disc is needed beside a
  later one (vita_view `NO_OTHERS=1` checks it). Mac port data 0.5-0.7 s
  each, byte-identical to the full search. Also exact speedups (flat rows in `xfer::matching_blocks`,
  a key index in `locate::by_code_window`). Port data byte-identical
  (shasum of all 31 files); Mutation's on the Vita 8+ min -> 47.6 s (Mac
  17 -> 0.46 s). Mutation's opening movie decodes 36-41 ms a picture on
  the Vita (49-56 fps; Infection's 26-29): to look at. Title, menu fade
  and static are wide (`WIDE_FITS` `title2_st1`, `title2`); the desktop
  shares Infection's `xddesk01` fits; stream 23's recap is a 4:3 picture.
  Disc images can have any `.iso` name (`main.rs` `images` tells the game
  from the disc); the port data folder is `data/<game>-<size>` (`home::
  image_data`), a folder named for the file still used where there.

## Build and deploy

- `sh port/vita-step/build.sh [--probe]` -> `port/vita-step/build/dothack-imoq.vpk`
  (nothing of the game's in it). `--probe` first runs `new_game_probe` on
  the Mac (New Game into name entry, PNGs).
- On the card, `ux0:data/dothack/`: `infection.iso` (the whole disc, the
  one file copied there), `piney/` (port data, made by piney-build from the
  disc at the first boot), `card/` (made at start). `PINEY_HOME` is set to `ux0:data/dothack/piney` by vita-step.
- Upload: VitaShell USB mode only (a Wi-Fi `fs upload` crashed the Vita), then
  vita-agent-use (`vita-agent-use/`, see its AGENTS.md: start `serve`, check
  `server status`) to launch, read stdout and debug. vita-step prints step /
  batch / GL times every 300 frames. L + R + SELECT + START quits.

- 2026-12-08 (late): models draw through vitaGL shaders (`gl_models.rs`):
  rigid, bone, skin (2 entries, 48 nodes) and morph mmats with up to two
  targets (`MORPH_TARGETS`). No mmat in the opening is converted on the
  CPU now. The opening cutscene holds 30 fps on the Vita once it has
  loaded: step 19.5, batch 2.8, gl 3.9 ms. The first 300 frames, which
  load the scene, average about 20 fps.
- Town (`ux0:data/dothack/town` flag file: `Session::new_game_in_town`,
  Kite runs straight forward, from (0, 5600) to (64, -6228) in ~600
  frames, then stands at the far end; step_profile does the same unless
  given `turn`; `LAPS=k` repeats the run for sampling). Running, frames
  300-600: 27 fps (step 17.3, batch 5.2, gl 6.7 ms; ~29 ms of work, so
  some frames miss the 33.3 ms vsync). Standing at the far end: 30 fps
  (step 15.4, batch 4.3, gl 5.7 ms).
- Pose costs cut, game state unchanged on the Mac: each track's local
  is worked out once per draw (`Animation::track_locals_at`, shared by
  `Play::instances_from` / `worlds_from`); `piney_desktop::
  EXACT_DRAW_MATRICES` (off in vita-step) multiplies matrices that are
  only drawn in native floats (`vu0::mul_matrix_native`, `draw_mul`).
  Still exact even then: the tracks' own keys and locals (`Track::at`,
  `Pose::bits`), the biggest pose cost left. The step was mostly characters'
  bone matrices (`chara::pose`) in exact EE arithmetic. `Body::draw` and
  `anm_pieces` now build the instances once (`Play::worlds_from`);
  `Actor::hand_now` walks one parent chain (`Play::world_of`,
  bit-identical to `worlds`; `PINEY_CHECK_WORLD_OF=1` asserts it).
  The step skips shadows and the water's screen UVs, which gl_draw doesn't
  draw (`piney_desktop::SHADOWS_DRAWN` and `FRAME_TEXTURES_DRAWN`, turned
  off in vita-step; game state is unchanged per the bench digest and the
  step_profile walk). **vitaGL's GLSL `int()` rounds, it doesn't
  truncate:** `int(n + 0.5)` gave n + 1 for odd n, which stretched skin
  triangles. Use `int(floor(x))`. With the bench flag file on the card,
  vita-step's `check.rs` draws a frame with each mmat kind on the GPU and
  prints the pixels that differ from the CPU picture; `field_probe`
  `CHECK=N` runs the same check on the Mac. The bench also prints
  portable digests, which should match the Mac's (the old digest can't,
  since `usize` widths differ).
- 2026-12-08 (night): the town walk holds 30 fps, no frame over the
  33.3 ms budget in frames 20-320, 300-600 or standing (worst 33.3, 29.4,
  23.4 ms; step 13.6/12.1/11.1, batch 5.9/5.2/4.5, gl 5.8/5.2/4.8). What
  did it:
  - Draw-only native floats when `EXACT_DRAW_MATRICES` is off: model
    lights (`light::light_regs_native`, check `PINEY_CHECK_LIGHTS=1`) and
    the drawn tracks (`Animation::track_locals_native`, `pose::drawn_tracks`,
    check `PINEY_CHECK_TRACKS=1`). Game state stays exact.
  - Exact but cheaper: `Play::world_of` evaluates only the node's chain;
    feet use it; `Animation::cache` keeps entry tracks and parents.
  - The session hands its frame to vita-step and gets it back
    (`set_returns_frames` / `return_frame`) instead of cloning it a frame.
  - Ahead-of-time assets: every archive inflate is noted
    (`archive::NOTE_INFLATED`); vita-step preloads the file, builds its
    meshes and uploads its textures then. Files the batch reads first
    queue in `Ahead` and are made in the frame time left before the swap.
  - Morph meshes: one base buffer plus a difference buffer per target, not
    a buffer per target pair. Skin node matrices are shared by a model's
    mmats. Alpha-tested draws skip the failing pass when no fragment can
    fail (`ONE_PASS_WHEN_NONE_FAIL`; the texture's least alpha is worked
    out when it is decoded, not when first drawn - that was a 9 ms hitch).
  - Bench-mode diagnostics (flag file `bench`): `piney_data::prof` scopes
    (16 slots) and per-frame lines for slow steps, GL, reads and preloads.
    Per-mesh scopes cost ~3 ms a frame on the Vita: keep them out of the
    batch's model loop.
  - Bench digests then (superseded, see Fields below): batch
    `8f770effa6cc9be7`; draws `5d4108eb7aaa8487`. GPU check: 0 pixels off.
- Widescreen (2026-12-08): in The World (`Session::in_area`) vita-step
  draws over the whole 960 x 544 (`present::wide_view`); the game still
  runs 4:3 and sends geometry past the frame's sides (`examples/
  wide_probe.rs`), the GL path keeps the frame's scale and stops clipping
  at its edges. 2D keeps its shape in the middle except untextured pieces
  spanning the frame (fades, flashes, bars), which span the screen.
  Title, desktop and movies stay 4:3. `ux0:data/dothack/narrow` turns it
  off. Town walk unchanged: 30 fps, gl 5.7 ms. Mode flag files not in use
  are kept in `ux0:data/dothack/flags/`.
- The field HUD goes to the screen's edges when wide: `piney_desktop::
  HUD_WIDE` (frame pixels, ~83; set by vita-step in The World) moves the
  field UI's packets by their HUD-scale anchor (left anchors left, right
  anchors right; centre and 3D-pinned ones stay), the minimap right
  (`map::area_frame`), and widens the sprite cull (`sprite.rs`) by it.
  The pixel check (`check.rs`) runs once a run: every 300 frames it held
  the screen 1.4-2.4 s, the "pauses" seen in test runs.
- Menus, the title, the desktop and The World's top page wide
  (2026-12-14, checked on the Mac and the Vita): the field's pause / menu backdrop
  (8 tiles, tinted 64 at alpha 208 over the 4:3 frame) spans the screen:
  `gl_draw::frame_layers` stretches a run of one-coloured translucent
  textured 2D triangles that together cover the frame. The title, the
  desktop and the top page (`Session::in_menus`) are drawn wide; their
  models are fitted by `piney_desktop::wide_fit` (`MeshDraw::wide_fit`,
  gl_models' `u_wide`): `Stretch` for backgrounds (the title's plane,
  patterns, code lines and New Game shatter in `title1_st1` / `title1`;
  every `xddwall*` wallpaper; `xdttopen0`'s top page parchment and the
  town picture in its hole, 351 / 356, and the Board's parchment, 343),
  `Edges` for bars (`xddesk01` 845 847 860 862, `xdttopen0` 362: vertices
  on the frame's edge go to the screen's), the rest (logos, menu labels,
  icons, the ALTIMIT wheel, the sword, the board window) as before. Model
  numbers were found by drawing each model alone (`gl_probe WIDE=1
  EACH_MODEL=N`). Not seen: the desktop's News / Data screens (event 10's
  desktop keeps to the mailer). `field_probe STORY=10` with pads reaches
  the top page (close the mail with circle twice, up, cross).
  In those menus (`Renderer::clip_frame`, set by vita-step when
  `in_menus` and not `in_scene`) whatever stays at the frame's scale -
  textured 2D, `WideFit::Frame` models - is scissored to the 4:3 frame:
  the desktop parks its unused windows just off the frame's left and the
  top page slides its words in from the right, which showed in the side
  bands. On the Vita (save in slot 1, Data01): title, DATALOAD, name
  entry, desktop with Mailer / News / Accessory / Audio / Data, top
  page, Board, Mac Anu and the field's menu backdrop all right; title
  57-60 fps, town 29.3. `shot` flag file: SELECT + SQUARE writes the
  screen (vita-agent's injected L / R never reach `present::poll`).
  Still 4:3-looking: a lighter box in the boot stream (desktop setup
  stream 2), there before this work.
  Half-pixel (2026-12-14): soft_batch puts vertices half a *frame* pixel
  right and down (GS vs GL sampling); scaled to the screen that is past
  window pixel 0's centre, so full-frame sprites (the menu backdrop,
  fades) left the window's first row and column bright. gl_draw now
  places them 7/16 of a *window* pixel in (projection translate for the
  fixed-function draws, `u_pixel` in gl_models' and gl_shadows' shaders;
  exactly 1/2 puts edges through pixel centres, which GL may leave out).
  GPU check 0 pixels off; checked on the Vita.
- LiveArea and splash: `port/vita-step/art/` holds the original pictures,
  `port/vita-step/sce_sys/` the 8-bit indexed PNGs the Vita takes (icon0
  128x128, pic0 960x544, livearea bg 840x500 and startup 280x158, with
  template.xml), made with ffmpeg's palettegen. build.sh packs them and
  `splash.rgb` (pic0 as raw RGB), which `present::splash` draws right
  after vitaGL starts until the game's first frame. LiveArea changes need
  the VPK installed (`app install`), not just the eboot - and a fresh
  install: an update over the app copies only icon0 into the LiveArea's
  cache (`ur0:appmeta/DHACK0003`), and VitaShell's Refresh LiveArea did
  not help. Delete the bubble first.
- Upstream merge (2026-12-15): piney_apples upstream `992f891` (0.1.14:
  save states, rewind, fast forward, "carry" between scenes, `Keyed` disc
  data) merged over our fork point `6f3b808`. Future syncs: a merge commit
  with upstream as second parent, `-X subtree=piney_apples`. Kept for the
  Vita, and how they fit upstream's states:
  - save states, rewind, fast forward and settings are `window`-only in
    piney-game (zstd only with them: no C build for the Vita);
  - palettes are `KeyedSync<Colours>` (Arc), so frames still cross from
    the game's thread to the drawing thread;
  - `Audio::set_streamed(true)` (vita-step and the probes) keeps BGM.BIN
    tracks fed from the disc and movie / cutscene sound let go of as it
    plays; off (upstream's default) a track is read whole, as states need;
  - draw-only data (`ShadowVolume`s, `StreamFile`'s record window, a
    worker-decoded `Movie`'s source) is skipped by serde or copied empty;
    `Movie` clones whole only when decoded in place;
  - archives kept on the disc carry upstream's `Origin` (`Gather` notes
    each member's `MemberAt`); `SceneFile::read_kept` holds `Keyed` files.
  Checked: workspace (all targets, less piney-launcher: gpui needs Xcode's
  Metal compiler), the Vita build, the memory tests; alloc_probe events 3,
  4, 10-12 (no panic, peaks 60-106 MB). Old pad files drift from the new
  logic; event 4's were made again (`record_story_4_end`). On the Vita:
  boot, logos, opening and title replays 6.5 min at 60 fps; town 30 fps;
  field 14 30.6; opening cutscene 30.1; event 4 to stream 6 in step with
  the Mac (heap peak 65 MB); event 12 to field 17 in step (97 MB); event
  10 to Mac Anu in step (30.4 fps, 65 MB). Event 12's field 17 fight runs
  18-21 fps on the Vita (step 48-55 ms): there before the merge (the Mac
  replay of frames 4800-6000: 5.8 s before, 6.1 after) - the next field
  step cost to look at.

- Cross saves (2026-12-21): `piney_apples/crates/piney-cloud` keeps the
  memory card folder in a secret GitHub gist (one gzipped base64 `.card`
  file per volume folder, `piney-cross-save.json` with hashes); linked by
  GitHub's device flow (OAuth app `Ov23lizyMnG2ucz6LzKO`, scope `gist`).
  Which way a volume goes is by hashes against the last sync
  (`synced.json`), never clocks; both changed: the player picks. Vita side
  `crates/vita-step/src/cloud.rs`: SceMsgDialog screens over the splash
  before the game starts (`src/dialog.c` shim, `vglSwapBuffers(1)`), SELECT
  held at boot for the menu; uploads ~3 s after the game's last card write
  (`piney_desktop::card::WRITES`) on a low-priority thread of the mixer's
  core (an upload 1.9 s, 60 fps held). State in `ux0:data/dothack/cloud/`.
  HTTPS is ureq + rustls + ring + webpki-roots; ring lists no "vita" for
  its ARM assembly, so `build.sh` builds a copy of the registry's ring with
  it added (`--config patch.crates-io.ring.path`, Cargo.lock put back).
  Checked on the console with the Switch port: a conflict chosen on the
  Switch, downloaded on the Vita, saved there, picked up on the Switch.
  `docs/cross-saves.md` is the porting guide.
  2026-12-23: a conflict shows each copy's furthest slot (name, level,
  play time, from the save index; `piney_cloud::conflict_text`, kept
  under ~230 bytes) and its time in the Vita's time zone (SceRtc). A
  refused token (401) offers a relink (`Cloud::relink`: same account keeps
  its gist and `synced.json`). A failed upload pauses the game under a
  Yes / No dialog (`cloud::take_warning`, checked before the swap: frames
  held, `sound::PAUSED`, the screen copied as the dialog's backdrop, then
  waits for the buttons to be let go); failures retry every minute. The
  `cloudwarn` flag file (`relink` / `offline`) fakes one 20 s in.
  SceMsgDialog's three buttons each need a label (an empty one: "Parameter
  Error : 34", no dialog).
- Port additions to play (2026-12-23, checked on the Mac, not yet on the
  Vita): R3 lock-on (`talk::LOCK_ON`, `Targeting::lock`; the cursor green
  while locked; held within 300 of Kite, any heading; `nolockon` flag file
  turns it off) and D-Pad item shortcuts (`piney-fieldui/src/quick.rs`:
  SELECT + direction in Items assigns (or SELECT + the face button
  in its place: triangle up, circle right, cross down, square left; for
  the Switch, whose SELECT is left of its pad), a direction in a field or dungeon
  opens TARGET for it and closes to the field; kept in the volume's save
  folder as `piney-settings.txt` (`quick::FILE`; the card folder's
  `piney-settings-<vol>.txt` until the first save, then moved in), which
  cross saves carry with the folder but leave out of its hash
  (piney-cloud `bundle::RIDING`: a change goes up with the next save, a
  copy without it keeps the console's); with any set the D-Pad no longer
  walks there; `Pad::dpad` tells the D-Pad from the stick's eighths).
  Skill shortcuts on L1 + a face button (same module and file: SELECT +
  face button in Skills; with any set, L1 no longer turns the camera in
  the field and the face buttons are the shortcuts' while it is held;
  refused as the Skills list refuses: town, SP, Data Drain). Window type
  2 cells 16-19 are circle, triangle, square, cross. Party orders on
  L1 + D-Pad (up First Aid!, right Attack!, down Skills!, left Magic!,
  as CHAT's Skill Usage OK gives them): off until SELECT on that page
  (square in the field opens it) turns them on, the state shown there;
  saved as `orders on` in the same file. L1 is taken from the camera
  only with the orders on or a skill set. Holding L1 then shows the
  orders at the left edge and the skills at the right, level with each
  other above the party's panels (`quick::disp_l1`, setting slots 6-7,
  draw-only `World::quick_l1`), stacked lists as the D-Pad items' is
  (`quick::list`: 7 x 14 text, two rows of 16 cells a line; the icons are
  window type 2's 16-19 and, for the D-Pad, the sheet's white triangle turned
  (`quick::triangle`, also the Items menu's marks), solid; type 2's
  20-23 are D-Pad buttons, but their points face the pad's middle, so
  they read backwards in a list); `l1_popup_shots` / `chat_orders_shots`
  (ignored tests) take screenshots. The D-Pad's items show at the
  bottom right in a field or dungeon with the panels up and no menu
  (`quick::disp_items`, setting slot 5, counts from the bag; in a wide
  view right of a third member's panel, grey while L1 gives the orders; at
  4:3 above the panels, hidden while L1 is held). Fortune Wire at hand (upstream
  `d6b87075`, applied as its diff: a merge with `-X subtree` picked the
  old fork point and conflicted everywhere): piney-rules' `fortune_wire`
  rule, off upstream, on in vita-step (`port_rules`, also vita_view);
  the action button on a trapped box uses a wire from the bag first.
  Learned skills (G.U.-style arts; `quick::learn`, every 15 frames
  from `FieldUi::run`): each skill of a piece in Kite's bag or worn that
  his job could wear (`job_weapon`'s category and level, armour 6-9) is
  kept (`known` in the shortcuts file, grows on or off; Data Drain 2-5
  left out). START in OPTION (`learned on`, line under the sprint's,
  START picture 1792,3776) puts them on Kite's Skills pages
  (`items::skill_list`, pc 0; off: the game's list exactly), sorted
  by `items::learned_order`: element (type bits, none first), single
  before area (`target_range` > 0), level (the help's "Lv. N",
  `SkillParam::shown_level`: summons 289/290's rows say 1), SP, number
  (Recovery/Support/Status carry no element; their elemental ones are
  numbered earth to darkness). START in Kite's Skills list (learned on)
  turns best first (`quick::best_first`, `best first` in the file): each
  (element, single/area) group's last goes to the top in group order,
  then each element's best summon (help ends "Summon"; summons sort
  after the rest of their element either way), the rest after; the
  cursor follows its skill. Its hint is the shortcut line's tail (`hint_box_at`'s `tail`,
  box w 30). Pages hold up to `SKILL_PAGE` (128; the game's lists 20 in
  all, Infection's twin blade could learn 27 attack, 60 magic) and
  scroll; `reverse_head`'s 32 bits only colour the first 32 rows, the
  rest coloured locally. A volume's first start takes the one before's
  list and switch (`quick::open`'s carry, `carry_into`). Tests
  `learned_skills_stay_after_the_piece_goes`, `a_learned_skill_casts`,
  `learned_skills_shots` (ignored). Field out-of-battle attack skills are
  greyed by the game itself (no enemy in reach).
  Upstream's other commit since our sync (minimap size, desktop only)
  is not taken. R1 sprint: off until SELECT in START's OPTION list
  (line under the list; `sprint on` in the shortcuts file); then R1
  held out of battle and out of the menus (towns too) makes Kite's
  `speedValue` at least 1.5 (`kite::SPRINT`, a Speed Charm's 1.75 not
  stacked; `kite::Input::sprint` from `World::set_sprint` via the
  combat tasks) and R1 no longer reaches the camera there; in battle
  R1 is the camera's as before. Test `r1_sprints_when_on` (41.25 a
  frame against 27.5). All four
  are inert until used: R3 and SELECT-in-Items were unread. Only ask the
  events (`check_operate`) on a press: tests record every call.
  piney-game's 8 failing tests (movies, rewind, states, webp, no_cheese,
  rules) fail without these too.
- Kite's bag 90 (2026-12-23, G.U. remaster's size; party members 40):
  `SaveData` holds a tail after the record (`save::PORT_BAG`,
  `KITE_BAG`, `PORT_BAG_SIZE`); `record()` / slot bytes / sums are
  unchanged. Every bag reader goes through `by_id::bag_slot(id, k)` /
  `bag_len(id)` (battle's item lists take slot addresses, the event VM,
  Data Drain's loss, fieldui's `save_item` with `ITEMS` 90, trade,
  registry, fountain, the events view); counts show /90. The tail rides
  in the rules sidecar (`piney_rules::sidecar` `bag`, hex) and is read
  by `SaveSys::read_rules`, CONVERT included, so it carries. With 40 or
  fewer items everything is as before (the tail stays empty). Tests
  `kites_bag_holds_ninety`, `kites_bag_past_40_rides_in_the_sidecar`.
- Boot failures (2026-12-21) show the reason in the system message dialog
  (`dialog::fatal`, via `present::failed(msg)`; OK quits) instead of the
  red screen: no disc image (names any other `.iso` in the folder),
  port data not made, the game's thread stopped. SceMsgDialog refuses a
  message of ~270 bytes ("Parameter Error : 9", the dialog ends at once):
  `fatal` cuts to 240 and falls back to the first paragraph. vita-agent's
  injected CROSS highlights the dialog's OK but did not press it.
- `vita_view` example (2026-12-21, Mac): the game live in a window through
  vita-step's GL code on the Mac's GPU (legacy OpenGL 2.1 via
  NSOpenGLContext; `gl_draw::SCREEN_FRAMEBUFFER` stands for the screen),
  sound and pads; town 30 fps. docs/development.md has the keys.

## Next

1. The World at 30 fps needs step + batch + gl under 33 ms. Batch: move
   model vertex work (skin, light, project) to the GPU - static vertex
   buffers per mmat and a vitaGL vertex shader - instead of convert::mmat
   on the CPU. Step (52-68 ms): profile on the console (libperf, needs its
   kernel plugin in the tai config: ask first). Saving works on the console
   (`ux0:data/dothack/card/`, 2026-12-09).
2. Movies: done (60 fps, streamed). BGM streams too (2026-12-11).
3. Sound (piney-audio's mixer rendered headless into sceAudio), then the
   frame-buffer effects.
- Sound (2026-12-08): `crates/vita-step/src/sound.rs`. piney-audio's
  mixer (`Audio::headless`, no cpal) renders on core 1 at priority 64
  into an sceAudioOut port (256-sample grains, the mixer locked 64 at a
  time); its banks load on that core while the game boots (4.2 s, hidden).
  The game's thread routes events (`piney_game::handle`, now public and
  not behind `window`) and calls `audio.frame()`. Mixer: 38-50% of core 1
  in the town. Game-side calls go ahead of the render thread's next lock
  (`Audio::wanting`): the game thread's wait fell from 0.7 to 0.27 ms a
  frame. Reverb without divisions or zero taps. `examples/sound_probe.rs`
  writes the Mac's WAV (title / town / opening); its hash must not change
  with mixer work. Town walk with sound: 29.6 then 30.0 fps. The output
  thread alternates two buffers: the port plays from the one handed over
  after `sceAudioOutOutput` returns (one buffer was gritty).
- Movies (2026-12-08): logos and the whole opening hold 60 fps (was ~15).
  - `piney_mpeg::movie::PLANES`: the frame carries the decoder's Y/Cb/Cr
    planes (`UploadFormat::Yuv420`, `piney_draw::ipu_rgba`); vita-step's
    `movie.rs` skips the batch, converts on the GPU into a picture-sized
    texture (exact: `examples/movie_gl_probe.rs`, OSMesa) and draws it
    bilinear. vitaGL crashed *linking* a fragment shader that took `floor`
    of a varying for texel coordinates (found by bisecting on the console).
  - Decode off the game's thread: `movie::WORKER_SETUP` (core 2), and each
    picture's macroblock rows shared with a helper on the mixer's core
    (`decoder::SLICE_HELPERS`, priority 100). Opening 26-29 ms a picture.
    A second helper on core 0 below the game's priority still made game
    frames late: dropped. The main thread is pinned to core 0 now
    (unpinned it took the helper's core). `mc` has a fast in-picture path.
    `examples/movie_probe.rs` digests every picture (and `skippable()`):
    unchanged by all of it.
  - Movies stream from the disc (`Movie::stream`): the title's replay
    of the opening crashed reading OPENING.PSS whole (a 77 MB block, the
    heap 80 MB free but fragmented). A reader thread reads the file up
    to 4 MB ahead (`movie::READ_AHEAD_BYTES`; the decode worker reading
    the card itself made frames late); `pss::StreamDemux` demuxes it; the
    decoder holds 256 KB ahead and reads on until the next picture is
    whole (`Decoder::streaming`); the sound reaches the mixer in pieces
    (`Movie::more_audio` -> `Event::StreamPcm`, which drops what has
    played). A movie opens in ~145 ms; the opening holds 60.3 fps.
    `movie_probe STREAM=1` gives the same picture and sound digests
    (OPENING `486ffaace7208bd2` / sound `d123f9b76aa078d8`, LOGO_B
    `21b83a3d4aa83efc`); `sound_probe` 240 s of the title (replay
    included) is the same WAV. vita-step prints free heap and system
    memory with its timings (the heap figure counts only the part
    already taken from the system).
  - The opening is full-frame 4:3 640 x 448 (no letterbox): it stays 4:3.
- First boot (2026-12-08): vita-step makes the disc's port data itself
  (`piney_build::image_data`, on a thread of its own so piney-gen's
  thread-local caches go with it), so install is the VPK plus the ISO.
  piney-gen's peak live heap went 530 MB (RSS) -> 107 MB on the Mac:
  the DWARF tree reads attributes from the `.debug` bytes (105 -> 28 MB),
  a volume's programs share one parsed executable (`volume::exe`,
  `Program::from_elf`), and `statics` scans DATA.BIN from the image a
  member at a time. The 31 files are byte-identical to before, made on
  the Mac or the Vita. It takes 74 s on the Vita, behind the splash.
- Fog and water (2026-12-08): models carry the GS fog (`MeshDraw::fog`,
  applied in gl_models' shaders). The towns' water (`TexRef::SampledFrame`)
  is a `MeshDraw` with `frame_uv`: gl_draw blits the picture so far into a
  ~128 x 128 texture (`FRAME_COPY`, nearest) and the vertex shader makes
  each vertex's screen point its texture coordinate (`waterUVModifi2`'s
  work; the step still skips it, `FRAME_TEXTURES_DRAWN` off). vitaGL's blit
  ends the GXM scene: the screen's depth is stored before and loaded after
  (`keep_depth`, GXM force store/load on vitaGL's
  `gxm_depth_stencil_surface`), or everything after vanished. Cost in the
  town walk's first 300 frames: 29.1 fps without water -> 28.0 (the GPU is
  the limit there; "missed blank" frames). The rest of the walk 29.6 / 30.
  Field_probe matches the wgpu reference. `shot` flag file dumps the
  screen (docs/development.md).
- Shadows (2026-12-08): `piney_desktop::GPU_SHADOWS` (on in vita-step,
  `SHADOWS_DRAWN` still off): `Shadows::cast` records each cast as a
  `piney_draw::ShadowVolume` (mesh as `VolumeMesh`, world x scale matrix,
  light and stretch in the model's axes, mirrored) in host floats, no box
  check, no VU1; the pass carries the view (`ShadowPass::view`). The batch
  keeps such passes in order (`Batch::shadows`, `GlDraw::shadow`).
  `gl_shadows.rs`: a vertex shader does mc_DrawShadow2/3 (unlit faces
  stretched, silhouette edges as quads), up to 24 volumes a draw (uniform
  arrays, `CHUNK`; buffers per run of meshes), counted in the screen's
  stencil against the depth so far (GREATER), then the screen darkened
  where the count is not 0 (vitaGL's front faces are GL's back ones), by
  alpha x darkness, the first group winning. Sharp-edged (the GS's buffer
  is small and filtered). Field_probe matches the reference (OSMesa now
  has a stencil). Town walk: 26.7 / 29.4 / 30.0 fps against 28.0 / 29.6 /
  30.0 without (`noshadows` flag). Cost is CPU: ~0.5 ms step, ~0.9 ms GL
  on the Vita for ~100 casts.
- Frame reads (2026-12-08): prims textured from the picture
  (`FrameBuffer`, `ScaledFrame`, `PreviousFrame`) are batch draws with
  `GlDraw::read` (`soft::batch::FrameRead`) and texture coordinates as
  fractions of the frame; gl_draw blits the window into RGB textures
  (alpha reads 1: every such prim has `use_alpha` off) before the draw
  (`GlDraw::copy`), flips v, and draws them across the whole window when
  wide. Scaled: one bilinear blit to the size (more across when wide).
  Current: the raster noise's bands share a copy unless they read rows
  drawn since it (4 copies for 8 bands); a repeating region's texels wrap
  a sprite at a time (a band's row r is its region's row r mod 32).
  Previous: the window is kept at the end of a frame that read it, so the
  first frame of a feedback effect goes without. `DRAW_FRAME_READS` /
  `noreads` flag turn it off. Checks: `examples/read_probe.rs` (noise and
  depth shades against the CPU GS, OSMesa: only edge pixels differ),
  `field_probe FIELD=14` against wgpu (the depth shades match). Vita:
  `field` flag file boots story area 14's field walking
  (`Session::new_game_in_field`); the depth shades cost ~0.9 ms GL there.
  Town walk unchanged (26.6 / 29.5 / 30.0). Not exact: REGION_REPEAT
  regions (the ending's `Sampling::shade` blocks).
- Fields (2026-12-08): field 14 went 9 -> 30 fps on the Vita (29.9 /
  29.7 after loading; step 19.0, batch 6.4, gl 6.6 ms). What it took:
  - The field's ground pieces, tiles and covers carry the EE's vertex z
    and colour edits (`VertexEdits`, made once when the area loads), which
    kept them on the CPU path (~7,300 triangles a frame). Rigid and bone
    mmats with z / colour edits now go to the GPU: the edits are put into
    the vertex buffer (`MeshDraw::vertices`) under a key with a hash of
    the mmat's edits (`edits_key`, kept by the edits' address). Batch 61
    -> 8.8 ms, gl 18 -> 6.4. Where the GPU picture differs from the CPU
    path: holes at the screen's edge the CPU path left (it drops
    triangles past the GS space; the GPU clips) and aliasing on far
    ground.
  - `FieldArea::draw` tested each cover against the window's 144 chips by
    a linear search (up to 1,600 covers): a grid now. Step 21.5 -> 19.
  - The batch hashed with SipHash (`hash_of`, the asset maps keyed by file
    names): foldhash now (already in the tree). Field batch 8.8 -> 6.4;
    town batch 6.9 -> 5.5 (town walk 27.1 / 29.5 / 30.0).
  - Tools: `field_probe WHY=N` lists frame N's models with their edits,
    morphs and nodes; `step_profile` takes `FIELD=N` and `gpubatch` (the
    Vita's batch). macOS `sample PID 15` profiles a running probe.
  - Bench digests (Mac `GPU=1 examples/bench`, 150 frames): batch
    `e39b86e2df152af0`; portable verts `4f35885ccb2d11be` draws
    `dc7e7a47a638b528` meshes `ec9c11a81bf2fef8` buffers
    `1b59982223115b75` (verts, meshes and buffers as before the hasher;
    the draws print texture keys).
  - Left in the field's step (19 ms, the town's 11-14): exact EE math in
    the ambient particles, position wraps (`w2p` / `p2w`), camera angles
    and poses, spread thin. A field frame is ~32 ms of work, so a busier
    field may drop frames.
- Game on its own core (2026-12-08): `crates/vita-step/src/game.rs`. The
  session is made and stepped on a thread on core 2 (priority 150); the
  main thread (vitaGL's, core 0) batches and draws frame N while frame
  N + 1 is stepped. Frames cross shared (`Session::step_shared`: the
  session's kept pictures are `Arc`s now) through a rendezvous channel;
  the pad goes the other way through a mutex (one frame more of
  latency). The sound's events go to the mixer from the game's thread.
  While a movie plays the game's thread moves to core 0 (the decoder
  needs core 2: with the step beside it the opening fell to 57 fps).
  - Pacing: `present::swap` sets vitaGL's `eglSwapInterval` to the
    game's frame rate. The old "swap, then wait rate - 1 blanks" held 30
    only while a frame's work took over a blank: with the step off the
    drawing thread the field ran 34-40 fps.
  - The stats line's `gl` now includes waiting for the display queue;
    `waiting for the step` is the drawing thread idle for a frame;
    `by the clock` is frames over wall time (the summed frame times
    leave out the stats' own pause). Over-budget counts the longer of
    step and batch + gl.
  - small_alloc's spin lock sleeps 1 us every 1,024 spins (a holder of
    lower priority on the same core could otherwise never run).
  - Field 14: 30.0 fps after loading, step 19 on its own core, batch 6.7
    + gl ~7 on the other: ~14 ms of headroom on each side. Town walk
    27.3 / 29.4 / 30.2 (was 27.1 / 29.5 / 30.0): its first stretch is
    GPU-bound (missed blanks with the CPU idle). Opening 60.3 fps.
- Back touch (2026-12-09): the PS2 buttons the Vita lacks come from the
  back panel's quarters (`present::back_touch`, merged in `poll`): top
  left L2, top right R2, bottom left L3, bottom right R3, split at the
  panel's centre (area (0, 108)-(1919, 889), centre (959, 498)); each
  finger presses its quarter's. Changes print `vita-step: back touch:`.
- Sticks (2026-12-09): sceCtrl starts in digital mode, which reads both
  sticks as centred; `present::poll` sets `SCE_CTRL_MODE_ANALOG_WIDE`
  once. Before, neither stick reached the game (the tutorial's camera
  zoom, the right stick's up/down, could not be done). The TTY prints
  `vita-step: sticks:` when a stick leaves the middle or turns an
  eighth. `playtown` flag file: Mac Anu under the player's control.
- Cutscenes (2026-12-09), event 4's stream 3 (Orca and Kite walking
  toward the camera after the chest room): the stream's shadow light runs
  toward the camera and the volumes stretch ~870 units, past it (w -170).
  On the PS2 the shadows fall from their feet toward the camera, full
  length. In gl_shadows: counts below 0 are now cleared (the GS keeps
  only counts above 0; they had drawn an upright copy of each body), and
  stretched vertices stop at w 16 (the GS cuts and closes volumes at the
  near plane). And depth is now linear in two pieces
  (`soft_batch::depth`, the same in gl_models' and gl_shadows' shaders):
  GS Z under 2^18 (2D; the title's and desktop's layers a unit or two
  apart at a few thousand) 2^-24 a unit, apart through `2d - 1` in f32;
  above (3D, from ~2^20) linear to 2^32, ~128 GS Z a step. The old log2
  depth bent across long triangles, so those volumes missed the floor
  (shadows in pieces). Also fixed by it: the town gate's arch and an
  extra piece of Kite's field shadow (now as the wgpu reference).
  Bench digests after it (150 frames, GPU=1): batch `ff37936abc9f2831`,
  verts `1f52a00463cc5c5a`; draws, meshes and buffers unchanged.
  Wide: `Session::in_scene` (The World, or a script stream on the
  desktop, e.g. event 4's Skeith and Aura streams) is drawn wide; those
  were 4:3. field_probe: `STORY=N`, `STREAMS=1`, `PADS=file`, `TAP=K`,
  `SPARSE=1`, `QUICK=1`, `NOSHADOWS=1`; `cargo test --release -p
  piney-game record_story_4_stream_3 -- --ignored` writes the dungeon
  walk to stream 3 as pads (needs `work/infection/infection.iso`).
- Cutscene crash (2026-12-11): players reported crashes in cutscenes on
  the Vita (not on the Switch port). Found: `Audio::bgm_stream` read a
  whole BGM.BIN track into one Vec (event 11's hacking scene: 39.5 MB);
  on the fragmented heap that failed with 92 MB free ("memory allocation
  of 39517641 bytes failed", an abort) after a 5.7 s step. Tracks now
  stream (`BgmFeed`: 2 s ahead, 0.5 s read a piece from `Audio::frame`,
  outside the mixer's lock); `fed_bgm_renders_as_the_whole_track` checks
  the samples against the whole track, loop included. The memory line now
  reads heap in use and free of the 192 MB (it printed mallinfo's free
  inside the arena only, always ~1 MB).
  - Finding crashes: piney-game `story_survey` / `infection_whole_story`
    with `PINEY_SURVEY_VITA=1` run vita-step's step switches and batch
    every frame (whole story to the staff roll: no panic);
    `PINEY_SURVEY_PADS=DIR` writes each start's pads. vita-step's `story`
    flag file (text: the event number) starts there with no card and
    replays `ux0:data/dothack/pads.txt` on the game's thread. The replay
    does not always stay in step on the console (event 10's desktop
    setup ended at frame 291 in one run, 1239 in the next; cause not
    found), so later scenes may differ from the Mac's.
  - Second crash, event 12 (Mac Anu -> field, a stream loading): "memory
    allocation of 30679040 bytes failed". Loading a script stream held,
    at once: its members read raw (27 MB), copied into an archive (29),
    the scene inflated by doubling (to 64), every `Ccs::walk` chunk list
    (32 MB each, made by five readers), the record list grown by doubling,
    the drawing side's own copy of the scene (48), and the stream it
    replaced (the game's and the drawing thread's). Now, all exact (frame
    digests in `alloc_probe` unchanged over 6,000 frames of events 10 and
    12; bench digests unchanged):
    - a stream's archive stays on the disc (`Archive::image_members`,
      placed by the stream table; `load::Gather` reads only each member's
      gzip header). Inflating from an image streams through
      (`ImageSpan`, the file locked a read at a time), at the record's
      inflated size (`Member::inflated`);
    - `Ccs::chunks()` walks lazily (`walk()` is built on it);
    - `Ccs::data` is an `Arc<Vec<u8>>`; `Archive::inflate_shared` hands
      the game and the drawing side one copy while either holds it;
    - `ev_host::stream` drops the playing stream before loading the next
      and calls `piney_game::BEFORE_STREAM_LOAD`: vita-step's drawing
      thread then lets go of its overlay (`RELEASE`; the game's thread
      waits up to 0.5 s);
    - `SndData::on_disc`: SNDDATA.BIN (40 MB) stays on the disc, a bank
      read as it loads (`banks_on_disc_load_as_in_memory`).
    Mac peaks: event 12's stream 328 -> 157 MB, event 11's hacking scene
    (from event 10) 492 -> 168 MB; between scenes ~40-90 MB, was ~50 more.
  - `examples/alloc_probe.rs` (vita-step): `PINEY_HOME=... alloc_probe
    DISC STORY PADS [FRAMES]` plays a story start with the pads as the
    Vita does (step switches, preload, GPU batch, sound) and prints live
    and peak heap every 300 frames with a digest of the frames; `BIG=n`
    prints a backtrace for each allocation of n bytes or more, `HELD_AT=N`
    lists the blocks over 1 MB held at frame N by where they were made,
    `PEAK_DUMP=MB` the same the first time the heap passes MB.
  - Slow, not crashing: event 11's first stream in Mac Anu (the area's
    set-up pass, "loading 1 - the pass at phase 2", ~2,200 frames when
    not skipped) drew at 11-13 fps on the Vita (batch 60-70 ms): two skins
    in `str0150e` have 57 and 60 nodes, past the GPU skin's 48, so 32k
    vertices a frame went through `convert::mmat`. `SKIN_NODES` is 64 now
    (gl_models' `u_nodes[256]`, `u_bones[192]`): batch ~3 ms, 27-30 fps.
    GPU check (`field_probe STORY=11 PADS=idle CHECK=300`): the two skins
    0 pixels off. Over the whole story (`PINEY_SURVEY_VITA`) the only
    models still on the CPU are `field_k`'s eight small skins (49 nodes and
    vertex edits, ~59 triangles each). Bench digest `meshes` is now
    `de8488d522026554` (64 node slots a skin); the others are unchanged.
  - Third crash (2026-12-12, a player's report): event 4's desktop
    streams after the Gott statue room, choppy sound then a crash after
    Aura hands Orca the book. Stream 5's scene `str0120` is 0.2 MB of
    set-up and 83 MB of frame records (20 MB of it voice), inflated as one
    block, plus a million-entry record list (Mac peak 179 MB). Stream
    scenes now hold only the bytes to the end of the Frame chunk
    (`Archive::inflate_head_shared`, `ccs::frame_end`; shared with the
    drawing side's overlay, which reads no records); the records are
    walked as they play (`StreamFile::record_at`; a scene's cursor and
    frame table are file offsets) through a window inflated on from the
    disc (`Archive::open_member`, kept 1 MB behind; an earlier place
    inflates from the member's start again). Resident files
    (`StreamFile::read`) are held whole as before. Mac peaks: event 4's
    stream 5 179 -> 68 MB; events 10 / 11 / 12 167 / 166 / 157 -> 87 /
    93 / 102. Frame digests unchanged (events 3, 4, 10-12 in
    `alloc_probe`), bench digests unchanged; test
    `streamed_records_are_the_whole_files`. piney-game's
    `record_story_4_end` writes event 4's pads to the end of stream 6.
    On the Vita (`story` 4 with those pads) it plays to the end in step
    with the Mac; heap 57-59 MB in stream 5. Streams 4 and 5 run 22-27
    fps (the game's step 25-38 ms; stream 6 30 fps), with a 3-5 s pause
    as each loads: the next costs to look at there.
- Event 4's cutscenes and dungeon (2026-12-12): streams 4 and 5 hold
  30 fps on the Vita (were 21-27) but for loads; dungeon room changes
  0.2-0.5 s (were 2-4.8 s). What it took:
  - The GPU was the limit there (33-46 ms a frame, the CPU sides 11 ms):
    model draws with an alpha test. A test is a `discard` in gl_models'
    shader, and with it, or with blending, the Vita's GPU cannot skip
    hidden fragments. `soft::batch` now draws without the test where no
    fragment can fail it, and without blending too where every
    fragment's alpha is 1 (the field's 258 tested draws); else a mesh's
    triangles whose every texel is opaque (GS alpha >= 0x80, vertices'
    alpha full; a scrolling axis counts whole) are drawn first, plain
    (`soft::batch::Split`, `MeshDraw::split_indices`, a second index
    buffer in gl_models; a draw's `first` / `count` pick the part), the
    rest in the test's passes. Pixels: field frames the same as before;
    stream 4 frames within 5 / 255 at a few dozen pixels (a split mesh's
    own triangle order). `OPAQUE_SPLIT` off, or field_probe `NOSPLIT=1`,
    draws as before. Bench digests: batch `8a287b8a613716db`, draws
    `828e690e3844e9d9` (verts, meshes and buffers unchanged).
  - Measuring the GPU: `finish` flag file times `glFinish` before each
    swap ("gpu finish" in the stats); `gpuskip` leaves out or untests a
    kind of draw a frame in turn (`gl_draw::SKIP_KINDS`; the screen
    flickers). vitaGL ends the scene at the swap, so no per-draw GPU time.
  - Room changes rebuild the world, its effects and the field UI: scene
    files now come from `SceneFile::read_kept` (shared while held, the
    last 96 kept; `forget_kept` before a stream loads keeps only the
    bodies, `*body`, ~0.9 s each to parse on the Vita), the field UI's
    textures are looked up once (`WindowTexture::read_named`), and
    `Iso::volume` is kept by the image's path. Frame digests unchanged
    (events 3, 4, 10-12; `alloc_probe` now leaves out `VolumeMesh::key`,
    a count of meshes made); Mac peaks 1-7 MB higher.
  - Stream step: drawing a stream scene works each node's world matrix
    once (`Scene::world_memo`); `vu0::apply` inline. Stream 4 step 8-11
    ms (was 19-25), stream 5 16-23 (25-38).
  - Left: each stream's load (~1 s of step, up to 2.5 s a frame with
    the drawing side: mostly inflating the scene's head and parsing it),
    and the frame reads at stream 5's end (gl 23 ms there).

