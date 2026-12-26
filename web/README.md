# OpenEmber Web

The browser build of OpenEmber, live at <https://opencodepers.github.io/openember/>.
No install, no account, no server: a static site that runs the repository's own
CPU reference solver and graph compiler as WebAssembly and draws the volume
with WebGL.

## What it is

- **Solver:** `crates/openember-web` is a small `cdylib` for
  `wasm32-unknown-unknown` around `openember-core`'s `CpuSolver` and
  `openember-graph` (compiler, emitters, masks, colliders, shape sampling).
  It exposes a plain C ABI (`oe_load_project`, `oe_update_project`, `oe_step`,
  `oe_pack`, `oe_sprites`, `oe_timeline_value`, `oe_volume_force_count`,
  `oe_force_calls`, `oe_density_ptr`, …) and needs no wasm-bindgen. The local
  release build is 1,768,145 bytes (1,727 KB), SHA-256
  `403f64d62a5e8e360450832ad28c8475a4a3e4a0ce0c7f3134239ff37c7417fb`
  (0.37.0 core; unchanged, no Rust change); the live Pages build size is
  recorded after deploy (0.37.0-web.1 live was 1,768,028 bytes, SHA-256
  `3005295ad5f74d1c4a0c628be1cbd94ada5a8b9d1580507004a05ac4ec57cb4a`; CI
  Pages toolchain; no Rust change).
- **Forces and timeline:** `crates/openember-web/src/volume_forces.rs` is a
  CPU port of the GPU solver's `force.wgsl` pass for graph Force nodes on the
  smoke volume. It runs every substep, called from
  `openember_core::CpuSolver::step_with_substep_hook` after advection, the
  same place the GPU force pass runs. The document timeline is evaluated every
  frame for the keyed simulation and render values. Both run inside the real
  CPU path.
- **Renderer:** `web/src/renderer.js` raymarches density, temperature, fuel and
  velocity. WebGL 2 uses RGBA16F 3D textures with blackbody emission, smoke
  absorption, a key-light shadow march and ACES tone map, driven by the Render
  node's own look (`exposure`, `emission_strength`, `smoke_absorption`,
  `scatter_amount`, `ambient_light`, light azimuth/elevation, background
  colours, vignette, gamma, blackbody ramp position). WebGL 1 (`?gl=1`, or when
  WebGL 2 is missing) packs the fields into 8-bit slice atlases and runs a
  fixed 44-step shader.
- **App:** plain ES modules in `web/src/app.js`, Primer CSS and real Octicons
  copied into `web/vendor/`, dark/light/auto theme. The page edits the same
  `.ember` JSON the desktop app writes; unknown top-level `web` fields are
  ignored by the desktop reader and re-attached on save.
- **Grid:** 24³, 32³, 40³ or 48³ cells (default 32³ on desktop, 24³ on narrow
  screens). The wrapper accepts 8³–64³.
- **Renderer quality:** with no hardware GPU (software GL), Auto uses 24
  raymarch steps, one shadow tap and a half-resolution buffer; with a hardware
  GPU it uses 64 steps, two shadow taps and full scale. The details panel can
  override it with Low / Medium / High.
- **Status line:** Frame, simulated time, fps, solver step ms, wall frame ms
  (while playing) and substeps. The viewer's own machine decides these
  numbers; the page prints them live and no fixed frame-rate claim is made.
- **Timeline bar:** scrub slider over the scene's timeline range, frame and
  key count, a parameter menu grouped by node (Volume: Exposure, Emission,
  Buoyancy, Turbulence, Vorticity; every Emitter node: Fuel, Rate ×,
  Temperature, Blend weight; every Shape node: x/y/z position, pitch/yaw/roll,
  scale, density, temperature, velocity), a value field, an Interpolation menu (Linear, Smooth, Step), a Frame field for
  the selected key, Add/Update key, Remove key, and a key lane with one marker
  per key of the chosen parameter. A thin tick rail above the lane shows one
  tick per key for every parameter in the selected menu group, in a colour per
  parameter; the ticks sit above the key markers. Click a tick to switch to
  that parameter and select its key; type a whole number in the Frame field
  and press Enter to move the selected key to that exact frame (clamped to the
  timeline range; an occupied frame is refused with a message; empty or
  non-numeric input is ignored; undo covers it). Selecting an Emitter or Shape node
  in the graph opens that node's parameters in the menu. Drag a marker
  sideways to move its frame and up/down to change its value (100 px spans the
  parameter's slider range, clamped); a plain click selects the key and
  Delete, Backspace or Remove key deletes it. The key shape shows its
  interpolation (square linear, circle smooth, diamond step). Emitter and
  Shape keys use the desktop's shared paths, so one key drives that parameter
  on every node of that kind.

## What works

- Eight sample scenes, the **Particle Sparks (CPU particles)** scene
  (`web/dist/presets`, built from `assets/examples/particle-sparks.ember`)
  and the built-in **New plume**.
- **Particle sprites:** the CPU puff flight of `openember-graph` (emission,
  forces, colliders, masks, bounds) places sprites each frame
  (`oe_sprites(time)`); the WebGL 2 renderer draws them as instanced
  camera-facing radial cards over the volume with translucent, additive and
  translucent-additive blends. WebGL 1 skips the sprite pass.
- **Force nodes on the volume:** Force nodes wired to the Simulation node
  act on the smoke volume (mode `volume` or `both`): all nine kinds, channel
  mask, box falloff, Shape/Mask region cut, mask-chain strength scale, drag
  damping and scalar transport. The pass runs every substep after advection
  with the substep dt, like the GPU solver. A `particles`-only force shapes
  sprites only.
- **Keyframes:** the timeline writes real keys into the `.ember` document for
  the five volume parameters and for Emitter and Shape parameters; the solver,
  emitter injection and renderer read keyed values every frame.
  `Engine::step_once` applies `emitter.fuel`, `emitter.rate`,
  `emitter.temperature` and `emitter.weight` with the desktop rules (fuel ×
  rate, rate scales mesh density, weight clamped 0..1) and the sampler applies
  the Shape keys. Keys can be dragged sideways (frame) and up/down (value), selected by click
  or by clicking their parameter tick, moved to an exact frame by typing it in
  the Frame field, deleted with Delete or Remove key, and their interpolation
  set to Linear, Smooth or Step; all save and reopen with the project, and
  undo/redo cover them. The scrub bar seeks (`seek` resets and
  re-simulates when moving back); playback stops at the range end and looping
  restarts at frame 0 with cleared fields. The keyed presets `candle-study`
  and `explosion-breakdown` animate in the browser.
- Play, pause, step, reset, undo and redo (undo covers key edits too).
- Node graph: pan, zoom, fit, drag nodes, drag wires from an output dot to an
  input dot, add a linked Shape + Emitter, delete the selected node or wire.
- Parameter rows for Simulation, Emitter/Particle Emitter, Shape and Render
  nodes (sliders, number boxes, selects, toggles, colours), applied through
  `oe_update_project`.
- Render, Density, Temperature and Velocity views; orbit, zoom, double-click
  camera reset.
- PNG frame (up to 1920 × 1080), 4 × 4 flipbook PNG (16 tiles, 1920 × 1080,
  simulation steps between tiles), viewport clip through `MediaRecorder`, and
  `.ember` save/open through the repository's project reader.

## What is missing against the desktop app

- The wgpu GPU solver and multi-grid (desktop grids 128³–768³). This page runs
  the CPU reference solver at 24³–48³.
- The desktop CPU fallback runs no graph forces on the volume; the browser
  runs them every substep through a web-side CPU port (cost in "Solver step
  cost" below). Emitter-pin forces shape emitter particles and injection, as
  on the GPU path, not the volume force pass.
- The desktop sprite card shader's full look: this pass uses radial falloff,
  an approximate tone map and no depth occlusion against the volume, and
  WebGL 1 skips it.
- A curve editor, key copy/paste and timeline UI for Particle Emitter and
  Burst key paths (those paths in a file are not applied yet). Emitter and
  Shape keys use the desktop's shared per-parameter paths, so one key drives
  that parameter on every Emitter or Shape node instead of one node alone. An
  emitter's `start_time` does run.
- EXR, OpenVDB, OBJ mesh import, MP4 through ffmpeg, zipped PNG sequences,
  Blender bridge, render farm, MCP server, keymap editor, project manager and
  node kinds beyond Simulation, Emitter, Particle Emitter, Burst, Shape,
  Render, Collider, Cylinder Collider and Mask.
- Not tested on a hardware GPU, iOS Safari, Firefox or a physical phone. The
  check runs in headless Chromium with SwiftShader (software GL).

## What the browser build does not do

- It does not run the GPU solver, multi-grid or wasm threads; it runs the CPU
  reference solver at 24³–48³ in one WebAssembly thread.
- It does not run graph forces in the desktop CPU fallback. The browser CPU
  force port is web-side only.
- It does not have a curve editor, key copy/paste, Particle Emitter or Burst
  timeline keys, or preset-key UI; Shape and Emitter keys drive every node of
  that kind because they use the desktop's shared paths.
- It does not edit nodes beyond Simulation, Emitter, Particle Emitter, Burst,
  Shape, Render, Collider, Cylinder Collider and Mask, and does not do EXR,
  OpenVDB, OBJ import, MP4 through ffmpeg, zipped PNG sequences, render farm,
  MCP server or a keymap editor.
- It does not draw particle sprites on WebGL 1, and it does not claim a
  hardware-GPU frame rate, iOS Safari, Firefox or phone results.

## Solver step cost (measured in the check)

The page prints its own live readout while playing: frame ms, solver step ms
and fps for the viewer's machine. That is the only frame-rate figure this
project reports; the check does not publish a general fps claim.

The check measures one output frame of the solver in headless Chromium on the
CI VM (SwiftShader software GL): `campfire-night` with the substep count fixed,
one full-domain Check Force node added, forces applied every substep, medians
of the samples shown.

32³ (32,768 cells), 3 runs × 10 frames (0.37.0-web.2 check run, attempt 1 passed; VM idle):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 12.48 ms | — | 12.48, 14.61, 11.47 |
| 1 | Full-domain wind, strength 5.0, volume mode | 12.93 ms | +0.45 ms | 12.27, 18.71, 12.93 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 31.26 ms | +18.78 ms | 33.25, 31.26, 25.72 |
| 2 | No Force node | 23.22 ms | — | 23.71, 17.76, 23.22 |
| 2 | Full-domain wind, strength 5.0, volume mode | 23.93 ms | +0.71 ms | 43.21, 23.93, 22.77 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 54.84 ms | +31.62 ms | 51.78, 56.64, 54.84 |

48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed; VM idle):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 22.32 ms | — | 22.32, 25.14, 17.32 |
| 1 | Full-domain wind, strength 5.0, volume mode | 47.20 ms | +24.88 ms | 57.84, 39.76, 47.20 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 67.78 ms | +45.46 ms | 67.78, 65.96, 73.42 |
| 2 | No Force node | 58.58 ms | — | 58.58, 63.48, 53.18 |
| 2 | Full-domain wind, strength 5.0, volume mode | 99.68 ms | +41.10 ms | 81.96, 99.68, 119.88 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 169.20 ms | +110.62 ms | 160.04, 186.86, 169.20 |

The force pass runs every substep, so its cost grows with the substep count.
The 32³ budget is under 50 ms added per force per frame at up to 2 substeps
(worst measured here 31.62 ms, worst over factor 0.63). The 48³ budget is the
same per-cell budget scaled by the cell ratio: 50 ms × (48/32)³ = 168.75 ms;
the worst measured add is 110.62 ms (turbulence at 2 substeps, worst over
factor 0.66), inside the budget. Measured 48³/32³ ratios on this run: base
frame 1.79× (22.32 / 12.48 ms), turbulence added cost 2.42× at 1 substep
(45.46 / 18.78 ms) and 3.50× at 2 substeps (110.62 / 31.62 ms), against a
3.375× cell ratio. These are solver frame times from `web/checks/report.json`,
0.37.0-web.2 on the 0.37.0 core. The VM was idle during this check run; both
tables passed on attempt 1 (32³ guard waited 9 ms / max gap 4.2 ms; 48³ guard
waited 33 ms / max gap 20.8 ms), no retry ran. Earlier runs: 0.37.0-web.1
(0.37.0 core, VM idle) read 32³ 11.19 / 11.43 (+0.24) / 30.13 (+18.94) at 1
substep and 25.21 / 30.25 (+5.04) / 63.71 (+38.50) at 2; 48³ 27.06 / 46.36
(+19.30) / 112.20 (+85.14) at 1 substep and 84.80 / 103.10 (+18.30) / 207.42
(+122.62) at 2. 0.36.0-web.3 (0.36.0 core, VM idle) read 32³ 10.67 / 9.05
(-1.62) / 20.02 (+9.35) at 1 substep and 16.10 / 17.53 (+1.43) / 42.61
(+26.51) at 2; 48³ 19.18 / 30.26 (+11.08) / 57.26 (+38.08) at 1 substep and
38.68 / 73.76 (+35.08) / 125.16 (+86.48) at 2. On the 0.36.0 core,
0.36.0-web.2 (VM under parallel load, attempt 1 passed) read 32³ 7.42 / 11.27
(+3.85) / 26.77 (+19.35) at 1 substep and 18.06 / 26.82 (+8.76) / 57.66
(+39.60) at 2; 48³ 21.64 / 37.50 (+15.86) / 86.58 (+64.94) at 1 substep and
57.00 / 185.28 (+128.28) / 213.02 (+156.02) at 2. On the 0.35.0 core
(0.35.0-web.2 check): 32³ 7.98 / 10.86 (+2.88) / 24.24 (+16.26) at 1 substep
and 16.96 / 21.79 (+4.83) / 47.97 (+31.01) at 2; 48³ 21.92 / 37.70 (+15.78) /
74.58 (+52.66) at 1 substep and 48.64 / 90.12 (+41.48) / 149.68 (+101.04) at
2, both inside on attempt 1 (worst over factors 0.62 and 0.60; guard waits
9 ms and 19 ms).

**Force-cost budget rule:** each table runs a load guard first: it waits until eight `setTimeout(0)` gaps in a row are under 20 ms (or 4 s pass), so a busy VM settles before the runs start. If a force adds more than the budget, the check waits 1.5 s, runs the guard again and re-measures the whole table once. The better attempt is the recorded table. When an attempt is inside budget the check passes. If both attempts are over budget, the run is recorded as a slow/loaded VM and does not fail, but only when the no-force base frame is inflated by at least the same factor as the worst excess over budget (base frame divided by the clean-run reference: 32³ 7.7 / 16.5 ms, 48³ 19.3 / 46.7 ms). A force-only excess over budget with a normal base frame still fails. Both attempts, the guard waits and the verdicts are kept in `web/checks/report.json` under `numbers.forces.guard`; each run's console log lines are in the returned result.

**Forced proof of all three branches:** the `Force cost guard proof` section in `web/scripts/check-web.mjs` (3 checks) drives the same `runGuardedForceTable` path through each branch using seams over a real measured 32³ table (5-frame × 3-run setups; measured force deltas, no-force base frames anchored to the clean reference 7.7 / 16.5 ms; measured base times 8.62 / 17.36 ms kept in the report). The base frames are anchored so the proof does not depend on VM speed: on a fast VM the raw base frame can be faster than the fixed clean-run reference, and then a ×4 scaling would not inflate the base frame by as much as the excess over budget; the anchor makes base factor 4.00 against over factor 2.67 in the slow-VM seam (force-only stays at base factor 1.00). Clean table: base 7.70 ms at 1 substep and 16.50 ms at 2; 1-substep deltas +4.52 wind and +13.14 turbulence, 2-substep +14.68 wind and +28.04 turbulence; clean worst force delta 28.04 ms, budget lowered to 42.06 ms = 1.5× worst:

- **Retry (`retry-inside`, pass):** attempt 1 is the proof table scaled uniformly ×4 in every frame (slow-VM seam; worst over factor 2.67; 1-substep turbulence delta 52.56 ms over 1.25, 2-substep delta 112.16 ms over 2.67; base 30.80 / 66.00 ms, base factors 4.00 / 4.00). After the 1.5 s wait and guard, attempt 2 is the clean table and is inside (worst over factor 0.67; deltas 13.14 / 28.04 ms over 0.31 / 0.67; base 7.70 / 16.50 ms, base factors 1.00 / 1.00). Log: `forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once` then `forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2`.
- **Slow VM (`slow-vm`, pass, not a failure):** both attempts use the ×4 slow-VM seam; both are over budget (1-substep row over 1.25, 2-substep row over 2.67) and the no-force base frame is inflated at least as much (base factor 4.00 at both substep counts), so load evidence holds. Log: `forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1`.
- **Force-only excess (`over-budget`, pass false):** force-added frame times are multiplied ×4 with the base frame unchanged. Both attempts are over budget (1-substep row over 1.25, 2-substep row over 2.67); the base factor is 1.00, so load evidence fails and the run would fail the budget check (recorded as a passing check line because the classifier does the right thing). Log: `forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1`.

The guard ran on every proof attempt (waited 8–11 ms on the idle VM); the retry waited 1500 ms. The forced tables, verdicts, guard waits and log lines are stored under `numbers.forces.guardProof` in `web/checks/report.json`.

**Guard proof on the page:** `web/scripts/build-web.mjs` copies a small typed slice of `web/checks/report.json` (the last check run's `checkedAt`, version, the two normal guard tables and the forced proof outcomes) into `web/dist/check-report.json`, and the page fetches it at boot. No guard numbers are hardcoded in the page. A small readable line in the footer shows the last check run's recorded data: attempt count, whether a retry ran, the worst factor of the budget with the ms delta and budget, and the forced proof outcome. The same line is in the Status dialog under "How it is checked". For the 0.37.0-web.2 check run it read: `Force-cost guard, last check run 2026-12-26T13:52:58.612Z, v0.37.0-web.2: 32³ 1 attempt, no retry, worst factor 0.63 of budget (31.62 of 50 ms); 48³ 1 attempt, no retry, worst factor 0.66 of budget (110.62 of 168.75 ms). forced proof: retry ran with chosen attempt 2 (retry-inside, pass true); slow-vm slow-vm (pass true); force-only excess over-budget (pass false).` A check line verifies the footer and Status lines show exactly the values from the embedded report (attempt count, retry yes/no, worst factor vs budget, forced proof).

A force box smaller than
the domain visits only the cells inside it; Particle Sparks' 1 m wind box
covers about 13% of the cells.

Other CPU-path notes:

- In software GL the 3D view is rasterised on the CPU and drawn through
  WebGL; there is no GPU solver and no GPU compute path in this build.
- What changed on the CPU path before this release:

- `oe_pack` packs the fields into two RGBA buffers inside wasm; the WebGL 2
  renderer uploads them directly, so the two per-frame JavaScript copy loops
  are gone.
- The pressure solve picks the relaxed/unrelaxed Jacobi loop once per call and
  precomputes prolongation weights per axis; the CFL check uses squared speeds
  (one square root per frame, not per cell). Same arithmetic, CPU tests and
  golden sums unchanged.
- Adaptive substeps: `fireball`, `explosion-breakdown` and `jet-afterburner`
  pick 2 substeps (their preset ceiling); slow scenes stay at 1 because their
  flow is below the 0.5-cell CFL limit. The count is shown in the status line.

## CPU particles (measured)

Particle Sparks, 32³, headless Chromium with SwiftShader (software GL),
check run 2026-12-26: 480 / 400 / 360 CPU sprites at 0.5 / 1.5 / 2.5 s; first
sprite radius 0.1200 m, positions change with time; one rendered frame drew
423 sprites, 147 bright pixels, mean 16.88. The count shown in the status
readout is live on the viewer's machine; no frame-time or fps claim is made
from the sprite pass. No GPU solver.

## Build, serve and check

Requirements: Rust 1.95+ with the `wasm32-unknown-unknown` target, Node 20+.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release -p openember-web --target wasm32-unknown-unknown
cd web
npm ci
cd ..
node web/scripts/build-web.mjs     # writes web/dist (presets, wasm, vendor, build.json)
node web/scripts/serve-web.mjs 4173 # http://127.0.0.1:4173/
```

Browser check (first run: `cd web && npx playwright install chromium`):

```sh
node web/scripts/check-web.mjs                  # writes web/checks/*.png and report.json
node web/scripts/check-web.mjs --no-screenshots # assertions only
```

The check serves `web/dist` and drives headless Chromium with real pointer,
keyboard and file-input events. It asserts the solver advances, edits change
the fields and the pixels, undo/redo work, save/open round-trips, PNG,
flipbook and clip downloads have the right format and size, all eight scenes,
Particle Sparks and New plume run, the WebGL 1 fallback draws, the theme cycles, and 1440 px
and 390 px layouts have no sideways scroll or clipped text. It also times a
fresh solve + upload + draw frame at 32³, samples the status line during 1.5 s
of playback, asserts adaptive substeps per scene, checks the Particle Sparks
CPU particle scene (sprite counts at 0.5/1.5/2.5 s, motion, and a WebGL 2
frame that drew sprites), measures per-substep volume-force effect and cost
at 1 and 2 fixed substeps at 32³ and 48³ (wind, turbulence and particle-only
modes; force passes equal substeps x active forces; all nine Force kinds change
the fields), and checks the timeline: key evaluation on candle-study, scrub
seeking, UI key add/remove, dragging a key marker along frames and up/down for value, click-select + Delete,
Step and Smooth interpolation, per-parameter tick rails with click-to-select,
exact frame entry with clamp, duplicate refusal and undo/redo, Emitter and
Shape node parameters, ticks and keys reaching the injected fields, keyed
solver and rendered look changes, `.ember` save/open with keys, interpolation,
value moves, typed frames and moved keys, and undo of key edits:
**95/95 checks pass**. The force-cost tables apply the load guard and one-retry rule above; one check line records each table's outcome and attempt count, three checks prove the retry, slow-VM and force-only branches with forced tables, and two checks verify the page's footer and Status guard lines show the recorded report values (attempt count, retry yes/no, worst factor vs budget, forced proof). It exits non-zero if any
check fails.

## Continuous integration and Pages

- `.github/workflows/ci.yml`, job `web`: builds the WASM, installs the web
  dependencies and Chromium, builds `web/dist`, runs `check-web.mjs`, and
  uploads `web/checks/` as an artifact. A failure fails the workflow.
- `.github/workflows/pages.yml`: on pushes to `main` that touch `web/`, the
  WASM crates or the lockfile, builds the same way and deploys `web/dist` to
  GitHub Pages (Settings → Pages → Source: GitHub Actions).

## Layout

| Path | What it is |
| --- | --- |
| `crates/openember-web/` | Rust WASM wrapper around `openember-core` + `openember-graph`; `src/volume_forces.rs` is the CPU port of the GPU force pass |
| `web/index.html` | App shell, ids and dialogs |
| `web/src/app.js` | State, graph, details panel, playback, exports, status, debug API |
| `web/src/renderer.js` | WebGL 2 / WebGL 1 volume raymarcher |
| `web/src/wasm.js` | WASM loader, typed field views and packed RGBA views |
| `web/src/icons.js` | Octicon paths (Primer Octicons 19.44.0) |
| `web/src/app.css` | Layout on Primer tokens, custom scrollbars, narrow layout |
| `web/vendor/` | Primer CSS, Primer primitives, bundled fonts |
| `web/scripts/build-web.mjs` | Copies sources, solver presets and WASM into `web/dist` |
| `web/scripts/serve-web.mjs` | Dependency-free static server |
| `web/scripts/check-web.mjs` | Real-browser check and screenshots |
| `web/checks/` | Committed screenshots and `report.json` from the check |

## Debug API

`window.__openember` is used by the check script: `status()`, `fields()`,
`probe()`, `look()`, `renderNow()`, `stepFrames(n)`, `spritesAt(time)`,
`timeline()`, `timelineValue(path, frame)`, `seek(frame)`,
`addKey(path, frame, value)`, `removeKey(path, frame)`,
`moveKey(path, from, to)`, `moveKeyValue(path, from, to, value)`,
`deleteSelectedKey()`, `setInterpolation(path, frame, kind)`,
`selectNode(id)`, `loadPreset(id)`, `setResolution(r)`, `saveProject()`,
`exportPngFrame(w, h)`, `exportFlipbook(stride)`. `status()` includes
`volumeForces` and `forceCalls` (force passes that ran in the last frame).
