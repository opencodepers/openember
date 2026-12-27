# OpenEmber Web 0.47.0-web.1

Shipped 2026-12-27. The browser build moves from 0.41.0-web.1 on the 0.41.0
core onto the desktop v0.47.0 core (`6bc3c41`), and brings the browser its
dynamic simulation domains and the Render settings and AOV passes. Live at
<https://opencodepers.github.io/openember/>; tag `web-v0.47.0-web.1`.

Version note: the request for this turn said "rebase onto the desktop v0.46.0
core", but v0.47.0 (particle system parity, PR #24) merged into main during
the same turn, so the web wasm is rebuilt on the v0.47.0 core and the release
is named 0.47.0-web.1 to match the core it runs.

## What changed

- **Dynamic simulation domains.** `crates/openember-web` now runs the desktop
  `DomainRuntime` of `openember-core`: every domain of the Simulation node
  (name, resolution, voxel size, bounds, step scale, substeps, projection
  preset, enabled, blend mode) steps in its own grid, cheapest first
  (`step_order`), and blends into the composite. `oe_step` steps every domain
  per frame and repacks the composite; the worker snapshot reports the domain
  count, the view, the step count and the step order. The **Domain view**
  picker on the Render node's Browser section offers Composite, each domain
  and Boxes; `oe_domain_set_view` and the worker `view` command repack the
  same fields without stepping. The choice saves in `.ember` under
  `web.domainView`.
- **New preset: Twin Domain.** `web/assets/samples/twin-domain.ember` (built
  from the Fireball sample) has a 32³ Main domain (Replace) and a 16³ Embers
  domain (Add). It is the 10th preset on the page.
- **Render settings and AOVs.** The Render tab's Browser section gains
  **Tone map** (ACES, Linear, Reinhard, Filmic), **Gamma** (1 to 3, slider and
  number field) and **AOV** (Beauty, Emission, Density, Temperature, Velocity,
  Depth). The AOV picker drives the viewport and the PNG frame and 4 × 4
  flipbook exports (the pass name is added to the PNG file name when it is not
  Beauty); the view tabs stay in step with Density, Temperature and Beauty.
  Emission and Depth are new GLSL raymarch branches; WebGL 1 falls back to
  Render for them. All values save in `.ember` under `web` and undo/redo with
  the rest of the project.
- **Not drawn in the browser:** the Fuel AOV (the page injects emitter fuel
  straight as temperature and density and has no separate fuel field, so the
  packed fuel channel is always zero; adding a Fuel pass that looked at the
  zero channel would be a blank image), and the desktop-only Normal, Motion
  Vector, Shadow and Scattering AOVs. The Render AOV hint and the Status
  dialog say so.
- **Wasm rebuilt on the 0.47.0 core; check and report updated.** The browser
  check is **131/131** (126 before + 5 new checks: two-domain stepping and
  order, the domain view picker through the worker, AOV passes, tone map,
  Gamma). Report `web/checks/report.json`, checkedAt
  `2026-12-27T15:24:17.519Z` (version 0.47.0-web.1, core 0.47.0). The local
  dist's embedded guard line is from the report of this run.

## Check numbers (headless Chromium, software GL / SwiftShader, this VM)

- Twin Domain after 14 frames: 2 domains, step order `[1, 0]` (16³ Embers
  before 32³ Main), 2 domain steps in the last frame. Composite 143 bright
  pixels, mean 22.46; Main alone 99, mean 18.42; Embers alone 116, mean 19.44;
  Boxes 0, mean 11.62 (background only). The worker `view` command repacks the
  fields for each choice.
- AOV means on the same composite: Emission 8.15 (86 bright pixels), Depth
  14.63 (143), Beauty 22.46. Tone map Filmic mean 27.38 vs ACES 22.46. Gamma
  1.4 mean 19.06 vs render-node 2.2 mean 22.46 (lower gamma darkens the image,
  as expected).
- The existing checks still pass: playback at 32³ auto quality 9 fps, frame
  95 ms, step 10 ms; 1440 and 390 px layouts, dark/light, WebGL 1 fallback, all
  ten presets load.
- Live page check after the Pages deploy (headless Chromium, 1440 and 390 px):
  header `OpenEmber Web v0.47.0-web.1 · 693d6e6`, no sideways scroll
  (1440/1440, 390/390), no console errors, 10 presets plus New plume. On the
  live Twin Domain, after 10 frames the worker reported 2 domains, view 0,
  step order [1, 0]; the Render tab listed Tone map (ACES, Linear, Reinhard,
  Filmic), Gamma, AOV (Beauty, Emission, Density, Temperature, Velocity,
  Depth) and Domain view (Composite, Main (32³, replace), Embers (16³, add),
  Boxes). Live Emission probe mean 8.58 (85 bright pixels), Main alone mean
  18.23 (94 bright pixels). Captures: `docs/measurements/live-0.47-1440.png`
  and `live-0.47-390.png`.

## Measured speed pass (this turn)

Full method and commands: `docs/measurements/0.47.0-web.1.md`. Short form:

- Desktop CPU solver, release build of this tree, 4 threads, 1 substep,
  `openember benchmark --backend cpu`: 64³ 20 steps 11.99 / 11.89 / 12.05
  ms/step (min/median/max of 3 runs = 11.89 / 11.99 / 12.05); 128³ 10 steps
  63.41 / 65.03 / 59.77 ms/step.
- Web solver in the worker: single-domain Campfire Night 30 frames 357.4 ms
  wall = **11.91 ms/frame**; Twin Domain (32³ Main + 16³ Embers) 30 frames
  696.9 ms = **23.23 ms/frame** (stepMs 23.2).
- Web render at 1440 × 900 auto quality on the Twin Domain composite, mean of
  3 `renderNow()` draws: Beauty 176.1 ms, Emission 125.8, Density 117.9,
  Temperature 147.1, Velocity 122.6, Depth 130.5; tone maps ACES 167.6,
  Filmic 174.7, Reinhard 157.1, Linear 175.0.
- Software GL on the VM only. No hardware GPU, no speedup claim: this is a
  measurement pass of the new code paths, not an optimisation.

## Wasm figures

- **Local release build** (this VM, `cargo build --release -p openember-web
  --target wasm32-unknown-unknown`): **2,026,992 bytes** (1,979.5 KB), SHA-256
  `dc50ab989c3f4a05b318b25bb89edc6bb071afb0c16c5c5ca4c1f2dffa38edfb`.
- **Live Pages build** (`https://opencodepers.github.io/openember/build.json`,
  CI toolchain, deployed `2026-12-27T15:56:30Z` from `693d6e6`):
  **2,026,803 bytes** (1,979.3 KB), SHA-256
  `c1f59d4941cf626008ad0bb76bdb3a148312eecc33ff644dec2a142664268084`.

## Limits and what was not tested

- Not tested: hardware GPU, iOS Safari, Firefox, a real phone. Checks run in
  headless Chromium with software GL (SwiftShader) at 1440 and 390 px, WebGL 2
  and the WebGL 1 fallback.
- Fuel, Normal, Motion Vector, Shadow and Scattering AOVs are not drawn in the
  browser. WebGL 1 renders Emission and Depth as the Render view.
- The browser still runs the CPU reference solver at 24³ to 64³ and one
  full-screen domain grid; the desktop GPU solver (128³ to 768³) is not in the
  browser.
- Not fixed in this turn: the particle review items left open in v0.47.0 (per
  frame key evaluation in export, compiled-environment sampling for export,
  collider mesh cache invalidation, keyed_params override bypass, sprite
  shadow strength/depth association, spawn_frame metadata).
