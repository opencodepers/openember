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
  release build is 1,775,659 bytes (1,734 KB), SHA-256
  `99c4a167122fdebcee856d5f7bce75463edb86a326b5a9103bf15d82f359e7a7`; the live
  Pages build is 1,775,526 bytes (SHA-256
  `351f9009559da278a53d2c592787bcb7cc5879a871ea9a2c7641f411745fda9c`).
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
  key count, a volume parameter menu (Exposure, Emission, Buoyancy,
  Turbulence, Vorticity), a value field, an Interpolation menu (Linear, Smooth,
  Step), Add/Update key, Remove key, and a key lane with one marker per key
  of the chosen parameter. Drag a marker along the frame axis to move the key;
  the key shape shows its interpolation (square linear, circle smooth, diamond
  step).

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
  the five volume parameters above; the solver and renderer read keyed values
  every frame. Keys can be dragged along the frame axis and their
  interpolation set to Linear, Smooth or Step; both save and reopen with the
  project, and undo/redo cover them. The scrub bar seeks (`seek` resets and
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
- A curve editor and key deletion by clicking. The bar adds, updates, removes,
  drags and sets interpolation for keys on five volume parameters; keys cannot
  be dragged vertically to change their value. Emitter, Shape and preset keys
  in the file still run, and an emitter's `start_time` does run.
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
- It does not have a curve editor, vertical key-value dragging, key deletion by
  clicking, or timeline UI for Emitter, Shape or preset keys; those keys still
  run from files.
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

The check measures one output frame of the solver at 32³ in headless Chromium
on the CI VM (SwiftShader software GL): `campfire-night` with the substep count
fixed, one full-domain Check Force node added, 3 runs of 10 frames, medians:

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 8.15 ms | — | 6.55, 8.86, 8.15 |
| 1 | Full-domain wind, strength 5.0, volume mode | 10.48 ms | +2.33 ms | 12.95, 10.48, 9.01 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 23.92 ms | +15.77 ms | 22.88, 24.13, 23.92 |
| 2 | No Force node | 17.88 ms | — | 15.26, 18.19, 17.88 |
| 2 | Full-domain wind, strength 5.0, volume mode | 24.38 ms | +6.50 ms | 31.87, 24.38, 20.30 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 49.29 ms | +31.41 ms | 49.29, 49.49, 46.46 |

The force pass runs every substep, so its cost grows with the substep count;
the samples spread shows the shared VM load (the two earlier runs of the
same check on the 0.31.0 core read 7.81 / +3.33 / +22.31 ms and
8.04 / +2.17 / +17.07 ms at 1 substep, and 20.54 / +4.77 / +40.21 ms and
17.04 / +4.46 / +31.51 ms at 2 substeps). These are solver frame times only, from `web/checks/report.json`,
0.32.0-web.2 on the 0.32.0 core. A force box smaller than the domain visits
only the cells inside it; Particle Sparks' 1 m wind box covers about 13% of
the cells. Cost scales with cell count and noise octaves, so 48³ is about 3.4
times the 32³ cost for the same forces. The check budget is under 50 ms added
per force per frame at up to 2 substeps at 32³.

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
at 1 and 2 fixed substeps (wind, turbulence and particle-only modes; force
passes equal substeps x active forces; all nine Force kinds change the
fields), and checks the timeline: key evaluation on candle-study, scrub
seeking, UI key add/remove, dragging a key marker, Step and Smooth
interpolation, keyed solver and rendered look changes, `.ember` save/open with
keys, interpolation and moved keys, and undo of key edits: **67/67 checks
pass**. It exits non-zero if any check fails.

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
`moveKey(path, from, to)`, `setInterpolation(path, frame, kind)`,
`selectNode(id)`, `loadPreset(id)`, `setResolution(r)`, `saveProject()`,
`exportPngFrame(w, h)`, `exportFlipbook(stride)`. `status()` includes
`volumeForces` and `forceCalls` (force passes that ran in the last frame).
