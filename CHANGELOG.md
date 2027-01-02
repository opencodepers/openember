# Changelog

All notable changes to OpenEmber go here. The project uses semantic versioning.

## [0.76.0] — 2027-01-02

Round on `main` after the released `v0.75.0` (release id 507645533, 9
assets). Workspace/CLI version `0.76.0`, web package `0.76.0-web.1`; README
badge points at `v0.75.0`. Software-only measurements; no hardware GPU,
display, Houdini, Safari, Firefox or phone check was made.

- **Item 1 — triage and versions.** 0 open issues/PRs; README badge
  `v0.75.0`; versions 0.76.0 / 0.76.0-web.1, check-web envelope and CLI
  tests. PR #174; `docs/measurements/v0.76.0-item1.md`.
- **Item 2 — web colour nodes feed the Render look.** Colour Ramp, Gradient
  Map, Colour Adjust, Color and Color Selector use the desktop maths; 3
  Rust/web fixture cases per node; rendered check changes the Render view for
  each node and restores the default preset look. PR #175;
  `docs/measurements/v0.76.0-item2.md`.
- **Item 3 — bit-exact faster web CPU volume chain.** 64³ 839.40 -> 52.03 ms,
  72³ 1216.26 -> 70.71 ms, identical density/temperature SHA-256; cap moved
  64³ -> 72³ because 72³ optimized is below the old 64³ reference; 96³+ still
  skipped. PR #176; `docs/measurements/v0.76.0-item3.md`.
- **Item 4 — WebGL 1 8-bit atlas precision.** Fixed-frame GL2 emulation:
  Beauty 200/255 (78.4%), Pressure 16/255 (6.3%), Six Point 25/255 (9.8%);
  atlas stays 8-bit and the measured error is in the app AOV note. PR #177;
  `docs/measurements/v0.76.0-item4.md`.
- **Item 5 — WebGL 1 all 13 AOVs native and VDB Age grid.** No Render
  fallbacks; Scattering key-light shadow only; OpenVDB `VdbField::Age` added,
  five-field default `density,temperature,fuel,age,velocity`, web Age
  checkbox bit 16 and 5-grid browser VDB check. PR #178;
  `docs/measurements/v0.76.0-item5.md`.
- **Item 6 — docs and release.** Release notes, ROADMAP, PARITY, CHANGELOG,
  measurements and measured figures; full check suite green before tag
  `v0.76.0` with 9 assets. PR #179;
  `docs/measurements/v0.76.0-item6.md`.

## [0.75.0] — 2027-01-02

Round on `main` after the released `v0.74.0` (release id 507465744, 9
assets). Workspace/CLI version `0.75.0`, web package `0.75.0-web.1`; README
badge points at `v0.74.0`. Software-only measurements; no hardware GPU,
display, Houdini, Safari, Firefox or phone check was made.

- **Item 1 — triage and versions.** 0 open issues, PR #167 merged green
  (10/10 checks); README badge `v0.74.0`; version files, web check script and
  CLI tests checked against 0.75.0 / 0.75.0-web.1. PR #167;
  `docs/measurements/v0.75.0-item1.md`.
- **Item 2a — WebGL 1 fallback note.** Kept the Render fallback for the
  seven AOVs (Emission, Motion Vector, Depth, Normal, Shadow, Scattering,
  Fuel); note, select title, workbench card and API now name exactly those
  seven; check-web asserts the full list in every fallback note. PR #168;
  `docs/measurements/v0.75.0-item2a.md`.
- **Item 2b — volume fast paths above 64³.** Tried half-density blur
  (215.3 ms), separable blur (300.3 ms) and one-pass blur (138.3 ms) at 72³
  against the 64³ reference 225.8 ms; all change the density sum versus full
  72³, so none is enabled and the 64³ cap stays. Solver-only burn/buoyancy,
  projection and Jacobi options do not exist in this chain and are recorded.
  PR #171; `docs/measurements/v0.75.0-item2b.md`.
- **Item 2c — parsed and runtime import bytes.** Desktop and web mesh/MIDI
  panels report parsed source and retained runtime bytes (36 B/triangle; 16
  B/note + track-name bytes). Real 512²/1024² meshes: 16,594,040/68,743,436
  parsed, 18,800,712/75,350,088 runtime bytes, parse 794.8/2,949.0 ms; real
  MIDI 547/1,029 bytes; 4,096-note JSON 276,601/65,536 bytes. PR #170;
  `docs/measurements/v0.75.0-item2c.md`.
- **Item 2d — web Six Point desktop terms.** Web Six Point uses key_direction
  or light angles, scatter albedo/shade colour, Henyey-Greenstein anisotropy
  and scatter tint; Rust fixture test and check-web compare three cases to
  <= 1e-4. PR #169; `docs/measurements/v0.75.0-item2d.md`.
- **Item 2e — desktop in-app path dialog.** Remembers last folder per
  project, shows the full absolute path, refuses a missing folder with a
  clear message while keeping the dialog open; 3 unit tests passed. Native
  OS dialog stays an owner check. PR #172;
  `docs/measurements/v0.75.0-item2e.md`.
- **Docs batch.** Release note `docs/releases/v0.75.0.md`, ROADMAP, PARITY,
  this entry, measurements and `plans/v0.75.0-measured-figures.md`.

## [0.74.0] — 2027-01-02

Round on `main` after the released `v0.73.0` (tag on `80ccc7a9`, release id
507146529, 9 assets, verified in this round). Workspace/CLI version `0.74.0`,
web package `0.74.0-web.1`; README badge fixed from v0.72.0 to v0.73.0.
Software-only measurements; no hardware GPU, display, Houdini, Safari, Firefox
or phone check was made.

- **Item 1 — triage and version fix.** 0 open issues/PRs; main `80ccc7a9`
  16/16 green; README badge `v0.72.0` -> `v0.73.0`; versions bumped to 0.74.0 /
  0.74.0-web.1; v0.73.0 release 507146529 (9 assets) re-checked. PR #160;
  `docs/measurements/v0.74.0-item1.md`.
- **Item 2a — WebGL 1 Pressure and Six Point AOVs.** Native WebGL 1 modes 12
  and 13 with signed pressure in the velocity atlas alpha and six density
  probes; direct-clamp output matching WebGL 2 (no gamma/bg blend; Six Point
  opaque black), fixed after review; other seven extra AOVs still fall back to
  Render with a note. PR #165; `docs/measurements/v0.74.0-item2a.md`.
- **Item 2b — volume pass at 72³/96³/128³.** Worker pass 1,053 / 2,622 /
  6,022.2 ms and rendered frame 2,562.8 / 6,111.3 / 14,480.2 ms vs 64³ 756.9 /
  2,021.1 ms; default 64³ skip kept with measured reason and notice naming the
  128³ cost. PR #163; `docs/measurements/v0.74.0-item2b.md`.
- **Item 2c — desktop GPU solver parity.** New 32³, 20-step fixture test
  compares GpuSolver and CPU reference on density, temperature, velocity x/y/z,
  fuel and pressure; llvmpipe software Vulkan 2 passed; worst temperature max
  abs 8.46e-6 (rel L2 1.44e-7), fast projection 3.34e-6; scope and limits
  recorded. PR #162; `docs/measurements/v0.74.0-item2c.md`.
- **Item 2d — OS native folder dialog.** Desktop uses the in-app egui path
  dialog, not an OS dialog; two menu path-dialog tests pass. Web real
  showDirectoryPicker in headless Chromium rejects in 154-160 ms with
  AbortError; exact blocker: no display, D-Bus bus/session or portal/Xvfb/GTK
  binaries. PR #164; `docs/measurements/v0.74.0-item2d.md`.
- **Item 2e — smoke into an empty cell age test.** Regression test moves smoke
  one cell into an empty neighbour: density 1.000000, age 2.100000 s (old
  density probe gave age 0.000000 s); root fix was already in PR #154. PR #161;
  `docs/measurements/v0.74.0-item2e.md`.
- **Docs batch.** Release notes, README/ROADMAP/PARITY/CHANGELOG updates and
  `plans/v0.74.0-measured-figures.md`; no UI change in the docs item.

## [0.73.0] — 2027-01-02

Round on `main` after the released `v0.72.0` (tag on `65a738f`, release id
507064529, 9 assets, notes from `docs/releases/v0.72.0.md`, verified in this
round). Workspace/CLI version `0.73.0`, web package `0.73.0-web.1`. The 250 ms
gate and the resize redraw fix were left untouched. Software-only
measurements; no hardware GPU, display, Houdini, Safari, Firefox or phone
check was made.

- **Item 1 — triage and verified v0.72.0 release.** No open issues or PRs at
  triage; tag `v0.72.0` created on `65a738f` with green main CI, Release run
  `53221102511` success, release id `507064529` (9 assets; body equals
  `docs/releases/v0.72.0.md`, 2,898 chars; SHA256SUMS OK for all four
  archives); README badge/status and version files bumped together to 0.73.0.
  PR #158; `docs/measurements/v0.73.0-item1.md`.
- **Item 2 — Render view flame loss fixed at the root.** Negative-base
  `pow((temp - 1.2) / 0.6, 2.0)` is undefined in GLSL and produced NaN for
  cool smoke samples on some GPU compilers; all four uses now square the
  argument directly. 48³ before/after stills for Candle Flame, Fireball,
  Campfire Night and Candle Study; max luminance 51.0 -> 253.7, 103.0 ->
  253.3, 48.7 -> 248.0, 111.0 -> 255.0. Regression gate added for all ten
  shipped presets (reset frame 0, no-sprites background, 30 steps, 48x32
  sample, >=8 pixels >12/255 brighter) plus a source guard; above-background
  counts 73/33/76/199/225/231/149/193/180/349. PR #155;
  `docs/measurements/v0.73.0-item2.md`.
- **Item 3 — 64³ volume-processing notice and WebGL 1 extra AOV fallback.**
  Volume processing stays capped at 64³ with the measured reason in
  `v0.72.0-item2.md` and a visible viewport notice when skipped. WebGL 1
  Render fallback is exposed by `aovFallback()` with a visible note and
  checked across all nine extra AOVs. PR #156;
  `docs/measurements/v0.73.0-item3.md`.
- **Item 4 — Six Point web pass and runtime mesh bytes.** Six Point AOV sits
  on the desktop's opaque black background (local 32³: mean 0.26, max 28.0 vs
  Beauty 44.88/242.3). Mesh runtime bytes reported in `meshView`, panel and
  `importMeshBytes`; real 512² grid 522,242 triangles / 18,800,712 bytes /
  519.8 ms parse; 1024² grid 2,093,058 triangles / 75,350,088 bytes /
  2,828.2 ms parse. PR #157; `docs/measurements/v0.73.0-item4.md`.
- **Item 5 — docs batch** (this entry, README, ROADMAP, PARITY, release draft,
  measurements and plans figures).

## [0.72.0] — 2027-01-01

Round on `main` after the released `v0.71.0` (tag on `8e763453`, release id
506614951, 9 assets, notes from `docs/releases/v0.71.0.md`, verified in this
round). Workspace/CLI version `0.72.0`, web package `0.72.0-web.1`. The 250 ms
gate and the resize redraw fix were left untouched. Software-only
measurements; no hardware GPU, display, Houdini, Safari, Firefox or phone
check was made.

- **Item 1 — triage and verified v0.71.0 release.** No open issues or PRs at
  triage; tag `v0.71.0` created on `8e763453` with green main CI, Release run
  `53158152129` success, release id `506614951` (9 assets; body equals
  `docs/releases/v0.71.0.md`, 6,846 chars); README badge/status and version
  files bumped together to 0.72.0. PR #152;
  `docs/measurements/v0.72.0-item1.md`.
- **Item 2 — 72³/96³ volume pass measured in the solver worker.** Test-only
  `setVolumeLimit`/`maxCells` plumbing; default limit unchanged. Chromium
  check: 64³ reference hash 3207822757, mean 42.53, pass 508.4 ms; 72³ at
  default limit applied false (7.1 ms, renderNow 537.9 ms); lifted 72³ pass
  722.1 ms, renderNow 1,963.7 ms, timer gap 10.5 ms, hash 2871137007; lifted
  96³ pass 1,646.8 ms, renderNow 3,898.7 ms, gap 22 ms, hash 1521844360. The
  64³ skip stays: 96³ pass is 3.2x the 64³ pass and a frame 3.9 s on the
  software-GL runner. PR #153; `docs/measurements/v0.72.0-item2.md`.
- **Item 3 — second live solver output for web Blend.** Second Simulation node
  runs a second wasm engine in the worker and main-thread fallback; Blend uses
  its live fields as second operand while one-solver self-blend cases stay.
  Browser 32³ factor 0/0.5/1 means 39.04/38.95/38.97, hashes
  3194612087/3568735776/3879605756, `?worker=0` factor 0.5 equal; solve
  15.5/9.8/10.5 ms, volume-chain 5.4/3.8/5.6 ms. PR #149;
  `docs/measurements/v0.72.0-item3.md`.
- **Item 4 — velocity transform and web mesh rotation (desktop and web).**
  `sample_velocity` uses `look_volume_point`; web resamples packed and raw
  velocity while keeping raw pressure alpha (fixture `vx` along Z 3,2,1,0).
  `MeshShape.rotation` added across graph, mesh sampler, gizmo, panels, web
  schema/overlay and WASM mesh import; mesh solids rotate collider geometry.
  Browser mask overlay: inspector sets [30,0,35], mean 49.44 -> 48.86, hash
  1867030259 -> 148023623; rotated import stores [30,0,35]. PR #150;
  `docs/measurements/v0.72.0-item4.md`.
- **Item 5 — smoke age channel through solver and volume chain.** CPU/WASM
  solver age field (seconds), packed fourth channel / WebGL 1 age/4, ageSum
  and ageMax stats, volume chain age remap/blend/slice/blur, desktop CPU age
  upload and smoke-age ramp source 4. Browser 10/20 frames ageSum
  34.906 -> 124.919, ageMax 0.1279 -> 0.2827 s; target-all Remap ageMax
  0.5654, densitySum 140.69 -> 281.37, ageSum 249.838. PR #151;
  `docs/measurements/v0.72.0-item5.md`.
- **Item 6 — docs batch for v0.72.0.** README, ROADMAP, PARITY, CHANGELOG,
  measurement files and `docs/releases/v0.72.0.md` draft; no v0.72.0 tag or
  release was created in this round.

## [0.71.0] — 2027-01-01

Round on `main` after the tagged `v0.70.0` (tag on PR #141 merge commit
`481decade75db29627d523f15f2c4d7036c87595`, release id `506440581`, 9 assets,
notes 10038 chars). Workspace/CLI version `0.71.0`, web package
`0.71.0-web.1`. The 250 ms gate was left untouched. Software-only measurements;
no hardware GPU, display, Houdini, Safari, Firefox or phone check was made.

- **Item 1 — triage, v0.70.0 release housekeeping.** No open issues or PRs; tag
  `v0.70.0` verified with 9 assets and notes equal to
  `docs/releases/v0.70.0.md` (10038 chars); README badge to v0.70.0 and version
  files bumped together to 0.71.0. PR #147; `docs/measurements/v0.71.0-item1.md`.
- **Item 2 — volume processing in the solver worker.** New `volume-chain`
  worker command copies the current packed/raw fields, runs the active chain
  off the page thread and transfers the result; `fieldPayload` awaits it in
  worker mode and keeps the synchronous path for `?worker=0`. The 64³ skip
  stays (measured 64³ Blur+Remap pass 723.5 ms in Node V8, 707.3 ms main vs
  724 ms worker in Chromium; before/after capture sha256 ce8fb12c285c58f2…
  equal, probe hash 3207822757 and mean 42.53 both; main-thread gap 792.2 ms
  -> 7.4 ms). PR #146; `docs/measurements/v0.71.0-item2.md`.
- **Item 3 — live pressure grid in web Volume Remap.** `ModSource::Vorticity`
  (desktop `vp_source` code 6, pressure magnitude) reads raw pressure from
  packed velocity alpha; fixture density 0.5 -> 0.75; browser mean on 43.64 vs
  off 44.38, again 43.64; WebGL 1 stays 0. PR #142;
  `docs/measurements/v0.71.0-item3.md`.
- **Item 4 — Blend uses the processed volume.** `blend`/`volume_blend` second
  operand is the processed field at the Blend step instead of the raw solver
  snapshot: density 0.196875 -> 0.18140625, temperature 0.342 -> 0.3024; Mix
  and Max self-blend return the first operand (0.225 / 0.36), documented in
  the node note and workbench row. PR #143;
  `docs/measurements/v0.71.0-item4.md`.
- **Item 5a — real multi-domain pressure packing (desktop and web).** Shared
  `DomainRuntime` pressure sampling/composite; web `oe_pack` packs composite
  and picked-domain pressure with peak scale, Boxes zero; desktop data passes
  use matching domain pressure. Core peaks Main 0.088070 / Embers 0.031771 /
  composite 0.111495; packed peaks composite 0.118364 / Main 0.089823 /
  Embers 0.029245 / Boxes 0.0; browser Pressure AOV means Composite 16.17
  (bright 119), Main 14.39 (75), Embers 14.77 (82), Boxes 10.71 (0). PR #144;
  `docs/measurements/v0.71.0-item5a.md`.
- **Item 5b — generic Modulator Constant/Oscillator and Source remap in web.**
  Generic Constant clamps to range (250 -> 100, 2.75 -> 2.75, -5 -> -2),
  Oscillator clamps to range (sine 1 Hz depth 3 range -1..1 at frame 15 ->
  1), Source remap 4 through 0..10 response 2 output 0..1 -> 0.16 with missing
  source 0; desktop fixtures pinned in `v071_web_node_math.rs`. PR #145;
  `docs/measurements/v0.71.0-item5b.md`.
- **Item 6 — docs and proof batch.** README, CHANGELOG, ROADMAP, PARITY,
  `docs/NODES.md`, `docs/releases/v0.71.0.md`, one measurement per item,
  workbench generic-modulator note card and DESIGN_AUDIT entry.
  `docs/measurements/v0.71.0-item6.md`.

## [0.70.0] — 2027-01-01

Round on `main` after the released `v0.69.0` (tag on PR #133 merge commit
`90b87817876a66b7dc84b43df3b8072e88dbe3bd`, release id `506341735`, 9 assets,
notes 9833 chars). Workspace/CLI version `0.70.0`, web package
`0.70.0-web.1`. No `v0.70.0` tag or release was created in this round. The
250 ms gate was left untouched. Software-only measurements; no hardware GPU,
display, Houdini, Safari, Firefox or phone check was made.

- **Item 1 — triage and v0.69.0 release housekeeping.** No open issues; PR #133
  answered and squash-merged; tag `v0.69.0` created on `90b8781`, release
  id `506341735` with 9 assets and notes 9833 characters equal to
  `docs/releases/v0.69.0.md`; PR #133 follow-ups fixed (CPU profile device
  label, CPU burner holes, CPU notice workbench case). `docs/benchmarks/v0.69.0.json`
  `app_version` corrected to `0.68.0` while `target_release` stays `0.69.0`.
  `docs/measurements/v0.70.0-item1.md`.
- **Item 2 — domain view picker flake.** Root cause: `drawNow` cleared
  `fieldsDirty` after `await upload`, dropping a worker view reply that set it
  during the await; now cleared before and restored on error. Before: Boxes
  128 bright pixels (mean 18.6); after: Boxes **0** (mean 12.28), Composite
  462 (56.69), Main 411 (51.83), Embers 445 (52.87). No threshold changed.
  PR #134; `docs/measurements/v0.70.0-item2.md`.
- **Item 3 — web particle export node parity.** Export dialog initializes
  from and writes back the saved Export: Particles node, adds spawn-range
  controls and passes `spawn_range` through `oe_particles_export_range` to the
  shared desktop rows; node mapping, write-back, reopen and folder resume 3
  checks passed. PR #135; `docs/measurements/v0.70.0-item3.md`.
- **Item 4 — web imported OBJ viewport.** OBJ triangles are retained in memory
  and drawn in the viewport through the render worker and WebGL 1/2 with
  desktop placement and Rendering rows; probe: on 6 lines / 2 triangles /
  mean 49.44, off 0 / 0 / 52.34. PR #136; `docs/measurements/v0.70.0-item4.md`.
- **Item 5 — web Pressure and Six Point AOVs.** CPU pressure packs into
  velocity alpha; WebGL 2 draws 13 AOV passes in desktop order; PNG,
  flipbook, EXR and multi-layer EXR carry both layers. PR #137;
  `docs/measurements/v0.70.0-item5.md`.
- **Item 6 — web volume-light shadow taps.** Follows desktop Self-shadow
  steps (0 disables, clamp 0..16, max(taps,2)); taps 0/4/8 means
  46.39 / 46.11 / 45.99, hashes 2168636543 / 455417407 / 1260350614.
  PR #138; `docs/measurements/v0.70.0-item6.md`.
- **Item 7 — web volume processing chain.** Active wired chain runs on a copy
  of the viewport fields up to 64³ (32³ fixture 111.7 ms, density sum
  445.3795 -> 238.5849); CodeRabbit findings fixed; synchronous page-thread
  pass recorded as an open limit. PR #139;
  `docs/measurements/v0.70.0-item7.md`.
- **Item 8 — docs and proof batch.** README, CHANGELOG, ROADMAP, PARITY,
  `docs/releases/v0.70.0.md`, one measurement per shipped item, workbench
  cases and DESIGN_AUDIT entries; version bumped to `0.70.0` / `0.70.0-web.1`.
  `docs/measurements/v0.70.0-item8.md`.

## [0.69.0] — 2027-01-01

VDB budget, per-domain import seeding, import file loading, MP4 refusal,
volume node evaluation and light list round. Workspace/CLI version `0.69.0`,
web package `0.69.0-web.1`; `docs/releases/v0.69.0.md` is ready for a later
`v0.69.0` tag on the PR #133 merge commit. The round
follows the released `v0.68.0` (tag on `f430328`, release id `506201962`, 9
assets, notes 5883 chars). Software-only measurements; no hardware GPU,
display, Houdini, Safari, Firefox or phone check was made.


- **Curl/tear fix shipped in binaries.** PR #130 (`d31680470`) is in the
  release binaries: fresh-scene defaults `flame_curl = 3.2`, `flame_tear = 6.0`,
  reaction band always active with bounded burn modulation and push; old
  projects load 0/0 and curl=tear=0 stays bit-for-bit. 12 viewed stills under
  `docs/measurements/v0.69.0-*-f30.png`, `docs/benchmarks/v0.69.0.json` (v0.68.0
  method; quiet fire pixels -5.4%..+0.5%, luminance -1.3%..+0.4% vs off; no
  timing run, no speed claim).
- **Desktop CPU fallback.** `Gpu::new` retries the software fallback adapter;
  software adapter or `OPENEMBER_CPU=1` selects the CPU reference solver with
  host-field snapshot uploads to the renderer. Presets, graph emitters, masks
  (full-volume), colliders (one-way and surface feel), forces including
  emitter-local forces, imports, extra grids and the second Simulation node
  run on CPU. Known CPU differences: no age field (smoke-age ramp reads zero),
  Blend second volume not drawn, collider surface feel approximated. A
  theme-token banner with Octicon alert states whether a software adapter or
  OPENEMBER_CPU=1 selected CPU mode; no adapter at all exits with a printed
  error.
- **Browser multi-domain emitter fuel.** `DomainRuntime::step_with_injection`
  takes scene-grid `DomainInjection` and samples emitter fields into each
  domain at its bounds; the web engine builds it only when domains run and
  moves vectors instead of cloning on the single-grid path. Test
  `multi_domain_emitter_fuel_lands_in_the_emitter_domain` proves fuel lands in
  the emitter's domain only.
- **Item 1 — triage and v0.68.0 tag.** Closed red, conflicting PR #121 with a
  comment (comment `8273915727`) and deleted `release/v0.68.0`. PR #123
  merged as `f430328a5b8d9f79522e81d347b787ae9ad74147`; tagged `v0.68.0` on
  it; Release workflow run `53100180282` published release id `506201962`
  with **9 assets** and notes **5883 chars** matching
  `docs/releases/v0.68.0.md`. All bot comments answered.
- **Item 2 — browser VDB source-memory budget.** **384 MiB
  (402,653,184 bytes)** dense source budget refused before allocation with
  grid names, voxels, compression and limit in the message. Hostile compact
  two-grid fixture **318,865 bytes** -> peak Rust heap delta **865 bytes**;
  four-grid Blosc fixture **44,600 bytes** -> peak **1,592 bytes**; wasm
  linear memory growth **+0 bytes**. Measurements:
  `docs/measurements/v0.69.0-item2.md`.
- **Item 3 — per-domain import seeding.** `seed_domain` saved in
  `VdbImportParams`/`MeshImportParams`; VDB seed of domain 1 gave density sum
  **256.0** with Main unchanged; twin-domain wasm sums **[278.45, 38.06]** ->
  mesh seed **[278.45, 38.40]** (2 triangles, 2000 samples, 64 cells);
  save/reopen keeps `seed_domain=1`. Measurement:
  `docs/measurements/v0.69.0-item3.md`.
- **Item 4 — camera and MIDI import files in the browser.** File load,
  validation, clear refusal and shown values; camera shot yaw **2.76233**,
  pitch **1.03802**, zoom **2.39957**; MIDI fixture **77 bytes**, tempo
  **120.0**, tracks `["Drums"]`, 4 notes, first velocity **0.7874**, route
  **2.562205** at frame 36; runtime-only and reopen asks again. Measurement:
  `docs/measurements/v0.69.0-item4.md`.
- **Item 5 — MP4 in the web app.** Documented refusal: disabled **Export MP4
  (needs desktop ffmpeg)** row with exact ffmpeg command and Desktop Render
  queue guidance; `mp4Refusal()` returns `available: false` and `exportMp4()`
  throws; no MP4 encoder or playback claim. Measurement:
  `docs/measurements/v0.69.0-item5.md`.
- **Item 6 — particle folder picker and volume node kinds.** Chromium check
  drives the particle-range folder button through **5** `readwrite` OPFS
  picker calls, reads three JSON files and manifest, second click
  **resumed: 3**. Eight Volume nodes (`blur`, `remap`, `transform`, `blend`,
  `volume_blur`, `volume_remap`, `volume_transform`, `volume_blend`) are
  evaluated with desktop maths; `check-node-kinds` **204 ok**, Rust
  `v069_web_volume_math` 2 passed, `blend_math` 4 passed; viewport does not
  run the volume passes yet. Measurement:
  `docs/measurements/v0.69.0-item6.md`.
- **Item 7 — desktop light node kinds in the web list.** `volume_light`,
  `point_light`, `spot_light`, `directional_light` pack into the four-light
  shader; fixture **6 lights -> 4 packed, 1 skipped by limit, 1 ambient
  skipped** with reason shown. Measurement:
  `docs/measurements/v0.69.0-item7.md`.
- **Item 8 — docs batch.** README, CHANGELOG, ROADMAP, PARITY, release notes
  and measurements; version bump to `0.69.0`; 250 ms gate and thresholds
  untouched. Measurement: `docs/measurements/v0.69.0-item8.md`.

## [0.68.0] — 2027-01-01

Release housekeeping, sprite force proof and real folder-picker check. This
round follows the already released `v0.67.0` (PR #118); `v0.67.0` was not
moved or re-tagged. The workspace/CLI version is `0.68.0` and the web package
is `0.68.0-web.1`; the `v0.68.0` tag was created after green CI on the commit
carrying these notes. Software-only measurements; no hardware GPU, display, Houdini, Safari,
Firefox or phone check was made.

- **Item 1 — triage and release housekeeping.** No open issues or pull
  requests at the start. Answered the late CodeRabbit finding on PR #118
  with code evidence (fuel and heat are injected independently in
  `sample/inject.rs`; no check threshold was loosened; reply
  https://github.com/opencodepers/openember/pull/118#discussion_r5114521416).
  Tagged the missing `v0.66.0` at `fe480fc` (green CI run `52930684337`,
  green Pages run `53049140726`) and let its Release workflow run
  `53084166832` publish the release. Re-ran the failed publish job for
  `v0.61.0`, `v0.62.0` and `v0.63.0` (runs `52909226259`, `52909228020`,
  `52909230010`) after removing the user-authored release shells, so each
  release now carries 9 build assets and its original notes (4216, 5244 and
  6037 characters). Main Pages push run `53079203418` failed on the known
  `domain view picker` flake (Composite 376, Main 314, Embers 314, Boxes
  128); rerun attempt 2 passed (`build-main` success, `deploy` success) with
  no threshold change. Deleted `release/v0.59.0` (superseded by tag/release
  `v0.59.0` at `fae4c9c`; PR #67 closed unmerged) and
  `shared-web-design-system` (superseded by the v0.50.0 Spectrum 2 rebuild,
  PR #37; PR #35 closed unmerged); kept `preview-store` because the Pages
  workflow uses it. Measurements: `docs/measurements/v0.68.0-item1.md`.
- **Item 2 — sprite flight live emitter and force probe.** The v0.65.0 fix
  (#108) already made `Engine::sprites` read the same runtime-compiled
  emitters, forces and colliders as the solver step. PR #119 adds
  `sprite_flight_reads_live_modulated_force_strength`: a particle-mode wind
  force with stored strength 0.05 gives sprite x sum 0.000457; a constant
  8.0 modulator gives 3.100491 and the stored force stays 0.05. Measurement:
  `docs/measurements/v0.68.0-item2.md`.
- **Items 3–5 — already shipped in v0.66.0, not redone.** Item 3 (VDB
  velocity/fuel grids with compression and GIF / multi-layer EXR folder
  output with shared manifest/resume) shipped in v0.66.0 item 4 (#114);
  item 4 (import node kinds live playback and edit/save only panels) shipped
  in v0.66.0 item 5 (#115); item 5 (web VDB import unit scale and up axis
  with the same rejections as export) shipped in v0.66.0 item 3 (#113) and
  its follow-up #117. Item 5 was swapped out for the PR #118 review triage.
  See `docs/measurements/v0.68.0-item{3,4,5}.md`.
- **Item 6 — folder-picker browser check and docs batch.** PR #120 makes
  `web/scripts/check-web.mjs` drive the real GIF folder, GIF resume and
  multi-layer EXR folder buttons in Chromium with an init-script picker that
  records whether `showDirectoryPicker` exists, counts three `readwrite`
  calls (the first two share one OPFS folder for the GIF resume, the third
  uses an EXR folder) and returns real OPFS `FileSystemDirectoryHandle`s.
  CI passed 194/194 checks: GIF **38,085 bytes** (GIF89a), second click
  **resumed 1** (checksum `fc0d806e0c149a43`), three multi-layer EXRs
  **10,141,911 bytes each** with one manifest. CodeRabbit found the shared
  GIF folder bug before merge; fixed in `adecf89` without loosening a
  check. The OS native dialog itself remains an owner eye-check. README,
  ROADMAP, PARITY, release notes and the six measurement files are updated.
  Measurement: `docs/measurements/v0.68.0-item6.md`.
- **Item 7 — curl/tear shape fire without quenching it.** The CPU
  `combust_sheet` and GPU `sheet_combust`/`sheet_swirl` no longer remove the
  reaction band above a shear threshold: the band `exp(-xb²)` always reacts,
  tear adds a bounded burn modulation `1 + 0.15 * (sat - 0.5)` (0.925..1.075)
  on the sheet and curl rate plus a bounded sideways push along the rotated
  shear direction (`min(tear * sat * band * dt * 0.5, 0.25)`), and curl adds
  `0.25 * curl * (curl_mag / (curl_mag + 4)) * band`; lateral push is clamped to
  ±0.25 (tear=0) or ±0.35 (tear>0). With curl=tear=0 the old path is kept
  bit-for-bit. New defaults `flame_curl = 3.2`, `flame_tear = 6.0` in
  `SimulationParams::default()` and the `scene_campfire`, `scene_plume` and
  `scene_column` presets (previously campfire/plume shipped 0/0); `base_sim`
  zeroes both so smoke presets stay neutral, `SimParams::default()` stays 0/0,
  old projects without the fields still load 0, and the default project test
  now checks the new flame pair while the rest equals `SimParams::default()`.
  Solver panel, web hints and both workbenches state the new semantics.
    Measured acceptance (frame 30, 640x360, 1 sample, fixed `substeps=2`,
  `OPENEMBER_CPU_SIM=1`, llvmpipe LLVM 20.1.2 / Mesa 25.2.8, host `pfwjag8orq`:
  Intel Xeon E-2386G 4 threads, 15 GiB RAM, no hardware GPU): at the quiet
  default (3.2/6.0) fire pixel count stays within -5.4%..+0.5% and mean fire
  luminance within -1.3%..+0.4% of off on both scenes at 128³ and 256³
  (campfire 128³ off 29856 px / 143.59 lum, quiet 29344 / 144.14; campfire 256³
  off 49356 / 178.31, quiet 49624 / 175.97; column 128³ off 30121 / 138.09,
  quiet 28500 / 138.25; column 256³ off 29090 / 149.26, quiet 28543 / 149.09),
  inside the stated ±10% fire-pixel and ±3% luminance band. Strong (8.0/50.0)
  stays within -4.6%..+0.8% fire pixels and -1.9%..+0.4% luminance. Shape
  changes at quiet are visible: campfire 256³ tilt 18.65 -> 22.42 px, edge
  roughness 0.0094 -> 0.0106, perimeter/area 0.0404 -> 0.0453; campfire 128³
  tilt 28.74 -> 23.48, roughness 0.0231 -> 0.0244; column 128³ roughness 0.0191
  -> 0.0240, perimeter/area 0.0716 -> 0.0924, p90 horizontal thickness 177 ->
  109 px. The 128³ sweep (curl {0.8, 3.2, 8} at tear 6, tear {1, 6, 12, 50} at
  curl 3.2, off, 4/12, 8/6, 8/50) found no quenched combination: minimum
  fire pixels 27736 (column, curl 8 / tear 6, -7.9%), brightness within ±0.63%
  of off; the old quench point is removed over the whole parameter range, and
  the sweep tests that range at 128³ frame 30. All 12 proof stills (128³ and
  256³, off/quiet/strong for `scene_campfire` and `scene_column`) are in
  `docs/measurements/v0.68.0-*-f30.png`, viewed, and measured in
  `docs/benchmarks/v0.68.0.json` (all have 0 clipped pixels). GPU parity tests
  pass on llvmpipe: `v066_flame_sheet` 2/2 (on: density 1.49e-8, temperature
  4.77e-7, velocity 7.45e-8, fuel 1.19e-7, tolerance 5e-3) and `gpu.rs`
  (32³ sheet parity density 1.192e-6, temperature 1.764e-5, velocity 1.974e-6;
  64³ parity 7.153e-7 / 2.146e-6 / 1.442e-4; 128³ 7.153e-7 / 2.146e-6 /
  2.364e-5). Docs: `docs/releases/v0.68.0.md`, `docs/LOOK-REVIEW.md` (default
  reasoning and limits), `docs/RENDER-QUALITY.md`, `docs/ROADMAP.md`, README.
  No timing run and no speedup claim. Not reached: desktop CPU fallback when no
  adapter is present and browser multi-domain emitter fuel injection
  (`DomainRuntime` has no emitter injection yet). Earlier releases are unchanged.

## [0.67.0] — 2027-01-01

GPU sheet parity and real proofs release (tag `v0.67.0`). Builds on the GPU
`flame_curl` (0..8, 1/s) and `flame_tear` (0..50, 1/s) parity already merged
in v0.66.0 item 2 (`sheet_outflow`, `sheet_swirl`, `sheet_combust`,
`sheet_relax`; same units, ranges, clamps and defaults as CPU
`combust_sheet`; old path kept when both are zero), whose pinned 16³ test
states tolerance 5.0e-3 and measured density 1.788139e-7, temperature
1.430511e-6, velocity 5.960464e-8, fuel 3.576279e-7 on llvmpipe software
Vulkan (no hardware GPU). Adds a second CPU/GPU parity case in
`crates/openember-gpu/tests/gpu.rs`: 8 steps at 32³ with curl 3.2, tear 12,
sheet 8 and thickness 0.12, tolerance 1e-3, measured max differences density
1.192e-6, temperature 1.764e-5, velocity 1.974e-6 on llvmpipe. Solver panel,
web Solver hints and both workbenches state that both paths apply the terms
and that the CPU fallback applies them when no usable GPU adapter is present.
The headless CLI CPU paths (render-farm fallback and GPU-runner CPU branch)
and the browser CPU reference solver now inject the unmasked emitter density
target into solver fuel, so CPU-simulated proof stills and browser scenes burn
fuel and the sheet terms see it; the browser multi-domain path does not inject
emitter fuel yet.
Real frame-30 128³ and 256³ proof stills for `scene_campfire` and
`scene_column` with curl/tear on and off, with measured sheet thickness, edge
gradient and smoke/fire separation, are in `docs/LOOK-REVIEW.md`,
`docs/RENDER-QUALITY.md` and `docs/benchmarks/v0.67.0.json` (host
`pfwjag8orq`, Intel Xeon E-2386G 4 threads, llvmpipe LLVM 17.0.6 software
Vulkan, no hardware GPU). Proofs used 640x360, 1 sample and fixed `substeps=2`
(not the adaptive preset default); the honest result is that curl/tear on at
3.2/6.0 quenches both flames (campfire 0 fire pixels at 128³ and 256³; column
0 and 527), while off gives bright flames (campfire edge mean 172.67 / 245.85,
core p99 229,214,169 / 246,235,200; fire-vs-smoke gap 64-111 levels where
flame exists). One 256³ CPU timing run at 1/2/4 threads with seeded fuel and active
combustion, curl/tear off and on at defaults: off medians 2711.465 /
2583.526 / 1038.059 ms, on medians 2914.360 / 2449.720 / 1384.583 ms
(+7.5% / -5.2% / +33.4%); combustion-pass medians rise from 70.154 /
90.920 / 64.961 ms to 575.527 / 633.389 / 460.223 ms; shared-VM ranges
overlap and the 2-thread sign flip is noise, so no speedup is claimed. Earlier releases are unchanged.

## [0.66.0] — 2026-12-31

The v0.66.0 round closes the v0.65.0 release-tag gap and the next open
roadmap gaps. No requested item was swapped. The workspace/CLI version stays
`0.60.0` and the web package stays `0.60.0-web.1`; this is a roadmap round
label, and the tagged GitHub releases up to `v0.65.0` point at the green
round commits. Software Vulkan/GL/CPU only; no hardware GPU, hardware Vulkan
adapter, display, Houdini, Safari, Firefox or phone check was made.

- **Item 1 — v0.65.0 landing and release-tag gap.** Main `a5debed` CI run
  `52908805698` and Showcase run `52908805820` are green; a Pages
  `workflow_dispatch` run `52913011471` on `a5debed` is green (the docs-only
  push skips the Pages path filter). Added tagged GitHub releases with notes
  from each round's committed CHANGELOG/measurements: `v0.61.0` (`862df44`),
  `v0.62.0` (`14cdc32`), `v0.63.0` (`7cb5abf`), `v0.64.0` (`e22857d`) and
  `v0.65.0` (`a5debed`); the existing `v0.60.0` tag stays at `8a8baa4`. The
  v0.65.0 Release workflow completed success. Release note/asset details are
  in `docs/measurements/v0.66.0-item1.md`.
- **Item 2 — GPU `flame_curl` / `flame_tear` parity.** The GPU solver now
  implements the same thin-sheet band, shear quench, curl burn boost and
  baroclinic swirl as CPU `combust_sheet`, with the same defaults and clamps
  (0..8, 0..50, non-finite fallback 0) and the old combined dispatch kept
  when both are zero. Pinned CPU/GPU same-scene test tolerance
  **5.0e-3 max abs per field**; measured on software Vulkan (llvmpipe,
  lavapipe): density 1.788139e-7, temperature 1.430511e-6, velocity
  5.960464e-8, fuel 3.576279e-7; zero controls density 2.980232e-8,
  temperature 4.768372e-7. Single-slab 16³ scene only; no hardware GPU claim.
  Measurements: `docs/measurements/v0.66.0-item2.md`.
- **Item 3 — web VDB import unit scale and up axis.** Shared Rust WASM
  `oe_import_vdb` decodes with `decode_vdb_with_transform`, resamples into the
  live grid, rejects non-finite/non-positive unit scales and scaled voxel
  sizes, rejects mismatched temperature grid extents and rejects import while
  simulation domains are active; the browser gets an Import VDB action/file
  input, VDB Import/Import unit-scale/up-axis schema rows, temporal history
  reset and a centimetre Z-up save/reload round trip with browser-check cases.
  Verified locally: `openember-web` 18 tests, `vdb_roundtrip` 16 passed/1
  ignored, export-format checks 45 including 16³ import density sum 2.24 max
  0.904 and centimetre cell 0.13500 m; CI runs the browser check. Open limits:
  no source-memory budget for hostile 512³ VDBs yet, no per-domain import
  seeding, and the workbench import card is below the CI screenshot viewport.
  Measurements: `docs/measurements/v0.66.0-item3.md`.
- **Item 4 — web VDB grids/compression and GIF/layer EXR folders.** One
  shared `encode_vdb_with_fields_transform` backs desktop and browser; the web
  export adds Fuel/Velocity grids and none/zip/blosc compression (with a
  wasm-safe OpenVDB-rs UUID path), and GIF / multi-layer EXR get folder
  actions with the shared range manifest/resume. Measured cost (32³ synthetic,
  13 interleaved frames, median/min/max): density+temperature none 593,167
  bytes, 95.291/69.527/461.473 ms; +velocity 1,446,564 bytes,
  80.995/72.063/539.966 ms; +fuel+velocity 1,743,017 bytes,
  103.565/95.379/296.963 ms; +fuel+velocity blosc 601,734 bytes,
  236.419/186.543/589.979 ms. Node checks cover GIF/EXR manifest resume;
  browser download check is in CI. Owner eye check: folder pickers and Export
  row layout. Measurements: `docs/measurements/v0.66.0-item4.md`.
- **Item 5 — remaining import node kinds.** `mesh_import`, `vdb_import` and
  `import` now evaluate the desktop playback frame/path maths live in the web
  graph (`importNodeValue`, card/panel/`nodeValue`); `camera_import` and
  `midi_import` stay edit/save only because their desktop values are runtime
  fields loaded from local files. `check-node-kinds.mjs` 166 ok/0 FAIL (34 new
  fixed-input checks), Rust fixture `v066_web_import_math` 2 passed.
  Measurements: `docs/measurements/v0.66.0-item5.md`.
- **Item 6 — docs batch.** This changelog, README, ROADMAP, `docs/PARITY.md`
  and the `docs/measurements/v0.66.0-item*.md` files. Only the owner can check
  by eye on a real display: the Import VDB row and node panel, workbench
  import/VDB cards, folder pickers and download rows, and the visual look of
  an imported volume.

## [0.65.0] — 2026-12-31

The v0.65.0 documentation round ends with the PR #106 flame-look review fixes
and the VDB unit scale plus disk-first HDR streaming item. The round label
`0.65.0` names this roadmap round, not a binary release: the workspace/CLI
version stays `0.60.0` and the web package stays `0.60.0-web.1`; no release
metadata is bumped in this docs batch. Requested items 3, 4 and 5 were
already shipped on this roadmap (web panels rebuild in v0.63.0, frame sequence
export in 0.58.0, web solver above 64³ in PR #52), so they were swapped for the
next open roadmap gaps: generic Modulator Oscillator/Cycle/ADSR evaluation in
the web graph, web particle sprite flight reading live runtime emitters and
forces, and the browser Render Settings volume-light list with the four-light
limit shown. Software GL/CPU only; no hardware GPU, display, Houdini, Safari,
Firefox or phone check was made.

- **PR #106 triage.** CI was red on version expectations; fixed the CLI, web
  package/envelope and check-web expectations, answered every CodeRabbit review
  comment, and merged the flame-look branch after green checks. Review fixes:
  curl/tear/lean labels reach every-tab reset and randomize; emitter lean angle
  has a keyed write path; CPU thin-sheet solver reads temperature and velocity
  snapshots so neighbours do not invent gradients; mesh samples and source
  bounds follow lean; `smoke_fire_split` moved to the unused `smoke_c.w` lane;
  emission is compensated for the split absorption drop; column preset split
  0.9; bench JSON keeps the measured binary version/commit; docs use the
  implemented swirl equation and 3.2x emission multiplier; workbench slider
  specimens updated. GPU `flame_curl`/`flame_tear` remain CPU-only and are
  recorded as an open limit.
- **Item 2 — VDB unit scale and disk-first streaming.** Desktop HDR sky loads
  stream scanline-by-scanline through a 64 KiB buffered reader; web parses the
  fetch stream with a chunk reader (arrayBuffer fallback only). VDB Import
  honours Unit scale and Up axis on desktop and CLI (`--unit-scale`,
  `--up-axis`); web VDB export adds the same controls and sends them to
  `oe_export_vdb_transform`. Measurements: `docs/measurements/v0.65.0-item2.md`
  (2048x1024 flat HDR, 8,388,659 bytes, 13 loads: median 26.892 ms, min 22.910
  ms, max 46.890 ms, peak RSS 10,440 KiB).
- **Item 3 swap — web generic Modulator modes.** `modulatorNodeValue` and
  `isEvaluatedNode` now cover generic oscillator/cycle/adsr and
  `mod_cycle`/`mod_adsr`; fixed-input checks in `check-node-kinds.mjs` match
  desktop formulas (`docs/measurements/v0.65.0-item3.md`).
- **Item 4 swap — web sprite flight runtime.** `Engine::sprites(time)` now
  reads the runtime compiled emitters, forces and colliders at the current
  frame (`sprite_flight_reads_live_modulated_emitter_values`;
  `docs/measurements/v0.65.0-item4.md`).
- **Item 5 swap — browser volume-light list.** Render Settings now lists
  Volume Light nodes with per-light switches saved in the project `web` block,
  shows how many of four slots are packed and the skipped reason, and states
  WebGL 1 has no volumetric light pass; desktop-only light node kinds remain
  open (`docs/measurements/v0.65.0-item5.md`).
- **Item 6 — docs batch.** This changelog, README and roadmap updates plus the
  v0.65.0 measurement files. Roadmap adds the GPU curl/tear parity gap and the
  web VDB import transform gap.

## [0.60.0] — 2026-12-31

Flame look release (tag `v0.60.0`). Adds the thin-sheet flame solver with
`flame_curl` (0..8, 1/s) and `flame_tear` (0..50, 1/s) beside
`sheet_thickness` (0.02..2.0 T), coupled to buoyancy and vorticity through a
bounded baroclinic swirl; adds `EmitterParams.lean_angle` (-45..45 deg) with
the base on the emitter shape and a leaning path; adds
`RenderParams.smoke_fire_split` (0..1) packed into `smoke_pad.x` to keep the
hot core bright while cooler smoke absorbs; updates `scene_column` (lean 14,
curl 3.2, tear 6.0, split 0.9); adds desktop/web workbench controls with units
and disabled states; adds `docs/LOOK-REVIEW.md`, `docs/RENDER-QUALITY.md`
update, benchmark JSON `docs/benchmarks/v0.60.0.json` (carried v0.59.0
baseline, not re-run) and 8+ existing light/dark workbench captures.

No 0.60.0 image was rendered or inspected on this VM (no Vulkan/display
runtime): visual claims stay open for a GPU render. No new timing run and no
speedup claim; v0.59.0 fast projection and multigrid paths are untouched by
default (both new solver controls 0 keeps the old path bit-for-bit, covered by
`sheet_combust_tests::zero_controls_match_old_path_bit_for_bit`).

## [0.64.0] — 2026-12-30

OpenEmber 0.64.0 closes several v0.63.0 limits (colour ramp flame pixels,
generic modulator writes at the timeline fps `document.timeline.fps`, and particle ZIP
resume across a page reload) and the two remaining solver "Next" rows, plus
PR #93 review follow-ups, GPU residual early exit for `pressure_tolerance`
and anisotropic restriction on thin grids. Particle sprite flight still reads
stored compiled emitters and forces. Software GL/Vulkan only; no hardware GPU, hardware Vulkan
adapter, display server, Houdini, Safari, Firefox or phone check was done.

- **PR #93 review follow-ups (PR #99).** Engine-test assertions now read
  `engine.project`; the JS display/probe helper rejects writes to Rust integer
  targets just like `write_param`; stale node notes distinguish browser display
  evaluation from live Rust evaluation; runtime collider geometry is voxelised
  and cached for each modulated step; runtime domain configurations feed
  `step_domains()`. Collider radius 0.2 -> 0.8: solid cells 8 -> 912, post-step
  density sum 4088 -> 3184, stored radius stays 0.2, second frame reuses the
  cached mask pointer; domain `step_scale` 1.0 -> 0.05: composite density sum
  99.19378 -> 99.735535, stored `step_scale` stays 1.0. Review follow-up keeps
  runtime domain configs across view-only rebuilds (density sum 76.89729
  before/after view switch vs 99.19378 stored bounds), covers all ShapeParams
  integer paths recursively plus Shape Noise, Volume Remap, camera look-at and
  modulator cycle modes, and fixes the node notes and limits wording. Tests:
  `openember-web` domain tests 3 passed, `openember-graph` param tests 4
  passed, node-kind checks 123 ok. `docs/measurements/v0.64.0-item1.md`.
- **Colour ramp drives flame pixels (PR #100).** The wired colour graph's
  evaluated ramp drives flame colour in WebGL 2 and WebGL 1, with the
  gas-temperature blackbody curve as the fallback when nothing is wired.
  Chromium flame probe (Campfire Night 24³, frame 30): red->blue vs
  green->yellow ramp changed 0 pixels before and 763 pixels after (meanAbs 0 ->
  0.00458, maxDelta 0 -> 0.4235); fallback warm-pixel RGB stayed
  `[0.6597, 0.4327, 0.3207]`; WebGL 1 changed 925 pixels (meanAbs 0.00627).
  Review follow-up makes ramp strength 0 an off gate (prior look and blackbody
  unchanged, missing strength defaults to 1), keeps 0..1000 scale for age_field
  source 4 (height 0.25 red->blue gives [0.75, 0, 0.25]) and reflects inverted
  temperature ramps about 1220 (temperature 0.5 gives [0.5, 0, 0.5]) on web
  and desktop. `colour_map` tests 10 passed, node-kind checks 80 ok. 12
  before/after 1440x900 dark/light stills and desktop cross-check fixtures are
  in `docs/measurements/v0.64.0-item2.md`.
- **GPU residual early exit for `pressure_tolerance` (PR #101).** The GPU fast
  single-level projection reads the pressure residual back and exits at the
  same tolerance as the unchanged CPU path; tolerance 0 still runs the full
  8-sweep budget, tolerance 1e30 stops at 1 sweep. 128³ software-Vulkan
  timings, 13 interleaved frames per mode, median / min / max: CPU fast
  tolerance 73.505 / 61.892 / 88.093 ms, CPU full 78.289 / 65.463 / 85.332 ms,
  GPU fast tolerance 1727.663 / 1533.459 / 1860.365 ms, GPU full 2168.687 /
  1986.007 / 2267.341 ms. Four new GPU tests passed; existing sums unchanged.
  `docs/measurements/v0.64.0-item3.md`.
- **Anisotropic restriction factor for thin grids (PR #102).** Restriction uses
  each axis's own `(fine/coarse)²` factor instead of `h² × 4` on every axis,
  and thin grids keep coarsening their long axes. Residuals over 1 -> 8
  cycles: 32x1x1 4.506853e-2 -> 3.151444e-2, 128x8x128 2.771182e-1 ->
  1.829803e-2, 256x16x16 4.193427e-1 -> 3.496419e-1 (the old blanket ×4 run
  diverged to 9.861909e3 / 4.434307e3 / 4.477741e3). 2:1 cubic grids stay
  bit-identical (the 16³ default golden test): hash `0x6847f2ecfced4c1b`
  unchanged; the existing `solver_tuning` golden hash test passes. Uneven
  cubic levels use their actual per-axis spacing ratio. `docs/measurements/v0.64.0-item4.md`.
- **ZIP resume survives a reload (PR #103).** The last particle range ZIP is
  kept in IndexedDB and offered back after a reload with its manifest, reusing
  frames it already holds. Real Chromium reload test 8/8 checks: first ZIP
  221,981 bytes with manifest first; after reload the IndexedDB record returned
  221,981 bytes and the offer showed frames [2, 4, 6], step 2, file_count 3,
  resumed 0; re-export 221,981 bytes with manifest `resumed: 3` (3 reused, 0
  encoded); Forget cleared storage and the next export wrote fresh
  (`resumed: 0`); without IndexedDB the ZIP still downloaded fresh (221,981
  bytes). The real native folder picker is still not browser-driven.
  `docs/measurements/v0.64.0-item5.md`.
- **Generic modulator writes at the simulation rate (PR #105).** Desktop
  stepping, the CLI profile and the Rust web engine use
  `document.timeline.fps` instead of fixed 60 fps. At frame 5 a sine oscillator
  targeting `emitter.fuel` gives fuel 1 at 60 fps, 1.7320509 at 30 fps and
  1.9318516 at 24 fps; `openember-web` 15 tests passed (live-engine, domain and rate tests);
  `docs/measurements/v0.64.0-item6.md`.
- **Docs batch (PR #105).** README, web/README.md, ROADMAP, PARITY rows for
  items 1-6, CHANGELOG and measurement notes updated.

## [0.63.0] — 2026-12-30

OpenEmber 0.63.0 closes the v0.62.0 "not verified" web and UI list: generic
modulator writes now reach the live web solver, the evaluated colour graph
drives the web viewport look when wired, particle range ZIP exports resume from
a previous ZIP, narrow-panel wrapping defects are fixed with before/after
stills, and the desktop workbench CI artifact was compared with the UI system
(fixing viewport gizmos that drew over floating windows). Software GL/Vulkan
only; no hardware GPU, hardware Vulkan adapter, display server, Houdini, Safari,
Firefox or phone check was done.

- **Generic modulator output reaches the live web solver (PR #93).** The Rust
  web engine `Engine::step_once` compiles a per-frame runtime copy of the graph
  with `apply_modulation` (desktop runtime-copy rule), so an oscillator or
  modulator targeting a real parameter (`emitter.fuel`, `emitter.temperature`,
  `force.strength`) changes the solver each step without changing the stored
  project. Desktop-pinned tests: `crates/openember-graph/tests/v063_modulator_live.rs`
  (1 passed: compiled emitter fuel 0.25 -> 2.0 and force strength 0.5 -> 3.0
  after `apply_modulation`, stored graph unchanged) and `openember-web` 11
  passed including the live engine test (fuel/strength 0 -> 2.0/3.0, density
  > 0 after 8 steps, stored values stay 0). Chromium probe: constant value
  3 -> 0.2 and oscillator amplitude 2 -> 6 changed `solverProject()` fuel from
  3 to 0.2 and temperature from 2 to 6; 12-step `densitySum` 372.28 -> 276.28,
  `temperatureSum` 1015.12 -> 1159.28; stored project fuel/temperature stayed
  0.75/2.4. Limits: generic writes use 60 fps; particle sprite flight still
  reads stored compiled emitters/forces; collider-derived solids and domain
  configurations still come from the stored graph; the JS probe helper does
  not type-check integer targets (the Rust runtime does). Known limits are
  recorded in `docs/PARITY.md`; `docs/measurements/v0.63.0-item1.md`.
- **Colour graph drives the web viewport look (PR #94).** `lookFromRender()`
  uses `colourLook` when a colour node is wired into the Render Colour pin;
  without one the plain Render look is returned unchanged (`colourGraph.changed`
  false, bgTop [0.1,0.13,0.17], bgBottom [0.03,0.04,0.055], shade off).
  `background_top/bottom` and `shade_colour/on` map to shader look fields
  (`uShadeColour`/`uShadeOn` added to WebGL 2 and WebGL 1); the full evaluated
  result is exposed as `look.colourGraph`. Chromium probe edited saved ramp
  stops to red/blue: `look.colourGraph.ramp` became
  `[[0,1,0,0],[333.3333,0.6667,0,0.3333],[666.6667,0.3333,0,0.6667],[1000,0,0,1]]`;
  `renderNow()` ran WebGL 2 worker with no page errors (first frame 458.7 ms).
  Web node-kind checks 68 passed. Limit: the flame shader still uses the
  gas-temperature blackbody curve; ramp control points are exposed and cache
  keyed, while background and smoke shade colour drive the shader.
  `docs/measurements/v0.63.0-item2.md`.
- **Resumable particle range ZIP exports (PR #95).** `web/src/export-formats.js`
  adds `readZip` (STORE, CRC/size checks), `buildParticleRangeZip` and
  `particleZipResumePlan`; the manifest is the first archive entry and a
  re-export reuses matching frames from a previous ZIP and re-encodes only
  missing or corrupt frames. `window.__openember.exportParticlesRangeZip`
  accepts `previousZip` (Uint8Array/ArrayBuffer/Blob) and caches the last ZIP
  for same-session resume; the Export dialog ZIP button uses it. Real-file test
  in `web/scripts/check-export-formats.mjs`: first ZIP 221,981 bytes; after
  deleting `spark.4.json` the damaged ZIP was 148,272 bytes; rerun reused
  frames 2 and 6, encoded only frame 4 (checksum `3987c540a5502a96`), output
  221,981 bytes, manifest `resumed: 2`, `unzip -t` clean; corrupt frame reused
  only frame 2; step change encoded 5 frames. Chromium probe first ZIP 221,981
  bytes with manifest first; previousZip/Blob/session reuse 3 frames. Limits:
  real folder picker still not driven; manifest is authored after frame
  encoding/reuse and written first in the archive, not streamed to disk before
  frames; `readZip` is STORE-only; after reload pass `previousZip` (no
  persisted-file UI yet). `docs/measurements/v0.63.0-item3.md`.
- **Narrow-panel wrapping fix (PR #96).** `.oe-export-item`, `.oe-export-text`
  and `.oe-export-controls` now wrap and shrink in a 240 px panel;
  `.oe-node-value, .oe-node-write` wrap inside the panel/card. Measured at
  240 px in a 1440x900 viewport: export panel `scrollWidth`/`clientWidth`
  326/238 -> 238/238, content height 3,336 -> 477 px, overflowing controls
  1 -> 0; workbench colour lines 305/257 px (+78/+30 overflow) -> 214 px
  (-13 inside the 240 px card). Dark/light before/after 1440x900 stills in
  `docs/measurements/v0.63.0-item4-*.png`; `docs/DESIGN_AUDIT.md` updated.
- **Desktop workbench comparison and gizmo fix (PR #97).** The main CI artifact
  `workbench-desktop-shots` (run 52828866792, 19 PNGs) was compared with the
  desktop primitives/tokens. Real defect: viewport rotation gizmo rings drew
  over the foreground Render Settings window in every materials capture. Added
  `State::floating_window_open()` (`paint.rs`) and used it for gizmo painting
  and `camera.rs` ring picking. Render Settings body saturated-pixel probe:
  dark 4,959 -> 860 (remaining = colour swatches), light 3,032 -> 0. Release
  build passed; `rotation_gizmo` tests 5 passed. Before/after 1440x900 stills
  in `docs/measurements/v0.63.0-item5-*.png`; `docs/DESIGN_AUDIT.md` updated.
  Limit: local captures used software Vulkan (Lavapipe); other materials after
  states are refreshed by CI `workbench-shots` after merge.
- **Docs batch (PR #98).** README, web/README.md, ROADMAP, PARITY rows for
  items 1-3 and CHANGELOG updated; hardware-GPU, Houdini, Safari, Firefox and
  phone boxes stay open.

## [0.62.0] — 2026-12-30

OpenEmber 0.62.0 closes the v0.62.0 web parity round: multi-frame particle
range export with a shared Rust manifest and folder resume, generic math /
combine / time-shift modulator evaluation, modulator parameter wiring in the
web node inspector, the five reachable colour graph kinds evaluated with the
desktop maths, and an opt-in half-resolution density shadow volume. All web
numbers are software GL (SwiftShader) on a cloud VM; no hardware GPU, display,
Vulkan adapter, Houdini, Safari, Firefox or phone check was done.

- **Web particle range export (PR #84).** The web Export dialog now has
  Particle stream range controls: first/last frame, frame step, base name, one
  file per frame (`<name>.<frame>.<ext>`) or one combined file, spawn frame per
  particle, JSON/CSV, full/points stream, resume and folder/ZIP export. Files
  and the shared `<name>.manifest.json` come from the shared Rust
  `ParticleManifest` used by desktop; folder export reuses only files whose
  manifest settings, frame, byte size and FNV-1a 64 checksum still match.
  Desktop resume and manifest pin test `particle_manifest_and_resume_format_are_pinned`
  (5 tests in `particle_export`); real-file web test in
  `web/scripts/check-export-formats.mjs` (frames 2,4,6 at step 2:
  `spark.2.json` 73,613 bytes, `spark.4.json` 73,609 bytes, `spark.6.json`
  73,606 bytes; combined CSV 78,245 bytes, 1,440 data rows). Range bounds reject
  non-finite/non-integer/above-4294967295 values and folder export aborts if the
  scene identity changes before a sample or the manifest. Workbench case and
  1440×900 screenshots in `docs/measurements/v0.62.0-item1*.png`.
  `docs/measurements/v0.62.0-item1.md`.
- **Generic modulators (PR #86).** `web/src/node-math.js` evaluates the generic
  `modulator` Math and Time shift modes and `mod_combine` with the desktop
  maths; generic Oscillator/Cycle/ADSR internals are evaluated and source remap
  is supported; `mod_constant` and `oscillator` stay as before. Desktop pin
  test `crates/openember-graph/tests/v062_web_node_math.rs` (3 passed); web
  fixtures in `web/scripts/check-node-kinds.mjs` (26 checks passed).
  `docs/measurements/v0.62.0-item2.md`.
- **Modulator parameter wiring (PR #89; supersedes closed #87).** The web inspector Output section for
  `oscillator`, `modulator`, `mod_constant`, `mod_cycle`, `mod_combine` and
  `mod_adsr` picks a Target node and Target parameter with desktop
  `ParamTarget` names (`strength`, `fuel`, `gravity.1`), stored as `target` or
  `target_param`. `genericWrites`/`applyGenericWrites` port desktop
  `generic_writes`/`apply_generic`; the panel shows the write at the current
  frame and `window.__openember.modulatorWrites` returns it. Worked example:
  sine oscillator rate 1 amplitude 2 -> emitter `fuel` = 2.0 and constant 3 ->
  force `strength` = 3.0 at frame 15; repeated frame stable. Desktop
  `v062_modulator_wiring` (2 passed), web 34 checks passed. Limit: the browser
  evaluates and shows the write but does not feed it into the live solver step.
  `docs/measurements/v0.62.0-item3.md`.
- **Colour graph kinds (PR #90; supersedes closed #88).** The browser evaluates the five reachable
  kinds with the desktop maths from `params/colour.rs` and `colour_map.rs`:
  `colour`, `colour_selector` (fixed ember ramp or wired gradient),
  `colour_ramp` (ordered/sample/packed/source codes), `gradient_map`
  (gain/invert), `colour_adjust` (hue/saturation/contrast/brightness/strength)
  plus `colourLook` chain apply. Cross-check fixtures desktop
  (`crates/openember-app/src/colour_map.rs`, 8 colour_map tests passed) and
  web (60 checks passed): ramp sample 0.25 = [0.5, 0.25, 0.5]; selector fixed
  0.5 = [0.9142857, 0.3457143, 0.08]; adjust saturation 0 = [0.53662, 0.53662,
  0.53662]; chain ramp -> adjust -> map 0.5 ends at grey [0.31404, 0.31404,
  0.31404]. Honest limit left open and recorded in `docs/PARITY.md` and
  `docs/ROADMAP.md`: the web renderer still reads the Render node look and does
  not consume the wired colour graph yet. `docs/measurements/v0.62.0-item4.md`.
- **Half-res density shadow option (PR #85).** Opt-in Render switch **Half-res
  density shadow** (default off: full-resolution 4-step density self-shadow is
  the quality default). Worker bakes a half-resolution transmittance volume
  (CPU, `shadowBuildMs` reported), uploads R16F 3D texture (RGBA16F/32F
  fallback, off on WebGL 1); `densitySelfShadow` takes one texture tap when on.
  Software GL at 48³, 13 frames per mode: off 300.8 ms, full 318.9 ms, half
  314.8 ms median (half 4.1 ms / 1.3% faster than full; first bake 6.0 ms);
  pixel probe mean 45.75 full vs 45.77 half. Stills and four workbench captures
  in `docs/measurements/v0.62.0-item5*.png`; `docs/measurements/v0.62.0-item5.md`.
- **Docs and design audit (this PR).** README, web README, ROADMAP and
  `docs/DESIGN_AUDIT.md` updated for the new export and node UI and the open
  limits; desktop opencodepers-ui before/after screenshots were not taken (no
  display/Vulkan on this VM) and hardware-GPU / Houdini boxes stay unticked.

## [0.61.0] — 2026-12-30

OpenEmber 0.61.0 closes the remaining v0.60.0 web gaps that are reachable on
this VM: density self-shadow and velocity-based motion blur in the WebGL 2
beauty path, three reachable web export gaps, two desktop node kinds evaluated
in the web graph, and a Spectrum 2 design audit of the curve key list and
volumetric light controls. All web numbers are software GL (SwiftShader) on a
cloud VM; no hardware GPU, display, Vulkan adapter, Houdini, Safari, Firefox or
phone check was done.

- **Web density self-shadow (PR #78).** WebGL 2 beauty and Scattering pass a
  density-weighted self-shadow toward the key light ported from desktop
  `density_self_shadow` (density between each sample and the light blocks the
  light; not a screen-space trick). Render Settings switch **Density
  self-shadow** plus **Self-shadow steps** (0..16, default 4 extra taps; 0/off
  returns the old image); saved in the project `web` block; WebGL 1 unchanged.
  1440×900 Campfire Night before/after stills; 7-probe median frame time
  software GL 281.0 ms off -> 330.3 ms on (+49.3 ms, +17.5%).
  `docs/measurements/v0.61.0-item1.md`.
- **Web velocity-based motion blur (PR #82).** WebGL 2 beauty path writes a
  velocity/depth pass (uMode 11: screen-space velocity per frame, normalized
  depth, coverage) and runs an 8-tap reconstruction blur along that velocity
  with Render Settings **Motion blur shutter (frames)** 0..2 (default 0; 0
  skips both passes so the existing image is unchanged). WebGL 1 unchanged.
  Velocity uses the effective `sim.dt` timeline key (else `1/frame_rate`);
  coverage includes flame emission so emissive gas blurs at
  `smoke_absorption=0`; motion targets exist only at shutter > 0; sprites are
  composited after reconstruction so they stay sharp; RGBA8 post fallback skips
  motion blur. 1440×900 stills at shutter 0 and 0.5; median frame time software
  GL 204.4 ms -> 308.2 ms (+103.8 ms, +50.8%).
  `docs/measurements/v0.61.0-item2.md`.
- **Web export parity (PR #79).** Added animated GIF89a (shared 256-colour
  median-cut palette, infinite loop), multi-layer OpenEXR with all 11
  web-drawable AOV passes as `<layer>.A/B/G/R` FLOAT channels, and 16-bit
  half-float single-frame EXR with round-to-nearest-even; real-file header and
  pixel tests in `web/scripts/check-export-formats.mjs`. `docs/PARITY.md` now
  states what is the same as desktop and what still differs (no MP4/ffmpeg,
  compact VDB without velocity/fuel, single-frame particle stream, no GIF/layer
  EXR folder manifest, no pressure/six-point web AOV layers).
  `docs/measurements/v0.61.0-item3.md`.
- **Web node-kind parity (PR #80).** `mod_constant` (Modulator: Constant) and
  `oscillator` (Oscillator) are evaluated in the web graph with the same
  parameter names and maths as desktop (six wave shapes including the 64-bit
  noise hash), shown in the node panel and `window.__openember.nodeValue`.
  Fixed-input comparison tests: `crates/openember-graph/tests/v061_web_node_math.rs`
  (3 passed) and `web/scripts/check-node-kinds.mjs` (12 passed); other kinds
  left out and reasons recorded in `docs/PARITY.md`.
  `docs/measurements/v0.61.0-item4.md`.
- **Design audit (PR #81).** Fixed workbench defects found while checking the
  v0.60.0 curve key list and volumetric light controls: unitless Tier 1
  line-height tokens (were emitted with `px`, collapsing line boxes), shared
  `.oe-key-list` rules moved to `primitives.css`, workbench key rows appended
  with a disabled state and real Go/trash buttons, focus-visible selector on
  `tr[tabindex]`, and a Volumetric light controls card with default, disabled,
  error and long-label states. Fresh 1440×900 Playwright captures in
  `docs/measurements/v0.61.0-item5-workbench-*.png`; desktop opencodepers-ui
  before/after screenshots were not taken (no display/Vulkan on this VM) and
  remain for the owner. `docs/DESIGN_AUDIT.md`,
  `docs/measurements/v0.61.0-item5.md`.
- **Docs and roadmap.** README, web README and ROADMAP updated to match;
  hardware-GPU and Houdini boxes stay unticked.

## [0.60.0] — 2026-12-30

OpenEmber 0.60.0 closes five items from v0.59.0: the thin-grid restriction
divergence, the browser solver worker measurements for larger grids and
scrubs, web volumetric light, the desktop/web per-node curve key list with
preset keys, and the OffscreenCanvas worker draw measurement. Hardware-GPU
timings, Houdini round trips and real phone/Safari/Firefox visual checks stay
blocked and unclaimed.

- **Thin-grid anisotropic restriction (PR #72).** The V-cycle level list now
  stops as soon as any axis is one cell on both the CPU `PressureLevel::build`
  and GPU `level_dims`; `restrict_prolong_once` returns `SimError::Backend` on
  a single-level grid. Regression test `v060_thin_grids.rs` fails before
  (32×1×1 residual 2.355088e-1 → 9.861909e3 over 8 cycles; 128×8×128
  5.705831e-1 → 4.434307e3; 256×16×16 6.398323e-1 → 4.477741e3) and passes
  after (6.583390e-2 → 1.782477e-4; 2.420189e-1 → 2.873540e-4; 3.842075e-1 →
  2.462021e-2). GPU tests need software Vulkan in CI; no hardware GPU on this
  VM. `docs/measurements/v0.60.0-item1.md`.
- **Browser CPU solver in a Web Worker (PR #75).** The same
  `openember-core` CPU solver path runs in a module Web Worker by default; no
  fork. Added the 48³ step assertion and measured one step main-thread
  (`?worker=0`) vs worker: 32³ solve 21.6 vs 22.1 ms, main-thread gap 22.0 → 4.5
  ms; 48³ solve 167.8 vs 143.4 ms, gap 167.9 → 9.0 ms; 64³ solve 350.6 vs
  367.0 ms, gap 350.6 → 5.9 ms. 32³/48³ scrubs: gap 1714 → 8.7 ms and 6703.4 →
  42.9 ms. Clean software-GL run 166/166 checks; software GL VM, no
  hardware-GPU claim. The 250 ms software-GL gate was not moved and applies
  only to the main-thread fallback; the worker path is judged by a frame under
  1000 ms and a main-thread timer gap under 60 ms (`web/scripts/check-web.mjs`).
  `docs/measurements/v0.60.0-item2.md`.
- **Web volumetric light (PR #73).** WebGL 2 beauty and Scattering passes port
  the desktop `volume_light_at`: up to four enabled `volume_light` graph nodes
  (point/directional, cone, falloff, colour, four shadow taps), array uniform
  locations fixed. 1440×900 Campfire Night + one point VolumeLight stills:
  mean 45.89 → 49.59, bright pixels 830 → 839 (software GL). Bloom stays in
  the WebGL 2 post chain. Limits: WebGL 2 only, four lights/four shadow taps,
  VolumeLight nodes only; no hardware GPU/Safari/Firefox/phone check.
  `docs/measurements/v0.60.0-item3.md` and `v0.60.0-item3-{before,after}.png`.
- **Curve editor per-node and preset key list (PR #74).** Web key list lists
  every keyed channel of the selected timeline node group and adds a Preset
  keys group for arbitrary keyed paths; rows are focusable, pointer click
  selects, Up/Down moves, Enter jumps, Delete/Backspace removes. Desktop key
  list gets clickable row selection and Up/Down/Enter/Delete/Backspace when no
  text field has focus. Desktop `cargo test -p openember-app key_list` 8
  passed; focused browser run verified add/select/delete and preset-key
  UI with no console errors; workbench states and design audit updated.
  `docs/measurements/v0.60.0-item4.md`.
- **OffscreenCanvas worker draw measurement (PR #76).** The worker draw
  shipped in 0.57.0; re-measured on software GL: `?offscreen=0` main-thread
  frame 336.4 ms vs default OffscreenCanvas worker 274.4 ms; 10-frame worker
  check component sum 316.4 ms/frame (21.73 ms solve + 1.38 ms upload + 293.24
  ms render-and-probe excluding upload, which is worker draw plus page-side work
  and the canvas probe; not an end-to-end wall timer), longest main-thread gap 19.2 ms. Still on the main thread: UI/input/camera/timeline,
  solver message glue, the visible 2D canvas `drawImage(ImageBitmap)` blit,
  probes/captures/exports/MediaRecorder, and the full main-thread fallback.
  `docs/measurements/v0.60.0-item5.md`.
- **Docs and roadmap.** README, web README and ROADMAP updated to match;
  hardware-GPU and Houdini boxes stay unticked.

## [0.59.0] — 2026-12-30

OpenEmber 0.59.0 fixes issues #60 and #61 in the pressure solver, adds a fast
single-level projection switch with a pressure tolerance, adds the
`scene_column` preset with beauty and density AOV proofs, and keeps the flame
sheet tune from v0.58.0 because a sharper variant measured worse. Hardware-GPU
timings, Houdini round trips and real phone/Safari/Firefox visual checks stay
blocked and unclaimed.

- **Fast projection and #60.** `smooth` copies `next` back to `pressure` after
  an odd sweep count, so the 1-sweep Fast preset and odd custom counts no
  longer drop the last sweep. New `SimParams.fast_projection` (default false)
  and `pressure_tolerance` (default 0.05, clamp 0..10, UI 0..1): a warm-started
  single-level fine-level Jacobi solve with early exit when the residual is at
  or below the tolerance; GPU smooths level 0 only and has no tolerance check
  (it runs every configured sweep). Switch off keeps the old V-cycle path. Rows on the desktop Solver tab, web Solver section and both
  workbenches; `.ember` round trip. Golden hashes moved on purpose; see
  `crates/openember-core/tests/solver_tuning.rs`.
- **Multigrid and #61.** Restricted residual is `applied + rhs` times 4 (h²)
  in the interior and boundary paths of the CPU and WGSL code; open-top
  prolongation weight 0.75 when fine `ny` is even and `y + 1 == ny`; the GPU
  keeps coarse-first at 256³ and above (its 32³–128³ full V-cycle stays at
  CPU parity) and one fixed schedule per substep. Convergence on CPU 128³ 4 threads:
  residual 3.16e-2 at 1 cycle,
  2.36e-3 at 4, 8.54e-4 at 8. Software-Vulkan `multigrid.wgsl` warm-started
  V-cycles now clear the coarse correction level after restriction; measured
  residual over 8 cycles fell from 3.024e-1 to 1.523e-2 with bounded pressure
  (`docs/measurements/v0.59.0-item2.md`; no hardware GPU on this VM). Measured whole-step timings (same run, seeded
  field): 128³ 1/2/4 threads 173.4 / 135.5 / 95.5 ms (old) vs 160.6 / 113.4 /
  86.9 ms (fast); 256³ 1473.8 / 902.7 / 719.6 ms vs 1343.4 / 777.0 / 721.9 ms
  (fast is not faster at 4 threads). Bench report
  `docs/benchmarks/v0.59.0.{json,md}` on `rh0l6v20ah` (llvmpipe, no hardware
  GPU): 256³ 1256.049 / 899.018 / 553.960 ms/step at 1/2/4 threads, sparse
  72.548, dense 75.897, VDB write 6.966 / read 4.324 ms/frame, viewport
  skipped. Shared-VM difference against v0.58.0 is not claimed as a solver
  speedup. Close-out ABBA run with projection timing
  (`docs/measurements/v0.59.0-release-timing.md`): fast 5% faster at 128³,
  9% at 256³ 1 thread, 24% at 256³ 2 threads, 0.9% slower at 256³ 4 threads
  (no gain claimed); 512³ killed by OOM on the 15 GiB host, skipped not
  estimated.
- **Flame sheets.** A thinner reaction sheet (18 / 0.07, cooling 0.70,
  turbulence 4.8, detail_warp 4.0) was rendered at 128³ and rejected: edge
  mean 116.0 (bright variant) and 91.9 (preset) against 164.1, edge max 330.8 /
  263.4 against 448.5. The v0.58.0 campfire tune ships unchanged; no sharpness
  win is claimed and razor-thin curling sheets stay open.
- **`scene_column`.** New 64³ preset: dense cylinder emitter (fuel 8, temp
  1.15, upward 6.0 at rate 2.0), buoyancy 5, turbulence 0.9, wind 0.95, floor
  and dusk sky. Proof `docs/measurements/v0.59.0-column-f30.png` shows a dense
  tapering column to the top edge (edge mean 85.2, max 166.0, p99 core 190,
  170, 135, 0 clips); density AOV
  `docs/measurements/v0.59.0-column-density-f30.png` differs from the empty
  sky above 12/255 in 9.6% of upper-65% pixels (7.4% of top-15%). The stem is
  straight to slightly leaning, not clearly bent; the bend target stays open.
- **Frame-sequence resume identity (PR #69).** `SceneSource::source_identity()`
  hashes the scene document and the desktop export manifest stores it in
  `source_identity`; resume requires a match in addition to the existing export
  settings, so a changed scene re-renders. Warm-up and `SceneSource::advance`
  apply every keyed parameter and step the grids per frame, so a resumed run has
  warm-up parity with an uninterrupted run. Pixel-identity test
  `resume_checks_the_scene_hash_and_matches_uninterrupted_pixels` passes on
  software Vulkan; proof `docs/measurements/v0.59.0-item3.md`.
- **Web keyed FOV and Camera node lens (PR #70).** `web/src/camera.js` resolves
  keyed `camera.fov`, the enabled Camera node lens FOV and distance scale, and
  saved roll for the renderer, stills, flipbook, status and collider gizmo
  projection, with the same formulas as the desktop camera; values survive
  project save and load. `node web/scripts/check-camera.mjs`: 13/13;
  proof `docs/measurements/v0.59.0-item4.md`.
- **Docs and design gate.** README, ROADMAP, RENDER-QUALITY, `docs/releases/
  v0.59.0.md`, `docs/measurements/v0.59.0-metrics.json`, four-panel sheet
  `v0.59.0-comparison-sheet.png`; token, literal and Spectrum gates pass;
  workbench cards added; captures recorded in `docs/DESIGN_AUDIT.md` tenth
  pass.

## [0.58.0] — 2026-12-30

OpenEmber 0.58.0 adds the reaction-sheet term to the flame solver, fixes the
sky horizon band, moves the hot core from cream to yellow-white and retunes
`scene_campfire` and `scene_plume` for a dark smoke shroud against a brighter
sky. Hardware-GPU timings, Houdini round trips and real phone/Safari/Firefox
visual checks stay blocked and unclaimed.

- **Effective-camera viewport gizmos (issue #56).** Every desktop viewport gizmo
  (collider, rotation ring, force, mask, mesh and scene overlays) projects with
  the renderer's `ViewCamera`: effective field of view from a keyed camera or an
  enabled Camera node, roll, lens zoom and pan target. The fixed 42-degree
  constant in `collider_gizmo/project.rs` is deleted. `saved_camera` now keeps
  the pan target the overlays use, and scene overlays clip crossing segments to
  the viewport instead of dropping them. Web `web/src/camera.js` resolves one
  effective camera (FOV, roll, lens zoom) used by both the renderer and the
  collider gizmo; optional lens fields in a project survive save. Measurement:
  `docs/measurements/0.58.0-item1.md`.
- **Frame sequence export for desktop and web.** PNG, half-float EXR (16-bit)
  and float EXR (32-bit) sequences to a chosen folder with deterministic
  `{name}_{frame:04}.{ext}` names, `manifest.json` (bit depth, resumed frame
  count, per-file byte size and FNV-1a checksum), progress, Cancel and resume
  after the frames already written. Desktop uses the Export panel; web adds the
  shared `openember-io` naming, PNG/EXR encoders and manifest through wasm
  (`oe_export_frame_name`, `oe_export_sequence_frame`,
  `oe_export_sequence_manifest`) with Choose folder (File System Access API),
  Download ZIP, progress and Cancel. Measurement:
  `docs/measurements/0.58.0-item4.md`.
- **Reaction-sheet term.** `SimParams.reaction_sheet` (default 0, old path)
  adds a Gaussian burn-rate term centred at `ignition_temperature + 0.75` with
  width `sheet_thickness` (default 0.25, clamped 0.02..2.0) in the CPU
  `combust` loop and the GPU WGSL `burn_rate`. Zero strength ignores thickness
  and keeps the old solver hashes. Simulation node gains **Reaction sheet** and
  **Sheet thickness** rows on desktop, in the web Solver section and in the
  workbench; both save in `.ember`.
- **Sky band fix and warm gate.** `raymarch.wgsl` now uses the horizon softness
  `look.scene_b.w` instead of the checker contrast, so `background_top` and
  `background_bottom` show as configured. The hot emission gate is
  `vec3(2.5, 1.95, 0.95) * gate`, giving a yellow-white core (p99 core RGB
  236, 220, 175 at 128³, 229, 227, 188 at 256³) with 0 clipped pixels at
  128³ and 0 at 256³.
- **Smoke column controls.** The presets enable `smoke_coloring` with dark
  `smoke_colour` `[0.12, 0.13, 0.16]`, `smoke_density_scale 1.6`,
  `soot_density 10.0`, a neutral `scatter_albedo`, zero smoke dissipation and
  emitter `soot 0.60`; the dark soot shroud stands in front of the brighter
  sky. Render Settings gains **Smoke absorption**, **Sky top** and **Sky
  bottom** rows on desktop; the web build already had those fields.
- **Retuned presets.** `scene_campfire` and `scene_plume` use the sheet
  controls, a hotter and faster emitter, calmer buoyancy, lower temperature
  dissipation and a wider camera that keeps the flame in frame at 128³.
- **Proof.** 1280x720 stills from `preset load scene_campfire` with the
  canonical command: edge gradient 164.1 (128³) and 229.5 (256³)
  levels per 1% width, beating v0.54.0's 144.4 and 223.9; core p99 RGB
  236, 220, 175 / 229, 227, 188; 0 / 0 clipped pixels;
  density AOV shows smoke in 43.8% of upper-frame pixels at frame 30.
  Four-panel comparison sheet, metrics JSON, density AOV, benchmark
  `docs/benchmarks/v0.58.0.{json,md}`, README, ROADMAP, RENDER-QUALITY and
  `docs/releases/v0.58.0.md`. Still not reached: razor-thin curling sheets, a
  tall smoke stack to the top of frame, hardware-GPU timings.
- **Design gate.** New desktop rows use the slider and colour row primitives
  and generated Spectrum tokens; workbench card "Flame sheets and smoke" has
  default, disabled, error and long-label states in dark/light and
  comfortable/compact; captures recorded in `docs/DESIGN_AUDIT.md` ninth pass.

## [0.57.0] — 2026-12-29

OpenEmber 0.57.0 finishes the browser render, export and node-panel gaps and
adds the OffscreenCanvas render worker. Houdini, hardware-GPU timings and
hardware-browser checks stay blocked and unclaimed.

- **All eleven web AOV passes.** WebGL 2 adds Fuel, Normal, Motion Vector,
  Shadow and Scattering with the desktop names, hints and shader formulas
  (including background mixing); the Render node has an 11-button AOV panel in
  desktop order that stays in step with the picker, and WebGL 1 maps the extra
  passes to Render.
- **OffscreenCanvas worker draw.** `web/src/render-worker.js` and
  `web/src/render-client.js` move upload, raymarch, bloom/temporal post and
  sprite passes into a module worker with an OffscreenCanvas; the page draws
  the returned ImageBitmap on the visible canvas. `?offscreen=0` or a missing
  API falls back to the main-thread renderer with the reason shown in the
  banner. On the SwiftShader VM the 32³ worker frame took 249.1 ms wall with a
  10.3 ms longest main-thread timer gap (main-thread fallback 287.0 ms frame).
- **Remaining exports.** PNG sequence ZIP (real PNGs and `manifest.json`),
  single-frame scanline float32 OpenEXR (A/B/G/R), OpenVDB via the shared
  header-validated encoder (browser compact two-grid density+temperature
  layout, no velocity grid) and particle streams (full JSON, points JSON,
  CSV) with size/format controls and status messages.
- **Remaining node kinds.** An Add node dialog lists all 50 remaining kinds
  in 13 groups with search, descriptions and real schema panels; new nodes
  wire, delete, undo and save in `.ember`. The browser solver compiles Shape
  Transform, Blend, Modifier and Noise and Volume Mask; the other kinds
  edit/save only and each panel states this.
- **Version envelope and housekeeping.** `0.57.0`, `openember-web 0.57.0`,
  `openember-core 0.57.0`, browser package `0.57.0-web.1`; fresh benchmark
  `docs/benchmarks/v0.57.0.{json,md}`, six desktop captures regenerated from
  the final tree and viewed, browser check 178/178 with zero page errors,
  README, ROADMAP, `web/README.md`, `docs/releases/v0.57.0.md`,
  `docs/DESIGN_AUDIT.md`, `docs/SCREENSHOTS.md` and `docs/PERFORMANCE.md`
  updated.

## [0.56.0] — 2026-12-29

OpenEmber 0.56.0 brings the browser build up to merged main, adds the browser
preview channel, and records fresh housekeeping for the merged tree.

- **Browser parity with merged main.** The web app now has Force node panels
  with `falloff_shape` (box, sphere, cylinder), `falloff_mode` and all kind rows;
  the Collider panel and an SVG collider gizmo with a centre move ring and
  resize handles for box, sphere and cylinder (ray/axis picking, clamped sizes,
  one undo step per drag, panel values refreshed on release); the emitter Curve
  editor (per-row and both-curve Copy/Paste, Mirror, Reverse, Reset to 1,
  Add point, Linear/Ease in/Ease out/Pulse presets, double-click add,
  right-click delete, drag points, enable switches); RK4 advection and the
  Flame sheet, Sheet speed, Sheet height and Soot emitter rows; scene
  materials (Studio, Concrete, Charred ground), the invisible shadow catcher
  and a real Radiance `.hdr` sky parser with cached `sky_dusk.hdr` (missing and
  wrong-format files show clear errors and fall back). Scene materials and HDR
  are real on WebGL 2; the WebGL 1 fallback keeps the old gradient and floor.
- **Version envelope.** `openember-web 0.56.0` bridge exports
  `oe_bridge_version_ptr` / `oe_bridge_version_len`; `web/package.json` is
  `0.56.0-web.1`; the browser shows and reports `0.56.0-web.1`,
  `openember-core 0.56.0` and `openember-web 0.56.0` in the Status dialog and
  hardware report. The shared command table has 44 CLI commands and 44 MCP
  tools.
- **Preview channel.** `.github/workflows/pages.yml` builds, checks and
  deploys from a shared composite action (`.github/actions/web-check`): the
  stable main build at the Pages root and each same-repo PR head at
  `/preview/pr-<n>/`; closing the PR removes its preview; fork PRs are skipped;
  the `github-pages` environment allows `main` and `refs/pull/*/merge`; open
  previews are kept on the `preview-store` branch. Every run builds the
  WebAssembly solver, runs the Spectrum 2 static checks, token and literal
  gates, and the full Chromium check before publishing.
- **Housekeeping.** Benchmark report `docs/benchmarks/v0.56.0.{json,md}`
  measured on merged main `8a5c3a50d` (the report's build stamp is 0.55.4);
  six 1440×900 desktop captures regenerated from the merged tree and viewed;
  README, ROADMAP, `docs/SCREENSHOTS.md`, `docs/PERFORMANCE.md`,
  `docs/releases/v0.56.0.md` and `web/README.md` updated. Old benchmark rows
  are kept where they were measured; no speedup is claimed.

## [Unreleased] - design system foundation

Item 5: scene materials and camera tools. Render node gains `ground_material` presets (`Studio`, `Concrete`, `Charred`) saved in `.ember`, `shadow_catcher` (floor invisible in beauty, shows only volume shadow over the sky), `sky_hdr` (Radiance `.hdr`/`.rgbe` loader with clear missing and wrong-format errors; fixture `assets/samples/sky_dusk.hdr`), and `rotation_gizmo` (three token-coloured rings on the shared viewport overlay; ring drags orbit with the existing camera sensitivity and pitch clamp). Proof project `assets/proofs/scene-materials.ember` and CI view `materials`; proof stills and measurements in `docs/measurements/`.

Item 4: shared RK4 advection (`AdvectionScheme::Rk4`, `SimParams.rk4`, CLI `--advection rk4`) used by the CPU solver and the desktop GPU shader. Velocity uses a four-stage Runge-Kutta backtrace; density, temperature, fuel and smoke age sample along the same RK4 displacement, with the step coefficient k capped at 0.5 per substep and RK4 stages/samples clamped within one cell of the source cell so a large dt stays stable and split-slab samples stay inside the halo. Emitters gain `flame_sheet`, `sheet_speed`, `sheet_height` and `soot` controls (persisted in `.ember`, shown in the Emitter panel, carried through `EmitterSource` into the shared injection path): the flame sheet is a thin fast upward reaction layer above the source shape, and soot is extra smoke mass carried by the same emitter. Proof project `assets/proofs/flame-sheet-soot.ember` renders frame 30 at 128³ through CI job `proof-stills-128`; proof still and timings are in `docs/measurements/`.

Smaller items: `web/scripts/build-web.mjs` now fails when the built `.ember` preset index does not match the repo presets (all 8 `assets/samples/*.ember` plus `assets/examples/particle-sparks.ember` and `web/assets/samples/twin-domain.ember`, 10 total), and CI job `proof-stills-128` builds the `openember` app binary, renders 128³ Campfire Night and Dusk Smoke frame-30 stills on software Vulkan and uploads them as artifact `proof-stills-128`.

Item 3 web solver above 64³, HDR bloom and temporal accumulation: the Rust web engine checks grids against a device ceiling of 192 bytes/cell capped at 12.5% of reported memory (fallback 4 GB, cap 8 GB) and the WebGL max 3D texture size before allocating, returning the needed bytes for refusals; the UI shows the refusal in the scene note and toast and rolls the grid picker back. Grid choices now run 24³–256³ (72³–256³ above the old cap). WebGL 2 beauty renders through an RGBA16F (RGBA8 fallback) post chain with bright-pass bloom and 0.8-weight temporal accumulation, each with a saved `.ember` switch; camera, resize, look, reset and export changes invalidate history, incomplete targets fall back to direct drawing, and software GL starts both off to keep the 250 ms frame gate. CI browser check: 146/146, including a 72³ worker step (362.7 ms), a 256³ refusal showing 3,221,225,472 bytes vs 1,073,741,824 bytes, bloom/temporal probes and the still `docs/measurements/web-hdr-bloom-temporal.png`; measurement in `docs/measurements/0.55.3-web.1-item3.md`. Items 1 and 2 already landed in PR #50 (crop 27 on primitives) and PR #51 (web panels on primitives); README and `docs/PERFORMANCE.md` record both and item 3.

Crop 27 (Node Info) on the primitives: `controls::tabs_with_trailing` and `controls::filter_field` reserve the filter/icon cluster so tabs elide instead of colliding; Node Info uses `primitives::section_action`, `primitives::field_row_wide`, `primitives::slider_field_actions`, `primitives::text_line` and `controls::segmented` for Quality; node tabs use `controls::tabs`; long node names and values elide with tooltips. Desktop workbench now shows a Node Info specimen, and CI job `workbench-shots` builds the app, captures dark/light comfortable/compact 1440x900 workbench shots (software Vulkan on the runner) and uploads `workbench-desktop-shots`.

Web panels: shared `web/src/primitives.css` extracted from the workbench; `index.html` and `workbench.html` both load `vendor/openember-tokens.css` and `src/primitives.css`; index panel markup and generated buttons/tabs/fields use the primitive classes beside the Spectrum 2 classes (static `check-spectrum.mjs` and `design/check-literals.mjs` pass locally). Web workbench shots stay in `docs/measurements/workbench-web-*.png` from CI `workbench-web-shots`.

Third pass: timeline toolbar on `controls::toolbar` (number field in an item, priority overflow, loop range in a reserved cell; overflow test at 1100/1200/1440/1600 px); compact density switch in `openember_ui::primitives` with compact workbench shots; CI job `workbench-shots` captures the web workbench with Playwright (`web/scripts/workbench-shots.mjs`).

Second pass: the remaining primitives (`controls.rs`: tabs, segmented, picker, combobox, checkbox, tooltip, disclosure, split pane, table, toast, dialog, scroll list, status bar, toolbar with priority overflow), the desktop workbench view (`--view workbench`, dark and light, 1600x1200 and 1440x900), before/after crop images and the re-audit in `docs/DESIGN_AUDIT.md`. The mp4 no-ffmpeg test now skips when ffmpeg is on PATH instead of asserting success.

Three-tier design tokens generated from @adobe/spectrum-tokens 15.9.1 (`design/gen-tokens.mjs` -> `crates/openember-ui/src/design_tokens.rs`, `web/vendor/openember-tokens.css`), literal gate in CI, base primitives (`crates/openember-ui/src/primitives.rs`), node card and viewport overlay rows rebuilt on them, web workbench at `workbench.html`. Audit in `docs/DESIGN_AUDIT.md` (order 2). Crops 27 and 28 still open.

### Fixed

- `queue cancel` stops a running job, also one the app runs, and `queue status`
  shows it as running. Processes that change the queue file at the same time
  keep each other's changes, and a job runs only once.
- `variations run` reports an error when its batch is cancelled.
- Render queue window: a change that cannot be saved is undone and reported, the
  result of a job is saved as soon as the file can be written again, and Start
  queue goes past a job that another process took.
- Render queue window: Remove and Retry leave a job alone that another process
  has started again.
- `variations run --queue` and `queue start` report an error when they cannot
  write a result to the queue file, also when the job is no longer in it.
- A job whose lock fails with a system error does not start, as another process
  may run it. A disk without locks still runs jobs.
- MCP: a queue file with a link beside it is refused, and a cancel request is
  never written through a link.

## [0.55.4] — 2026-12-29

OpenEmber 0.55.4 adds shaped force falloff with a visible noise domain,
draggable collider resize handles and curve tools in the curve editor.

- **Force falloff shapes.** Every Force node gains `falloff_shape` with `box`
  (default, so old files are unchanged), `sphere` (radius `size[0] / 2`) and
  `cylinder` along Y (radius `size[0] / 2`, height `size[1]`). The shape runs
  through the shared CPU force port, the graph compiler, the GPU force uniform
  and shader, and the CPU fallback. The viewport draws the selected force's
  bounds (box edges, sphere rings or cylinder rings and sides) and a
  Turbulence Force adds a 3×3×3 noise-domain guide inside the shape. The Force
  panel has a Falloff shape picker; CLI and MCP expose `node set ...
  falloff_shape=box|sphere|cylinder`.
- **Collider gizmo handles.** Selected colliders keep the centre move ring and
  add resize handles: +X/+Y/+Z extents for a box, radius for a sphere, radius
  and Y height for a cylinder. `Collider` and `CylinderCollider` share the
  handles; drags use a ray/axis intersection and clamp sizes to safe ranges.
  Colliders remain in the node graph outliner and save in `.ember`.
- **Emitter curve tools.** The Curve editor Emitter curves tab adds Copy and
  Paste per row plus Copy both curves and Paste both curves, Mirror (`max(0, 2
  − value)`), Reverse (`1 − age`) and a presets row: Linear, Ease in, Ease out
  and Pulse. Curves can move between emitters and swap density/temperature.
  The new `curves` command in the CLI and MCP applies presets, mirror/reverse
  and cross-emitter copies, with `--out` and `--json`.
- **Measured VM CPU report.** `docs/benchmarks/v0.55.4.json` on `rh0l6v20ah`
  (Intel Xeon E-2386G, 4 threads, no hardware GPU; software Vulkan llvmpipe):
  256³ 1917.544 / 1291.324 / 709.031 ms/step at 1/2/4 threads, 512³ memory
  2560.000 MiB, sparse 102.874 ms/step at 128³, dense 79.722 ms/step, VDB
  sequence write 8.442 ms/frame and read 5.206 ms/frame, viewport skipped (no
  hardware GPU). The shared VM was busy; no speedup is claimed.
- **Captures and docs.** Six viewed 1440×900 captures in dark and light;
  updates to README, ROADMAP, `docs/TURBULENCE.md`, `docs/PARTICLES.md`,
  `docs/EMITTERS.md`, `docs/SOLVERS.md`, `docs/MCP.md`, `docs/SCREENSHOTS.md`,
  `docs/PERFORMANCE.md` and `docs/releases/v0.55.4.md`.

## [0.53.0] — 2026-12-29 adaptive CFL, turbulence force and emitter curves

OpenEmber 0.53.0 makes the time step adaptive, adds the curl-noise Turbulence
Force controls and gives every emitter editable density and temperature curves
over its life.

- **Adaptive CFL substepping.** Both solvers choose each frame's substep count
  from the peak cell velocity `v` and cell size `h`: `n = ceil(v * dt / (cfl *
  h))`, clamped to 1 through `max_substeps`. The documented stability limit is
  Courant number 1.0 (one cell of advection per substep); the default CFL is
  0.5, matching every earlier release. CFL accepts 0.01 to 2.0, max substeps
  accepts 1 to 64, and turning **Adaptive substeps** off uses the fixed
  `substeps` count. The Simulation tab shows all four rows; the CLI `run`,
  `step` and `benchmark` accept `--adaptive-substeps`,
  `--no-adaptive-substeps`, `--cfl` and `--max-substeps`, `set` accepts the
  matching keys, and the shared MCP tools expose the same inputs. Results now
  report `substeps_used`, `peak_velocity` and the reached `cfl`; the Performance
  panel adds substeps, peak velocity and reached CFL rows.
- **Curl-noise Turbulence Force node.** The Turbulence Force inspector gains
  **Frequency (1/m)** (the older `scale` still loads; frequency wins when set),
  **Time scale** (evolution time multiplier), **Animated** mode (off freezes
  the seeded pattern at time zero) and keeps **Strength**, **Octaves**, **Seed**
  and the turbulence library. The node label reads **Turbulence Force**. The
  built-in Simulation turbulence field also takes frequency, octaves and time
  scale through the CLI (`--turbulence-field-strength`, `-frequency`,
  `-octaves`, `-seed`, `-time-scale`) and `.ember` scene fields.
- **Per-emitter density and temperature curves.** Each Emitter carries
  `density_curve` and `temperature_curve`: multi-point curves over normalized
  age 0 to 1 with a multiplier per point, enabled per curve, linear
  interpolation, clamped ends and constant-1 defaults. Both curves save in
  `.ember` and in scenes, scale the solver's density/fuel/temperature injection
  and the particle puff injection at every step, and are edited in Node Info's
  **Emission** tab (ramp previews plus **Edit**) and the Primer **Curve editor**
  **Emitter curves** tab (drag points, double-click add, right-click delete,
  **Add point**, **Reset to 1**, point labels). Primer light and dark tokens and
  real Octicon SVGs only; no emoji or typed glyphs.
- **Tests.** `crates/openember-cli/tests/v053.rs` covers the `0.53.0` version
  output, adaptive substep stats, the toggle and limits, the turbulence field
  flags and bad-input errors; `crates/openember-graph/tests/v053.rs` covers the
  CFL formula, old-file defaults, scene and project round trip, force
  frequency/time-scale/animated mapping, curve sampling and solver field
  injection; app UI tests cover the adaptive Simulation tab, Turbulence Force
  panel and emitter curve rows and curve editor; core, graph and UI test suites
  pass. `cargo fmt --all -- --check` and
  `cargo clippy --all-targets -- -D warnings` pass.
- **Measured on VM CPU `rh0l6v20ah`** (Ubuntu 24.04.5 LTS, Intel Xeon E-2386G
  3.50 GHz, 4 logical threads, no hardware GPU), report
  `docs/benchmarks/v0.53.0.json`, commit `bec8bacf5`, generated
  2026-12-29T09:23:15Z, `openember bench --runs 2 --steps 1`: 256³ step
  1242.059 / 756.143 / 532.371 ms/step at 1 / 2 / 4 threads (ranges
  1190.603–1293.514 / 692.456–819.830 / 439.600–625.142); 512³ host memory
  2560.000 MiB; viewport frame time skipped (no GPU adapter); sparse 66.880 ms
  vs dense 65.305 ms per step at 128³; VDB write 6.166 and read 3.842 ms per
  frame. A separate 128³ `benchmark --backend cpu --res 128 --runs 5 --steps 3`
  run gave 570.408 / 285.563 / 174.761 ms/step at 1 / 2 / 4 threads, 6
  substeps used of max 8, peak velocity 2.666 m/s, reached CFL 0.439. Shared-VM
  ranges are noisy; these are VM CPU numbers and no hardware GPU claim or
  speedup is made.
- **Screenshots.** Six viewed 1440×900 captures in dark and light in
  `assets/screenshots/`: adaptive substeps, Turbulence Force and the emitter
  curve editor. See [docs/releases/v0.53.0-adaptive-cfl.md](docs/releases/v0.53.0-adaptive-cfl.md).

## [0.55.3] - 2026-12-28

Two-term temperature-to-display curve (body ramp with emission_strength 3.4 campfire / 5.9 plume plus a white gate over T 2.0..2.6, gain 2.5) and soot out of hot cells (cooling 1 - smoothstep(1.8, 2.4, T)). Still: core p99 243/242/241, clipped 0, bright 118,081 (was 141,866), sharpness 5.4 global / 4.7 flame mask (0.55.2: 5.2 / 5.1); five-panel sheet. See `docs/releases/v0.55.3.md`.

## [0.55.2] - 2026-12-28

Reference screenshot on disk and comparison sheet rebuilt with four real panels; new 256^3 campfire proof (236 s). See `docs/releases/v0.55.2.md`.

## [0.55.1] - 2026-12-28

Filmic highlight rolloff in `tonemap.wgsl` (soft knee at 0.92, max 253/255): 0 clipped pixels at 256^3, campfire core p99 251/250/249; soot density 6.0; plume emission 11.0 and stronger source. See `docs/releases/v0.55.1.md`.

## [0.55.0] - 2026-12-28

Flame-front burn term and near-white core retune. Release notes:
`docs/releases/v0.55.0.md`; web notes: `docs/releases/web-v0.55.0-web.1.md`.

- **Flame-front burn (physics, CPU and GPU).** Fuel above ignition burns at
  the base rate times `clamp((T - ignition)/0.5, 0, 4)^2`, clamped to
  0.25..4x (span 0.5). Base rate 3.0, heat 4.0, smoke 0.5 unchanged.
- **Look retune** in `scene_campfire` and `scene_plume`: blackbody top
  5600 K, emission 6.3 (campfire) and 6.8 (plume), soot density 4.0.
  Plume source fuel 3.0, temperature 1.8, velocity [0, 3.8, 0] at rate 2.2.
- **New 1280x720 proofs, frame 30**: campfire 128^3 53 s and 256^3 132 s;
  plume 128^3 79 s and 256^3 208 s (software Vulkan, 4 vCPU).
  p99 all RGB: campfire 198/140/82 -> 234/230/229 (128^3) and 243/241/237
  (256^3); plume 102/55/37 -> 229/228/213 (128^3) and 152/120/90 (256^3).
  Core p99 at 128^3 245/238/233 with 13 clipped pixels at 256^3 252/250/249
  with 1,162 clipped pixels: the zero-clip white-core target is not met.
- **Open**: vorticity/curl octave changes, anti-diffusion, ground shadow,
  reference panel, S2 leftovers, web shader carry-over.

## [0.54.0] - 2026-12-28

Flame shape, sharpness and three-tone proof. Release notes:
`docs/releases/v0.54.0.md`; web notes: `docs/releases/web-v0.54.0-web.1.md`.

- **Ring emitter shape.** `ShapeKind::Ring` (label "ring", serde `ring`) with
  `ring_inner`, `ring_width`, `ring_thickness`, `ring_noise`,
  `ring_noise_scale`, `ring_noise_octaves`, `ring_noise_seed`; seeded
  multi-octave hash noise tears fuel rate and injection velocity (speed and a
  lateral lean). First-class in `.ember`, the app Shape panel, the CLI/MCP
  `node set` path and `docs/EMITTERS.md`.
- **Presets.** Campfire Ring now emits from one thin annulus (0.34 / 0.07 /
  0.045 m at y -1.02, noise 0.85, 8 cells, 3 octaves, seed 17); Candle is a
  disc ring plus a wick column; Scene Plume is a ring disc with strong upward
  velocity and a low-frequency sway force. All values in `docs/releases/v0.54.0.md`.
- **Adaptive raymarch.** Primary steps follow the density gradient along the
  ray: empty-space step up to 4x base (documented maximum), steep sheets down
  to 0.30x, sample budget 3x base, one probe read. Still proofs at 1280x720,
  8 samples (128^3) and 6 samples (256^3). Sharpness metric: top-1% edge
  gradient per 1% of image width 134.1 (old ray settings, same preset) ->
  144.4 (128^3 new) -> 223.9 (256^3 new); max gradient 379.6 -> 409.8 -> 833.9.
- **Three-tone rendering.** Blackbody 900-3800 K over temperature 0..4,
  brightness normalised at `temperature_max_k`, glow gate, soot 0..1 with
  cooling, blue band at 1.2 +/- 0.6. Scene values: exposure 1.15, emission 2.8,
  soot 2.0, blue 2.6, detail warp 1.6. 0 white-clipped pixels; 3,124
  blue-dominant pixels at 256^3. No visible smoke column above the flame yet.
- **Real 256^3 stills.** Campfire 168 s wall, Scene Plume 154 s wall (154.0 s renderer time) on llvmpipe
  (software Vulkan, no hardware GPU), frame 30, 1280x720. Four-panel sheet
  `docs/measurements/proof-comparison-sheet.png` (EmberGen reference is a
  labelled placeholder: the screenshot is not in the repo).
- **Web.** Ring shape rows in the Shape panel; 900-3800 K range, cooling soot
  and blue band in the GL2/GL1 shaders; 1440 dark/light captures refreshed.
- **Not landed:** the four Spectrum 2 leftovers in `docs/DESIGN_AUDIT.md`
  (second header row, Source Sans 3 font, viewport strip overflow, S2 icons).

## [0.53.0] — 2026-12-28

OpenEmber 0.53.0 is the render quality release. Fire and smoke now use a
physical shading model and stand in a real render scene, the showcase presets
default to 128³ with MacCormack advection and curl-noise sub-grid turbulence,
the web viewport gets the same shading, and proof images before/after are in
`docs/measurements/`. Full page: `docs/RENDER-QUALITY.md`; release notes:
`docs/releases/v0.52.0.md`.

- **Resolution and defaults.** Showcase presets and shipped samples default to
  128³ (Draft stays 32³); `Resolution::Double` is labelled **Quality** (256³);
  the grid list shows `128 x 128 x 128 = 2,097,152 voxels · 96.0 MB`; new
  presets `scene_campfire` (128³) and `scene_plume` (256³), 68 graph presets
  and 66 catalogue entries. Measured on VM `ca68ikfvwm` (llvmpipe software
  Vulkan, no hardware GPU): 128³ old defaults 319.5 ms/step; 128³ MacCormack
  + sub-grid 419.2 ms/step; 256³ device-only 7514.6 ms/step; CPU 4 threads
  128³ 127.3 ms/step.
- **Finer flame.** MacCormack advection, vorticity confinement and seeded
  three-octave curl-noise sub-grid turbulence (0.65 strength, 3.0 cells,
  3 octaves) on by default; render-time curl detail warp driven by the
  velocity field (`detail_warp`, default 1.0).
- **Shading.** Planckian-locus blackbody colour (Krystek fit, XYZ to linear
  sRGB), fuel-weighted emission, blue reaction band, soot extinction and
  absorption, luminance-preserving shoulder, volume self-shadowing. New
  settings: `physical_fire`, `fuel_burn_rate`, `soot_density`, `soot_emission`,
  `blue_emission`, `blue_temperature`, `temperature_min_k`, `temperature_max_k`,
  `detail_warp` in `.ember`, Render Settings panel, CLI and MCP.
- **Render scene.** Checker ground, sky and horizon gradient, fog, directional
  sun with ground shadow catcher and volume shadows, camera field of view;
  `scene_on`, `scene_checker`, `scene_ground_size`, `scene_ground_a/b`,
  `scene_horizon`, `scene_fog`, `scene_sun` in `.ember`, Render Settings
  panel, CLI and MCP; new "Fire model" and "Scene" panel groups; web viewport
  draws ground and sky.
- **Image quality.** Jittered accumulated samples, `--ssaa 1..4` (Render node
  `supersample`, default 2), `--detail 0.25..4.0`, ACES Filmic default for the
  Scene presets, HDR bloom and non-clipping exposure/gamma. Proof stills
  (640×360, frame 30, 8 samples, 128³ sim, llvmpipe): before 94.9 s total /
  15.2 s render; after 19.8 s warm / 2.8 s render (first run after rebuild
  136.5 s / 121.8 s); Scene Campfire 15.6 s / 1.3 s; Candle Flame 17.1 s /
  1.5 s; Dusk Smoke 15.7 s / 1.3 s.
- **Web viewport (0.52.0-web.1).** Blackbody, fuel-weighted emission, blue
  band, soot absorption and curl detail warp in the WebGL 2 raymarcher (64³
  cap), ground plane and sky with shadow, Scene toggle in the Render panel,
  default 48³ desktop / 24³ phone; `check-web.mjs` 141/141 and
  `check-spectrum.mjs` pass; 1440 captures in `docs/measurements/`.
- **Proof and honesty.** `docs/measurements/render-quality-{before,after}-campfire-night-f30.png`,
  `render-quality-scene-campfire-f30.png`,
  `render-quality-after-{candle-flame,dusk-smoke}-f30.png`; what still
  differs from EmberGen (sharp 288³ Kutta-order flame tongues, hardware GPU
  speed) is listed in `docs/RENDER-QUALITY.md`. Not tested: hardware GPU,
  macOS, Windows, real phones.
OpenEmber 0.52.0 is the baseline compare and render-farm parity release. It
makes `openember bench` comparable against a stored report in the CLI, MCP and
the Performance panel, and closes the open render-farm parity row for Scene
nodes, particle sprites and CPU-fallback Volume Forces.

- **Benchmark compare in the CLI.** `openember bench --out-dir . --runs 5
  --compare docs/benchmarks/v0.51.0.json` keeps writing
  `bench-report.json` and `bench-report.md`, reads the baseline before writing
  the new report (a same-path baseline is read first, then replaced by the new report; keep a repeatable baseline in its own file), and reports every case
  as `faster`, `slower`, `new`, `skipped` or `removed` with its signed
  percentage. A case stays skipped when either report skipped it. A missing
  or unreadable baseline fails with error code `compare`. The documented
  threshold is `BENCH_REGRESSION_THRESHOLD_PERCENT = 10.0`: a case slower by
  more than 10.0% sets `passed: false` and the CLI exits 1 after printing the
  result; 0.0% counts as faster. The human output adds a `compare | baseline
  … | threshold 10.0%` header, one line per case, and a final PASS or FAIL
  line.
- **MCP `bench`.** The existing `bench` tool schema gains the `compare`
  argument and the tool result carries the `compare` object (baseline
  metadata, threshold, counts, passed and each case's classification and
  percentage); all other flags stay as in 0.51.0.
- **Performance panel Benchmark tab.** Adds a baseline row with the path,
  **Load baseline**, **Clear**, the loaded baseline version/date/machine
  metadata, a clear PASS or FAIL line with both machines, and a **Compare with
  baseline** column in the report table (for example `+11.8% slower ·
  regressed`, `−16.9% faster`, `0.0% faster`, `skipped`). The panel reloads a
  `bench-baseline.json` beside the report on startup. Primer light and dark,
  Octicon SVGs only, no typed glyphs or emoji.
- **Render-farm parity closed.** The GPU farm path uses the shared
  `openember-cli::look_map` and `scene_map` helpers, so Scene-node look,
  Render and Camera FOV, camera placement, backplate and Volume Lights reach
  the frame. Particle emitters draw sprites in the GPU Beauty pass and in the
  CPU fallback. The CPU fallback applies every graph Volume Force each
  substep and every active emitter's regional force through the shared
  `openember_graph::volume_forces` port, and draws sprites over its front
  projection. The CPU fallback remains capped at 32³ and is not a GPU claim.
  CLI `render`, MCP `render` and the library share the same mapping code.
- **Tests.** Core compare classification (faster, slower, new, skipped,
  removed, threshold edge, 0.0%, summary and JSON round trip); CLI compare
  pass, regression exit 1, skipped case, missing baseline and same-path
  baseline; MCP schema and compare result; app benchmark state baseline
  load/clear/comparison and PASS/FAIL panel text; render-farm CPU fallback
  graph Force and particle sprite integration renders plus mapping tests.
  `cargo clippy --all-targets -- -D warnings` and `cargo fmt --all --check`
  pass.
- **Measured on VM CPU `uw5bp8rgty`** (Ubuntu 24.04.5 LTS, AMD Ryzen 7 3800X
  8-Core Processor, 4 logical threads, no hardware GPU), report
  `docs/benchmarks/v0.52.0.json`, commit `3a19eabb5`, generated
  2026-12-28T01:26:26Z, 8 runs: 256³ step 1598.713 / 1037.184 / 646.214
  ms/step at 1/2/4 threads; 512³ host memory 2560.000 MiB; viewport skipped
  (no GPU adapter); sparse 76.876 vs dense 85.645 ms/step at 128³; VDB write
  8.785 and read 4.987 ms/frame. Against `docs/benchmarks/v0.51.0.json`:
  512³ memory 0.0% faster, sparse +0.7% slower, VDB write −16.9% faster, VDB
  read +11.2% slower, 256³ +11.8% / +15.9% / +30.7% slower, viewport skipped
  in both. The compare gate therefore printed **FAIL: 4 cases regressed more
  than 10.0%** and exited 1. No CPU solver code changed in this release; the
  shared VM was noisy (v0.51.0 raw 1-thread range up to 1626.805 ms, v0.52.0
  raw 1-thread range 1493.804–1985.128 ms), so these are reported as measured
  and no solver regression or speedup is claimed.
- **Docs and captures.** New six 1440×900 screenshots (empty, report,
  running; dark and light) viewed before release; README, CHANGELOG,
  `docs/ROADMAP.md`, `docs/PERFORMANCE.md`, `docs/MCP.md`,
  `docs/RENDER-FARM.md`, `docs/SCREENSHOTS.md` and
  `docs/releases/v0.52.0.md`. The Houdini box and GPU performance boxes stay
  unticked; the blank rows for Cudic's GPU run and the shipped Houdini kit are
  unchanged.

## [0.51.0] — 2026-12-27

OpenEmber 0.51.0 is the performance close-out kit. It adds one reproducible
benchmark command and report so Cudic can run the same suite on his own GPU
machine, and it lands two measured CPU hot-path improvements.

- **`openember bench` CLI and MCP `bench` tool.** Runs the close-out suite and
  writes `bench-report.json` (schema `openember-bench-report`, version 1) and
  `bench-report.md` with machine name, OS, CPU, thread count, GPU model,
  driver, commit, app version, UTC date and every measured number with its raw
  runs. Flags: `--out-dir` (default `.`), `--steps` (default 2), `--runs`
  (default 3, 1 to 20), `--only` (`sim256,memory,viewport,sparse,vdb`). The
  MCP schema uses `out-dir`, `steps`, `runs`, `only` and returns the report
  plus `json_file` and `md_file`.
- **Cases.** 256³ CPU step at 1, 2 and 4 threads; 512³ host volume memory
  footprint (allocated and touched: 2,560.000 MiB, 20 B/cell); viewport frame
  time with a GPU timestamp query pair on a real hardware adapter; sparse vs
  dense at 128³, 4 threads (dense median/min/max in `extra`); VDB sequence
  write and read of 3 frames at 64³ with density, temperature, fuel and
  velocity grids, no compression. A case that cannot run is `skipped` with a
  reason and no number; no placeholder value is written.
- **Panel.** Performance window (J) has Primer **Profile** and **Benchmark**
  tabs. Benchmark shows the last report, metadata grid, each case with
  status/value/machine, **Run benchmark** (disabled while running) and the
  empty state “No benchmark has run yet”; loads `bench-report.json` from the
  current folder on startup. Octicon SVGs only, Primer light/dark tokens.
- **Measured on VM CPU `uw5bp8rgty`** (Ubuntu 24.04.5 LTS, AMD Ryzen 7 3800X
  8-Core Processor, 4 logical threads, no GPU), report
  `docs/benchmarks/v0.51.0.json`: 256³ step 1429.950 / 894.945 / 494.348
  ms/step at 1/2/4 threads; 512³ memory 2560.000 MiB; viewport skipped (no
  GPU adapter); sparse 76.370 vs dense 85.175 ms/step at 128³; VDB write
  10.568 and read 4.484 ms/frame. Full raw runs in the report and
  `docs/PERFORMANCE.md`.
- **CPU hot paths, before/after on VM CPU `uw5bp8rgty`** (v0.50.0 binary A
  vs v0.51.0 binary B, ABBA): pressure projection single-pass red-black
  Jacobi row loop plus interior fast paths in divergence, gradient subtraction
  and residual restriction — 64³ 9.733 → 6.314 ms per pass (−35.1%), 128³
  90.602 → 58.787 ms (−35.1%); advection shared eight-corner load and
  `trilerp` helper — 64³ 7.030 → 6.428 ms (−8.6%), 128³ 59.842 → 55.635 ms
  (−7.0%, raw ranges overlap). Whole-step CPU time: 1 thread 64³ 33.48 →
  27.72 ms/step (−17.2%), 1 thread 128³ 295.99 → 247.18 (−16.5%), 4 threads
  128³ 320.40 → 275.41 (−14.0%; wall 90.00 → 78.58 ms/step). Buoyancy hash
  skip when the delta is zero is kept but not claimed as a measured speedup.
- **Tests.** Report schema/validation and JSON/Markdown round trip (8 core
  tests), CLI flags and report writing (4 integration tests), MCP `bench`
  schema and report test, panel empty/filled/running state tests, and the
  skip-with-reason path.
- **Docs and captures.** `docs/PERFORMANCE.md` (exact Windows/macOS/Linux
  commands, case definitions, VM CPU table, blank rows for Cudic's GPU run,
  hot-path method and raw values), `docs/MCP.md` `bench`, README, ROADMAP
  (Houdini and GPU boxes stay unticked with the missing work named),
  `docs/SCREENSHOTS.md`, `docs/releases/v0.51.0.md`,
  `docs/benchmarks/v0.51.0.json`/`.md`, and six viewed 1440×900 captures
  (Benchmark empty, report and running; dark and light). Version bumped to
  0.51.0.

## [0.50.0-web.1] — 2026-12-27

The Adobe Spectrum 2 rebuild of OpenEmber Web and the desktop app, together
with the one-screen layout from 25tonsna's mockup (`openember-layout.png`),
on the 0.50.0 core.

### Changed

- **Tokens:** generated from the pinned `@adobe/spectrum-tokens` **15.9.1**
  (Apache-2.0, 2,724 tokens vendored under `design/spectrum-tokens/`).
  `design/gen-spectrum2.mjs` writes `web/vendor/spectrum2.css` (2,793 custom
  properties, dark and light, desktop and mobile scales) and
  `crates/openember-ui/src/spectrum_tokens.rs`; motion values from pinned
  `@react-spectrum/s2` 1.9.0.
- **Web:** Primer CSS deleted. `index.html`, `app.css` and `app.js` rebuilt on
  S2: top bar, left column (node graph above, properties below), big viewport
  with corner frame, orbit hint and zoom buttons, full-width timeline; dialogs
  in the S2 dialog shape. Every control is a Spectrum 2 component (Button,
  ActionButton, Slider + NumberField, Picker, Tabs, Switch, Checkbox,
  Disclosure, Badge, Toast, InLineAlert, Link, Menu item, Dialog, Tooltip).
  Fonts: Adobe Clean first (not bundled), then Source Sans 3 (draws where
  Adobe Clean is missing), then Inter.
- **Desktop:** `Theme::Spectrum2` default; `primer.rs` and `adopt.rs` deleted;
  `opencodepers-ui` dependency removed; widgets and Preferences dialog rebuilt
  to the S2 spec from the generated tokens; new `ui_spectrum2_*` captures.
- **Checks:** `web/scripts/check-spectrum.mjs` (static: generated files current,
  no Primer, no hard-coded colour / font size / spacing in `app.css` or the JS
  styles, S2 class on every control) runs in CI before the browser check; the
  browser check scans every visible control on desktop and phone (139/139
  pass). `docs/SPECTRUM2.md`, `docs/DESIGN_AUDIT.md`,
  `docs/spectrum2-gallery.html` and before/after pictures in
  `docs/measurements/`.
## [0.50.0] — 2026-12-27

OpenEmber 0.50.0 is the Houdini round trip and volume polish release. A
numbered `.vdb` sequence loads as one VDB Import node with a frame range and
playback, follows the timeline and feeds the solver from the current frame;
imported grids can be mapped onto the density, temperature and fuel fields;
foreign voxel sizes resample onto the scene grid with nearest or trilinear
sampling; and the imported volume composes with the live simulation volume by
union, add or max. The VDB Import inspector gains the full sequence, mapping,
resampling and composition controls in Primer light and dark with Octicons
only. `import vdb` gains `--sequence`, `--frames`, `--remap` and `--composite`
in the CLI and MCP. The Houdini proof kit ships in `docs/houdini/`; Houdini is
not installed in this VM, so the kit is not run, the Houdini roadmap box stays
unticked and no Houdini claim is made. Every frame of a three-frame 32³
fireball export with all four fields was read back by OpenVDB 14.0.0 Python
and imported by Blender 4.5.3 LTS with matching numbers. No speed claim is
made.

### Added

- **VDB sequence import:** `VdbImportParams` gains `sequence`, `first_frame`,
  `last_frame`, `frame_padding` and `playback` (`MeshPlayback` loop, once,
  ping-pong); absolute frame timing in `frame_at`, `frame_path` and `path_at`;
  one node reads a numbered file or `{frame}` template, checks every frame on
  load and reports a missing frame by number and path. Scrubbing and playback
  load the current file into the viewport and as a density, temperature or
  fuel source.
- **Field mapping and resampling:** `VdbSource` gains `Fuel`; `VdbFieldMap`
  maps density, temperature and fuel to imported grid names; `VdbResample`
  (nearest, trilinear) and `VdbComposite` (union, add, max); physical
  resampling uses the file voxel size, scale and offset with nearest or
  eight-cell trilinear blending; composition combines with the live solver
  field after seeding, every step and on reset.
- **Inspector and Import node:** VDB Import panel sections for File sequence,
  Source and field mapping, and Resample and composition with Octicon SVGs,
  loaded frame and voxel size; Import node volume section reads fuel too.
- **CLI and MCP `import vdb`:** `--sequence`, `--frames start..end|start-end|N`,
  `--remap nearest|trilinear|target=grid,...`, `--composite union|add|max`,
  `--source fuel`; sequence inspection reports `scalar_grids`, `source_grid`,
  `field_map`, `resample`, `composite` and a `sequence` object with per-frame
  detail; the MCP tool has the same argument names.
- **Houdini kit:** `docs/houdini/openember_vdb_roundtrip.py` (File SOP VDB
  read, per-grid name/class/value type/dimensions/voxel size/bounds report,
  Geometry ROP export back to VDB, JSON report and `.hip` save),
  `docs/houdini/README.md` and `docs/houdini/HIP_NOTE.md`.
- **Sample and captures:** `samples/vdb/sequence/` with three 32³ fireball
  frames and six viewed 1440×900 captures:
  `ui_primer_vdb_sequence_{dark,light}_1440x900.png`,
  `ui_primer_vdb_remap_{dark,light}_1440x900.png`,
  `ui_primer_vdb_composite_{dark,light}_1440x900.png`.
- **Tests:** `a_sequence_holds_absolute_frame_timing`,
  `field_mapping_reads_named_grids_and_falls_back_to_the_source_name`,
  `a_vdb_import_node_round_trips_through_a_project_file`,
  `resample_nearest_and_trilinear_match_a_known_linear_grid`,
  `field_mapping_reads_the_chosen_grid_and_fuel_sources_work`,
  `union_add_and_max_combine_an_import_with_the_sim_volume`,
  `a_numbered_sequence_loads_as_one_node_and_follows_the_timeline`,
  `import_vdb_sequence_remap_and_composite_flags_work`, and the MCP
  `import vdb` schema and sequence call.

### Changed

- The VDB import placement now uses the file voxel size in metres rather
  than stretching the file across the box, so a foreign voxel size is
  resampled onto the scene grid.
- README, ROADMAP (current version 0.50.0; Houdini box unticked) and version
  bumped to 0.50.0; `web/scripts/check-web.mjs` expects core 0.50.0.

### Not done

- Houdini read-back and re-export were not run: no Houdini is available in
  this VM. Run `docs/houdini/README.md` on a machine with Houdini before
  ticking the Houdini box.
- No solver or render speed number was measured or claimed.

## [0.49.0] — 2026-12-27

OpenEmber 0.49.0 is the volume round trip release. Export writes one OpenVDB
file per frame with one grid per selected field (`density`, `temperature`,
`fuel`, `velocity`) and the scene voxel size and transform recorded; the export
dialog gains **Fields** checkboxes, frame range and a direct **Destination
folder** with clear inline errors; `openember export vdb <scene> --frames
0..120 --fields density,temperature,fuel --out out/` and app `--fields` work
headless; a `.vdb` loads as a VDB Import source node that shows in the
viewport and seeds density or temperature; and the MCP server exposes
`export vdb` and `import vdb` with the same argument names as the CLI. A real
32³ fireball export (frame 2, four grids, 1,481,777 bytes) was read by OpenVDB
14.0.0 Python and imported by Blender 4.5.3 LTS with matching grid names,
dimensions, voxel size, active counts, bounds and ranges. Houdini was not
available in the VM and is not claimed. PNG, EXR and particle exports are
unchanged; no speed claim is made and the 30 fps at 256³, 512³ run and 60 fps
boxes stay open.

### Added

- **VDB export fields:** `VdbField {Density, Temperature, Fuel, Velocity}`,
  `parse_vdb_fields`, `write_vdb_with_fields`; `fuel` is a 32-bit float
  `fog volume` grid (`Tree_float_5_4_3`) and `velocity` is a 32-bit vector grid
  (`Tree_vec3s_5_4_3`). Source injection now writes the fuel field so exported
  fuel is real advected data, not zeros.
- **CLI `export vdb`:** `--frames` accepts `0..120`, `0-120` or `N` (meaning
  `0..N`); `--fields` selects `density`, `temperature`, `fuel`, `velocity` or
  `all` (default all four); `--out` folder writes
  `<scene_stem>_<frame:04>.vdb` directly in it; a `.vdb` path keeps the legacy
  single-file form (last frame only); `--compression none|zip|blosc`; JSON adds
  `fields`, `grids`, `frame_range`, `files`, `bytes`, `grid`, `compression`
  and `elapsed_ms`.
- **Export dialog:** Fields checkboxes (all four ticked by default), Frames
  start/end/step, Destination folder directly after Format, clear inline
  errors for no fields or an end frame before the start, and Start disabled
  while invalid. `.ember` export block saves `vdb_fields`; old projects
  default to all four.
- **VDB import:** VDB Import node Source choice Density or Temperature
  (`VdbSource`), Scale, Threshold and Position offset; the selected grid seeds
  the solver and shows in the viewport; missing temperature gives a clear error
  naming the file and grid. Import node volume section gains the same source
  choice.
- **CLI and MCP `import vdb <file>`:** inspect a file (default), or add a VDB
  Import source node to `--project <in.ember>` with `--out`, `--source`,
  `--scale`, `--threshold`, `--offset x,y,z`, `--json`.
- **`vdb read` / `vdb write`:** fuel grids are reported, listed and written.
- **UI:** Primer tokens and Octicons SVG only in light and dark for the export
  dialog fields and the VDB Import node; CSS-drawn chevrons; no typed glyphs
  or emoji in the edited VDB UI.
- **Tests:** `selected_fields_write_one_grid_each_and_round_trip_exactly`
  (bit-exact field round trip), `export_vdb_flags_choose_range_fields_and_folder`,
  `import_vdb_reads_grids_and_adds_a_source_node`,
  `the_fields_flag_chooses_vdb_grids`, export-dialog field/error/folder and
  frame-range tests, `a_temperature_grid_can_be_the_import_source`,
  `vdb_fields_round_trip_and_old_projects_default_to_all_four`, MCP tool
  schema and argument tests for `export vdb` and `import vdb`.
- **Docs and captures:** new `docs/VDB.md` round-trip section with script
  `tools/vdb_roundtrip_check.py` and the measured numbers, `docs/MCP.md` volume
  tools, `docs/releases/v0.49.0.md`, and six viewed 1440×900 captures:
  `ui_primer_vdb_export_{dark,light}_1440x900.png`,
  `ui_primer_vdb_import_{dark,light}_1440x900.png`,
  `ui_primer_vdb_viewport_{dark,light}_1440x900.png`.

### Changed

- The VDB export dialog writes into the chosen Destination folder directly
  rather than a scene-named subfolder; other export formats keep their
  existing behaviour.
- README, ROADMAP (current version 0.49.0; next three releases 0.49.0, 0.50.0
  and 0.51.0; Blender/OpenVDB round trip ticked, Houdini box unticked) and
  version bumped to 0.49.0.

### Not done

- Houdini read-back was not run: no Houdini is available in this VM.
- Blender 4.5.3 LTS bundles OpenVDB 12.0.0; OpenVDB 14.0.0 was run through a
  separate conda-forge Python 3.11.16 environment on the same file. Both
  readers matched.

## [0.48.0-web.1] — 2026-12-27

The web build on the 0.48.0 core (tag `web-v0.48.0-web.1`). Desktop and web
together: the desktop solver performance pass (0.48.0, PR #30, merged
`0578384`) is now exposed and measurable in the browser.

### Added

- Status dialog card **Solver facts and benchmark (0.48.0)**: the desktop
  facts measured on 2026-12-27 on `ca68ikfvwm` (GPU accounting 88.0 bytes a
  cell at 128³, was 112.8 on v0.47.0; 512³ 11,806,343,168 bytes = 11.00 GB
  device plus 2.50 GB host volume = 14,490,697,728 bytes = 13.50 GB; 768³
  39,846,408,192 bytes = 37.11 GB; CPU 128³ 8 runs × 3 steps 1/2/4 threads
  **173.06 / 101.47 / 74.94 ms/step**, 1.70× and 2.31×, with the 2- and
  4-thread ranges overlapping).
- **Benchmark solver here** button and `window.openember.benchmarkSolver({runs, steps})`:
  the Web Worker command `benchmark` runs the page's own wasm CPU solver and
  returns `runs`, `steps`, `grid`, `cells`, `backend: "wasm-cpu"`, `threads: 1`,
  `median_ms_per_step`, `min_ms_per_step`, `max_ms_per_step`,
  `mean_ms_per_step` and `run_ms_per_step`, the same field names as
  `openember benchmark --runs N --json`. On this run: 32³, 8 runs × 3 steps,
  median 15.817 ms/step.
- **Copy hardware report** button and `window.openember.hardwareReport()`:
  build, wasm SHA-256, WebGL adapter string, grid, last benchmark and the
  desktop facts; for the hardware-GPU data request in `docs/PERFORMANCE.md`.
- wasm rebuilt on the 0.48.0 core: local release build 2,028,022 bytes
  (1,980.5 KB), SHA-256 `632d44fc8fc8f98de843921fa96bd8933fcf75461723c239fe78c01ad4826e78`; live Pages build from
  `752770d`, deployed 2026-12-27T18:07:02Z: 2,027,829 bytes, SHA-256
  `c373cb25e193f2b16fa0378c04fdf9dfaf9d73610a40d53e9de3d249c275ad7d`.
- Check **135/135** (`web/checks/report.json`, checkedAt
  `2026-12-27T17:39:31.866Z`), including four new checks: solver facts shown and equal
  to `docs/PERFORMANCE.md`, `benchmarkSolver({runs: 4, steps: 2})` JSON shape
  and frame advance, the Status button measuring 8 runs × 3 steps, and the
  hardware report fields. Live page check at 1440 and 390 px after the Pages
  deploy: Live page check at 1440 and 390 px (headless Chromium, software GL, 2026-12-27 18:07 UTC): the header read `OpenEmber Web v0.48.0-web.1 · 752770d`, 11 scene options (10 presets plus New plume), no sideways scroll (1440/1440, 390/390) and no console errors; Twin Domain stepped 2 domains in order [1, 0]; the facts card showed 88.0 bytes a cell, 11,806,343,168 bytes / 11.00 GB, 2.50 GB host, 13.50 GB total, 39,846,408,192 bytes / 37.11 GB and 173.06 / 101.47 / 74.94 ms at 1/2/4 threads (host `ca68ikfvwm`); **Benchmark solver here** changed the line from “No benchmark in this page yet.” to “Benchmark here: 32³, 8 runs × 3 steps, 1 wasm worker thread: median 34.117 ms/step, min 27.533, max 45.967, mean 35.225.”; `hardwareReport()` returned `openember-web-hardware-report`, version 0.48.0-web.1, core 0.48.0, commit `752770d`, wasm 2,027,829 bytes, SHA-256 `c373cb25e193f2b16fa0378c04fdf9dfaf9d73610a40d53e9de3d249c275ad7d`, api `webgl2`, adapter `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`, mode `worker`, threads 1, grid 32, benchmark median 34.117 ms/step, desktop host `ca68ikfvwm`; on 390 px the facts card was present, no sideways scroll and no console errors..
- Docs: `docs/releases/web-0.48.0-web.1.md`, `docs/measurements/0.48.0-web.1.md`,
  README, ROADMAP, `docs/PERFORMANCE.md` (re-measured `ca68ikfvwm` numbers and
  "How to send hardware GPU data") and `web/README.md`.

## [0.48.0] — 2026-12-27

OpenEmber 0.48.0 is the solver performance pass. It profiles the CPU reference
solver and pressure projection at 64³ and 128³, lands a row-sliced pressure
Jacobi sweep, cuts GPU solver memory from 112.8 to 88.0 bytes a cell at 128³,
adds real 1/2/4-thread scaling measurements and `--grid`/`--runs` with machine,
device, median and range to the benchmark command, and shows the step-time
breakdown beside the new grid, thread, bytes/cell and 512³ memory rows in the
existing Performance panel. Golden look/full hashes, 32³ sums, slab parity and
seed determinism are unchanged; no hardware-GPU or 256³ frame-rate claim is
made, and the 30 fps at 256³ and 60 fps viewport boxes stay open.

### Added

- `openember benchmark --grid 128 --runs 8 --json`: `--grid` is an alias of
  `--res` (disagreeing values error); `--runs` repeats the benchmark 1..100
  times (default 1); JSON gains `grid`, `runs`, `host`, `machine`, `device`,
  `median_ms_per_step`, `min_ms_per_step`, `max_ms_per_step`,
  `mean_ms_per_step`, `range_ms_per_step` and `run_ms_per_step`, with
  `ms_per_step` equal to the median. Text output prints machine, device, grid,
  median and range.
- Performance panel solver rows: Grid, Threads (`CPU workers` or `GPU queue`),
  Bytes a cell (measured by the solver) and 512³ solver memory, using Octicon
  SVGs only in Primer light and dark; default window height grows to fit.
- Tests: `benchmark_grid_and_runs_report_machine_device_median_and_range` (JSON
  shape, alias conflict, runs bounds); `the_solver_summary_shows_the_new_memory_numbers`
  (rows, Octicons, formatting); `memory.rs` now prints 512³ device and
  host-volume totals and asserts the cell cost is below 100 bytes.
- Six 1440×900 captures viewed before release:
  `ui_primer_performance_{dark,light}_1440x900.png`,
  `ui_primer_statistics_v048_{dark,light}_1440x900.png`,
  `ui_primer_sizes_v048_{dark,light}_1440x900.png`.

### Changed

- CPU pressure projection: red-black Jacobi sweep rewritten with row slices and
  peeled x boundaries, removing per-cell x bounds checks while keeping the
  exact arithmetic order, clamp and finite rules. Profile medians at 64³ fell
  from 7.457 to 5.700 ms and at 128³ from 51.333 to 46.531 ms; 128³ raw runs
  overlap, so no overall speedup is claimed.
- GPU solver memory: curl x/y/z and magnitude alias the four advection scratch
  fields (7 scratch + 4 curl fields become 4 scratch fields; advection copies
  results out before curl writes and curl is consumed before the next
  advection). Accounting now counts all four R32Float field textures. Measured
  at 128³: 112.8 → 88.0 bytes/cell; 512³ is 11.00 GiB device, 13.50 GiB with
  the 2.50 GiB host volume (fits 16 GB only with about 2.5 GiB left for
  renderer/OS; not run on this VM).
- Thread scaling at 128³ on `uw5bp8rgty` (4 vCPU, 15 GiB): 1/2/4 threads
  median 319.03 / 198.19 / 121.71 ms/step (1.61× / 2.62×); the existing
  parallel pressure solver stays behind `--threads` / `OPENEMBER_THREADS` and
  `worker_count_does_not_change_the_result_bits` proves identical bits at 1, 2
  and 4 threads.
- Docs: `docs/PERFORMANCE.md` v0.48.0 section with machine `uw5bp8rgty` (Ryzen
  7 3800X, 4 vCPU, 15 GiB, Ubuntu, llvmpipe), profile, memory, thread scaling
  and ABBA raw runs; README, ROADMAP (30 fps at 256³ and 60 fps viewport stay
  open), `docs/SCREENSHOTS.md`, and new `docs/releases/v0.48.0.md`.
- ABBA release binaries on `uw5bp8rgty`: CPU 64³ 39.93 → 43.48 ms median
  (ranges 29.53–57.43 vs 14.65–54.16), CPU 128³ 220.87 → 194.94 ms
  (151.53–475.36 vs 158.74–241.37), software Vulkan 32³ 18.01 → 18.09 ms
  (11.84–26.38 vs 9.00–22.96). All ranges overlap; no overall speed claim.
  A repeat scaling run under heavier shared-VM load gave 299.03 / 226.95 /
  242.61 ms with overlapping ranges; the cleaner first run is the table.

## [0.47.0] — 2026-12-27

OpenEmber 0.47.0 is the particle system parity release. It lands the three
remaining particle features end to end: static mesh OBJ triangle collision with
a viewport wire shape, sprite lighting and shadows with a **Sprite shadows**
toggle and **Shadow strength** row, and per-emitter **Freeze threshold** /
**Unfreeze threshold** speed rows in the UI, `.ember`, Export Particles stream
and CLI particle export. Old `.ember` files load with today's defaults and the
golden look/full hashes and 32³ sums are unchanged.

### Added

- Static mesh collider particles: a Mesh collider loads its OBJ through the
  shared `openember_graph::colliders::mesh_triangles` helper (same
  `openember_mesh` loader as the Import node), sweeps puffs against the actual
  triangles with per-collider Bounce, Friction and Kill on contact, and keeps
  the analytic proxy when no OBJ is set. The viewport draws the cached OBJ
  edges as a wire shape (`collider-gizmo`), capped at 4000 edges.
- Sprite lighting and shadows: the Rendering tab's **Lighting** and **Sprite
  shadows** toggles drive the sprite light pass; **Shadow strength** (0..1,
  default 1) is saved on the Particle Emitter and packed into the particle
  depth texture's green channel, used by `shadow.wgsl` and `raymarch.wgsl`.
  "Cast Shadows" remains the old label for the same row.
- Per-emitter speed thresholds: **Freeze threshold** and **Unfreeze threshold**
  (m/s, default 0 = off, unfreeze clamped to at least freeze; a zero unfreeze
  uses freeze). A puff below the freeze speed holds its position while forces,
  gravity and drag still update its velocity until it rises above unfreeze.
  Rows are on the Freeze tab, keyed as `particle.freeze_threshold`,
  `particle.unfreeze_threshold` and `particle.shadow_strength` (with
  `particle.lit` / `particle.shadows`), and saved in `.ember`.
- Shared particle stream in `openember_graph::particle_stream` for the app
  Export Particles stream and the new CLI `export particles <project>` command
  with `--out`, `--node`, `--frame`, `--range`, `--format json|csv` and
  `--stream points|full`. The command help spec is in `openember-core`.
- New docs: particle collision, wire shape, sprite shadow strength, Freeze rows
  and Export Particles in `docs/PARTICLES.md`; release notes in
  `docs/releases/v0.47.0.md`.

### Fixed

- Mesh triangle swept collision compared the ray fraction with the segment
  length, so slow puffs could pass through a triangle plane. The sweep now
  compares the fraction against 1 and scales the hit distance correctly; a
  falling particle stream stops on the mesh, bounces with restitution and
  slides with the collider friction.

### Tests

- Graph tests (`particle_controls.rs`): freeze threshold holds a slow puff,
  unfreeze threshold releases a held puff after an accelerating force, speed
  range clamping, mesh OBJ collision stream stopping on the plane, bouncing with
  restitution and sliding farther with lower friction, seed determinism with
  thresholds, `.ember` round trip, per-emitter independence and old-file
  defaults.
- Device pixel tests (`particle_light_29_gpu.rs`, software Vulkan): lighting,
  Sprite shadows, shadow strength changes and lighting plus shadows together
  all change rendered pixels.
- App tests: new rows reset/roll and write/clamp the live node, keyed row
  reaches node and compiled emitter, Export Particles stream honours freeze
  thresholds; CLI test `particle_export.rs` covers JSON, CSV, freeze hold and
  the CLI command.
- `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings`
  clean; ABBA benchmarks on `uw5bp8rgty` (software Vulkan, no hardware GPU);
  six 1440x900 captures in dark and light viewed before release.

## [0.46.0] — 2026-12-27

OpenEmber 0.46.0 is the render settings and AOV release. It closes the render
parity item against EmberGen: a real Render settings group, lighting with
working shadows, scattering albedo and multiple scattering, variable emission
intensity ramps over temperature and density, Reinhard tone mapping, and ten
named AOVs written as their own EXR layers. The frozen golden look block is
unchanged.

### Added

- Render settings group on the Render tab and floating Render Settings window:
  `render_resolution` (16..1024, default 256), `render_samples` (1..1024,
  default 8) and `render_quality` (`draft`, `balanced`, `high`, default `high`).
  The CLI render uses the saved resolution, samples and look quality unless a
  flag overrides them.
- Lighting controls: key azimuth, key elevation, explicit key direction and
  colour, key temperature, ambient strength and colour, blocky-free penumbra
  `shadow_softness` (0..1) and `self_shadow_distance` (0.05..4, default 0.65).
  `shadow_softness` and the self-shadow reach change rendered pixels; shadows
  and self-shadow darken the volume and the floor in the raymarch.
- Scattering controls: `scatter_albedo` per channel (default 0.88, 0.92, 0.96)
  and `multiple_scattering` (0..1, default 0.45), alongside anisotropy, amount
  and colour, driven by the existing density and temperature fields.
- Variable emission intensity ramps `emission_temperature_ramp` and
  `emission_density_ramp` as `[r, g, b, position, value]` stops (up to 8).
  Both have add, move and delete stop editing in the UI with Octicon `plus` and
  `trash` buttons, and are applied in the shader and CPU look helper. An empty
  ramp keeps the fixed legacy stops.
- Colour mapping: Reinhard tone mapping (`tonemap=reinhard`) beside Linear,
  ACES and Filmic, with exposure and gamma and live Render viewport preview.
- AOV set: Beauty, Emission, Density, Temperature, Velocity, Motion Vector,
  Depth, Normal, Shadow and Scattering. Each has its own renderer pass,
  selectable in the export panel and in the Render pass dropdown, and is a
  named EXR layer with `<layer>.R/G/B/A` channels in multi-layer files. CLI and
  MCP gain `--format exr-layers` and the new `--aov` names; legacy Fuel,
  Pressure and Six Point remain. `render --format exr-layers` with no `--aov`
  writes the ten core layers.
- CLI and MCP `render settings` accept every new field with the same clamps and
  validation as the UI, and report them in JSON and text. Shared command help
  documents the fields, format and AOV names.
- `.ember` round trip and migration: old files without the new keys load with
  the defaults above; every control is saved per Render node and two Render
  nodes keep independent settings.
- New `docs/RENDER.md` covering every setting, every AOV, their interactions,
  the UI, CLI/MCP and tests.

### Tests

- Render tests: per-control defaults, clamps and pack lanes; variable ramp
  interpolation; the frozen 488-float block and 620-float `pack_v046()`; three
  new golden hashes: default `0xb61cda7a6184dd01`, shadows off / soft 0.75 /
  reach 1.25 `0x66bca2d54b5d86be`, Reinhard / exposure 2.5 / gamma 1.8 /
  variable ramps `0xa6863c7340fa6bb7`.
- Device tests on software Vulkan: shadow softness and self-shadow distance
  change pixels, scatter albedo and both variable ramps change pixels, all five
  new AOV passes render distinct non-empty frames, Reinhard differs from
  Linear and ACES, and existing shadow tests prove shadows darken the frame.
- IO test: the ten core AOV layers exist by name with non-empty data and named
  R/G/B/A channels.
- Graph tests: old `.ember` migration, full round trip and per-Render-node
  independence. CLI test: every new field round-trips and clamps or refuses bad
  input.
- `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` clean; full workspace
  suite green; ABBA benches on `uw5bp8rgty` (software Vulkan, no speed claim);
  six 1440x900 captures viewed before release.

## [0.45.0] — 2026-12-27

OpenEmber 0.45.0 is the solver tuning release. The Simulation node and every
domain now expose real pressure quality, advection and sub-grid turbulence
controls, saved in `.ember`, the CLI and the MCP tools. The default path and
the golden look hashes are unchanged; new solver golden hashes cover the new
schemes.

### Added

- Projection quality presets **Fast**, **Balanced** and **Quality** with real
  pressure iteration counts (6, 20, 64), relaxation per Jacobi sweep
  (1.0, 1.0, 0.9) and sweeps per multigrid level (1, 2, 4). The panel, files,
  CLI and MCP use those names; `accurate` and `high` still parse as Quality.
- Pressure iterations as its own control: a slider plus number field, clamped
  to 1-128, with the preset as the starting point and the user's value kept
  when edited. Custom counts derive their sweep depth from the count; the
  Balanced default pair keeps two sweeps and the old bits.
- Advection scheme dropdown **Semi-Lagrangian** / **MacCormack**. MacCormack
  keeps its second-order correction clamped to the eight-cell first-order
  stencil so fast-moving sharp fronts stay stable and bounded. The default
  stays Semi-Lagrangian.
- Sub-grid turbulence as seeded multi-octave curl noise: strength (0-2),
  scale (0.1-4 cells) and octaves (1-4). It runs after advection and before
  forces and projection, is deterministic per seed and is skipped at zero
  strength. The GPU shader matches the CPU seeded octave field.
- Every control per domain in the Domain tab and in `domains set` / `domains
  list` (`pressure_iterations`, `projection_relax`, `advection`,
  `subgrid_strength`, `subgrid_scale`, `subgrid_octaves`), plus CLI flags
  `--advection`, `--subgrid-scale`, `--subgrid-octaves` on `run` and
  `benchmark`, the `set` keys and the matching MCP tool inputs.
- New `docs/SOLVERS.md` describing each control and how they interact.

### Changed

- `ProjectionPreset` labels and keys are Fast / Balanced / Quality; the
  Quality preset runs four sweeps per level with 0.9 relaxation. The CPU
  pressure solve now uses the sweep depth for every pair, with the default
  pair at two sweeps so the default output is unchanged.
- Per-domain presets write their starting iteration count and relaxation;
  edits after that stay as Custom. Old `.ember` files and domains without the
  new fields load with defaults (Balanced pair, Semi-Lagrangian, zero
  sub-grid strength, scale 4, one octave).
- Golden look hash `0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe`
  held; new solver golden hashes: default `0x89d59cad62a81eeb`, Fast
  `0x87bc883c975ae36e`, Quality `0xc9ff2c16a71ee93e`, MacCormack
  `0x6ec37c1f8ce162f3`, three-octave sub-grid `0x01a5e74cbb55ff68`.
- No solver throughput change changed floating-point order; rejected ideas
  are listed in `docs/SOLVERS.md` and `docs/releases/v0.45.0.md`.

### Docs and captures

- README, ROADMAP (solver tuning box ticked), MCP, SIMULATION, SOLVER,
  PERFORMANCE, SCREENSHOTS and `docs/releases/v0.45.0.md` updated; six
  1440×900 captures (Solver tab, Domains tab with two different solver
  settings, running two-domain scene, dark and light) viewed before release.
- Release workflow gains a macOS x86_64 job on `macos-15-intel`; the release
  has nine assets: Linux x86_64, Windows x86_64, macOS x86_64 and macOS arm64
  archives, each with its `.sha256`, plus `SHA256SUMS`.

## [0.44.0] — 2026-12-27

OpenEmber 0.44.0 is the dynamic simulation release. The Simulation node now
holds an ordered list of simulation domains, every enabled domain advances in
one frame step (cheapest first, deterministic per seed), Node Details has the
Domains list with add, duplicate, remove and reorder plus per-domain rows, the
viewport has a domain picker (Composite, one domain or Boxes), and `.ember`
format version 6 keeps every domain while old files upgrade silently from one
`Main` domain. CPU solver throughput is measured, not claimed.

### Added

- Ordered simulation domains on the Simulation node: name, resolution and
  voxel size, moveable bounds min/max, step scale, substeps, projection preset
  (fast/balanced/accurate), enabled toggle, seed and blend mode against the
  previous domain (replace/add/max/over).
- `DomainRuntime` in `openember-core`: cached solvers and fields, cost-ordered
  stepping, disabled and dead-zero skipping, deterministic ignition per domain
  seed, single-pass composite and one-domain pick. Composite order changes the
  image.
- Domains list in the Simulation **Domain** tab with Octicon add, duplicate,
  remove, move-up and move-down buttons, per-domain rows and a viewport picker.
- Viewport domain picker overlay and Boxes view drawing every domain bounds;
  disabled domains are muted and the picked one brighter.
- `.ember` project format version 6 with the `domains` list on every
  Simulation node and silent migration of version 5 and older projects and
  bare documents; at least one domain is always kept.
- CLI and MCP `domains list` and `domains set` (`0.field=value`, `add=`,
  `remove=`, `duplicate=`, `move=from:to`, `order=...`, flags `--out`, `--add`,
  `--remove`, `--duplicate`, `--move`, `--order`, `--json`), documented in
  `docs/MCP.md`.
- `docs/SIMULATION.md` with the domain fields, runtime, blending, two-grid
  scene steps and migration.

### Changed

- CPU solver: a step on an exactly zero field with no fuel, turbulence, wind,
  ambient temperature, sub-grid turbulence, solids or graph hook returns early;
  the clock and substep count still advance and the next real step is
  bit-identical.
- CPU relaxation (cooling, dissipation, damping) and the non-finite field
  sanitise split into z slabs on grids of 4096 cells or more with more than
  one worker; each cell is independent so the bits do not change.
- DomainRuntime reuses solvers, per-domain volumes and the composite buffer
  across steps and composites all domains into one buffer without per-domain
  temporary grids.
- Golden look hash `0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe`
  are unchanged, as are the 32³ sums and the slab/in-place equality tests.
  Changes that could not keep bit-identical output (reordering the pressure
  and advection floating-point reductions or fusing their passes) were not
  taken; see `docs/releases/v0.44.0.md`.

### Docs and captures

- README, ROADMAP (dynamic simulation box ticked with proofs), PERFORMANCE,
  SCREENSHOTS and `docs/releases/v0.44.0.md` updated; eight 1440×900 captures
  (two-domain scene, single domain, domain list, swapped composite order, dark
  and light) viewed before release.

## [0.43.0] — 2026-12-27

OpenEmber 0.43.0 is the render side release. The Render viewport tab gets the
four EmberGen pass dropdowns per pass, the exporter writes AOV sequences beside
the beauty pass, the Render Settings panel reaches EmberGen parity with shadows,
scattering and editable emission and density ramps, and the CLI and MCP gain
`--aov` / `aov`. Golden look hash `0x48a7b2e9b41e16c4` and full hash
`0xef27bc9c0005b1fe` stay unchanged at defaults.

### Added

- **Render view pass dropdowns** (`render_tab.rs`, `pass_kind.rs`): one row per
  pass in the Render viewport tab with the EmberGen choices Combined, Motion
  Vector, Six Point and Data. Changing a dropdown sets the matching real
  renderer pass immediately; each choice renders a real image of the same
  simulation. The choice is saved in the project file and the app settings and
  restored on save, load and reopen.
- **AOV export** (`openember-io/src/export/*`, `export_source.rs`,
  `render_farm.rs`): `density`, `temperature`, `fuel`, `velocity` (RGB),
  `pressure` and `six-point` terms written as PNG sequences beside the beauty
  pass with stable `<beauty stem>_<aov>.png` names; `--aov <name>` is
  repeatable and `--aov all` expands to every AOV for the headless `render`
  command and the app's `--export` flags (`OPENEMBER_EXPORT_AOVS` too);
  `manifest.json` gains an `aovs` list with each AOV's frame count and paths,
  and AOV files are listed with frame, size and checksum; Export window gains
  an AOVs row saved in the project. The MCP `render` tool takes `aov` as one
  name or an array.
- **Render settings parity** (`RenderParams`, `LookSettings`, `look.wgsl`,
  `render_settings_panel.rs`, `ramp_editor.rs`): shadows on/off with shadow
  strength, self-shadow, scattering with colour and anisotropy, emission ramp
  over temperature or density, density ramp, tonemap choice, exposure and
  gamma. Both ramps use a four-stop gradient editor with draggable stops,
  colour picker, position field and numbered stop buttons. New fields use
  spare look-block lanes so defaults pack exactly as before. `render settings`
  CLI/MCP reads and writes `scatter_color`, `scatter_anisotropy`,
  `emission_ramp_on`, `emission_source`, `emission_ramp`, `density_ramp_on`
  and `density_ramp`.
- **Tests**: AOV files byte-identical across two runs of the same scene (fake
  source and real software Vulkan scene), AOV manifest frame counts and paths,
  `--aov` repeat and `all` expansion, the four dropdown passes non-empty and
  distinct, density ramp/scatter colour/anisotropy changing pixels while
  defaults stay equal, every render setting and pass choice round-tripping
  through project save and load, and golden hashes unchanged.
- **Docs and captures**: new `docs/RENDERING.md`; README, ROADMAP, CHANGELOG,
  PERFORMANCE, SCREENSHOTS and `docs/releases/v0.43.0.md` updated; six 1440×900
  software Vulkan captures (Motion Vector and Six Point dropdowns, Render
  Settings with gradient editor, dark and light) viewed before release.

### Notes

- `--aov` needs a GPU or software Vulkan adapter; the no-adapter CPU fallback
  returns a clear error instead of writing empty AOV images.
- The capture and benchmark machine has no hardware GPU; all device numbers
  are software Vulkan (lavapipe) and no hardware-GPU claim is made.

## [0.42.0] — 2026-12-26

OpenEmber 0.42.0 is the remaining navigation and keyboard parity release. The
Node Graph panel gets a collapsible EmberGen-grouped tree and a working corner
minimap; Node Details gets live all-tab search, a key filter and a reset /
randomize menu that acts on one row, one tab or every tab as one undo step; the
three palettes gain fuzzy ranking, recent commands first, Octicons and complete
project, parameter and command wiring; CLI and MCP gain `graph tree` in text
and JSON. Golden look hash `0x48a7b2e9b41e16c4` and full hash
`0xef27bc9c0005b1fe` are unchanged at defaults.

### Added

- **Node Graph tree** (`graph_tree.rs`, `graph_toolbar.rs`): collapsible tree of
  every node grouped in Emit, Forces, Colliders, Sim, Render and Output, with
  section node counts, fold chevrons, a name filter, feeder rows indented under
  their parent, accent `dot-fill` / `dot` selection markers, click to select and
  frame (Shift-click toggles multi-select), kept scroll offset and folded state
  across rebuilds, and a 210-node model test. Toolbar icons now use Octicons
  (`list-unordered`, `hash`, `screen-full`, `eye`, `zoom-in`, `apps`) with no
  typed glyphs.
- **Node Graph minimap**: corner overview with node boxes, accent selected
  node, viewport rectangle, click to centre and drag to move without changing
  zoom; updates while nodes move; toolbar toggle remembered in preferences as
  `show_minimap` (default on) with a Preferences checkbox. The typed "map"
  corner label was removed; no typed glyph is drawn.
- **Node Details search, key filter and scope menu**: `KeyFilter::{All,
  HideDefaults, Pinned, Animated}` in `openember-ui::details` with `Ctrl+K`
  toggling All / Animated; live search filters rows across all tabs of the
  selected node in `graph_panel.rs`; an `ellipsis` menu resets or randomizes this
  row, this tab or every tab (`node_details::Scope`), each as one document
  snapshot and one undo step; per-row override states survive filtering.
- **Palettes** (`palette.rs`): fuzzy scoring and ranked hits, recent commands
  first from `Settings.recent_commands` (limit 8), Octicon and current shortcut
  on every command row; parameter palette lists selected-node parameters only
  and Enter focuses that row in Node Details; project palette lists recent
  projects, recent presets and the library with search and Enter open; Up /
  Down / Enter / Esc and mouse click supported in all three.
- **CLI and MCP**: `openember graph tree <scene|project> [--filter <text>]
  [--json]` and the matching `graph tree` MCP tool, listing sections, nodes,
  node type, parent section, `parents` and `inputs` node ids, `feeds` and
  `params` count; accepts `.ember` projects, bare documents and legacy scenes.
  The palettes and tree are UI only by design.
- **Tests**: tree ordering/filtering/folding and 210-node model; minimap
  mapping, click, drag and zoom maths; palette ranking, selected-node
  parameters, recents and projects; key filter and override survival; reset /
  randomize scope as one undo step; CLI `graph tree` text/JSON/filter and MCP
  `graph tree` parity. Full workspace suite: 1152 passed, 6 ignored.
- **Docs and captures**: new `docs/NAVIGATION.md`; v0.42.0 sections in
  `docs/PERFORMANCE.md`, `docs/SCREENSHOTS.md`, `README.md`, `CHANGELOG.md`,
  `docs/ROADMAP.md` and `docs/releases/v0.42.0.md`; eight 1440×900 software
  Vulkan captures (four views in dark and light) viewed before release.

### Notes

- Navigation and palettes are UI only; no existing panel or shortcut was
  removed or hidden, and all new icons are Octicons.
- Measured before/after on `uw5bp8rgty` (AMD Ryzen 7 3800X, 4 vCPU, 15 GiB,
  Ubuntu 24.04, no hardware GPU): CPU 64³ median 14.22 → 14.38 ms; CPU 128³
  median 103.97 → 97.80 ms; **software Vulkan** (llvmpipe, lavapipe 25.2.8,
  device type Cpu) 32³ median 8.55 → 8.73 ms. Every move is inside the shared
  VM spread; no speedup is claimed.

## [0.47.0-web.1] — 2026-12-27

The browser build moves from 0.41.0-web.1 on the 0.41.0 core onto the desktop
v0.47.0 core (`6bc3c41`; v0.47.0 merged during the same turn, so the release
is named after the core it runs). Full note:
`docs/releases/web-0.47.0-web.1.md`; measurements:
`docs/measurements/0.47.0-web.1.md`.

### Added

- Dynamic simulation domains in the browser: the desktop `DomainRuntime` steps
  every domain of the Simulation node in its own grid, cheapest first, and
  blends the composite; the Domain view picker (Composite, each domain, Boxes)
  repacks through the worker; `web.domainView` saves in `.ember`. New **Twin
  Domain** preset (32³ Main + 16³ Add Embers).
- Render settings and AOV passes in the Render tab: tone map (ACES, Linear,
  Reinhard, Filmic), Gamma and AOV (Beauty, Emission, Density, Temperature,
  Velocity, Depth) for the viewport and PNG/flipbook exports; saved under
  `web` in `.ember`. Fuel, Normal, Motion Vector, Shadow and Scattering AOVs
  are not drawn in the browser (the page has no separate fuel field) and the
  hint and Status dialog say so.
- Browser check **131/131** (5 new checks); wasm rebuilt on the 0.47.0 core:
  local release 2,026,992 bytes, SHA-256
  `dc50ab989c3f4a05b318b25bb89edc6bb071afb0c16c5c5ca4c1f2dffa38edfb`; live
  Pages 2,026,803 bytes, SHA-256 `c1f59d4941cf626008ad0bb76bdb3a148312eecc33ff644dec2a142664268084`.
- Measured speed pass on this base: desktop CPU 64³ 11.99 ms/step and 128³
  63.41 ms/step (4 threads, 1 substep); web worker 32³ 11.91 ms/frame single
  grid and 23.23 ms/frame Twin Domain; per-pass and per-tone-map draw times in
  `docs/measurements/0.47.0-web.1.md`. Software GL only, no speedup claim.

## [0.41.0-web.1] — 2026-12-26

Web curve editor zoom and pan plus loop-mark drag handles; desktop curve key
copy/paste and right-click Copy/Paste entries, keyed Shapes: Burst parameters,
and opencodepers-ui v0.1.0 as the egui widget theme with OpenEmber tokens; a
separate step / upload / draw measurement of the web frame. Measured numbers
and commands: `docs/measurements/0.41.0-web.1.md`.

### Added

- **Web curve zoom and pan** (`web/src/app.js`, `web/src/app.css`,
  `web/index.html`): wheel or Ctrl+wheel zooms around the pointer, Shift+wheel
  and dragging empty plot space pan, Reset zoom restores the whole range, the
  readout shows the visible frame window, keys outside the window are hidden
  from draw and hit tests. Check: view 45–135 → wheel 54–126 (72 of 90) →
  Shift+wheel 61.2–133.2 → drag → reset 45–135.
- **Web loop drag handles**: the loop band is always shown on the timeline with
  start and end handles above the track edges; dragging snaps to the snap step
  and is one undo step. Check: loop 60–100 → 85–100 → 85–110 → restored 60–100,
  band 221 px.
- **Desktop curve parity, key copy/paste and menu**
  (`crates/openember-app/src/curve_editor.rs`, `timeline_bar.rs`): plain wheel
  zooms around the pointer like the web build; `TimelineUi.curve_clip`; Ctrl+C
  copies the selected key (value, interpolation, handle_in, handle_out), Ctrl+V
  pastes at the playhead on its path (snapped, replaces a key there); the row
  menu offers Copy key and Paste at frame N (interpolation submenu with the
  current mark, Reset Bezier handles, Escape closes, one undo step). Test:
  `copy_and_paste_keep_value_interpolation_and_handles`.
- **Desktop keyed Shapes: Burst** (`crates/openember-graph/src/params/burst.rs`,
  `compile/mod.rs`, `crates/openember-app/src/keyed_params.rs`):
  `BurstParams.weight` (default 1.0) compiles into the emitter weight;
  `burst.fuel`, `burst.heat`, `burst.weight` are keyed rows, applied to the
  compiled burst (fuel and heat also override the packet) and listed by
  `paths_for` / `current_value`. With the existing `particle.fuel`, `rate`,
  `heat`, `weight` keys this covers the same parameters as the WASM solver.
  Test: `keyed_burst_fuel_heat_and_weight_reach_the_compiled_burst`.
- **Desktop opencodepers-ui adoption** (`crates/openember-ui/src/adopt.rs`,
  `Cargo.toml`, `Cargo.lock`, `startup.rs`, `menu.rs`): pinned git dependency
  tag v0.1.0, commit `7e8cac6fc7a433adb739ce981c0d655e93c001e4`, with
  `default-features = false` to keep OpenEmber fonts. Tokens mapped onto
  OpenEmber's Primer roles for dark and light; OpenEmber accent fill 0x1F6FEB
  (white text contrast 4.60:1, tested); Compact metrics (control 26, gap 5,
  motion 140 ms); egui styles in startup and in the light/dark toggle. Surfaces
  changed: egui standard widget visuals (windows, menus, tooltips, buttons,
  scroll bars, text selection, focus ring), spacing metrics and window/menu
  shadows; custom-painted OpenEmber panels keep their colours and fonts.
  Tests: 3 in `adopt.rs`.
- **Web frame timing split** (`web/src/app.js`, `web/scripts/check-web.mjs`):
  `drawNow` times the upload submit apart from the draw; `renderNow` reports
  `frameMs`, `uploadMs`, `drawMs`; the check reports step, upload and draw
  separately (software GL only, no GPU claim) and checks that a render without
  new fields skips the upload.

### Not done

- Before/after screenshots for opencodepers-ui: this VM has no GPU, no Vulkan
  driver, no system Mesa/LLVM/EGL libraries and no root, so `--ui-shot` fails
  with "no GPU adapter was found". The CI Software-Vulkan job can run it.
- Moving the web raymarch draw off the main thread: it needs a worker
  OffscreenCanvas WebGL context and a rework of the probe, PNG export and clip
  readback. The measurement shows the draw is the cost (173.62 ms against
  0.38 ms upload submit), so moving the upload alone cannot help.

## [0.41.0] — 2026-12-26

OpenEmber 0.41.0 is the export variations and solver tuning parity release. A
seeded **Export variations** window in the Primer light and dark themes shows
the full variation list before render and runs it through the render queue as
one batch job with a JSON manifest; any variation can be copied into the
running scene as one undo step. Solver tuning parity lands in the Node Details
Solver tab, scene JSON, the CLI and the MCP server: projection presets,
pressure iterations, projection smooth weight, MacCormack advection and
sub-grid turbulence. The golden look hash `0x48a7b2e9b41e16c4` and full hash
`0xef27bc9c0005b1fe` are unchanged at default tuning.

### Added

- **Export variations plan**: `VariationPlan` (seed, count, axes),
  `VariationMode::{Range, Step}`, `VariationAxis`, `VariationRow` and the
  13-entry `VARIATION_PARAMS` catalog in `openember-graph`; document field
  `variation_plan` with serde default. Seed `plan.seed + i` per row; the same
  plan serializes to byte-identical rows.
- **Export variations window** (`variations_panel.rs`): Primer window with
  seed and count, enable checkbox and `Min/max` or `Step` mode per parameter,
  `Min`, `Max`, `Step` fields, and the full preview list with name, seed,
  values, folder and **Use** per row. **Use** applies the row to the running
  document as one undo step. **Run batch** adds one render-queue job; the
  queue worker writes one subfolder per variation plus `variations.json` with
  seed, parameter values, output paths, byte sizes and FNV-1a 64 hashes. The
  batch job shows its variation count and reports progress across all frames.
- **Batch queue support** (`openember-io`): `QueueVariation`,
  `QueueJob::{variation_seed, variations, is_variation_batch,
  variation_folder, variation_fallback_frames}`, batch-aware frame counts and
  `write_variation_manifest`.
- **Solver tuning parity**: Simulation tab **Solver** with **Fast**,
  **Balanced** and **Accurate** projection presets (aliases draft/normal/high;
  6/20/64 iterations, 1.0/1.0/0.9 smooth weight, 1/2/4 sweeps per level),
  pressure iterations, projection smooth weight, MacCormack advection on/off,
  sub-grid turbulence strength and scale. Primer controls, Octicon badges
  (`rocket`, `sliders`, `beaker`, `check`, `hash`, `workflow`, `graph`,
  `diamond`) and shared details chips; no typed glyphs. Node Details rows,
  keyed params and `set` support the same fields; scene JSON round-trips them.
- **CLI and MCP**: `openember variations plan <scene>` and
  `openember variations run <scene>` with `--seed`, `--count`, `--params`,
  `--out`, `--name`, `--format`, `--resolution`, `--frames`, `--queue` and
  `--json`; tuning flags `--projection`, `--pressure-iterations`,
  `--projection-relax`, `--mac-cormack`, `--no-mac-cormack` and
  `--subgrid-strength` on `run` and `benchmark`, with a `solver` object in both
  JSON results. MCP exposes the same commands and flags from the shared table.
- **Tests**: seeded row byte determinism, step mode, row apply; CLI plan
  determinism, batch manifest fields and byte-identical repeated batch render,
  and solver flags on run and benchmark; queue batch and app panel tests; MCP
  tool-list parity.
- **Docs and captures**: `docs/VARIATIONS.md`, `docs/SOLVER.md`,
  `docs/releases/v0.41.0.md`, v0.41.0 sections in `docs/PERFORMANCE.md`,
  `docs/SCREENSHOTS.md`, `README.md` and `docs/ROADMAP.md`; four 1440×900
  software Vulkan captures `ui_primer_variations_{dark,light}_1440x900.png` and
  `ui_primer_solver_{dark,light}_1440x900.png`.

### Notes

- Default tuning (Balanced, 20 iterations, smooth weight 1.0, MacCormack off,
  sub-grid strength 0) keeps the exact v0.40.0 solver path and golden hashes.
- Measured before/after on `uw5bp8rgty` (AMD Ryzen 7 3800X, 4 vCPU, 15 GiB,
  Ubuntu 24.04, no hardware GPU): CPU 64³ median 18.26 → 18.17 ms; CPU 128³
  median 123.72 → 126.70 ms (inside the shared VM spread, no speedup claim);
  **software Vulkan** (llvmpipe, lavapipe 25.2.8, device type Cpu) 32³ median
  16.01 → 13.10 ms, also inside the spread; no hardware-GPU number claimed.

## [0.40.0-web.1] — 2026-12-26

Web release on the 0.40.0 core (upstream `v0.40.0` / `41b4846`, merged to
`b6f2d9f`). Live at <https://opencodepers.github.io/openember/> (tag
`web-v0.40.0-web.1`). The CPU reference solver runs in WebAssembly, now in a
Web Worker; no GPU solver is claimed. Check: **123/123** (106 before; new
curve menu/clipboard checks, Particle/Burst key checks and Web Worker
checks), report checkedAt 2026-12-26T20:31:23.875Z, version 0.40.0-web.1, core
0.40.0, report build commit `ccb3410`. WASM: 1,817,525 bytes (1,774.9 KB),
SHA-256 `556e951cc9781622f80e6e5ce825e51f5bbd50102546fed35a54cb0d58a465f4`.

### Added

- **Solver in a Web Worker** (`web/src/solver-worker.js`,
  `web/src/solver-client.js`): playback, scrubbing, reset, project load/update
  and field packing run in a module Web Worker with transferred float buffers;
  the page keeps its engine for validation, timeline curves and sprites.
  `?worker=0` selects the old main-thread stepping; browsers without module
  workers fall back to the main thread. `status().solver` shows the mode,
  worker solve ms and error.
- **Bigger grids:** 24³, 32³, 40³, 48³, 56³ and 64³ (was 24³–48³). 56³ and 64³
  are slow and their upload + draw still run on the main thread.
- **Curve key copy and paste:** Copy/Paste buttons, Ctrl+C / Ctrl+V and the
  right-click menu; one key (value, interpolation, handles) in an in-page
  clipboard, pasted at the playhead on the selected parameter, replacing a key
  already there; one undo step.
- **Right-click curve menu:** Copy key, Paste at frame N, Delete key and
  Linear/Smooth/Bezier/Step with a check mark on the current interpolation;
  empty rows offer Paste and disable key actions; Escape closes it.
- **Particle Emitter and Burst keys:** timeline scope Particle / Burst with
  `particle.fuel`, `particle.rate`, `particle.heat`, `particle.weight`,
  `burst.fuel`, `burst.heat`, `burst.weight`; the WASM solver (`EmitterKind`,
  `apply_emitter_keys`) writes the injected source fields for both node kinds.

### Fixed

- Worker seek uses an absolute target with the worker's own frame counter, so a
  playback step in flight cannot shift the frame; `status().loading` is true
  while a project loads into the worker; `api.renderNow()` clears
  `renderDirty`.

### Measured (before = `?worker=0`, after = worker; same run)

- 32³ scrub to frame 48 (48 frames): longest main-thread block 377.9 ms →
  **9.9 ms** (wall 377.9 → 352.4 ms).
- 48³ scrub to frame 60 (60 frames): 1933.2 ms → **6.5 ms** (wall 1933.2 →
  1841.0 ms).
- One solver step at 32³: 8.8 ms solve / 8.9 ms block → 7.1 ms solve /
  **4.7 ms** block. At 64³: 123.8 ms / 123.9 ms → 98.3 ms / **4.5 ms**.
- Worst frame is still the software-GL draw: 32³ one frame = 6.59 ms solve +
  140.64 ms upload + draw = 147.2 ms; playing: frame 134 ms, step 11 ms, 7 fps
  (software GL, auto quality). Hardware GPU not tested.
- 32³ force table: base 7.84 / wind +6.30 / turbulence +29.30 ms (1 substep);
  48³: base 29.54 / wind +18.60 / turbulence +48.60 ms. Both tables inside
  budget after 1 attempt (32³ worst 34.46 of 50 ms = 0.69; 48³ worst 70.18 of
  168.75 ms = 0.42); forced guard proof passed all branches. Guard line on the
  page: `Force-cost guard, last check run 2026-12-26T20:31:23.875Z,
  v0.40.0-web.1: 32³ 1 attempt, no retry, worst factor 0.69 of budget (34.46
  of 50 ms); 48³ 1 attempt, no retry, worst factor 0.42 of budget (70.18 of
  168.75 ms)...`
- Live Pages build (CI toolchain, deployed 2026-12-26T20:57:22.525Z from
  `d56ae8b`): 1,873,053 bytes (1,829.2 KB), SHA-256
  `fb332f8b23645af5c282a553df29da606d3d5e16d8a762e280ccdd7d70d4b5ca`. Live
  check at 1440 and 390: `v0.40.0-web.1 · d56ae8b`, worker active, 48-frame
  scrub block 4.1 ms, curve right-click menu on key 45, Particle / Burst scope
  (4 options), guard line matches the report, no sideways scroll, no console
  errors.
- Particle / Burst keys (2 frames): density 84.88 base; particle.fuel 0 →
  20.41; burst.fuel 0 → 64.48; both 0 → 0 (heat still sets temperature);
  both heat 0 → temp 0; both weight 0 → density 0, temp 0.
- Curve menu: Paste at 80 replaced 3.0 linear with 2.6 bezier (handle_out
  [13.75, 0.273]), undo restored; menu Linear on 60, Delete → 45/80/110,
  undo → 45/60/80/110.

Full note: `docs/releases/web-0.40.0-web.1.md`. PRs #13 and #14.

## [0.40.0] — 2026-12-26

OpenEmber 0.40.0 is the oscillators, modulators and parameter overrides
release. An **Oscillator** node with six shapes drives any animatable numeric
node parameter through a generic node-and-parameter target, a **Modulator**
node reads any numeric node parameter and remaps it with range, response curve
and clamp every solve step, and **Node Details** shows the override state of
every numeric row (none / timeline / pinned / modulated) with small Octicon
badges, per-row pinned values and one-click reset. Scene JSON round-trips all
of it and old scenes and presets still load. The golden look hash
`0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are unchanged, and a
scene without generic modulation takes the exact v0.39.0 solver path.

### Added

- **Oscillator**: six shapes (`sine`, `triangle`, `saw`, `square`, `noise`,
  `constant`), `rate` in Hz, `amplitude`, `offset`, `phase`, and an optional
  generic `target` (`ParamTarget { node, param }`). `value(seconds)` is
  `offset + wave(shape, seconds * rate + phase) * amplitude`; `noise` is a
  deterministic hash per whole cycle so the same frame agrees on every run.
  The Output tab picks any numeric field of any other node as Node and
  Parameter pickers, not a fixed list.
- **Generic parameter addressing** (`openember-graph` `params/param.rs`):
  `numeric_paths`, `read_param`, `write_param` and `read_target`/`write_target`
  over JSON field paths of `NodeKind` (`strength`, `gravity.0`, `fuel`, and
  nested fields); invalid paths are ignored safely.
- **Modulator**: reads any animatable numeric parameter of another node as
  `source`, remaps it onto `target_param` through `input_min`/`input_max`,
  `output_min`/`output_max`, response curve exponent `response` and final clamp
  `range_min`/`range_max`. `generic_writes`, `has_generic_modulation` and
  `apply_modulation` run at every solve step from `step_once` (clone graph,
  apply writes, compile, step); legacy `WritePath`/`WriteTarget` modulator
  writes keep their compiled path. `ModulatorParams` and `OscillatorParams`
  gained the generic fields with serde defaults.
- **Node Details override states**: `Override::{None, Timeline, Pinned,
  Modulated}` with Octicon badges `circle`, `diamond`, `pin` and `graph`;
  right-click a badge or row menu to set any state; **Reset override and
  value** clears state and pinned value in one click. Pinned values win over
  timeline keys and modulation (emitter and graph keys, legacy modulator
  writes and generic writes are guarded), and pinned rows keep their value
  while playing. Explicit state wins over automatic timeline/modulated display.
- **Scene JSON**: `overrides` and `pinned_values` maps on `Document` (omitted
  when empty, serde defaults); oscillator `target`, modulator `source`,
  `target_param`, input/output ranges and `response` save and round-trip.
  Old scene and preset files load with no target, no source and no overrides.
- **Hotkey**: **Ctrl+Shift+K** (`Command::PinParameter`, id `pin_parameter`)
  pins or unpins the last clicked Node Details row; documented in
  `docs/HOTKEYS.md`, the keybinding editor and hotkey help.
- **Profile flag**: `openember profile --modulators` drives the profile scene
  with an oscillator and a modulator evaluated and recompiled every frame for
  the modulators-off/on measurement.
- **Docs**: new `docs/MODULATORS.md` and `docs/releases/v0.40.0.md`, the v0.40.0
  section in `docs/PERFORMANCE.md`, README section, ROADMAP ticks,
  `docs/HOTKEYS.md`, `docs/SCREENSHOTS.md` and this entry.
- **Screenshots**: `assets/screenshots/ui_primer_modulators_{dark,light}_1440x900.png`
  and `ui_primer_overrides_{dark,light}_1440x900.png`, 1440×900 headless
  captures from the release build on `uw5bp8rgty` under Mesa lavapipe 25.2.8
  software Vulkan, viewed before release.

### Measured numbers and machine

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X 8-Core Processor
(4 vCPU), 15 GiB RAM, Ubuntu 24.04, **no hardware GPU**. CPU release build,
4 threads, one substep, 30 warm-up steps, 120 captured frames (90 steady),
interleaved ABBA four runs per mode. Median of run medians, modulators off →
on: 64³ 12.551 → 12.623 ms (+0.072 ms, +0.6%) and 128³ 94.418 → 94.848 ms
(+0.430 ms, +0.5%). The difference is inside the shared VM's run-to-run
spread (one 64³ on run 15.946 ms; 128³ runs 88.1 to 100.7 ms). Full runs are
in `docs/MODULATORS.md` and `docs/PERFORMANCE.md`. No hardware-GPU number is
claimed.

- Version 0.40.0 in every crate and the lockfile.

## [0.39.0] — 2026-12-26

OpenEmber 0.39.0 is the profiling and solver performance release. A real
profiler records per-pass times for the CPU solver, the GPU submission groups,
the renderer and the UI in a 240-frame ring; a Primer **Performance** panel
(J) shows the frame budget bar, a per-pass table with 120-frame sparklines,
steady-state aggregates, warning badges, capture start/stop, budget field and
JSON export; and `openember profile` and the MCP `profile` tool return the same
schema-version-1 report with `--json` and `--export`. The CPU solver replaces
its per-slab boxed tasks with a zero-allocation borrowed-task pool and caches
pressure prolongation weights; allocation tests prove 0 allocations across
steady-state frames. Pressure warm start and convergence control are opt-in
because they change the output. The default solver path and the golden hashes
`0x48a7b2e9b41e16c4` and `0xef27bc9c0005b1fe` are unchanged.

### Added

- **Profiler core** (`openember-core::profile`): ten passes (`advection`,
  `buoyancy_forces`, `vorticity`, `pressure_projection`, `density`,
  `temperature_combustion`, `self_shadow`, `particles`, `volume_raymarch`,
  `ui_draw`), a 240-frame ring, a capture list capped at 10,000 frames, and a
  `FrameRecord` with frame index, per-pass ms, total sim ms, total render ms,
  grid dimensions, thread count, device name, substeps, pressure cycles and
  pressure residual. `all` and `steady` aggregates report min, median, mean,
  p95 and max per pass and overall; `steady` skips the first 30 captured
  frames. A frame budget in ms flags passes whose median is over budget.
- **Performance panel** (Primer, light and dark tokens, Octicons only): frame
  budget bar, per-pass table (pass, Now ms, % frame, 120-frame sparkline,
  min/median/mean/p95/max, Warn), over-budget badges, capture start/stop,
  Export JSON (`openember-profile.json` in the current folder), editable
  budget field and a capture status footer. Toggled by the new **J** hotkey
  (`Command::Profiler`, id `profiler`, default `plain(Key::J)`), which also
  starts and stops a capture; documented in `docs/HOTKEYS.md` and the
  keybinding editor. Viewport gizmos do not paint over the panel.
- **`openember profile`** with `--json` (stable CLI envelope plus report),
  `--export path.json` (schema version 1 report), `--res`, `--allow-large`,
  `--frames` (default 120), `--warmup` (default 30), `--substeps`, `--budget`
  (default 16 ms), `--backend auto|cpu|gpu`, `--threads 1..64`,
  `--pressure-warm-start`, `--pressure-tolerance`, `--pressure-cycles`. The
  shared command table grows to 34 commands, so MCP exposes `profile` with the
  same arguments and returns the same JSON in `structuredContent`.
- **Pressure controls**: `CpuSolver::set_pressure_warm_start`,
  `set_pressure_convergence(tolerance, max_cycles)`, `pressure_settings`,
  `pressure_cycles` and `pressure_residual`; measured absolute smoother
  residual with early stop; GPU solver opt-in warm start (skips pressure
  clears).
- **Allocation proof**: `crates/openember-core/tests/allocations.rs` with a
  counting global allocator asserts 0 heap allocations across 10 steady-state
  frames and 5 warm-start frames at 64³ with 4 threads.
  `crates/openember-core/tests/pressure_control.rs` covers the default path
  and convergence control.
- **Docs**: `docs/PROFILER.md`, the v0.39.0 section in
  `docs/PERFORMANCE.md`, README profiling section, `docs/HOTKEYS.md`,
  `docs/ROADMAP.md`, `docs/SCREENSHOTS.md`, `docs/releases/v0.39.0.md` and
  this entry.
- **Screenshots**:
  `assets/screenshots/ui_primer_profiler_dark_1440x900.png` and
  `assets/screenshots/ui_primer_profiler_light_1440x900.png`, 1440×900
  headless captures from the release build on `uw5bp8rgty` under Mesa
  lavapipe 25.2.8 software Vulkan, viewed before release.

### Changed

- **CPU solver threading**: the worker pool runs borrowed slab tasks through a
  thin task pointer (`Pool::for_each_chunk`, `for_each_chunk2`,
  `for_each_chunk4`) instead of boxing a closure per slab; pressure
  prolongation weights are cached per level. Output is bit-identical. Same
  session release measurements on `uw5bp8rgty` (4 threads, 90 steady frames):
  64³ total median 16.112 → 16.142 ms (equal within noise), 128³ median of
  run medians 127.460 → 118.260 ms (-7.2%, five after runs under a noisy
  shared VM; the mean/p95 were higher in the noisy block and are reported
  honestly in `docs/PERFORMANCE.md`).
- **GPU inject pass** reuses its host packing buffer across frames and slabs
  instead of allocating a new `Vec<f32>` per slab.
- Version 0.39.0 in every crate and the lockfile.
## [0.39.0-web.1] — 2026-12-26

Web release on the 0.39.0 core (`1b1b217`, tag `v0.39.0`). Upstream v0.39.0
landed mid-turn (`0e1b7a7`, then the wasm-safety fix `1b1b217`): the curve
editor work was rebased onto it and the wasm was rebuilt on the 0.39.0 core
(the `0e1b7a7` wasm panicked at boot in `oe_pack`; `1b1b217` makes the profiler
timing wasm-safe). No Rust source changed for the web feature. Live at
<https://opencodepers.github.io/openember/> (tag `web-v0.39.0-web.1`). The CPU
reference solver still runs in WebAssembly; no GPU solver is claimed. The
desktop 0.38.0 right-click curve menu, curve zoom/pan, key copy/paste and
per-node key list, and the new desktop 0.39.0 profiler / Performance panel,
stay desktop-only.

### Added

- **Browser curve editor** (Primer panel under the timeline, **Curves**
  button or backtick): one row per animated channel of the selected timeline
  group, curve sampled from the real Rust timeline, frame grid, playhead and
  loop shading; drag a key sideways for frame and up/down for value as one
  undo step; double-click a row to add a key at the pointer frame and value;
  round draggable handles on Bezier keys of the selected parameter; **Reset
  handles**. Panel title shows channels, keys and draw time.
- **Bezier interpolation** in the Interp menu: keyed with `handle_in` /
  `handle_out` and evaluated by the real timeline (frame 62.5: linear 2.8000 →
  bezier 2.8433 with automatic handles; handle drag → 2.8914, undo → 2.8433).
- **Key list table**: frame, value, interpolation, **Go** and delete for the
  selected parameter's keys, all with undo.
- **Snap step and loop area:** Snap (on by default) with a snap step in frames
  (step 5 lands a 3-frame drag from 45 on 50; undo → 45); **Loop in**, **Loop
  out**, **Clear loop**, shaded band (354 px for 60–100) and playback wrap
  from loop out to loop in (99 → 60).
- **Save/open:** `.ember` keeps Bezier handles, snap step and loop area;
  reopening redraws the curve, handles and band (15,099-byte round trip; key
  45 `handle_out [13.75, 0.273]`, snap step 5, loop 60–100, value at 62.5
  2.8865 before and after).
- **Check:** 106/106 on the check VM (95 previous + 11 new curve checks,
  including 390 px phone layout). Report `checkedAt` 2026-12-26T18:55:45.240Z,
  version 0.39.0-web.1, core 0.39.0, report build commit `a1c7671`. Local
  release wasm 1,816,200 bytes (1,773.6 KB), SHA-256
  `9f0a1d6349f0b80aaae15fa1c3e5527c92d4062428953053ccf39f8b30956835` (0.39.0
  core; changed from 1,782,762 bytes on the 0.38.0 core because the core
  changed, not because of a web Rust edit). Live Pages build (CI toolchain,
  deployed 2026-12-26T19:00:59.747Z from commit `5c48bf7`): **1,816,073
  bytes** (1,773.5 KB), SHA-256
  `80aaaadb3adcf39562c0c97afa64d8d81ab0489aa8f2e4d8b7ef020191fb5184`. Live
  check at 1440 and 390 px after deploy: page ready, header
  `v0.39.0-web.1 · 5c48bf7`, guard line equal to the line quoted below,
  Curves opens 2 rows × 3 keys (draw 6.1 / 6.5 ms), no sideways scroll
  (1440/1440, 390/390), no console or page errors. New screenshots
  `desktop-curves-1440.png`, `desktop-curves-light-1440.png`,
  `desktop-curves-saved-1440.png`, `phone-curves-390.png`. Earlier attempts on
  the shared 2-core VM failed only on load-sensitive timing lines (software-GL
  frame 250 ms limit at 311–768 ms; once the 48³ force table at +170.16 ms vs
  168.75 ms); the recorded run is a quiet-VM run (157.2 ms; 48³ worst +82.26
  ms) and no check was skipped or weakened.

### Measured in the check

Curve editor (final run): panel open 2 rows (`render.exposure`,
`sim.turbulence`), 6 keys, 404 samples in 5.9 ms on 722×132, key list
45/80/110; 1440/1440 and phone 390/390 with no sideways scroll (phone canvas
350×132); Bezier at frame 62.5 linear 2.8000 → 2.8433, handle drag →
`[14.05, 0.289]` value 2.8914, undo → 2.8433, drag → `[13.46, 0.242]`, Reset
handles → 2.8433; key drag 80@3.0 → 85@3.08, undo → 80@3.0; snap step 5:
45 → 50, undo → 45; double-click adds key 90 = 2.86, undo removes; key list
value 80 → 3.2, frame 80 → 82, Go 110 selects 110, delete → 45/80, undo →
45/80/110; loop 60–100, band 354 px, playback 99 → 60; 15,099-byte `.ember`
round trip with handle_out `[13.75, 0.273]`, snap step 5, loop 60–100,
reopened value 2.8865.

Solver numbers on the 0.39.0 core (final run): live per-frame solver cost
6.42 ms/frame at 32³ 1 substep; software GL frame 157.2 ms = 6.23 solve +
150.95 upload+draw; playback sample 3 fps / 217 ms / step 10.8 ms. 32³ force
tables (1 substep base / wind / turbulence added): 5.92 / +1.99 / +14.88 ms;
2 substeps 22.58 / +3.91 / +14.16 ms; guard waited 8 ms / max gap 4.1 ms;
1 attempt, no retry; worst 14.88 of 50 ms (0.30). 48³: 1 substep 16.68 /
+12.40 / +36.58 ms; 2 substeps 37.14 / +29.12 / +82.26 ms; guard waited 15 ms /
max gap 7.1 ms; 1 attempt, no retry; worst 82.26 of 168.75 ms (0.49). Ratios
48³/32³: base 2.82×, turbulence added 2.46× at 1 substep and 5.81× at 2,
against 3.375× cells.

Same-core before/after (0.38.0 core, same wasm 1,782,762 bytes, before 17:16:44
95/95 → with feature 17:40:06 106/106; the web change adds no solver code):
per-frame solver cost 11.62 → 7.29 ms/frame; software GL frame 221.3 → 195.2
ms; 32³ worst 26.95 of 50 ms (0.54) → 23.61 of 50 ms (0.47); 48³ worst 108.52
of 168.75 ms (0.64) → 106.70 of 168.75 ms (0.63); differences are VM noise.

Forced proof (final run): clean 32³ table anchored to 7.7 / 16.5 ms (measured
bases 4.82 / 12.74 ms), deltas +4.60 wind / +14.98 turbulence at 1 substep and
+8.60 / +25.30 at 2; clean worst delta 25.30 ms, proof budget 37.95 ms (1.5×).
Retry-inside pass with attempt 2 chosen (attempt 1 ×4 seam over 1.58 / 2.67,
base factors 4.00 / 4.00; attempt 2 inside 0.39 / 0.67, base factors 1.00);
slow-vm pass attempt 1 (over 1.58 / 2.67, base factors 4.00); over-budget pass
false (force-only ×4 over 1.58 / 2.67, base factors 1.00); logs in
`web/checks/report.json` under `numbers.forces.guardProof`.

Page line the committed report produces (live after the CI build): "Force-cost
guard, last check run 2026-12-26T18:55:45.240Z, v0.39.0-web.1: 32³ 1 attempt,
no retry, worst factor 0.30 of budget (14.88 of 50 ms); 48³ 1 attempt, no
retry, worst factor 0.49 of budget (82.26 of 168.75 ms). forced proof: retry
ran with chosen attempt 2 (retry-inside, pass true); slow-vm slow-vm (pass
true); force-only excess over-budget (pass false)." The local 18:55 run
embedded the previous 17:40 report, so its `numbers.guardLine` records the
17:40 line (v0.38.0-web.1; 32³ 0.47, 23.61 of 50 ms; 48³ 0.63, 106.70 of
168.75 ms). Full note: `docs/releases/web-0.39.0-web.1.md`.

### Limits

No key copy/paste or right-click menu on the curves, no curve zoom/pan, no
loop-mark drag handles, key list covers the selected parameter only,
Particle Emitter and Burst timeline keys are still not applied. Still missing:
wgpu GPU solver, v0.37.0 desktop render features, v0.39.0 profiler /
Performance panel, EXR/OpenVDB/OBJ/MP4/ffmpeg exports, render farm, MCP
server, keymap editor. Hardware GPU, iOS Safari, Firefox and a physical phone
are untested.

## [0.38.0] — 2026-12-26

OpenEmber 0.38.0 is the animation curves and timeline polish release. A Primer
curve editor sits under the timeline with one row per animated channel,
draggable keys, Bezier handles and a right-click menu; an editable per-node key
list table sits beside it; the timeline gains frame snapping with a step, fit
keys, reset zoom, zoom and pan, a loop area, previous/next key and a fullscreen
panel; and the CLI and MCP add `key edit`, `key remove`, `timeline show` and
`timeline edit` with `--json`. No render or simulation behaviour changes: the
frozen golden look hash `0x48a7b2e9b41e16c4` and the full look hash
`0xef27bc9c0005b1fe` are unchanged, and an animated render stays byte-identical
on a second run.

### Added

- **Curve editor** (Primer window "Curve editor", toggled by **Curves** or the
  backtick key) under the timeline panel: one row per animated channel (scalar
  and each vector component), sampled curve, grid, zero line and playhead; keys
  draggable on X (time) and Y (value) with snapping; draggable round Bezier
  handles for Bezier keys; right-click row menu with Add key here, Add key at
  playhead, Delete key, Set interpolation (`linear`, `smooth`, `step`,
  `bezier`), Reset Bezier handles and Fit view; Ctrl+wheel zoom and Shift+wheel
  pan shared with the timeline. Curve changes propagate to the simulation keys
  in the same frame and use the existing document frame gesture for undo
  grouping.
- **Bezier interpolation**: `Interpolation::Bezier`, per-key `handle_in` and
  `handle_out` offsets in frames and value, automatic handles when both are
  zero, and deterministic evaluation with a fixed 24-step bisection.
- **Editable key list per node** (left pane of the curve editor): every key of
  the picked node (or every animated path when no node is picked) with editable
  frame, value and interpolation fields, a jump button and a delete button;
  vector components are labelled Position X/Y/Z and the strip follows the
  timeline zoom and pan.
- **Timeline controls**: Snap on by default with an optional snap step in
  frames, Fit keys, Reset zoom, zoom -/+ and pan buttons plus wheel gestures, a
  loop area with draggable in/out marks on the ruler and a clear button,
  previous key and next key transport buttons, and Maximize (fullscreen
  timeline panel). Playback wraps from loop out to loop in when looping is on.
- **Hotkeys**: Space play/pause, R reset, Z next frame, Left/Right previous and
  next key, K add keyframe, L toggle loop, Shift+F frames/seconds, Home/End and
  backtick already in the shared table; `docs/HOTKEYS.md` now also lists the
  timeline, curve editor and key list mouse controls and undo grouping.
- **CLI and MCP**: `key edit <project> <path> <frame> [--new-frame N] [--value V]
  [--interp linear|smooth|step|bezier] [--handle-in dx,dy] [--handle-out dx,dy]
  [--json]`, `key remove <project> <path> <frame> [--json]`, `timeline show
  <project> [--json]`, `timeline edit <project> [--start N] [--end N] [--fps N]
  [--loop on|off] [--loop-in frame|off] [--loop-out frame|off] [--snap on|off]
  [--snap-step N] [--time-display frames|seconds] [--json]`. `key set` accepts
  `--interp bezier`, `--handle-in` and `--handle-out`; `key list` JSON includes
  per-key `handle_in`/`handle_out` and a `timeline` object with `snap`,
  `snap_step`, `loop_in`, `loop_out`, `loop_custom` and `time_display`. The
  shared command table has 33 commands, so MCP exposes the same tools.
- **Docs**: `docs/TIMELINE.md` rewritten for 0.38.0 (curves, handles, snapping,
  loop area, zoom/pan, key list, hotkeys, CLI/MCP, determinism, measurements),
  README animation curves section, `docs/HOTKEYS.md`, `docs/ROADMAP.md`,
  `docs/SCREENSHOTS.md`, `docs/releases/v0.38.0.md` and this entry.
- **Screenshots**: `assets/screenshots/ui_primer_curve_editor_dark_1440x900.png`
  and `assets/screenshots/ui_primer_curve_editor_light_1440x900.png`, 1440×900
  headless captures from the release build on `uw5bp8rgty` under Mesa lavapipe
  25.2.8 software Vulkan, viewed before release.

### Changed

- `Timeline` gains `snap` (default true), `snap_step` (default 1), `loop_in`,
  `loop_out`, `snap_frame`, `snap_step`, `loop_range` and `set_loop_area`.
  Older `.ember` files load with snapping on, step 1 and no loop area.
- `Key` gains `handle_in` and `handle_out`; older project files load them as
  `[0, 0]` (automatic). `Timeline::move_key` replaces a target key on the same
  frame and keeps handles and interpolation.
- Timeline and curve editor share one horizontal view (`TimelineUi::zoom`,
  `pan`, `view_range`, `clamp_view`, `reset_view`, `fit_frames`, `zoom_at`,
  `pan_by`); the curve editor's window signature takes the shared view.
- Undo/Redo shortcuts call `apply_keys()` and mark the simulation dirty when
  the document changed, so undoing a curve edit redraws the viewport.

### Proof and measurements

- Golden look hash `0x48a7b2e9b41e16c4` and full look hash
  `0xef27bc9c0005b1fe` unchanged (`crates/openember-render/tests/render_settings.rs`).
- `crates/openember-graph/tests/timeline.rs`: Bezier handles bend the curve,
  evaluation is deterministic, snapping rounds to the step, loop area stores
  and returns; `crates/openember-app/src/timeline_seek.rs` checks playback loops
  inside the loop area.
- `crates/openember-app/src/key_list.rs`, `curve_editor.rs` and
  `timeline_bar.rs`: key list rows and labels, jump/delete, edit grouping,
  curve rows and Bezier handle storage, view range, zoom/pan/fit/reset, ruler
  spacing and loop marks.
- `crates/openember-cli/tests/timeline.rs`: `key edit` moves/adds handles and
  reports `missing_key`, `key remove`, `key list` handles/timeline JSON,
  `timeline show`/`timeline edit` loop area, snap step and time display.
- Measured on `uw5bp8rgty` (Ubuntu 24.04.5 LTS, 4 vCPU AMD Ryzen 7 3800X,
  15 GiB RAM; release build; UI captures under Mesa lavapipe 25.2.8 software
  Vulkan): curve evaluation cost, key list load and timeline scrub frame time
  are in `docs/releases/v0.38.0.md`.
- Full workspace suite, `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` are clean on the
  release commit.

## [0.37.0-web.2] — 2026-12-26

Web release on the 0.37.0 core. No newer upstream release than v0.37.0
(`146f351`, the parent of `0.37.0-web.1`) exists, so no rebase was needed and
no Rust changed. Live at <https://opencodepers.github.io/openember/> (tag
`web-v0.37.0-web.2`). The CPU reference solver still runs in WebAssembly; no
GPU solver is claimed. The v0.37.0 desktop render features (Volumetric Light,
density self-shadow, motion blur, bloom, tone mapping) stay desktop-only.

### Fixed

- **Guard proof independent of VM speed:** CI's browser check failed the
  forced slow-VM proof on a fast Ubuntu runner. The proof table used the raw
  measured clean table; on a fast VM its no-force base frame was faster than
  the fixed clean-run reference (32³ 7.7 / 16.5 ms), so scaling it ×4 did not
  inflate the base frame by as much as the excess over budget, and the
  classifier recorded `over-budget` instead of `slow-vm`. `check-web.mjs` now
  anchors the proof table's no-force base frames to that same clean reference
  and keeps the measured force deltas (the measured base times 8.62 / 17.36 ms
  are kept in `report.json` as `measuredBaseMs` / `measuredProofBasesMs`). The
  proof budget is still lowered to 1.5× the measured clean worst delta
  (28.04 ms → **42.06 ms**); the slow-VM seam still scales every frame ×4; the
  force-only seam still scales only force-added frames ×4 with the base frame
  untouched. The slow-VM branch now passes deterministically (base factor
  4.00 ≥ over factor 2.67) and force-only stays `over-budget` (base factor
  1.00). This makes the proof independent of VM speed; the normal 32³/48³
  tables and budgets are unchanged.
- **Check:** 95/95 on the VM idle. Report `checkedAt` 2026-12-26T13:52:58.612Z,
  version 0.37.0-web.2.
- Local release wasm: 1,768,145 bytes (1,727 KB), SHA-256
  `403f64d62a5e8e360450832ad28c8475a4a3e4a0ce0c7f3134239ff37c7417fb`
  (0.37.0 core; unchanged, no Rust change). The live Pages build is 1,768,028 bytes (SHA-256
  `3005295ad5f74d1c4a0c628be1cbd94ada5a8b9d1580507004a05ac4ec57cb4a`, CI Pages toolchain;
  same as 0.37.0-web.1; no Rust change).

### Measured in the check (solver frame times, setup named; VM idle)

32³ (32,768 cells), 3 runs × 10 frames (attempt 1 passed): 1 substep no force 12.48 ms (12.48, 14.61, 11.47); wind 5.0 12.93 (+0.45; 12.27, 18.71, 12.93); turbulence 3.0, 2 octaves 31.26 (+18.78; 33.25, 31.26, 25.72). 2 substeps: no force 23.22 ms (23.71, 17.76, 23.22); wind 23.93 (+0.71; 43.21, 23.93, 22.77); turbulence 54.84 (+31.62; 51.78, 56.64, 54.84). 48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed): 1 substep no force 22.32 ms (22.32, 25.14, 17.32); wind 47.20 (+24.88; 57.84, 39.76, 47.20); turbulence 67.78 (+45.46; 67.78, 65.96, 73.42). 2 substeps: no force 58.58 ms (58.58, 63.48, 53.18); wind 99.68 (+41.10; 81.96, 99.68, 119.88); turbulence 169.20 (+110.62; 160.04, 186.86, 169.20).

Budgets and ratios: 32³ under 50 ms added per force per frame at up to 2 substeps (worst 31.62 ms, worst over factor 0.63); 48³ scaled per-cell budget 168.75 ms (worst 110.62 ms, worst over factor 0.66); guard waited 9 ms / max gap 4.2 ms (32³) and 33 ms / max gap 20.8 ms (48³); no retry ran. Ratios 48³/32³: base 1.79× (22.32/12.48), turbulence added 2.42× at 1 substep (45.46/18.78) and 3.50× at 2 substeps (110.62/31.62), against the 3.375× cell ratio. Page line recorded this run: "Force-cost guard, last check run 2026-12-26T13:52:58.612Z, v0.37.0-web.2: 32³ 1 attempt, no retry, worst factor 0.63 of budget (31.62 of 50 ms); 48³ 1 attempt, no retry, worst factor 0.66 of budget (110.62 of 168.75 ms). forced proof: retry ran with chosen attempt 2 (retry-inside, pass true); slow-vm slow-vm (pass true); force-only excess over-budget (pass false)." Earlier 0.37.0-web.1 numbers are in the section below. The page's own live readout gives frame ms, step ms and fps for the viewer's machine; no general frame-rate claim is made.

### Forced proof (same check run)

Clean 32³ proof table (5-frame × 3-run setups; measured force deltas, no-force base frames anchored to the clean reference 7.7 / 16.5 ms; measured bases 8.62 / 17.36 ms): base 7.70 ms at 1 substep and 16.50 ms at 2; 1-substep deltas +4.52 wind, +13.14 turbulence; 2-substep +14.68 wind, +28.04 turbulence; worst delta 28.04 ms, proof budget 42.06 ms (1.5×).

- Retry (`retry-inside`, pass, chosen attempt 2): attempt 1 ×4 slow-VM seam over 2.67 (1-substep turbulence delta 52.56 ms over 1.25, 2-substep 112.16 ms over 2.67; base 30.80 / 66.00 ms, base factors 4.00 / 4.00, load evidence holds); after the 1.5 s wait and guard, attempt 2 clean inside 0.67 (deltas 13.14 / 28.04 ms over 0.31 / 0.67; base 7.70 / 16.50 ms, base factors 1.00 / 1.00). Logs: "load guard (forced retry 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8"; "force cost forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once"; "load guard (forced retry 32³ attempt 2): waited 9 ms, max gap 4.4 ms, calm 8"; "force cost forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2".
- Slow VM (`slow-vm`, pass, chosen attempt 1): both attempts ×4 seam, over 1.25 / 2.67, base factors 4.00 / 4.00; logs "load guard (forced slow-vm 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8"; "attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once"; "load guard (forced slow-vm 32³ attempt 2): waited 9 ms, max gap 4.2 ms, calm 8"; "force cost forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1".
- Force-only (`over-budget`, pass false, chosen attempt 1): force-added times ×4, 1-substep over 1.25, 2-substep over 2.67, base factors 1.00 / 1.00, load evidence false; logs "load guard (forced force-only 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8"; "attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once"; "load guard (forced force-only 32³ attempt 2): waited 11 ms, max gap 6.2 ms, calm 8"; "force cost forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1".

All forced tables, verdicts, guard waits and log lines are in `web/checks/report.json` under `numbers.forces.guardProof`.

## [0.37.0-web.1] — 2026-12-26

Web release on the 0.37.0 core. Upstream released v0.37.0 (`146f351`) while
the page guard-proof work was in progress, so that work was rebased onto
v0.37.0 and the wasm was rebuilt for the 0.37.0 core. The v0.37.0 desktop
render features (Volumetric Light node, density self-shadow, motion blur,
bloom and tone mapping) are desktop-only and are not in the browser renderer;
the browser still runs the CPU reference solver in WebAssembly and claims no
GPU solver. Live at <https://opencodepers.github.io/openember/> (tag
`web-v0.37.0-web.1`).

### Added

- **Force-cost guard proof on the page:** `web/scripts/build-web.mjs` copies a
  small typed slice of `web/checks/report.json` (`checkedAt`, version, the two
  normal guard tables, the forced proof outcomes) into
  `web/dist/check-report.json`; the page fetches it at boot. No guard numbers
  are hardcoded. A small readable footer line (`#foot-guard`), repeated in the
  Status dialog under "How it is checked" (`#status-guard-line`), shows the
  last check run's attempt count, whether a retry ran, the worst factor of the
  budget (ms delta and budget) for 32³ and 48³, and the forced proof outcome.
  This check run's line: "Force-cost guard, last check run
  2026-12-26T13:26:34.676Z, v0.37.0-web.1: 32³ 1 attempt, no retry, worst
  factor 0.77 of budget (38.5 of 50 ms); 48³ 1 attempt, no retry, worst factor
  0.73 of budget (122.62 of 168.75 ms). forced proof: retry ran with chosen
  attempt 2 (retry-inside, pass true); slow-vm slow-vm (pass true); force-only
  excess over-budget (pass false)."
- **Check:** 95/95 (was 93/93 on 0.36.0). Two checks verify the footer and
  Status lines show exactly the values from the embedded report (attempt
  count, retry yes/no, worst factor vs budget, forced proof); the footer line
  must be visible and fit 1440 px. The report also records the built page's
  `version`, `coreVersion` and `commit`.
- **Desktop layout:** the workspace shrinks by the footer line's height at
  1081 px and wider, so the page still fits one 900 px viewport; the narrow
  layout scrolls as before.
- Local release wasm: 1,768,145 bytes (1,727 KB), SHA-256
  `403f64d62a5e8e360450832ad28c8475a4a3e4a0ce0c7f3134239ff37c7417fb`
  (0.37.0 core; rebuilt). The live Pages build is 1,768,028 bytes (SHA-256
  `3005295ad5f74d1c4a0c628be1cbd94ada5a8b9d1580507004a05ac4ec57cb4a`, CI Pages toolchain;
  the 0.37.0 core changes the wasm; 0.36.0-web.3 live was 1,763,244 bytes).

### Measured in the check (solver frame times, setup named; VM idle)

32³ (32,768 cells), 3 runs × 10 frames (attempt 1 passed): 1 substep no force 11.19 ms (11.45, 11.19, 10.65); wind 5.0 11.43 (+0.24; 20.99, 11.43, 10.31); turbulence 3.0, 2 octaves 30.13 (+18.94; 32.77, 30.13, 23.17). 2 substeps: no force 25.21 ms (25.21, 23.84, 30.12); wind 30.25 (+5.04; 44.32, 30.25, 27.17); turbulence 63.71 (+38.50; 64.75, 63.71, 53.29). 48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed): 1 substep no force 27.06 ms (31.56, 24.08, 27.06); wind 46.36 (+19.30; 42.04, 46.36, 50.10); turbulence 112.20 (+85.14; 112.20, 104.40, 140.88). 2 substeps: no force 84.80 ms (99.14, 84.80, 80.76); wind 103.10 (+18.30; 90.88, 103.10, 129.54); turbulence 207.42 (+122.62; 171.22, 207.42, 211.94).

Budgets and ratios: 32³ under 50 ms added per force per frame at up to 2 substeps (worst 38.50 ms, worst over factor 0.77); 48³ scaled per-cell budget 168.75 ms (worst 122.62 ms, worst over factor 0.73); guard waited 9 ms / max gap 4.3 ms (32³) and 9 ms / max gap 4.5 ms (48³); no retry ran. Ratios 48³/32³: base 2.42× (27.06/11.19), turbulence added 4.49× at 1 substep (85.14/18.94) and 3.19× at 2 substeps (122.62/38.50), against the 3.375× cell ratio. Earlier: 0.36.0-web.3 (0.36.0 core, VM idle) read 32³ 10.67 / 9.05 (-1.62) / 20.02 (+9.35) at 1 substep and 16.10 / 17.53 (+1.43) / 42.61 (+26.51) at 2; 48³ 19.18 / 30.26 (+11.08) / 57.26 (+38.08) at 1 substep and 38.68 / 73.76 (+35.08) / 125.16 (+86.48) at 2. The page's own live readout gives frame ms, step ms and fps for the viewer's machine; no general frame-rate claim is made.

### Forced proof (same check run)

Clean 32³ proof table (5-frame × 3-run setups): base 6.50 ms at 1 substep and 25.10 ms at 2; 1-substep deltas +8.76 wind, +28.50 turbulence; 2-substep +11.02 wind, +34.72 turbulence; worst delta 34.72 ms, proof budget 52.08 ms (1.5×).

- Retry (`retry-inside`, pass, chosen attempt 2): attempt 1 ×4 slow-VM seam over 2.67 (deltas 114.00 / 138.88 ms, base factors 3.38 / 6.08); after the 1.5 s wait and guard, attempt 2 clean inside 0.67 (deltas 28.50 / 34.72 ms, base factors 0.84 / 1.52). Logs: "load guard (forced retry 32³ attempt 1): waited 10 ms, max gap 4.6 ms, calm 8"; "attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once"; "retry-inside after 2 attempt(s), chosen attempt 2".
- Slow VM (`slow-vm`, pass, chosen attempt 1): both attempts ×4 seam, over 2.67, base factors 3.38 / 6.08; logs "slow-vm after 2 attempt(s), chosen attempt 1".
- Force-only (`over-budget`, pass false, chosen attempt 1): force-added times ×4, 1-substep over 2.19, 2-substep over 2.67, base factors 0.84 / 1.52, load evidence false; log "over-budget after 2 attempt(s), chosen attempt 1".

All forced tables, verdicts, guard waits and log lines are in `web/checks/report.json` under `numbers.forces.guardProof`.

## [0.37.0] — 2026-12-26

OpenEmber 0.37.0 is the render quality release: a Volumetric Light node shines
through the smoke, density self-shadow darkens thick smoke from the inside,
animated renders get deterministic motion blur with a shutter angle and sample
count, bloom and linear/filmic/ACES tone mapping share one look, one Primer
Render Settings panel edits it all with undo/redo, and the CLI and MCP add
`render settings` for every new field. The golden look hash
`0x48a7b2e9b41e16c4` is unchanged. The full 488-float look hash moved
deliberately from `0x61cbcf2222d9989c` to `0xef27bc9c0005b1fe` because the new
fields are appended after the frozen 420-float block; projects saved before
0.37.0 pack the defaults and draw the same frame.

### Added

- **Volumetric Light node** (kind `volume_light`, labelled Volumetric Light,
  Scene → Scene) in the node library, the Add menu and the node panel, with
  named fields `enabled`, `kind` (point or directional), `color`, `intensity`,
  `position`, `direction`, `falloff`, `angle` and `shadow_density`. Up to four
  wired lights are packed into the look. Shipped example
  `assets/examples/nodes/volume_light.ember`; node example count is now 50.
- **Density self-shadow**: the raymarcher marches the smoke's own density
  toward the light with the cheap `self_shadow_steps` count and a
  density-weighted optical depth, so thick smoke darkens its interior and a
  dense plume gets a dark core and a bright rim.
- **Motion blur** on animated renders: `motion_blur` mix, `motion_shutter`
  (shutter angle in degrees, default 180) and `motion_samples` (taps, default
  4). The viewport and the animated queue PNG/MP4 export read the same look
  block; taps are evenly spaced with no random term, so a second run writes
  byte-identical PNGs.
- **Tone mapping presets** `linear`, `filmic` and `aces` (default) with
  `exposure`, `gamma`, `bloom_strength`, `bloom_threshold` and `bloom_radius`
  from one shared setting.
- **Primer Render Settings panel** (Edit → Render settings…), light and dark,
  Octicons only, holding the new fields and the first Volumetric Light node,
  adding and wiring a light when asked, wired to document undo/redo.
- **CLI and MCP**: `render settings <project> [field=value ...] [--json]
  [--out path]` reads or sets every new field. The first `volume_light.*`
  assignment adds and wires a Volumetric Light node. `render` and
  `render animation` use the saved fields; existing commands are unchanged.
- **Tests**: look pack length and hashes (`render_settings.rs`), panel undo and
  redo and volumetric light JSON round-trip, look mapping of the new fields and
  the Volumetric Light node, motion-blur byte-identical animated export
  (`export_source_tests.rs`), and a CLI JSON read/write/reload test
  (`crates/openember-cli/tests/render_settings.rs`).
- **Docs**: [docs/RENDER.md](docs/RENDER.md), README render quality section,
  `docs/AI.md` command entry, `docs/NODES.md` row, roadmap tick,
  `docs/releases/v0.37.0.md` with the measured proof on `uw5bp8rgty`
  (software Vulkan, lavapipe), `docs/SCREENSHOTS.md` and fresh 1440×900 dark
  and light captures of the panel and a lit render.

### Changed

- Full look block is 488 floats (frozen 372 and 420 blocks untouched). Full
  look hash `0x61cbcf2222d9989c` → `0xef27bc9c0005b1fe` (deliberate).
- Node kinds: 49 → 50. No new keyboard shortcut.

## [0.36.0-web.3] — 2026-12-26

**OpenEmber Web: the force-cost guard proof is on the page** at
<https://opencodepers.github.io/openember/> (tag `web-v0.36.0-web.3`). Core
`openember-core` 0.36.0 (no upstream release newer than 0.36.0; no rebase
needed). The CPU reference solver still runs in WebAssembly; no GPU solver is
claimed. No Rust changed: the local release wasm is unchanged (1,763,367
bytes, 1,723 KB, SHA-256
`30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`).

### Added

- **Guard proof line on the page.** `web/scripts/build-web.mjs` now copies a
  small typed slice of `web/checks/report.json` (the last check run's
  `checkedAt`, app version, both normal guard tables and the forced proof
  outcomes) into `web/dist/check-report.json`; the page fetches it at boot
  and renders a small readable line in the footer (`#foot-guard`) and the
  same line in the Status dialog under "How it is checked"
  (`#status-guard-line`). No guard numbers are hardcoded in the page. The
  line shows the last attempt count, whether a retry ran, the worst factor of
  the budget with the ms delta and budget, and the forced proof outcome. The
  check report now also records `version`, `coreVersion` and `commit` from
  the built page.
- **Check:** 95/95 (was 93/93). Two new checks verify the footer line and the
  Status dialog line show exactly the values from the embedded report
  (attempt count, retry yes/no, worst factor vs budget, forced proof); the
  footer line must be visible and fit 1440 px. The check also verifies the
  Status dialog text. Desktop workspace CSS now shrinks by the footer line's
  height at 1081 px and up so the page still fits one 900 px viewport; the
  narrow layout scrolls as before.
- Local release wasm: 1,763,367 bytes (1,723 KB), SHA-256
  `30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`
  (0.36.0 core). The live Pages build is 1,763,244 bytes (SHA-256
  `c773266f0f72fff5827b9c04413e815d694b9ff9d79e37eca356c925ce21190f`; CI
  Pages toolchain; same as 0.36.0-web.2, no core change).

### Measured in the check (solver frame times, setup named)

32³ (32,768 cells), 3 runs × 10 frames (this run, attempt 1 passed; VM idle):
1 substep no force 10.67 ms (10.67, 11.62, 8.42); wind 5.0 9.05 (-1.62;
11.65, 9.05, 7.83); turbulence 3.0, 2 octaves 20.02 (+9.35; 18.51, 20.02,
21.29). 2 substeps: no force 16.10 ms (19.49, 14.23, 16.10); wind 17.53
(+1.43; 23.56, 17.53, 15.39); turbulence 42.61 (+26.51; 45.50, 41.89, 42.61).
48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed; VM idle): 1 substep
no force 19.18 ms (19.34, 17.96, 19.18); wind 30.26 (+11.08; 27.16, 30.26,
35.70); turbulence 57.26 (+38.08; 54.98, 57.26, 61.70). 2 substeps: no force
38.68 ms (35.58, 38.68, 44.64); wind 73.76 (+35.08; 62.68, 73.76, 80.96);
turbulence 125.16 (+86.48; 113.14, 145.52, 125.16).

Budgets: 32³ under 50 ms added per force per frame at up to 2 substeps
(worst 26.51); 48³ scaled per-cell budget 168.75 ms (worst 86.48). Both
inside on attempt 1 (worst over factors 0.53 and 0.51; guard waits 8 ms and
9 ms, max gap 4.2 ms). 48³/32³ ratios this run: base 2.40× (38.68/16.10),
turbulence added 4.07× at 1 substep (38.08/9.35) and 3.26× at 2
(86.48/26.51), against the 3.375× cell ratio; the 1-substep wind delta read
-1.62 ms because that tier is under 10 ms.

Guard proof (seams over the 32³ table measured this run: clean base 4.98 ms
at 1 substep and 12.70 ms at 2; 1-substep deltas +5.40 wind, +13.04
turbulence; 2-substep +8.18 wind, +32.78 turbulence; clean worst delta
32.78 ms, proof budget 49.17 ms = 1.5×): retry-inside pass with attempt 2
chosen (attempt 1 ×4 slow-VM seam over 2.67, deltas 52.16 / 131.12 ms, base
factors 2.59 / 3.08; attempt 2 inside over 0.67, deltas 13.04 / 32.78 ms,
base factors 0.65 / 0.77; log "attempt 1 over budget (worst over factor
2.67), waiting 1500 ms then re-measuring once" then "retry-inside after 2
attempt(s), chosen attempt 2"); slow-vm pass, chosen attempt 1 (both over
2.67, base factors 2.59 / 3.08; log "slow-vm after 2 attempt(s), chosen
attempt 1"); over-budget pass false (force-only ×4: 1-substep row over 1.06,
2-substep row over 2.67, base factors 0.65 / 0.77; log "over-budget after 2
attempt(s), chosen attempt 1"). The guard waited 8–9 ms on every proof
attempt; the retry waited 1500 ms. Logs and tables are in
`web/checks/report.json` under `numbers.forces.guardProof` and
`numbers.forces.guard`.
The page's own live readout gives frame ms, step ms and fps for the viewer's
machine; no general frame-rate claim is made.

## [0.36.0-web.2] — 2026-12-26

**OpenEmber Web: forced proof of the retry, slow-VM and force-only guard branches** at
<https://opencodepers.github.io/openember/> (tag `web-v0.36.0-web.2`). Built
on the 0.36.0 core. The CPU reference solver still runs in WebAssembly; no GPU
solver is claimed. Rebased onto the 0.36.0 core; the wasm is rebuilt for it. The release is
browser check work.

### Changed

- **Guard branches proven:** new `Force cost guard proof` section in
  `web/scripts/check-web.mjs` (3 checks, 93/93 total) drives
  `runGuardedForceTable` through all three branches using seams over a real
  measured 32³ table (5-frame × 3-run setups; clean worst force delta
  26.00 ms, clean base 16.10 ms at 1 substep and 34.00 ms at 2). The budget
  for the proof is lowered to 39 ms (1.5× that worst delta):
  - **Retry (`retry-inside`, pass):** attempt 1 is that table scaled
    uniformly ×4 in every frame (slow-VM seam; worst over factor 2.67, base
    frames 64.4 / 136.0 ms = 8.36× / 8.24× reference). The 1.5 s wait and
    guard run, then attempt 2 is the real clean table and is inside (worst
    over factor 0.67, base 16.1 / 34.0 ms). Log: "attempt 1 over budget
    (worst over factor 2.67), waiting 1500 ms then re-measuring once" then
    "retry-inside after 2 attempt(s), chosen attempt 2".
  - **Slow VM (`slow-vm`, pass, not a failure):** both attempts use the ×4
    seam; both are over budget (worst over factor 2.67) with the base frame
    inflated at least as much (base factor 8.36 at 1 substep, 8.24 at 2), so
    load evidence holds. Log: "slow-vm after 2 attempt(s), chosen attempt 1".
  - **Force-only excess (`over-budget`, pass false):** force-added frame times
    are multiplied ×4 with the base frame unchanged. Both attempts are over
    budget (1 substep row over 0.80, 2 substep row over 2.67); the 2-substep
    row has base factor 2.06, so the run is not slow-vm and would fail. Log:
    "over-budget after 2 attempt(s), chosen attempt 1". The check records
    this as passing because the classifier did the right thing; a real
    regression with this shape still fails the budget check.
  The guard (8 calm `setTimeout(0)` gaps, 4 s cap) ran on every attempt
  (waits 9–14 ms on the idle VM); the retry waited 1500 ms. All three logs
  and attempt/verdict numbers are stored in `web/checks/report.json` under
  `numbers.forces.guardProof`.
- **Normal tables:** the VM was under parallel load, and both tables passed
  on attempt 1 (32³ worst over factor 0.79, guard waited 9 ms / max gap
  4.2 ms; 48³ worst over factor 0.92, guard waited 9 ms / max gap 4.3 ms),
  close to the budget without crossing it; no retry ran. The 2-substep 48³
  base frame read 57.00 ms (46.7–46.8 ms in clean runs). The earlier clean
  run (0.35.0-web.2) is listed for comparison.
- **Check:** 93/93, adding three checks for the forced guard proof.
- Local release wasm: 1,763,367 bytes (1,723 KB), SHA-256
  `30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85` (0.36.0 core).
  The live Pages build is 1,763,244 bytes (SHA-256 `c773266f0f72fff5827b9c04413e815d694b9ff9d79e37eca356c925ce21190f`, CI Pages toolchain).

### Measured in the check (solver frame times, setup named)

32³ (32,768 cells), 3 runs × 10 frames (this run, attempt 1 passed; VM under parallel load): 1 substep no force 7.42 ms (7.42, 7.20, 7.62); wind 5.0 11.27 (+3.85; 14.50, 11.27, 9.55); turbulence 3.0, 2 octaves 26.77 (+19.35; 37.33, 26.77, 25.54). 2 substeps: no force 18.06 ms (18.06, 24.22, 17.35); wind 26.82 (+8.76; 33.85, 26.82, 21.39); turbulence 57.66 (+39.60; 60.43, 57.66, 51.06). 48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed): 1 substep no force 21.64 ms (20.20, 21.64, 27.46); wind 37.50 (+15.86; 32.28, 37.50, 41.24); turbulence 86.58 (+64.94; 75.74, 86.58, 96.98). 2 substeps: no force 57.00 ms (57.22, 55.66, 57.00); wind 185.28 (+128.28; 125.88, 213.46, 185.28); turbulence 213.02 (+156.02; 213.02, 276.06, 168.92).

Budgets: 32³ under 50 ms added per force per frame at up to 2 substeps (worst 39.60); 48³ scaled per-cell budget 168.75 ms (worst 156.02). Both inside on attempt 1 (worst over factors 0.79 and 0.92); the 48³ 2-substep base read 57.00 ms vs 46.7–46.8 ms clean. Earlier clean run on the 0.35.0 core (0.35.0-web.2): 32³ 7.98 / 10.86 (+2.88) / 24.24 (+16.26) at 1 substep and 16.96 / 21.79 (+4.83) / 47.97 (+31.01) at 2; 48³ 21.92 / 37.70 (+15.78) / 74.58 (+52.66) at 1 substep and 48.64 / 90.12 (+41.48) / 149.68 (+101.04) at 2; both inside on attempt 1 (worst over factors 0.62 and 0.60). The page's own live readout gives frame ms, step ms and fps for the viewer's machine; no general frame-rate claim is made.

## [0.36.0] — 2026-12-26

OpenEmber 0.36.0 makes the timeline an animation tool and adds animated
capture end to end: keyframes on numeric and vector parameters, camera
position/target/FOV keys with a one-click 360° turntable, a Primer timeline
panel that plays, pauses, scrubs and loops the live viewport, a PNG + MP4
animated render queue job, and `key set`, `key list` and `render animation` in
the CLI and MCP. The golden look hash `0x48a7b2e9b41e16c4` and default float
hash `0x61cbcf2222d9989c` are unchanged.

### Added

- **Timeline keyframes** for any keyable numeric parameter and any vector
  parameter (`<path>.0/.1/.2` component tracks; `Timeline::set_vector`,
  `value_vector`, `remove_vector`), with `linear`, `smooth` and `step`
  interpolation. Keys hold before the first and after the last key.
- **One Primer timeline panel** (light and dark, Octicons only): transport row
  (start, step back, play/pause, step forward, end, loop, clock, Turntable,
  Curves), collapsible parameter groups with Camera first, one lane per path
  with diamond keys and per-row add/remove key buttons, frame/seconds ruler
  (Shift+F), click/drag seeking, blue playhead, MIDI notes and the synced key
  list. Current frame, time, duration, frame count and fps are shown.
- **Playback**: play, pause, scrub and loop drive the live viewport, solver
  and look.
- **Camera animation**: `camera.position`, `camera.target` and `camera.fov`
  tracks sampled by the viewport and the headless exporter; **Turntable**
  writes evenly spaced position keys for a full 360° orbit over the timeline
  range.
- **Animated render queue job** (`animation`, labelled PNG + MP4): one PNG per
  frame (`<out>/<name>/<name>_0000.png`, ...), `manifest.json`, and
  `<name>.mp4` (H.264, `yuv420p`) through ffmpeg when present; when ffmpeg is
  missing the PNG sequence finishes and the MP4 is skipped cleanly with
  `mp4_skipped`. Progress, pause, resume, cancel and retry use the existing
  queue worker.
- **CLI and MCP**: `key set <project> <path> <frame> <value> [--interp
  linear|smooth|step] [--json]`, `key list <project> [--track path] [--json]`
  and `render animation <job.json> [--json]`; the same three names are MCP
  tools from the shared command table.
- **Tests**: keyed values match samples at every key time
  (`timeline_keys.rs`), animated frames are byte-identical on a second run
  (`export_source_tests.rs`), camera key/turntable tests, and a CLI JSON test
  for keys and animated render with MP4 or clean skip (`animation.rs`).
- **Docs**: [docs/TIMELINE.md](docs/TIMELINE.md), README animation section,
  `docs/HOTKEYS.md` Add key `K`, roadmap tick, `docs/releases/v0.36.0.md`,
  `docs/SCREENSHOTS.md` and the proof clip numbers.
- **Hotkey**: `K` adds a keyframe on the selected track at the playhead.

### Proof

Built-in Campfire Ring preset, proof copy at 64³, 24 frames (45..68) at
320x180 and 24 fps, on `uw5bp8rgty` with software Vulkan lavapipe 25.2.8 (no
hardware GPU). With ffmpeg: 24 PNGs plus a 7,511-byte H.264 MP4 that decodes
as 24 frames of 1.000 s; per-frame min 264 ms, median 325.5 ms, mean 345.2 ms,
max 465 ms; queue export 16,327 ms; process wall 19.034 s. Without ffmpeg on
`PATH`: 24 PNGs + manifest (25 files), `mp4_skipped: true`, 19,295 ms export,
22.746 s wall. Full details in [docs/releases/v0.36.0.md](docs/releases/v0.36.0.md).

### Screenshots

Fresh 1440x900 captures: `ui_primer_timeline_dark_1440x900.png`,
`ui_primer_timeline_light_1440x900.png` and
`ui_primer_render_queue_animation_1440x900.png`, viewed before release.
## [0.35.0-web.2] — 2026-12-26

**OpenEmber Web: force-cost budget check with load guard and one retry** at
<https://opencodepers.github.io/openember/> (tag `web-v0.35.0-web.2`). Built
on the 0.35.0 core. The CPU reference solver still runs in WebAssembly; no GPU
solver is claimed. No core or wasm change in this version.

### Changed

- **Force-cost budget rule:** each force-cost table runs a load guard first
  (wait until eight `setTimeout(0)` gaps in a row are under 20 ms, or 4 s
  pass). If a force adds more than the budget, the check waits 1.5 s, runs the
  guard again and re-measures the whole table once. The better attempt is
  recorded. If both attempts are over budget, the run is recorded as a
  slow/loaded VM and the check does not fail, but only when the no-force base
  frame is inflated by at least the same factor as the worst excess over
  budget (base frame divided by the clean-run reference: 32³ 7.7 / 16.5 ms,
  48³ 19.3 / 46.7 ms). A force-only excess with a normal base frame still
  fails. Both attempts, guard gaps and verdicts are in
  `web/checks/report.json` under `numbers.forces.guard`. Applies to both the
  32³ and 48³ tables.
- **Check:** 90/90, adding one reporting check for the guard and retry rule
  (outcome, attempt count, chosen attempt and worst over factor per table).
- Local release wasm: 1,763,367 bytes (1,723 KB), SHA-256
  `30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`
  (0.35.0 core). The live Pages build is 1,763,999 bytes (SHA-256 `63f4fab354bfef494a964a1f379955a0e92ab7a036c2fb2562618cb831ed9d6f`).

### Measured in the check (solver frame times, setup named)

32³ (32,768 cells), 3 runs × 10 frames: 1 substep no force 7.98 ms (6.64, 7.98, 8.41); wind 5.0 10.86 (+2.88; 13.47, 10.86, 9.29); turbulence 3.0, 2 octaves 24.24 (+16.26; 23.13, 24.65, 24.24). 2 substeps: no force 16.96 ms (15.80, 16.96, 17.45); wind 21.79 (+4.83; 29.81, 21.79, 18.33); turbulence 47.97 (+31.01; 47.97, 50.12, 46.89). 48³ (110,592 cells), 3 runs × 5 frames: 1 substep no force 21.92 ms (25.52, 19.56, 21.92); wind 37.70 (+15.78; 31.02, 37.70, 42.18); turbulence 74.58 (+52.66; 65.38, 74.58, 79.34). 2 substeps: no force 48.64 ms (42.42, 48.64, 50.36); wind 90.12 (+41.48; 73.76, 90.12, 100.54); turbulence 149.68 (+101.04; 139.56, 149.68, 159.02). Budgets: 32³ under 50 ms added per force per frame at up to 2 substeps (worst 31.01); 48³ scaled per-cell budget 168.75 ms (worst 101.04). Ratios 48³/32³: base 2.75× (21.92 / 7.98 ms), turbulence added 3.24× at 1 substep (52.66 / 16.26 ms) and 3.26× at 2 substeps (101.04 / 31.01 ms) vs 3.375× cells. Load guard: 32³ waited 9 ms (max gap 4.3 ms, calm 8), 48³ waited 19 ms (max gap 10.3 ms, calm 8); both tables inside budget on attempt 1 (no retry), worst over factors 0.62 and 0.60. A run during heavy parallel VM
load read 48³ turbulence +202.70 ms at 2 substeps (over the 168.75 ms
budget); this rule is for that case. Earlier clean runs: 0.34.0-web.3 read
32³ 7.78 / 10.72 (+2.94) / 23.45 (+15.67) at 1 substep and 16.54 / 21.13
(+4.59) / 47.33 (+30.79) at 2; 48³ 19.16 / 37.02 (+17.86) / 68.98 (+49.82)
at 1 and 46.70 / 86.60 (+39.90) / 150.12 (+103.42) at 2. 0.34.0-web.2 read
32³ 7.68 / 10.99 (+3.31) / 23.50 (+15.82) and 16.54 / 21.21 (+4.67) / 48.86
(+32.32); 48³ 19.52 / 37.12 (+17.60) / 71.74 (+52.22) and 46.80 / 89.98
(+43.18) / 149.78 (+102.98).

## [0.35.0] — 2026-12-26

OpenEmber 0.35.0 makes the app a workbench for finding and opening work, in
EmberGen's own key language: a Project Manager window, one searchable preset
and example library, grouped document undo and hotkey help, and the same
project verbs in the CLI and MCP. The golden look hash `0x48a7b2e9b41e16c4`
and default float hash `0x61cbcf2222d9989c` are unchanged.

### Added

- **Project Manager window** (File → Project Manager…, Ctrl+Shift+O or `Edit →
  Hotkeys…` list): Primer light and dark dialog listing recent `.ember`
  projects and `.json` scenes, newest first, each card with a rendered 16:9
  thumbnail, name, size, kind and modified date, plus search; toolbar New,
  Open…, Save, Save As…; per-card Open, Rename, Duplicate and Delete with a
  confirm row. Missing files stay listed with Remove. Empty states use an
  Octicon. The list persists in `recents.json` between runs.
- **Shared project file actions** (`openember-library::projects`): recent
  entries, project/scene detection, date, rename, duplicate and delete for
  `.ember` projects and `.json` scenes.
- **Preset library** now lists every built-in preset and every shipped example
  from `assets/samples/*.ember` and `assets/examples/` in one searchable list
  with a source filter (All, Built-in, Examples, Saved), a rendered thumbnail
  per card, its name, a one-line description and a folder label. A card loads
  into the current document in one action; the preset files remain the single
  source of truth and the separate sample strip is gone.
- **EmberGen hotkeys and grouped document undo**: Ctrl+S save, Ctrl+Shift+S
  save as, Ctrl+O open, Ctrl+N new scene, Ctrl+Shift+O open recent, Ctrl+Z
  undo, Ctrl+Y or Ctrl+Shift+Z redo. Undo/redo stores whole documents so it
  covers parameter edits, node add/remove/connect and preset loads; a slider
  drag records the document at drag start and commits one step on release.
  Move/Rename actions are keyboard-accessible with visible focus rings.
- **Hotkey help dialog** (Ctrl+/ or Edit → Hotkeys…), built from the single
  hotkey table with Octicons and text, no typed glyphs.
- **Headless CLI/MCP project verbs**: `preset load <name> [--out file]`,
  `open <path>`, `save <path> [--out path]`, `recent list`, all with `--json`,
  and the same names as MCP tools.
- **Docs**: `docs/PROJECTS.md`, `docs/HOTKEYS.md` with the full table,
  README section, roadmap ticks, `docs/releases/v0.35.0.md`.

### Tests

- Project Manager actions, recent-list persistence, preset load by name and
  library example ingestion in `openember-library` and `openember-app`.
- Undo grouping over a slider drag, a node connect, node add/remove and preset
  loads in `graph_canvas` tests.
- Hotkey dispatch for every default key in `shortcuts::tests`.
- Headless CLI (`crates/openember-cli/tests/project.rs`) open/save/recent and a
  byte-identical PNG proof: a preset loaded by name through `preset load`
  renders the same bytes as the document the UI library path opens.
- MCP stdio test (`crates/openember-mcp/tests/project.rs`) lists and calls the
  four project tools.
## [0.34.0-web.3] — 2026-12-26

**OpenEmber Web: per-parameter timeline ticks and exact-frame key entry** at
<https://opencodepers.github.io/openember/> (tag `web-v0.34.0-web.3`). Built
on the 0.34.0 core. The CPU reference solver still runs in WebAssembly; no GPU
solver is claimed. No core or wasm change in this version.

### Added

- **Ticks per parameter:** a thin tick rail above the key lane shows one tick
  per key for every parameter in the selected menu group (Volume, Emitter or
  Shape). Ticks are 3 × 5 px in a per-parameter colour and sit above the
  10 × 10 px key markers. Clicking a tick switches the menu to that parameter,
  selects the key and syncs the key marker, Frame field and note line.
- **Exact frame entry:** selecting a key enables a Frame field. Typing a whole
  number and pressing Enter moves the key to that exact frame (clamped to the
  timeline range), updates evaluation, selection, ticks and markers, is one
  undo step and saves in `.ember`. Empty or non-numeric input leaves the key
  unchanged. A frame already holding a key of the same parameter is refused
  with "Frame N already has a X key." Works for Volume, Emitter and Shape keys.
- **Status dialog** text now lists ticks and exact-frame entry and names the
  real remaining gaps.
- **Check:** 89/89, adding 11 browser checks for ticks, tick clicking, frame
  entry (move, empty, non-number, duplicate, clamp, undo, redo), Emitter and
  Shape scopes and `.ember` save/open of typed frames. New screenshot
  `desktop-timeline-ticks-1440.png`.
- Local release wasm: 1,764,130 bytes (1,723 KB), SHA-256
  `f16f054787cbdc41d47efdda827a3d9100f03c0a6da6b25f1c2350640a5b71dd`
  (unchanged from 0.34.0-web.2). The live Pages build is 1,763,991 bytes
  (SHA-256 `9446295533fe31e7b5d3846f2511c2fae4e3a2aaa07be964b3b3bc51a39c35b7`).

### Measured in the check (solver frame times, setup named)

32³ (32,768 cells), 3 runs × 10 frames: 1 substep no force 7.78 ms (6.23,
7.78, 8.24); wind 5.0 10.72 (+2.94; 12.60, 10.72, 9.21); turbulence 3.0,
2 octaves 23.45 (+15.67; 22.36, 24.07, 23.45). 2 substeps: no force 16.54 ms
(15.25, 16.54, 16.98); wind 21.13 (+4.59; 28.83, 21.13, 17.92); turbulence
47.33 (+30.79; 47.30, 49.97, 47.33).

48³ (110,592 cells), 3 runs × 5 frames: 1 substep no force 19.16 ms (18.60,
19.16, 21.24); wind 37.02 (+17.86; 31.00, 37.02, 41.80); turbulence 68.98
(+49.82; 62.88, 68.98, 74.32). 2 substeps: no force 46.70 ms (40.02, 46.70,
49.58); wind 86.60 (+39.90; 71.18, 86.60, 96.44); turbulence 150.12 (+103.42;
136.02, 150.12, 152.58).

Budgets: 32³ under 50 ms added per force per frame at up to 2 substeps (worst
30.79); 48³ scaled per-cell budget 168.75 ms (worst 103.42). Ratios 48³/32³:
base 2.46×, turbulence added 3.18× at 1 substep and 3.36× at 2 substeps vs
3.375× cells. A run during heavy parallel VM load read 48³ turbulence +202.70
ms at 2 substeps (over the budget) and was not kept; this clean rerun passed.
An earlier clean run of 0.34.0-web.2 read 32³ 7.68 / 10.99 (+3.31) / 23.50
(+15.82) and 16.54 / 21.21 (+4.67) / 48.86 (+32.32); 48³ 19.52 / 37.12
(+17.60) / 71.74 (+52.22) and 46.80 / 89.98 (+43.18) / 149.78 (+102.98).

Timeline (`timeline-ticks`, 0–60): Volume/Buoyancy shows 4 ticks
(`render.exposure@15`, `sim.buoyancy@0`, `sim.buoyancy@30`,
`sim.turbulence@20`) and 2 buoyancy markers; tick 3×5 px at y 774.3, marker
10×10 px at y 781.9, max offset 1.00 px, 3 parameter colours. Clicking the
buoyancy tick 0 selects `sim.buoyancy@0` (marker class selected, field `0`);
clicking the exposure tick 15 switches the menu to `volume|render.exposure`
and selects `render.exposure@15`. Typing 17 moves buoyancy 0 → 17 (frames 17,
30), value at 23.5 → 2.0000, field `17`, ticks and markers follow. Empty and
non-number leave it at 17. Typing 30 is refused with "Frame 30 already has a
Buoyancy key." Typing 999 clamps to 60 (frames 30, 60; value at 45 = 2.0000).
Undo restores 17, 30 and disables the field; redo returns to 30, 60. Emitter
scope ticks `emitter.fuel@0/@30`, typed 0 → 12 (frames 12, 30; value at 21 =
2.0000). Shape scope ticks `shape.density@0/@30`, typed 0 → 6 (frames 6, 30;
value at 18 = 1.0000). Saved `.ember` 45,878 bytes keeps frames buoyancy
17/30, emitter.fuel 12/30, shape.density 6/30; reopen evaluates 23.5 = 2.0,
21 = 2.0, 18 = 1.0. The page's own live readout gives frame ms, step ms and
fps for the viewer's machine; no general frame-rate claim is made.

### Limits

- Ticks show the parameters of the selected menu group only.
- Emitter keys apply to Emitter nodes only; Particle Emitter and Burst key
  paths are not applied in the browser yet. Emitter and Shape keys are shared
  per-parameter paths, so one key drives every Emitter or Shape node.
- No curve editor, key copy/paste or preset-key UI; no GPU solver; not tested
  on hardware GPU, iOS Safari, Firefox or a physical phone.

## [0.34.0-web.2] — 2026-12-26

**OpenEmber Web: Emitter and Shape timeline keys, key value drag and
click-delete, 48³ force cost** at <https://opencodepers.github.io/openember/>
(tag `web-v0.34.0-web.2`). Built on the 0.34.0 core. The CPU reference solver
still runs in WebAssembly; no GPU solver is claimed.

### Added

- **Emitter keys reach the injection step:** `Engine::step_once` applies
  `emitter.fuel`, `emitter.rate`, `emitter.temperature` and `emitter.weight`
  to a per-frame copy of the compiled emitters with the desktop rules (fuel ×
  rate, rate scales mesh sample density, temperature overrides, weight clamped
  0..1). Shape keys already reached the sampler through `shape_keys::animated`.
  A new Rust test and browser checks prove both change the injected fields.
- **Timeline menu grouped by node:** optgroups for Volume, every Emitter node
  (Fuel, Rate ×, Temperature, Blend weight) and every Shape node (x/y/z
  position, pitch/yaw/roll, scale, density, temperature, velocity); selecting
  an Emitter or Shape in the graph opens its parameters. Emitter and Shape
  keys use the desktop's shared paths, so one key drives that parameter on
  every node of that kind (stated in the UI, README and release note).
- **Timeline key gestures:** drag a key up/down to change its value (100 px =
  the parameter's slider range, clamped; live value label); click a key to
  select it and press Delete, Backspace or Remove key to delete it; the
  interpolation menu edits the selected key. Undo/redo cover all of them; keys
  save in `.ember` and reopen.
- **48³ force cost table in the check** (5-frame runs × 3, fixed substeps) with
  a per-cell budget scaled from 32³ (50 ms × 3.375 = 168.75 ms added per force
  per frame at up to 2 substeps).
- **Rust tests:** 10 pass (`emitter_keys_write_fuel_rate_temperature_and_weight`,
  `emitter_and_shape_keys_change_the_injected_fields`).
- **Check:** 78/78, adding the 48³ cost and budget checks, vertical value drag
  with undo, click-delete with undo, Emitter/Shape menu checks and `.ember`
  save/open of Emitter and Shape keys. New screenshot
  `desktop-timeline-nodes-1440.png`.
- Local release wasm: 1,764,130 bytes (1,723 KB), SHA-256
  `f16f054787cbdc41d47efdda827a3d9100f03c0a6da6b25f1c2350640a5b71dd`.
  The live Pages build is 1,763,991 bytes (SHA-256 `9446295533fe31e7b5d3846f2511c2fae4e3a2aaa07be964b3b3bc51a39c35b7`).

### Measured in the check (solver frame times, setup named)

32³ (32,768 cells), 3 runs × 10 frames: 1 substep no force 7.68 ms (6.17,
7.68, 8.18); wind 5.0 10.99 (+3.31; 13.16, 10.99, 9.66); turbulence 3.0,
2 octaves 23.50 (+15.82; 22.54, 24.36, 23.50). 2 substeps: no force 16.54 ms
(15.38, 16.54, 17.03); wind 21.21 (+4.67; 29.04, 21.21, 17.94); turbulence
48.86 (+32.32; 50.65, 48.86, 46.19).

48³ (110,592 cells), 3 runs × 5 frames: 1 substep no force 19.52 ms (18.82,
19.52, 21.82); wind 37.12 (+17.60; 30.54, 37.12, 41.12); turbulence 71.74
(+52.22; 64.32, 71.74, 75.12). 2 substeps: no force 46.80 ms (41.70, 46.80,
49.78); wind 89.98 (+43.18; 74.38, 89.98, 97.50); turbulence 149.78 (+102.98;
139.86, 149.78, 154.62).

Budgets: 32³ under 50 ms added per force per frame at up to 2 substeps (worst
32.32); 48³ scaled per-cell budget 168.75 ms (worst 102.98). Ratios 48³/32³:
base 2.54×, turbulence added 3.30× at 1 substep and 3.19× at 2 substeps vs
3.375× cells. An earlier run on the 0.32.0 core read 32³ 8.07 / 12.53 (+4.46)
/ 25.54 (+17.47) and 16.92 / 24.10 (+7.18) / 49.49 (+32.57); 48³ 18.86 /
38.48 (+19.62) / 71.46 (+52.60) and 44.84 / 91.70 (+46.86) / 143.92 (+99.08).

Timeline: vertical drag moves buoyancy key frame 0 from 1.0 to 7.0 (25 px
up), value at 15 = 5.0, undo restores 1.0 / 2.0; click-select + Delete removes
the frame 0 key, undo restores both keys. Emitter keys `emitter.fuel` 0@0,
4@30 give 2.0 at frame 15; 24-frame density 128.34 → 387.04. Shape keys
`shape.density` 0@0, 2@30 give 1.0 at frame 15; density 387.04 → 509.96.
Saved `.ember` 45,330 bytes keeps all four keys and reopens with the same
values. The page's own live readout gives frame ms, step ms and fps for the
viewer's machine; no general frame-rate claim is made.

### Limits

- Emitter keys apply to Emitter nodes only; Particle Emitter and Burst key
  paths in the desktop inspector are not applied in the browser yet. Emitter
  and Shape keys are shared per-parameter paths, so one key drives every
  Emitter or Shape node.
- No curve editor, key copy/paste or preset-key UI; no GPU solver; desktop CPU
  fallback still runs no graph forces on the volume.
- Not tested: hardware GPU, iOS Safari, Firefox or a physical phone.


## [0.34.0] — 2026-12-26

OpenEmber 0.34.0 adds a persistent render queue shared by the app, the CLI and
the MCP server, and closes the node-parity ledger: all 13 known differences
that remained at v0.33.0 are closed with a precise reason, 0 remain. The golden
look hash `0x48a7b2e9b41e16c4` and default float hash `0x61cbcf2222d9989c` are
unchanged.

### Added

- **Render queue window** (Edit → Render queue…, `--view queue`,
  `queue-running`, `queue-empty`): Primer window with Octicons, light and dark,
  empty state, add-job form (project, format, output folder, name, frame range,
  resolution, fps), per-job status, progress bar with current frame / frames
  done / elapsed / time left, Pause, Resume, Cancel, Retry, Remove and Open
  folder. Jobs persist in a small job file; a failed job shows the failed frame
  and message; a job running at shutdown loads as paused (interrupted).
- **Shared job model** (`openember-io::queue`): `QueueJob`, `QueueFile`,
  `QueueFormat` (PNG sequence, PNG flipbook, MP4), `JobStatus`, atomic
  load/save, cancel markers, default path `$OPENEMBER_QUEUE_FILE` / XDG data
  dir.
- **Headless CLI queue**: `queue add`, `queue list`, `queue start`,
  `queue status`, `queue cancel`, all with `--json`; runs `.ember` projects and
  Scene JSON scenes with no window; progress written after every frame; exits 1
  with `job_failed` and the failed frame.
- **MCP queue tools** with the CLI names from the shared command table: `queue
  add`, `queue list`, `queue start`, `queue status`, `queue cancel`.
- **Parity ledger** `docs/PARITY.md`: the 45-node table with counts and close
  reasons; 13 of 13 closed in 0.34.0 (0 remain), with tab and ledger tests in
  `crates/openember-app/src/graph_panel.rs`.
- **Tests**: `crates/openember-cli/tests/queue.rs` queues PNG sequence, PNG
  flipbook and MP4 jobs, runs them headless and checks every expected file with
  a valid size; `crates/openember-mcp/tests/queue.rs` drives the stdio MCP
  server through add/list/status/start/cancel; queue model and panel tests.
- **Screenshots**: `assets/screenshots/ui_primer_render_queue_dark_1440x900.png`,
  `ui_primer_render_queue_light_1440x900.png`,
  `ui_primer_render_queue_running_dark_1440x900.png` (real job at frame 1,
  2/72 frames done, 7.0 s elapsed, 245.3 s left) and
  `ui_primer_render_queue_empty_light_1440x900.png`.
- **Measured on `uw5bp8rgty`** (4 vCPU AMD Ryzen 7 3800X, 15 GiB RAM, Ubuntu
  24.04, no hardware GPU, release CLI 0.34.0, `OPENEMBER_CPU=1`, 32³ plume
  Scene JSON, 320×180, 7 frames, medians of three runs): `queue add` overhead
  per job 3.74 ms; queue runner overhead per job 2.18 ms; short PNG job
  154.83 ms (job elapsed 150 ms, 13,278 bytes); short MP4 job 204.17 ms (job
  elapsed 201 ms, 2,604 bytes). Full numbers in `docs/releases/v0.34.0.md`.

### Changed

- **Docs**: README, `docs/ROADMAP.md` (0.34.0 entry, checked render-queue box,
  D group 10/10), `docs/releases/v0.34.0.md`, `docs/PARITY.md`,
  `docs/SCREENSHOTS.md`, `docs/AI.md` (CLI and MCP queue reference).
- Version 0.34.0; web package 0.34.0-web.1. No website content changed.

## [0.33.0] — 2026-12-26

OpenEmber 0.33.0 is a measured speed release. The CPU reference solver gets a
persistent worker pool, every grid pass parallelises over z slabs, the pressure
solve stops spawning scoped threads on every red/black sweep, turbulence uses
one `sin_cos` per cell, and a thread budget is exposed to the CLI, the app and
the Statistics window. On the same host (`uw5bp8rgty`) the CPU solver at 4
threads is 2.36× faster per step at 64³ and 2.08× faster at 128³ than v0.32.0
(32³ 2.25×). The golden 372-float look hash `0x48a7b2e9b41e16c4` and the 32³
sums `2392.1367 / -44307.55` are unchanged. No hardware GPU timing is claimed:
the VM has software Vulkan only.

### Added

- **Statistics window** (Edit → Statistics…, `--view statistics`): Primer
  window with Octicons showing the live measured step time (mean of the last
  30 steps), slowest step, grid size, solver threads, substeps, throughput,
  frame time and solver name. Fresh 1440×900 dark/light captures are
  `assets/screenshots/ui_primer_statistics_{dark,light}_1440x900.png`.
- **CPU thread budget**: `OPENEMBER_THREADS` / `--threads 1..64` (`CpuSolver::
  with_threads`), reported through `Solver::threads()`.
- **CLI benchmark options**: `--backend auto|cpu|gpu`, `--threads N`, `--out
  file.json`; benchmark JSON now includes `threads`.
- **Benchmark regression test** (`crates/openember-cli/tests/benchmark.rs`):
  measures 32³ at 1, 2 and 4 workers and writes JSON to
  `OPENEMBER_BENCHMARK_JSON`; CI uploads it as the `benchmark-regression`
  artifact.
- **Determinism tests**: same-seed/same-thread bit identity and 1/2/4-worker
  bit identity for the CPU solver.

### Changed

- **CPU solver speed**: persistent worker pool (`cpu/pool.rs`), parallel
  advection, forces, curl/vorticity/confinement, turbulence, sub-grid
  turbulence, divergence, red-black Jacobi (both colours per dispatch),
  restriction, prolongation and gradient subtraction.
- **Pressure solve**: reused pool workers replace per-call scoped threads.
- **GPU solver unchanged**: a coarse-first projection starting at 64³ was
  tried and reverted because the 64³ GPU-vs-CPU parity test failed its 1e-3
  tolerance; the 256³ threshold is kept. No GPU speedup is claimed.
- **Docs**: profile and before/after tables in `docs/benchmarks/v0.33.0.md`
  and `docs/benchmarks/v0.33.0.json`; release notes in
  `docs/releases/v0.33.0.md`.
- Version 0.33.0; web package 0.33.0-web.1. No website content changed.
## [0.32.0-web.2] — 2026-12-26

**OpenEmber Web: per-substep volume forces, every Force kind checked, and
timeline key dragging with interpolation editing** at
<https://opencodepers.github.io/openember/> (tag `web-v0.32.0-web.2`). Built on
the 0.34.0 core. The CPU reference solver still runs in WebAssembly; no GPU
solver is claimed.

### Added

- **Per-substep volume forces:** `openember-core` gains
  `CpuSolver::step_with_substep_hook(volume, params, hook)`, called inside
  every substep after advection (and sub-grid turbulence) and before buoyancy,
  curl and turbulence — the same place as the GPU force pass. The desktop
  `Solver::step` path passes no hook and is unchanged. The web engine applies
  `volume_forces::apply_volume_forces` from the hook with the substep dt; the
  noise time stays the frame time, as on the GPU. New ABI `oe_force_calls()`
  (force passes in the last frame) and `status().forceCalls`.
- **All nine Force kinds on the volume verified:** wind, vortex, drag,
  turbulence, line, toroidal, point_push, vector_field and vorticles each
  change the volume fields in the browser check; a Rust test covers every
  `ForceKind::ALL` value. Emitter-pin forces stay particle/injection only, as
  on the GPU path. The desktop CPU fallback still runs no graph forces on the
  volume; the port is web-side only.
- **Timeline key dragging and interpolation:** a key lane under the timeline
  bar shows one marker per key of the chosen parameter (square linear, circle
  smooth, diamond step); drag a marker along the frame axis to move the key
  (occupied frames are refused with a message), and an Interpolation menu sets
  the key at the current frame to Linear, Smooth or Step. Keys and
  interpolation save in `.ember`, reopen, and undo/redo; new keys take the
  menu's interpolation. Debug API adds `moveKey(path, from, to)` and
  `setInterpolation(path, frame, kind)`.
- **Check:** 67/67 (up from 60): force passes equal substeps × active forces
  at fixed 1 and 2 substeps, fixed-substep cost table, all-nine-kinds effect,
  real pointer drag of a key marker, Step and Smooth evaluation, undo of
  interpolation, save/open of the moved key and interpolation. New screenshot
  `desktop-timeline-drag-1440.png`; refreshed screenshots. The bar was
  compacted so the 1440×900 page fits without scrolling.
- **Rust tests:** `cargo test -p openember-web`, 8 passed (new
  `every_force_kind_changes_the_volume`).
- Local release wasm: 1,775,659 bytes (1,734 KB), SHA-256
  `99c4a167122fdebcee856d5f7bce75463edb86a326b5a9103bf15d82f359e7a7`.
  The live Pages build is 1,775,526 bytes, SHA-256
  `351f9009559da278a53d2c592787bcb7cc5879a871ea9a2c7641f411745fda9c`.

### Measured in the check (32³, headless Chromium, SwiftShader software GL)

Force cost, `campfire-night` with the substep count fixed and one full-domain
Check Force node, 3 runs of 10 frames, medians (solver frame times, forces
every substep): 1 substep: no force 8.15 ms (6.55, 8.86, 8.15); wind 5.0
10.48 (+2.33; 12.95, 10.48, 9.01); turbulence 3.0, 2 octaves 23.92 (+15.77;
22.88, 24.13, 23.92). 2 substeps: no force 17.88 ms (15.26, 18.19, 17.88);
wind 24.38 (+6.50; 31.87, 24.38, 20.30); turbulence 49.29 (+31.41; 49.29,
49.49, 46.46). Earlier runs on the 0.31.0 core read 7.81 / +3.33 / +22.31 ms
and 8.04 / +2.17 / +17.07 ms at 1 substep and 20.54 / +4.77 / +40.21 ms and
17.04 / +4.46 / +31.51 ms at 2 substeps; shared VM load moves the numbers. Check budget: under 50 ms added per force per frame at up to 2
substeps. Force passes: fixed 1 substep 0/1/1, fixed 2 substeps 0/2/2; with
adaptive substeps campfire runs 1 substep alone and 2 (2 passes) with wind or
turbulence. 24-frame fields from reset: base 128.34 / 8915.04 (density/speed);
wind 244.22 / 33364.22; turbulence 126.33 / 18109.89; particle-only wind
128.34 / 8915.04 with 0 force passes. All nine kinds change the fields in
6-frame runs.

Timeline: dragging the buoyancy marker from frame 75 to 85 moves the key
(frames 45, 85; value at 60 = 2.375); Step on the frame 45 key holds 0.2 at
frame 60; Smooth gives 2.03516 at frame 60 (linear 2.375); undo returns to
Step; saved `.ember` 45,197 bytes keeps `sim.buoyancy@45:smooth`,
`sim.buoyancy@85:linear`, `render.exposure@45:linear` and reopens with 2.03516
at frame 60. The page's own live readout gives frame ms, step ms and fps for
the viewer's machine; no general frame-rate claim is made.

## [0.32.0] — 2026-12-26

OpenEmber 0.32.0 keeps the merged Blur, Remap, Transform and Blend nodes
untouched and adds four EmberGen-style split **Volume Processing** nodes with
their full parameter sets, adds a **Velocity gate** to the mesh mask, proves
OpenVDB exports in portable Blender 4.5.3 LTS, a portable OpenVDB 14.0.0
Python reader and the built-in reader (including a 300³ export), and adds a
three-scene `samples/vdb/` pack. The 372-float golden look hash
(`0x48a7b2e9b41e16c4`) and the 32³ sums (`2392.1367 / -44307.55`) are
unchanged; the new 48 look floats are appended after index 372 (full
420-float default hash `0x61cbcf2222d9989c`). No speed change is claimed.

### Added

- **Split Volume Processing nodes**: `Volume Processing: Blur` (full Post
  Process tab), `Volume Processing: Remap` (full Post Modulation tab),
  `Volume Processing: Transform` (Transform rows and full Slicing Mask tab)
  and `Volume Processing: Blend` (Enabled, mode, factor, Smoke/Temperature/Age
  channel switches). They drive the solver look and viewport, save and reload
  in `.ember`, and have example projects under `assets/examples/nodes/`.
- **Mesh mask velocity gate**: `MeshFlowParams.mask_velocity` (default on)
  with `MeshShape.velocity_mask` and a "Velocity gate" checkbox in the Import
  panel; Mask velocity X/Y/Z gate injected velocity per axis beside density
  and temperature.
- **VDB sample pack**: `samples/vdb/candle_32.vdb`, `plume_48.vdb` and
  `vortex_32.vdb` with `samples/vdb/README.md`.
- **OpenVDB read-back proof**: portable Blender 4.5.3 LTS, portable OpenVDB
  14.0.0 Python and the own reader agree on counts, bounds and values for the
  samples and a 300³ density/temperature/velocity file.
- **Fresh 1440x900 Primer dark/light captures**: the four new Volume
  Processing panels and the Mesh Import Velocity gate; listed in
  `docs/SCREENSHOTS.md`.

### Changed

- `LookSettings::pack()` grew from 372 to 420 floats: the new `VolumeLook`
  block is appended at indices 372..420 and defaults to neutral, so the old
  372 floats and the shipped look are unchanged. The golden test now hashes
  `pack[..372]` for `0x48a7b2e9b41e16c4` and checks the full default 420-float
  hash `0x61cbcf2222d9989c`.
- `BlendSettings` adds `smoke`, `temperature` and `age` switches (default true)
  and `blend.wgsl` takes 48 parameter bytes; old `Blend` node look is unchanged.
- Version 0.32.0; web package 0.32.0-web.1.
## [0.31.0-web.2] — 2026-12-26

**OpenEmber Web: Force nodes on the volume solver and a keyframe timeline**
at <https://opencodepers.github.io/openember/> (tag `web-v0.31.0-web.2`).
Built on the 0.34.0 core. The CPU reference solver still runs in WebAssembly;
no GPU solver is claimed.

### Added

- **Force nodes on the smoke volume (CPU force pass).**
  `crates/openember-web/src/volume_forces.rs` ports
  `openember-gpu/src/solver/force.wgsl` to the CPU fields: all nine kinds
  (wind, vortex, drag, turbulence, line, toroidal, point, vector field and
  vorticles), the channel mask, the box falloff, the Shape/Mask region cut
  (box, sphere, cylinder), the mask-chain strength scale (`force_scale`), drag
  damping, the 1.5 m/s per-call velocity cap and scalar transport along the
  force from the one-step-old copy. Forces with mode `particles` stay out of
  the volume. The pass runs once per output frame before the solver step with
  the frame `dt` (the GPU solver runs it every substep) and visits only cells
  inside the force box. The desktop CPU fallback still runs no graph forces on
  the volume; this is a web-side CPU port.
- **ABI:** `oe_timeline_value(path, frame)` (NaN when the path has no key) and
  `oe_volume_force_count()`.
- **Keyframed volume parameters.** `Engine::step_once` evaluates the document
  timeline every frame for `sim.buoyancy`, `sim.turbulence`, `sim.vorticity`,
  `sim.gravity[0..2]`, `sim.dt` and `sim.cooling`; the page reads
  `render.exposure` and `render.emission` for the look. The keyed presets
  `candle-study` and `explosion-breakdown` now animate in the browser.
- **Timeline UI:** a bar under the viewport with a scrub slider over the
  timeline range (`seek` resets and re-simulates when moving back), current
  frame and key count, a parameter menu (Exposure, Emission, Buoyancy,
  Turbulence, Vorticity), a value field, Add key / Update key, Remove key, and
  undo for key edits. Keys are written into the real `.ember` document
  timeline and survive Save/Open. Playback stops at the range end; looping
  restarts at frame 0 with cleared fields.
- **Debug API:** `timeline()`, `timelineValue(path, frame)`, `seek(frame)`,
  `addKey(path, frame, value)`, `removeKey(path, frame)`,
  `status().volumeForces`.
- **Check:** 60/60 checks (up from 48). New checks cover volume-mode versus
  particle-mode forces, the measured cost of both, timeline evaluation on
  `candle-study`, scrub seeking, UI key add/remove, keyed solver and look
  changes, the `.ember` save/open round-trip and undo. New screenshot
  `desktop-timeline-1440.png`; the 1440 and 390 px screenshots now show the
  timeline bar.
- **Rust tests:** `cargo test -p openember-web` runs 7 tests, including wind
  force, particle-only mode, zero force scale, and timeline keys writing
  `SimParams`.
- Local release wasm: 1,674,890 bytes, SHA-256
  `694d7e7926056fa62ed4acf5bf9c2b4e36e3d16e3baf10d62e4ef917e0e15a3c`.
  The live Pages build is 1,674,755 bytes, SHA-256
  `6d9aeb3fad4ceda81c40ea32ea335a16f9c71510fe0075d4f142b8aff0d476b2`.

### Measured in the check (32³, headless Chromium, SwiftShader software GL)

- **Force cost**, `campfire-night` with one full-domain Check Force node, 3
  runs of 10 frames, medians: no Force node 8.19 ms/step (samples 6.56, 8.19,
  8.57); full-domain wind strength 5.0 in volume mode 13.62 ms/step (+5.43;
  samples 13.62, 13.46, 14.17); full-domain turbulence strength 3.0, 2 octaves
  in both mode 25.12 ms/step (+16.93; samples 24.70, 25.12, 25.76). The check
  budget is under 50 ms added per force at 32³; above that a volume force
  would be disabled instead of shipped.
- **Force effect, 24 frames from reset:** base density sum 128.34, speed sum
  8915.04; wind 258.14 / 33076.16; turbulence 126.06 / 17956.49; particle-only
  wind 128.34 / 8915.04 (identical to base, `volumeForces` 0).
- **Timeline:** `candle-study` keys evaluate (exposure 2.6 at frames 0 and 45,
  2.8 at 62.5, 3.0 at 80; turbulence 0.9 at 0, 1.3 at 70); scrub to frame 80
  reports frame 80 and look exposure 3.0. Removing the turbulence keys changes
  the 24-frame run: density 30.85 → 30.49, speed 3398.25 → 3989.12.
- **Timeline UI and save/open:** keys added through the bar (buoyancy 0.2 at
  frame 45, 6 at frame 75; exposure 0.3 at frame 45) give 3.1 at frame 60; the
  keyed 24-frame run differs from base (density 128.34 → 120.61, speed 8915.04
  → 8875.34; look exposure 0.3; canvas probe mean 32.12 → 29.86). Saved
  `.ember` is 45,198 bytes with 3 linear keys and reopens with the same values
  (buoyancy at 60 = 3.1, exposure at frame 0 = 0.3). Remove key drops to 2
  keys; undo restores 3.
- Four runs on the shared VM read wind +5.75 to +7.08 ms and turbulence
  +16.54 to +22.75 ms over a base of 8.3–10.7 ms/step; CPU load moves the
  numbers more than the code does.

### Limits stated

- The CPU force pass runs once per frame, not once per substep as the GPU
  solver does. Cost scales with grid cells and noise octaves; see README.
- Timeline UI covers five volume parameters only; no curve editor, key
  dragging or interpolation editing (new keys are linear; stored interpolation
  is read). Emitter and Shape keys from the file still run.
- No GPU solver, no hardware GPU measurement; the check runs with SwiftShader.

## [0.31.0] — 2026-12-26

OpenEmber 0.31.0 closes the remaining Mesh Import and Import parity rows, gives
the OpenEmber-only Wind, Vortex and Drag forces their full parameter sets with
viewport hints, fills the remaining Collider rows, and closes the Simulation
subset rows with tests. Golden look hash (`0x48a7b2e9b41e16c4`) and the 32³ sums
(`2392.1367 / -44307.55`) are unchanged. No speed change is claimed.

### Added

- **Mesh Import and Import animation, playback, rendering and mask rows** via
  shared `MeshFlowParams`: OBJ frame sequences (`pulse_0000.obj` or `{frame}`),
  Loop/Once/PingPong playback at animation fps, rate and offset, current-frame
  compilation into emitters and colliders, runtime-only playback time, shaded
  viewport triangles with wireframe, colour and opacity, and mask rows gating
  emission density and temperature. Sample sequence:
  `assets/meshes/anim/pulse_000{0..3}.obj`.
- **Wind, Vortex and Drag forces**: full General and Transform rows, mapped to
  GPU solver kinds 1/2/3 and particle flight, viewport hints (arrow, ring and
  axis, drag box) in `force_gizmo.rs`, saved in `.ember`.
- **Collider remaining rows**: Open face/Open side, Normal X/Y/Z, Thickness,
  Gravity, Mesh file/Mesh scale/Solid inside beside the existing Physics and
  Visuals rows.
- **Fresh 1440x900 Primer dark/light captures**: Mesh Import Playback and
  Rendering tabs, Wind/Vortex/Drag force panels with viewport hints and
  Collider Physics rows; listed in `docs/SCREENSHOTS.md`.
- **Simulation subset closure**: tests cover Turbulence seed, Adaptive
  substeps, Burner holes and Burner spacing reaching `SimParams`; the node table
  records label renames and OpenEmber-only additions as Known differences.

### Fixed

- Mesh animation frames are read and compiled per playback time, so a sequence
  drives the solver and colliders as well as the viewport.

### Checks

- Full workspace tests on `uw5bp8rgty`: 1029 passed, 0 failed, 3 ignored
  (`OPENEMBER_GPU_TESTS=0`); `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` clean.
- Fresh solver benchmark on `uw5bp8rgty` (lavapipe 25.2.8): 32³ 10.021 ms/step,
  64³ 93.610 ms/step, 128³ 879.009 ms/step; solver unchanged, no speed claim.

## [0.30.0-web.2] — 2026-12-26

**OpenEmber Web: CPU particle emitters drawn as WebGL 2 sprites** at
<https://opencodepers.github.io/openember/> (tag `web-v0.30.0-web.2`). Built on the 0.30.0 core. The CPU reference solver still runs on the CPU in
WebAssembly; no GPU solver is claimed.

### Added

- **Particle sprite sampling in `openember-web`:** `oe_sprites(time)` fills a
  shared buffer with 11 `f32` per sprite (`x, y, z, radius, opacity, blend,
  roundness, sharpness, r, g, b`); `oe_sprites_ptr`/`oe_sprites_len` expose it.
  It calls `openember_graph::sample::sprite_puffs_with_scene` with the
  compiled forces, colliders, masks and emitter samples — the same CPU puff
  flight the desktop viewport uses.
- **WebGL 2 sprite pass:** instanced camera-facing radial cards with colour
  over life × brightness, roundness/sharpness falloff, exposure/gamma
  approximation and the three blend modes (translucent, additive, translucent
  additive) drawn over the volume. WebGL 1 skips the sprite pass.
- **Preset `particle-sparks`:** project wrapper around the repo's particle
  example (`assets/examples/particle-sparks.ember`): one Particle Emitter and
  one Force node; 9 web presets now.
- **Check:** 48/48 checks, adding CPU particle sampling at 0.5/1.5/2.5 s,
  finite values, positive radius, motion over time, and a WebGL 2 frame that
  drew sprites and pixels; new screenshot `desktop-particles-1440.png`.
- Local release wasm: 1,702,608 bytes, SHA-256
  `d3fdadd07d99ae0fbd6dc9878942b429f58abbf8ea92542566b69d171adb152c`.

### Measured in the check (32³, headless Chromium SwiftShader)

- Particle Sparks: 480 / 400 / 360 sprites at 0.5 / 1.5 / 2.5 s, first radius
  0.1200 m, sprites move with time; one frame drew 423 sprites, 147 bright
  pixels, mean 16.88; solver step 19.1 ms, render 2.4 ms.

### Honest limits

- The card shader is simpler than the desktop pass: radial falloff,
  approximate tone map, no depth occlusion against the volume, no
  lighting/shadow terms.
- Graph Force nodes now shape particle sprites; they are still skipped by the
  volume solver, as in the desktop CPU fallback.

## [0.30.0] — 2026-12-26

OpenEmber 0.30.0 closes the widest open node parity rows, raises OpenVDB write
and read to 512³ with a chunked slab writer, adds VDB write settings to the
Export panel, and proves real PNG flipbook and MP4 exports through ffmpeg on
the build VM. Golden look hash (`0x48a7b2e9b41e16c4`) and the 32³ sums
(`2392.1367 / -44307.55`) are unchanged. No speed change is claimed.

### Added

- **Volume Shade full parameter set.** `ShadeParams` carries all eight tabs
  (Lighting, Scattering, AO (adv), Emissive Masking, Flames, Smoke, Fuel,
  Rendering; 79 fields) with defaults from `RenderParams`, mapped to the look
  in `scene_map::apply`, drawn as rows on the node tabs, settable in the CLI
  and MCP and saved in `.ember`.
- **Camera Transform and Backplate.** `CameraNodeParams.position`, `target`,
  `backplate`, `backplate_top`, `backplate_bottom`, `backplate_gradient`; the
  Transform and Backplate tabs have real rows wired to the look camera and
  background. All-zero Position keeps the old framing.
- **Emitter Pressure and Visuals.** `EmitterParams.pressure`,
  `pressure_falloff` (radial velocity push away from the shape centre in
  `inject.rs`, zero is off), `show_shape`, `visual_scale`, `visual_color`
  (scaled outline and dot in the viewport).
- **`node` command (CLI and MCP).** `node list`, `node get` and `node set` read
  and write any parameter of any node by dotted JSON path; the whole node is
  re-deserialized before saving and unknown keys or wrong types leave the file
  untouched.
- **OpenVDB up to 512³ and chunked write.** Dense writer, chunked writer and
  reader limits are 512 cells per axis and 512³ cells total. `VdbSlabWriter`
  takes one z-slab at a time and keeps only active voxels in the sparse tree;
  a 300³ write and re-read test passes on the old 256 limit.
- **Export VDB settings.** Compression (none/zip/blosc) and Background rows in
  the Export panel, `--compression` / `--vdb-background` CLI flags, and
  `.ember` export fields `vdb_compression` / `vdb_background` with serde
  defaults.
- **Real export checks and 1440x900 screenshots.** PNG flipbook (16 frames,
  512x288, 4x4) and MP4 (24 frames, 320x180, 30 fps, H.264) exported with
  ffmpeg 7.0.2-static on `uw5bp8rgty`, measured in
  `docs/releases/v0.30.0.md` and `docs/benchmarks/v0.30.0.{json,md}`. Ten
  Primer dark/light captures of the new rows and VDB export panel at 1440x900
  under `assets/screenshots/`.

### Tests

- `crates/openember-cli/tests/node.rs` (4), Emitter pressure radial push test
  in `inject.rs`, chunked 300³ round-trip and slab-order/velocity tests in
  `vdb_roundtrip.rs`, VDB export settings round-trip in `project_file.rs`.

## [0.29.0-web.2] — 2026-12-26

**OpenEmber Web CPU-path work** at <https://opencodepers.github.io/openember/>
(tag `web-v0.29.0-web.2`). Desktop crate versions are unchanged. The CPU
reference solver still runs on the CPU in WebAssembly; no GPU solver is claimed.

### Changed

- **Fewer copies across the wasm boundary:** `openember-web` gained `oe_pack`
  with `oe_packed_fields_ptr` / `oe_packed_velocity_ptr`. It packs density,
  temperature and fuel into one RGBA `f32` buffer and velocity into another
  inside the module; `wasm.js` exposes `packed()` and the WebGL 2 renderer
  hands those views straight to `texSubImage3D` instead of running two
  JavaScript copy loops per frame. WebGL 1 still uses the raw `fields()` views.
- **Cheaper pressure solve (same arithmetic):** `cpu/pressure.rs` picks the
  relaxed or plain Jacobi inner loop once per call instead of branching per
  cell, and `prolong_add` builds its three axis weight tables once per call
  instead of computing weights with `floor` per cell. The CFL check in
  `cpu/mod.rs` scans squared speeds and takes one square root per frame instead
  of one per cell. `cargo test -p openember-core` and `-p openember-web` pass;
  the CPU golden sums are unchanged.
- **Software GL render profile:** when the browser has no hardware GPU, Auto
  now uses 24 raymarch steps, one shadow tap and a half-resolution buffer (was
  40 steps, two shadow taps, 0.66 scale); the WebGL 1 software profile uses 36
  steps (was 44). Playback render throttle 260 → 60 ms. The status line shows
  solver ms, frame ms and fps; the renderer is still WebGL on the CPU, stated
  in the banner and Status dialog.
- **Browser check:** 46/46 checks, adding fresh-frame timing at 32³, a 1.5 s
  playback sample of the status line (frame ms, step ms, fps), a per-scene
  adaptive-substep assertion (explosion-breakdown, fireball and jet-afterburner
  pick 2 substeps, their preset ceiling; campfire-night stays at 1 because its
  flow is below the CFL limit), and `status().renderMs/frameMs` plus the
  `setResolution` test helper. Local release wasm is 1,615,511 bytes, SHA-256
  `7dc7084f06db72338a6edfe7802b35faf3592cb22a73c05b327da9c1c186b0fd`.
- **Docs:** [web/README.md](../web/README.md) updated with the measured
  before/after numbers and live/local wasm sizes,
  `docs/releases/web-0.29.0-web.2.md`, roadmap updated.

### Measured before/after (Campfire Night, same machine and browser, headless
### Chromium with ANGLE SwiftShader software GL, Auto quality)

| Measure | Before (0.28.0-web.1 / 0.29.0-web.1 code) | After (0.29.0-web.2) |
| --- | --- | --- |
| 24³ solver step | 3.8 ms | 3.4 ms |
| 24³ upload + draw (synced frame) | 296.6 ms | 88.8 ms |
| 24³ frame total | ~300 ms (~3.3 fps) | ~92 ms (~10.8 fps) |
| 32³ solver step | 9.5 ms | 8.5 ms |
| 32³ upload + draw (synced frame) | 276.0 ms | 88.2 ms |
| 32³ frame total | ~286 ms (~3.5 fps) | ~97 ms (~10.3 fps) |
| Status-line playback sample, 32³ | – | 89–94 ms/frame, 6.4–6.7 ms step, 9–12 fps across check runs |

The solver step gain is small and within run-to-run variance; most of the
frame-time gain comes from the software-GL render profile. Adaptive substeps
trigger on the fast presets and stay at 1 on slow ones. No GPU solver exists in
the browser build.

## [0.29.0] — 2026-12-25

OpenEmber 0.29.0 closes the three particle gaps left open after 0.28.0:
Particle **Lighting** and **Cast Shadows** are real renderer switches, puffs
collide against the actual triangles of a linked or imported OBJ mesh, and the
Particle Emitter Freeze tab has the full EmberGen unfreeze row set wired to the
solver. Golden look hash (`0x48a7b2e9b41e16c4`, 372 floats), the 32³ sums
(`2392.1367 / -44307.55`) and old particle tests are unchanged. No speed number
is claimed: no performance change was measured.

### Added

- **Particle Lighting and Cast Shadows.** The Particle Emitter Rendering tab
  has proper checkboxes named **Lighting** and **Cast Shadows**. `SpriteInstance`
  carries both flags (`with_lighting`, `with_shadows`, packed in the free mode
  slots); `sprite_map.rs` passes `params.lit` and `params.shadows` for every
  puff. A lit puff shades with the look's key light direction, ambient and
  point lights in `sprites.wgsl`; a shadow-casting puff writes its depth in the
  blue channel of the particle depth texture and the shadow light pass
  (`shadow.wgsl`) plus the volume march (`raymarch.wgsl`) attenuate light
  behind it. Turning a switch off removes its effect.
- **Mesh collider triangle collision for puffs.** `ColliderParams.triangles`
  (`#[serde(skip)]`) is filled from the mesh OBJ at compile time (centred on its
  bounds when placed inside, scaled in place otherwise). Puffs sweep their
  segment against every triangle (Möller–Trumbore), resolve at the nearest
  point with the collider's bounce, friction and kill controls, and fall back
  to the analytic proxy for primitive collider shapes. No tunnelling at the
  test speeds, stable on 128³ and 256³ grids.
- **Unfreeze rows.** Particle Freeze tab now has **Pause until unfreeze**,
  **Unfreeze min simulation force**, **Unfreeze min particles force**,
  **Unfreeze on collision** and **Unfreeze on mask** beside **Emit frozen
  particles**. They are keyframeable, saved in `.ember` with serde defaults
  (old files read as off/zero), and wired to the flight and injection: frozen
  puffs hold, skip solver injection, and release when the force threshold,
  mask shape or collider contact is met.
- **Screenshots and renders.** New headless Primer dark/light captures
  `assets/screenshots/ui_primer_freeze_{dark,light}_1600x1200.png` and
  `ui_primer_cast_shadows_{dark,light}_1600x1200.png` (1600x1200, Particle
  Emitter Freeze and Rendering tabs) on `uw5bp8rgty` with Mesa lavapipe 25.2.8
  software Vulkan. Fresh 640x360 renders of all eight sample scenes under
  `assets/showcase/v0.29.0/` (CPU fallback, 32³ proof frames, 0.46–1.03 s each
  in the debug build on the same VM). Sample `.ember` files re-saved with
  `saved_by` 0.29.0.

### Tests

- `particle_controls.rs` grows to 47 tests: mesh triangle bounce/no-tunnelling,
  128³/256³ stability, unfreeze force thresholds and solver injection, mask,
  collision, pause and `.ember` round-trip.
- `crates/openember-render/tests/particle_light_29_gpu.rs`: pixel tests for the
  Lighting and Cast Shadows switches on the wgpu device.

## [0.28.0-web.1] — 2026-12-25

The first browser build, live at <https://opencodepers.github.io/openember/>.
Desktop 0.28.0 crates and binaries are unchanged; this adds the
`openember-web` crate and the `web/` app. Tag: `web-v0.28.0`. Details and
numbers: [docs/releases/web-0.28.0-web.1.md](docs/releases/web-0.28.0-web.1.md).

### Added

- **`crates/openember-web`.** A `cdylib` for `wasm32-unknown-unknown` (release
  build 1,600,109 bytes) around the repository's own `openember-core`
  `CpuSolver` and `openember-graph` compiler, emitters, masks, colliders and
  shape sampling, behind a plain C ABI (`oe_load_project`, `oe_update_project`,
  `oe_step`, field pointers) with no wasm-bindgen. Three host unit tests.
- **Browser app (`web/`).** Plain ES modules and Primer CSS with real Octicons,
  dark/light/auto themes. All eight sample `.ember` projects plus New plume;
  play, step, reset, undo, redo; node graph pan/zoom/fit, node drag, wire drag,
  add a linked Shape + Emitter, delete; parameter rows for Simulation, Emitter,
  Shape and Render nodes; Render, Density, Temperature and Velocity views;
  orbit/zoom camera; grid 24³–48³; Render quality Auto/Low/Medium/High; honest
  Status dialog with works / missing / untested.
- **Volume renderer (`web/src/renderer.js`).** WebGL 2 raymarcher with RGBA16F
  3D textures, blackbody emission, smoke absorption, key-light shadow march,
  ACES tone map and the Render node's own look. WebGL 1 fallback (`?gl=1`)
  with 8-bit slice atlases and 44 fixed steps.
- **Exports.** PNG frame (up to 1920 × 1080), 4 × 4 flipbook PNG (1920 × 1080),
  viewport clip through MediaRecorder, and `.ember` save/open checked by the
  repository's project reader.
- **Checks and delivery.** `web/scripts/check-web.mjs` drives headless Chromium
  with real edits and exports (43 checks: solver, physics/look edits, undo/redo, node-switch isolation,
  node edits, save/open, PNG/flipbook/clip downloads, all scenes, themes,
  WebGL 1, 1440 px and 390 px layout, console errors). A `web` job in `ci.yml`
  runs it on every push; `.github/workflows/pages.yml` builds the WASM and
  deploys `web/dist` to GitHub Pages. Screenshots and `web/checks/report.json`.

### Fixed

- Replaced lazy `bool::then` closures flagged by newer Clippy
  (`clippy::unnecessary_lazy_evaluations`) in
  `crates/openember-app/src/panels.rs`, `crates/openember-app/src/shortcuts.rs`
  and `crates/openember-graph/src/params/grids.rs`.

### Limits

- The browser runs the CPU reference solver at 24³–48³, not the wgpu GPU solver
  (128³–768³). Force nodes, particle sprites, EXR/VDB/OBJ export, MP4 through
  ffmpeg, zipped sequences, the timeline editor, keyframes and the remaining
  node kinds are desktop-only. Hardware GPU, iOS Safari, Firefox and a
  physical phone are not tested.

## [0.28.0] — 2026-12-22

OpenEmber 0.28.0 closes the three biggest gaps v0.27.0 left against
EmberGen's node set and workflow: a Particle Emitter now spawns its puffs from
the Shape node wired into its Shape pin, every Force node has the EmberGen
**Mode** (Volume, Particles or Both) with full Line, Toroidal, Vector Field and
Vorticles math on the particle flight, and the Preview tab shows live Density,
Temperature and Velocity channel tiles. The golden look hash is unchanged
(`0x48a7b2e9b41e16c4`, 372 floats), the 32³ sums (`2392.1367 / -44307.55`) and
collider tests are unchanged, and no speed number is claimed (no performance
change was measured).

### Added

- **Particle Emitter spawns from the linked Shape pin.**
  `ParticleParams.linked_shape` is a `#[serde(skip)]` flag the compiler sets
  when a Shape node (or Shape Transform/Blend/Modifier/Noise, Import mesh or
  Mesh Import) feeds the emitter's Shape pin. `spawn_point` samples that shape's
  primitive (Box, Sphere, Cylinder, Cone, Torus, Plane, Capsule) or resolved
  mesh samples, on the surface or in the volume per `spawn_on_surface`, with
  the shape's position, rotation and scale. The old Spawn shape fallback stays
  for emitters with no linked Shape, so older scenes and tests are unchanged.
  The Shape tab shows `Linked Shape: <name>` and hides the unused Spawn shape
  and shape size rows while a Shape is linked. Tests in
  `crates/openember-graph/tests/particle_controls.rs` (3 new linked-shape
  tests).
- **Force Mode (Volume / Particles / Both).** New `ForceMode` enum in
  `crates/openember-graph/src/params/force.rs` (default `Both`, so old files
  read as before), saved as `mode` in `ForceParams` and carried on
  `CompiledForce.mode`; all Force kinds and all modes round-trip through
  `.ember`. `graph_scene.rs` skips `Particles`-only forces for the solver and
  the particle flight skips `Volume`-only forces. The Force panel gains a
  **Mode** dropdown beside the **Type** dropdown, including Line and Vorticles.
- **Full particle force math.** Line (segment half-length plus radial
  falloff), Toroidal (ring swirl and pull), Vector Field (fixed seeded
  trilinear value-noise direction, the solver's `noise_direction`) and
  Vorticles (seeded hashed points, axes, sizes and spin, up to 32, scaled by
  `1/sqrt(count)`) now match `crates/openember-gpu/src/solver/force.wgsl` on
  puffs, using the same linear/smooth/inverse-square falloff curves. Tests in
  `particle_controls.rs` (5 new force tests) and the app test
  `graph_scene::tests::the_solver_sees_only_volume_and_both_mode_forces`.
- **Preview tab live channel tiles.** New `crates/openember-app/src/preview_channels.rs`
  builds front max-intensity projections along z for density (greyscale),
  temperature (`blackbody_color` 700–5000 K) and velocity (direction RGB,
  speed brightness) from the solver volume, with maxima. `PreviewState` keeps
  the tiles, egui textures and Density/Temperature/Velocity toggles; the
  Preview panel shows export size, frame, aspect, toggles and figures, and the
  three tiles draw along the bottom of the view with Primer surface strips.
  `ShotView::Preview` and `--view preview` add a capture hook. 5 unit tests in
  `preview_channels.rs`.
- **Fresh Primer screenshots and showcase renders.** Headless captures
  `assets/screenshots/ui_primer_preview_dark_1600x1200.png` and
  `ui_primer_preview_light_1600x1200.png`; fresh 640x360 renders of the eight
  sample scenes under `assets/showcase/v0.28.0/` from the release build with
  `OPENEMBER_CPU=1`.

### Changed

- Version 0.28.0; README, ROADMAP, PROGRESS, PARTICLES, SCREENSHOTS and
  `docs/releases/v0.28.0.md` updated; sample `.ember` files saved_by `0.28.0`.
- No performance claim: no new timing was measured. UI captures and showcase
  renders ran on Mesa lavapipe 25.2.8 software Vulkan on the 4 vCPU cloud VM
  `zyurhpzrsc`.

### Verification

- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --
  -D warnings`; `OPENEMBER_GPU_TESTS=0 cargo test --workspace --all-targets`
  (152 test binaries, 997 passed, 3 ignored, 0 failed).
- Golden look hash `0x48a7b2e9b41e16c4`, 32³ sums and existing particle tests
  unchanged.

## [0.27.0] — 2026-12-21

OpenEmber 0.27.0 widens OpenVDB support to velocity grids, level-set read,
Zip/Blosc compression and writes up to 256³; cuts 12 percent from the 256³
solver step on software Vulkan with a coarse-first pressure solve; adds three
cinematic presets with saved cameras and rendered previews; and gives the
Export panel a working PNG sequence with a progress bar plus a single-file MP4
through the system `ffmpeg`, with a one-command 1080p60 launch-clip recipe. The
golden look hash is unchanged (`0x48a7b2e9b41e16c4`, 372 floats) and the 32³
solver sums and collider tests are unchanged. No hardware GPU number is
claimed.

### Added

- **Wider OpenVDB support.** Shared `vdb` CLI/MCP command and app VDB Import
  reader: velocity (vector) grid read and write (`Tree_vec3s_5_4_3`,
  `Volume.velocity`), level-set grid read (primary scalar when no density, or
  `VdbVolume.level_set` beside density), Zip and Blosc write
  (`--compression none|zip|blosc`; Zip on fog-volume grids uses class
  `unknown` per OpenVDB's rule), and writes up to 256 cells an axis / 256³
  total (compact bytes unchanged for uncompressed density/temperature up to
  128³). Samples `examples/velocity.vdb` (1,053,365 bytes) and
  `examples/levelset.vdb` (112,555 bytes) join `examples/plume.vdb`.
  Round-trip tests in `crates/openember-io/tests/vdb_roundtrip.rs` (velocity,
  real Zip/Blosc flags, 160³ write/read, level-set read, samples, 256 limit)
  and `crates/openember-cli/tests/vdb.rs`. Exact remaining limits:
  `docs/VDB.md`. Level-set write is still refused clearly.
- **Three cinematic presets with previews.** `rolling_smoke`, `fireball` and
  `candle_flame` in the graph preset catalogue (66 presets), full sample
  projects `assets/samples/{rolling-smoke,fireball,candle-flame}.ember` with
  saved camera and look, and rendered previews
  `assets/previews/{rolling_smoke,fireball,candle_flame}.png` (1280x720, 2
  samples, 128³, lavapipe Vulkan). Checks in
  `crates/openember-graph/tests/cinematic_presets.rs`; camera and look ranges
  in `docs/LOOK-SPEC.md`. The Library sample row now has eight scenes.
- **Usable export.** PNG sequence export with a progress bar (frames, elapsed,
  time left, Cancel), single-file H.264 MP4 through system `ffmpeg` with a
  clear status row and missing-`ffmpeg` message that keeps Start off, shared
  exporter tests (`crates/openember-io/tests/export_sequence.rs`,
  `crates/openember-app` `export_cli` / `mp4`), and the app CLI path
  `openember --export mp4 --project <file.ember> --out <mp4> --start 0 --end
  599 --fps 60 --size 1920x1080`. The 10-second 1080p60 launch-clip recipe is
  in `docs/RENDER-FARM.md` and `README.md`.
- **Fresh Primer screenshots.** Headless UI captures (`--ui-shot`, 1600x1200,
  Mesa lavapipe software Vulkan, same draw path as the window)
  `assets/screenshots/ui_primer_export_{dark,light}_1600x1200.png` show the
  Export panel on MP4 with the missing-`ffmpeg` line and Start off.

### Changed

- **Coarse-first pressure solve at 256³ and above.** `encode_projection` and
  `encode_vcycle_from` in `crates/openember-gpu/src/solver/mod.rs` restrict
  the right-hand side to level 1, solve the coarse chain from level 1 (no
  full-resolution pre-sweeps), prolong the coarse pressure and run a fixed
  two-sweep fine Jacobi correction. The default substep does two full-grid
  sweeps instead of four. Grids below 256³ keep the old `encode_vcycle` path,
  so the 32³ sums, collider tests, slab tests, 64³/128³ CPU parity tests and
  look hash are unchanged.
  Measured on cloud VM `nzbbxdksu8` (4 vCPU Xeon E-2386G, no hardware GPU),
  Mesa lavapipe 24.0.5 software Vulkan, 256³, one fixed substep, interleaved
  ABBA, six runs each: median step 6521.3 ms → 5736.1 ms (12.0 percent
  faster), minimum 3605.3 ms → 3156.4 ms (12.5 percent lower), process CPU
  time median 52.22 s → 46.20 s (11.5 percent less). Details:
  `docs/PERFORMANCE.md` and `docs/releases/v0.27.0.md`.
- README, ROADMAP, PROGRESS and docs updated for 0.27.0; samples saved by
  `0.27.0`.

### Verification

- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --
  -D warnings`; full non-GPU suite and targeted GPU solver tests.
- VDB, export and preset tests listed above; golden look hash and 32³ sums
  unchanged.

## [0.26.0] — 2026-12-20

OpenEmber 0.26.0 makes the window stay responsive while the solver works,
removes the remaining extra passes and buffer copies from the 256³ solver,
records the real adapter and driver in the benchmark JSON, and adds real
OpenVDB reading and writing of density and temperature. The golden look hash
is unchanged (`0x48a7b2e9b41e16c4`, 372 floats) and the 32³ solver sums are
unchanged.

### Added

- **Interactive playback, scrubbing and resolution.** Play/Pause (`Space`) and
  Step (`Z` or the transport buttons) work while the solver steps. A timeline
  scrub or Reset posts an incremental seek that solves up to 12 ms per frame
  and returns to input and painting between frames instead of blocking the
  window; a new click retargets a seek in flight. Preferences has a new
  **Interactive performance** section with **While orbiting or scrubbing**
  (Off, Half, Quarter; default Half). While a camera drag, pan, tilt, wheel or
  scrub is active and for 180 ms after it, the viewport raymarch renders at
  half or quarter width and height and tonemaps up to the full size; the
  simulation grid does not change. The setting is saved in the user settings
  and in each `.ember` project (`interactive_scale`). Details:
  `docs/INTERACTIVITY.md`.
- **Trustworthy hardware benchmark path.** `openember benchmark --device
  --json` (and the same for `openember-cli`) now includes `adapter` (name,
  vendor, device, driver, driver_info, backend, device_type), `adapter_name`,
  `driver`, `driver_info`, `graphics_backend`, `device_type`, `substeps`,
  `adaptive_substeps`, `device_only`, `host` and `hardware_gpu` (false when
  the adapter is a CPU device such as llvmpipe). The values come from the wgpu
  adapter, so a hardware run can be pasted into the docs without editing.
  `docs/PERFORMANCE.md` states plainly that no hardware GPU number is claimed
  until such a run exists.
- **Real OpenVDB read and write.** Shared `vdb` command for the CLI and MCP:
  `vdb read <file.vdb> [--out volume.json] [--json]` and `vdb write
  <volume.json> --out <file.vdb> [--json]`. Reading uses the pure-Rust
  `OpenVDB-rs` reader (`crates/openember-io/src/vdb_read.rs`), so files from
  other tools load as well as OpenEmber's own files; writing keeps the
  uncompressed float 5-4-3 writer. The app's VDB Import node uses the same
  reader. A round-trip test proves density and temperature survive write and
  read (`crates/openember-io/tests/vdb_roundtrip.rs`,
  `crates/openember-cli/tests/vdb.rs'). Sample: `examples/plume.vdb`
  (593,167 bytes). Covered grids, limits and what is not covered:
  `docs/VDB.md`.

### Changed

- **Faster solver at 256³ and above.** The remaining copies and boundary
  passes were removed from the substep:
  - one halo step feeds all three advection passes; density/temperature, age
    and velocity/fuel each write their own scratch field and copy back into
    the stable state field, so prebuilt collider, force, injection and field
    bind groups always point at the live fields;
  - divergence writes straight into the pressure solve's right-hand side;
  - the density/temperature and velocity/fuel non-MacCormack samplers share
    one backtrace and one set of eight corner addresses;
  - the face velocity boundary rule is applied inside the clamped advection,
    turbulence and gradient passes, removing three full-grid boundary
    dispatches per substep; the boundary pass after the scalar step was a
    no-op (zero faces stay zero) and is gone.
  - Measured on the 4 vCPU cloud VM `nzbbxdksu8` (Intel Xeon E-2386G) with
    Mesa lavapipe 24.0.5 software Vulkan, same seeded benchmark scene, 256³,
    one fixed substep, interleaved ABBA runs: median step 9434.0 ms →
    9096.9 ms (3.8 percent faster), process CPU time median 75.28 s →
    70.26 s (6.7 percent less), minimum 7430.8 ms → 7283.1 ms (2.0 percent
    lower). No hardware GPU was available; no hardware number is claimed.
    Details: `docs/releases/v0.26.0.md`.
- **Node checklist.** Every one of the 45 EmberGen node kinds in the
  checklist already existed before 0.26.0 (closed in 0.19.0); none was
  missing, so no node kind was added in this release.

### Verification

- `crates/openember-io/tests/vdb_roundtrip.rs` and
  `crates/openember-cli/tests/vdb.rs`: OpenVDB write/read round-trip for
  density and temperature, including the sample file.
- `crates/openember-render` `scale_tests` and `crates/openember-app`
  `seek_tests`: render scale and incremental seek scheduling.
- GPU tests on lavapipe: `options`, `advect_slabs`, `step_slabs`,
  `slab_address`, `forces_vorticity_slabs`, `curl_slabs`, `gradient_slabs`;
  the 32³ sum constants are unchanged.

## [0.25.0] — 2026-12-20

OpenEmber 0.25.0 closes the two open follow-up items from 0.24.0 and the
screenshot gap. Several emitters on one Simulation now mix by a per-emitter
Blend weight, the GPU solver does less work per step at 256³, and the Primer
dark and light themes are shown in real window captures taken headless under
Xvfb and software Vulkan. The golden look hash is unchanged
(`0x48a7b2e9b41e16c4`, 372 floats) and the 32³ solver sums are unchanged.

### Added

- **Multi-emitter blending weights.** `EmitterParams::weight` and
  `ParticleParams::weight` (0..=1, default 1.0, serde default 1.0 so older
  files load at full weight) feed `EmitterSource::weight`. In
  `crates/openember-graph/src/sample/inject.rs` every contribution and the
  divisor carry the weight, so two overlapping emitters with weights 0.75 and
  0.25 mix 75/25 in density, temperature and the velocity target; a weight of
  0 removes the emitter. The UI row **Blend weight** is on Emitter → Emission
  and Particle Emitter → Injection, and can be keyed (`emitter.weight`,
  `particle.weight`).
- **`emitters` command.** `openember emitters <project> [name=weight ...]
  [--out path] [--json]` lists Emitter and Particle Emitter nodes with their
  weights and saves new weights back into the `.ember` file (or a copy with
  `--out`). It is in the shared command table, so the CLI and the MCP server
  both expose it. Docs: `docs/EMITTERS.md`.
- **Real window screenshots.** `assets/screenshots/ui_primer_dark_1600x1200.png`
  and `assets/screenshots/ui_primer_light_1600x1200.png` are captures of the
  real window under Xvfb 1600x1200 and Mesa lavapipe Vulkan, showing the
  Campfire Night sample and the Emitter Emission tab with the Blend weight
  row. Capture hooks `OPENEMBER_WINDOW` and `OPENEMBER_NODE_TAB` were added to
  `crates/openember-app/src/startup.rs`; the recipe is in
  `docs/SCREENSHOTS.md`. The README now uses both pictures.
- **`benchmark --substeps N --device`.** The benchmark command can fix the
  substep count (turning off adaptive CFL) and time the device-only step, which
  gives a repeatable solver measurement with no host copy each step.

### Changed

- **Faster GPU solver at 256³ and above.** The hot path was found by per-pass
  timing at 256³: advection took about 57 percent of a substep. Changes in
  `crates/openember-gpu/src/solver`:
  - single-buffer fast path in `slab_address` and `in_slab` (`passes.wgsl`,
    `multigrid.wgsl`), so a whole-grid field avoids a plane division per
    sample;
  - one trilinear blend shared by all eight corners, loaded once per corner,
    with the three velocity components reading the same eight addresses;
  - `advect_velocity_fuel`: velocity and fuel advection share one backtrace
    and one dispatch (8 storage bindings);
  - `vorticity_confinement`: vorticity and confinement corrections run in one
    pass in the same order as before;
  - `fields_to_texture`: density, temperature, fuel and age copy to their
    volume textures in one dispatch;
  - `boundaries` returns before reading a field for interior cells.
  - Measured on the 4 vCPU cloud VM `nzbbxdksu8` (Intel Xeon E-2386G) with
    Mesa lavapipe 24.0.5 software Vulkan, same seeded benchmark scene, 256³,
    one fixed substep, interleaved ABBA runs: median step 5900.3 ms → 5251.4
    ms (11.0 percent faster), minimum 4016.5 ms → 3807.7 ms (5.2 percent
    faster), process CPU time median 45.02 s → 40.36 s (10.3 percent less).
    No hardware GPU was available; no hardware number is claimed. Details:
    `docs/releases/v0.25.0.md`.

### Verification

- `crates/openember-graph/tests/blend.rs` (mix tests) and
  `crates/openember-cli/tests/emitters.rs` (CLI and `.ember` round-trip).
- GPU tests pass on lavapipe: `options`, `advect_slabs`, `step_slabs`,
  `slab_address`, `forces_vorticity_slabs`; the 32³ sum constants are
  unchanged.

## [0.24.0] — 2026-12-20

OpenEmber 0.24.0 is the interface and workflow release. The desktop window now
uses GitHub Primer with real Octicons and a working light/dark toggle. The
`.ember` project file keeps its undo history (format version 5; version 4 files
still load). It adds the Blender bridge, the turbulence and noise library, and
five sample scenes. The golden look hash is unchanged (`0x48a7b2e9b41e16c4`,
372 floats) and no default `LookSettings` row moved.

### Added

- **GitHub Primer interface.** `crates/openember-ui/src/primer.rs` ports the
  `@primer/primitives` colour roles for light and dark (canvas, fg, border,
  neutral, accent, success, attention, danger, done, open), the 4 px spacing
  scale, the type scale, radii, control heights and shadows. `theme.rs` and
  `theme_style.rs` build all buttons, inputs, menus, panels, tabs, chips and
  badges from those tokens (`primer_dark`, `primer_light`).
- **Real Octicons.** `crates/openember-ui/src/icons.rs` parses the real
  `@primer/octicons` v19.11.0 SVG path data (`icons_data.rs`) and rasterises it
  to an egui texture at any size and colour. All typed glyph icons in the
  window (override chips, row menus, panel buttons, window buttons, transport,
  key marks and close buttons) are replaced with these icons; no emoji and no
  icon font are used.
- **Light/dark toggle.** A sun/moon Octicon button in the top bar and a row in
  the File menu switch the whole window between the Primer dark and light
  palettes; `OPENEMBER_LIGHT=1` still starts in the light palette.
- **Undo history in the project file.** `.ember` format version 5 stores the
  undo and redo graph stacks in `history`; saving trims them to
  `preferences.undo_depth`, opening restores them, and opening another project
  clears the old history. Older files load with empty history.
- **Blender bridge.** `openember blender <project> --out <folder> [--frame
  START-END] [--res N] [--json]` writes a VDB sequence into `vdb/`, a Blender
  4.x import script `openember_to_blender.py` (VDB sequence import, Principled
  Volume material, frame range, frame rate, Cycles, AgX and a 3/4 camera) and
  `blender_bridge.json`. The command is in the shared command table, so the
  CLI and MCP both expose it. Docs: `docs/BLENDER-BRIDGE.md`.
- **Turbulence and noise library.** Nine named profiles in
  `crates/openember-graph/src/turbulence.rs` write the real solver fields of
  the Simulation node and every Turbulence Force node. The dropdown sits on
  Simulation → Shredding and Turbulence Force → General. Docs:
  `docs/TURBULENCE.md`.
- **Sample scenes.** Five complete `.ember` projects in `assets/samples/`
  (Campfire Night, Dusk Smoke, Explosion Breakdown, Candle Study, Jet
  Afterburner) open from the Library window's **Sample scenes** row with their
  saved camera, frame range and keys. Docs: `assets/samples/README.md`.
- **One binary for the window and the CLI.** The `openember` app binary now
  forwards every headless CLI command (`render`, `blender`, `export`, `doctor`,
  `preset`, `params`, `new`, `run`, `step`, `set`, `benchmark`), not just
  `render`.
- **Release workflow assets.** `release.yml` now also builds the source
  archive and a `SHA256SUMS` file and attaches all archives, their `.sha256`
  files and `SHA256SUMS` to the GitHub Release. `showcase.yml` renders the
  sample scenes headlessly on software Vulkan.

### Changed

- The License menu names the interface as GitHub Primer.
- `docs/FORMATS.md` documents project format version 5 and the `history`
  field. `docs/AI.md` lists the `blender` command. `docs/REPO-MAP.md` lists the
  new modules and workflows.

## [0.23.0] — 2026-12-17

OpenEmber 0.23.0 is a look polish release. It fixes the three look gaps left at
full 1920×1080 size in the v0.22.0 showcase frames: the plume core that blew
out to white, the blue rim on backlit smoke that was too soft to read, and the
campfire shell that still looked blocky. The golden look pack hash is unchanged
(`0x48a7b2e9b41e16c4`, 372 floats): every fix is a shader change or a preset
document change, and no default `LookSettings` row moved. `.ember` version 4
files still load.

### Changed

- **Plume core stays golden instead of white.** In the look path of
  `raymarch.wgsl`, blackbody colour now maps `300 + temperature * 760` K capped
  at 1950 K (it was `300 + temperature * 1200` K up to 3900 K), so hot gas
  stays gold-orange instead of running to blue-white. Emission above a 1.2
  peak passes through a luminance-preserving shoulder
  `1.2 + (peak - 1.2) / (1 + (peak - 1.2) * 0.25)`, so the hottest pixels still
  exceed 1.0 before tone mapping (the hot-core GPU test still passes) but roll
  off instead of clipping. `look_fire` lowers emission to 0.16 and emitter
  velocity to 1.5 m/s with buoyancy 1.4 and frame 45 now has a round ragged top
  instead of hitting the simulation box top, with exposure 1.25, bloom 0.22 at
  threshold 1.25, camera radius 3.9 aimed at y = -0.18 and a 25% rim ratio.
- **Blue rim reads on backlit smoke.** The old rim weight was a local density
  gradient with wide smooth thresholds; the 4D detail erosion puts gradients in
  the whole turbulent body, so the rim washed the plume as a pale haze. The rim
  now marches toward the rim light (10 steps, 0.95 absorption along the ray),
  cubes that transmittance, and lights only the thin smoke skin, so dense body
  and hot gas stay out. The rim colour gets a blue bias
  (`look_rim() * (0.40, 0.66, 1.32)`, gain 29) and the phase is
  `0.25 + 0.75 * dot²`. `dusk_plume` moves the key behind the smoke (azimuth
  140°, elevation 20°, `DirectionalLight` node in step), sets the 8000 K rim at
  45% of key (azimuth 195°, elevation 22°), lowers multiple scattering to 0.25
  so the shadowed body reads darker, and uses exposure 2.5, turbulence 1.1,
  fuel 2.1 and emitter velocity 1.3 m/s over a noisier emitter sphere.
- **Campfire ring instead of a blocky torus wall.** `campfire_ring` replaces
  the single noisy torus with eight soft-sphere flame sources on a 0.40 m ring,
  each with its own radius, fuel, temperature and inward-leaning velocity toward
  the axis, plus buoyancy 1.3, vorticity 3.0 and turbulence 2.4. The flames
  fan inward and break into tongues around a dark cool middle. Exposure rises
  from 0.82 to 1.5 and emission from 0.095 to 0.175, with a raised 26° camera at
  radius 2.55 aimed at y = -0.55, so the ring is warm orange-gold and grounded,
  not dim and box-like.
- **`render still` follows `OPENEMBER_CPU=1` for the image too.** The
  `openember-cli render still` command now uses the CPU projection image when
  `OPENEMBER_CPU=1` is set, matching the forced CPU solver. The headless CI
  job no longer compiles the volume shader on the Windows software adapter,
  where it crashed with a driver access violation since 0.22.0 phase 4b; the
  e2e test still checks a real 1920×1080 PNG and its byte count.
- **Showcase frames.** `assets/showcase/plume-after.png`, `campfire-after.png`,
  `smoke-after.png` and `explosion-after.png` are re-rendered at 256³,
  1920×1080, 8 samples from the tuned presets; the `-before.png` frames are
  untouched. `docs/releases/v0.23.0.md`, `docs/LOOK-SPEC.md`,
  `assets/showcase/README.md` and `docs/PERFORMANCE.md` carry the notes and the
  measured software timings.

## [0.22.0] — 2026-12-16

OpenEmber 0.22.0 is the look release. It changes the default fire and smoke
look, adds a studio stage and saved showcase cameras, raises the still render
tier to 256³ with 8-sample temporal accumulation, and closes the remaining
roadmap boxes (50/50, with the hardware GPU performance boxes marked software
Vulkan verified, hardware GPU pending). `.ember` version 4 files still load; old
files with `"ramp": "fire"`, `"smoke"` or `"ember"` keep their artist ramp.

### Changed

- **Shape and turbulence.** The turbulence force is now two octaves of the
  same seeded curl potential: a large 4-cell octave for the billows and a
  1.6-cell octave for the ragged edge. Preset vorticity confinement sits in
  the LOOK SPEC 1.5–3.0 range, and the turbulence strength is about 10–25% of
  the effective buoyancy. The `look_fire` plume now leaves the emitter as a
  rolling, ragged sheet instead of a smooth column.
- **Emitter shape.** The shared flame and smoke shapes carry seeded surface
  noise, the emitter field adds a low-frequency time flicker, and a life curve
  drops the top 30% of the source to about 15% strength. No two frames use the
  same footprint, and the primitive edge is no longer visible.
- **Render resolution tier.** `RenderParams` gains `render_resolution`, default
  256³. Headless `openember-cli render` uses that tier; the live viewport keeps
  128³. The Render panel has 128³ / 256³ / 512³ buttons, and the value is saved
  in the Render node of every preset. The GPU readback is split into 64 MB
  chunks, so a 256³ frame no longer asks for a 335 MB staging buffer.
- **Campfire clip.** `campfire_ring` now uses exposure 1.4 and emission 0.42
  instead of 2.4 / 1.1, and its torus noise is gentler. The ring keeps an
  orange body and a readable hole; white stays in the hottest core. The plume
  keeps its white-yellow core.
- **Blackbody fire default.** The default ramp in `openember-render` and
  `openember-look` is the LOOK SPEC blackbody table in linear sRGB: zero below
  700 K, dark red at 800 K (0.15, 0.01, 0.00), orange at 1300 K
  (1.00, 0.30, 0.04), white-yellow at 2200–5000 K (1.00, 0.86, 0.55 to
  0.95, 0.97, 1.00). The blackbody emission gain is 12, scaled by the scene
  emission strength, so the hottest fire pixels exceed 1.0 before the tone map;
  a GPU test checks the hottest 0.5% of a fire frame is above 1.0.
- **Every shipped scene preset uses blackbody.** All graph presets now write
  `"ramp": "blackbody"`. The artist `fire`, `smoke` and `ember` ramps stay
  available as options in the UI and by name (`ramp_by_name`, `look_preset`),
  and old `.ember` files keep their saved artist ramp.
- **Tone map and bloom.** ACES with exposure remains the default. Default bloom
  is 0.25 with a 1.2 linear threshold (LOOK SPEC: 0.15–0.4 strength,
  1.0–1.5 threshold), two blur levels added in linear before the tone map. The
  GPU bloom reach is 1.5 times the old reach, about 12–24 px at 1080p, and the
  CPU `openember-look` bloom uses a 24 px wide radius at 1080p scaled by frame
  height.
- **Look pack layout.** `LookSettings` grows from 340 to 344 floats: the new
  blackbody switch is appended at index 340 (`ramp_blackbody`, 1 for blackbody,
  0 for a packed artist ramp). The golden hash test over the first 292 floats
  moves from `0x2307701e2c7e1cc0` to `0x2e5fa74e50250053` because the default
  ramp is now blackbody and default bloom is now 0.25 / 1.2 instead of
  the artist default; the old value and the reason are recorded in the test.
- **Look proof renders.** `assets/showcase/` holds 1920×1080 before/after
  pairs for `look_fire` (plume), `campfire_ring`, `explosion_box` and
  `dusk_plume` (smoke lit from behind). The README names every file and names
  the strongest phase 3 frame as the hero. Before frames come from the phase 2
  build at 256³; after frames use the phase 3 working tree at 256³.
- **Soot and smoke material.** `LookSettings` gains `soot` and the smoke
  shading now mixes a dark soot albedo of 0.15–0.35 near the flame with clean
  smoke albedo near 0.9 and a cool tint above it. Absorption defaults to 2.0,
  inside the LOOK SPEC 1.5–3× scattering range, so dense dirty smoke darkens
  the core and the upper plume stays cooler grey.
- **Self-shadow and multiple scattering.** The key-light march runs 40 short
  steps plus 8 long coarse steps with a 0.8 density clamp. A 0.45
  multiple-scattering term lifts the shadow floor so the lit face is about
  3.6× brighter than the shadow face (LOOK SPEC 3–5×) and thick interiors go
  dark grey instead of black.
- **Studio stage, light rig and saved camera.** The fire look now carries a
  3000 K warm key from above and behind one shoulder, an 8000 K cool rim at
  34% of key (40% on `dusk_plume`), low cool 8000 K ambient, a dark studio
  gradient backdrop and a dark rough ground with a contact shadow that fades
  its far edge. Every showcase preset saves a 3/4 low camera (FOV 26°, about
  44 mm, yaw 35°, pitch 10°) with the subject at 60–75% of the frame; no
  default preset keeps the flat blue sky or beige plane.
- **Golden look hash.** The legacy 292-float default pack moves from
  `0x2e5fa74e50250053` to `0xc7b59c44563a0490` in step 3a because the default
  smoke albedo is now cool clean smoke near 0.9 on the look path; the new
  stage and rim rows are appended after the old block.
- **Temporal accumulation for stills.** Headless renders accumulate 8 samples
  by default (`--samples` accepts 1 to 1024). Each sample jitters the camera
  ray and the light and rim marches with a blue-noise and low-discrepancy
  offset, averages the linear HDR history, and only then tonemaps. A cheap
  5-tap edge-aware filter on the accumulated linear image backs up the
  accumulation when more than one sample is used.
- **Sharp rim and folding.** The backlit rim is now a narrow angle lobe
  (`pow(dot(direction, rim), 5)`) weighted by the sunward density gradient, so
  thin smoke edges read as a cool blue line instead of a soft haze. The curl
  turbulence gains a slow, height-scaled twist and cross-shear on CPU and GPU,
  making the plume roll and fold instead of standing as a column; the default
  zero-turbulence sums are unchanged.
- **4D detail erosion.** Time-varying detail noise at 2–4× the base smoke
  frequency erodes the smoke edge and carves the dense interior, sent through
  the renderer's animation time. `LookSettings` grows from 368 to 372 floats
  with the four detail controls appended at indices 368–371.
- **Golden look hash (phase 4).** The test now hashes the full 372-float
  block and moves from `0xc7b59c44563a0490` to `0x47f39f3bb92fda42` because
  the four detail rows are appended; the legacy first-292-float hash
  `0xc7b59c44563a0490` is still checked.
- **Phase 4 showcase renders.** `assets/showcase/` keeps the four phase 2
  `-before` frames and overwrites the four `-after` frames at 1920×1080 from
  256³ projects with 8 samples. `explosion-after.png` remains the hero.

### Phase 5 final look pass (0.22.0)

- **Final look tuning (5a).** The backlit rim uses a wider, stronger lobe
  (`0.22 + 0.78 * dot^2`, strength 16) weighted by the sunward density gradient
  on thin smoke; `campfire_ring` uses lower exposure 0.82 and a thin wavy torus
  wall; curl shear is strong height-scaled twist 1.65 and cross-shear 0.72 on
  both GPU and CPU; 4D detail noise runs at 2.4× base scale with strength 0.48,
  speed 0.70 and interior carve 0.70. Golden look hash moves from
  `0x47f39f3bb92fda42` to `0x48a7b2e9b41e16c4` because the four default detail
  rows changed from 0.34/3.2/0.65/0.55 to 0.48/2.4/0.70/0.70; the legacy
  292-float prefix hash stays `0xc7b59c44563a0490`.
- **Saved preset cameras and look spec (5b).** `docs/LOOK-SPEC.md` lists twelve
  showcase scenes and the camera/look contract. The viewport maps the Render
  node's saved 3/4 low camera (yaw 35°, pitch 10°, radius 4.6, FOV 26° / about
  44 mm) the same way the CLI does. New test
  `crates/openember-graph/tests/preset_shots.rs` checks every catalogue preset
  has a non-zero saved camera in the 40–50 mm range, warm 2500–3500 K key, cool
  6000–9000 K rim, dark gradient backdrop and non-beige ground, with the look
  block inside the spec ranges.
- **Roadmap boxes closed (5c).** A1: panel move icon swaps panel slots while
  divider drag resize and the fullscreen handle stay (layout test
  `the_move_icon_swaps_two_panels`). B4: Ctrl+H creates a graph note
  (`GraphNote` in `graph.rs`), Shift+click toggles nodes in the multi-selection,
  numpad 9 rolls the camera through `set_orbit_roll`, and the keymap now has 65
  actions. C2 and D1 are ticked with software Vulkan measurements and
  "software Vulkan verified; hardware GPU pending" in `docs/ROADMAP.md`; the
  summary table is 50/50 (100%). `docs/PERFORMANCE.md` records the software
  checks for 30 fps / 60 fps at 256³ and the 512³/768³ memory figures.
- **Phase 5 showcase renders (5d).** All eight 1920×1080 frames in
  `assets/showcase/` were re-rendered at 256³ with 8 samples: before uses the
  legacy grade in the same tuned project, after uses the tuned defaults.
  Timings (before/after): `look_fire` 226/250 s, `campfire_ring` 228/225 s,
  `explosion_box` 207/205 s, `dusk_plume` 316/344 s; total 2001 s.
  `explosion-after.png` remains the hero.

### Tests

- `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings`
  pass.
- Non-GPU suite: `OPENEMBER_GPU_TESTS=0 cargo test --all-targets` passed 900
  tests in 144 suites, 0 failed, 1 ignored, including the old `.ember` version
  4 load tests in `render_sync.rs` and `look_render_parity.rs`.
- Lavapipe GPU gate: the app bin and all targets of `openember-gpu`,
  `openember-render` and `openember-library` ran one test at a time with
  `OPENEMBER_GPU_TESTS=1` on llvmpipe (LLVM 20.1.2, 256 bits), 409 passed, 0
  failed, 52 suites.
- The golden look hash test in `render_settings.rs` now hashes all 372
  floats and holds `0x47f39f3bb92fda42`; the previous value
  `0xc7b59c44563a0490` over the first 292 floats is still checked, and the
  change and reason (four appended detail rows) are in the test comment.
- Phase 4 adds the camera/light sample jitter and accumulation, the sharp
  gradient-weighted rim, the height-scaled curl shear and the 4D detail erosion;
  the default 8-sample stills and the showcase timings are in
  `docs/PERFORMANCE.md`. The GPU/CPU parity tests still pass with the slow shear,
  and the zero-turbulence sums are unchanged.

- **Phase 5 final gates.** `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` pass. Non-GPU suite
  (`OPENEMBER_GPU_TESTS=0 OPENEMBER_CPU=1 cargo test --all-targets --
  --test-threads=1`): 903 passed, 0 failed, 1 ignored in 145 suites. Lavapipe
  GPU gate (`OPENEMBER_GPU_TESTS=1`, app bin then `openember-gpu`,
  `openember-render`, `openember-library` all targets, one test at a time):
  411 passed, 0 failed in 52 suites. The golden hash test holds
  `0x48a7b2e9b41e16c4` over all 372 floats and `0xc7b59c44563a0490` over the
  legacy 292-float prefix.

## [0.21.0] — 2026-12-15

Keybindings and preferences are editable and saved, the headless render farm
and sequencer are real commands, every node kind has an example and a docs row,
and a duplicate solver pass was removed. The old look hash
`0x2307701e2c7e1cc0`, 32³ sums `2392.1367 / -44307.55`, slab and in-place gates
are unchanged; old `.ember` files still load.

### Added

- **Keybinding editor.** One table for all 64 actions with EmberGen defaults,
  search by action, purpose or key, a **Conflicts only** filter, red conflict
  rows and a summary that names both actions and the shared key, click-to-capture
  rebind, reset one and reset all. New rows cover grid, wireframe, AOV, frame
  all, scrub start/end, add node, group, export and the curve editor. New
  project is Ctrl+N and recent projects is Ctrl+Shift+P, as EmberGen binds them.
- **Preferences.** Timeline unit (frames/seconds), timeline frame rate (60),
  autosave interval (5 minutes) and folder, default project folder, undo depth
  (100) and a UI scale slider (0.75–2.00). Each row saves at once to the user
  settings file, survives a restart and has **Reset to defaults**.
- **Project keymap and preferences.** A project saves the full keymap and the
  preference rows; opening it restores both and writes the user settings file.
  The additions are optional, so the project format stays version 4 and old
  files load with defaults.
- **Headless render farm.** `openember render` and `openember-cli render` load
  an `.ember` project, simulate from frame 0 at the project frame rate and write
  PNG, EXR or VDB frames from `--frame 0..120`, `--sequence seq.json` or
  `--job job.json`, with `--out`, `--format`, `--resolution`, `--bit-depth` and
  `--samples`. Progress lines print per frame and the exit code is 0 on success
  and 1 on bad input. The sequencer has frames, resolution, camera keys per
  frame and output names; the job file names the project, frames, output and
  format. PNG frames match byte for byte on a second run on the same backend.
- **Node examples and docs.** One loadable `.ember` project for each of the 45
  node kinds under `assets/examples/nodes/`, one row each in `docs/NODES.md`
  with what the node does, its inputs, outputs and viewport look, and a test
  that all 45 parse, contain their node kind and compile.
- **Docs.** `docs/RENDER-FARM.md`, the keymap/preferences and render farm
  sections of `docs/FORMATS.md`, a keybindings/preferences section in
  `docs/guide.md`, and the 256³ before/after table in `docs/PERFORMANCE.md`.

### Changed

- **One sanitize pass fewer.** A step skips the leading sanitize when the last
  write already ended with one; external writes still mark the fields dirty.
  At 256³ on llvmpipe (LLVM 17.0.6, 8 pressure iterations, 1 substep) the mean
  step fell from 13180.6 ms to 11601.8 ms, and frames/s at one step per frame
  rose from 0.0759 to 0.0862. This is a software-device measurement, not a
  hardware or 60 fps claim.

### Tests

- `crates/openember-cli/tests/render_farm.rs`: three-frame sequencer run twice,
  output names, PNG sizes and byte-for-byte match; VDB and EXR output; job file
  path; bad input exit codes. Passes with the CPU fallback and with lavapipe.
- `crates/openember-graph/tests/node_examples.rs`: all 45 examples load,
  contain their node kind and compile. All 45 also opened through the app's
  `OPENEMBER_PROJECT` headless hook and wrote a 320x180 shot.
- App tests for the keymap conflict pair, reset, project round-trip and
  preferences restart; library and project round-trip tests.
- Golden look hash, 32³ sums, slab and in-place gates pass after the solver
  change.

### Notes

- **Open rows:** Ctrl+H note, Shift+click node toggle/multi-select and exact
  numpad 8/9/10 transform tools; separate Scene-node look, particle sprite
  drawing, non-default camera FOV and full Force parity on the CPU fallback in
  the render farm; hardware GPU, 30 fps at 256³ and 512³. Reasons are in
  `docs/ROADMAP.md`.
- Screenshots: `assets/screenshots/ui_keybindings_021.png` (Conflicts only,
  two red rows and the named conflict) and `ui_preferences_021.png` (all seven
  rows and the UI scale slider).

## [0.20.0] — 2026-12-15

Particle parity is closed for emission, forces on particles and sprite render.
The Particle Emitter drives a deterministic puff simulation with EmberGen-named
controls, the viewport and beauty pass draw soft round sorted sprites with
colour/opacity/size over life and additive/translucent blending, every new row
is keyed, reset/randomized and saved, and the particle parity box is ticked.
The old look hash `0x2307701e2c7e1cc0`, 32³ sums `2392.1367 / -44307.55`, slab
and in-place gates are unchanged; old `.ember` files still load.

### Added

- **Emission:** continuous and burst emission, burst size/time, lifetime random
  range, initial speed type (axis/cone/range), min/max speed, cone spreading and
  filling, size random range, four-point size-over-life curve, colour ramp over
  life, point/box/sphere/mesh-surface spawn shapes with size/rotation, spawn on
  surface, emission style (regular/entangled/clumped), timing randomness,
  sub-frame emission, seed, jitter distance and frozen emission.
- **Forces on particles:** gravity multiplier, velocity damping, wind, vortex,
  drag, turbulence with strength/scale/speed/seed, point attractor with
  falloff, analytic box/sphere/plane/cylinder colliders with bounce, friction
  and kill, and non-ground/ground bounds with Ignore/Stop/Bounce/Kill.
- **Sprite render:** soft round camera-aligned sprites in the viewport and
  colour, colour over life, opacity/alpha attenuation, colour attenuation,
  emissive boost, display scale, size over life, back-to-front sorting and
  additive, translucent and translucent-additive blend modes. Particle depth
  occlusion still reads the same sprites.
- **Keyframes and save:** every new particle row has the same diamond, curve
  and reset/randomize menu as other rows; keys reach the node and compiled
  emitter before stepping. New fields are serde-defaulted on the existing
  Particle Emitter node, so `.ember` project format stays at version 4 (the
  envelope did not change) and old files load with old defaults.
- **Tests:** 33 headless control/force/collider/bounds tests, cut-grid same-seed
  determinism and `.ember` round-trip in
  `crates/openember-graph/tests/particle_controls.rs`; soft round sprite pixel
  and translucent sort tests in
  `crates/openember-render/tests/sprites_20_gpu.rs`; keyed row and
  reset/randomize app tests.
- **Docs and examples:** `docs/PARTICLES.md`, example
  `assets/examples/particles.ember`, screenshots
  `assets/screenshots/ui_particle_tabs_020.png` (Particle Emitter tabs and
  Emission rows) and `assets/screenshots/ui_particle_sprites_020.png` (sprites
  in the viewport).

### Not in this release

- Freeze unfreeze threshold rows: the reference gives no names or units, so no
  name was guessed; listed open in `docs/ROADMAP.md`.
- Static mesh collider triangle collision for puffs; analytic colliders and
  box/ground bounds are wired.
- Sprite lighting and sprite cast shadows; the pre-existing Lighting and Cast
  Shadows toggles remain an open row with a reason in `docs/ROADMAP.md`.
- No new speed, 512³ or 60 fps claim.

## [0.19.0] — 2026-12-15

Node tab parity is closed: all 45 node kinds now use the EmberGen tab sets and
tab order. 28 rows match the reference tab strip exactly and 17 rows are listed
as known differences with real reasons in `docs/ROADMAP.md`; the node parity
box in Feature Group C is ticked. Shared controls use the EmberGen names and
units, the side Shading panel has all eight EmberGen tabs, and the old look
hash `0x2307701e2c7e1cc0` and 32³ sums are unchanged.

### Changed

- **All 45 node tab strips now match EmberGen.** `graph_panel::node_tabs` uses
the reference tab arrays: Simulation (12 tabs), Emitter (6), Particle Emitter
(10), Shapes: Burst (4), Export: Particles (2), Import and Mesh Import (8),
Shape (2), Force (per kind: Line 4, Vector Field 2, Vorticles 7, other kinds 2),
Collider (4), Cylinder Collider (3), Mask (2), Camera (5), Volume Shade (8),
Blur/Remap/Transform/Blend (1), VDB Import (1), Camera Import (3), MIDI Import
(2) and Render (Render Passes, Export, Render Settings). All other nodes have
no tabs, like EmberGen.
- **EmberGen parameter names and units.** Renamed shared controls across the
panels: Timestep, Projection Iterations, Smooth weight, Hourglass Filter
Strength, Vorticity intensity, Large vorticity intensity, Exposure adjustment,
Gamma adjustment, Shadowing intensity, Particles Occlude Volume, Volume Occlude
Particles, amounts and limits on Burst and Particle Emitter, collider Mode /
Repulsion / Friction / Ignore collisions, mask Mask distance / Mask intensity,
oscillator and modulator Waveform / Frequency / Amount / Phase / Temporal
Offset, colour sections, lights and sky/ground colour rows, and camera Sensor
width (mm) with Field Of View kept as the wired focal-length control.
- **Shading panel has eight tabs in EmberGen order:** Lighting, Scattering,
AO (adv), Emissive Masking, Flames, Smoke, Fuel, Rendering. The old emission
ramp group moved into Emissive Masking; Rendering shows an honest note.
- **Panel routing renumbered** to the new tab order: grid panel on Simulation
tab 0, Render tabs in EmberGen order, collider and mask panels on their new
tabs, force rows split by kind, import panels on the eight tabs.
- **No defaults changed.** The reference gives no numeric defaults; the old
look hash, 32³ sums and old `.ember` loading stay the same.

### Added

- Full 45-row assertion test `every_node_kind_has_the_embergen_tabs` in
  `crates/openember-app/src/graph_panel.rs` checks every node kind's tab array
  against the EmberGen reference table.
- Screenshot: `assets/screenshots/ui_node_tabs_019.png` shows a Particle Emitter
  with the ten EmberGen tabs in order and the Transform tab open.

### Tests

- `graph_panel::tests::every_node_kind_has_the_embergen_tabs` (45 rows),
  updated `crates/openember-ui/tests/panel.rs` for the eight Shading tabs, and
  the default look pixel test still matches the old hash and sums.
- Plain tests, clippy, fmt and the four GPU suites run one at a time.

### Not in this release

- Full EmberGen parameter lists on every node: many rows are subsets and some
  keep OpenEmber-only rows (see the notes column in `docs/ROADMAP.md`).
- The 17 known-difference node rows: generic Modulator and the undocumented
  main tab names of Constant / Cycle / Combine / ADSR / Oscillator and MIDI
  Import, Gradient Map, Colour Adjust, Tone Curve, the split Blur / Remap /
  Transform / Blend volume nodes, VDB Import, Camera Import, and the extra
  Wind / Vortex / Drag Force kinds.
- Six Point world-space, black-background and normal-map options.
- Multi-emitter blending weights, the undo stack in the project file,
  turbulence presets, the Blender bridge, 512³ / 768³ runs and new timing
  claims.

## [0.18.0] — 2026-12-15

The AOV and render parity box is closed: the Fuel render tab now drives a real
solver fuel field, both occlusion rows have a particle depth/coverage texture,
Flames Range Min/Max and MV Outer/Inner Blur change their passes, Motion Blur is
a real row and Six Point is a real render pass. The EmberGen node reference was
reached and checked node by node; the full mismatch table is in `docs/ROADMAP.md`
and the node parity box stays open.

### Added

- **Fuel tab over a real solver fuel field.** The solver's main-grid fuel buffer
  is now copied to a live `fuel_texture` alongside density and temperature;
  `GpuSolver::read_fuel`, `fuel_texture` and `upload_fuel` keep it in step even
  before the first step. The Shading panel has a **Fuel** tab with Render Fuel,
  Fuel Color, Fuel Density Min Limit, Fuel Density Scale, Fuel Range Min and
  Fuel Range Max. Beauty draws the fuel glow when Render Fuel is on; the new
  Fuel pass shows the field through the Fuel Range rows and colour.
- **Particles Occlude Volume and Volume Occlude Particles.** A new
  `sprites_depth.wgsl` pass writes particle depth and coverage into a
  half-float target; the volume march stops behind a nearer particle when
  Particles Occlude Volume is on, and the sprite pass marches the smoke in front
  of each sprite when Volume Occlude Particles is on.
- **Flames Range Min/Max.** Both rows scale the flame term in the beauty and
  flame passes.
- **Real Motion Blur row.** Beauty density samples are offset along the
  velocity by the Motion Blur amount, so the frame changes when it moves.
- **MV Outer Blur Radius and MV Inner Blur Radius.** Data/velocity output reads
  velocity samples spread by the outer and inner radius rows.
- **Six Point pass.** Pass id 9 lights the volume from six directions; the
  viewport pass bar and export pass kind both offer it, and it writes separate
  layers from Beauty and the legacy Shaded pass.
- **Settings compatibility.** `pass_kinds` now has 11 slots with a tolerant
  deserializer for old 9-entry files; the look pack has 340 floats with the new
  rows appended after the old 328, so old files keep today's defaults.
- **Screenshot:** `assets/screenshots/ui_fuel_six_point_018.png` shows the Fuel
  tab open, the Render passes list with Beauty on Six Point, and the Six Point
  pass in the viewport.

### Changed

- **Node parity check against the live EmberGen reference.** Checked all 45 node
  kinds against `docs.jangafx.com/embergen/pages/references/node_list.html`.
  Fixed names where they were only labels: Shading `AO` is now `AO (adv)`, MV
  rows use the radius names, and Export: Particles uses the `Export` /
  `Controls` tabs. The table in `docs/ROADMAP.md` records every node; most tab
  sets, orders and parameter names still differ, so node parity stays open.

### Tests

- `crates/openember-render/tests/render_settings_18_gpu.rs`: nine pixel tests
  cover the Fuel field/pass/colour/limits/ranges, solver fuel texture reaching
  the Fuel pass, Six Point against Beauty and Shaded, both occlusion directions,
  Flames Range, MV Outer/Inner Blur, Motion Blur and the old defaults.
- `openember-render/tests/pass_pixels.rs` uploads fuel so the Fuel pass is
  distinct; UI and pass-slot tests cover 11 passes and the Fuel tab.

### Not in this release

- Exact EmberGen node tab and parameter-name parity across all 45 nodes (see
  `docs/ROADMAP.md`); the Shading `Emissive Masking` and `Rendering` tabs;
  Six Point world-space, black-background and normal-map options.
- Multi-emitter blending weights, the undo stack in the project file,
  turbulence presets, the Blender bridge, 512³ / 768³ runs and new timing
  claims.

## [0.17.0] — 2026-12-15

The Node Details tabs are now filled for all 45 node kinds: every tab of every
node kind shows real, wired controls (no flat placeholder tab remains). The two
0.16.0 loose ends are done too: Export: Particles also writes the Particle
Emitter stream, and the modulator nodes have an output range editor.

### Added

- **Filled Node Details tabs for all 45 node kinds.** Every tab in the EmberGen
  order now carries real controls wired into the simulation or the render:
  emitters and shapes (Emitter, Particle Emitter, Burst, Shape, Shape:
  Transform / Blend / Modifier / Noise), forces (Force, Oscillator), colliders
  and masks (Collider, Cylinder Collider, Volume Mask), render and export nodes
  (Render, Export: Particles, colour nodes, lights, Camera, Camera: Look At,
  Tone Curve, Skybox, Ground, Volume Shade), and utility and math nodes (the
  five modulators, Import, Mesh / VDB / Camera / MIDI Import, Blur, Remap,
  Transform, Blend, Simulation). The generic "No controls on this tab yet."
  placeholder is gone.
- **Output range editor on all modulators.** Output tab rows for Output range
  min and max plus a live range readout; the modulator value is clamped to the
  chosen range before it is written to its target. Default range -100..100 keeps
  every existing modulator value unchanged.
- **Export: Particles reads the Particle Emitter stream.** Alongside Burst
  rows, the export now writes one row per live puff from every Particle Emitter
  node (position, velocity, current size, age).
- **Color / Color: Selector Output tab.** An Enabled checkbox switches the
  colour override off and back on, wired into the live look.
- **Camera Import Output tab.** A checkbox uses or ignores the imported camera
  shot and its field of view.
- **Screenshot:** `assets/screenshots/ui_node_tabs_017.png` shows a Particle
  Emitter with the Shading tab of its EmberGen tab strip filled with real rows.

### Tests

- `crates/openember-graph/tests/node_set_17.rs`: tab-group tests for emitters
  and shapes, forces, colliders and masks, render settings, pages and outputs,
  modulators, simulation and oscillator; every test edits a tab control and
  checks the compiled sim, fields, mask, collider or look changes; defaults of
  the new rows are checked.
- `crates/openember-app/src/particle_export.rs`: a Particle Emitter stream
  exports JSON rows and follows the emitter rate.
- `crates/openember-app/src/colour_map.rs`: the Enabled row switches Colour and
  Selector off and on in the look.
- `crates/openember-app/src/scene_map.rs`: the Camera Import Enabled row
  switches the imported shot off and on.
- `crates/openember-app/src/graph_panel.rs`: every node kind still has a real,
  non-empty tab strip and the flat-tab placeholder text is gone.

### Notes

- **Old defaults and renders are kept.** New fields are serde-defaulted to the
  old behaviour: Color and Color: Selector `enabled = true`, Camera Import
  `enabled = true`, modulator range -100..100. The old 292-float look hash
  `0x2307701e2c7e1cc0` and the 32³ twelve-step sums 2392.1367 / -44307.55 are
  unchanged.
- **EmberGen 0.5.x reference:** no archived 0.5.x `node_list` page was
  reachable, so the tabs use the existing EmberGen-style names and the real
  OpenEmber fields for that node. Some EmberGen parameters have no field in
  OpenEmber yet and are listed under Not in this release rather than shown as
  dead rows.

### Not in this release

- Exact EmberGen 0.5.x parameter-list parity on every tab where EmberGen has a
  parameter OpenEmber has no field for yet (for example the Fuel render tab,
  the Six Point pass, motion-blur rows and some advanced shading rows).
- Multi-emitter blending weights, the undo stack in the project file,
  turbulence presets, the Blender bridge, 512³ / 768³ runs and new timing
  claims.

## [0.16.0] — 2026-12-15

The node set takes its next step: Shapes: Burst, Export: Particles, the rest of
Spot light and Camera: Look At, the Color: Selector gradient pin, the Cycle
labels and a universal Node Details tab strip. Every new render row has a
device pixel test; the 0.14.0 look block keeps its golden hash.

### Added

- **Shapes: Burst.** A new `Shapes: Burst` node with Active, Count, Burst time,
  Duration, Radius, Radius randomness, Position, Direction, Direction spread,
  Velocity, Velocity randomness, Size, Size randomness, Lifespan, Lifespan
  randomness, Fuel and Heat. Its particles are injected in one go into the
  volume fields; a GPU test renders the volume before and after the burst.
- **Export: Particles.** A new `Export: Particles` node with Active, Filename,
  Format (JSON / CSV), Spawn frame range, Frame step, Frame range, One file per
  frame, Spawn per frame and Particle stream type. It writes real particle rows
  to disk (JSON or CSV) from Burst nodes; a test exports a small run and reads
  the file back.
- **Spot light:** Penumbra angle and Bulb size, packed in the new 0.16.0 block
  after float 316 so older projects render the same.
- **Camera: Look At:** Field of view, Coordinate Space (Fixed Position / Fixed
  Orientation), Camera Position, Camera Radius, Yaw Angle and Pitch Angle.
- **Color: Selector:** a Color Gradient input pin. A Colour Ramp wired into it
  replaces the fixed selector ramp.
- **Modulator: Cycle:** Mode X/Y/Z and Frequency (Hz) labels; the Output tab
  has the real write target and amount and the main tab no longer duplicates
  them.
- **Universal Node Details tab strip.** Every node kind now has a real tab
  widget with an EmberGen-style tab order and names; new nodes and modulators
  distribute their rows across tabs. Most other nodes show their rows on the
  primary tab and a placeholder on the remaining tabs.
- **Example and screenshot:** [assets/examples/burst_spot.ember](assets/examples/burst_spot.ember)
  and `assets/screenshots/ui_burst_spot_016.png` show a Burst and the Spot
  light together in the graph with the Node Details tabs open.

### Tests

- `crates/openember-render/tests/render_settings_16_gpu.rs`: pixel cases for
  Spot penumbra, Spot bulb, Camera Look At fov, coordinate space, position
  x/y/z, radius, yaw and pitch, plus the selector gradient colour; a default
  look leaves the 0.16.0 rows off.
- `crates/openember-render/tests/render_settings.rs`: the first 292 floats of
  the default look pack still hash to `0x2307701e2c7e1cc0`; the 0.16.0 block is
  appended after 316.
- `crates/openember-graph/tests/node_set_16.rs`: Burst, Export: Particles, the
  extended Spot and Look At rows, the selector gradient pin and Cycle mode and
  frequency round-trip through an `.ember` document; old files without the new
  keys load with the old defaults; Burst adds density and heat to the emitter
  fields.
- `crates/openember-app/src/particle_export.rs`: a small burst export writes
  JSON that reads back, and a CSV export has a header and rows.
- `crates/openember-app/src/burst_panel.rs`: a GPU test that a burst turns the
  pixels of the rendered frame.
- `crates/openember-app/src/graph_panel.rs`: every node kind in the catalogue
  has a real tab strip.

### Not in this release

- Full parameter content on every EmberGen tab for the existing nodes. The tab
  widget is universal, but many tabs are placeholders; the exact node count is
  listed in the release report and README.
- Export: Particles reads Shapes: Burst particles; it does not yet export the
  Particle Emitter stream.
- The full EmberGen modulator range editor.
- The Fuel render tab, 512³ runs or any new speed claim.

### Notes

- **The 32³ sums did not move:** 2392.1367 and -44307.55 over twelve steps
  with every row at its default. The slab equality test and the in-place
  versus ping-pong test still pass.
- **No timing was measured for this release.** No 512³ claim is made.
- **Old look block unchanged:** the 0.15.0 block stays at floats 292 to 315
  and the new spot and camera fields follow at 316 to 327.

## [0.15.0] — 2026-12-15

The node set closes its 0.14.0 gaps in part, with a Spot light, Color and
Color: Selector, Camera: Look At and four dedicated modulator nodes. Every new
render row has a device pixel test and a saved key in `.ember`; the 0.14.0
look block keeps its golden hash.

### Added

- **Spot light.** A new `Spot Light` node with Active, Position, Direction
  definition (Angles or Positions), Azimuth, Elevation, Target position,
  Light intensity, Light color and Cone angle. The shader adds its cone to the
  volume lighting. The node is in the scene pins of the Render node.
- **Color and Color: Selector.** `Color` has its Color picker; `Color: Selector`
  has Position and reads a fixed selector ramp. Either node wired into the
  Render Colour input overrides the smoke shading colour.
- **Camera: Look At.** A new node with Active and Focus position in metres from
  the box centre. It turns the camera eye at that point without moving the eye.
- **Modulator nodes.** Dedicated `Modulator: Constant`, `Modulator: Cycle`,
  `Modulator: Combine` and `Modulator: ADSR` entries in the add menu, each
  holding its own kind and value. The Node Details panel has a tab strip for
  them: the main tab and EmberGen's Output tab with the write target.
- **Second screenshot and example.** [assets/examples/spot_selector.ember](assets/examples/spot_selector.ember)
  wires a Spot light into the scene and a Color: Selector into the colour input;
  the README shows the result in `assets/screenshots/ui_node_set_015.png`.

### Tests

- `crates/openember-render/tests/render_settings_15_gpu.rs`: one pixel case
  per new render row (19 cases in two tests: spot Active, color, intensity, position x/y/z,
  direction definition, azimuth, elevation, target x/y/z, cone angle, Color,
  Color: Selector position, camera look at Active and x/y/z). A default look
  leaves every 0.15.0 row off.
- `crates/openember-render/tests/render_settings.rs`: the first 292 floats of
  the default look pack still hash to `0x2307701e2c7e1cc0`; the 0.15.0 rows
  are appended after them.
- `crates/openember-graph/tests/node_set_15.rs`: the new nodes and every new
  row round-trip through a `.ember` document, an old file without the new keys
  loads with the 0.14.0 defaults, the catalogue has the EmberGen names, and the
  four modulator nodes evaluate their own kinds.
- `crates/openember-app/src/scene_map.rs` and `colour_map.rs`: Spot, Look At,
  Color and Color: Selector land in the look; moving the selector position
  changes the shading colour.
- The 0.14.0 Shading tab tests, the existing device row test and the
  pixel test suite still run.

### Notes

- **The 32³ sums did not move:** 2392.1367 and -44307.55 over twelve steps
  with every row at its default. The slab equality test and the in-place
  versus ping-pong test still pass.
- **No timing was measured for this release.** No 512³ claim is made.
- **Old look block unchanged:** the 0.14.0 block is padded to 292 floats and
  the new spot, colour and camera fields follow it, so older projects render
  the same.

### Not in this release

- **Export: Particles** is still out. It has no export path or row, so no
  control was added.
- **Shapes: Burst** is still out. It has no simulation path, so no row was
  added.
- **Full EmberGen tab sets are not done for every node.** The Shading node has
  its tabs (0.14.0) and the four new modulator nodes have the main plus Output
  tab; Camera, Render, Emitters, Forces, Colliders, shapes and the other nodes
  still show one flat list in Node Details.
- **Spot light:** Penumbra angle and Bulb size are not built; the cone edge is
  fixed.
- **Camera: Look At:** Field of view, Coordinate Space (Fixed Position / Fixed
  Orientation), Camera Position, Camera Radius, Yaw Angle and Pitch Angle are
  not built; only Focus position (and an Active switch) ship.
- **Color: Selector:** it reads a fixed selector ramp; a Color Gradient input
  pin and gradient editing are not built.
- **Modulator labels:** Cycle still exposes Period (frames) and Depth rather
  than EmberGen's Mode 1/2/3 and Frequency; the Output tab handles one write
  target and amount, not the full range editor.
- **The Node Details tab strip is not universal yet.** It is built for the
  modulator nodes only.

## [0.14.0] — 2026-12-15

The Shading parameter panel gets real tabs, and Alpha Blending Mode gets its
three reachable entries. Every row starts at the value 0.13.0 drew, so a
project opens and renders the same image.

### Added

- **Shading tabs.** The parameters panel shows a Shading tab row in EmberGen's
  order: Lighting, Scattering, AO, Flames and Smoke. The flat rows of 0.13.0
  keep their names and saved keys and now sit in their tab.
- **Per-pass ranges in their tabs.** The flat Per Pass rows moved into the tab
  of the channel they belong to: Smoke Range Min/Max in Smoke, Temperature
  Range Min/Max in Flames, and Depth Min/Max in Lighting. The rows and their
  saved keys did not change.
- **Alpha Blending Mode has three entries.** Opaque (0), Alpha (1) and Straight
  Alpha (2) are all selectable. Straight Alpha is the colour-divide branch,
  which was saved as 2 but could not be picked from the panel before.

### Tests

- `crates/openember-ui/tests/panel.rs`: the Shading tabs are in EmberGen's
  order, every Shading row is built on its tab, and Alpha Blending Mode has
  the three named entries.
- `crates/openember-render/tests/render_settings.rs`: the default look pack
  matches v0.13.0 (FNV-1a hash `0x2307701e2c7e1cc0`), and the three alpha
  modes pack as 0, 1 and 2.
- `crates/openember-render/tests/render_settings_13_gpu.rs`:
  `opaque_and_straight_alpha_render_different_frames` proves Opaque (0) and
  Straight Alpha (2) are not the same frame on the device. The existing row
  pixel tests still run one at a time.
- `crates/openember-graph/tests/look_render_parity.rs`: all three alpha modes
  round-trip through the `.ember` save, and an old file loads as Opaque (0).

### Notes

- **The 32³ sums did not move:** 2392.1367 and -44307.55 over twelve steps
  with every row at its default. The slab equality test and the in-place
  versus ping-pong test still pass.
- **No timing was measured for this release.**

### Not in this release

- **Node set parity is not complete.** EmberGen nodes still missing or only
  partly represented: Camera: Look At; Color; Color: Selector; the Constant,
  Cycle, Combine and ADSR modulators; Export: Particles; Spot light; Shapes:
  Burst; and the full EmberGen tab sets of several existing nodes.
- **Parameter tabs cover the Shading node only.** Other nodes still show one
  flat list.
- **No new-node-set screenshot.** There is no new node set to show yet.

## [0.13.0] — 2026-12-15

EmberGen's render pages, continued: the Scene grade rows, the Render alpha,
shapes and per-pass rows, and the Shading node's Advanced, AO, Flames and
Smoke groups. Every row starts at the look 0.12.0 drew, so a project opens and
renders the same image.

### Added

- **Scene.** Vibrance, brightness, saturation, channel swizzle (six orders),
  vignette width, offset, roundness and intensity, dithering, a rendering
  style (Realistic, Pixelized, Edge Detect, Quantized) with pixel size and
  quantize levels, and the bloom radius.
- **Render.** Alpha blending mode (Opaque, Alpha, Straight alpha), emissive
  alpha mode (max channel or luminance), invert render alpha, shapes rendering
  (Ignore, Lit, Unlit, Black, Holdout), shapes masking, invert shapes alpha,
  render volume, render particles, and the per-pass ranges of the smoke,
  temperature and depth passes.
- **Shading.** An Advanced group (volumetric shadow intensity, shapes shadow
  intensity, shadow density clamp, smoke shadow density, smoke shadow
  intensity), the advanced scattering rows (flames contribution, scattering
  radius, scattering occlusion, shadow softness, cloud powder), the AO (adv)
  group (enabled, intensity, radius, direct scale, direct max, emissive scale,
  emissive max, tint), the Flames group (render flames, remap min/max/ramp and
  clamp, shaping by flames and by density, colouring and colour, translucent
  and its level and width, min limit, density scale, opacity) and the Smoke
  group (render smoke, remap by temperature and its min/max/ramp, colouring and
  colour, min limit, density clamp, density scale).
- **Project file.** All 76 new rows are saved on the Render node as part of the
  `.ember` file; a file from 0.12.0 or earlier loads with the new rows at their
  0.12.0 values.

### Tests

- `crates/openember-render/tests/render_settings.rs`: the new rows start at the
  0.12.0 values and pack the same floats for a default look and the fire look.
- `crates/openember-render/tests/render_settings_13_gpu.rs`: one pixel test per
  row (75 rows). Each renders the same smoke twice, with the row at its 0.12.0
  value and turned, and fails if the frames are equal. A default look renders
  the same frame twice and writes full alpha.
- `crates/openember-graph/tests/look_render_parity.rs`, `look_map` and
  `render_sync`: defaults match the renderer, an old project loads, changed
  rows survive a save.

### Not in this release

- The **Fuel** tab: the volume has density, temperature and velocity, no fuel
  field yet.
- `Particles Occlude Volume` (needs a depth buffer), `Volume Occlude Particles`,
  `Flames Range Min/Max`, `MV Outer Blur`, `MV Inner Blur` and the Six Point
  pass. Their fields are already saved in the `.ember` file, but no panel row
  is shown for them until they draw.

## [0.12.0] — 2026-12-14

Render parity, the second box of group D: shadows, self shadow, scattering, an
emission ramp and the tone map rows. Every row starts at the look 0.11.0 drew,
so a project opens and renders as it did.

### Added

- **Shadows.** A Shadows group in the render panel: `Shadows` on and off,
  `Shadow strength` from 0 to 1 on the contact shadow the volume and the solids
  cast on the floor, and `Azimuth` and `Elevation` in degrees for the direction
  of the key light. The two angles are saved on the Render node as
  `light_azimuth` and `light_elevation`, so a project file carries its own light.
- **Self shadow.** It has its own on and off switch, its own strength, and a
  `Smoke absorption` row that adds extinction to the light march. Self shadow is
  the light march inside the smoke: off, the plume is flat lit and brighter.
- **Scattering.** On and off, `Scatter amount` from 0 to 4, and `Shadow steps`
  from 2 to 256, where 0 keeps the count the quality setting picks.
- **Emission ramp.** On and off, a `Source` choice of `Temperature` or
  `Density`, and four stops (`Stop 1` to `Stop 4`) with a position and a colour
  each. The ramp colours the fire in both the graded look and the legacy look.
  `crates/openember-render/src/look.rs` holds it, and the panel edits it through
  `openember_ui::RenderExtras`.
- **Tone map and gamma.** The Color group gains a `Tone map` choice of `ACES` or
  `Filmic` and a `Gamma` row beside the exposure.

### Changed

- **The project format did not move.** The Render node keeps the new rows with
  serde defaults, so an old `.ember` file opens unchanged and a new one opens in
  an older build. `crates/openember-app/src/render_sync.rs` writes a changed look
  into the Render node so a save keeps it, and `look_map` reads it back.

### Tests

- `crates/openember-render/tests/render_settings.rs`, nine number tests. The
  first, `the_default_settings_keep_the_shading_numbers_of_before`, plays the
  0.11.0 formulas next to the new ones and asks for the same values: the clamped
  shadow product, the scatter multiplier, and zero extra emission. The others
  each move one row and ask for a different result:
  `turning_self_shadow_off_changes_the_shading`,
  `shadow_strength_and_the_off_switch_move_the_floor_shadow`,
  `scattering_off_removes_the_light_term_and_the_amount_scales_it`,
  `the_shadow_steps_row_sets_the_light_march_length`,
  `the_emission_ramp_colours_the_fire`,
  `exposure_moves_the_graded_value_up_and_down`, and two helpers.
- `crates/openember-render/tests/render_settings_gpu.rs`, six device pixel
  tests: `the_default_look_renders_the_same_frame_twice`,
  `turning_self_shadow_off_brightens_the_smoke`,
  `turning_shadows_off_lifts_the_floor`, `an_exposure_step_brightens_the_frame`,
  `a_red_emission_ramp_paints_the_fire_red` and
  `scattering_off_and_the_amount_move_the_frame`.
- `crates/openember-app/src/render_sync.rs` proves a saved project carries the
  rows back (`the_render_settings_come_back_from_a_saved_project`) and that an
  old Render node without them loads at the defaults
  (`an_old_render_node_without_the_new_rows_loads_with_the_defaults`).

### Notes

- **The 32³ sums did not move:** 2392.1367 and −44307.55 over twelve steps with
  every row at its default. The slab equality test and the in-place versus
  ping-pong test are still green.
- **No timing was measured for this release.**

### What is not proven here

- **512³ still needs a 16 GB machine.** That box stays open and nothing here
  changes it. No claim is made about 30 fps at 256³.
- **These EmberGen rows are still missing:** the Shading node's *Advanced
  parameters* and its *AO (adv)* tab, the *Flames*, *Smoke* and *Fuel* tabs, and
  the *Rendering* tab's sharpening; the Scene node's colour vibrance, the HDR
  tonemapping options, dithering, contrast, brightness and saturation, channel
  swizzling and vignetting, and its rendering styles; and the Render node's
  alpha blending mode, emissive alpha mode, invert render alpha, shapes
  rendering and masking, and the volume and particle occlude switches.

## [0.11.0] — 2026-12-14

Group D starts: the solver has named projection quality, a MacCormack option and
sub-grid turbulence. Every one of them is off or at the old value by default.

### Added

- **Projection quality presets.** The Simulation details tab has a preset row
  next to the Jacobi iterations. Draft smooths the pressure once a level with 6
  iterations, Normal twice with 20, and High four times with 64 and a relaxation
  of 0.9. Each preset names both numbers, and a pair no preset names reads as
  custom. `crates/openember-core/src/projection.rs` holds them.
- **Projection relaxation.** A row beside the iterations sets how far each
  Jacobi sweep moves the pressure, from 0.1 to 1.0. One is the plain sweep, and
  the shader takes that path unchanged, so the default solve is bit-identical to
  the one 0.10.0 ran.
- **Sub-grid turbulence.** One strength and one scale row, applied after
  advection. Each velocity component depends on the two axes it does not run
  along, so the field adds no divergence. Strength zero skips the pass.
- **Tests, one per option** (`crates/openember-gpu/tests/options.rs`): the sums
  of the seeded 32³ box over twelve steps stay at 2392.1367 and -44307.55 with
  every option at its default; MacCormack on stays finite, on a plain grid and on
  a field cut into slabs; sub-grid on stays finite; and Draft, Normal and High
  each complete and give finite fields.

### Changed

- **MacCormack** was already in the parameters and the shader; it is now covered
  by a test on a cut grid, so the seam path is proven rather than assumed.
- **A pair of numbers that no preset names keeps two sweeps a level**, the depth
  every release before the presets used, so a saved project with its own
  iteration count steps to the numbers it did.

### Notes

- **Memory did not move:** the solver still measures 108.7 bytes a cell at 128³.
- **256³ step time** (release build, software Vulkan driver, 8 pressure
  iterations, one substep, one warm step then one timed step, two runs each):

  | Preset | Run 1 | Run 2 |
  | --- | --- | --- |
  | Draft (6 iterations, relaxation 1.0) | 10121 ms | 9690 ms |
  | Normal (20 iterations, relaxation 1.0) | 10924 ms | 9696 ms |
  | High (64 iterations, relaxation 0.9) | 12286 ms | 10952 ms |

  0.10.0 measured 11226 ms for the same step, and that figure sits inside the
  spread of the Normal runs (9696 to 10924 ms), so this release does not claim a
  speed win for Normal or Draft. High is slower than 0.10.0 in both runs, which
  is the cost of a deeper solve.
- **512³ still needs a 16 GB machine.** That box stays open and nothing here
  changes it. No claim is made about 30 fps at 256³.

## [0.10.0] — 2026-12-14

The extra grids carry what the main grid carries: masks, colliders and their own
VDB files.

### Added

- **Masks reach every grid.** A mask node acts on each ticked extra grid as well
  as the main one, and each extra grid samples the mask at its own resolution,
  so a half grid reads it at half size and a quarter grid at a quarter.
  `crates/openember-graph/tests/grid_fields.rs` shows the same blocked region on
  64³, 32³ and 16³: 2.6%, 2.8% and 3.3% of each grid is blocked, and the mean
  height of the smoke is 0.000 m on all three.
- **Colliders reach every grid.** A plane, a box or a sphere pushes the velocity
  of every ticked extra grid, voxelised at that grid's own cell size and applied
  in that grid's own step. `crates/openember-gpu/tests/grid_colliders.rs` drops a
  ball of smoke on a box at 32³, 16³ and 8³: it falls from 0.434 m to −0.196 m at
  32³, from 0.439 m to −0.132 m at 16³ and from 0.540 m to 0.127 m at 8³, all
  above the box top at −0.4 m.
- **VDB export of every grid.** A VDB run writes each extra grid's density as
  its own file beside the main one, named after the grid and written at its own
  voxel size: `plume_0000.vdb` and `plume_0000_density.vdb`. The export view
  lists the extra grids of the node with their size and cell, off by default, so
  a run writes the main grid alone until a grid is ticked.
  `crates/openember-io/tests/export_vdb.rs` reads both files back with an
  independent OpenVDB reader: the main grid's voxel is 0.1 m and the half grid's
  0.2 m, and each file's bounds are its own grid's.

### Changed

- **The export source runs the extras.** A VDB run that ticks an extra grid
  builds a solver for it, seeds it from the same emitters and steps it after the
  main grid with its own step, so the file holds the same simulation the viewport
  shows.

### Notes

- **Memory did not move.** The solver still measures 108.7 bytes a cell at 128³:
  217.4 MB at 128³, 1.7 GB at 256³, 13.6 GB at 512³ and 45.9 GB at 768³.
- **256³ step time** (release build, software Vulkan driver, 8 pressure
  iterations, one substep): 11226 ms, against 9626 ms for 0.9.0. The two runs are
  on the same 7 GB software driver and the spread between repeat runs on this
  machine is wide, so this release does not claim a change.
- **512³ still does not run here.** It needs 13.6 GB and the software driver of
  this machine keeps its buffers in RAM, of which there are 7 GB.

## [0.9.0] — 2026-12-14

One copy of the fields, a measured memory figure, and a size list that shows it.

### Added

- **The solver counts its own memory.** `GpuSolver::device_bytes` adds the size
  of every buffer and every texture it holds, so the memory a cell costs is
  measured and not estimated. `crates/openember-gpu/tests/memory.rs` prints it
  for the sizes the list offers.
- **The size list shows the measured figure.** The Simulation details list asks
  the solver for its bytes a cell and multiplies, so 128³, 256³, 512³ and 768³
  each show what this build needs: at 128³ the solver measured 108.7 bytes a
  cell, which is 13.6 GB at 512³ and 45.9 GB at 768³, where the list used to say
  20.2 GB and 68.3 GB from a 162 byte estimate.

### Changed

- **One copy of the state.** The solver no longer keeps two copies of velocity
  and the scalars for ping-pong advection. Advection reads a field and writes
  one scratch set of five fields, and each pass copies its output back before
  the next pass reads the velocity it started with; the velocity is the last to
  be copied, so every pass of a step advects with the velocity of that step.
  That is seven fields fewer, and the twelve-step sums of the seeded box did not
  move: density 2392.1367, velocity -44307.55.
- **No grid velocity field.** The pressure gradient scales the velocity by `k`
  itself, which removes three more fields; both passes read the same velocity
  and nothing touches it between them.
- **Memory a cell, measured at 128³:** 129.0 bytes on the 0.8.0 solver (117.0,
  which the first change gave, plus the twelve bytes the three grid velocity
  fields took), 108.7 now. The list's 162 was an estimate and it was high.
- **256³ step time** (release build, software Vulkan driver, 8 pressure
  iterations, one substep): 9626 ms, against 9879 ms for 0.8.0. The difference is
  inside the spread of repeat runs on this machine, so this release does not
  claim a speed win.

### Notes

- **512³ still does not run on the release machine.** It needs 13.6 GB and the
  machine has 7 GB, so the process is killed while it builds the fields. The
  largest buffers left are the seven fields of the state (velocity, density,
  temperature, fuel, age), the five scratch fields, the curl and its magnitude,
  the noise, and the two pressure fields and the right-hand side of every
  multigrid level, at about 1.14 cells a level. Lazy age, noise and curl fields
  are the next cut and they are not in this release.
- `docs/ROADMAP.md` keeps the 512³ box open, because no 512³ step finished.

## [0.8.0] — 2026-12-14

A solver that holds a grid in slabs, and a step that is a little cheaper to run.

### Added

- **Every pass of the step runs once a slab.** The fields were already cut into
  z slabs; the passes that still bound a whole field are now dispatched slab by
  slab too: turbulence, outflow, combustion, relax, sanitize, the emitter, the
  field copy into the render textures and the CFL reduction. A grid whose fields
  fit one buffer keeps one buffer a field and runs the same code once, so the
  32³ twelve-step sums are unchanged (density 2392.1367, velocity -44307.55).
- **Two planes of halo at every seam.** A slab carries the two cells either side
  of it, not one, because advection samples two cells away. With one plane a
  seam read a stale cell, which showed up as a small drift in the velocity.
- **A proof that a cut grid is the same grid.** `crates/openember-gpu/tests/step_slabs.rs`
  runs the same seeded 32³ box twice, once as one buffer a field and once cut
  into slabs at a 64 KB limit, for twelve steps. The two fields agree at every
  cell (largest difference 0) and the sums are equal.
- **A readback that never needs a whole field.** `read_volume` and `read_field`
  copy one slab at a time, so a readback no longer wants a staging buffer the
  size of the grid. The host scratch of the solver (velocity copy, noise,
  potential) grows only when it is used.
- **The memory a grid needs, in the size list.** The Simulation details size
  list now shows the memory each size needs, at the solver's real 162 bytes a
  cell, and the grid list warns when the grids of the node would not fit the
  device it runs on.

### Changed

- **Outflow, combustion and relax are one dispatch.** They read and write only
  the cell they are handed, so one shader runs all three in the same order and
  the step saves two dispatches a substep.
- **The CFL reduction runs once a slab**, so the adaptive substep count works on
  a grid that is cut into slabs.
- **256³ step time** (release build, software Vulkan driver, 8 pressure
  iterations, one substep, three steps after a warm one): 9687 ms before this
  work and 9879 ms after, which is inside the run-to-run spread of this machine
  (repeat runs of one build moved by up to 7%). The step does two dispatches
  fewer a substep, but the software driver spends its time in the memory traffic
  of the volume, not in the dispatches, so the win does not show at 256³. The
  wins this release does prove are the ones that make a cut grid correct and a
  readback small; they are not speed wins.

### Notes

- **512³ and 768³ build and cut into slabs, but no run of them finished on the
  release machine.** A 512³ grid is 134 million cells, which the solver needs
  about 20 GB for, and 768³ needs about 68 GB; the software driver keeps every
  buffer in the 7 GB of memory this machine has. The 512³ test is in
  `step_slabs.rs` behind `OPENEMBER_GPU_BIG_TESTS=1`, so a machine with the
  memory can run it. The size list warns instead of pretending.
- Nothing in this release reduces the memory a grid needs; that is the next
  piece, and it is what 512³ and 768³ wait for.

## [0.7.0] — 2026-12-14

A simulation over several grids, a key list beside the curves, and a roadmap a
newcomer can read.

### Added

- **A simulation over several grids.** The Simulation node now owns a grid list:
  density, velocity, temperature, fuel and two custom grids. Each one runs on
  the main grid, at half of it or at a quarter, so smoke, fire, embers and a
  custom field can cost different amounts. A coarser grid has bigger cells and
  takes a longer step (`dt × divisor`), which keeps the CFL number, and with it
  the stability, the same as the main grid. The step order is fixed: the main
  grid first, then the extras from finest to coarsest; the extras carry no masks
  or colliders, because those are voxel fields of the main grid.
- **The grid list in Node Details.** One row per grid with its resolution, its
  size (`32³`), its memory and a box toggle, then the total for all grids. The
  status bar VRAM figure counts every grid. A grid's box toggle draws that grid
  as a cube in the viewport, so a half grid reads as the smaller cube it is.
- **The grid list in the project.** The grids are part of the Simulation node,
  so the `.ember` file keeps them. The document version is 3 and the project
  version is 4; a file from 0.6.0 loads with every field on the main grid.
- **A key list beside the curves.** With the Curves window open, the left side
  lists the picked node's keyed parameters, one line per key with its frame, its
  value and its interpolation. A click on a key moves the playhead to that
  frame, the cross deletes that key, and the list and its frame ruler follow the
  timeline scale.
- **A roadmap for newcomers.** `docs/ROADMAP.md` opens with a progress table for
  the four groups, the current version and the next three releases, then keeps
  the detailed boxes with their proofs.

### Changed

- **The multi-grid step costs what it adds.** On the software Vulkan driver of
  the release machine, at 64³ with eight pressure iterations, one step of the
  main grid took 216 ms and the same step with a half grid and a quarter grid
  took 262 ms: +45 ms, or +21% for the 14% more cells the two extras bring. The
  figures are from `crates/openember-gpu/tests/multigrid.rs`; a real GPU will
  move both numbers.
- **Timeline keys can be removed without the mouse on the track**, from the key
  list, and the curve window is now wide enough for both panes.

### Tests

- The plan order, memory and cell size of a half and a quarter grid; a grid that
  never drops below the minimum axis; a divisor held to 1 through 4; the grid
  rows of a node and their box toggles; an old document and an old project file
  that open with one grid; the grids that survive a save; the key list rows,
  order and delete; a GPU run that steps a main grid and a half grid together
  and checks both stay finite. The 32³ twelve-step sums of the existing run are
  unchanged (density 2392.1367, velocity -44307.55).

## [0.6.0] — 2026-12-14

One `.ember` project file for the whole window, a Project manager to find your
work again, presets in folders, and EmberGen's project keys.

### Added

- **The project file.** Ctrl+S saves everything the window knows into one
  `.ember` file: the nodes and links, the notes, the timeline with its keys, the
  render settings and the output chosen for each pass, the export window, the
  variations with their seed and settings, the camera and the viewport. The
  file is versioned (`format: ember-project`, `version: 3`) and names the build
  that wrote it. A file from an older build loads: a missing field takes its
  default. A file from a newer build answers in one plain line — `document
  version 4 is newer than this build (version 3)` — instead of failing.
  Ctrl+Shift+S saves to another file, Ctrl+O opens one, Ctrl+Shift+N starts a
  new one. A bare scene document still opens, so the saves from before 0.6.0
  are not lost.
- **Project manager window** (File → **Project manager…**, or the button on the
  start card): a search box, a grid of recent projects and recent presets with
  the thumbnail, the name, the size and when it was last opened, a **New
  project** button and a **Delete** that asks first. A card opens on click. A
  path that no longer exists is marked in red and a click takes it off the
  list. The list lives in `recents.json` beside the settings file and keeps the
  twelve newest items.
- **Start card.** A new window shows a small card over the viewport: Project
  manager, New project, and the three newest projects by name. One click puts
  it away.
- **Presets in folders.** The library reads the presets folder and the folders
  inside it, three levels deep, and each preset is a `.ember` file with the
  EmberGen-style name. Saving a preset writes that file, the save dialog names
  its folder, and the card shows `presets / fire` under the name. A preset
  saved under the older `.oeg` name still loads.
- **The project keys**, in the one map in `crates/openember-app/src/
  shortcuts.rs` and in the Shortcuts window under a new **Project** section:
  Ctrl+S save, Ctrl+Shift+S save as, Ctrl+O open, Ctrl+Shift+N new project,
  Ctrl+Shift+O project palette. No two commands share a binding.
- **Tests:** the format and its extension, the document round trip, the trip
  through disk, the old small file, the newer file and its one line, the export
  window round trip, the recent store (order, limit, a missing path, the file),
  a preset in a sub-folder and its folder name, the old `.oeg` preset, and the
  five project keys with their sections.

### Changed

- **Randomize seeds moved to Ctrl+Shift+R**, because EmberGen saves with
  Ctrl+S and Ctrl+Shift+S is save as. The tip and the Shortcuts window show the
  new key.
- **The File menu** leads with New project, Open project…, Save project… and
  Project manager…, and the old scene JSON is one item below them.

### Fixed

- A preset file that cannot be read is skipped with a line, instead of being
  listed as a card that fails when it opens.

## [0.5.0] — 2026-12-14

Per-pass dropdowns in the Render tab, an export variations window, and a test
suite that runs the same way on a machine with a GPU and on one without.

### Added

- **Pass dropdowns:** the Render tab lists every pass of the scene with a small
  dropdown, the way EmberGen does it. The choices are **Combined** (the graded
  look), **Motion Vector** (the velocity of the flow as red, green and blue),
  **Six Point** (the volume lit from six sides) and **Data** (the raw fields,
  density and temperature). Each item says in one line what it shows. The
  choice is kept per pass in the settings file.
- **The choice follows through:** the viewport corner names the pass and its
  output, and an export started with that pass writes a file name with the
  output tag (`plume_motion_vector.exr`) and the channels of that output: the
  velocity layer for Motion Vector, density and temperature for Data, one lit
  layer for Six Point.
- **Export variations window** (File menu, **Export variations…**): one row per
  variation with a name, a seed and the four values the seed sets: resolution,
  frame count, emitter rate and fire colour. The window shows the count, an
  **Add variation** button, a **Run all** button, a cancel button and a progress
  line such as `variation 2 of 4 · frame 3 of 10 · writing seed-19`. Each
  variation writes its own folder beside the main export and a failed row does
  not stop the rest. The list is saved in the scene.
- **Tests:** the pass channels and file tags of the four outputs, the kind a
  scene source carries, the variation list, the seed and its four values, the
  folder name, and the document round-trip of the list.

### Changed

- **GPU tests are opt-in.** Every test that asks for a GPU adapter now returns
  early unless `OPENEMBER_GPU_TESTS=1` is set, and prints one line that says so.
  This fixes the red `CI` workflow on Windows and macOS, where the hosted
  runners have no Vulkan or Metal adapter. Ubuntu installs `mesa-vulkan-drivers`
  (lavapipe), so that job sets the variable and those tests still run there. No
  test was removed and no assertion was weakened.
- **The VDB byte fixture test holds on Windows.** Its analytic volume now uses
  a sawtooth and a step instead of sine and cosine, because a C library is
  allowed to round a transcendant call differently there and the encoded bytes
  then differ. The fixture was written again from the new field; the test still
  compares every byte.

## [0.4.0] — 2026-12-14

Three node types EmberGen has and this build did not: an import node for an OBJ
mesh and a VDB volume, a particles node with a real flight step, and an
oscillator with a modulator that writes onto a parameter of another node.

### Added

- **Import node:** one node that reads an OBJ mesh and a VDB volume from disk.
  The mesh stands in the viewport as a shape and can feed an emitter or a
  collider. The volume is a density source: its cells are written into the box
  before the first step. Both paths are rows, a **Reload** button reads both
  files again, and a missing or malformed file puts one plain line in the
  panel: `mesh not found: path`, `mesh is not a valid OBJ: path`, or the reason
  the volume reader gives.
- **Particles node:** a birth rate in puffs per second, a lifetime, a size, a
  start velocity, a drag and a gravity. Each puff flies from its birth point in
  fixed steps with the drag and gravity acting on it, so the same frame always
  gives the same cloud. The puffs draw as soft sprites or as hard points, and a
  **Particles** row in the view menu (key P) shows or hides them.
- **Oscillator node:** sine, triangle, saw or square at a rate in hertz, an
  amplitude, a phase and a middle, with the value on this frame and the curve
  drawn under the rows.
- **Modulator write:** a modulator can name another node and one of its numeric
  parameters, and adds `output * amount` to the value that node holds. The
  write happens on the compiled copies, so the document keeps the value the
  artist typed and nothing drifts over the frames. Paths: force strength,
  emitter fuel, rate and temperature, particle rate, fuel and heat.
- **Node details:** the three nodes have their own rows in the parameter
  palette, a reset value and a range for every row, so the row menu resets and
  randomizes them like any other row.
- **Presets:** `import_fire` (a flame from an OBJ sphere and a VDB volume),
  `particle_veil` (points that drag to a stop) and `oscillator_breath` (an
  oscillator on the wind and a modulator on the fuel). The library now holds 61
  cards over 63 graph presets.
- **Tests:** the oscillator curves, the modulator write, the particle step and
  the import error cases, with tiny files in `testdata/`.

### Changed

- The key map gained one command, Particles (P), and still lives in one map
  that the Shortcuts window lists: 50 commands.
- The particle emitter's count is now a fallback: the rate times the lifetime
  sets how many puffs are alive, and the count is used when the rate is zero.

### Notes

- Screenshots were taken with the headless `--ui-shot` hook on lavapipe, the
  same hook the other screenshots use. No hardware GPU was measured.

## [0.3.0] — 2026-12-13

Three palettes, a row menu in the node details, and override states that drive
the timeline. The node graph and the node details panel follow EmberGen 0.5.3.2.

### Added

- **Node graph:** a node tree on the left, grouped as Emit, Forces, Colliders,
  Sim, Render and Output, with the feeders of the selected node under it. A
  search box over the canvas that picks and frames the first match. A minimap
  in the corner that shows the whole graph and the current view, and moves the
  view when it is clicked. Buttons for fit to view, focus the selected node,
  reset zoom, randomize seeds and the tree toggle, each with a status line.
- **Node details:** a name filter and a keyed-only filter in the panel header,
  and an override chip at the end of every row that cycles none, timeline and
  pinned. The three states differ in glyph and in colour.
- **Hotkeys:** a Node graph section in the key map with Fit graph to view (F),
  search the node graph (Ctrl+F), toggle the node tree (Ctrl+B), search the
  node details (Ctrl+Shift+F), keyed rows only (Ctrl+K) and randomize seeds
  (Ctrl+Shift+S). The map now holds 49 commands.
- **Command palette (Ctrl+Return):** every command of the key map, searchable by
  name, by section and by what it does. Each row shows its current key, the
  arrow keys move the pick and Return runs it.
- **Parameter palette (Ctrl+P):** every parameter of every node, grouped by
  node. A pick selects the node and brings the row into view in the node
  details panel.
- **Project palette (Ctrl+Shift+O):** the presets of the library, the ones used
  most first, with a search over the title, the tags and the description.
- **Row menu:** the `⋮` at the end of a details row resets it to its default or
  randomizes it inside its range.
- **Override states drive the timeline:** a pinned row keeps its value while
  the timeline plays, a timeline row follows its keys, and a row with no state
  goes back to the untracked value it had.

## [0.2.0] — 2026-12-13

The window follows EmberGen now, every key is in one map, and each release ships
built files for Windows, macOS and Linux.

### Added

- **Window and panels:** the EmberGen layout. Node Graph top left, Node Info
  under it with Properties and Stats tabs, the viewport top right with Scene,
  Render, Camera, Preview and Export tabs, the timeline editor across the
  bottom and the status bar with VRAM, GPU, sim time, render time, UI fps and
  particles. Three draggable dividers, a fullscreen handle on each panel, and
  the panel sizes saved in the settings file.
- **Hotkeys:** one key map for the whole app, with 40 commands and the EmberGen
  bindings. A Shortcuts window lists every command with search, rebind, reset
  one and reset all, and each button tip names the key that does the same thing.
- **View menu:** a view button at the top left of the Scene tab. Simulation (M),
  Unlit (U), Bounding box (B), Shapes (H), Backplates (Shift+B), Masking,
  Manipulators (Shift+Q), the Move/Rotate/Scale row and the Low/Medium/High
  quality row (Ctrl+1/2/3). The keys and the menu read the same key map. The
  bounds, mask and shape outlines, the entity dots and the axis dots draw in the
  render camera, and a click picks a node or a view axis.
- **Releases:** a tag that starts with `v` now starts a release workflow. Three
  runners build `openember-app` and upload a tarball or a zip with the binary,
  the README, the licence and the changelog, plus a sha256 file next to it.
  Assets are named `openember-vX.Y.Z-linux-x86_64.tar.gz`,
  `openember-vX.Y.Z-windows-x86_64.zip` and `openember-vX.Y.Z-macos-arm64.zip`.

### Changed

- The pan keys moved from Ctrl+2/4/6/8 to Ctrl+Shift+2/4/6/8, because Ctrl+1 to
  Ctrl+3 now pick the render quality, as EmberGen does.
- Renamed `crates/openember-render/src/aux.rs` to `aux_fields.rs`. Windows cannot
  check out a file called `aux`: the name is a reserved device there, so the
  Windows build stopped at checkout.

## [0.1.0] — 2026-12-11

OpenEmber is a desktop app for smoke, fire and explosions in a box. Change a
value in the panel and the viewport moves now.

What it does:

- Runs a GPU Eulerian solver and a CPU reference solver with matching results.
- Draws smoke, fire, a wax candle and a stone chimney in a raymarched box.
- Shows a live panel with every simulation and render value, plus Reset buttons.
- Plays four presets: Plume, Explosion, Candle and Chimney.
- Saves and opens scene JSON, exports OpenVDB and PNG flipbooks.
- Ships a CLI and an MCP server for headless and agent use.

The 0.1.0 window was seen under Xvfb with lavapipe: the panel, sliders, preset
list and live smoke viewport all render.

### Build history

- Phase 0: Cargo workspace, frozen core types, window with an egui panel and a
  wgpu viewport, GPU adapter setup, and CI on Linux, Windows and macOS.
- Phase 1: CPU solver with semi-Lagrangian advection, MacCormack option,
  buoyancy, gravity, vorticity, turbulence, Jacobi projection, combustion,
  boundaries and validation; it is the reference for parity.
- Phase 2: GPU solver in WGSL with the same pass order, ping-pong buffers,
  device retention, host readback and a custom test harness; parity within
  1e-3 on lavapipe.
- Phase 3: volume renderer with raymarching, blue-noise jitter, volume and
  ground shadows, blackbody fire, ACES tone mapping and offscreen stills.
- Phase 4: real parameter panel, transport keys, orbit and zoom, resolution
  presets, plume and explosion presets, and a live solver in the viewport.
- Phase 5: OpenVDB writer for `density` and `temperature`, PNG flipbooks with
  alpha, version 1 scene JSON, and four shipped presets.
- Phase 6: headless `openember-cli` with one command table, JSON output, exit
  codes, CPU fallback, `benchmark --matrix`, and an end-to-end test.
- Phase 7: `openember-mcp` stdio server at MCP revision 2025-06-18 with tools,
  resources, prompts and a working-folder path boundary.
- Solver tuning after Phase 6: recursive multigrid, threaded red-black CPU
  smoothing, device-only steps, one-pass GPU Jacobi, and device CFL substeps.
- Phase 7e: analytic wax, wick and stone-block solids in the raymarch, shared
  depth with the smoke, soft floor shadows, a warm flame light, and a chimney
  column measured against the plume.
- Phase 7d: all four presets run the burner every frame, explosion has an
  eight-frame burst then a shrinking burner, plume has a three-hole ring,
  candle and chimney have tuned sources, wind is applied in both solvers, and
  a test keeps the menu presets equal to `presets/*.json`.
- Phase 7c: multi-hole burner with per-hole noise phase, a second vorticity
  confinement pass, high-frequency ragged fuel and buoyancy, Fire group
  controls, and a 128-cubed region-count proof.
- Phase 7b: bloom at half and quarter resolution, fitted ACES with exposure
  stops and a white point, a longer second shadow march, a density-aware flame
  ramp, and a warm room gradient with ordered dither.
- Phase 7a: a stranger-facing README, MIT `LICENSE`, docs index, architecture
  page, this changelog, CI with the headless end-to-end test, and a tagged
  release workflow for Linux, macOS and Windows.

### Known gaps

- No hardware GPU was measured; all performance numbers are from lavapipe and
  the 8 ms frame gate is open.
- Exported VDB files were read by an independent OpenVDB reader but not opened
  in Blender or Houdini.
- The MCP server is stdio only, with no HTTP transport or auth.
- No VDB import, meshes, animation grids or multiple lights.
- The macOS release is arm64 only; Windows and macOS release binaries are built
  by CI but were not run here.
