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
  `oe_pack`, `oe_sprites`, `oe_density_ptr`, …) and needs no wasm-bindgen. The
  local release build is 1,702,608 bytes (1,663 KB); the live Pages build is
  1,702,479 bytes.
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
  (while playing) and substeps.

## What works

- Eight sample scenes, the **Particle Sparks (CPU particles)** scene
  (`web/dist/presets`, built from `assets/examples/particle-sparks.ember`)
  and the built-in **New plume**.
- **Particle sprites:** the CPU puff flight of `openember-graph` (emission,
  forces, colliders, masks, bounds) places sprites each frame
  (`oe_sprites(time)`); the WebGL 2 renderer draws them as instanced
  camera-facing radial cards over the volume with translucent, additive and
  translucent-additive blends. WebGL 1 skips the sprite pass.
- Play, pause, step, reset, undo and redo.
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
- Graph Force nodes (skipped, as in the desktop CPU fallback). Wind, gravity,
  vorticity, confinement and turbulence on the Simulation node do run.
- The desktop sprite card shader's full look: this pass uses radial falloff,
  an approximate tone map and no depth occlusion against the volume, and
  WebGL 1 skips it. Force nodes shape sprite flight only (the volume solver
  still skips them, as in the desktop CPU fallback).
- Timeline editor, scrub bar and keyframes. An emitter's `start_time` does run.
- EXR, OpenVDB, OBJ mesh import, MP4 through ffmpeg, zipped PNG sequences,
  Blender bridge, render farm, MCP server, keymap editor, project manager and
  node kinds beyond Simulation, Emitter, Particle Emitter, Burst, Shape,
  Render, Collider, Cylinder Collider and Mask.
- Not tested on a hardware GPU, iOS Safari, Firefox or a physical phone. The
  check runs in headless Chromium with SwiftShader (software GL).

## Performance (measured)

Campfire Night, same machine and browser (headless Chromium, ANGLE SwiftShader
software GL, Auto quality), same measurement loop. "Before" is the
0.28.0-web.1 / 0.29.0-web.1 code, "after" is 0.29.0-web.2.

| Measure | Before | After |
| --- | --- | --- |
| 24³ solver step | 3.8 ms | 3.4 ms |
| 24³ upload + draw (synced frame) | 296.6 ms | 88.8 ms |
| 24³ frame total | ~300 ms (~3.3 fps) | ~92 ms (~10.8 fps) |
| 32³ solver step | 9.5 ms | 8.5 ms |
| 32³ upload + draw (synced frame) | 276.0 ms | 88.2 ms |
| 32³ frame total | ~286 ms (~3.5 fps) | ~97 ms (~10.3 fps) |

Check runs at 32³ (same machine, SwiftShader): fresh frame 80–114 ms across
three runs (last run 80 ms = 6.3 ms solve + 73.7 ms upload+draw); a 1.5 s
playback sample read 89–94 ms/frame, 6.4–6.7 ms solver step and 9–12 fps.
Treat these as run-to-run figures on software GL. The solver gain is small and within run-to-run variance; most of
the gain is the software-GL Auto profile. In software GL the 3D view is still
rasterised on the CPU and rendered through WebGL — there is no GPU solver and
no GPU compute path in this build.

What changed on the CPU path:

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
423 sprites (147 bright pixels, mean 16.88) with solver step 19.1 ms and
render 2.4 ms. The CPU puff sampling costs little next to the software GL
raymarch; no frame-time gain or loss is claimed from it. No GPU solver.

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
of playback, asserts adaptive substeps per scene, and checks the Particle
Sparks CPU particle scene (sprite counts at 0.5/1.5/2.5 s, motion, and a
WebGL 2 frame that drew sprites): **48/48 checks pass**. It exits non-zero if
any check fails.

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
| `crates/openember-web/` | Rust WASM wrapper around `openember-core` + `openember-graph` |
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
`probe()`, `look()`, `renderNow()`, `stepFrames(n)`, `spritesAt(time)`, `selectNode(id)`,
`loadPreset(id)`, `setResolution(r)`, `saveProject()`, `exportPngFrame(w, h)`,
`exportFlipbook(stride)`.
