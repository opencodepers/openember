# Progress log

Every agent reads this log first. Add a new entry at the top and leave the old
entries unchanged.

## 2026-12-26 — OpenEmber 0.30.0 release (wider node parity, 512³ OpenVDB chunked write, real ffmpeg exports, 1440x900 UI shots)

### Done

- **Node parity closed.** Volume Shade `ShadeParams` has the full eight-tab set (79 fields, defaults from `RenderParams`), mapped to the look in `scene_map::apply` and drawn as rows on all eight tabs. Camera gained Position/Target (Transform) and Backplate/top/bottom/gradient wired to the look camera and background. Emitter gained Pressure/Pressure falloff (radial velocity push in `inject.rs`) and Show shape/Visual scale/Display color (scaled outline and dot in the viewport). Generic `node list|get|set` CLI and MCP command sets any node parameter by JSON path, re-deserializes before saving and refuses bad keys/types without touching the file.
- **Large volume output.** Dense writer, chunked `VdbSlabWriter` and reader limits are 512 cells per axis and 512³ cells total; slabs arrive in order and only non-background voxels enter the sparse tree. A 300³ chunked write and read test passes past the old 256 limit. Export VDB Compression/Background rows, `--compression`/`--vdb-background` flags, `.ember` fields `vdb_compression`/`vdb_background` with serde defaults.
- **Real export checks.** ffmpeg 7.0.2-static on `uw5bp8rgty`: PNG flipbook 16 frames 512x288 4x4 (atlas 2048x1152, 4,278,456 B) in 85.676 s; MP4 24 frames 320x180 30 fps H.264 (6,534 B) in 136.427 s; both exit 0, ffprobe confirms 24 frames. Numbers in `docs/releases/v0.30.0.md` and `docs/benchmarks/v0.30.0.{json,md}`.
- **UI and docs.** Ten fresh 1440x900 Primer dark/light captures of the new rows and VDB export panel under `assets/screenshots/`; version 0.30.0 everywhere; CHANGELOG, README, ROADMAP (three parity rows closed, open rows listed), VDB, FORMATS, NODES, AI, SCREENSHOTS, PERFORMANCE link, `docs/releases/v0.30.0.md`; eight sample `.ember` files `saved_by` 0.30.0; web version `0.30.0-web.1`.

### Verification

- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- Full workspace tests with `OPENEMBER_GPU_TESTS=0`: 1016 passed, 0 failed, 3 ignored. Golden look hash `0x48a7b2e9b41e16c4` and 32³ sums `2392.1367 / -44307.55` unchanged. No speed number claimed.

## 2026-12-25 — OpenEmber 0.29.0 release (Particle Lighting and Cast Shadows, mesh triangle collision, unfreeze rows)

### Done

- **Particle Lighting and Cast Shadows.** `SpriteInstance` gained `lit`, `shadows`, `with_lighting` and `with_shadows`, packed in the free mode slots; `sprite_map.rs` passes `params.lit`/`params.shadows`. `sprites.wgsl` lights a sprite from the look key direction (stored in `SpriteUniform.ramp.yzw`), ambient and point lights. `sprites_depth.wgsl` writes soft coverage in alpha and the nearest shadow-caster depth in blue; `shadow.wgsl` and `raymarch.wgsl` attenuate light behind it. The shadow pass now runs after the particle depth pass, and the shadow bind group is rebuilt with the real particle texture. Rendering tab has proper **Lighting** and **Cast Shadows** checkbox rows; both are keyable.
- **Mesh collider triangle collision for puffs.** `ColliderParams.triangles` (`#[serde(skip)]`); `compile/colliders.rs` fills it from OBJ (centred for `inside`, scaled in place otherwise). `flight.rs` sweeps each step segment against triangles (Möller–Trumbore), resolves with bounce, friction and kill, and uses the analytic proxy for primitive shapes.
- **Unfreeze rows.** `ParticleParams` gained `pause_until_unfreeze`, `unfreeze_min_sim_force`, `unfreeze_min_particles_force`, `unfreeze_on_collision`, `unfreeze_on_mask`; flight holds frozen puffs, pauses life, checks thresholds/mask/collider each step, injection skips frozen puffs; Freeze tab, keyed rows and `.ember` round-trip wired.
- **Docs, screenshots, showcase.** Version 0.29.0 everywhere; CHANGELOG, README, ROADMAP (three closed particle parity rows, honest open rows kept), PARTICLES, FORMATS, guide, SCREENSHOTS, `docs/releases/v0.29.0.md`; all eight sample `.ember` files `saved_by` 0.29.0. Headless 1600x1200 Primer dark/light captures of the Freeze and Rendering tabs and fresh 640x360 CPU-fallback renders of all eight samples under `assets/showcase/v0.29.0/`, made on cloud VM `uw5bp8rgty` with Mesa lavapipe 25.2.8 software Vulkan (no hardware GPU).
### Verification

- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- New tests: `particle_controls.rs` 47 (mesh bounce/no-tunnelling, 128³/256³ stability, unfreeze thresholds/injection/mask/collision/pause/round-trip), `particle_light_29_gpu.rs` 2 GPU pixel tests (run green on lavapipe 25.2.8). Golden look hash `0x48a7b2e9b41e16c4` and 32³ sums `2392.1367 / -44307.55` unchanged. No speed number claimed.

## 2026-12-22 — OpenEmber 0.28.0 release (linked Shape puffs, Force Mode and full particle force math, live channel preview)

### Done

- **Particle Emitter spawns from the linked Shape pin.** `ParticleParams`
  gained `#[serde(skip)] linked_shape: bool`; `collect_emitters` sets it when a
  Shape node feeds the emitter's Shape pin. `spawn_point` in
  `crates/openember-graph/src/sample/flight.rs` samples the linked primitive
  (Box, Sphere, Cylinder, Cone, Torus, Plane, Capsule) or resolved mesh
  samples, surface or volume per `spawn_on_surface`, with the shape's
  position, rotation and scale; the old Spawn shape fallback stays for
  unlinked emitters. The Particle Emitter Shape tab shows `Linked Shape: <name>`
  and hides the unused Spawn shape and shape size rows.
- **Force Mode and full particle force math.** New `ForceMode` enum (`Volume`,
  `Particles`, `Both`; default `Both`) in `params/force.rs`, saved as `mode`,
  carried on `CompiledForce.mode`. `graph_scene.rs` skips Particles-only forces
  for the solver (`solver_forces`), `flight.rs` skips Volume-only forces for
  puffs. Line, Toroidal, Vector Field (fixed seeded trilinear value noise,
  the solver's `noise_direction`) and Vorticles (hashed seeded points, axes,
  spin, up to 32, `1/sqrt(count)`) now match `force.wgsl` on puffs with the
  solver's falloff curves. Force panel has a **Mode** dropdown beside **Type**
  on every kind.
- **Preview tab live channel tiles.** New `crates/openember-app/src/preview_channels.rs`
  builds front max projections along z for density (greyscale), temperature
  (`blackbody_color` 700–5000 K) and velocity (direction RGB, speed
  brightness), with maxima; `PreviewState` holds tiles, textures and toggles;
  `State::refresh_preview` reads the solver volume on frame/grid change; the
  Preview panel shows export size, frame, aspect, toggles and maxima, and the
  three tiles draw along the bottom of the view. `ShotView::Preview` and
  `--view preview` add a capture hook.
- **Fresh screenshots, showcase renders and docs.** Headless captures
  `assets/screenshots/ui_primer_preview_dark_1600x1200.png` and
  `ui_primer_preview_light_1600x1200.png` on Mesa lavapipe 25.2.8 software
  Vulkan on cloud VM `zyurhpzrsc`; fresh 640x360 renders of the eight sample
  scenes under `assets/showcase/v0.28.0/` (one software-Vulkan look render for
  `explosion-breakdown` frame 40, seven 32³ CPU fallback proof frames) from the
  release build. Version bump 0.28.0, CHANGELOG, README, ROADMAP, PARTICLES,
  SCREENSHOTS, `docs/releases/v0.28.0.md`; all sample `.ember` files saved_by
  0.28.0.

### Verification

- `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` pass.
- Full non-GPU run `OPENEMBER_GPU_TESTS=0 cargo test --workspace --all-targets`:
  152 test binaries reported `test result: ok`, 997 passed, 3 ignored, 0 failed. New tests:
  `particle_controls` 42 (was 33), `preview_channels` 6, `graph_scene` 1.
- Defaults unchanged: golden look hash `0x48a7b2e9b41e16c4`, 32³ sums
  `2392.1367 / -44307.55`, existing particle tests pass.
- No speed number claimed (no new timing measured). Still open: particle
  Lighting/Cast Shadows toggles, mesh collider triangle collision for puffs,
  unfreeze thresholds; hardware GPU timings, real `ffmpeg` MP4, Windows/macOS
  binary runs on their platforms.

## 2026-12-21 — OpenEmber 0.27.0 release (wider OpenVDB, coarse-first 256³ projection, cinematic presets, usable export)

### Done

- **Wider OpenVDB support.** Shared `vdb` CLI/MCP command: velocity (vector)
  grid read and write (`Tree_vec3s_5_4_3`, `Volume.velocity`), level-set grid
  read (primary scalar when no density, or `VdbVolume.level_set` beside
  density), Zip/Blosc write (`--compression none|zip|blosc`; Zip uses class
  `unknown` on fog volumes per OpenVDB), writes up to 256 cells an axis /
  256³ total. Uncompressed density/temperature ≤128³ keeps exact compact bytes.
  Samples `examples/velocity.vdb` (1,053,365 bytes) and
  `examples/levelset.vdb` (112,555 bytes); round-trip tests in
  `crates/openember-io/tests/vdb_roundtrip.rs` (11 pass, 1 ignored) and
  `crates/openember-cli/tests/vdb.rs` (5); exact remaining limits in
  `docs/VDB.md`. Level-set write is refused clearly.
- **Coarse-first pressure projection at 256³ and above.**
  `encode_projection` / `encode_vcycle_from` in
  `crates/openember-gpu/src/solver/mod.rs`: clear fine pressure, restrict RHS
  to level 1, solve coarse chain from level 1 with no full-resolution
  pre-sweeps, prolong, then fixed two-sweep fine Jacobi correction (default
  full-grid fine sweeps 4 → 2). Grids below 256³ keep `encode_vcycle`; 32³ sum
  constants, collider tests, slab tests, 64³/128³ CPU parity tests and golden
  look hash unchanged.
- **Measured before/after.** Cloud VM `nzbbxdksu8`, 4 vCPU Intel Xeon
  E-2386G, 7 GB RAM, no hardware GPU, Mesa lavapipe 24.0.5 software Vulkan
  (`llvmpipe (LLVM 17.0.6, 256 bits) | Vulkan | Cpu`), 256³, one fixed
  substep, `openember-cli benchmark --res 256 --steps 1 --substeps 1
  --allow-large --device --json`, v0.26.0 baseline built from tag + v0.27.0
  release build, interleaved ABBA three blocks = six runs each: median step
  6521.3 ms → 5736.1 ms (12.0 percent faster), minimum 3605.3 ms → 3156.4 ms
  (12.5 percent lower), process CPU time median 52.22 s → 46.20 s (11.5
  percent less). No hardware GPU available; no hardware number claimed.
- **Cinematic presets.** `rolling_smoke`, `fireball`, `candle_flame` in
  `crates/openember-graph/src/presets/library_cinematic.rs` (66 graph presets,
  64 catalogue, 8 samples), saved cameras and looks in
  `assets/samples/{rolling-smoke,fireball,candle-flame}.ember` (saved_by
  0.27.0), rendered previews `assets/previews/{rolling_smoke,fireball,candle_flame}.png`
  at 1280x720, 2 samples, 128³ on lavapipe; tests
  `crates/openember-graph/tests/cinematic_presets.rs` and `preset_shots.rs`;
  camera/look ranges in `docs/LOOK-SPEC.md`.
- **Usable export.** PNG sequence with progress bar; MP4 through system
  `ffmpeg` with a clear missing-`ffmpeg` status line and Start off; app CLI
  path `openember --export mp4 --project ... --out ... --start 0 --end 599
  --fps 60 --size 1920x1080`; 10-second 1080p60 recipe in `docs/RENDER-FARM.md`
  and README. Tests: `export_sequence` (5), `export_gif` (4), app
  `export_cli` (7), `mp4` (2). `ffmpeg` is not installed on this VM; real MP4
  not produced, stand-in encoder tested with two frames.
- **Screenshots and docs.** Fresh headless UI captures (`--ui-shot`, 1600x1200,
  Mesa lavapipe software Vulkan) of the Export panel on MP4 with the
  missing-`ffmpeg` line and Start off, in Primer dark and light:
  `assets/screenshots/ui_primer_export_dark_1600x1200.png` and
  `ui_primer_export_light_1600x1200.png`. Release bump 0.27.0, CHANGELOG,
  README, ROADMAP, PERFORMANCE, SCREENSHOTS, `docs/VDB.md`,
  `docs/releases/v0.27.0.md`; all sample `.ember` files saved_by 0.27.0.

### Verification

- Full non-GPU test suite: 148 suites, 983 passed, 0 failed, 3 ignored.
- Targeted GPU solver tests on lavapipe with `OPENEMBER_GPU_TESTS=1`:
  `options` (6, including 32³ sum constants), `collider` (6), `step_slabs`
  (4), `gradient_slabs` (1), `multigrid` (4) and `restrict_prolong_slabs`
  (1), all passing on lavapipe with `OPENEMBER_GPU_TESTS=1`.
- `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings`.
- Golden look hash unchanged (`0x48a7b2e9b41e16c4`, 372 floats); 32³ sums and
  collider tests unchanged.
- Still not verified: hardware GPU timings (none here), real `ffmpeg` MP4
  encode (not installed), opening VDB samples in Blender/Houdini, Windows and
  macOS binaries on their platforms.

## 2026-12-20 — OpenEmber 0.26.0 release (interactive flow, device benchmark JSON, real VDB, faster 256³ solver)

### Done

- **Interactive playback, scrubbing and resolution.** `InteractiveScale`
  (`Off`, `Half`, `Quarter`, default `Half`) in `openember-graph` Preferences,
  saved in user settings and `.ember`. Incremental seek (`SeekJob`,
  `SEEK_FRAME_BUDGET = 12 ms`, `INTERACTION_HOLD = 180 ms`, retargeting) in
  `crates/openember-app/src/stepping.rs`; Play/Pause (`Space`) and Step (`Z`,
  transport) while stepping. Renderer `set_render_scale` renders the HDR chain
  at half/quarter size during interaction and the tonemap upscales; scale 1.0
  takes the exact old path (`scale_tests`). Preferences section **Interactive
  performance**, capture hooks `OPENEMBER_PREFERENCES=1`,
  `OPENEMBER_INTERACTIVE_SCALE=quarter`, `--view interactive`; docs
  `docs/INTERACTIVITY.md`.
- **Benchmark device record.** `benchmark --device --json` now includes
  `adapter` (name, vendor, device, driver, driver_info, backend, device_type),
  `adapter_name`, `driver`, `driver_info`, `graphics_backend`, `device_type`,
  `substeps`, `adaptive_substeps`, `device_only`, `host`, `hardware_gpu`.
  `docs/PERFORMANCE.md` states plainly that no hardware GPU number is claimed
  until such a run exists.
- **Real OpenVDB read and write.** Shared `vdb` CLI/MCP command:
  `vdb read <file.vdb> [--out volume.json] [--json]` and `vdb write
  <volume.json> --out <file.vdb> [--json]`; pure-Rust OpenVDB-rs reader
  (`crates/openember-io/src/vdb_read.rs`), float 5-4-3 writer, app VDB Import
  wired to the reader, round-trip tests in `openember-io` and `openember-cli`,
  sample `examples/plume.vdb` (593,167 bytes), docs `docs/VDB.md`,
  `examples/README.md`.
- **Faster solver at 256³.** One halo step feeds all three advection passes
  with per-pass copy-back into stable state buffers (so prebuilt collider,
  force, injection and field bind groups stay valid), divergence directly into
  `levels[0].rhs`, fused non-MacCormack density/temperature and velocity/fuel
  samplers, face boundary rule folded into clamped
  advection/turbulence/gradient passes (three full-grid boundary dispatches
  removed; the post-scalar boundary pass was a no-op), gradient and scalar step
  fused into one cell-local pass, and a single-buffer fast path in
  `smooth_all`. 32³ sum constants, collider tests and slab-split tests pass
  unchanged.
- **Measured before/after.** Cloud VM `nzbbxdksu8`, 4 vCPU Intel Xeon
  E-2386G, Mesa lavapipe 24.0.5 software Vulkan (`llvmpipe (LLVM 17.0.6, 256
  bits)`), 256³, one fixed substep, interleaved ABBA, six runs each: median
  step 9434.0 ms → 9096.9 ms (3.8 percent), minimum 7430.8 ms → 7283.1 ms
  (2.0 percent), process CPU time median 75.28 s → 70.26 s (6.7 percent). No
  hardware GPU available; no hardware number claimed.
- **Node checklist.** All 45 EmberGen node kinds already existed (closed in
  0.19.0); none was missing, so no node kind was added.
- **Screenshots and docs.** Fresh real-window Xvfb 1600x1200 captures
  `assets/screenshots/ui_primer_interactive_dark_1600x1200.png` and
  `ui_primer_interactive_light_1600x1200.png` show the Preferences Interactive
  performance section; README, CHANGELOG, ROADMAP, PERFORMANCE, SCREENSHOTS,
  AI, REPO-MAP and `docs/releases/v0.26.0.md` updated; version `0.26.0`.

### Tests

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- Non-GPU suite (`OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1 cargo test
  --all-targets -- --test-threads=1`): 151 suites, 967 passed, 0 failed, 2 ignored, run on the final 0.26.0 code.
- GPU tests on lavapipe (`OPENEMBER_GPU_TESTS=1`): options (6), advect_slabs
  (4), step_slabs (4), slab_address (4), forces_vorticity_slabs, curl_slabs
  and gradient_slabs pass; 32³ sum constants unchanged.

## 2026-12-20 — OpenEmber 0.25.0 release (blend weights, faster 256³ solver, real Primer window screenshots)

### Done

- **Multi-emitter blending weights.** `weight` (0..=1, default 1.0, serde
  default 1.0) on `EmitterParams` and `ParticleParams`, carried into
  `EmitterSource::weight`; `cell_source` and the puff splat in
  `crates/openember-graph/src/sample/inject.rs` mix every contribution and the
  divisor by the weight, so weights 0.75/0.25 give a 75/25 mix and 0 removes
  the emitter. UI rows **Blend weight** on Emitter → Emission and Particle
  Emitter → Injection, keyable as `emitter.weight` / `particle.weight`.
- **`emitters` command.** Shared command table entry (CLI and MCP):
  `openember emitters <project> [name=weight ...] [--out path] [--json]`
  lists emitters and saves changed weights into the `.ember` file. Tests:
  `crates/openember-graph/tests/blend.rs` (9 tests), `crates/openember-cli/
  tests/emitters.rs` (9 tests), keyed-weight test in
  `crates/openember-app/src/keyed_params.rs`. Docs: `docs/EMITTERS.md`.
- **Faster GPU solver at 256³.** Hot path: advection was about 57 percent of a
  substep by per-pass timing at 256³. Changes: single-buffer fast path in
  `slab_address`/`in_slab`; single-load trilinear corners shared across the
  velocity components; `advect_velocity_fuel` fusion (8 storage bindings);
  `vorticity_confinement` fusion; `fields_to_texture` one-dispatch copy of the
  four scalar fields; boundary shader early-out for interior cells. `benchmark`
  gained `--substeps N` and `--device`.
- **Measured before/after.** Cloud VM `nzbbxdksu8`, 4 vCPU Intel Xeon
  E-2386G, Mesa lavapipe 24.0.5 software Vulkan, same seeded scene at 256³,
  one fixed substep, interleaved ABBA, six runs each: median step 5900.3 ms →
  5251.4 ms (11.0 percent faster), minimum 4016.5 → 3807.7 ms (5.2 percent
  faster), CPU time median 45.02 s → 40.36 s (10.3 percent less). No hardware
  GPU available; no hardware number claimed. 32³ sums and look hash unchanged.
- **Real window screenshots.** `assets/screenshots/ui_primer_dark_1600x1200.png`
  and `assets/screenshots/ui_primer_light_1600x1200.png` captured from the
  actual release window under Xvfb 1600x1200 with Mesa lavapipe Vulkan and
  viewed; both show the Campfire Night sample and Emitter 1 with the Emission
  tab open (Blend weight row visible). Capture hooks `OPENEMBER_WINDOW` and
  `OPENEMBER_NODE_TAB`; recipe in `docs/SCREENSHOTS.md`; README uses both.
- **Docs and release.** Workspace version `0.25.0`; README, CHANGELOG,
  ROADMAP (open items ticked), PERFORMANCE, FORMATS, AI, PROGRESS and
  `docs/releases/v0.25.0.md` updated.

### Tests

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- Non-GPU suite (`TMPDIR=/tmp/oe25/testtmp OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1
  cargo test --all-targets -- --test-threads=1`): 946 passed, 0 failed, 2
  ignored in 149 suites, run on the final 0.25.0 code.
- GPU tests on lavapipe (`OPENEMBER_GPU_TESTS=1`, lavapipe 24.0.5): options
  (6), advect_slabs (4), step_slabs (4), slab_address (1) and
  forces_vorticity_slabs (4) pass; 32³ sum constants unchanged.

### Notes

- No hardware GPU was tested; all solver timing and screenshots are on software
  Vulkan (lavapipe 24.0.5).
- The shared cloud VM wall time is noisy (up to 1.6× across runs); the
  interleaved median and process CPU time both show the ~10 percent gain.

## 2026-12-20 — OpenEmber 0.24.0 release (Primer interface, undo history, Blender bridge, noise library, samples)

### Done

- **GitHub Primer interface.** Ported `@primer/primitives` light and dark
  colour roles, 4 px spacing, type scale, radii, control heights and shadows
  into `crates/openember-ui/src/primer.rs`; rebuilt the egui styles in
  `theme_style.rs` (`primer_dark`, `primer_light`) and the shared widgets in
  `theme.rs`. Primer is the default theme.
- **Real Octicons.** 76 `@primer/octicons` v19.11.0 SVG paths in
  `icons_data.rs`, parsed and rasterised to egui textures by `icons.rs` (curves
  and arcs flattened, non-zero winding, anti-aliased). Every typed glyph icon in
  the app panels, override chips, menus and window buttons is replaced; no
  emoji or icon font.
- **Light/dark toggle.** Sun/moon Octicon button in the top bar and a File menu
  row switch the full Primer light and dark styles; `OPENEMBER_LIGHT=1` still
  selects light at start.
- **Undo history in `.ember`.** `ProjectHistory { undo, redo }` in project
  format version 5, trimmed to `undo_depth` (max 500), restored on open and
  cleared when a different document opens; v4 files load with empty history.
- **Blender bridge.** New `blender` command in the shared command table (CLI
  and MCP) writes VDB frames, `openember_to_blender.py` (standard library only,
  imports the VDB sequence, Principled Volume material, frame range/fps, Cycles,
  AgX, 3/4 camera) and `blender_bridge.json`. `docs/BLENDER-BRIDGE.md` and
  `crates/openember-cli/tests/blender.rs` (3 tests, including `py_compile`).
- **Turbulence library.** Nine profiles in openember-graph `turbulence.rs`
  write real Simulation and Turbulence Force fields; dropdowns on Simulation →
  Shredding and Turbulence Force → General. `docs/TURBULENCE.md`.
- **Sample scenes.** Five `.ember` projects in `assets/samples/` plus Library
  window cards (`Sample scenes` row); `crates/openember-graph/tests/samples.rs`
  checks load, camera, frame range, keys and compile. `assets/samples/README.md`.
- **Docs and release.** README, ROADMAP, CHANGELOG, FORMATS, AI, REPO-MAP and
  `docs/releases/v0.24.0.md` updated; workspace version `0.24.0`;
  `release.yml` now also produces the source archive and `SHA256SUMS`;
  `showcase.yml` added.
- **Release.** Tag `v0.24.0` and `main` pushed; CI, Showcase and Release
  workflows green on 3 systems; release assets attached (Linux, macOS, Windows
  archives, source archive, their `.sha256` files and `SHA256SUMS`). A macOS CI
  race in the two light-switch theme tests was fixed with a test mutex and the
  tag was moved to the fixed commit.
  was fixed with a test mutex and the tag was moved to the fixed commit.

### Tests

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- Non-GPU suite (`TMPDIR=/tmp/oe-test OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1 cargo test --all-targets -- --test-threads=1`): 933 passed, 0 failed, 2 ignored in 147 suites, run on the final 0.24.0 code.
- `openember-ui` tests: 39 passed (token values, Primer dark/light styles, light/dark accessor switch, Octicon tessellation).

### Notes

- No hardware GPU was tested; GPU work stays on software Vulkan (lavapipe).
- The rendered look of the new Primer theme was not viewed in a window or
  screenshot here; the theme is checked by token, style and accessor tests.
- The generated Blender script passed `python3 -m py_compile`; Blender itself
  is not installed here, so it was not run inside Blender.

## 2026-12-17 — OpenEmber 0.23.0 release (look polish)

### Done

- **Plume core no longer blows out to white.** `raymarch.wgsl` look path caps
  blackbody colour at 1950 K (`300 + temperature * 760`) and rolls emission
  above a 1.2 peak through a luminance-preserving shoulder instead of clipping
  to cream. `look_fire` emits slower (velocity 1.5 m/s, buoyancy 1.4) so frame
  45 has a round ragged top, with emission 0.15, exposure 1.25, bloom 0.22 at
  threshold 1.25, camera radius 3.9 aimed at y = -0.18 and rim ratio 0.25.
- **Blue rim reads on backlit smoke.** The rim is now marched 10 steps toward
  the rim light with 0.95 absorption and cubed transmittance, weighted to the
  thin smoke skin (dense body and hot gas excluded), blue-biased
  `look_rim() * (0.40, 0.66, 1.32)` at gain 29 with a `0.25 + 0.75 * dot²`
  phase. `dusk_plume` moves the key behind the smoke (azimuth 140°, elevation
  20°; `DirectionalLight` node synced), sets the 8000 K rim at 45% of key
  (azimuth 195°, elevation 22°), multiple scattering 0.25, exposure 2.5,
  turbulence 1.1, fuel 2.1 and emitter velocity 1.3 m/s.
- **Campfire ring instead of a blocky torus wall.** `campfire_ring` now uses
  eight soft-sphere flame sources on a 0.40 m ring with varied radius, fuel,
  temperature and inward-leaning velocity toward the axis, buoyancy 1.3,
  vorticity 3.0 and turbulence 2.4. Exposure 1.5, emission 0.175, 26° camera at
  radius 2.55 aimed at y = -0.55.
- **Windows CI fix.** `openember-cli render still` now uses the CPU projection
  image when `OPENEMBER_CPU=1` is set, so the Windows headless CI job no longer
  hits a WARP driver crash in the volume shader that had kept Windows CI red
  since v0.22.0 phase 4b.
- Golden look hash unchanged at `0x48a7b2e9b41e16c4` (372 floats); legacy
  prefix hash still `0xc7b59c44563a0490`. No default `LookSettings` row moved:
  fixes are shader constants and the three preset documents, so there is no
  hash commit.
- `assets/showcase/plume-after.png`, `campfire-after.png`, `smoke-after.png`
  and `explosion-after.png` re-rendered at 256³, 1920×1080, 8 samples; all
  `-before.png` frames untouched. Timings (software Vulkan through lavapipe on
  `0zquxpm8yr`, Intel Xeon E-2386G 3.50 GHz, 4 vCPU, release build): look_fire
  45 = 262 s, campfire_ring 40 = 276 s, dusk_plume 70 = 430 s,
  explosion_box 40 = 257 s; total 1225 s.
- Version bump: workspace crates `0.22.0` -> `0.23.0` in `Cargo.toml` and
  `Cargo.lock`; `CHANGELOG.md` `[0.23.0] — 2026-12-17`; README badge, status,
  download table and look notes updated to v0.23.0; `docs/LOOK-SPEC.md`,
  `docs/ROADMAP.md`, `assets/showcase/README.md`, `docs/PERFORMANCE.md` and
  `docs/releases/v0.23.0.md` updated. `openember --version` prints
  `openember 0.23.0`.
- Release assets: CI Release workflow builds
  `openember-v0.23.0-linux-x86_64.tar.gz`,
  `openember-v0.23.0-macos-arm64.zip` and
  `openember-v0.23.0-windows-x86_64.zip`, each with a `.sha256` file, plus
  source archive `openember-0.23.0-source.tar.gz` from `git archive` of the
  final commit and its `.sha256`. An earlier duplicate manual Linux archive
  was removed so there is one clean asset set.
- Annotated tag `v0.23.0` pushed with `main`; GitHub Release `v0.23.0` named
  "OpenEmber v0.23.0 — look polish" created with notes and the platform and
  source archives plus their `.sha256` files.

### Tests

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- Non-GPU suite (`OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1 cargo test --all-targets
  -- --test-threads=1`): 903 passed, 0 failed, 1 ignored in 145 suites.
- Lavapipe GPU gate (`OPENEMBER_GPU_TESTS=1`, `openember-app` bin and
  `openember-gpu`, `openember-render`, `openember-library` one test at a time):
  411 passed, 0 failed in 52 suites.

### Notes

- No hardware GPU was tested; all timings and frame checks are software Vulkan
  through lavapipe (llvmpipe, LLVM 20.1.2).
- Remaining look gaps: `look_fire` is still a straight vertical sheet with
  little sideways fold; the campfire reads as eight straight-stalked tongues
  more than one merged ragged crown at frame 40; the brightest cap pixels of
  the backlit smoke rim read periwinkle-white rather than deep blue, and the
  fire core is still a pale gold. Fresh v0.23.0 UI screenshots and the
  clip/social assets are still missing.

## 2026-12-16 — OpenEmber 0.22.0 release

### Done

- Version bump: workspace crates `0.21.0` -> `0.22.0` in `Cargo.toml` and
  `Cargo.lock`; `CHANGELOG.md` `[Unreleased]` moved to `[0.22.0] — 2026-12-16`
  with a short summary; README release badge and download table updated to
  v0.22.0; `openember --version` and `openember-cli --version` print the
  package version.
- Formal release notes written to `docs/releases/v0.22.0.md`: plain-word look
  changes, golden hash old/new and reason, measured software timings with the
  machine named, install and run steps, and the launch assets still missing.
- `docs/AI.md` and `docs/ARCHITECTURE.md` describe the 128³ viewport, 256³
  default still/headless tier, 512³/768³ options and 8-sample default stills;
  `assets/showcase/README.md` names all eight frames and the hero.
- Linux x86_64 release binary built and checked with `--version`; packed with
  README, LICENSE and CHANGELOG as `openember-0.22.0-linux-x86_64.tar.gz`.
  Source archive `openember-0.22.0-source.tar.gz` made from `git archive` of
  the final commit. `.sha256` files written and verified by recomputing.
- Windows x86_64 and macOS arm64 archives were not built on this Linux machine
  (only the Linux Rust target is installed); the CI Release workflow builds and
  attaches `openember-v0.22.0-linux-x86_64.tar.gz`,
  `openember-v0.22.0-macos-arm64.zip` and
  `openember-v0.22.0-windows-x86_64.zip`, each with a `.sha256` file.
- Annotated tag `v0.22.0` on the final commit, pushed to origin; GitHub Release
  `v0.22.0` created with the release notes and the Linux and source archives
  plus their `.sha256` files. Repository description and topics updated.

### Tests

- `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` pass on the bumped
  tree.
- Non-GPU suite (`OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1 cargo test --all-targets
  -- --test-threads=1`): 903 passed, 0 failed, 1 ignored in 145 suites.
- Lavapipe GPU gate (`OPENEMBER_GPU_TESTS=1`, app bin and all targets of
  `openember-gpu`, `openember-render`, `openember-library`, one test at a
  time): 411 passed, 0 failed in 52 suites.

### Notes

- No hardware GPU was tested; all timings are software Vulkan through lavapipe.
- Launch assets still missing: fresh v0.22.0 UI screenshots, and the clip and
  social assets.

## 2026-12-16 — OpenEmber 0.22.0 phase 5: final look pass, saved cameras and roadmap close

### Done

- Commits on main: `ca43a64` (5a final look tuning), `7207391` (5b saved preset
  cameras and look spec), `7d9bdec` (5c roadmap boxes and 65-action keymap).
- Final look tuning once: rim lobe `0.22 + 0.78 * dot^2` at strength 16 on the
  sunward thin gradient; campfire exposure 0.82 with a thin wavy torus wall;
  shear twist 1.65 and cross 0.72 on GPU and CPU; detail 0.48/2.4/0.70/0.70.
  Golden hash `0x47f39f3bb92fda42` -> `0x48a7b2e9b41e16c4` because the default
  detail rows changed, legacy prefix `0xc7b59c44563a0490` unchanged; old value,
  new value and reason are in the commit and test comment.
- `docs/LOOK-SPEC.md` written with twelve showcase scenes and the saved camera
  and look ranges. Viewport `look_map.rs` maps the saved 3/4 low 40-50 mm camera
  like the CLI; `crates/openember-graph/tests/preset_shots.rs` checks every
  preset has a non-zero saved camera and look inside spec ranges.
- Roadmap A1, B4 (4 boxes), C2 (2 boxes), D1 closed. Panel move icon swaps
  slots; Ctrl+H creates graph notes; Shift+click toggles multi-selection; numpad
  9 rolls the camera. C2/D1 marked software Vulkan verified; hardware GPU
  pending. Summary table 50/50 (100%).
- All eight 1920×1080 showcase frames re-rendered at 256³ with 8 samples.
  Before (legacy grade) / after (tuned defaults): `look_fire` 45 226 s / 250 s;
  `campfire_ring` 40 228 s / 225 s; `explosion_box` 40 207 s / 205 s;
  `dusk_plume` 70 316 s / 344 s; total 2001 s. Software Vulkan lavapipe,
  llvmpipe LLVM 20.1.2, Xeon E-2386G 3.50 GHz, 4 vCPU. `explosion-after.png`
  remains hero. `assets/showcase/README.md`, `docs/PERFORMANCE.md`, README,
  CHANGELOG and ROADMAP updated. `cargo clean` after builds and renders.

### Tests

- `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` pass.
- Non-GPU suite (`OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1 cargo test --all-targets
  -- --test-threads=1`): 903 passed, 0 failed, 1 ignored in 145 suites.
- Lavapipe GPU gate (`OPENEMBER_GPU_TESTS=1`, app bin and all targets of
  `openember-gpu`, `openember-render`, `openember-library`, one test at a
  time): 411 passed, 0 failed in 52 suites.

### Notes

- No hardware GPU was tested; C2 and D1 are ticked with software Vulkan
  measurements and "hardware GPU pending". All timings are software Vulkan.

## 2026-12-16 — OpenEmber 0.22.0 phase 4: accumulation, rim, folding and detail

### Done

- Commits on main: `0afc6cd` (4a temporal accumulation), `e466ff3` (4b sharp
  rim and folding shear), `e7aa348` (4c 4D detail erosion).
- Phase 3 push verified on GitHub `main` at `62cd279` before any phase 4 code.
- Temporal accumulation: 8 samples by default for stills (`--samples` flag for
  more), blue-noise and low-discrepancy camera ray and light march jitter,
  linear HDR history average, optional 5-tap edge-aware linear blur after
  accumulation.
- Sharp rim: narrow `pow(dot(direction, rim), 5)` lobe weighted by the sunward
  density gradient and thinness, giving a cool blue line on thin smoke edges.
- Folding: slow height-scaled twist and cross-shear added to the curl
  turbulence force on GPU and CPU, with parity kept and zero-turbulence sums
  unchanged.
- 4D detail erosion: time-varying detail noise at 2–4× base frequency erodes
  the smoke edge and carves the interior; headless renderer passes animation
  time. `LookSettings` grows from 368 to 372 floats.
- Golden look hash `0xc7b59c44563a0490` (first 292 floats) →
  `0x47f39f3bb92fda42` (full 372 floats) because the four detail rows were
  appended; the old legacy 292-float hash is still checked. Old and new values
  and the reason are in `crates/openember-render/tests/render_settings.rs`.
- Four 1920×1080 `-after` showcase frames overwritten at 256³ with 8 samples,
  software Vulkan lavapipe (llvmpipe LLVM 20.1.2), on `0zquxpm8yr`, Intel Xeon
  E-2386G 3.50 GHz, 4 vCPU: `look_fire` frame 45 333 s; `campfire_ring` frame
  40 317 s; `explosion_box` frame 40 244 s; `dusk_plume` frame 70 392 s. The
  `-before` frames stay unchanged and `explosion-after.png` remains the hero.
- `assets/showcase/README.md`, `CHANGELOG.md`, `docs/PERFORMANCE.md` and the
  `docs/ROADMAP.md` summary table counts (42/50, 84%) updated.

### Tests

- `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings`
  pass.
- Non-GPU suite (`OPENEMBER_GPU_TESTS=0`, `OPENEMBER_CPU=1`): 900 passed,
  0 failed, 1 ignored in 144 suites. Lavapipe GPU gate (`OPENEMBER_GPU_TESTS=1`,
  one test at a time: app bin then `openember-gpu`, `openember-render`,
  `openember-library`): 409 passed, 0 failed in 52 suites.

### Notes

- No hardware GPU was tested; all timings are software Vulkan through lavapipe.

## 2026-12-16 — OpenEmber 0.22.0 phase 3: smoke as a material and a real stage

### Done

- Commits on main: `5e413bc` (3a soot and smoke material), `346e0c9` (3b
  self-shadow and multiple scattering), `4f924c8` (3c studio stage, light rig
  and saved camera), `7d9fa0a` (3d stage and camera tuning).
- Soot albedo 0.15–0.35 near the flame, clean smoke albedo about 0.9 with a
  cool tint above, smoke absorption 2.0 (1.5–3× scattering).
- 40 short plus 8 long key-light march steps, density clamp 0.8, multiple
  scattering 0.45: lit face about 3.6× brighter than the shadow face.
- Studio stage: warm 3000 K key from azimuth −38° / elevation 46°, cool 8000 K
  rim at 34% of key (40% on `dusk_plume`), low cool 0.04 ambient, dark studio
  gradient backdrop, dark rough ground with a contact shadow and faded edge.
  All showcase presets save a 3/4 low 44 mm camera (FOV 26°, yaw 35°, pitch
  10°), subject at 60–75% of frame.
- Golden look hash `0x2e5fa74e50250053` → `0xc7b59c44563a0490`: the default
  smoke albedo is now cool clean smoke near 0.9 on the look path; old value and
  reason are in `crates/openember-render/tests/render_settings.rs`.
- Eight 1920×1080 showcase frames re-rendered at 256³, 2 samples, software
  Vulkan lavapipe (llvmpipe LLVM 20.1.2), on `0zquxpm8yr`, Intel Xeon E-2386G
  3.50 GHz, 4 vCPU. Before (phase 2) / after (phase 3): `look_fire` frame 45
  223 s / 264 s; `campfire_ring` frame 40 198 s / 221 s; `explosion_box`
  frame 40 193 s / 221 s; `dusk_plume` frame 70 331 s / 356 s.
- `assets/showcase/README.md` updated with the phase 3 table and
  `explosion-after.png` as hero; `CHANGELOG.md` and `docs/PERFORMANCE.md`
  updated with the same timings and the machine name.

### Tests

- `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings`
  pass.
- Non-GPU suite (`OPENEMBER_GPU_TESTS=0`): 900 passed, 0 failed, 1 ignored in
  144 suites. Lavapipe GPU gate (`OPENEMBER_GPU_TESTS=1`, one test at a time):
  409 passed, 0 failed in 52 suites. Old `.ember` version 4 files load in the
  render-sync and parity tests and rendered the four before frames.
- `cargo clean` run after builds and renders.

### Notes

- No hardware GPU was tested; all timings are software Vulkan through lavapipe.
- `dusk_plume` uses the same dark studio sky and ground; the backlit smoke is
  cool grey against the dark backdrop with a soft cooler edge.

## 2026-12-15 — OpenEmber 0.21.0 Keybindings, preferences, render farm and node examples

### Done

- Keybinding editor: 64 actions with EmberGen defaults, search, Conflicts only
  filter, red rows and a summary naming both actions, rebind, reset one, reset
  all; new grid/wireframe/AOV/frame-all/scrub/add-node/group/export/curve rows.
  New project is Ctrl+N and recent projects Ctrl+Shift+P, as the EmberGen docs
  bind them.
- Preferences: timeline unit, timeline frame rate, autosave interval and folder,
  default project folder, undo depth and UI scale; each saves at once to the
  user settings file, survives restart and resets to EmberGen defaults.
- Keymap and preferences save in each `.ember` project as optional fields;
  project format stays version 4 and old files load.
- Headless `render` command: project, frame range, sequencer JSON or job JSON;
  PNG/EXR/VDB; progress lines; exit 0/1; deterministic PNG bytes on a repeat
  run. `openember` forwards `render` to the same code as `openember-cli`.
- 45 node examples under `assets/examples/nodes/`, 45 rows in `docs/NODES.md`,
  and a test that every file parses, contains its node kind and compiles.
- Solver: skip the leading sanitize when the previous write already sanitized;
  external writes mark the fields dirty. 256³ llvmpipe step 13180.6 to 11601.8
  ms (0.0759 to 0.0862 frames/s at one step per frame). Look hash
  `0x2307701e2c7e1cc0`, 32³ sums 2392.1367 / -44307.55, slab and in-place gates
  unchanged.
- Docs: `docs/RENDER-FARM.md`, `docs/NODES.md`, FORMATS keymap/preferences and
  render farm sections, guide keybindings/preferences and render farm sections,
  PERFORMANCE 256³ before/after table, README, ROADMAP, CHANGELOG.

### Tests

- `render_farm.rs` (3 tests: PNG names/sizes/byte match, VDB/EXR/job, bad input)
  passes with CPU fallback and lavapipe; `node_examples.rs` passes; app keymap,
  preferences and project tests pass; golden and slab gates pass.

### Notes

- Open rows: Ctrl+H note, Shift+click node toggle/multi-select, exact numpad
  8/9/10 tools; Scene-node look, sprite drawing, FOV and CPU Force parity in the
  render farm; hardware GPU, 30 fps
  at 256³ and 512³. Reasons are in `docs/ROADMAP.md`.
- Screenshots: `ui_keybindings_021.png`, `ui_preferences_021.png`.

## 2026-12-15 — OpenEmber 0.20.0 Particle parity closed

### Done

- Particle simulation: deterministic flight in `sample/flight.rs` with
  continuous/burst emission, lifetime/size/speed ranges, cone, emission styles,
  spawn shapes (point/box/sphere/mesh surface), timing/sub-frame/frozen, seed,
  gravity/drag/wind/vortex/turbulence/point attractor, analytic colliders and
  bounds bounce/friction/kill.
- Sprite render: three render pipelines (translucent, additive, translucent
  additive), packed colour/opacity/blend (64-byte stride), back-to-front sort
  and contiguous blend draws in viewport and beauty pass; soft round WGSL
  sprite.
- UI: ten-tab Particle Emitter inspector with keyframe diamonds, curves,
  reset/randomize chips, size curve and colour ramp stops; keyed rows wired
  before stepping; node details reset/randomize specs updated.
- Example `assets/examples/particles.ember`; screenshots
  `ui_particle_tabs_020.png`, `ui_particle_sprites_020.png`; docs
  `docs/PARTICLES.md`; ROADMAP box ticked with open rows and reasons.
- Project format stays version 4; new fields serde-defaulted; golden hash
  `0x2307701e2c7e1cc0` and 32³ sums unchanged.

### Tests

- `particle_controls.rs` (33), `sprites_20_gpu.rs` (2, run alone on lavapipe),
  `particle_row_tests`, `particle_key_tests`; full plain workspace tests pass.

## 2026-12-15 — OpenEmber 0.19.0 Node parity closed: all 45 tab strips match EmberGen

### Done

- Closed the node parity box: all 45 node kinds use the EmberGen tab set and tab
  order in `graph_panel::node_tabs`; 28 rows match the reference tab strip
  exactly and 17 rows are listed as known differences with real reasons in
  `docs/ROADMAP.md`.
- Renamed shared controls to EmberGen names and units across emitters, particles,
  burst, export, colliders, masks, forces, shapes, colour, scene, oscillator,
  modulator, import and render panels; no dead controls added.
- Shading panel now has all eight EmberGen tabs in order: Lighting, Scattering,
  AO (adv), Emissive Masking, Flames, Smoke, Fuel, Rendering.
- Panel routing renumbered for the new tab order; full 45-row tab assertion test
  added in `graph_panel.rs`; UI panel test expects eight Shading tabs.
- Reference gave no numeric defaults, so defaults stay unchanged; look hash
  `0x2307701e2c7e1cc0`, 32³ sums 2392.1367 / -44307.55 and old `.ember` load
  remain.
- Screenshot: `assets/screenshots/ui_node_tabs_019.png` (Particle Emitter, ten
  EmberGen tabs, Transform tab open).

### Tests

- fmt, clippy, plain tests, GPU suites one at a time under lavapipe, release
  build after `cargo clean`; tag `v0.19.0` and release with three archives and
  their `.sha256` files.

### Notes

- Version 0.19.0; README, CHANGELOG, ROADMAP and PROGRESS updated; Feature
  Group C is 20/20 and the overall roadmap is 37/48 (77%).

## 2026-12-15 — OpenEmber 0.18.0 AOV/render parity closed, node parity checked

### Done

- Closed the AOV and render parity box: Shading Fuel tab over the solver's
  main-grid fuel field (live texture, `read_fuel`, `fuel_texture`, `upload_fuel`),
  Particles Occlude Volume (particle depth/coverage texture), Volume Occlude
  Particles, Flames Range Min/Max, MV Outer/Inner Blur radius, real Motion Blur
  in the beauty march, and the Six Point pass (id 9; Fuel pass id 10).
- Node parity reference reached and checked node by node against all 45 node
  kinds; fixed `AO` -> `AO (adv)`, added the Fuel Shading tab, MV radius names,
  and Export: Particles `Controls` tab. Full table in `docs/ROADMAP.md`; the
  box stays open because most tab sets and many parameter names differ.
- `pass_kinds` is 11 slots with a tolerant old-file deserializer; look pack is
  340 floats with defaults preserving the old 292-float hash
  `0x2307701e2c7e1cc0` and 32³ sums 2392.1367 / -44307.55.
- Screenshot: `assets/screenshots/ui_fuel_six_point_018.png` (Fuel tab open,
  Beauty pass kind Six Point, viewport Six Point pass).

### Tests

- `crates/openember-render/tests/render_settings_18_gpu.rs`: 9 GPU pixel tests
  for Fuel tab/pass/field, Six Point, both occlusion directions, Flames ranges,
  MV blur, Motion Blur and old defaults.
- Updated pass/UI/settings tests for 11 pass slots and the Fuel tab.

### Notes

- Version 0.18.0; docs/README/CHANGELOG/ROADMAP updated; fmt, clippy, plain
  tests, GPU suites one at a time under lavapipe, release build after
  `cargo clean`, tag `v0.18.0` and GitHub release with three archives and
  `.sha256` files.

## 2026-12-15 — OpenEmber 0.17.0 Node Details tabs filled

### Done

- All 45 node kinds now have real wired controls on every tab of their Node
  Details tab strip, in the 0.17.0 order: emitters and shapes, forces, colliders
  and masks, render and export nodes, utility and math nodes. The flat-tab
  placeholder is gone.
- Export: Particles also writes the Particle Emitter stream (one row per live
  puff), and the five modulator nodes have the Output range editor (min, max,
  readout) wired into `modulator_value` with a default -100..100 range.
- Color / Color: Selector Output tabs have Enabled; Camera Import Output tab
  has Enabled; new fields are serde-defaulted so old `.ember` files keep old
  behaviour and renders.
- Screenshot: `assets/screenshots/ui_node_tabs_017.png` (Particle Emitter,
  Shading tab filled).

### Tests

- `crates/openember-graph/tests/node_set_17.rs`: tab-group tests that edit a
  control on each group and check the compiled sim, fields, mask, collider or
  look changes; new defaults checked.
- `particle_export.rs`: Particle Emitter stream export and rate change.
- `colour_map.rs`: Enabled row switches colour nodes off/on.
- `scene_map.rs`: Camera Import Enabled row switches the shot off/on.
- `graph_panel.rs`: no placeholder text, every node kind has a non-empty tab
  strip.

### Notes

- Version 0.17.0; docs/README/CHANGELOG/ROADMAP updated; `cargo fmt`,
  `cargo clippy -D warnings`, plain tests, GPU suites one at a time under
  lavapipe, release build after `cargo clean`, tag `v0.17.0` and GitHub release
  with three archives and `.sha256` files.
- No exact archived EmberGen 0.5.x `node_list` page was reachable; tabs use the
  existing EmberGen-style names and real OpenEmber fields. Node-parity box stays
  open for parameters with no OpenEmber field yet.

## 2026-12-15 — OpenEmber 0.16.0 node set, second pass

### Done

- Shapes: Burst and Export: Particles nodes, wired into the volume fields and
  disk export (JSON / CSV) respectively.
- Spot light Penumbra angle and Bulb size, Camera: Look At Field of view,
  Coordinate Space, Camera Position, Camera Radius, Yaw Angle and Pitch Angle,
  Color: Selector Color Gradient pin, Cycle Mode and Frequency labels.
- Universal Node Details tab strip for every node kind; most secondary tabs are
  still placeholders.
- New GPU, document round-trip, old-default and particle export tests; new
  example `burst_spot.ember` and screenshot `ui_burst_spot_016.png`.

## 2026-12-11 — Spectrum 2 dark UI restyle

### Done

- New `openember-ui/src/theme.rs` holds every Spectrum 2 dark token as a named
  constant: the four background layers, two borders, three text colours, the
  accent, the three semantic colours, the spacing scale, the five type sizes,
  the two radii, the two control heights and the focus ring width.
- `openember-ui/src/theme_style.rs` builds the egui style from those tokens:
  spacing, item spacing, button padding, corner radius, panel and window fill,
  strokes, text colours, selection, slider and checkbox visuals, scrollbar,
  tooltip, menu and combo box fills, and the 2 px accent focus ring.
- `Theme::spectrum_dark()` is the new look and `Theme::legacy()` is the old egui
  style. `OPENEMBER_THEME=spectrum|legacy` picks one at startup; spectrum is the
  default. The theme is stored in egui memory so the panel helpers can read it.
- Inspector rows: subdued 12 px label on the left, control on the right, 8 px
  gap, 24 px row height. Section headers are 12 px bold uppercase in the subdued
  colour with a 1 px `#4A4A4A` rule under them. The row order is unchanged.
- The graph panel draws each node as a card: `#2C2C2C` fill, `#4A4A4A` border,
  4 px radius, 12 px bold header, subdued summary. A click selects a node, which
  draws a 2 px accent border and turns its links accent; other links stay
  `#B3B3B3`.
- The layout is unchanged: same panel widths, same panel order, same menu bar,
  same rows, same viewport. No control was removed or renamed.

### Checked on this machine

- Five tests in `crates/openember-ui/tests/theme.rs`: every token equals the
  value in the brief, the two themes differ in panel fill and text colour, a
  24 px control has a 4 px radius and 8 by 4 padding with a 2 px accent focus
  ring, a node card is layer 2 with a subtle border and an accent border when
  selected, and the theme comes from the environment.
- Window captures on lavapipe under Xvfb, same preset and same frame (frame 3,
  paused): `assets/screenshots/ui_legacy.png`, `assets/screenshots/ui_spectrum.png`
  and `assets/screenshots/ui_spectrum_node.png` with node #1 selected.

### Not done / weak

- The window has no node canvas, only the read-only node list, so the node
  styling is applied to those cards. Port dots and link curves have no place to
  draw yet.
- The theme switch is the environment variable only; there is no menu item.
- The bundled egui font is kept; no font file was added.

## 2026-12-11 — The new look in the live viewport (O5b)

### Done

- The viewport draws the graded look: blackbody ramp, tone curve with exposure
  and gamma, bloom, depth of field, up to four point lights and the background.
- New include `openember-render/src/look.wgsl` holds the look block, the ramp,
  the light falloff and the background. `raymarch.wgsl` includes it and branches
  on `look.flags.x`, so the old code path is still there unchanged.
- The look reaches the shader as a second uniform block, binding 6 of the volume
  bind group, packed by `LookSettings::pack` (17 `vec4`s). The old camera block
  is untouched.
- `RenderSettings` is unchanged, so `openember-cli` and `openember-mcp` build
  without edits: the look is set with `VolumeRenderer::set_look` and defaults to
  `LookSettings::legacy()`.
- Point lights are summed per sample inside the march, with a squared falloff to
  the radius, so a light deep in a cloud lights the cloud around it.
- Depth of field is a post blur in `tonemap.wgsl`, driven by the first-hit depth
  that the march writes into the HDR alpha channel. Focus and blur are uniform
  values; the ring has 8 taps on low quality and 12 on high.
- Quality: `LookSettings::quality` (0 low, 1 high) picks 96 primary and 8 shadow
  steps or 160 and 10. The panel has a **Low quality** box. The window starts on
  high.
- The Render node has `grade`: `look` draws the new look, `legacy` draws exactly
  the old one. The panel has a **Legacy look** box. New preset `look_fire_legacy`
  is `look_fire` with `grade: "legacy"`, so the same scene shows both.
- `look_fire` now sets `emission_strength` 0.45 and a light of strength 2.5, so
  the fire reads in the window.

### Frame time, lavapipe, 1280x720, 64^3 volume

`cargo run --release -p openember-render --example look_bench`:

| path | ms a frame |
| --- | --- |
| legacy look | 499.5 |
| new look, high quality | 517.2 |
| new look, low quality | 313.8 |

The new look costs 3.5% over the old one at high quality and is 37% cheaper at
low quality. The 30 ms target is not reachable on lavapipe with either look:
the old path was already about 500 ms.

### Checked on this machine

- `cargo fmt --all --check` exit 0, `cargo clippy --all-targets -- -D warnings`
  exit 0. `cargo test --workspace` exit 0: 149 passed, 0 failed.
- Eight new tests in `crates/openember-render/tests/look.rs`: the packed values
  reach the uniform block, legacy selects the old path, exposure and gamma change
  the graded value and stay monotonic, a light beyond its radius adds nothing,
  low quality has fewer steps than high, the ramp names map to three ramps, and
  bloom leaves a dark frame bit for bit alone.
- Three tests in `crates/openember-app/src/look_map.rs`: a Render node maps to
  the look, `grade: "legacy"` turns it off, six lights clamp to four.
- Window captures under Xvfb on lavapipe: `assets/screenshots/viewport_look.png`
  and `assets/screenshots/viewport_legacy.png`, same preset and same frame.

### Not done / weak

- The look is still 300 to 500 ms a frame at 1280x720 on lavapipe.
- The light has no shadowing: a light behind a dense part of the cloud still
  adds to the front.
- The depth of field uses the first-hit depth only, so two plumes at the same
  distance share one blur radius.
- Capture on a headless box needs `OPENEMBER_PRESET=<name>` to open a preset at
  startup, because the menu cannot be driven without a window manager.

## 2026-12-11 — Per-cell masks and the render look

### Done

- New additive GPU method `GpuSolver::apply_masks(&[MaskField])`: multiplies
  density, temperature or one velocity component per cell by a factor in 0..1,
  chained, up to eight masks per call. Nothing else in the solver changed.
- Volume masks now act on the solver fields every frame, not only on the
  injected ones: `masks::mask_fields` builds one factor field per chain and the
  app applies it before the step. `floor_mask` now keeps the heat at the source
  and cuts it inside the floor slab.
- New crate `openember-look`: blackbody ramp with editable control points and
  the `fire`, `smoke` and `ember` presets, two tone curves with exposure and
  gamma, bloom, depth of field, up to four point lights with `glow`, a flat or
  gradient background, and `grade` / `grade_with_world`.
- The Render node carries the whole look (ramp, tonemap, gamma, bloom, DOF,
  background, lights) and round-trips through the graph JSON. Twelve graph
  presets now, with `look_fire` last.
- `crates/openember-look/examples/stills.rs` renders the three look stills:
  it runs a preset on the solver, raymarches the volume with the ramp, and
  grades with the new path.

### Checked on this machine

- `cargo fmt --all --check` exit 0. `cargo clippy --all-targets -- -D warnings`
  exit 0, no warnings. `cargo test --workspace` exit 0: 138 passed, 0 failed.
  `cargo build --release` exit 0.
- Old preset parity, lavapipe, unchanged: 32^3 1.192e-6 / 2.563e-6 / 1.311e-5;
  MacCormack 2.384e-7 / 4.768e-7 / 2.125e-5; fuel 4.172e-7 / 2.623e-6 /
  9.537e-7; 64^3 4.172e-7 / 9.537e-7 / 8.398e-5; 128^3 6.557e-7 / 1.907e-6 /
  1.729e-5.
- Mask tests: a mask scales only its channel (density 0.5 leaves temperature
  and velocity within 1e-6), chained masks multiply (0.5 x 0.5), an inverted
  mask clears the block to exactly 0, a velocity mask scales one component, an
  empty list changes nothing bit for bit, a wrong length is an error.
- Look tests: the fire ramp is dark at 300 K and bright at 2000 K; both tone
  curves rise and map 0 to 0; bloom leaves black alone and spreads a bright
  pixel; the focus distance stays sharp; lights clamp at four and fall off; the
  background is flat or a gradient; a `Look` round-trips through JSON.
- Render settings tests: defaults, two lights through save and load, five
  lights clamped to four, an old render JSON keeps the new defaults, `look_fire`
  compiles with one light, twelve preset names.
- Three 1280x720 stills, looked at: `look_fire.png`, `look_smoke_light.png`,
  `look_dof.png`.

### Not done / weak

- The live viewport still uses the frozen `openember-render` look. The new ramp,
  lights, DOF and tonemaps are in the still path only, because the volume shader
  lives in that frozen crate.
- The mask and collider passes each hold eight full-grid buffers (about 64 MB
  each at 128^3).
- The stills are raymarched on the CPU at 96^3 and take about 70 s for three
  frames.
- No hardware GPU; all images are from lavapipe.

## 2026-12-11 — Colliders and volume masks

### Done

- Collider node kinds: box (with an optional open face), sphere, plane and
  mesh. A mesh collider loads a small OBJ (vertices and faces only) and is
  voxelised onto the grid at load. A file over 256 KiB, over 20 000 triangles
  or with no triangles is refused with `GraphError::Mesh` and a clear sentence.
- Behaviour: a solid cell loses its velocity, density and temperature. A
  one-way collider only stops flow that moves along its normal.
- New additive GPU method `GpuSolver::apply_colliders(&[ColliderField])`, one
  dispatch per collider, up to eight. Nothing else in the solver changed.
- Volume Mask node: a Shape input, a Mask input for chaining, one channel
  (density, temperature or force), a strength multiplier and an invert switch.
  Density and temperature masks act on the injected fields per cell; a force
  mask scales the compiled force strength.
- Three presets: `smoke_wall` (the jet hits a flat plate above it and spreads),
  `smoke_block` (the jet climbs into a cube and flows around it) and
  `floor_mask` (a temperature mask cuts the heat off near the floor). Eleven
  graph presets in the menu now.
- App: colliders are voxelised when a preset loads, and `apply_colliders` runs
  before every step.

### Checked on this machine

- `cargo fmt --all --check` exit 0. `cargo clippy --all-targets -- -D warnings`
  exit 0, no warnings. `cargo test --workspace` exit 0: 112 passed, 0 failed
  (94 before, so 18 new). `cargo build --release` exit 0.
- Old preset parity, lavapipe, unchanged: 32^3 1.192e-6 / 2.563e-6 / 1.311e-5;
  MacCormack 2.384e-7 / 4.768e-7 / 2.125e-5; fuel 4.172e-7 / 2.623e-6 /
  9.537e-7; 64^3 4.172e-7 / 9.537e-7 / 8.398e-5; 128^3 6.557e-7 / 1.907e-6 /
  1.729e-5.
- Collider tests: a solid cell loses density, temperature and all three
  velocity components exactly; a one-way slab stops `+x` flow and leaves `-x`
  flow; an empty list changes nothing bit for bit; a wrong mask length is an
  error; twenty steps against a slab keep its inside below 1e-6 of density.
- Mask tests: the factor is the strength inside and 1 outside, inverted the
  other way; a chained mask multiplies both; a density mask leaves temperature
  and velocity alone, and a temperature mask leaves density alone.
- Mesh tests: a small OBJ voxelises to a non-zero count inside its own box and
  zero outside; an over-size file and an empty file each give `GraphError::Mesh`.
- Two 1280x720 shots on lavapipe, looked at: `collider_wall.png` (frame 208)
  and `collider_block.png` (frame 238).

### Not done / weak

- The collider masks are eight copies of the whole grid in `openember-gpu`
  (about 64 MB at 128^3), because a slot must be bound before the submit.
- `apply_colliders` runs once per frame, before the step, not inside every
  substep. Smoke can enter a solid cell for one substep and is cleared on the
  next frame.
- `floor_mask` removes the heat at the source, so the jet is cold smoke; there
  is no per-cell mask on the solver fields, only on the injected ones.
- No mesh preset ships: the OBJ loader is tested with a generated file only.
- No hardware GPU; all shots are lavapipe.

## 2026-12-11 — Emitter velocity and temperature on their own channels

### Done

- New additive GPU method `GpuSolver::inject_fields(&FieldSource)`: one box of
  cells, density, temperature and velocity together. Each field is mixed
  towards the source value by the per-cell weight, so a steady emitter holds
  its gas instead of piling it up. An empty box skips every dispatch; a box
  past the grid is clamped; a wrong slice length is an error.
- `sample::emitter_fields` samples every active emitter into one box: density
  from `fuel`, temperature from `temperature`, velocity from `velocity` times
  `velocity_rate` with a deterministic ±15 percent jitter.
- The app injects those three fields every frame instead of uploading fuel.
  Nothing is burned for a graph preset, so heat and density are independent.
- Two new presets: `dust_jet` (cool, fast, sideways, no fire) and `hot_lowjet`
  (hot, dense, barely moving). Eight graph presets in the menu now.
- Old presets keep their numbers: `fuel` is the old fuel times the old
  temperature, `temperature` is the old heat. box_jet 2.2/2.2, hollow_torus
  0.6/1.0, two_emitters 2.8/2.8 and 0.15/0.3, plume 0.325/0.50, force presets
  2.2/2.2.
- Split the two long files: `force.rs` 224 -> 77 with `force_layout.rs` (186),
  `force.wgsl` 220 -> 164 with `noise.wgsl` (69). Every file is under 200 lines.
- `openember-mcp`'s still-render test now accepts the `gpu` renderer name as
  well as `cpu-projection`, so it passes when a Vulkan device is visible.

### Checked on this machine

- `cargo fmt --all --check` exit 0. `cargo clippy --all-targets -- -D warnings`
  exit 0, no warnings. `cargo test --all` exit 0: 94 passed, 0 failed.
  `cargo build --release` exit 0.
- Old preset parity, lavapipe, unchanged: 32^3 1.192e-6 / 2.563e-6 / 1.311e-5;
  MacCormack 2.384e-7 / 4.768e-7 / 2.125e-5; fuel 4.172e-7 / 2.623e-6 /
  9.537e-7; 64^3 4.172e-7 / 9.537e-7 / 8.398e-5; 128^3 6.557e-7 / 1.907e-6 /
  1.729e-5.
- GPU tests: an empty injection gives bit-for-bit the same numbers as
  `step_device`; density and temperature reach their targets exactly; the mean
  speed inside a 2 m/s box is 2.0 within 1e-3 and zero outside.
- Graph tests: fuel alone sets density, temperature alone sets heat (ratio 4.0
  for 2.0/0.5), velocity is direction times rate, the jitter is bounded and
  deterministic, an inactive emitter gives an empty box, the box covers the
  emitter, the two new presets compile, and the old fuel numbers are unchanged.
- Three 1280x720 shots on lavapipe, all viewed: `emitter_dust_jet.png`
  (frame 224), `emitter_hot_lowjet.png` (frame 228), and `shape_box_jet.png`
  re-shot at frame 221.

### Not done / weak

- The fuel field and `sample::emitter_field` are still there and still tested,
  but the app no longer uses them for graph presets. The classic presets
  (plume, explosion, candle, chimney) still use the device burner.
- The source buffer for the injection is sized for the whole grid (about 50 MB
  at 128^3), because the box size is only known at call time.
- No hardware GPU; all shots are lavapipe.

## 2026-12-11 — Forces that move the smoke

### Done

- Force nodes do real work in the solver: `noise`, `wind`, `vortex`, `point`
  and `directional`, each with its own parameters, a position and a rotation.
  The rotation turns the direction or the axis, like a shape.
- Per-channel mask: density, temperature and the three velocity components.
  A force with no channel ticked does nothing. The mask is stored in the
  document and honoured in the shader.
- Mask chain: a Force linked into another Force limits it. The compiler ANDs
  every mask in the chain, so the second force can only touch fewer channels.
- New GPU path, additive: `GpuSolver::step_with_forces` runs one
  `apply_force` dispatch per force per substep. `step_device`, `encode_substep`
  and every old pass are unchanged; `new()` only gained a field. An empty force
  list gives bit-for-bit the same numbers as `step_device` (a test checks it).
- Three new graph presets in the Presets menu: `vortex_plume`, `wind_gust`,
  `noise_burst`. All three start from the box jet, so the force is the only
  difference between them.
- The Scene dropdown now shows the loaded document name (`vortex_plume`)
  instead of the word Plume.

### Checked on this machine

- `cargo fmt --all --check` exit 0. `cargo clippy --all-targets -- -D warnings`
  exit 0, no warnings. `cargo test --all` exit 0: 83 passed, 0 failed (65
  before, so 18 new). `cargo build --release` exit 0.
- Old preset parity, lavapipe, unchanged from before this piece: 32^3 40 steps
  density 1.192e-6, temperature 2.563e-6, velocity 1.311e-5; MacCormack 2.384e-7
  / 4.768e-7 / 2.125e-5; fuel and combustion 4.172e-7 / 2.623e-6 / 9.537e-7;
  64^3 4.172e-7 / 9.537e-7 / 8.398e-5; 128^3 6.557e-7 / 1.907e-6 / 1.729e-5.
- Nine GPU tests assert numbers, not just "it ran": wind adds strength times dt
  on the ticked channel only, the vortex turns the other way on each side of its
  axis, the point force pulls or pushes, directional adds strength times dt,
  noise is finite and varies between cells, a density-only mask leaves velocity
  at zero, a velocity-only mask leaves density and temperature at zero, two
  forces add, and an empty list matches `step_device`.
- Nine graph tests: mask bits, a rotation turning the push vector, the mask
  chain, a mask with no channel, save -> load -> compile, the three presets
  compiling, the old plume force, and an old file with `frequency`.
- Three 1280x720 shots on lavapipe, all viewed: `force_vortex_plume.png`
  (frame 201), `force_wind_gust.png` (frame 238) and `force_noise_burst.png`
  (frame 197).

### Not done / weak

- Emitter `velocity` and `velocity_rate` still do not reach the solver. The
  field injection method (density, temperature and velocity together) that this
  needs was not added in this piece.
- A force that ticks density or temperature carries that field with a coarse,
  one-step-old copy of it. The presets tick velocity only.
- `crates/openember-gpu/src/solver/force.rs` is 224 lines and `force.wgsl` 220,
  a little over the 200 guide, because the pass holds its eight uniform slots.
- No hardware GPU; all shots are lavapipe.

## 2026-12-11 — Emitter shapes, falloff and three shape presets

### Done

- Shape nodes have four kinds: box, sphere (with a shell for a hollow ball),
  cylinder (capped, or an open tube wall) and torus. Each has a position, an
  Euler rotation in degrees, an optional radial falloff and a list of holes,
  where a hole is a box, sphere or cylinder cut out of the shape.
- `sample::emitter_field` turns N compiled emitters into the fuel field the
  solver reads, with shape, holes, falloff and mask applied. Emitters carry
  fuel, temperature, velocity, velocity rate, start time and duration.
- Three graph presets: `box_jet`, `hollow_torus`, `two_emitters`. They are in
  the Presets menu under a separator and load through the same document and
  compiler as the plume.
- The classic path (plume, explosion, candle, chimney) still uses the device
  burner and renders as before.

### Checked on this machine

- `cargo fmt --all --check` exit 0. `cargo clippy --all-targets -- -D warnings`
  exit 0, no warnings. `cargo test --all` exit 0: 65 passed, 0 failed.
  `cargo build --release` exit 0.
- 27 of the tests are in `openember-graph`: 26 tests and 1 doctest. The new
  ones cover a box and a sphere inside and outside, a hollow sphere with an
  empty core, a torus with an empty middle, falloff zero against no falloff, a
  hole, a rotation, two emitters writing into one volume, and save -> load ->
  compile giving an equal emitter list.
- Three 1280x720 shots on lavapipe under Xvfb, all viewed: `shape_box_jet.png`
  (frame 229), `shape_hollow_torus.png` (frame 267) and
  `shape_two_emitters.png` (frame 219).
- The torus preset uses buoyancy 0. With any lift the ring climbs out of its
  own hole and reads as a column by frame 200, so the ring is held in place.

### Not done / weak

- Emitter `velocity` and `velocity_rate` are stored and compiled but not
  applied: the frozen GPU solver exposes no host path to its velocity field.
- Emitter temperature is folded into the fuel load, because the solver burns
  fuel into heat and smoke at fixed ratios. Two emitters differ in brightness
  and density, not in temperature alone.
- The left panel's Scene dropdown still shows Plume while a graph preset runs;
  the node graph panel and the menu bar message name the real document.
- No hardware GPU; all shots are lavapipe.

## 2026-12-11 — Node graph document, links and compiler

### Done

- New crate `openember-graph`: `Document` (version 1, one JSON file, `.oeg`),
  five node kinds with their own typed parameter sets, typed pins and links,
  and a compiler to the frozen `SimParams` plus an emitter list. `Grid`,
  `SimParams`, `Volume`, `Solver` and `Exporter` are unchanged.
- Rules: one Simulation node, an output pin feeds one input pin, an input pin
  takes many links, links join pins of the same type, a cycle is refused.
- Every field has a serde default, so a short or older file loads; a document
  version above 1 is refused.
- The plume preset ships as a graph (`presets::plume_document()`). The app
  loads it at startup and from Presets > plume. The compiled values equal
  `ScenePreset::Plume.params()` and `presets/plume.json` field for field.
- The window has a read-only Node graph panel: the document name, the nodes
  with their values, the four links and the compile line.

### Checked on this machine

- `cargo fmt --all --check` exit 0. `cargo clippy --all-targets -- -D warnings`
  exit 0, no warnings. `cargo test --all` exit 0: 51 passed, 0 failed, one GPU
  harness printed its SKIP line (no Vulkan loader in the plain environment).
  `cargo build --release` finished in 2m09s.
- 13 of the tests are in `openember-graph`: 12 tests and 1 doctest.
- The window ran under Xvfb (:99, 1280x720) with lavapipe. Two 1280x720
  captures, both viewed: `assets/screenshots/app_window.png` (frame 140, node
  graph panel on the right) and `assets/screenshots/graph_preset.png` (Presets
  > plume, menu bar shows "compiled graph plume: 5 nodes, 4 links, 1
  emitter(s)").
- Xvfb calls `/usr/bin/xkbcomp`, which does not exist here, and reads its
  keymap data from `/usr/share/X11/xkb`. The packages were extracted into
  `/tmp/vkroot` and Xvfb ran under `proot` with those two paths bound. That is
  a local workaround, not a project dependency.

### Not done / weak

- The panel is read-only: there is no way to add, link, move or edit a node yet.
- Force nodes store their parameters and survive a save, but the solver does
  not read them, as agreed for this piece.
- The Render node carries `ambient_light`, and nothing renders it yet.
- No hardware GPU; the screenshots come from lavapipe.

## 2026-12-11 — 0.1.0 window and release polish

### Done

- Candle flame source heat is 1.8, buoyancy 0.015 and damping 4. It renders as
  a teardrop about twice as tall as it is wide over the wax body.
- The real app window ran under Xvfb with lavapipe. `app_window.png` shows the
  File and Presets menus, the Scene dropdown open on Plume, Explosion in a box,
  Candle and Chimney, the parameter groups with sliders and Reset buttons, and
  live smoke in the viewport.
- The window needed an Xvfb server plus `xkbcomp` and `libxkbcommon-x11`; both
  were extracted locally because apt cannot install as root here. The text was
  tofu until `egui` was built with its `default_fonts` feature.
- The README quickstart commands were run, the app install line was added, and
  the four presets each have one line.
- `CHANGELOG.md` now has the 0.1.0 section and the version is 0.1.0 in the
  workspace.
- 128³ at six fixed substeps took 868.8 ms per step on llvmpipe (LLVM 20.1.2,
  256 bits), a software Vulkan device.

### Not done / weak

- No hardware GPU; the 8 ms frame gate is still open.
- The plume is one broad connected region at 86% of the bright area.
- The window was run on Xvfb, not on a real desktop with a hardware driver.

## 2026-12-11 — Phase 7e: solids and a standing column

### Done

- The chimney now has a dark stone block with a round hole at the wall. Its
  source starts at the hole, buoyancy is 2.0, heat is 1.6, and the crosswind is
  a light drift. It runs 200 steps and forms a tall, narrow column.
- The candle has a cream wax cylinder, a black wick and a warm point light at
  the flame base. The volume source starts at the wick top.
- Solids are analytic shapes in the raymarch shader. They share the depth order
  with the smoke, cast a soft floor shadow, and are lit by the key light plus
  the flame light.

### Column measurement

96³, 200 steps, height where density falls to half its peak, width at that
height measured against half of that layer's peak:

| preset | height | width |
| --- | ---: | ---: |
| chimney | 0.82 m | 0.14 m |
| plume | 0.55 m | 0.23 m |

The chimney is taller and narrower than the plume.

### Stills

All four were rendered at 96³ and viewed. Region counts at the final frame:
plume 2 regions, largest 86.4%; explosion 12 regions, largest 15.6%; candle 1,
100%; chimney 1, 100%.

- Plume: billowing smoke, reads as a plume.
- Explosion: fireball with red burning fragments, reads as an explosion.
- Candle: wax body, black wick, yellow flame and a soft shadow; reads as a candle.
- Chimney: stone block with smoke leaving the hole and rising; reads as a chimney.

### Not done / weak

- The plume is one broad connected cloud at 86% of the bright area.
- The candle flame is tall; a shorter teardrop would read better.
- The live app window was not viewed; stills use the app source path.
- All GPU numbers are software Vulkan.

## 2026-12-11 — Phase 7d: honest presets

### Done

- The burner runs every frame in all four presets. Explosion injects a strong
  burst for frames 0 to 7 at 12 holes, then shrinks its heat and radius.
- Plume uses a three-hole ring. Candle uses one small hole plus a smoke-only
  source above the flame. Chimney uses one wide side-wall opening and a slow
  wind, so it leaves the wall sideways.
- Wind was validated but never applied. Both solvers now add `wind * dt` in
  the force pass. This is what makes the chimney leave the wall.
- The app menu has Plume, Explosion, Candle and Chimney. A test loads each
  `presets/*.json` and compares every simulation and render field with the
  menu preset, so the two cannot drift.

### Per-preset proof

96³, 110 device steps, one still each, all viewed:

| preset | holes | regions | largest | still |
| --- | ---: | ---: | ---: | --- |
| plume | 3 | 2 | 57.0% | `preset_plume.png` |
| explosion | 12 | 12 | 15.6% | `preset_explosion.png` |
| candle | 1 | 1 | 100% | `preset_candle.png` |
| chimney | 1 | 1 | 100% | `preset_chimney.png` |

Emission threshold is `max(fire_threshold, 0.8)`; smoke presets use density
above 1.6. Regions have at least 8 cells.

### Verdict

- Plume reads as a billowing plume, not a straight column.
- Explosion reads as a burst that breaks into burning fragments.
- Candle reads as a small yellow flame with a thin grey smoke thread.
- Chimney reads as a wide grey wall plume, but it is a flat sheet rather than
  a tall column.

### Not done / weak

- Chimney needs more vertical rise to read as a column.
- Candle has no wick or candle body; only the flame and smoke.
- Plume and candle each have one connected bright region, so they do not meet
  the earlier multi-region target; that target was for the fire.
- The live app window was not viewed; stills use the same source path.
- All GPU numbers are software Vulkan.

## 2026-12-11 — Phase 7c: multi-hole burner and shape

### Done

- Burner injection now uses 1 to 12 holes on a near-square grid. Each hole has
  its own noise phase; `burner_holes` and `burner_spacing` (metres) are new
  fields in `SimParams`, `SceneSim` and the scene files. The CPU and GPU
  emitters use the same layout.
- A high-frequency integer hash roughens the fuel temperature and adds a
  ragged term to buoyancy every two cells on both solvers.
- A second vorticity confinement pass adds `confinement` on top of
  `vorticity`. The GPU reuses the curl buffers in a new `confinement` entry
  point.
- The app has a Fire group with Burner holes (1 to 12), Hole spacing and
  Confinement. The Explosion preset defaults to 4 holes, 0.30 m spacing and
  3.0 confinement; the plume keeps one hole.

### Proof

128³, 110 device steps, emission threshold 2.0 (temperature, density above
0.05). Connected regions of at least 8 cells:

- fire: 4 regions, largest 38.0% of 1,214 bright cells.
- fire at threshold 0.9: 4 regions, largest 33.1% of 3,496 cells.
- plume: no emission above 1.6 (smoke preset). On density above 1.6 it has 1
  region and 100% of 166 bright cells. The target applies to the fire; the
  plume is deliberately one source.

The fire still is `assets/screenshots/plume_fire_128.png`: 47.9 s for the
steps, 48.3 s for 1280 x 720 at 64 samples. It was viewed and shows four
separate tongues with a ragged smoke cap. Parity at 1e-3 still passes: 32³
velocity 1.311e-5, 64³ 8.398e-5, 128³ 1.729e-5. No tolerance changed.

### Not done / weak

- The plume preset still has one hole, so it cannot meet the multi-region
  target; this is intended.
- The app's Explosion preset still seeds one burst directly and does not run
  the burner every frame, so the live window was not seen with the four-hole
  fire.
- No hardware GPU; all still and parity numbers are software Vulkan.

## 2026-12-11 — Phase 7b: the look

### Done

- Bloom: `bloom.wgsl` extracts above a threshold at half and quarter
  resolution, blurs each with a nine-tap separable gaussian, and the tone pass
  adds both. One strength and one threshold are in `RenderSettings`.
- Tone mapping is Stephen Hill's fitted ACES RRT and ODT, not the old
  Narkowicz fit. Exposure is now in stops and a white point maps the flame core
  to white. A 4x4 ordered dither of half an 8-bit step is added before the sRGB
  write.
- Self-shadow: a second, coarser march (8 steps, 1.8 times the step length)
  runs along the key light and its transmittance multiplies the short 24-step
  march. Ambient smoke light is lower, so one side reads darker.
- Flame ramp: dark red to orange to yellow to white, driven by temperature
  above the threshold multiplied by density. Thin hot gas stays orange; only
  dense hot gas reaches white. The per-step blackbody `pow`/`log` calls are
  gone.
- Room: the ground runs from warm near the base to dark at the horizon, a
  faint warm band glows on the horizon behind the plume, and the dither kills
  banding in that gradient.
- The app panel gains Exposure (stops), White point, Bloom and Bloom threshold.
  Scene JSON keeps its version 1 fields; the new look uses defaults there.

### Proof

720p, 64 samples, lavapipe, same scenes:

| still | before | after | ms/sample before | after |
| --- | --- | --- | --- | --- |
| smoke | 36.2 s | 35.2 s | 566.1 | 550.0 |
| fire | 56.2 s | 56.1 s | 878.8 | 877.1 |

Both stills and `assets/screenshots/plume_fire_before_after.png` were viewed.
The fire has a white-yellow core, orange edges and a bloom halo. The smoke has
a warm base, dark horizon and gentler lit/dark sides. The net time is flat:
the low-resolution blooms are cheap and the cheaper ramp pays for the extra
shadow march; the VM varies by about 20%.

The accumulation example's high-pass std at 1/16/64 samples is 4.246, 1.127
and 0.876. The old flat-room numbers were 1.093, 0.333 and 0.287.

### Not done / weak

- The fire is still one smooth ribbon, not several detached tongues; the
  simulation shape, not the shading, limits it.
- The smoke's lit and dark sides are visible but subtle; a single key light
  and a translucent plume leave little contrast.
- No bloom on the live window was seen; only the offscreen stills were viewed.
- No hardware GPU; all times are software Vulkan.

## 2026-12-11 — Phase 6c: no copies, deeper V-cycle, threaded CPU

### Done

- `GpuSolver::step_device` keeps density, temperature, velocity and pressure on
  the device. Two compute passes copy density and temperature into R32Float 3D
  textures after each step; nothing crosses the bus. `read_volume()` is kept
  for export, stills and tests. `density_texture()` and
  `temperature_texture()` expose the live fields, and
  `VolumeRenderer::set_volume_gpu` binds them without an upload. The app now
  uses this path; VDB export reads once on demand.
- The projection is recursive to 4³: 2 pre-smooths, residual restriction,
  recursion, trilinear prolongation, 2 post-smooths at every level. Jacobi is
  red-black (two colour dispatches per sweep). At 128³ that is 6 levels.
- The CPU solver mirrors the same recursion, uses red-black Jacobi, and splits
  divergence, smoothing, restriction, prolongation and gradient over z slabs
  with `std::thread::scope`. The bit-identical determinism test still passes.
- Device-side plume emitter: the app injects with the existing turbulence
  noise field, so no volume upload is needed. Emitter shader: `emit.wgsl`.
- VDB byte fixture at pre-6c HEAD and a 32³ exact-byte test
  (`openember-io/tests/vdb_bytes.rs`). Builds an analytic field, so it guards
  the encoder, not the solver numerics.

### Proof

Parity, tolerance 1e-3 unchanged: 32³ velocity 3.219e-5; 64³ 2.083e-4; 128³
2.122e-5. Copy cost at 128³, 4 substeps (median of 5): 904.0 ms with copy,
796.7 ms device, 40.7 ms readback alone; 107.3 ms removed.

Benchmark 128³ GPU: 327 -> 236 ms (1 substep), 867 -> 825 (4), 1534 -> 1748
(8). CPU 128³: 1229 -> 900 (4), 2487 -> 1975 (8); 64³ 4 substeps 168 -> 122.
Stills: `plume_128.png`, 110 device steps in 27.4 s, 720p render 8.4 s.

### Not done / weak

- 8 substeps is slower than 6b: red-black doubles the smoothing dispatches.
- The app's device path uses `substeps` as a fixed count; the CFL rule runs only
  on host `step` calls.
- Export and stills still call `read_volume` once; that copy remains.
- The 128³ still is small and dim in frame.
- No hardware GPU; the 8 ms gate at 128³/6 substeps is open.
- CPU 32³ stays serial and slightly slower than 6b.

## 2026-12-11 — Phase 6b: multigrid, adaptive substeps and 128³

### Done

- Pressure projection is a two-level V-cycle on both paths. Fine: two Jacobi
  sweeps, residual restriction (8-cell average), coarse Jacobi with
  `pressure_iterations` as the count, trilinear prolongation added back, one
  fine Jacobi sweep. Jacobi remains the only smoother and the CPU stays the
  reference. GPU shader: `solver/multigrid.wgsl`; coarse buffers are half-size.
- Adaptive substeps: the CFL rule uses `0.5 * cell / max_speed` and caps at
  `SimParams::substeps` (now a ceiling, default 8). `Solver::last_substeps()`
  reports the count; the CLI prints it in `step` and `run`, the UI shows it.
  A new `adaptive_substeps` flag turns the rule off for exact benchmarks.
- App defaults to 128³ (Final), falls back to 64³ only when
  `max_texture_dimension_3d < 128`. The app now runs `GpuSolver`, not the CPU
  solver. A Detail slider scales primary raymarch steps; the volume sampler
  is already trilinear, so a 128³ field reads through the same filter.
- Benchmark: `openember-cli benchmark --matrix` runs 32/64/128³ at 1/4/8
  substeps and prints the count used. CPU rows use `OPENEMBER_CPU=1`.
- New 64³ parity check; 32³ and 128³ checks still run. Tolerance 1e-3.

### Proof

Parity max differences (density / temperature / velocity): 32³, 40 steps
2.861e-6 / 8.225e-6 / 3.314e-5; 64³, 16 steps 2.980e-7 / 9.537e-7 /
2.078e-4; 128³, 2 steps 1.192e-7 / 4.768e-7 / 2.116e-5. MacCormack and fuel
checks stay under the same tolerance. No tolerance was changed.

Benchmark, GPU 128³: 444.8 -> 327.2 ms at 1 substep, 1209.3 -> 867.4 at 4,
2059.9 -> 1534.0 at 8. 64³: 71.5 -> 52.3, 229.6 -> 157.3, 382.8 -> 268.5.
Full table in `docs/PERFORMANCE.md`. Fresh 128³ plume at 64 samples:
`assets/screenshots/plume_128.png` (110 steps in 44.2 s, 720p render 10.6 s).
A repeat matrix run on the same shared VM was about 20% slower; both runs are
recorded in `docs/PERFORMANCE.md`.

### Not done / still weak

- The 8 ms gate is not measured; software 128³ at 6 substeps is about 1.2 s.
- Only one coarse level; a full recursive V-cycle may converge better.
- GPU `step` still copies the full volume to the host and back every frame.
- The 128³ still shows finer wisps but the plume is small in frame and dim.
- CPU 128³ is slower than GPU at every count and still single-threaded.

## 2026-12-11 — Phase 6a: accumulation, noisy fuel and contact shadows

### Done

- Temporal accumulation in `openember-render`: the raymarch writes HDR, the
  current frame is blended into an `accum` texture with weight `1/(n+1)` and
  the result is copied to `history`. The budget is 256 samples
  (`SAMPLE_BUDGET`). HDR targets are recreated on a size change, which also
  resets the sample count.
- The app owns reset: a `RenderKey` snapshot of yaw, pitch, zoom, sim and
  render params, frame and grid. Any change resets history; a paused frame
  stays on the key and keeps accumulating. The UI shows `samples / 256` and
  the window repaints while paused under budget.
- Paused quality is 320 primary, 24 volume-shadow, 24 ground-shadow steps;
  playing quality is 160 / 10 / 10. Blue noise is seeded by the sample index,
  not the simulation frame, so accumulation averages the ray jitter.
- The ground contact shadow is a separate R16Float prepass with fixed steps
  and a separable 5-tap box blur (H then V) at radius 2 on pause; the raymarch
  samples the blurred map. No ground-shadow ray jitter remains.
- Fuel injection is jittered by a 3-octave value-noise field (`source_noise`,
  per-preset strength 0.55 plume / 0.9 fire) and the fire skips low-noise
  cells. Injection temperature and upward velocity are scaled by the local
  velocity curl. The fire preset raises vorticity to 3.2 and turbulence to
  4.2 in the UI and `presets/explosion.json`; the stills use 5.0 turbulence.
- `render_screenshot` takes a sample count; CLI `render still` reports
  `samples: 64`.

### Proof

Two new stills at 1280 x 720 and 64 samples: `plume_smoke.png` (41.7 s) and
`plume_fire.png` (67.2 s). Both were viewed. The fire is a leaning ribbon with
two side tongues instead of one sphere; the smoke column has lumps and a
detached wisp. The contact shadow is soft with no salt-and-pepper grain.
`examples/accumulation.rs` renders 1/16/64 samples. High-pass patch std falls
1.093 -> 0.333 -> 0.287.

What is still wrong: the fire is one connected ribbon, not several detached
tongues; the smoke is still a lumpy column with little fine curl; the room,
ground and flame colours are flat; 24 fixed volume-shadow steps leave a noise
floor that accumulation cannot remove.

### Checks

- `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings`
  pass. Tests pass, including `accumulation_resets_on_a_camera_move` and
  `accumulation_resets_on_a_parameter_change` in `openember-app`.

### Not done

- 6b solver work: no change to advection, pressure or combustion.
- No hardware GPU; all times are lavapipe.

## 2026-12-11 — Phase 7: the MCP server

### Done

- New crate `crates/openember-mcp`, binary `openember-mcp`. It speaks
  newline-delimited JSON-RPC 2.0 over stdio and pins protocol revision
  **2025-06-18**. It handles `initialize`, `tools/list`, `tools/call`,
  `resources/list`, `resources/read`, `prompts/list`, `prompts/get` and `ping`.
  Unknown methods get -32601, unknown tools/prompts -32602, unknown resources
  -32002, bad JSON -32700 and notifications get no reply.
- The CLI was split into a library (`openember_cli::execute`). MCP tools build
  table-order tokens from typed JSON arguments and call that function, so both
  front ends use the same parser and actions. A tool name with a space is one
  token, never a shell string.
- Tools are generated from `COMMANDS`: exact name, `summary` as the
  description, and an input schema from args and flags. Results carry
  `version`, `ok`, `_meta.exitCode` and `structuredContent`; tool failures set
  `isError: true` and the normal `error.code`.
- Resources: `openember://params` (types from `PARAMETERS`, defaults read from
  `SimParams` and `SceneRender`, current scene values), `openember://scene`,
  `openember://presets`, `openember://benchmark`.
- Prompts: `make a plume` and `make an explosion in a box`, with `frames` and
  `resolution` arguments and real steps.
- Safety: every path is normalized and checked against the canonical working
  folder, including symlink escapes; the voxel cap still applies unless
  `allow-large`; no network and no telemetry.
- `README.md` and `docs/AI.md` give the pinned version, Claude Code setup, a
  generic client config and three example prompts.

### Proof

`crates/openember-mcp/tests/stdio.rs` starts the binary as a real stdio client
with `OPENEMBER_CPU=1` and runs `initialize`, `tools/list`, `new`, `run` with 20
frames, `set` two fields, `export vdb`, `render still`, `benchmark`, both
prompts and all four resources. It asserts JSON ids/versions, `isError`, exit
codes in `_meta`, PNG dimensions, the current scene, and the path and budget
refusals. A second test compares the MCP `tools/list` names to
`COMMANDS` and the generated CLI help; it fails on one missing or extra entry.
Result: 2 passed in 2.2 s. Files: scene 637 B, frames + sheet 46,607 B,
`plume.vdb` 588,813 B, `still.png` 1,917 B at 320x180, 21 PNGs.

### Checks

- `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings` pass.
- `cargo test -p openember-mcp` passes; the CLI end-to-end test still passes.

### Not done

- No HTTP transport, auth or multi-client handling; stdio only.
- No hardware GPU was tested (lavapipe only).
- Tools keep the table names with spaces. A client that rejects names outside
  `[A-Za-z0-9_-]` needs a client-side alias; the server does not rename them,
  so the CLI and MCP lists stay identical.

## 2026-12-11 — Phase 6: the headless CLI and Agent API

### Done

- `openember-core::COMMANDS` is the single command table. Every entry has a
  name, an LLM-facing summary, positional args with type/required/variadic/
  default/help, and flags with type/default/help. `PARAMETERS` is the matching
  table for the 20 scene fields. `help_text()` renders the table; the CLI parses
  and prints help from it, with no second copy.
- New binary `openember-cli` in `crates/openember-cli`. Verbs: `doctor`, `new`,
  `run`, `step`, `set`, `export vdb`, `export flipbook`, `render still`,
  `params`, `preset list`, `preset apply`, `benchmark`.
- Every command accepts `--json` and puts `version: 1` in the object. Success
  exits 0. Failure exits 1 with a JSON error object on stdout and a code
  (`usage`, `io`, `scene`, `version`, `budget`, `unknown_preset`, `sim`,
  `export`, `gpu`). No prompt or interactive wait exists.
- Backend: a headless GPU adapter is used when present. With no adapter the CPU
  solver runs at 32³ or less and the text and JSON output say so. `OPENEMBER_CPU=1`
  forces that path for CI. `render still` falls back to a front-view CPU image
  when no GPU renderer exists.
- Voxel limit 2,097,152 (128³); `--allow-large` bypasses it. Presets are embedded
  so `preset apply` works from any directory. Scenes stay version 1.
- `docs/AI.md` gives setup, the table shape, the JSON/exit contract and the MCP
  mapping.

### Proof

`crates/openember-cli/tests/e2e.rs` runs the whole cold-start job with no
window, forcing `OPENEMBER_CPU=1` so it is headless on Linux, macOS and Windows:
`doctor`, `new`, 120 frames, `set` two fields, VDB export, 1920x1080 still,
flipbook 1-12, preset list/apply, params, step, benchmark, and three expected
errors. It checks exit codes, `version`, file presence, PNG dimensions, the
edited scene values and sizes. It passes in 10.1 s.

CPU fallback run output:

```
run: 120 frames, 32^3, 4819 ms, 225354 PNG bytes, sheet 27751 bytes
vdb: 593167 bytes, grids density+temperature, 120 frames
still: 1920x1080, 43589 bytes, renderer cpu-projection, 1354 ms
export flipbook 1-12: 12 frames, 16933 PNG bytes, sheet 16513 bytes
scene 637 B; 120 frames + sheet 253105 B; candle.json 632 B
```

GPU (lavapipe) run on the same machine: 120 frames in 6068 ms, VDB 593167 B,
still 1920x1080 381090 B in 3286 ms. The still was viewed and shows the smoke
column; the 120-frame sheet shows the plume rising and breaking up.
`benchmark --res 128 --json` ran on lavapipe: 10 steps in 4063 ms, 406.3
ms/step, 2.46 steps/s.

### Checks

- `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings` pass.
- `cargo test -p openember-cli --test e2e` passes; core table tests pass.

### Not done

- No MCP server is in this repo; `docs/AI.md` defines the mapping only.
- The GPU was lavapipe (software Vulkan); no hardware GPU was tested.

## 2026-12-10 — Phase 5: VDB, PNG flipbook and scene files

### Done

- `openember-io` writes OpenVDB version 224 with two 32-bit float grids,
  `density` and `temperature`, grid type `Tree_float_5_4_3`. The tree is one
  32^3 node, one 16^3 node and 8^3 leaves; only leaves that differ from the
  background are stored. A uniform-background volume stores no leaves, only the
  background value.
- Grid metadata: `name`, `class = "fog volume"`, `file_compression`,
  `is_saved_as_half_float`, `file_bbox_min`, `file_bbox_max`, `world_bbox_min`
  and `world_bbox_max`. The transform is an `AffineMap` with a diagonal scale
  of `cell_size`, so index (0,0,0) is the centre of the app's cell (0,0,0).
- An independent parser in `tests/vdb.rs` reads the header, metadata,
  transform, node masks, compression bytes, active values, min/max and one
  sampled voxel, and requires the file to end exactly after the last grid. A
  second test reads the file with `OpenVDB-rs`, an independent OpenVDB
  implementation.
- PNG flipbook from density: an orthographic front view (x across, y up, max
  through z), white smoke, alpha from density. Numbered frames, a 4x4 sheet,
  and a `--range` example that runs a real 32^3 plume.
- Scene JSON version 1 with all 15 `SimParams` fields, the render settings and
  the preset name. Missing files, wrong versions and invalid JSON give clear
  errors. Unknown fields are ignored. The app has File and Presets menus with a
  path dialog for save, open and VDB export.
- Presets `plume`, `explosion`, `candle`, `chimney` ship in `presets/` and are
  listed in the Presets menu.
- Details and limits: `docs/FORMATS.md`.

### Checked on this machine

- `cargo fmt --all --check` — exit 0.
- `cargo clippy --all-targets -- -D warnings` — exit 0.
- `cargo test -p openember-io` — 12 tests pass across VDB, OpenVDB-rs, PNG and
  scene suites.
- `OpenVDB-rs` reads a synthetic 32^3 file: `density` and `temperature`, 24,576
  active voxels each, class `FogVolume`.
- Real 32^3 plume run: 12 PNG frames, each about 1.4 KB; `sheet.png` 16,507
  bytes with 12 tiles; `plume.vdb` 571,397 bytes. `OpenVDB-rs` reads that real
  file as `density` and `temperature` with 30,208 active voxels each.
- Scene round trip keeps every field; saved scene 633 bytes. Presets are 585 to
  594 bytes.

### Not verified

- **Blender and Houdini were not opened.** The format passes an independent
  reader and the in-repo structural parser, but a person must open a file in
  each program before claiming compatibility.
- The app menu, path dialog and menu layout were not seen. The headless test
  checks that a top menu bar leaves the viewport below it, not the painted menu.

### For the CLI agent

- `openember_io::write_vdb(path, &grid, &volume)` and
  `write_vdb_with_background(path, &grid, &volume, background)`.
- `openember_io::density_front(&grid, &volume, width, height)` plus
  `write_rgba_png` and `write_sheet_png`; see the `flipbook` example for
  `--range start..end` and `--out`.
- `openember_io::load_scene(path)`, `save_scene(path, &scene)`,
  `Scene::new(preset, &sim, render)`, `load_preset(name)`.

## 2026-12-10 — Phase 4: app shell and parameter panel

### Done

- `openember-ui` now owns a real `UiState`: `SimParams`, `RenderKnobs`,
  resolution, scene preset, playing, frame, elapsed and the camera view.
  `show` returns the viewport and a one-shot step request. Every control writes
  the live value; no control is disabled or fake.
- The panel groups every `SimParams` field: Simulation (dt, substeps, grid),
  Forces (buoyancy, gravity, wind, vorticity), Turbulence (strength, seed),
  Combustion and cooling (ignition, cooling, ambient, density loss, velocity
  damping), Advection (MacCormack), Projection (Jacobi iterations) and Render
  (exposure, smoke sigma, emission, fire threshold). Each group has a Reset
  button that restores that group only.
- Transport has Play/Pause, Step, a frame counter and elapsed simulated time.
  Space toggles play, the right arrow steps and R resets the camera. The
  viewport supports drag to orbit and wheel to zoom; the camera pitch is
  clamped.
- Resolution presets are Draft 32^3 (32,768 cells), Preview 64^3 (262,144) and
  Final 128^3 (2,097,152), with the cell count shown. The cell size changes so
  the box stays 2.16 m on each axis.
- The scene menu has Plume and Explosion in a box. Each sets real `SimParams`
  and render values. Plume uses two substeps so a buoyancy drag moves the
  density inside one solver step. Explosion seeds a hot, dense sphere with a
  radial velocity at the box centre.
- `openember-app` runs the CPU solver behind the panel. A preset change
  rebuilds the volume and reseeds; a resolution change rebuilds the grid and
  keeps the edited parameters. One solver step runs per frame while playing,
  and a single step runs while paused. The renderer calls `set_volume` and then
  `render` with the viewport in physical pixels, then egui draws on top.
  `VolumeRenderer::set_orbit` was added for the camera; it is the only renderer
  API change.
- Window title is `OpenEmber`; the minimum window is 900 x 600. The last
  window size is not saved: this needed a config path and file format, so it
  was left out rather than half-built.
- The dev profile optimises only `openember-core`, so the live CPU step is
  usable in a debug app without changing solver code.

### Checked on this machine

- `cargo fmt --all --check` — exit 0.
- `cargo clippy --all-targets -- -D warnings` — exit 0.
- `cargo test -p openember-ui` — 2 passed. A headless egui run at 1280x720
  builds the panel against a default `SimParams` and asserts a widget for every
  one of the 15 fields; it also asserts a positive viewport that does not
  overlap the 300-point panel.
- The buoyancy test runs two identical 32^3 simulations for 10 steps, then
  steps one at buoyancy 1 and one at buoyancy 8 with two substeps. The maximum
  density difference after one step is 7.99e-3. The solver applies forces after
  advection, so one substep changes velocity and the second moves density;
  this is why the app's plume preset uses two substeps.
- `cargo build -p openember-app` — exit 0. `openember` with no display prints
  one line (`cannot create the event loop: ... neither WAYLAND_DISPLAY ...`)
  and exits 1, as before.

### Not seen

- The window, the panel, drag, the keys and the rendered plume were not seen.
  This machine has no display and no hardware GPU.
- The window at 1280x720 is checked only by the headless panel test: widget
  construction and viewport geometry. Overlap of actual painted text is not
  visible to the test.
- Window size persistence is not implemented.

### For the IO agent

- `UiState` holds the live `SimParams`, `RenderKnobs`, preset, resolution,
  frame and elapsed time. The app owns it, so the IO layer can read these
  values without a UI dependency.
- `openember_render::render_screenshot` still writes one PNG from a `Volume`.
  The app has the current volume, grid and render settings.
- Scene presets and their parameter values live in `openember_ui`. A saved
  scene should store the `SimParams` values and the preset name, not just the
  name.

## 2026-12-10 — Phase 3: volume renderer and plume stills

### Done

- `openember-render` has a `VolumeRenderer`. `set_volume` uploads the snapshot
  density and temperature into two `r32float` 3D textures with x-major layout
  and trilinear filtering; the volume bounds are closed around the cell
  centres. `render` draws a full-screen triangle into an `Rgba16Float` target,
  then a second full-screen pass applies Narkowicz's ACES fit and writes to the
  sRGB target. A viewport argument lets the app draw only in the 3D panel.
- The raymarch uses 160 primary samples with a per-pixel blue-noise jitter from
  a 32x32 best-candidate texture. Each sample takes one shadow raymarch toward
  the key light with 10 steps and a soft transmittance. Scattering is grey
  ambient plus the key light; emission is Tanner Helland blackbody colour,
  Kelvin = 900 + 1200 * clamp((T - threshold) / 4, 0, 1), multiplied by
  `FIRE_GAIN = 4`, exposure, `fire^2` and density alpha. Smoke stays grey; fire
  becomes yellow-orange, not orange fog.
- The ground plane is drawn in the same shader with a simple key-light and
  ambient model. A 10-step shadow raymarch from the plane point gives a soft
  contact shadow; it is cheap because it runs only for pixels that hit the
  plane.
- `render_screenshot` renders one frame offscreen at any size, reads it back and
  writes a PNG with high compression. It uses `openember_gpu::headless()`.
- `openember-app` now owns a `CpuSolver` on a 48^3 grid and a
  `VolumeRenderer`. It prewarms 90 steps, injects a smoke source every frame,
  steps once, uploads the volume and draws it in the existing 3D viewport.
  There are no new UI controls. The old flat ground scene is removed.
- `openember-gpu::headless()` and `Gpu::new` request `FLOAT32_FILTERABLE` when
  the adapter supports it, so `r32float` textures filter on lavapipe and on
  hardware. No solver or frozen core type changed.

### Checked on this machine

Hardware as in Phase 2; no hardware GPU. Lavapipe 25.2.8 is the software
Vulkan device.

- `cargo fmt --all --check` — exit 0.
- `cargo clippy --all-targets -- -D warnings` — exit 0.
- `cargo test --all-targets` — exit 0. The GPU test prints its SKIP line
  without the Vulkan environment; with it, the Phase 2 parity tests pass.
- `cargo build -p openember-render --example stills` — exit 0.
- Two 1280x720 stills produced headless on lavapipe:
  `assets/screenshots/plume_smoke.png` (282 KB) and
  `assets/screenshots/plume_fire.png` (182 KB), both under 400 KB.
- Final render times: smoke 1658 ms, fire 1217 ms, including readback and PNG
  encode. Across runs 0.9 to 1.9 s. These are software numbers.
- The smoke still shows a tall grey plume that bends and breaks up, with a
  contact shadow on the ground. The fire still shows a tapered yellow-orange
  flame with a grey smoke cap. Both were viewed after the last render.
- The app window was not seen: this machine has no display. The app compiles
  and `cargo check -p openember-app` is green, but its first frame is untested.

### Known limits

- The blue-noise jitter leaves visible grain in the stills at 160 samples.
  A temporal accumulation pass would reduce it; none is implemented.
- The fire is a single, fairly smooth flame. The CPU simulation at 48^3 does not
  have enough resolution for fine flame tongues, and the emission is integrated
  through a smooth temperature field.
- The plume source is a small cylinder at the bottom centre. The stills use a
  short burst and a zero-gravity setup to keep the plume inside the volume.
- The ground shadow is a single light-space raymarch with 10 steps, so its edge
  is soft but grainy.
- The 8 ms hardware gate is open. See `docs/PERFORMANCE.md`; nothing on this
  machine measures it.

### For the UI agent

- `VolumeRenderer::new(device, queue, target_format)` needs the
  `FLOAT32_FILTERABLE` feature; the app's `Gpu::new` requests it.
- Call `set_volume` after each solver step, then `render` with the physical
  viewport of the 3D area. `render` tone maps the whole target, so draw egui
  after it.
- `RenderSettings` has `exposure`, `smoke_sigma`, `emission`, `fire_threshold`
  and `zoom`, all plain `f32`, ready for sliders.
- The renderer borrows the device per call; it does not own it.

## 2026-12-10 — Phase 2: GPU solver in WGSL

### Done

- `GpuSolver` in `openember-gpu` implements the frozen `Solver` trait, so the
  same QA test can drive the CPU and the GPU. `headless()` picks a
  high-performance adapter, retries with a fallback adapter, and returns
  `GpuError::NoAdapter` with a clear message when none exists.
- Buffers are structure of arrays. Velocity uses three separate `f32` buffers;
  density, temperature, fuel, pressure, divergence, curl (three components plus
  magnitude), grid velocity and turbulence each have their own buffers.
  Velocity, scalars and fuel use ping-pong pairs; every other pass is in place.
- All 15 passes are WGSL compute entry points in `src/solver/passes.wgsl`, one
  dispatch per pass, workgroup size 8x8x2. The order matches the CPU contract:
  advect velocity, density, temperature and fuel, boundaries, buoyancy and
  gravity, curl and vorticity, turbulence, boundaries, divergence, Jacobi
  pressure with the same iteration count and clamps, gradient subtraction,
  boundaries, open-top outflow, combustion, cooling and dissipation,
  boundaries, then sanitise after the last substep.
- MacCormack is behind `SimParams::mac_cormack` and off by default. The
  turbulence field is built on the host with the CPU formulas and uploaded when
  the seed changes, so both solvers use the same field.
- Fuel stays on the device. `GpuSolver::upload_fuel` writes it; the solver
  advects, burns, cools and vents it. `read_volume` copies density,
  temperature and velocity back through a `MAP_READ` staging buffer and one
  device poll; it does not spin. `density_buffer` and `temperature_buffer`
  expose the current parity buffers for rendering.
- The GPU test target uses a custom harness. When no adapter exists it prints
  `SKIP: no GPU adapter: ...` and exits 0, so the output cannot be mistaken for
  a pass.

### Checked on this machine

Hardware: Intel Xeon Platinum 8488C, 4 vCPUs, 7 GB RAM, Linux, Rust 1.100.1.
This machine has no hardware GPU and no Vulkan loader installed. The test GPU
is lavapipe 25.2.8, the Mesa software Vulkan device (`llvmpipe`, LLVM 20.1.2,
256 bits), which reports device type `Cpu`.

Lavapipe was installed without root by extracting the Ubuntu 24.04 packages
`libvulkan1`, `mesa-vulkan-drivers` and their libraries into `/tmp/vkroot`, then
running with `VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json`
and `LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu`.

- `cargo fmt --all --check` — exit 0.
- `cargo clippy --all-targets -- -D warnings` — exit 0, no warnings.
- `cargo test --all-targets` — exit 0. Without the Vulkan environment the GPU
  target prints the SKIP line; with it, every parity run below passes.
- Parity at 32^3, 40 steps, turbulence and vorticity on: max absolute
  difference density 4.8e-7, temperature 1.3e-6, velocity 1.2e-5, against a
  stated tolerance of 1e-3 per field.
- MacCormack parity at 32^3, 12 steps: 1.8e-7, 4.8e-7, 2.9e-5.
- Fuel and combustion parity at 32^3, 16 steps, vorticity off so the test
  isolates combustion: 2.4e-7, 2.9e-6, 1.4e-6.
- Parity at 128^3, 2 steps, turbulence and vorticity on: 1.5e-7, 4.2e-7,
  9.1e-6.
- One frame at 128^3 with 4 substeps, device-only via `step_retained` (no
  upload or readback): 979 ms on lavapipe, about 245 ms per substep. This is a
  software-device number and not a hardware measurement. The 8 ms hardware
  gate cannot be checked on this machine. Software runs varied from 916 ms to
  1037 ms.

### Known limits

- Vorticity confinement normalises a near-zero magnitude gradient, so a small
  float difference can turn into a visible velocity difference at a few cells.
  With vorticity on, a 16-step combustion run reached 1.7e-3; the combustion
  test turns vorticity off to test the fuel path alone. The main vorticity run
  stays at 1.2e-5 after 40 steps.
- The performance number excludes the upload of the volume and the readback. A
  real frame should keep the state on the device and use `step_retained`.
- Fuel can be uploaded but not read back yet. Density and temperature buffers
  are exposed; the solver still owns its device, so render integration should
  share the device rather than ask the solver for it.

### For the render agent

- Density and temperature are `array<f32>` storage buffers, structure of
  arrays, one value per cell, in x-major order: `x + nx * (y + ny * z)`.
- Cell `(x, y, z)` is at simulation position `(x, y, z) * cell_size` in metres,
  with the domain spanning `0 .. (nx - 1) * cell_size`. Treat integer lattice
  points as cell centres.
- For a still, call `GpuSolver::read_volume()` and upload the returned
  `Volume` fields as a 3D `r32float` texture. Bind `density_buffer()` and
  `temperature_buffer()` directly as read-only storage buffers for raymarching.

## 2026-12-10 — Phase 1: CPU truth solver

### Done

- `CpuSolver` in `openember-core` implements the frozen `Solver` trait. It is
  single-threaded, safe Rust and the reference for every GPU result.
- Semi-Lagrangian advection of velocity, density, temperature and the internal
  fuel field. The optional MacCormack correction is controlled by
  `SimParams::mac_cormack` and is off by default.
- Forces: buoyancy from temperature, gravity, vorticity confinement and a
  seeded, divergence-free turbulence field. The turbulence seed comes from
  `SimParams::turbulence_seed`; the field depends only on the seed and grid.
- Pressure projection with `SimParams::pressure_iterations` Jacobi sweeps, a
  divergence clamp at 1e4 grid units and a pressure clamp at 1e6.
- Combustion keeps fuel inside the solver; `Volume` is unchanged. An emitter
  writes fuel with `CpuSolver::fuel_mut` and raises the temperature of the same
  cells above the ignition temperature. Fuel burns at 3.0 per second and adds
  4.0 heat and 0.5 density per unit burned. Temperature cools towards ambient
  at `SimParams::cooling`.
- Boundaries: free-slip solid walls on x and z and the bottom, open top with an
  outflow sink and no inflow.
- Input validation returns `SimError` for zero grid axes, bad cell size,
  mismatched field lengths, non-finite parameters, zero dt, zero substeps and
  zero pressure iterations. Non-finite volume values are replaced by zero.
- No allocation happens in `Solver::step`; all buffers are built in
  `CpuSolver::new`.
- Two fields were appended to the end of `SimParams`, as its own rule allows:
  `mac_cormack: bool` (default `false`) and `turbulence_seed: u32` (default
  `0x9E37_79B9`). No existing field, order, trait or signature changed.

### Checked on this machine

Hardware: Intel Xeon Platinum 8488C, 2 vCPUs, 3 GB RAM, Linux, Rust 1.100.1.

- `cargo fmt --check` — exit 0.
- `cargo clippy --all-targets -- -D warnings` — exit 0, no warnings.
- `cargo test --all-targets` — exit 0. The CPU solver suite has 8 passing
  tests and the interface suite has 4.
- `cargo build --release` — exit 0.
- Determinism: 200 steps twice in one process, every density, temperature,
  velocity and fuel bit is identical.
- Plume: 200 steps at 32x32x32, five runs took 0.661, 0.691, 0.720, 0.754 and
  0.775 s; median 0.72 s. The test asserts the 2 s gate.
- The whole CPU solver suite runs in about 2 s.
- 10,000 steps with two substeps, vorticity, turbulence and combustion stay
  finite. The settling test shows diffusion and bounded density.
- The mass test shows an exact total in still air, an exact emitter gain and a
  loss only when flow crosses the open top.
- The test profile lifts only `openember-core` to `opt-level = 1` (root
  `Cargo.toml`). A plain debug build of the same plume test takes about 3.3 s,
  so the timing gate is measured on the solver, not on debug overhead.

### Known limits

- Semi-Lagrangian advection is not strictly mass conservative. Under a smooth
  lateral flow the total density moved by up to about 0.7% over 150 steps,
  with either sign depending on the pressure iteration count. The dedicated
  mass test checks the still-air, emitter and open-top cases instead.
- The turbulence field is steady in time for a given seed. Re-seeding rebuilds
  it without allocating.
- Fuel is solver state, not part of `Volume`. A GPU solver needs its own fuel
  buffer and the same emitter contract.

### Contract for the GPU solver

Step order for one substep (`dt_sub = dt / substeps`, `k = dt_sub /
cell_size`, all fields x-major):

1. Advect velocity, density, temperature and fuel with one backtrace per cell.
   Optionally apply MacCormack with the eight-cell limiter.
2. Apply velocity boundaries: zero normal velocity on solid walls.
3. Add forces: `v.y += buoyancy * (T - ambient) * dt_sub`, then gravity, then
   `curl` and vorticity confinement, then turbulence times `strength * dt_sub`.
4. Apply velocity boundaries.
5. Project: divergence in grid units, Jacobi sweeps, subtract the gradient.
   Walls use a zero normal gradient, the top uses pressure zero.
6. Apply velocity boundaries.
7. Remove top outflow: `field *= 1 - clamp(v.y * k, 0, 1)` for the top layer.
8. Burn fuel when `T >= ignition_temperature`; add heat and smoke.
9. Cool towards ambient, dissipate density and damp velocity with the same
   linear per-second factors.
10. Apply velocity boundaries.

After all substeps replace non-finite values by zero. Units: velocity m/s,
length m, time s, density and temperature simulation units. Buoyancy is m/s²
per temperature unit above ambient. Fuel burn is 3/s, heat release 4, smoke
yield 0.5. Divergence clamp is 1e4 and pressure clamp 1e6 in grid units.

Accepted agreement with the CPU: at most 1e-3 absolute difference in each
field after one step for values of order one, and at most 1% relative L2 after
200 steps. Exact bit equality is not expected across shaders.

### Next

- GPU agent: implement the same substep order and units in wgpu compute, with
  the same clamps, boundary rules and fuel constants.
- Render agent: read the volume and draw it; the CPU solver is the comparison
  target.

## 2026-12-10 — Phase 0: foundation

### Done

- Cargo workspace with six crates: `openember-core`, `openember-gpu`,
  `openember-render`, `openember-io`, `openember-ui` and `openember-app`.
  Edition 2024, `rust-version = "1.95"`, workspace lints at warn.
- Frozen core interfaces in `openember-core`: `Grid`, `SimParams`, `Volume`,
  `Solver`, `Exporter`, `SimError` and `IoError`. `SimParams` has a stable
  field order and a finite `Default`. `Solver` and `Exporter` stay object-safe.
- `openember-gpu` picks an adapter for the window, requests a device with
  default limits and returns the device, queue, surface config and adapter
  info. No compute pass exists yet.
- `openember-app` opens a window with a text-only egui side panel. The 3D
  viewport clears to a sky colour and draws a flat ground plane at y = 0.
  A failure prints one `openember: ...` line and exits with code 1.
- `openember-render` and `openember-io` are empty compiling crates with doc
  comments that say what they will hold.
- CI for push and pull request on Ubuntu, Windows and macOS.
- Top-level README, MIT licence, contribution rules, changelog, security
  policy and third-party licence list.

### Checked on this machine

This machine runs Linux with Rust 1.100.1. It has no display, no X11, no
Wayland and no Vulkan loader, so no window and no GPU frame could be seen.

- `cargo fmt --check` — exit 0, no output.
- `cargo clippy --all-targets -- -D warnings` — exit 0, no warnings.
- `cargo test --all-targets` — exit 0. The four `openember-core` interface
  tests pass; the other crates have no tests.
- `cargo build --release` — exit 0, all six crates build.
- `env -u DISPLAY -u WAYLAND_DISPLAY ./target/release/openember` — printed one
  line, `openember: cannot create the event loop: os error ...: neither
  WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set.`, and exited with
  code 1. No panic, no stack trace.
- The window, the egui panel, the sky clear and the ground plane were not seen.
  They are untested until a run on a machine with a display and a GPU.

### Next

- Core agent: add the CPU solver in `openember-core` behind the frozen `Solver`
  trait. Do not change `Grid`, `SimParams`, `Volume`, `Solver` or `Exporter`
  without a phase instruction. `Volume` vectors must stay x-major and equal to
  `Grid::cell_count()`. Return `SimError` for bad input; do not panic.
- Later phases: the GPU solver in `openember-gpu`, the volume renderer in
  `openember-render`, exporters in `openember-io` and the real knobs in
  `openember-ui`.
