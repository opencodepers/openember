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
  release build is 1,764,128 bytes (1,723 KB), SHA-256
  `4d7dd9eddeab3fb2f1181e85e6bc848608606dbae5ab88a48e1a6f6bafba37dc`
  (0.35.0 core); the live Pages build is 1,763,999 bytes (SHA-256 `63f4fab354bfef494a964a1f379955a0e92ab7a036c2fb2562618cb831ed9d6f`).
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

32³ (32,768 cells), 3 runs × 10 frames:

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 7.98 ms | — | 6.64, 7.98, 8.41 |
| 1 | Full-domain wind, strength 5.0, volume mode | 10.86 ms | +2.88 ms | 13.47, 10.86, 9.29 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 24.24 ms | +16.26 ms | 23.13, 24.65, 24.24 |
| 2 | No Force node | 16.96 ms | — | 15.80, 16.96, 17.45 |
| 2 | Full-domain wind, strength 5.0, volume mode | 21.79 ms | +4.83 ms | 29.81, 21.79, 18.33 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 47.97 ms | +31.01 ms | 47.97, 50.12, 46.89 |

48³ (110,592 cells), 3 runs × 5 frames:

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 21.92 ms | — | 25.52, 19.56, 21.92 |
| 1 | Full-domain wind, strength 5.0, volume mode | 37.70 ms | +15.78 ms | 31.02, 37.70, 42.18 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 74.58 ms | +52.66 ms | 65.38, 74.58, 79.34 |
| 2 | No Force node | 48.64 ms | — | 42.42, 48.64, 50.36 |
| 2 | Full-domain wind, strength 5.0, volume mode | 90.12 ms | +41.48 ms | 73.76, 90.12, 100.54 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 149.68 ms | +101.04 ms | 139.56, 149.68, 159.02 |

The force pass runs every substep, so its cost grows with the substep count.
The 32³ budget is under 50 ms added per force per frame at up to 2 substeps
(worst measured 31.01 ms). The 48³ budget is the same per-cell budget scaled
by the cell ratio: 50 ms × (48/32)³ = 168.75 ms; the worst measured add is
101.04 ms (turbulence at 2 substeps), inside the budget. Measured 48³/32³
ratios on this run: base frame 2.75× (21.92 / 7.98 ms), turbulence added cost 3.24× at 1 substep (52.66 / 16.26 ms) and 3.26× at 2 substeps (101.04 / 31.01 ms), against 3.375× cells; wind deltas move more with VM load. These are solver frame times from `web/checks/report.json`,
0.35.0-web.2 on the 0.35.0 core. Load guard (0.35.0-web.2): 32³ waited 9 ms (max timer gap 4.3 ms), 48³ waited 19 ms (max gap 10.3 ms); both tables were inside budget on attempt 1 (worst over factors 0.62 and 0.60), so no retry was needed. A run during heavy
parallel VM load read 48³ turbulence +202.70 ms at 2 substeps (over the
168.75 ms budget); that run is what the guard and one-retry rule below are
for. Earlier clean runs (0.34.0 core): 0.34.0-web.3 read 32³ 7.78 / 10.72 (+2.94) / 23.45
(+15.67) ms at 1 substep and 16.54 / 21.13 (+4.59) / 47.33 (+30.79) ms at
2 substeps, and 48³ 19.16 / 37.02 (+17.86) / 68.98 (+49.82) ms at 1 substep
and 46.70 / 86.60 (+39.90) / 150.12 (+103.42) ms at 2 substeps; 0.34.0-web.2
read 32³ 7.68 / 10.99 (+3.31) / 23.50 (+15.82) and 16.54 / 21.21 (+4.67) /
48.86 (+32.32), and 48³ 19.52 / 37.12 (+17.60) / 71.74 (+52.22) and
46.80 / 89.98 (+43.18) / 149.78 (+102.98).

**Force-cost budget rule:** each table runs a load guard first: it waits until eight `setTimeout(0)` gaps in a row are under 20 ms (or 4 s pass), so a busy VM settles before the runs start. If a force adds more than the budget, the check waits 1.5 s, runs the guard again and re-measures the whole table once. The better attempt is the recorded table. When an attempt is inside budget the check passes. If both attempts are over budget, the run is recorded as a slow/loaded VM and does not fail, but only when the no-force base frame is inflated by at least the same factor as the worst excess over budget (base frame divided by the clean-run reference: 32³ 7.7 / 16.5 ms, 48³ 19.3 / 46.7 ms). A force-only excess over budget with a normal base frame still fails. Both attempts, the guard waits and the verdicts are kept in `web/checks/report.json` under `numbers.forces.guard`.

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
**90/90 checks pass**. The force-cost tables apply the load guard and one-retry rule above; the extra check line records each table's outcome and attempt count. It exits non-zero if any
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
