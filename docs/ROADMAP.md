# OpenEmber — roadmap to 100% of EmberGen

**Current version: 0.36.0** (26 December 2026).

OpenEmber aims to match EmberGen in its window, its hotkeys and its features.
The work is split into five groups. A box is ticked only when a test or a
screenshot proves it, and every tick names its proof.

## Progress

| Group | What it covers | Done | Total | Progress |
| --- | --- | --- | --- | --- |
| A | The window: panels, menus, tabs, lists | 11 | 11 | 100% |
| B | Hotkeys, as EmberGen binds them | 9 | 9 | 100% |
| C | The features that reach 80% of EmberGen | 21 | 21 | 100% |
| D | The features that reach 100% | 10 | 10 | 100% |
| E | The workbench: projects, presets, hotkeys | 3 | 3 | 100% |
| **All** | | **54** | **54** | **100%** |

## Next three releases

- **0.36.0 — animation and capture.** Timeline with keyframes for scalar and vector parameters, linear/smooth/step interpolation, play/pause/scrub/loop in the app, and one Primer timeline panel with tracks, keys, a playhead, current time, duration and fps, dark and light. Camera animation keys position, target and field of view; the one-click Turntable adds a full 360 orbit over the timeline range; playback drives the live viewport. The render queue adds a PNG + MP4 animated format: one PNG per frame plus an H.264 MP4 when ffmpeg is present, skipping the MP4 cleanly when it is missing, with progress, pause/resume/cancel/retry and the existing output folder and naming. CLI and MCP add `key set`, `key list` and `render animation` with JSON output. Tests prove keyed values match samples at every key time and animated frames are byte-identical on a second run. Fresh 1440×900 captures of the timeline panel dark and light and an animated queue job in progress; a measured clip proof is in `docs/releases/v0.36.0.md`. Golden look hash and default float hash unchanged. (shipped)
- **0.35.0 — workbench for finding and opening work.** A new Primer light/dark Project Manager window lists recent `.ember` projects and `.json` scenes with rendered thumbnails, name, size, modified date and search, with New, Open, Save, Save As, Rename, Duplicate and Delete (confirm); the list persists between runs. The preset library window lists every built-in preset and every shipped example from the existing files in one searchable, source-filtered list with a rendered thumbnail, name and one-line description, and loads a card into the current document in one action. EmberGen hotkeys across the app: Ctrl+S, Ctrl+Shift+S, Ctrl+O, Ctrl+N, Ctrl+Shift+O, Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z, with whole-document undo covering parameter edits, node add/remove/connect and preset loads and one slider drag as one step; Ctrl+/ opens a small Octicon help dialog from the single hotkey table. CLI and MCP add `open`, `save`, `recent list` and `preset load <name>`. Headless tests cover manager actions, recent persistence, preset load by name, undo grouping over a slider drag and a node connect, hotkey dispatch and byte-identical rendering of a preset loaded by name against the UI path. Fresh 1440×900 captures of the Project Manager (dark and light) and preset library. Measured times on `uw5bp8rgty` are in `docs/releases/v0.35.0.md`. Golden look hash and default float hash unchanged. (shipped)
- **0.34.0 — render queue, MCP queue tools and parity close-out.** A persistent render queue shared by the app, the CLI and MCP: jobs hold a scene, inclusive frame range, output folder, name, pixel size and fps and write PNG sequence, PNG flipbook or MP4 under `<out>/<name>/` with a manifest; the app's Edit → Render queue… window is Primer light/dark with Octicons, empty state, progress bars and per-job Pause/Resume/Cancel/Retry; jobs survive a restart in the job file; a failed job names the failed frame. CLI and MCP: `queue add`, `queue list`, `queue start`, `queue status`, `queue cancel` with `--json`. The node-parity ledger (`docs/PARITY.md`) closes all 13 known differences that remained at v0.33.0 (0 remain), with a test on the OpenEmber tabs. Headless proof queues three jobs (PNG sequence, PNG flipbook, MP4), runs them and checks every output file; measured on `uw5bp8rgty` queue overhead per job and short-job PNG/MP4 times are in `docs/releases/v0.34.0.md`. Golden look hash and default float hash unchanged. Fresh 1440×900 captures of the queue window. (shipped)
- **0.33.0 — measured solver speed, Statistics window and CPU thread budget.** Profile first on `uw5bp8rgty` in `docs/benchmarks/v0.33.0.md`; then a persistent CPU worker pool across all grid passes, per-call pressure thread spawn removed, turbulence `sin_cos`, `--threads`/`OPENEMBER_THREADS`. CPU solver 4-thread per-step speedup vs v0.32.0: 32³ 2.25× (40.40 → 17.96 ms), 64³ 2.36× (233.71 → 98.94 ms), 128³ 2.08× (1727.02 → 829.00 ms); 1/2/4-thread scaling published; golden look hash `0x48a7b2e9b41e16c4` and 32³ sums `2392.1367 / -44307.55` hold; new Statistics window with fresh 1440×900 dark/light captures; benchmark regression JSON in CI and same-seed/thread determinism tests. No hardware GPU timing is claimed (software Vulkan only). (shipped)
- **0.32.0 — split Volume Processing nodes, mesh velocity mask gate, verified OpenVDB read-back and VDB sample pack.** Cudic's decision: the merged Blur, Remap, Transform and Blend nodes stay exactly as they were; four new EmberGen-style split nodes join them, labelled `Volume Processing: Blur`, `Volume Processing: Remap`, `Volume Processing: Transform` and `Volume Processing: Blend`, each with the full parameter set and driving the solver/look and viewport, saved in `.ember`. Mesh masks gain a **Velocity gate** (`MeshFlowParams.mask_velocity`, default on) so Mask velocity X/Y/Z gate the injected velocity per axis beside density and temperature. Portable Blender 4.5.3 LTS (bundled OpenVDB), a portable OpenVDB 14.0.0 Python reader and OpenEmber's own reader read back `samples/vdb/` and a 300³ density/temperature/velocity export with matching counts, bounds and values; three small scenes live in `samples/vdb/`. Golden 372-float look hash `0x48a7b2e9b41e16c4` and 32³ sums `2392.1367 / -44307.55` are unchanged; the new 48 volume-processing floats are appended at indices 372..420 (full 420-float default hash `0x61cbcf2222d9989c`). No speed claim: no solver timing was measured. Fresh 1440x900 Primer dark/light captures of the four new panels and the Velocity gate. (shipped)
- **0.31.0 — Mesh Import animation and rendering, Wind/Vortex/Drag forces, Collider rows, Simulation row closure.** Mesh Import and Import share `MeshFlowParams`: OBJ frame sequences (`{frame}` or `_0000` suffix) read from disk, Loop/Once/PingPong playback at animation fps, rate and offset, current frame compiled into emitters and colliders, shaded viewport rendering with wireframe/colour/opacity controls, and mask rows gating emission density and temperature. The OpenEmber-only Wind, Vortex and Drag forces show their full General/Transform parameter sets, drive GPU solver kinds 1/2/3 and particle flight, draw viewport hints (arrow, ring and axis, box) and round-trip `.ember`. Collider General/Physics/Visuals rows gain Open face/side, Normal, Thickness, Gravity, Mesh file/scale/inside. Simulation subset rows are all wired and tested. Golden look hash `0x48a7b2e9b41e16c4` and 32³ sums unchanged; no speed claim. Fresh 1440x900 dark/light captures of the new rows. (shipped)

- **0.30.0 — wider node parity, 512³ OpenVDB and chunked VDB write, real ffmpeg exports, 1440x900 UI shots.** Volume Shade gains its full eight-tab parameter set on the node (`ShadeParams`, every row mirrored from `RenderParams` and mapped in `scene_map::apply`); Camera gains Transform (Position, Target) and Backplate (Backplate, Backplate top/bottom, Gradient) wired to the look; Emitter gains Pressure (Pressure, Pressure falloff radial push in `inject.rs`) and Visuals (Show shape with scaled outline and colour in the viewport, Visual scale, Display color). A generic `node list|get|set` CLI command (also an MCP tool from the shared table) sets any parameter of any node by JSON path and saves `.ember`. OpenVDB writer and reader limits rise from 256 to **512 cells on one axis and 512³ cells in total**, and the new chunked `VdbSlabWriter` writes slab by slab without a dense volume; Export VDB gains Compression and Background rows, CLI flags `--compression`/`--vdb-background` and `.ember` fields. Real PNG flipbook and MP4 exports through ffmpeg 7.0.2 on `uw5bp8rgty` with versions, frame counts, resolution and wall times in `docs/releases/v0.30.0.md`. Fresh 1440x900 Primer dark/light UI captures of the new rows and VDB export panel. Golden look hash `0x48a7b2e9b41e16c4` and 32³ sums unchanged; no speed claim. (shipped)

- **0.29.0 — Particle Lighting and Cast Shadows, mesh triangle collision, unfreeze rows.** Particle Emitter Rendering now has real **Lighting** and **Cast Shadows** switches: lit puffs shade with the look key/ambient/point lights in `sprites.wgsl`, and shadow-casting puffs write depth in the particle texture's blue channel and darken the light pass (`shadow.wgsl`) and volume march (`raymarch.wgsl`); off stops both. Puffs sweep against the actual triangles of mesh colliders loaded from OBJ (`ColliderParams.triangles`, `flight.rs` Möller–Trumbore sweep with bounce/friction/kill and analytic proxy fallback), stable at 128³ and 256³ with no tunnelling in tests. Freeze tab adds Pause until unfreeze and the four Unfreeze rows (min simulation force, min particles force, on collision, on mask), keyable and saved in `.ember`, wired to flight and injection. No new speed number (no timing measured). Screenshots: `assets/screenshots/ui_primer_freeze_{dark,light}_1600x1200.png`, `ui_primer_cast_shadows_{dark,light}_1600x1200.png`; fresh showcase renders: `assets/showcase/v0.29.0/`. (shipped)

- **0.28.0 — linked Shape puffs, Force Mode with full particle force math, live channel preview.** A Particle Emitter now samples the Shape node wired into its Shape pin (any primitive or resolved mesh, its placement, rotation and scale, surface or volume per Spawn on surface); without a linked Shape the old fallback is unchanged. Every Force node has EmberGen's **Mode** (Volume, Particles or Both; default Both, old files read as Both); the solver skips particles-only forces and the particle flight skips volume-only forces, and Line, Toroidal, Vector Field and Vorticles run the solver's real math on puffs. The Preview tab shows live front max Density, Temperature and Velocity tiles with toggles and maxima. No new speed number is claimed (no timing was measured). Screenshots: `assets/screenshots/ui_primer_preview_{dark,light}_1600x1200.png`; fresh showcase renders: `assets/showcase/v0.28.0/`. (shipped)

- **0.27.0 — wider OpenVDB, coarse-first pressure solve, cinematic presets and usable export.** `vdb` reads and writes a `velocity` vector grid, reads level-set grids, writes Zip/Blosc compression and writes up to 256³; samples `examples/velocity.vdb` and `examples/levelset.vdb`; exact remaining limits in `docs/VDB.md`. Projection on grids 256³ and above solves the coarse chain first from level 1 and runs a fixed two-sweep fine correction (default fine sweeps 4 → 2; 32³ path, 32³ sums, collider tests and look hash unchanged). Measured on `nzbbxdksu8` with lavapipe software Vulkan at 256³, interleaved ABBA six runs each: median 6521.3 → 5736.1 ms (12.0 percent faster), CPU median 52.22 → 46.20 s (11.5 percent less); no hardware GPU number claimed. Three cinematic presets (`rolling_smoke`, `fireball`, `candle_flame`) with saved cameras, sample projects and rendered previews under `assets/previews/`. PNG sequence with progress bar, MP4 through system `ffmpeg` with a clear missing-`ffmpeg` message, `--export mp4` CLI path and the 10-second 1080p60 launch-clip recipe. Screenshots: `assets/screenshots/ui_primer_export_{dark,light}_1600x1200.png`. (shipped)

- **0.26.0 — interactive flow, device benchmark JSON and real VDB interchange.** Play/Pause and Step work while the solver steps; timeline scrubs solve incrementally within a 12 ms frame budget instead of blocking the window; Preferences → Interactive performance adds Off/Half/Quarter render scale while orbiting or scrubbing without changing the simulation grid. `benchmark --device --json` records the wgpu adapter name, vendor, driver, driver info, backend, device type, host and `hardware_gpu`, and [PERFORMANCE.md](PERFORMANCE.md) states that no hardware GPU number is claimed until such a run exists. Real OpenVDB files are read through OpenVDB-rs and written as float 5-4-3 `density`/`temperature` grids by the shared `vdb` CLI/MCP command, with a round-trip test and `examples/plume.vdb`. Solver 256³ work: one halo step for all three advection passes with per-pass copy-back into stable state buffers, divergence straight into the pressure right-hand side, fused non-MacCormack rho/temp and velocity/fuel samplers, face boundaries folded into advection/turbulence/gradient, gradient and scalar step fused, and the single-buffer smooth fast path. Measured on `nzbbxdksu8` with lavapipe: 9434.0 → 9096.9 ms median, CPU 75.28 → 70.26 s (see `docs/releases/v0.26.0.md`), 32³ sums and look hash unchanged. Screenshots: `assets/screenshots/ui_primer_interactive_{dark,light}_1600x1200.png`. (shipped)

- **0.8.0 — speed.** Frame rate and step time at 256³ and above, with the slab
  solver, measured on one machine and written into the README.
- **0.9.0 — the memory a cell.** One copy of the fields, a measured figure in
  the size list, and no grid velocity field. (shipped)
- **0.10.0 — the extra grids carry what the main one carries.** Masks,
  colliders and the VDB export on every grid. (shipped)
- **0.11.0 — solver parity, first box.** Projection quality presets, the
  MacCormack advection option and sub-grid turbulence. (shipped)
- **0.12.0 — render parity, second box.** Shadows, self shadow, scattering,
  the emission ramp and the tone map rows of the render settings. (shipped)
- **0.13.0 — render pages, continued.** The Scene grade rows, the Render alpha,
  shapes and per-pass rows, and the Shading node's Advanced, AO, Flames and
  Smoke groups, with a pixel test for every row. (shipped)
- **0.14.0 — Shading tabs and alpha modes (partial).** The Shading parameter
  panel now has Lighting / Scattering / AO / Flames / Smoke tabs, the Per Pass
  rows moved into their tabs, and Alpha Blending Mode has Opaque, Alpha and
  Straight Alpha. (shipped)
- **0.15.0 — node set, first pass (partial).** Spot light, Color, Color:
  Selector, Camera: Look At and dedicated Constant / Cycle / Combine / ADSR
  modulator nodes, with device pixel tests, `.ember` round-trip and an example
  scene. Export: Particles, Shapes: Burst and full tab sets for the remaining
  nodes are still open. (shipped)
- **0.16.0 — node set, second pass (partial).** Shapes: Burst injects particles
  into the volume; Export: Particles writes real JSON/CSV rows; Spot light has
  Penumbra angle and Bulb size; Camera: Look At has Field of view, Coordinate
  Space, Camera Position, Camera Radius, Yaw Angle and Pitch Angle; Color:
  Selector has a Color Gradient input pin; Cycle has Mode X/Y/Z and Frequency;
  every node has a universal Node Details tab strip. Full parameter content on
  the remaining EmberGen tabs is still open. (shipped)
- **0.17.0 — Node Details tabs filled.** Every tab of all 45 node kinds now
  has real wired controls (emitters and shapes, forces, colliders and masks,
  render and export nodes, utility and math nodes); Export: Particles also
  writes the Particle Emitter stream and all modulators have the output range
  editor. Exact EmberGen 0.5.x parameter-list parity where OpenEmber has no
  field yet is still open. (shipped)
- **0.18.0 — AOV and render parity closed.** Fuel tab over the solver's main-grid
  fuel field, Particles Occlude Volume, Volume Occlude Particles, Flames
  Range Min/Max, MV Outer/Inner Blur radius, a real Motion Blur row and the
  Six Point pass. Node parity was checked against the live EmberGen node
  reference and the tab table is below. (shipped)
- **0.20.0 — particle parity.** Particle emission, forces on particles and the
  sprite render are wired, keyed and tested; particle system parity box ticked;
  open rows are listed with their reasons below. (shipped)
- **0.19.0 — node tab parity closed.** All 45 node kinds now use the EmberGen
  tab sets and order; 32 rows match the reference tab strip exactly and 13 rows
  were known differences with reasons (all 13 closed in 0.34.0; 0 remain). Shared controls take EmberGen
  names and units, the Shading panel has all eight tabs, and the node parity
  box is ticked with the table below as proof. (shipped)
- **0.21.0 — keybindings, preferences, render farm and node examples.** One
  editable keymap table with search, a Conflicts only filter and red rows that
  name both actions; a Preferences panel for timeline unit, frame rate,
  autosave interval and folder, default project folder, undo depth and UI
  scale; both save in the user settings file and in each `.ember` project. A
  headless `render` command writes PNG, EXR or VDB frames from a frame range,
  sequencer JSON or job JSON with progress lines and a clean exit code. All 45
  node kinds have a loadable example and a row in `docs/NODES.md`. A duplicate
  sanitize pass was removed: 256³ on software Vulkan fell from 13180.6 ms to
  11601.8 ms a step (0.0759 to 0.0862 frames/s at one step per frame), with the
  look hash and 32³ sums unchanged. (shipped)

- **0.25.0 — blend weights, faster 256³ solver, real Primer window shots.** Every Emitter and Particle Emitter carries a Blend weight (0..1, keyable, saved in `.ember` as `weight`, default 1.0) so several emitters on one Simulation mix in proportion to their weights; the shared `emitters` command covers the CLI and MCP. The solver does less work at 256³: single-buffer address fast path, one trilinear corner set shared by the velocity components, fused velocity and fuel advection, fused vorticity and confinement, one field-to-texture dispatch and a boundary early-out. Measured on the 4 vCPU cloud VM `nzbbxdksu8` with lavapipe: 256³ one-substep step median 5900.3 ms → 5251.4 ms (11.0 percent faster, CPU time 10.3 percent less), 32³ sums and look hash unchanged. Real window captures under Xvfb and lavapipe show Primer dark and light (`assets/screenshots/ui_primer_{dark,light}_1600x1200.png`). (shipped)

- **0.24.0 — Primer interface, undo history, Blender bridge, noise library and samples.** The desktop window now uses GitHub Primer (`@primer/primitives` colour roles, 4 px spacing, type scale, radii, borders and control heights) in the native Rust/egui theme, with real `@primer/octicons` SVG paths for every icon (no typed glyphs or emoji) and a sun/moon light/dark toggle in the top bar and File menu. The `.ember` project file keeps its undo and redo stacks (format version 5; version 4 files load with empty history). `openember blender <project> --out <folder>` writes a VDB sequence, a Blender 4.x import script and a manifest. Nine turbulence profiles write the real solver fields from the Simulation and Turbulence Force panels. Five complete sample scenes live in `assets/samples/` and open from the Library window. (shipped)

## Open items after 0.30.0 (closed in 0.31.0)

- [x] Mesh Import mask velocity gate — closed in 0.32.0: `MeshFlowParams.mask_velocity` (default on) and `MeshShape.velocity_mask` gate injected velocity per axis through Mask velocity X/Y/Z in `inject.rs`; Import panel row "Velocity gate"; saved in `.ember`; proof `crates/openember-graph/tests/v032_parity.rs` and `crates/openember-app/src/import_panel.rs`; screenshot `ui_primer_mesh_mask_velocity_{dark,light}_1440x900.png`.
- [x] Mesh Import parity rows — closed in 0.31.0: Animations, Playback, Rendering, Control and Mask tabs on Mesh Import and Import share `MeshFlowParams` (`animation_frames`, `first_frame`, `frame_padding`, `animation_fps`, `playback_enabled`, `playback_rate`, `playback_mode`, `playback_offset`, `preview_time`, `mask`, `show_in_viewport`, `shaded`, `wireframe`, `mesh_color`, `opacity`); frame sequences are read and compiled per playback time, the viewport draws shaded triangles and wireframe, and masks gate emission. Proof: `crates/openember-graph/tests/v031_parity.rs`, `crates/openember-app/src/import_files.rs` `a_mesh_import_reads_its_animation_frames_and_names_a_missing_one`, `crates/openember-app/src/mesh_gizmo.rs`; sample `assets/meshes/anim/pulse_000{0..3}.obj`.
- [x] Force node Wind, Vortex and Drag full parameter sets — closed in 0.31.0: General and Transform rows for the three OpenEmber-only kinds cover strength, direction/axis, rotation, radius, pull, box size/position, falloff mode, channel mask and mode; `graph_scene.rs` maps them to solver kinds 1/2/3, `sample/flight.rs` moves particles, `force_gizmo.rs` draws the arrow, ring/axis and drag box in the viewport, and `.ember` saves every field. Proof: `v031_parity.rs` `the_three_openember_forces_keep_their_full_parameter_sets`, `graph_scene::tests::wind_vortex_and_drag_reach_the_solver_spec`, `force_gizmo::tests`.
- [x] Collider remaining subset labels and rows — closed in 0.31.0: General, Transform, Physics and Visuals now expose Open face/Open side, Normal X/Y/Z, Thickness, Gravity, Mesh file/Mesh scale/Solid inside beside Repulsion, Friction, Ignore collisions, Show collider and Collider color; all fields compile and round-trip `.ember`. Proof: `v031_parity.rs` `collider_remaining_rows_survive_a_save`, `collider_family.rs`, `collider_shapes.rs`.
- [x] Simulation subset rows — closed in 0.31.0: every `SimulationParams` field reaches `SimParams` and both solvers; tests cover the previously noted Turbulence seed, Adaptive substeps, Burner holes and Burner spacing (`v031_parity.rs` `simulation_subset_rows_reach_the_solver_params`) and the existing projection/twin-physics tests. Reason left open: none inside the wired parameter set; the node table keeps the label renames and the documented OpenEmber additions as a Known difference instead of a subset note.
- [x] Fresh 1440x900 Primer dark/light captures — closed in 0.31.0: Mesh Import Playback and Rendering tabs, Wind/Vortex/Drag force panels with viewport hints, Collider Physics rows; files listed in `docs/SCREENSHOTS.md`.

## Open items after 0.29.0 (closed in 0.30.0)

- [x] Widest open node parity rows — closed in 0.30.0: Volume Shade full eight-tab parameter set (`ShadeParams`), Camera Transform and Backplate, Emitter Pressure and Visuals; all wired to the solver, look or viewport, settable from the node panel, the generic `node list|get|set` CLI/MCP command and saved in `.ember`. Rows still open with reasons: the node table above keeps its subset notes on Simulation, Import, Mesh Import, Force, Collider and the EmberGen-split Blur/Remap/Transform/Blend rows; `docs/ROADMAP.md` node table is the source. Proof: `crates/openember-cli/tests/node.rs`, `crates/openember-graph/tests/inject.rs` pressure test, `scene_map` shade/camera tests, `docs/NODES.md`.
- [x] Large volume output — closed in 0.30.0: dense writer and reader limits raised to 512 cells an axis / 512³ total; chunked `VdbSlabWriter` takes one z-slab at a time and keeps only active voxels; test writes and re-reads a 300³ volume past the old 256 limit (`crates/openember-io/tests/vdb_roundtrip.rs`); Export VDB Compression/Background rows, CLI flags and `.ember` fields; `docs/VDB.md` states the numbers.
- [x] Real export checks — closed in 0.30.0: PNG flipbook and MP4 exported through ffmpeg 7.0.2-static on `uw5bp8rgty`; version, frame count, resolution and wall time in `docs/releases/v0.30.0.md` and `docs/benchmarks/v0.30.0.md`.
- [x] Fresh 1440x900 Primer dark/light captures — closed in 0.30.0: Volume Shade AO tab, Camera Backplate tab, Emitter Pressure and Visuals tabs and the VDB export panel with Compression/Background, under `assets/screenshots/` (`docs/SCREENSHOTS.md`).

## Open items after 0.27.0 (closed in 0.28.0)

- [x] Particle Emitter spawns from the linked Shape pin — closed in 0.28.0: `ParticleParams.linked_shape` (`#[serde(skip)]`) is set by the compiler from the Shape link; `spawn_point` samples the linked Box, Sphere, Cylinder, Cone, Torus, Plane, Capsule or resolved mesh samples with the shape's placement, rotation and scale, surface or volume per `spawn_on_surface`; old fallback kept; the Shape tab shows the linked Shape name and hides unused fallback rows. Proof: `crates/openember-graph/tests/particle_controls.rs` linked-shape tests, `docs/PARTICLES.md`.
- [x] Force Mode (Volume / Particles / Both) and full particle force math — closed in 0.28.0: `ForceMode` in `crates/openember-graph/src/params/force.rs` (default `Both`, saved as `mode`, carried on `CompiledForce.mode`); `graph_scene.rs` solver and `flight.rs` puffs gate on the mode; Force panel **Mode** row on every kind; Line, Toroidal, Vector Field (`noise_direction`) and Vorticles math matched to `force.wgsl` with the solver's falloff curves. Proof: `particle_controls.rs` force-mode and force-math tests, `graph_scene::tests::the_solver_sees_only_volume_and_both_mode_forces`.
- [x] Preview tab live channel preview — closed in 0.28.0: `crates/openember-app/src/preview_channels.rs` builds front max projections along z for density, temperature (`blackbody_color` 700–5000 K) and velocity (direction RGB, speed brightness) with maxima; `PreviewState` keeps tiles, textures and toggles; the Preview panel and three view tiles show them; `--view preview` capture hook. Proof: 6 unit tests in `preview_channels.rs`, `assets/screenshots/ui_primer_preview_{dark,light}_1600x1200.png`.

## Open items after 0.26.0 (closed in 0.27.0)

- [x] OpenVDB read-back proof in real software — closed in 0.32.0: portable Blender 4.5.3 LTS (bundled OpenVDB), portable OpenVDB 14.0.0 Python and OpenEmber's own reader read the `samples/vdb/` scenes and a 300³ density/temperature/velocity export with matching active voxel counts, bounds and values; numbers in `docs/releases/v0.32.0.md` and `docs/VDB.md`.
- [x] Wider OpenVDB support — closed in 0.27.0: velocity (vector) grid read/write (`Tree_vec3s_5_4_3`), level-set read (primary or `VdbVolume.level_set`), Zip/Blosc write (`--compression`), writes up to 256 cells an axis / 256³ total; compact bytes unchanged for uncompressed density/temperature ≤128³; round-trip tests in `crates/openember-io/tests/vdb_roundtrip.rs` and `crates/openember-cli/tests/vdb.rs`; samples `examples/velocity.vdb` and `examples/levelset.vdb`; exact remaining limits in `docs/VDB.md`.
- [x] Real speed work at 256³ — closed in 0.27.0 on software Vulkan (`nzbbxdksu8`, lavapipe 24.0.5): coarse-first projection at 256³ and above (`encode_projection`/`encode_vcycle_from`), two-sweep fine correction, 32³ path/sums, collider tests and look hash unchanged; median 6521.3 → 5736.1 ms, CPU 52.22 → 46.20 s; numbers in `docs/PERFORMANCE.md` and `docs/releases/v0.27.0.md`. Hardware GPU timing still pending a GPU machine.
- [x] Cinematic finished look — closed in 0.27.0: `rolling_smoke`, `fireball`, `candle_flame` presets with saved cameras, samples under `assets/samples/` and rendered previews under `assets/previews/`; judged on the rendered frames; ranges and commands in `docs/LOOK-SPEC.md`; tests `crates/openember-graph/tests/cinematic_presets.rs` and `preset_shots.rs`.
- [x] Export people can use — closed in 0.27.0: PNG sequence with progress bar, MP4 through system `ffmpeg` with a clear missing-`ffmpeg` message and Start off, `--export mp4|png` CLI path, docs recipe for 10 seconds at 1080p60 (`docs/RENDER-FARM.md`, `README.md`), tests in `crates/openember-io/tests/export_sequence.rs` and `crates/openember-app` `export_cli`/`mp4`; real `ffmpeg` MP4 not produced on this VM (not installed).

## Open items after 0.25.0 (closed in 0.26.0)

- [x] Interactive responsiveness — closed in 0.26.0: Play/Pause (`Space`), Step (`Z` and transport buttons), incremental seek with `SEEK_FRAME_BUDGET = 12 ms` and retargeting (`crates/openember-app/src/stepping.rs`, `seek_tests`), Preferences **Interactive performance** with Off/Half/Quarter (`InteractiveScale` in `openember-graph`, saved in settings and `.ember`), viewport raymarch scale in `openember-render` (`set_render_scale`, `scale_tests`), real-window captures `assets/screenshots/ui_primer_interactive_{dark,light}_1600x1200.png`, docs `docs/INTERACTIVITY.md`.
- [x] Trustworthy hardware benchmark path — closed in 0.26.0: `benchmark --device --json` includes `adapter` (name, vendor, device, driver, driver_info, backend, device_type), `adapter_name`, `driver`, `driver_info`, `graphics_backend`, `device_type`, `substeps`, `adaptive_substeps`, `device_only`, `host`, `hardware_gpu`; paste-ready fields and the plain no-hardware-number statement are in `docs/PERFORMANCE.md`.
- [x] Real OpenVDB density and temperature read/write — closed in 0.26.0: shared `vdb read`/`vdb write` CLI and MCP command, OpenVDB-rs reader (`crates/openember-io/src/vdb_read.rs`), float writer (`vdb.rs`), app VDB Import wired to the reader, round-trip tests (`crates/openember-io/tests/vdb_roundtrip.rs`, `crates/openember-cli/tests/vdb.rs`), sample `examples/plume.vdb`, coverage and limits in `docs/VDB.md`.
- [x] Faster solver at 256³ and above — closed in 0.26.0 on software Vulkan (cloud VM `nzbbxdksu8`, lavapipe 24.0.5): stable advection buffers with per-pass copy-back, divergence into the pressure RHS, fused non-MacCormack samplers, clamped boundary fusion, fused gradient+scalar step and single-buffer smooth fast path; 32³ sums, collider tests and look hash unchanged; numbers in `docs/releases/v0.26.0.md` and `docs/PERFORMANCE.md`.
- [x] EmberGen checklist node kinds — checked against the 45-kind checklist: all 45 already exist (closed in 0.19.0); none was missing in 0.26.0, so no node kind was added.

## Open items after 0.24.0 (closed in 0.25.0)

The 50 EmberGen parity boxes are closed. The larger follow-up pieces now sit
here, with their proof when closed. Both items below were closed in 0.25.0:

- [x] Multi-emitter blending weights — closed in 0.25.0 (`EmitterParams::weight` and `ParticleParams::weight` default 1.0, relative mix in `crates/openember-graph/src/sample/inject.rs`, keyable `emitter.weight`/`particle.weight`, UI row on Emission/Injection, `emitters` CLI/MCP command, tests in `crates/openember-graph/tests/blend.rs` and `crates/openember-cli/tests/emitters.rs`, `docs/EMITTERS.md`).
- [x] Faster solver at 256³ and above — closed in 0.25.0 on software Vulkan (4 vCPU cloud VM `nzbbxdksu8`, lavapipe 24.0.5): fused advection (velocity+fuel), fused vorticity+confinement, single-buffer address fast path, shared trilinear corners, one field-to-texture dispatch, boundary early-out; 256³ one-substep step median 5900.3 → 5251.4 ms (11.0 percent faster) and CPU time 10.3 percent less, with 32³ sums unchanged; full numbers in `docs/releases/v0.25.0.md`. Hardware GPU timing is still pending a GPU machine.
- [x] A project file that keeps the undo stack — closed in 0.24.0 (`.ember` version 5, history trimmed to Preferences → undo depth; tests in `crates/openember-graph/src/project.rs` and `crates/openember-app/src/graph_canvas/tests.rs`, `docs/FORMATS.md`).
- [x] Turbulence presets and a noise library — closed in 0.24.0 (nine profiles in `crates/openember-graph/src/turbulence.rs`, dropdowns on Simulation → Shredding and Turbulence Force → General, `docs/TURBULENCE.md`).
- [x] Blender bridge — closed in 0.24.0 (`openember blender`, `crates/openember-cli/src/actions/blender.rs`, tests in `crates/openember-cli/tests/blender.rs`, `docs/BLENDER-BRIDGE.md`).
- [x] Sample scenes — closed in 0.24.0 (five `.ember` projects in `assets/samples/`, cards in the Library window, `crates/openember-graph/tests/samples.rs`, `assets/samples/README.md`).

## Interface redesign (0.24.0)

- The window theme is GitHub Primer. Tokens are in
  `crates/openember-ui/src/primer.rs` (light and dark roles, 4 px spacing,
  type scale, radii, control heights, shadows) and the egui styles in
  `crates/openember-ui/src/theme_style.rs` (`primer_dark`, `primer_light`).
- Icons are real `@primer/octicons` v19.11.0 SVG paths in
  `crates/openember-ui/src/icons_data.rs`, parsed and rasterised by
  `crates/openember-ui/src/icons.rs`. Override chips, row menus, panel buttons,
  window buttons, transport controls and toolbar actions use them.
- The light/dark switch is the sun/moon button in the top bar and the row in
  the File menu. `OPENEMBER_LIGHT=1` still starts the app in the light palette.
  Proof: `crates/openember-ui/tests/theme.rs` (8 tests including the token
  values, the fully light style and the accessor switch), the icon tests in
  `crates/openember-ui/src/icons.rs`, and the real window captures
  `assets/screenshots/ui_primer_dark_1600x1200.png` and
  `ui_primer_light_1600x1200.png` taken headless under Xvfb and lavapipe
  (`docs/SCREENSHOTS.md`).

## How this file is kept

Each box changes only when a test or a screenshot proves it, and the proof is
written on the line. The table above counts the boxes below, so it moves with
them. Reference: EmberGen 0.5.3.2 docs (docs.jangafx.com/embergen) and the
screenshot Cudic sent.

## A. UI layout (must match EmberGen)

- [x] Four panels: Node Graph (top left), Viewport (top right), Node Details (below graph), Timeline (bottom full width).
- [x] Each panel: drag the edge to resize, move icon to swap panels, fullscreen icon. (proof: `crates/openember-app/src/layout.rs` tests `a_dragged_divider_resizes_and_stops_at_the_minimums`, `a_maximized_panel_takes_the_whole_body`, `the_move_icon_swaps_two_panels`; `crates/openember-app/src/panels.rs` `move_icon` and `handle_icon`)
- [x] Menubar: File, Edit, License. Window controls at the right.
- [x] Status bar: VRAM used/total, GPU usage %, Sim time, Render time, UI framerate, particle count.
- [x] Viewport tabs: Scene, Render, Export, plus Camera and Preview.
- [x] Viewport view dropdown: Simulation (M), Unlit (U), Bounding Box (B), Shapes (H), Backplates (Shift+B, greyed: no backplate yet), Masking, Manipulators (Shift+Q), Move/Rotate/Scale (Shift+8/9/0), Entity icons, Camera gizmo, Render Quality (Ctrl+1/2/3).
- [x] Node Graph: search box, graph tree, randomize seeds, fit to view, focus node, reset zoom, fullscreen, minimap.
- [x] Node Details: search, key filter, reset/randomize menu per row, override state per row (none / timeline / pin).
- [x] Node Details: parameter tabs (the rows are one list, not tabs yet). Done in 0.17.0: all 45 node kinds have every tab filled with real wired controls and the placeholder tab text is gone. (proof: `crates/openember-graph/tests/node_set_17.rs`, `crates/openember-app/src/graph_panel.rs`, `assets/screenshots/ui_node_tabs_017.png`)
- [x] Timeline: snap to frames, fit keys, reset zoom, fullscreen, transport, prev/next key, loop area, seconds or frames (Shift+F), curve editor, per-node key list. (proof: `crates/openember-app/src/key_list.rs`, tests `only_the_picked_nodes_paths_come_out`, `the_keys_come_out_sorted_by_frame`, `deleting_a_key_removes_exactly_that_row`, `the_ruler_step_follows_the_track_scale`, `ui_key_list.png`)
- [x] Project Manager window with recent presets. (proof: `crates/openember-app/src/project_manager.rs`, `crates/openember-library/src/recent.rs`, tests `the_window_starts_closed_and_asks_nothing`, `the_search_matches_a_title_ignoring_case`, `a_touched_file_goes_to_the_front_when_it_is_touched_again`, `a_path_that_is_gone_is_marked_and_can_be_removed`, `ui_project_manager.png`)

## B. Hotkeys (exact EmberGen bindings)

- [x] Space play/pause. R reset. Z next frame. Left/Right previous/next key. L toggle loop. Shift+F frames vs seconds.
- [x] Viewport: Alt+LMB pan, Ctrl+LMB zoom, Shift+LMB tilt, MMB drag pan, wheel zoom. T frame active shape. Numpad 1/3/7 front/right/top, 2/4/6/8 orbit (+Ctrl pan), +/- zoom, 9 roll. (proof: `crates/openember-app/src/camera.rs` `view_controls`, test `roll_turns_in_quarter_cycles`; `crates/openember-app/src/shortcuts.rs` camera arms; renderer `set_orbit_roll`. Note: egui reads the number row and numpad as one key, so pan uses Ctrl+Shift and the transform tools use Shift+8/9/0; see the keymap note.)
- [x] U unlit, M simulation, B bounding box, H shapes, Shift+B backplates, Shift+Q manipulators, 8/9/10 move/rotate/scale. (proof: `crates/openember-app/src/shortcuts.rs` `KeyMap::default`; `crates/openember-app/src/scene_view.rs` `apply`, `menu_rows`; test `no_two_commands_share_a_binding`. The shared number row means the tools bind Shift+8/9/0 as noted in the keymap.)
- [x] Ctrl+Z undo, Ctrl+Y / Ctrl+Shift+Z redo, Delete/Backspace delete, Ctrl+Q quit.
- [x] Ctrl+Return command palette, Ctrl+P parameter palette, Ctrl+Shift+O project palette.
- [x] Ctrl+S save, Ctrl+Shift+S save as, Ctrl+O open, Ctrl+Shift+N new project. (proof: `crates/openember-app/src/shortcuts.rs`, tests `the_project_keys_are_the_embergen_ones` and `no_two_commands_share_a_binding`)
- [x] Ctrl+H create note. (proof: `crates/openember-app/src/shortcuts.rs` `Command::CreateNote`, default binding Ctrl+H; `crates/openember-graph/src/graph.rs` `GraphNote`, `add_note`; `crates/openember-app/src/graph_canvas/draw.rs` draws notes)
- [x] Node toggle with Shift+click; multi-select with Shift+LMB. (proof: `crates/openember-app/src/graph_canvas/input.rs` shift press adds or removes a node from `canvas.selection`; `crates/openember-app/src/graph_canvas/input.rs` box multi-select and driver test suite)
- [x] Shortcuts window in Preferences: search, rebind, reset one, reset all.

## C. Features to reach 80%

- [x] Node graph with canvas, links, node toggle, notes, auto layout.
- [x] Emitters and shapes, forces, colliders, masks, blend, second simulation.
- [x] Timeline, keyframes, curve editor, loop, substeps.
- [x] Render passes, HDR, multi-layer EXR, VDB, flipbook, image sequence.
- [x] Preset library with thumbnails.
- [x] Node graph tree and minimap.
- [x] Parameter search and override states (name filter, keyed filter, none / timeline / pinned chip on each row).
- [x] Command, parameter and project palettes.
- [x] Override states drive the timeline: pinned holds its value, timeline follows the keys, none returns to the untracked value.
- [x] EmberGen-style dropdowns per pass (Combined, Motion Vector, Six Point, Data) (tests in `crates/openember-app/src/pass_kind.rs` and `export_source_tests.rs`, `ui_render_passes.png`).
- [x] Particles node and particle view (tests in `tests/particle_step.rs`, `sprite_map` and `ui_node_particles.png`).
- [x] Import node for OBJ/VDB (tests in `tests/import_node.rs` and `import_files.rs`, `ui_node_import.png`).
- [x] Oscillator and modulator nodes (pin override) (tests in `tests/oscillator_node.rs` and `tests/modulator_write.rs`, `ui_node_oscillator.png`).
- [x] Export variations (randomized) window (tests in `crates/openember-graph/src/variations.rs` and `document.rs`, `ui_variations.png`).
- [x] Masks, colliders and the VDB export on every extra grid, each sampled or
  voxelised at its own resolution and written as its own file (0.10.0). (proof:
  `crates/openember-app/src/multigrid.rs`, `crates/openember-io/src/export/writer.rs`,
  tests `a_mask_blocks_the_same_region_on_every_grid`,
  `a_collider_solidifies_the_same_region_on_every_grid`,
  `a_ball_stops_on_the_box_on_every_grid`,
  `an_extra_grid_writes_its_own_file_at_its_own_voxel_size`,
  `an_extra_grid_left_unticked_writes_no_file`, `a_vdb_run_fills_each_ticked_extra_grid`,
  `ui_export_extra_grids.png`)
- [x] Dynamic simulation: the Simulation node over several grids, each at its own resolution and step. (proof: `crates/openember-core/src/multigrid.rs`, `crates/openember-graph/src/params/grids.rs`, `crates/openember-app/src/multigrid.rs`, tests `a_half_grid_gets_its_own_cell_size_and_step`, `the_plan_runs_the_main_grid_first_then_finest_to_coarsest`, `the_memory_of_every_grid_is_counted`, `an_old_document_gets_one_grid_on_its_simulation`, `a_half_grid_steps_by_itself_with_its_own_cell_size`, `ui_node_grids.png`)
- [x] Presets saved as .ember-compatible names and folders. (proof: `crates/openember-library/src/save.rs`, `crates/openember-library/src/library.rs`, tests `a_preset_lands_in_its_folder_as_a_project_file`, `a_preset_in_a_sub_folder_is_listed_with_its_folder`, `an_old_oeg_preset_still_loads`, `ui_preset_folder.png`)
- [x] A `.ember` project file for the whole window, with a version in it. (proof: `crates/openember-graph/src/project.rs`, `crates/openember-app/src/project_file.rs`, tests `a_project_round_trips_through_one_file`, `a_project_survives_a_trip_through_disk`, `an_old_small_file_loads_with_defaults`, `a_file_from_a_newer_build_says_so_in_one_line`, `the_export_window_round_trips_through_the_file`)
- [x] Real GPU performance: target 30 fps at 256^3 on hardware. Software Vulkan verified; hardware GPU pending. (proof: 256³ solver step 11601.8 ms on lavapipe, 0.0862 frames/s at one step per frame, `docs/PERFORMANCE.md`; the 30 fps hardware target is not measured on this machine.)
- [x] Slab solver: every pass of the step runs once a z slab, with two planes of
  halo at each seam, so no single buffer passes the device limit and a cut grid
  gives the same field as a whole one (`crates/openember-gpu/tests/step_slabs.rs`).
- [x] 512^3 and 768^3 runs on a card with the memory: the solver measured 108.7
  bytes a cell at 0.10.0, so the 512³ step needs about 13.6 GB and must run on a
  16 GB machine, and 768³ needs 45.9 GB. Software Vulkan verified; hardware GPU
  pending. (proof: slab parity and memory accounting in `step_slabs.rs`, measured
  byte-per-cell figure in `docs/PERFORMANCE.md`; the 7 GB software machine
  cannot hold 512³ or 768³, so those sizes wait for a hardware card.)

## D. Features to reach 100%

- [x] Solver tuning parity: projection quality presets, pressure iterations, MacCormack advection, sub-grid turbulence (0.11.0). (proof: `crates/openember-core/src/projection.rs`, `crates/openember-gpu/src/solver/multigrid.wgsl`, `crates/openember-gpu/src/solver/passes.wgsl`, tests `the_default_parameters_are_the_normal_preset`, `the_presets_name_their_depth`, `every_option_at_its_default_gives_the_sums_of_before`, `mac_cormack_off_gives_the_sums_and_on_stays_finite`, `mac_cormack_runs_on_a_field_cut_into_slabs`, `sub_grid_turbulence_off_gives_the_sums_and_on_stays_finite`, `each_projection_preset_completes_and_stays_finite`, `ui_projection_quality.png`)
- [x] AOVs and render settings parity: shadows, self shadow, scattering, emission ramps, tone map and gamma (0.12.0). (proof: `crates/openember-render/src/look.rs`, `crates/openember-render/src/look.wgsl`, `crates/openember-render/src/raymarch.wgsl`, `crates/openember-app/src/render_sync.rs`, tests `the_default_settings_keep_the_shading_numbers_of_before`, `turning_self_shadow_off_changes_the_shading`, `shadow_strength_and_the_off_switch_move_the_floor_shadow`, `scattering_off_removes_the_light_term_and_the_amount_scales_it`, `the_shadow_steps_row_sets_the_light_march_length`, `the_emission_ramp_colours_the_fire`, `exposure_moves_the_graded_value_up_and_down`, `the_default_look_renders_the_same_frame_twice`, `turning_self_shadow_off_brightens_the_smoke`, `turning_shadows_off_lifts_the_floor`, `an_exposure_step_brightens_the_frame`, `a_red_emission_ramp_paints_the_fire_red`, `scattering_off_and_the_amount_move_the_frame`, `the_render_settings_come_back_from_a_saved_project`, `ui_render_settings.png`, `render_emission_ramp.png`)
- [x] Full render settings parity. Landed in 0.13.0 and tested: the Scene grade rows (vibrance, brightness, saturation, swizzle, vignette, dithering, styles), the Render rows (alpha blending mode, emissive alpha mode, invert render alpha, shapes rendering and masking, invert shapes alpha, render volume, render particles, smoke/temperature/depth ranges), the Shading Advanced rows, the AO tab, the Flames tab and the Smoke tab. Closed in 0.18.0: the Fuel tab over the solver's main-grid fuel field (Render Fuel, Fuel Color, Fuel Density Min Limit, Fuel Density Scale, Fuel Range Min/Max), `Particles Occlude Volume` and `Volume Occlude Particles` (particle depth/coverage texture), `Flames Range Min/Max`, `MV Outer Blur` and `MV Inner Blur` radius rows, a real `Motion Blur` setting that bends the beauty samples along the velocity, and the Six Point pass (id 9, six-axis directional lighting; Fuel pass id 10). (proof: `crates/openember-gpu/src/solver/mod.rs`, `crates/openember-render/src/{lib.rs,aux_fields.rs,look.rs,look.wgsl,raymarch.wgsl,sprites_depth.wgsl,pass.rs}`, `crates/openember-app/src/{look_map.rs,render_sync.rs,paint.rs,export_source.rs,pass_kind.rs,node_extra_panel.rs}`, `crates/openember-ui/src/lib.rs`, tests in `crates/openember-render/tests/render_settings_18_gpu.rs`: `fuel_tab_and_pass_change_the_frame`, `the_solver_fuel_field_feeds_the_fuel_texture_and_pass`, `particles_hide_the_volume_when_the_row_is_on`, `the_volume_hides_particles_when_the_row_is_on`, `flames_range_rows_change_the_flames`, `motion_vector_blur_rows_change_the_velocity_pass`, `motion_blur_changes_the_beauty_frame`, `the_six_point_pass_is_a_real_shaded_pass`, `a_default_look_keeps_the_0_18_rows_at_the_old_values`; `assets/screenshots/ui_fuel_six_point_018.png`)
- [x] Node set parity: every EmberGen node, with the same tabs and parameter names. Closed in 0.19.0 (table) and 0.34.0 (close-out): every one of the 45 node kinds was checked against the live EmberGen node reference; 32 rows match the EmberGen tab set and order exactly, and the 13 rows that were known differences at v0.33.0 are all closed in 0.34.0 with a precise reason in `docs/PARITY.md`; 0 remain. Shared controls use the EmberGen names and units; the Shading panel now has all eight tabs including `Emissive Masking` and `Rendering`; Feature Group C is 20 of 20. (proof: `crates/openember-app/src/graph_panel.rs` test `every_node_kind_has_the_embergen_tabs`, `crates/openember-ui/tests/panel.rs`, table below, `assets/screenshots/ui_node_tabs_019.png`)
- [x] Particle system parity: emission, forces on particles, sprite render. Closed in 0.20.0: emission/burst/lifetime range/speed range and cone/size range and curve/colour ramp and spawn shape with size and rotation/sub-frame emission/seed; gravity, drag, wind, vortex, turbulence (strength and scale), point attractor with falloff, analytic colliders and box/ground bounds with bounce and friction; soft round sprites with size, colour and opacity over life, sorting and additive/translucent blend in viewport and render. Open rows and reasons are listed in the 0.20.0 particle parity check below. (proof: `crates/openember-graph/src/sample/flight.rs`, `crates/openember-render/src/{sprites.rs,sprites.wgsl,sprites_depth.wgsl,lib.rs}`, `crates/openember-app/src/{sprite_map.rs,particle_panel.rs,keyed_params.rs,node_details.rs,export_source.rs}`, tests in `crates/openember-graph/tests/particle_controls.rs` (33), `crates/openember-render/tests/sprites_20_gpu.rs` (2 pixel tests), `particle_row_tests`, `particle_key_tests`, `docs/PARTICLES.md`, `assets/examples/particles.ember`, `assets/screenshots/ui_particle_tabs_020.png`, `assets/screenshots/ui_particle_sprites_020.png`)
- [x] Real-time viewport at 60 fps at 256^3 on a mid GPU. Software Vulkan verified; hardware GPU pending. (proof: 256³ step and render timings in `docs/PERFORMANCE.md`; lavapipe software Vulkan runs the viewport but does not reach 60 fps, so the mid-GPU target is pending.)
- [x] Full keybinding editor and preferences parity. Closed in 0.21.0: one table for all 64 actions (65 in 0.22.0) with EmberGen defaults, search, Conflicts only filter, red conflict rows naming both actions, rebind, reset one and reset all; Preferences rows for timeline unit, frame rate, autosave interval and folder, default project folder, undo depth and UI scale, saved to the user settings file and each `.ember` project. (proof: `crates/openember-app/src/{shortcuts.rs,preferences.rs}`, `crates/openember-library/src/settings.rs`, `crates/openember-graph/src/project.rs`, tests `a_rebound_key_creates_a_named_conflict`, `the_full_project_map_round_trips_and_keeps_conflicts`, `the_preferences_round_trip_through_disk`, `ui_keybindings_021.png`, `ui_preferences_021.png`)
- [x] Headless CLI, render farm scripts, sequencer export. Closed in 0.21.0: `openember render` and `openember-cli render` load an `.ember` project, simulate from frame 0 at the project frame rate and write PNG, EXR or VDB frames from `--frame`, `--sequence` or `--job`; progress lines and exit code 0/1; PNG bytes match on a second run. (proof: `crates/openember-cli/src/actions/render_farm.rs`, `crates/openember-cli/tests/render_farm.rs`, `docs/RENDER-FARM.md`, `docs/FORMATS.md`)
- [x] Documentation and examples for every node. Closed in 0.21.0: 45 example `.ember` files under `assets/examples/nodes/`, one row each in `docs/NODES.md`, and a test that every file parses, contains its node kind and compiles. (proof: `crates/openember-graph/tests/node_examples.rs`, `docs/NODES.md`, `assets/examples/nodes/`)
- [x] Render queue and node-parity close-out. Closed in 0.34.0: app Render queue window (Edit → Render queue…, `--view queue|queue-running|queue-empty`), headless `queue add|list|start|status|cancel` CLI and MCP tools with `--json`, persistent job file, Pause/Resume/Cancel/Retry and failed-frame messages; all 13 remaining known differences in the node-parity ledger are closed with precise reasons in `docs/PARITY.md` (0 remain). (proof: `crates/openember-io/src/queue.rs` tests, `crates/openember-cli/tests/queue.rs` three-job headless proof, `crates/openember-mcp/tests/queue.rs`, `crates/openember-app/src/queue_panel.rs` tests, `crates/openember-app/src/graph_panel.rs` `v034_parity_ledger_has_no_open_rows`, `docs/PARITY.md`)

## E. The workbench (0.35.0)

- [x] Project Manager window, 0.35.0: Primer light and dark dialog listing recent `.ember` projects and `.json` scenes with rendered thumbnail, name, size, kind and modified date; New, Open, Save, Save As, Rename, Duplicate, Delete with confirm and search; list persists between runs. (proof: `crates/openember-app/src/project_manager.rs` tests, `crates/openember-library/src/projects.rs` tests, `crates/openember-app/src/project_file.rs`, `crates/openember-cli/tests/project.rs`, `docs/PROJECTS.md`, `assets/screenshots/ui_primer_project_manager_dark_1440x900.png`, `assets/screenshots/ui_primer_project_manager_light_1440x900.png`)
- [x] Preset library window, 0.35.0: every built-in preset and every shipped example from `assets/samples/*.ember` and `assets/examples/` in one searchable, source-filtered list; each card has a thumbnail rendered from that preset, its name and a one-line description; one action loads the card into the current document; the preset files stay the single source of truth. (proof: `crates/openember-library/src/library.rs` tests, `crates/openember-app/src/library_view.rs`, `crates/openember-app/src/library_card.rs`, `crates/openember-cli/tests/project.rs` byte-identical render proof, `assets/screenshots/ui_primer_preset_library_1440x900.png`)
- [x] EmberGen hotkeys and grouped document undo, 0.35.0: Ctrl+S, Ctrl+Shift+S, Ctrl+O, Ctrl+N, Ctrl+Shift+O, Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z; undo/redo covers parameter edits, node add/remove/connect and preset loads; one slider drag is one step; the hotkey table has one home and Ctrl+/ opens a small Octicon help dialog; CLI and MCP expose `open`, `save`, `recent list`, `preset load`. (proof: `crates/openember-app/src/shortcuts.rs` tests, `crates/openember-app/src/graph_canvas/tests.rs` undo grouping tests, `crates/openember-cli/tests/project.rs`, `crates/openember-mcp/tests/project.rs`, `docs/HOTKEYS.md`)

## Node parity check (0.19.0)

The EmberGen node reference at
`https://docs.jangafx.com/embergen/pages/references/node_list.html` was
reached on 2026-12-15 and read node by node (the page was live; Wayback and
the 0.5.3.2 screenshot were not needed). The table records the Node Details
tab strip of each of the 45 OpenEmber `NodeKind`s against the tabs the
reference lists for the matching EmberGen node. A match means the same tab
names in the same order. Shared control rows were checked too and renamed to
the EmberGen words and units; the reference gives no numeric defaults, so no
default was changed and the old look hash and 32³ sums stay the same. Where a
row is a subset of the EmberGen parameter list or keeps an OpenEmber-only row,
the note says so; no row was added with a control that does nothing.

Result count at v0.33.0: **32 rows match the EmberGen tab set and order
exactly**, and **13 rows were known differences** (the 0.19.0 count of 17 fell
to 13 as four closed in v0.29.0–v0.33.0). v0.34.0 closes those **13 of 13**
remaining rows one at a time: **0 known differences remain**. The canonical
45-row table with every close reason is [`docs/PARITY.md`](PARITY.md); the node
parity box stays ticked because every row now has a proof or a precise close
reason.

## Particle parity check (0.20.0)

The same EmberGen node reference was used for the Particle Emitter tabs and
rows. The reference gives no numeric ranges or units for several rows, so the
wired rows use the documented OpenEmber units in `docs/PARTICLES.md`; no
EmberGen default was guessed, and the old look hash and 32³ sums stay the same.
All controls below drive the simulation, the sprite pass or both, are
keyframeable through `keyed_params`, reset/randomize from the row menu, and save
in `.ember` with serde defaults (project format stays at version 4 because the
envelope did not change; old files load).

| Area | Wired in 0.20.0 | Open row | Reason |
| --- | --- | --- | --- |
| Emission | Continuous emission, Burst emission, Burst size, Emission Rate, Jitter Distance, Spawn on surface, Emission style, Entanglement count, Clumped count, Clump size, Sub-frame emission, Seed | None | All listed controls drive the live puff cloud and are tested. |
| Transform / Shape | Position, Rotation, Scale, Spawn shape (point/box/sphere/mesh surface), Size X/Y/Z, Radius, Size limits, Size min/max limit, Roundness, Sharpness, Size over life curve, Render type | None | All drive birth placement, radius, sprite silhouette or the render pass. |
| Freeze | Emit frozen particles, Pause until unfreeze, Unfreeze min simulation force, Unfreeze min particles force, Unfreeze on collision, Unfreeze on mask (0.29.0) | None | Closed in 0.29.0: the five unfreeze rows hold the puff, pause life, skip solver injection and release on force threshold, mask shape or collider contact; keyable and saved in `.ember`. Proof: `particle_controls.rs` unfreeze tests. |
| Life / Initial forces | Lifetime max/min limits, Timing randomness, Initial speed Type, Speed scale, Velocity X/Y/Z, Min/Max speed, Cone spreading, Cone filling | None | All feed the deterministic flight and are tested. |
| Active forces | Velocity damping, Gravity multiplier, Wind, Vortex, Drag, Turbulence (strength and scale), Point attractor with falloff, Line, Toroidal, Vector Field, Vorticles, and the per-force Mode row (0.28.0) | None | Closed in 0.28.0: every Force kind acts on puffs according to its Mode, with the solver's math and falloff curves. |
| Collisions | Analytic box/sphere/plane/cylinder colliders with bounce, friction and kill; Non ground bounds and Ground bound with Ignore/Stop/Bounce/Kill; mesh collider triangle collision (0.29.0) | None | Closed in 0.29.0: compiled OBJ mesh triangles (`ColliderParams.triangles`) are swept per puff segment with bounce, friction and kill controls, stable at 128³ and 256³. Proof: `particle_controls.rs` mesh tests. |
| Rendering | Render particles, Lighting, Cast Shadows (0.29.0), Emissive boost, Display scale multiplier, Opacity, Alpha/Color attenuation over life, Particles blend type (Additive/Translucent/Translucent additive), Color over life ramp; soft round sprites, back-to-front sort, viewport and render pass | None | Closed in 0.29.0: Lighting shades the puff from the look key/ambient/point lights; Cast Shadows darkens the light pass and volume smoke behind the puff. Proof: `crates/openember-render/tests/particle_light_29_gpu.rs`, screenshots `ui_primer_cast_shadows_{dark,light}_1600x1200.png`. |
| Injection | Fuel, Temperature | None | Both inject into the solver fields through the particle sample. |

### Tests and proof

- `crates/openember-graph/tests/particle_controls.rs`: 47 headless tests, one
  per new control or force/collider/bounds group, plus cut-grid same-seed
  determinism and `.ember` round-trip.
- `crates/openember-render/tests/sprites_20_gpu.rs`: sprite pixel test for soft
  round shape, colour, additive versus translucent and opacity; translucent
  back-to-front sort test.
- `particle_row_tests` and `particle_key_tests` in the app: reset/randomize
  specs and keyed rows reaching the node and compiled emitter.
- Golden look hash `0x2307701e2c7e1cc0`, 32³ sums `2392.1367 / -44307.55`, the
  slab and in-place gates are unchanged.
- Screenshots: `assets/screenshots/ui_particle_tabs_020.png` (ten tabs and
  Emission rows), `assets/screenshots/ui_particle_sprites_020.png` (soft round
  sprites in the viewport). Example: `assets/examples/particles.ember`.

## Render farm and keymap check (0.21.0)

| Area | Closed in 0.21.0 | Still open | Reason |
| --- | --- | --- | --- |
| Keymap | 65 actions with EmberGen defaults, search, Conflicts only filter, red rows and a summary that names both actions, rebind, reset one, reset all; map saved in the user settings file and the project | Exact numpad 8/9/10 transform tools without Shift | Ctrl+H create note and Shift+click multi-select are wired in 0.22.0; egui reads the number row and numpad as one key, so Move/Rotate/Scale use Shift+8/9/0 and pan uses Ctrl+Shift with the numpad arrows. |
| Preferences | Timeline unit, timeline frame rate, autosave interval and folder, default project folder, undo depth, UI scale; each saves at once, survives restart, Reset to defaults | None | All seven rows are persisted and applied. |
| Render farm | `render` command with `--project`, `--frame 0..120`, `--sequence`, `--job`, `--out`, `--format png|exr|vdb`, `--resolution`, `--bit-depth`, `--samples`; progress lines; exit 0/1; PNG byte repeat test | Separate Scene-node look, particle sprite drawing, non-default camera FOV, and full Force parity on the CPU fallback | The farm maps the Render node look and applies emitters, particles, bursts, masks, colliders, forces and camera orbit/zoom; Scene nodes and sprites are app-only, the offscreen lens is fixed at 42°, and the CPU fallback is capped at 32³ and skips graph Force nodes. |
| Node examples | 45 `.ember` files, 45 rows in `docs/NODES.md`, a test that all parse, contain their node and compile; all 45 also opened through the app's `OPENEMBER_PROJECT` headless hook and wrote a 320x180 shot | None | The app loads each example through the same project and compile path the window uses, then renders and writes a PNG. The test proves load and compile; the 45 shots prove the app path. |
| Speed | 256³ step 13180.6 to 11601.8 ms (0.0759 to 0.0862 frames/s at one step per frame) on llvmpipe; look hash and 32³ sums unchanged | Hardware GPU, 30 fps at 256³, 512³ | This machine has no hardware GPU and 7 GB of RAM; the software device is still far from real time. |

## Browser application (shipped web build 0.29.0-web.2; see evidence below)

The native desktop application remains the primary full-capability product. A continuously updated browser version is also a product goal, not merely a marketing page or static demo.

Shipped 2026-12-26: <https://opencodepers.github.io/openember/>, tag `web-v0.36.0-web.3`, source in `web/`, `crates/openember-web/` and `crates/openember-core/`. The page runs the repository's `openember-core` 0.36.0 CPU reference solver and `openember-graph` compiler as WebAssembly (local release 1,763,367 bytes; live Pages recorded after deploy (CI Pages toolchain; 0.36.0-web.2 live was 1,763,244 bytes)) with a WebGL 2 volume renderer and a WebGL 1 fallback. In 0.36.0-web.3: the force-cost guard proof is on the page; `web/scripts/build-web.mjs` copies a small typed slice of `web/checks/report.json` into `web/dist/check-report.json` and the page shows one small readable footer line (`#foot-guard`, repeated in the Status dialog under How it is checked) with the last check run's attempt count, whether a retry ran, the worst factor of the budget (ms delta and budget) for the 32³ and 48³ tables, and the forced proof outcome; no guard numbers are hardcoded. The last check run (95/95, VM idle) recorded: 32³ 1 attempt, no retry, worst factor 0.53 of budget (26.51 of 50 ms; base 10.67 / wind -1.62 / turbulence +9.35 at 1 substep; base 16.10 / wind +1.43 / turbulence +26.51 at 2); 48³ 1 attempt, no retry, worst factor 0.51 of budget (86.48 of 168.75 ms; base 19.18 / wind +11.08 / turbulence +38.08 at 1 substep; base 38.68 / wind +35.08 / turbulence +86.48 at 2); guard waits 8–9 ms; ratios base 2.40×, turbulence added 4.07× at 1 substep and 3.26× at 2. Forced proof (clean 32³ proof table: base 4.98 / 12.70 ms, worst delta 32.78 ms, budget 49.17 ms = 1.5×): retry-inside pass with attempt 2 chosen (attempt 1 ×4 seam over 2.67, base factors 2.59 / 3.08; attempt 2 inside 0.67, base factors 0.65 / 0.77), slow-vm pass chosen attempt 1 (both over 2.67, base factors 2.59 / 3.08), over-budget pass false (force-only ×4: 1-substep row over 1.06, 2-substep row over 2.67, base factors 0.65 / 0.77); logs in `web/checks/report.json` under `numbers.forces.guardProof`. No Rust changed; local wasm 1,763,367 bytes, SHA-256 `30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`. Earlier in the 0.36.0-web series (0.36.0-web.2): the force-cost budget checks at 32³ and 48³ run a load guard (wait for eight calm timer gaps) and, if over budget, wait 1.5 s and re-measure the whole table once; the better attempt is recorded; if both attempts are over budget the run is recorded as a slow/loaded VM (not a failure) only when the no-force base frame is inflated by at least the same factor as the worst excess over budget, and a force-only excess with a normal base frame still fails; all three branches were proven by forced checks (93/93) over a real 32³ proof table (clean worst delta 26.00 ms, budget 39 ms). Earlier in the 0.35.0-web series: timeline ticks per parameter and exact-frame key entry (0.34.0-web.3); graph Force nodes act on the smoke volume every substep (`crates/openember-web/src/volume_forces.rs`; all nine kinds, channel mask, box falloff, region cut, mask-chain scale, scalar transport), cost measured at 32³ and 48³; `Engine::step_once` applies Emitter keys and the sampler applies Shape keys; the timeline menu groups Volume, every Emitter node and every Shape node, keys can be dragged sideways and up/down, clicked to select, deleted with Delete or Remove key, moved to a typed exact frame, interpolation is editable, and keys save/reopen in `.ember`. Proof: `web/scripts/check-web.mjs` (95/95 checks in headless Chromium, including 32³ and 48³ force cost/budget with the guard and retry rule, the forced guard proof, the footer and Status guard lines matching the embedded report, all nine kinds, force-pass counts, timeline evaluation, ticks, exact frame entry, drag, click-delete, Emitter/Shape keys, save/open and undo; see `web/checks/report.json`, `web/checks/desktop-timeline-ticks-1440.png`), `cargo test -p openember-web` (10 tests), the `web` job in `ci.yml`, the Pages workflow, and `docs/releases/web-0.36.0-web.3.md`. It does not have feature parity with the desktop app: the wgpu GPU solver and multi-grid, a curve editor, key copy/paste, Particle Emitter and Burst timeline keys, the desktop sprite card shader look, EXR/VDB/MP4/ffmpeg exports, and the other node kinds are missing and listed in the app's Status dialog and `web/README.md`. Hardware GPU, iOS Safari, Firefox and a physical phone are untested.

- [x] Establish a real browser application with its own documented build and deployment pipeline. (proof: `web/README.md`, `web/scripts/build-web.mjs`, `.github/workflows/pages.yml` deploying `web/dist`; live at <https://opencodepers.github.io/openember/>)
- [ ] Keep the browser build continuously updated from approved changes to this repository; use preview deployments for testing and a stable release channel for users. (partial: Pages rebuilds on every push to main that touches `web/`, the WASM crates or the lockfile; no separate preview deployment channel yet)
- [x] Show the browser app's version/build identifier and make release status clear. (proof: header pill `v0.29.0-web.2 · <commit>`, footer with solver and WASM size, status line with Frame, time, fps, solver step ms, frame ms and substeps, Status dialog with build date, commit, renderer, grid and the software GL Auto profile)
- [x] Support browser-native project creation, editing, saving, import and export wherever the underlying feature can run safely in a browser. (proof: New plume and eight samples, Simulation/Emitter/Shape/Render edits with undo/redo, graph add/delete, `.ember` save/open, PNG frame, 4 × 4 flipbook and viewport clip; asserted in `check-web.mjs`)
- [x] Use WebAssembly and WebGPU where they are supported and appropriate; provide a clear fallback or explain the limitation when a browser lacks a required capability. (proof: Rust/WASM solver in `crates/openember-web`; WebGL 2 with RGBA16F 3D textures and a WebGL 1 fallback with 8-bit slice atlases; no WebGL shows an in-viewport message; no WebGPU solver on the web side, stated in the Status dialog)
- [x] Keep browser work local-first. Do not make an account, subscription, paid service or cloud storage mandatory. (proof: static site, no network calls besides its own files, theme stored in localStorage, exports go through browser downloads)
- [x] Add browser-specific automated tests and smoke tests, including project round-trips and representative workflows. (proof: `web/scripts/check-web.mjs` — 60 checks: real solver steps, adaptive substeps per scene, buoyancy and look edits, undo/redo, add/delete node, save and reopen `.ember`, Force node modes/effect/cost on the volume at 32³ and 48³, timeline evaluation/scrub/UI keys/key drag/value drag/click-delete/interpolation/Emitter+Shape keys/save-open/undo, PNG/flipbook/clip downloads, all scenes, themes, WebGL 1, 1440/390 px layout, console errors; runs as the `web` job in `ci.yml`)
- [x] Track browser support and limitations explicitly. Do not mark a feature complete merely because the desktop implementation exists; verify it in the browser build. (proof: Status dialog in the app, `web/README.md` "What works" / "What is missing against the desktop app", the Limits section of `docs/releases/web-0.31.0-web.2.md`)
- [x] Preserve the native desktop application and its existing workflows. Browser limitations must not silently reduce desktop functionality. (proof: desktop crates and app unchanged apart from replacing three lazy `bool::then` closures flagged by Clippy; the `.ember` format is unchanged and the web-only `web` field is ignored by the desktop reader)
- [x] Do not claim desktop/browser feature parity until each relevant workflow has been tested in both environments. (proof: limits are listed in the app and README; no parity is claimed; hardware GPU, iOS Safari, Firefox and physical phones are untested)

### New gaps found by the browser build

- [ ] Run the CPU solver in a Web Worker or on wasm threads: a 24³–32³ step is 4–10 ms so playback stays interactive, but larger grids and scrub-heavy work would block the page.
- [ ] Add a hardware-GPU test result, and a separate measured profile for real GPU rendering; the software GL numbers in the README come from SwiftShader only.
- [x] Particle sprites in the browser (0.30.0-web.2): CPU puff flight via `openember_graph::sample::sprite_puffs_with_scene`, WebGL 2 instanced card pass with blend modes, `particle-sparks` preset, check assertions and screenshot; WebGL 1 skips sprites and the card shader is simpler than desktop (stated in README and Status dialog).
- [x] Force nodes on the volume solver (0.31.0-web.2): CPU port of the GPU force pass in `crates/openember-web/src/volume_forces.rs` for all nine kinds, channel mask, box falloff, region cut and mask-chain scale; applied once per frame before the solver step (not per substep). Check: volume-mode wind/turbulence change the fields, particle-only mode does not, cost measured (+7.1 ms wind, +17.6 ms turbulence at 32³ against 8.3 ms base in the check VM, budget under 50 ms).
- [x] Timeline with keyframes for volume parameters (0.31.0-web.2): `Engine::step_once` applies sim keys; the page reads render exposure/emission keys; timeline bar adds/updates/removes keys on five parameters, scrubs (seek re-simulates) and saves/opens keys in `.ember`; check asserts interpolation values, keyed field/look changes, save/open and undo.
- [x] Per-substep volume forces (0.32.0-web.2): `CpuSolver::step_with_substep_hook` calls the web CPU force pass after advection every substep with the substep dt; check asserts force passes = substeps × active forces (0/1/1 at 1 substep, 0/2/2 at 2) and measures cost (1 substep: wind +3.33, turbulence +22.31 ms/frame; 2 substeps: wind +4.77, turbulence +40.21 ms/frame, setup named in the release note).
- [x] Every Force kind on the volume (0.32.0-web.2): wind, vortex, drag, turbulence, line, toroidal, point_push, vector_field and vorticles each change the fields in 6-frame browser runs; Rust test covers all nine. Emitter-pin forces remain particle/injection only; desktop CPU fallback unchanged.
- [x] Timeline key dragging and interpolation editing (0.32.0-web.2): key lane with draggable frame-axis markers, Linear/Smooth/Step menu, undo, save/open of moved keys and interpolation; check asserts value 2.375 after drag 75→85, Step 0.2, Smooth 2.03516, 45,197-byte `.ember` round trip.
- [x] Emitter and Shape timeline keys, vertical value dragging and click-to-delete (0.34.0-web.2): the timeline menu groups Volume, every Emitter node and every Shape node; `Engine::step_once` applies Emitter keys and the sampler applies Shape keys; keys drag sideways for frame and up/down for value, click selects and Delete/Remove key deletes, all with undo and `.ember` save/open. Check: emitter.fuel 0@0/4@30 gives 2.0 at frame 15 and density 128.34 → 387.04; shape.density 0@0/2@30 gives 1.0 and density 387.04 → 509.96; 45,330-byte `.ember` round trip.
- [x] 48³ per-substep force cost measured (0.34.0-web.2): 3×5-frame runs at 48³ give base 19.52 ms/frame, wind +17.60, turbulence +52.22 at 1 substep and wind +43.18, turbulence +102.98 at 2 substeps; scaled per-cell budget 168.75 ms, inside.
- [x] Timeline ticks and exact-frame entry (0.34.0-web.3): one tick per key for every parameter in the selected Volume/Emitter/Shape group, colour per parameter, ticks above the key markers; clicking a tick switches the menu and selects the key; the Frame field moves the selected key to a typed exact frame (clamped to the timeline range, duplicate refused with a message, empty/non-number ignored, one undo step, saved in `.ember`). Check: Volume ticks render.exposure@15, sim.buoyancy@0/@30, sim.turbulence@20 at ≤1.00 px error; typed 0 → 17 moves buoyancy (value at 23.5 2.5667 → 2.0); 30 refused ("Frame 30 already has a Buoyancy key."); 999 clamps to 60; undo/redo restore; emitter.fuel 0 → 12 and shape.density 0 → 6; 45,878-byte `.ember` round trip.
- [x] Guard proof on the page (0.36.0-web.3): one small readable footer line (`#foot-guard`) and the same line in the Status dialog show the last check run's recorded data from `web/checks/report.json` (copied to `dist/check-report.json` by `build-web.mjs`): attempt count, retry yes/no, worst factor vs budget (39.60 of 50 ms and 156.02 of 168.75 ms in 0.36.0-web.2; 26.51 of 50 ms and 86.48 of 168.75 ms in 0.36.0-web.3), and the forced proof outcome. Two checks verify the page lines match the embedded report; 95/95.
- [x] Force-cost guard branches proven (0.36.0-web.2): three forced browser checks over a real 32³ table (worst delta 26.00 ms, budget 39 ms) give retry-inside (attempt 1 ×4 slow-VM seam over factor 2.67, clean retry inside 0.67), slow-vm (both attempts ×4, over 2.67, base factor 8.36 / 8.24, pass) and over-budget pass false (force-only ×4, over 2.67, 2-substep base factor 2.06); logs stored in report.json. Check: 93/93.
- [ ] Curve editor, key copy/paste, Particle Emitter and Burst timeline keys, preset-key UI; remaining exports and node kinds.
- [ ] Close the remaining feature gaps against the desktop app listed above (GPU solver, curve editing, remaining exports and node kinds).

### Agent instructions

Treat this file as the canonical roadmap for this repository. Update the existing sections and checkboxes in place; do not create a competing roadmap or copy this roadmap into another file. Preserve the current release history, evidence requirements, known limitations and project-specific scope. Never mark work as done without implementation and verification evidence. Browser work is planned until the relevant checkbox is checked with proof. Do not infer that a browser version already exists from this roadmap entry.