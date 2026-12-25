# OpenEmber Web 0.28.0-web.1 — 2026-12-25

Tag: `web-v0.28.0` · Live app: <https://opencodepers.github.io/openember/>

The first real browser build of OpenEmber. The desktop 0.28.0 application and
crate versions are unchanged; this release adds the new `openember-web` crate
and the `web/` app, and ships them to GitHub Pages.

## What was built

- **`crates/openember-web`** — `cdylib` for `wasm32-unknown-unknown` around the
  repository's own `openember-core` `CpuSolver` and `openember-graph` compiler,
  emitters, masks, colliders and shape sampling. Plain C ABI, no wasm-bindgen.
  Local release build (Rust 1.95.0): 1,600,109 bytes (1,563 KB), SHA-256
  `1c0f4aebd839f97e7193b6039f5e4adc2b84e1f65b08e18136ca4a5fdfc8f0d0`.
  The Pages workflow's stable-toolchain build is 1,624,316 bytes (1,586 KB),
  SHA-256 `666dd7091d0bfa435b0a5ee470094bfc4745ca9973712ee50646737dfd9ac8bc`.
  Three host unit tests (`cargo test -p openember-web`) pass.
- **`web/`** — plain ES modules plus Primer CSS and real Octicons, dark, light
  and auto themes, custom scrollbars. Holds the 8 sample scenes and New plume;
  edits Simulation, Emitter, Shape and Render parameters; node graph with
  drag, zoom, fit, add/delete, wire drawing; Render, Density, Temperature and
  Velocity views; orbit and zoom camera; grid 24³–48³; Render quality
  Auto/Low/Medium/High.
- **Renderer** — WebGL 2 raymarcher with RGBA16F 3D textures, blackbody
  emission, smoke absorption, key-light shadow and ACES tone map using the
  Render node's look. WebGL 1 fallback (`?gl=1`) packs 8-bit slice atlases and
  runs 44 fixed steps.
- **Exports** — PNG frame, 4 × 4 flipbook PNG, viewport clip through
  MediaRecorder, `.ember` save and open through the repository's project
  reader.
- **Delivery** — `web` job in `ci.yml`, Pages workflow `.github/workflows/pages.yml`,
  `web/scripts/check-web.mjs`, screenshots and report in `web/checks/`.

## Numbers from the check (this machine, headless Chromium, SwiftShader)

Run on 2026-12-25: `node web/scripts/check-web.mjs` — **43/43 checks passed**
(results below are from the final run, `web/checks/report.json`).
GL renderer in the check: ANGLE SwiftShader (software GL), so the page picks
its software profile (Auto: 40 steps, 2 shadow taps, 0.66 render scale).

| Measure | Value |
| --- | --- |
| WASM solver | local 1,600,109 bytes / live 1,624,316 bytes, `openember-core` 0.28.0, `0.28.0-web.1` |
| Campfire Night at 32³ | 18 nodes, 8 emitters, 17 wires, 32,768 cells |
| Solver step, 32³ (campfire, 60 frames) | 10.39 ms per frame (EMA; 6 single Step clicks then a 54-frame run), 1 substep |
| Solver step, 20-frame scene runs at 32³ | 8.0–21.0 ms per frame (candle-flame 8.0, dusk-smoke 8.2, campfire 9.3, rolling-smoke 13.7, New plume 15.4, candle-study 19.3, fireball 19.4, explosion 20.8, jet-afterburner 21.0) |
| Solver step, 24³ (phone layout) | 11.9 ms per frame at High quality (readout in `phone-dark-390.png`) |
| Buoyancy edit 1.3 → 4.2 at frame 24 | density sum 128.34 → 147.75, speed sum 8,915.04 → 9,066.59 |
| Exposure edit 1.5 → 0.5 | canvas mean 33.14 → 30.79 (undo restores 1.5) |
| Top colour → #ff0000 | background `[1, 0, 0]`, canvas mean 33.14 → 64.96 |
| Render quality Auto → High | canvas buffer 708×398 → 1,072×603 |
| View means (render / density / temperature / velocity) | 33.14 / 12.76 / 7.32 / 108.16 |
| Save `.ember` | 43,026 bytes, 18 nodes, buoyancy 2.75, reopens with the edit |
| PNG frame export | 960 × 540, 475,436 bytes |
| Flipbook export | 1920 × 1080, 2,300,728 bytes, simulation 1 → 61 frames |
| Viewport clip (2 s) | WebM, EBML header, 4,168 bytes at 708 × 398, software GL |
| All 8 sample scenes + New plume | load, step 20 frames and render; 4–18 nodes; density 0.66–2,006.05; 8.0–21.0 ms/frame |
| Node switch right after typing | buoyancy 3.5, switch to Render → exposure stays 1.5, undo 1; undo → buoyancy 3.5, exposure 1.5 (undo 1); undo → buoyancy 1.3 (undo 0) |
| WebGL 1 fallback | 32³, 536 × 302 canvas, mean 34.12, 230 bright, 41 warm pixels |
| Layout | 1440 px: scrollWidth 1440, page height 900/900; 390 px: scrollWidth 390, no clipped text; export dialog 370 px wide at x=10 |
| Theme | dark `rgb(13, 17, 23)` → light `rgb(255, 255, 255)`, cycle dark → light → auto → dark |
| Console errors | 0 across desktop, phone and WebGL 1 pages |

Screenshots in `web/checks/`:

- `desktop-dark-1440.png`, `desktop-light-1440.png`
- `desktop-webgl1-1440.png`
- `phone-dark-390.png`, `phone-light-390.png`, `phone-export-390.png`, `phone-graph-390.png`
- `report.json` — every check result and the numbers above

## Live-site check

After the Pages workflow deployed commit `259c275`, the live URL was driven
in headless Chromium: boot from <https://opencodepers.github.io/openember/>
with WebGL 2, RGBA16F, 32³ (32,768 cells), 18 nodes, 8 emitters, `wasmBytes`
1,624,316, build time 2026-12-25T21:18:44Z; zero failed requests and zero
console errors.

- Edit check: Buoyancy 3.5 → switch to Render: Exposure stays 1.5, undo 1;
  Exposure 0.6 drops canvas mean 30.22 → 29.60; undo once → buoyancy 3.5,
  exposure 1.5 (undo 1); undo again → buoyancy 1.3 (undo 0).
- Exports: 640 × 360 PNG (217,300 bytes) and an 18-node `.ember` file (with the
  Buoyancy edit intact) downloaded.
- Desktop 1440: 90 frames at High quality, 1,072 × 603 canvas, probe mean 36.44,
  288 bright and 44 warm pixels, 14.28 ms/frame step readout, layout 1440 × 900.
- Phone 390: 24³ (13,824 cells), 60 frames, 486 × 364 canvas, probe mean 37.1,
  330 bright, 47 warm pixels, scrollWidth 390/390.

The live check also exposed two web-only edit bugs, both fixed and covered by
the 43-check suite:

1. Two quick edits to different nodes (Buoyancy, then Exposure within 900 ms)
   merged into one undo step, because the coalescing key used the row's binding
   index, which restarts in every details panel. The key now includes the
   selected node.
2. Switching nodes (or pressing Ctrl+Z) while a number field was focused and
   edited made Chromium fire a `change` event from the removed field; it reached
   the new panel and was applied to that panel's row with the same binding id
   (Buoyancy's 3.5 landed on Exposure). Details inputs now carry a generation
   token and events from an older panel are ignored.

## Limits stated in the app

- The page runs the CPU reference solver at 24³–48³, not the wgpu GPU solver
  (128³–768³); no multi-grid.
- Graph Force nodes are skipped, as in the desktop CPU fallback.
- Particle Emitters and Bursts inject smoke into the grid, but particle
  sprites are not drawn.
- No timeline editor, scrub bar or keyframe animation; an emitter's Start time
  from the file does run.
- No EXR, OpenVDB, OBJ mesh import, MP4 through ffmpeg, zipped PNG sequence,
  Blender bridge, render farm, MCP server, keymap editor, project manager or
  node kinds other than Simulation, Emitter/Particle Emitter/Burst, Shape,
  Render, Collider, Cylinder Collider and Mask.
- Not tested on a hardware GPU, iOS Safari, Firefox or a physical phone.

## Also fixed

- Replaced lazy `bool::then` closures that newer Clippy flags
  (`clippy::unnecessary_lazy_evaluations`) in `crates/openember-app/src/panels.rs`,
  `crates/openember-app/src/shortcuts.rs` and
  `crates/openember-graph/src/params/grids.rs`.
