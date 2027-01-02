# OpenEmber

[![Release](https://img.shields.io/badge/release-v0.73.0-blue)](https://github.com/opencodepers/openember/releases/tag/v0.73.0)
[![CI](https://github.com/opencodepers/openember/actions/workflows/ci.yml/badge.svg)](https://github.com/opencodepers/openember/actions/workflows/ci.yml)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)

**A free, open-source real-time smoke and fire simulator.** Shape a flame, watch
it burn, export it.

OpenEmber is a desktop app for making fire and smoke effects. You build a graph
of small nodes: emitters, forces, masks, colliders and passes. The viewport
updates as you type, so you can iterate in seconds instead of minutes. When it
looks right, you export a PNG sequence, a flipbook, a GIF, an MP4, an EXR image
or VDB volume for Blender, Houdini or Unreal, or a resumable PNG / half-float
EXR frame sequence with a manifest to a folder.

Built in Rust with wgpu. Runs on Windows, macOS and Linux. MIT licence.

> **Status:** early. Version 0.74.0. The core works: the node graph, a GPU
> simulation over several grids, a solver that cuts a grid into slabs so a
> large one fits, eleven render passes, 69 presets, eight sample scenes, export
> variations, the exports, a project file that keeps its undo history, the
> Project manager, an editable keymap with preferences, a headless render farm
> CLI, a Blender bridge, a turbulence and noise library, one example for every
> node kind, the v0.23.0 look polish (golden fire core, blue rim on backlit
> smoke, campfire ring), the v0.24.0 shared interface with real
> Octicons and a light/dark toggle, the v0.25.0 multi-emitter blend weights
> and faster 256³ solver, and the v0.26.0 interactive scrubbing and resolution
> setting, trustworthy device benchmark JSON, real OpenVDB read/write and
> further 256³ solver work, and the v0.27.0 wider OpenVDB support, coarse-first
> 256³ projection, three cinematic presets with rendered previews, the
> PNG sequence, MP4 and launch-clip export, the v0.28.0 linked-Shape
> particle spawns, Force Mode with full particle force math and live
> Density/Temperature/Velocity Preview tiles, the v0.29.0 Particle Lighting and
> Cast Shadows toggles, real mesh-triangle puff collision and complete unfreeze
> rows, the v0.30.0 wider node parity (full Volume Shade, Camera Transform and
> Backplate, Emitter Pressure and Visuals), 512³ and chunked OpenVDB write, real
> ffmpeg Flipbook and MP4 checks and 1440x900 Primer captures, the v0.31.0 Mesh
> Import animation and shaded viewport rendering, Wind/Vortex/Drag force
> parameter sets and viewport hints, Collider rows and Simulation row closure,
> the v0.32.0 EmberGen-style split Volume Processing nodes (Blur, Remap,
> Transform, Blend) beside the kept merged nodes, a mesh mask Velocity gate,
> verified OpenVDB read-back in Blender 4.5.3 LTS and a VDB sample pack,
> the v0.33.0 measured speed release (persistent CPU worker pool, all CPU grid
> passes parallel over z slabs, live Statistics window), the v0.34.0 render
> queue (app window, headless CLI and MCP tools, persistent job file, parity
> close-out), the v0.35.0 workbench (Project Manager window, one searchable
> preset and example library, EmberGen hotkeys with grouped document undo and a
> Ctrl+/ hotkey help dialog, and the same open/save/recent/preset verbs in the
> CLI and MCP), the v0.36.0 animation and capture release (keyframed scalar and
> vector parameters, camera position/target/FOV keys with a one-click turntable,
> one Primer timeline panel, a PNG + MP4 animated render queue job, and
> `key set`, `key list` and `render animation` in the CLI and MCP), the
> v0.37.0 render quality release (a Volumetric Light node, density
> self-shadow with a cheap step count, deterministic motion blur on animated
> renders, bloom and linear/filmic/ACES tone mapping, one Primer render-settings
> panel with undo/redo, and `render settings` in the CLI and MCP), the v0.38.0 animation curves release
> (a Primer curve editor with draggable keys, Bezier handles and a right-click
> menu, an editable per-node key list, frame snapping, loop area, zoom and pan,
> key stepping, a fullscreen timeline and `key edit`, `key remove`,
> `timeline show` and `timeline edit` in the CLI and MCP), the v0.39.0 profiler
> and solver performance release, the v0.40.0 oscillators, modulators and
> parameter overrides release, the v0.41.0 export variations and solver tuning
> parity release, the v0.42.0 navigation and keyboard parity release, the v0.43.0 render side release (per-pass view dropdowns, AOV export, shadows/scattering/ramp render settings with gradient editors, `--aov` in the CLI and MCP), the v0.44.0 dynamic simulation release (ordered simulation domains with per-domain grids, bounds, step scale, substeps, projection preset, enabled toggle and blend mode, a viewport domain picker, `domains list` and `domains set` in the CLI and MCP, and measured CPU throughput work), the v0.45.0 solver tuning release (Fast/Balanced/Quality projection presets, a clamped pressure iteration slider and number field, the MacCormack scheme dropdown with its limited step, seeded multi-octave curl-noise sub-grid turbulence, every control per domain and in `.ember`, the CLI and MCP, with new solver golden hashes), the v0.46.0 render settings and AOV release (Render settings, lighting, scattering, variable emission ramps, Reinhard colour mapping, ten named AOV EXR layers, CLI and MCP), the v0.47.0 particle system parity release (static mesh OBJ triangle collision with viewport wire shape, sprite lighting and shadows with **Sprite shadows** and **Shadow strength**, per-emitter freeze/unfreeze speed thresholds in the UI, `.ember`, Export Particles stream and CLI `export particles`), the v0.48.0 solver performance pass (row-sliced pressure Jacobi, 88.0 bytes/cell accounting, 1/2/4-thread scaling, `benchmark --grid --runs` with machine/device/median/range and Performance panel solver rows), the v0.49.0 volume round trip (one OpenVDB file per frame with chosen density, temperature, fuel and velocity grids, export dialog Fields checkboxes and Destination folder, `export vdb` / `import vdb` in the CLI and MCP, a VDB Import source node for density or temperature, and real-file proof read by OpenVDB 14.0.0 Python and Blender 4.5.3 LTS), the v0.50.0 Houdini round trip and volume polish (numbered VDB sequence import with absolute frame range and playback, field mapping onto density, temperature and fuel, nearest and trilinear resampling onto the scene grid, union/add/max composition with the sim volume, a full Primer VDB Import inspector, `--sequence`/`--frames`/`--remap`/`--composite` in the CLI and MCP, the shipped `docs/houdini/` kit with no Houdini claim until Cudic runs it, and multi-frame OpenVDB 14.0.0 + Blender 4.5.3 read-back), and the browser build (0.48.0-web.1, on the 0.48.0 core: solver memory facts, a live solver benchmark and a hardware report in the Status dialog, next to dynamic simulation domains, Render tone map, Gamma and AOV passes; `docs/releases/web-0.48.0-web.1.md`) that runs the CPU
> reference solver in WebAssembly in a Web Worker with a WebGL 2 volume
> viewport, a timeline with keyframes, curve keys with copy/paste and a
> right-click menu, Particle Emitter and Burst keys, and grids above 64³ up to
> the device ceiling (72³–256³ offered; 24³–48³ practical).
> The v0.51.0 performance close-out kit adds `openember bench` and MCP `bench`
> with measured-or-skipped JSON and Markdown reports, a Primer Benchmark tab
> in the Performance panel, and measured CPU hot-path work. The v0.52.0 release
> adds baseline compare (`bench --compare base.json`) in the CLI, MCP and the
> Benchmark tab, and closes the render-farm parity row: Scene-node look,
> particle sprites and full CPU-fallback Force parity all reach the frame. The
> v0.53.0 release adds adaptive CFL substepping with a CFL number and max
> substeps, the curl-noise Turbulence Force node with scale, octaves, strength,
> evolution time and animated mode, and editable multi-point per-emitter density
> and temperature curves in the solver, CLI, MCP and Primer curve editor.
> The v0.55.4 release adds box, sphere and cylinder force falloff shapes with
> viewport bounds and a noise-domain guide, draggable collider resize handles,
> and curve copy/paste, mirror/reverse and Linear, Ease in, Ease out and Pulse
> presets in the emitter curve editor, CLI and MCP.
> The v0.56.0 release brings the browser app to merged-main parity: Force
> falloff shape panels, collider gizmo handles, emitter curve tools, RK4
> advection, flame sheet and soot rows, ground materials, shadow catcher and a
> Radiance HDR sky; adds the PR preview channel beside the stable Pages root
> with Chromium checks in every Pages run; and records the merged-tree
> benchmark and fresh desktop screenshots.
> The v0.60.0 round fixes anisotropic restriction on thin grids, measures the
> browser CPU solver in its Web Worker at 32³/48³/64³ (main-thread gap 22 → 4.5
> ms, 168 → 9 ms, 351 → 5.9 ms; software GL VM, no hardware-GPU claim), adds
> web volumetric light from `VolumeLight` nodes with 1440×900 before/after
> stills, adds per-node and preset-key lists to the desktop and web curve
> editors, and re-measures the OffscreenCanvas worker draw (336.4 ms main
> thread → 274.4 ms worker on software GL). Measurement files are under
> `docs/measurements/v0.60.0-item*.md`; the hardware GPU and Houdini boxes stay
> open.
> The v0.61.0 round adds density self-shadow (4 extra taps by default; software
> GL frame 281.0 → 330.3 ms) and velocity-based motion blur with shutter in
> frames (default 0; software GL 204.4 → 308.2 ms at shutter 0.5) to the web
> WebGL 2 beauty path; closes three reachable web export gaps (animated GIF,
> multi-layer AOV EXR, half-float EXR); evaluates Modulator: Constant and
> Oscillator in the web graph with the desktop maths; and fixes Spectrum 2
> workbench defects in the curve key list and volumetric light controls.
> Desktop opencodepers-ui before/after screenshots are still not taken (no
> display on this VM). Measurements are under `docs/measurements/v0.61.0-item*.md`;
> no hardware-GPU claim.
> The v0.62.0 round adds multi-frame particle range export with the shared Rust
> manifest and folder resume (real-file fixture frames 2,4,6 at step 2, 73,613
> / 73,609 / 73,606 bytes), evaluates generic Math/Combine/Time-shift
> modulators and the five reachable colour graph kinds with the desktop maths,
> adds modulator target parameter wiring in the web inspector, and adds an
> opt-in half-resolution density shadow volume (software GL 48³ median: full
> 318.9 ms, half 314.8 ms, off 300.8 ms; default stays full quality). The web
> viewport still does not consume the wired colour graph and generic modulator
> writes are not fed into the live solver step; those limits stay open in
> `docs/PARITY.md` and `docs/ROADMAP.md`. Measurements are under
> `docs/measurements/v0.62.0-item*.md`; the hardware-GPU and Houdini boxes stay
> open and no hardware-GPU claim is made.
> The v0.63.0 round feeds generic modulator writes into the live web solver
> (emitter fuel/temperature and force strength; Chrome probe density sum
> 372.28 -> 276.28), makes the evaluated colour graph drive the viewport look
> when wired (background and smoke shade colour, exposed `look.colourGraph`
> ramp; plain Render look stays the fallback), adds resumable particle range
> ZIP downloads (real-file test deleted one frame: 2 frames reused, 1 encoded,
> ZIP 221,981 bytes), fixes narrow-panel wrapping of the export row and colour
> value line (240 px panel: overflow 87 px -> 0), and fixes viewport gizmos
> drawing over Render Settings (materials dark saturated pixels 4,959 -> 860).
> Limits left open: the flame shader still uses the gas-temperature blackbody
> curve rather than the ramp control points, generic writes use 60 fps, ZIP
> resume is in-memory/session plus `previousZip` and still needs a real folder
> picker check, and no hardware-GPU/Safari/Firefox/phone check is made.
> Measurements are under `docs/measurements/v0.63.0-item*.md`.
> The v0.64.0 round closes several v0.63.0 limits: the PR #93 review
> follow-ups (engine-test assertions, typed probe validation, node-note wording,
> runtime collider geometry and domain configs in the live web solver), the
> evaluated colour ramp driving flame pixels (Chromium probe: 763 changed pixels
> after a ramp edit, 0 before; blackbody fallback kept), GPU residual early exit
> for `pressure_tolerance` (128³ software-Vulkan medians: CPU tolerance
> 73.505 ms vs full 78.289 ms; GPU tolerance 1727.663 ms vs full 2168.687 ms),
> anisotropic restriction for thin grids with 2:1 cubic grids bit-identical
> (16³ default golden hash `0x6847f2ecfced4c1b`; uneven cubic levels use the
> per-axis factor; 32×1×1 residual 4.506853e-2 -> 3.151444e-2 over 8 cycles),
> IndexedDB-backed particle ZIP resume across a page reload (221,981-byte ZIP
> reused all 3 frames after reload), and generic modulator writes at the
> timeline fps, `document.timeline.fps` (30 fps fuel 1.7320509 vs 60 fps fuel 1
> at frame 5); the Simulation node Timestep control can change `frame_rate`
> independently.
> The v0.65.0 round ships the PR #106 flame-look triage and review fixes,
> item 2 VDB unit scale on desktop/CLI/web export plus streaming HDR sky loads
> (2048x1024 8,388,659-byte HDR, 13 loads: median 26.892 ms, min 22.910 ms,
> max 46.890 ms, peak RSS 10,440 KiB), and swaps requested items 3, 4 and 5
> (already shipped in v0.63.0, 0.58.0 and PR #52) for the next open roadmap
> gaps: generic Modulator Oscillator/Cycle/ADSR evaluation and
> `mod_cycle`/`mod_adsr` in the web graph (fixed inputs match desktop:
> oscillator 2.0, cycle -1.5 / 1.5 / -0.6, ADSR 0.9 / 0.5), web particle sprite
> flight reading live runtime emitters and forces (sprite radius 0.1 -> 4.0
> with a live modifier, stored project unchanged), and the browser Render
> Settings volume-light list with the four-light cap and skipped reason shown.
> Limits left open: GPU `flame_curl`/`flame_tear` are CPU-only, the browser
> Render Settings volume-light list still ignores desktop-only light node
> kinds and web VDB import has no unit-scale/up-axis transform yet, the native folder picker is still not
> browser-driven, and no hardware-GPU, hardware Vulkan adapter, display server,
> Houdini, Safari, Firefox or phone check is made. The web `domain view picker`
> check flaked in CI on this round with Boxes bright pixels 128 instead of 0;
> it was rerun without loosening the check. Measurements and commands are under
> `docs/measurements/v0.65.0-item*.md`.
> The v0.66.0 round lands the v0.65.0 release gap (tagged GitHub releases
> v0.61.0 through v0.65.0, each at a green round commit, notes from the
> committed measurement files), GPU `flame_curl`/`flame_tear` parity on the
> software Vulkan path (CPU vs GPU max abs difference 1.79e-7 density,
> 1.43e-6 temperature, 5.96e-8 velocity, 3.58e-7 fuel at tolerance 5.0e-3),
> browser VDB import with the same unit-scale/up-axis transform and invalid
> voxel rejection as export plus save/reload round trip, web OpenVDB
> velocity/fuel grids with none/zip/blosc compression and GIF / multi-layer
> EXR folder output with the shared manifest/resume, and evaluated playback
> for the `mesh_import`, `vdb_import` and `import` node kinds while
> `camera_import`/`midi_import` stay edit/save only with reasons in
> `docs/PARITY.md`. No item was swapped; no hardware GPU, Vulkan adapter,
> display, Houdini, Safari, Firefox or phone check was made. The browser
> VDB import still has no source-memory budget for hostile 512³ files and
> rejects imports while simulation domains are active; the native folder
> picker check remains open. Measurements: `docs/measurements/v0.66.0-item*.md`.
> The v0.68.0 round runs after v0.67.0 was already tagged and released
> (PR #118), so it does not move that tag. It tagged the missing v0.66.0 at
> `fe480fc`, repaired the v0.61.0–v0.63.0 releases so each has its 9 build
> assets and original notes, answered the late PR #118 review finding with
> code evidence, and deleted two superseded branches. The sprite-flight
> proof gains a real emitter and force probe (stored force strength 0.05 →
> live 8.0; sprite x sum 0.000457 → 3.100491). Items 3–5 were already
> shipped in v0.66.0 and were not redone. The browser check now drives the
> GIF folder, GIF resume and multi-layer EXR folder buttons through the
> picker path with real Chromium OPFS directory handles. No hardware GPU,
> display, Houdini, Safari, Firefox or phone check was made. Measurements:
> `docs/measurements/v0.68.0-item*.md`.
> The v0.69.0 round adds a **384 MiB (402,653,184 bytes)** browser VDB
> source-memory budget refused before allocation (hostile small fixtures
> 318,865 and 44,600 bytes; peak heap deltas 865 and 1,592 bytes; wasm
> memory +0 bytes), per-domain VDB and OBJ import seeding with saved
> `seed_domain` (VDB seed density sum 256.0; twin-domain mesh seed
> [278.45, 38.40]), camera/MIDI import file loading in the browser
> (camera yaw 2.76233, pitch 1.03802, zoom 2.39957; 77-byte MIDI fixture
> tempo 120, 4 notes), an honest MP4 documented refusal with the exact
> ffmpeg command, evaluation of the eight Volume nodes, all five desktop
> light node kinds in the web light list (6 lights -> 4 packed, 1 limit, 1
> ambient skipped) and a particle-range folder-picker Chromium check with
> **5** `readwrite` OPFS calls (resume 3). Tag `v0.69.0` is on the PR #133 merge commit; notes are in
> `docs/releases/v0.69.0.md`. No hardware GPU, display,
> Houdini, Safari, Firefox or phone check was made. Measurements:
> `docs/measurements/v0.69.0-item*.md`.
> The v0.70.0 round fixes the `domain view picker` web flake at its cause (the
> `drawNow` dirty flag was cleared after the async upload; it now clears
> before and restores on error: Composite 462 / Main 411 / Embers 445 /
> Boxes **0** bright pixels, Boxes mean 12.28), drives the browser particle
> export from the saved Export: Particles node with `spawn_range` controls,
> draws imported OBJ meshes in the web viewport (Show in viewport on/off:
> 6 lines, 2 triangles, mean 49.44 vs 52.34), adds WebGL 2 Pressure and Six
> Point AOVs (13 passes; means 14.06 and 11.65), wires web volume-light shadow
> taps to Self-shadow steps (taps 0/4/8 means 46.39 / 46.11 / 45.99, different
> hashes) and applies the wired volume processing chain to the viewport field
> copy up to 64³ (32³ fixture 111.7 ms; synchronous page-thread pass stays a
> recorded limit). Tag `v0.70.0` is on the PR #141 merge commit (`481decade`);
> the v0.70.0 release has 9 assets and notes from `docs/releases/v0.70.0.md`.
> No hardware GPU, display, Houdini, Safari, Firefox or phone check was made.
> Measurements: `docs/measurements/v0.70.0-item*.md`.
> Tag `v0.71.0` is on the v0.71.0 docs commit (`8e763453`); release id
> 506614951 has 9 assets and notes from `docs/releases/v0.71.0.md`.
> The v0.71.0 round publishes the verified `v0.70.0` release (tag on
> `481decade`, release id 506440581, 9 assets, notes 10038 chars), moves the
> active volume processing chain into the existing solver Web Worker (64³
> Blur+Remap pass 723.5 ms Node, 724 ms worker vs 707.3 ms main in Chromium;
> before/after capture sha256 ce8fb12c285c58f2… equal, probe hash 3207822757
> both, mean 42.53 both, main-thread gap 792.2 ms -> 7.4 ms), reads the live
> pressure grid in web Volume Remap
> (fixture density 0.5 -> 0.75; browser means on 43.64 vs off 44.38, again
> 43.64), uses the processed volume as the Blend second operand (density
> 0.196875 -> 0.18140625, temperature 0.342 -> 0.3024; Mix/Max self-blend
> note), packs real multi-domain pressure desktop+web (core pressure peaks
> Main 0.088070 / Embers 0.031771 / composite 0.111495; browser Pressure AOV
> means Composite 16.17, Main 14.39, Embers 14.77, Boxes 10.71 with 0 bright
> pixels) and evaluates generic Modulator Constant/Oscillator plus Source
> remap in the browser (Constant 250 -> 100; remapped strength 4 -> 0.16).
> Still open: volume pass skipped above 64³, no age channel, velocity not
> transformed, WebGL 1 extra AOV fallback, Six Point web split, mesh bytes
> runtime-only. No hardware GPU, display, Houdini, Safari, Firefox or phone
> check was made. Measurements: `docs/measurements/v0.71.0-item*.md`.
> The v0.72.0 round verifies the `v0.71.0` release (tag `8e763453`, release id
> 506614951, 9 assets) and bumps the version files to 0.72.0 / 0.72.0-web.1;
> measures the 72³ and 96³ volume processing pass in the solver worker
> (reference 64³ hash 3207822757 mean 42.53; 72³ pass 722.1 ms, renderNow
> 1.96 s; 96³ pass 1,646.8 ms, renderNow 3.90 s) and keeps the default 64³
> skip because the cost does not support lifting it; adds a second live solver
> so web Blend mixes two Simulation nodes (32³ factor 0/0.5/1 means
> 39.04/38.95/38.97, hashes 3194612087/3568735776/3879605756; `?worker=0`
> factor 0.5 equals worker); applies the Velocity Transform on desktop and web
> (sampled vx along Z 3,2,1,0) and adds web/desktop mesh rotation (overlay hash
> 1867030259 -> 148023623, mean 49.44 -> 48.86); carries a smoke age channel
> through the solver and volume chain (10/20 frames ageMax 0.1279 -> 0.2827 s;
> target-all Remap scales ageMax to 0.5654 and densitySum 140.69 -> 281.37);
> docs batch. Still open: volume pass skipped above 64³ by default, WebGL 1
> extra AOV fallback, Six Point web split, mesh bytes runtime-only, hardware
> GPU/display/Houdini/Safari/Firefox/phone checks. No hardware check was made
> this round. Measurements: `docs/measurements/v0.72.0-item*.md`.
> The v0.73.0 round verifies the `v0.72.0` release (tag `65a738f`, release id
> 507064529, 9 assets, SHA256SUMS OK) and bumps the version files to 0.73.0 /
> 0.73.0-web.1; fixes the Render view flame loss from the undefined
> negative-base `pow` in the blue emission band with 48³ before/after stills
> and a Render view above-background gate over all ten shipped presets; keeps
> the 64³ volume-processing limit with a visible notice and checks the WebGL 1
> extra-AOV Render fallback for all nine passes; aligns the Six Point web pass
> with the desktop black background and reports runtime mesh bytes with real
> 512²/1024² grid costs. Still open: volume pass capped at 64³ with notice,
> mesh bytes runtime-only, hardware GPU/display/Houdini/Safari/Firefox/phone
> checks. Measurements: `docs/measurements/v0.73.0-item*.md`; figures in
> `plans/v0.73.0-measured-figures.md`.
> The v0.74.0 round fixes the README release badge to `v0.73.0` and bumps
> versions to 0.74.0 / 0.74.0-web.1; draws Pressure and Six Point natively on
> WebGL 1 with the WebGL 2 direct-clamp output (the other seven extra AOVs
> still fall back to Render with a note); measures the worker volume pass at
> 72³/96³/128³ (1,053 / 2,622 / 6,022.2 ms pass; 2,562.8 / 6,111.3 /
> 14,480.2 ms frame) and keeps the 64³ default skip with a notice naming the
> 128³ cost; adds a 32³, 20-step GPU solver parity test on software Vulkan
> (worst temperature max abs 8.46e-6; scope limits stated); records the OS
> folder dialog blocker (no display/D-Bus/portal in the VM; desktop uses the
> in-app path dialog) and adds the smoke-into-an-empty-cell age regression test
> (density 1.000000, age 2.100000 s vs 0.000000 s old). Still open: volume pass
> capped at 64³, WebGL 1 8-bit atlas quantization and seven extra AOVs fall
> back to Render, GPU parity software-only/fixture scope, OS dialog owner
> eye-check, hardware GPU/display/Houdini/Safari/Firefox/phone checks.
> Measurements: `docs/measurements/v0.74.0-item*.md`; figures in
> `plans/v0.74.0-measured-figures.md`.
> Expect things to move. See [Roadmap](#roadmap).

![The OpenEmber window in the Adobe Spectrum 2 dark theme: the Campfire Night sample, the Preferences panel open on the Interactive performance section with Quarter selected, node graph, viewport and timeline](assets/screenshots/ui_spectrum2_dark_1600x1200.png)

![The same OpenEmber window in the Spectrum 2 light theme](assets/screenshots/ui_spectrum2_light_1600x1200.png)

Both pictures are captures of the real window taken headless under Xvfb and
software Vulkan; see [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md).

## Try it in your browser

**Live web app:** <https://opencodepers.github.io/openember/> — free, no account,
no install; works on a phone (390 px) and on a desktop (1440 px). Open pull
requests from this repository also get a preview at
`https://opencodepers.github.io/openember/preview/pr-<number>/` (for example
<https://opencodepers.github.io/openember/preview/pr-59/>), built and checked
in Chromium before it is published. Source and build steps:
[web/README.md](web/README.md).

![OpenEmber Web in the desktop dark theme: the Campfire Night sample in the WebGL viewport, the node graph next to it and the Render look controls below](web/checks/desktop-dark-1440.png)

![OpenEmber Web on a phone in the light theme](web/checks/phone-light-390.png)

OpenEmber Web and the desktop app are both on **Adobe Spectrum 2** since
0.50.0-web.1: tokens generated from `@adobe/spectrum-tokens` 15.9.1, S2
components and states on every control, and the one-screen layout from the
mockup (top bar, left graph and properties column, big viewport, full-width
timeline). See [docs/SPECTRUM2.md](docs/SPECTRUM2.md) for every control and its
S2 component, the token count and the checks, [docs/DESIGN_AUDIT.md](docs/DESIGN_AUDIT.md)
for the audit and before/after pictures in `docs/measurements/`, and
[docs/spectrum2-gallery.html](docs/spectrum2-gallery.html) for the component gallery.

## Flame shape and sharpness (0.54.0)

OpenEmber 0.54.0 gives fire a real source shape: a thin flat **ring** emitter
with seeded multi-octave noise that tears fuel rate and injection velocity into
separate tongues. Campfire Ring, Candle and Scene Plume use it. Still proofs
are 1280x720 with an adaptive density-gradient raymarch step and a 900-3800 K
blackbody range.

![Comparison sheet: EmberGen reference placeholder, v0.53.0, new 128^3, new 256^3](docs/measurements/proof-comparison-sheet.png)

Honest status: the shape is now separate rising tongues with a warm core,
orange body and blue fringe (0 white-clipped pixels), and 256^3 is visibly
sharper than 128^3 (edge gradient 223.9 vs 144.4 per 1% of image width). It is
still not EmberGen: the tongues are rounded fingers rather than razor-thin
sheets, 128^3 looks soft, there is no visible dark smoke column at frame 30, and
there is no combustion chemistry. Details, numbers and the open items are in
`docs/releases/v0.54.0.md`.

## Render quality (0.53.0)

OpenEmber 0.53.0 makes fire and smoke read as fire and smoke and puts them in
a real render scene: a checker ground, a sky with a horizon, fog and a
directional sun that shadows the smoke onto the floor, with a Planckian
blackbody flame, fuel-weighted emission, a blue base band and soot
absorption. The showcase presets default to 128³ with MacCormack advection
and three-octave sub-grid turbulence, **Quality** is 256³, and the web
viewport gets the same shading with ground and sky.

![Campfire Night, frame 30 before 0.53.0: nine soft orange puffs on black](docs/measurements/render-quality-before-campfire-night-f30.png)

![Campfire Night, frame 30 at 0.53.0: physical fire on a lit checker floor under a sky](docs/measurements/render-quality-after-campfire-night-f30.png)

![Scene Campfire at 0.53.0: fire on a lit checker floor with horizon and sky](docs/measurements/render-quality-scene-campfire-f30.png)

Both stills use the same camera, frame 30, 640×360, 8 samples and a 128³
simulation on software Vulkan (llvmpipe). The before still took 94.9 s and
the after still 19.8 s (2.8 s to render) on this VM; step times are 419.2
ms/step at 128³ with the new defaults and 7514.6 ms/step at 256³ on llvmpipe,
and 127.3 ms/step on the 4-thread CPU solver at 128³. This VM has no hardware
GPU, so these are software numbers. Full settings, proof paths, the EmberGen
comparison and what still differs are in
[docs/RENDER-QUALITY.md](docs/RENDER-QUALITY.md) and
[docs/releases/v0.53.0.md](docs/releases/v0.53.0.md).

It is not a video or a mock. The simulation runs the repository's own CPU
reference solver (`openember-core`) and graph compiler (`openember-graph`),
compiled to WebAssembly (2,028,022 bytes, 1,980.5 KB built on the 0.48.0
core here, SHA-256 `632d44fc8fc8f98de843921fa96bd8933fcf75461723c239fe78c01ad4826e78`; the live Pages build is
2,027,829 bytes, 1,980.3 KB, SHA-256 `c373cb25e193f2b16fa0378c04fdf9dfaf9d73610a40d53e9de3d249c275ad7d`; numbers in
[docs/releases/web-0.48.0-web.1.md](docs/releases/web-0.48.0-web.1.md)). The
solver runs in a Web Worker by default (`?worker=0` keeps the old main-thread
path). The viewport raymarches density,
temperature and velocity in WebGL 2 with RGBA16F 3D textures, blackbody
emission, smoke self-shadow, the tone maps ACES, Linear, Reinhard and Filmic,
and the Emission and Depth AOV passes, and falls back to WebGL 1 with 8-bit
slice atlases (`?gl=1` forces it).

- **Scenes:** all ten sample presets (the eight `.ember` samples, the Particle
  Sparks CPU particle scene and **Twin Domain** with two simulation domains)
  plus **New plume**, with play, step, reset, undo and redo.
- **Editing:** node graph (drag, zoom, fit, add a linked Shape + Emitter, delete,
  drag wires) and the real parameter rows of Simulation, Emitter, Shape and
  Render nodes. Look changes come from the Render node inside the project.
- **Timeline and curves:** keyframes for volume, Emitter, Shape, Particle
  Emitter and Burst parameters (Linear, Smooth, Step, Bezier) that save in
  `.ember`; the **Curves** panel draws one row per animated channel with
  draggable keys, draggable Bezier handles, double-click add key and a key
  list; copy/paste one key (Copy/Paste buttons, Ctrl+C/V, right-click menu)
  and a right-click menu on the curve canvas (Copy, Paste, Delete,
  interpolation); snap step, loop area with playback wrap, undo/redo, and
  loop shading on the timeline.
- **Forces, particles and views:** all nine Force kinds on the volume and
  particle sprites on WebGL 2; Render, Density, Temperature and Velocity views
  plus the Emission and Depth AOV passes; orbit and zoom camera with keyed
  `camera.fov`, the enabled Camera node lens field of view and distance scale,
  and the saved camera roll, all shared by the renderer and collider gizmo.
- **Dynamic simulation domains:** every domain of the Simulation node runs in
  its own grid, cheapest first, and blends into the composite; the **Domain
  view** picker shows Composite, one domain alone or Boxes (Twin Domain is the
  sample). The choice saves in `.ember` under `web.domainView`.
- **Render settings:** **Tone map** (ACES, Linear, Reinhard, Filmic), **Gamma**
  and **AOV** (Beauty, Emission, Density, Temperature, Velocity, Depth) in the
  Render tab; they drive the viewport and the PNG frame and flipbook exports
  and save in `.ember` under `web`.
- **Export:** PNG frame (up to 1920 × 1080), PNG / half-float EXR (16-bit) /
  float EXR (32-bit) frame sequences to a chosen folder with deterministic
  `{name}_{frame:04}.{ext}` names, a `manifest.json` with FNV-1a checksums and
  the desktop scene-document hash, progress, Cancel and resume after already
  written frames (a changed scene re-renders instead of reusing old frames and
  resumed warm-up matches an uninterrupted run), using the same shared exporter
  path as the desktop app; 4 × 4 flipbook PNG, viewport clip
  through MediaRecorder, and `.ember` project save and open checked by the
  repository's project reader.
- **Solver facts and benchmark (0.48.0):** the **Status** dialog shows the
  desktop solver facts measured on 2026-12-27 (`ca68ikfvwm`: 88.0 bytes a cell
  GPU accounting, 512³ 11.00 GB device + 2.50 GB host = 13.50 GB, 768³
  37.11 GB, 128³ CPU 1/2/4 threads 173.06 / 101.47 / 74.94 ms per step), a
  **Benchmark solver here** button that runs the page's own wasm solver
  8 runs × 3 steps at the current grid and reports median, min and max ms per
  step in the same JSON shape as `openember benchmark --runs N --json`
  (`window.openember.benchmarkSolver`), and **Copy hardware report**
  (`window.openember.hardwareReport()`) with the build, wasm SHA-256, WebGL
  adapter string, grid and last benchmark.
- **Solver in a Web Worker:** playback, scrubbing and field packing run off
  the page's main thread; a 48-frame scrub at 32³ blocks the main thread for
  9.9 ms instead of 377.9 ms, and 60 frames at 48³ for 6.5 ms instead of
  1933.2 ms (check run on this VM). Upload + draw stay on the main thread.
- **Grid:** 24³, 32³, 40³, 48³, 56³, 64³, 72³, 80³, 96³, 128³ or 256³ (32³
  on desktop, 24³ on a phone by default; 32,768 cells at 32³; grids above 48³
  are slow). The ceiling is 192 bytes/cell capped at 12.5% of reported memory
  (fallback 4 GB, cap 8 GB) and the WebGL max 3D texture size; a grid over it
  is refused before allocation and the note/toast shows the bytes it needs.
  Render quality Auto/Low/Medium/High.
- **Web HDR bloom and temporal accumulation:** WebGL 2 beauty renders through
  an RGBA16F (RGBA8 fallback) post chain with bright-pass bloom and 0.8-weight
  temporal accumulation, each with a switch saved in `.ember`. Software GL
  starts both off to stay inside the interactive frame budget; hardware GL
  starts both on. See `docs/measurements/0.55.3-web.1-item3.md`.

The **Status** button in the app states what works, what is missing against
the desktop app and what is not tested yet. Missing here: the wgpu GPU solver
(128³–768³), the rest of the v0.37.0 desktop render features (volumetric
light, density self-shadow, motion blur), a per-node key list in the web
curve editor, OBJ mesh import as a solver source, MP4 through ffmpeg (the
web app refuses it with exact guidance), particle sprite sheets,
render farm, MCP server and keymap editor. All 50 remaining node kinds can be
added, edited and saved in the browser; the browser solver compiles only
Shape Transform, Blend, Modifier and Noise, Volume Mask and the particle
stream export, so the other kinds are edit/save only there. The browser VDB
export uses the compact two-grid layout (density and temperature; no velocity
grid); the desktop export writes the full selected grids. Not tested on a
hardware GPU, iOS Safari, Firefox or a physical phone.

`node web/scripts/check-web.mjs` drives headless Chromium with real pointer,
keyboard and file events: 135 checks, all passing — screenshots and the JSON
report are in [web/checks/](web/checks/report.json). See
[docs/releases/web-0.48.0-web.1.md](docs/releases/web-0.48.0-web.1.md) for the
numbers from this machine and [web/README.md](web/README.md) for the build,
the measured solver cost and the limits. The 0.40.0-web.1 numbers are kept in
[docs/releases/web-0.40.0-web.1.md](docs/releases/web-0.40.0-web.1.md).

## Download

Get the newest build from
[Releases](https://github.com/opencodepers/openember/releases/latest).

| File | Platform | What is in it |
| --- | --- | --- |
| `openember-v0.55.4-linux-x86_64.tar.gz` | Linux x86_64 | the `openember` binary, the README, the licence and the changelog |
| `openember-v0.55.4-windows-x86_64.zip` | Windows x86_64 | `openember.exe`, the README, the licence and the changelog |
| `openember-v0.55.4-macos-x86_64.zip` | macOS x86_64 | the `openember` binary, the README, the licence and the changelog |
| `openember-v0.55.4-macos-arm64.zip` | macOS arm64 | the `openember` binary, the README, the licence and the changelog |

Windows, macOS and Linux builds are attached to the release, each with a
`.sha256` file, and a `SHA256SUMS` file that lists every archive. To check a download, run
`sha256sum -c SHA256SUMS --ignore-missing` or compare the hash with the `.sha256`
file.

Unpack the file, then run the `openember` binary (`openember.exe` on Windows).
The app needs a GPU with Vulkan (Linux and Windows), Metal (macOS) or DX12
(Windows).

No build for your system yet? Build it from source, below.

---

## Why

EmberGen is the standard for real-time fire, but it is paid and closed.
OpenEmber aims to cover the parts most people use every day, in the open, with a
graph you can read and change. It is not a clone. It is a smaller tool with the
same habits.

## Run from source

You need a stable Rust toolchain, version 1.95 or newer.

```sh
git clone https://github.com/opencodepers/openember
cd openember
cargo run --release -p openember-app
```

On Linux, install the window and GPU packages first:

```sh
sudo apt-get install -y libvulkan-dev mesa-vulkan-drivers \
  libxkbcommon-dev libwayland-dev libx11-dev pkg-config
```

## Test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

## Animation and capture (0.36.0)

Keyframes on any numeric or vector parameter, in EmberGen's timeline language.
The timeline is one Primer panel, light and dark, with a transport row built
from real Octicons, collapsible parameter groups, one lane per track, diamond
keys, an add/remove key button on every row, a frame/seconds ruler, and a blue
playhead across every lane. Keys reach the next key with **linear**, **smooth**
(smoothstep) or **step** interpolation. Play, pause, scrub and loop work in the
app, and playback drives the live viewport, the solver and the look.

The **Camera** group keys `camera.position`, `camera.target` (vectors in metres
from the box centre) and `camera.fov` (degrees). **Turntable**, one click in the
timeline transport row or the viewport camera bar, writes evenly spaced camera
position keys that make a full 360° orbit over the selected timeline range.
The headless exporter samples the same camera keys, so an animated orbit renders
as it plays.

The render queue adds the **PNG + MP4** animated format: one PNG per frame plus
an H.264 MP4 when `ffmpeg` is on `PATH`, with progress, pause/resume/cancel/retry
and clear naming in `<out>/<name>/`. Without `ffmpeg` the PNG sequence and
manifest finish and the MP4 is skipped cleanly with a note on the job card and
`mp4_skipped` in JSON. The Export window lists the same format.

```sh
openember-cli key set campfire.ember sim.buoyancy 0 0.6 --interp smooth --json
openember-cli key set campfire.ember camera.position 0 "0,0.4,3.0" --json
openember-cli key list campfire.ember --json
openember-cli render animation clip.json --json
```

`key set`, `key list` and `render animation` are also MCP tools from the same
command table. The full guide is [docs/TIMELINE.md](docs/TIMELINE.md). Fresh
1440×900 captures:

![The Primer timeline panel in the dark theme with camera, simulation and render tracks, diamond keys and the playhead](assets/screenshots/ui_primer_timeline_dark_1440x900.png)

![The timeline panel in the light theme](assets/screenshots/ui_primer_timeline_light_1440x900.png)

## Render quality (0.37.0)

Version 0.37.0 turns the smoke into a lit volume and the look into one shared
recipe for the viewport and the exporter.

The **Volumetric Light** node (node library, Add menu, kind `volume_light`,
Scene → Scene) is a point or directional light that shines through the smoke:
`intensity`, `color`, `falloff`, `angle`, `position` or `direction`, and
`shadow_density`. Smoke between the light and a point casts shafts and shadows
through the plume. Up to four wired lights burn at once.

**Density self-shadow** marches the smoke's own density toward the light with
a cheap `self_shadow_steps` count (default 8). A dense plume gets a dark core
and a bright rim; thin edges stay light. The built-in presets read as a volume
instead of a flat cut-out.

**Motion blur** on animated renders uses `motion_blur` (mix), `motion_shutter`
(shutter angle, default 180°) and `motion_samples` (taps, default 4). The
viewport and the animated queue PNG/MP4 export read the same look block, and
the taps are evenly spaced with no random term, so a second run of the same
animation writes byte-identical PNGs, motion blur included.

**Tone mapping and bloom** offer `linear`, `filmic` and `aces` curves with
`exposure`, `gamma`, `bloom_strength`, `bloom_threshold` and `bloom_radius`,
applied by the viewport and the exporter from the same setting.

**Edit → Render settings…** opens one Primer panel, light and dark, with
Octicons only. It holds every field above, adds and wires a Volumetric Light
node, and every edit is one undo step (Ctrl+Z / Ctrl+Y).

```sh
openember-cli render settings project.ember --json
openember-cli render settings project.ember tonemap=filmic exposure=1.4 \
  self_shadow_steps=12 motion_blur=1.0 motion_shutter=180 motion_samples=4 \
  volume_light.kind=point volume_light.intensity=8 --json
openember-cli render animation clip.json --json
```

The first `volume_light.*` assignment adds and wires the node. `render settings`
is also an MCP tool from the same command table; existing commands are
unchanged. The full guide is [docs/RENDER.md](docs/RENDER.md). Fresh 1440×900
captures:

![The Primer Render Settings panel in the dark theme over a lit Campfire Ring render](assets/screenshots/ui_primer_render_settings_dark_1440x900.png)

![The Render Settings panel in the light theme](assets/screenshots/ui_primer_render_settings_light_1440x900.png)

![A lit render of the Campfire Ring preset with a Volumetric Light shining through the smoke, dark theme](assets/screenshots/ui_primer_lit_render_dark_1440x900.png)

![The same lit render in the light theme](assets/screenshots/ui_primer_lit_render_light_1440x900.png)

## Baseline compare and render-farm parity (0.52.0)

Version 0.52.0 makes the benchmark report comparable across runs. `openember
bench --out-dir . --runs 5 --compare docs/benchmarks/v0.51.0.json` keeps
writing `bench-report.json` and `bench-report.md`, reads the baseline before
writing the new report (keep a baseline in its own file for repeated gates;
a same-path baseline is replaced by the new report), and prints each case as `faster`, `slower` or `new`
with its signed percentage. A case stays `skipped` when either report skipped
it. A case that got slower by more than the documented
`BENCH_REGRESSION_THRESHOLD_PERCENT = 10.0` exits non-zero (exit code 1); 0.0%
counts as faster. `openember bench --help` and the MCP `bench` tool expose the
same `compare` argument, and the tool result carries the comparison object.

![The Performance panel Benchmark tab comparing against the v0.51.0 baseline in dark mode](assets/screenshots/ui_primer_bench-report_v052_dark_1440x900.png)

![The Performance panel Benchmark tab comparing against the v0.51.0 baseline in light mode](assets/screenshots/ui_primer_bench-report_v052_light_1440x900.png)

The Performance panel (J) Benchmark tab gains a baseline row with the path,
**Load baseline**, **Clear**, the loaded baseline metadata, a clear PASS/FAIL
line with both machines, and a **Compare with baseline** column in the report
table. The empty, report and running states all use Primer light and dark with
Octicon SVGs only.

Measured on **VM CPU `uw5bp8rgty`** (Ubuntu 24.04.5 LTS, AMD Ryzen 7 3800X
8-Core Processor, 4 logical threads, **no hardware GPU**; report
`docs/benchmarks/v0.52.0.json`, commit `3a19eabb5`, generated
2026-12-28T01:26:26Z, 8 runs): 256³ step 1598.713 / 1037.184 / 646.214 ms per
step at 1 / 2 / 4 threads; 512³ host memory 2560.000 MiB; viewport frame time
skipped because no GPU adapter exists; sparse 76.876 vs dense 85.645 ms per
step at 128³; VDB write 8.785 and read 4.987 ms per frame. Compare against the
stored v0.51.0 baseline in the same report: 512³ memory 0.0% faster, sparse
+0.7% slower, VDB write −16.9% faster, VDB read +11.2% slower, 256³ +11.8% /
+15.9% / +30.7% slower, viewport skipped in both. The gate therefore reports
**FAIL: 4 cases regressed more than 10.0%** and exits 1, which is what the
code is meant to do. No CPU solver code changed in v0.52.0; the stored v0.51.0
range already reached 1626.805 ms at 1 thread and 982.589 ms at 2 threads, and
this shared VM was noisy during the v0.52.0 run (raw 1-thread range 1493.804–
1985.128 ms), so the slower numbers are reported as measured and not claimed
as a solver regression or improvement. These are VM CPU numbers; no hardware
GPU number or speedup is claimed.

The same release closes the render-farm parity row: the GPU farm path uses the
shared `look_map` and `scene_map`, so Scene nodes, Scene-node look, Render and
Camera FOV, camera placement, backplate and Volume Lights reach the frame;
emitters draw particle sprites in the GPU Beauty pass and in the CPU fallback;
and the CPU fallback applies every graph Volume Force each substep and draws
emitter regional forces through the shared `openember_graph::volume_forces`
port. CLI `render`, MCP `render` and the library share one implementation;
the CPU fallback stays capped at 32³ and is not a GPU claim. See
[docs/RENDER-FARM.md](docs/RENDER-FARM.md).

The six 1440×900 captures (empty, report, running; dark and light) are listed
in [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md); see
[docs/releases/v0.53.0.md](docs/releases/v0.53.0.md) and
[docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## Force falloff shapes, collider gizmo handles and curve tools (0.55.4)

Version 0.55.4 adds three follow-ons on top of main 0.55.3 and the v0.53.0 line.

**Force falloff shapes.** Every Force node has a **Falloff shape** row: **box**
(default, old files load as box), **sphere** (radius `size[0] / 2`) and
**cylinder** along Y (radius `size[0] / 2`, height `size[1]`). The shape runs
through the shared CPU force port, the graph compiler, the GPU force uniform
and shader, and the CPU fallback used by the render farm. The viewport draws
the selected force's bounds in the accent colour, and a Turbulence Force adds a
3×3×3 noise-domain guide inside the shape. The CLI and MCP reach it through
`node set <project> <node> falloff_shape=box|sphere|cylinder`.

**Collider gizmo handles.** A selected collider keeps its centre move ring and
adds resize handles: +X, +Y and +Z extents for a box, radius for a sphere, and
radius plus Y height for a cylinder. `Collider` and `CylinderCollider` share
the handles; drags use a ray/axis intersection, clamp sizes to safe ranges, and
save in `.ember`. Colliders remain in the Node Graph outliner.

**Emitter curve tools.** The Primer Curve editor → Emitter curves tab adds
**Copy** and **Paste** on each row plus **Copy both curves** and **Paste both
curves**, **Mirror** (`max(0, 2 − value)`), **Reverse** (`1 − age`) and a
presets row: **Linear**, **Ease in**, **Ease out** and **Pulse**. The new
`curves` command in the CLI and MCP applies presets, mirror/reverse and
cross-emitter copies with `--out` and `--json`; the MCP tool is generated from
the shared command table.

**Measured VM CPU numbers.** Report `docs/benchmarks/v0.55.4.json` on the cloud
VM `rh0l6v20ah` (Intel Xeon E-2386G, 4 logical threads, 15 GiB, no hardware
GPU; software Vulkan llvmpipe LLVM 20.1.2 through Mesa 25.2.8): 256³
1917.544 / 1291.324 / 709.031 ms/step at 1 / 2 / 4 threads, 512³ memory
2560.000 MiB, sparse 102.874 ms/step at 128³, dense 79.722 ms/step, VDB
sequence write 8.442 ms/frame and read 5.206 ms/frame, viewport skipped (no
hardware GPU adapter). The shared VM was busy during the run; these are VM CPU
numbers, not a speed comparison, and no speedup is claimed.

![The Turbulence Force inspector in Primer dark with Falloff shape Cylinder, cylinder bounds and the noise guide in the viewport](assets/screenshots/ui_primer_force_falloff_shape_dark_1440x900.png)

![The Turbulence Force inspector in Primer light with Falloff shape Cylinder, cylinder bounds and the noise guide in the viewport](assets/screenshots/ui_primer_force_falloff_shape_light_1440x900.png)

![The collider box in Primer dark with move and resize handles and its inspector](assets/screenshots/ui_primer_collider_handles_dark_1440x900.png)

![The collider box in Primer light with move and resize handles and its inspector](assets/screenshots/ui_primer_collider_handles_light_1440x900.png)

![The Primer Curve editor in dark mode with curve tools and the presets row](assets/screenshots/ui_primer_emitter_curve_tools_dark_1440x900.png)

![The Primer Curve editor in light mode with curve tools and the presets row](assets/screenshots/ui_primer_emitter_curve_tools_light_1440x900.png)

The six 1440×900 captures are listed in [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md); see
[docs/releases/v0.55.4.md](docs/releases/v0.55.4.md).

## Browser parity, preview channel and merged-tree housekeeping (0.56.0)

Version 0.56.0 brings the browser app up to merged main and adds the preview
channel the roadmap asked for. The shared command table has **44 CLI commands
and 44 MCP tools**; the desktop, CLI, MCP, browser and WASM bridge stay on the
same version envelope: `openember-cli 0.56.0`, `openember-core 0.56.0`,
`openember-web 0.56.0` and the browser package `0.56.0-web.1`.

**Browser parity (real and interactive in WebGL 2).**

- **Force falloff shapes.** The Force panel edits Kind, Mode, Strength,
  Position, Size, Falloff, **Falloff shape** (box, sphere, cylinder), Inverse
  falloff and the rows for each of the nine kinds plus the channel mask. The
  Rust CPU force pass behind the browser uses the falloff shape, so switching
  box / sphere / cylinder changes the fields.
- **Collider gizmo handles.** The Collider panel edits Kind, Size or Radius,
  Position, Rotation, Open face, Thickness, Bounce, Friction, One-way,
  Kill-on-contact, Preview and colour. The viewport draws an SVG outline for
  each preview collider in the shared orbit camera; the centre ring moves a
  collider on its ground plane and the round handles resize a box (+X, +Y, +Z),
  a sphere (radius) or a cylinder (radius and Y height). Ray/axis picking uses
  the same rules as desktop, sizes clamp, a drag is one undo step, the panel
  refreshes on release, and all values save in `.ember`.
- **Emitter curve tools.** The Emission curves editor in the Emitter panel
  draws the density and temperature curves with draggable points,
  double-click add, right-click delete, per-row and both-curve Copy/Paste,
  Mirror, Reverse, Reset to 1, Add point and Linear / Ease in / Ease out /
  Pulse presets; the Rust solver samples the saved curves. Emitters also gain
  **Flame sheet**, **Sheet speed**, **Sheet height** and **Soot** rows.
- **RK4 advection.** The Simulation panel offers Semi-Lagrangian, MacCormack
  and RK4; all three run in the Rust CPU solver inside WebAssembly.
- **Scene materials, shadow catcher and HDR sky.** The Render panel chooses a
  ground material (**Studio**, **Concrete**, **Charred**), toggles **Shadow
  catcher**, and loads a Radiance `.hdr` sky by URL or bundled name
  (`sky_dusk.hdr`, copied to `dist/hdr/`). The JS port parses real Radiance
  RGBE bands and caches the image; missing and wrong-format files show clear
  errors and fall back to the gradient sky. Scene materials and HDR are real
  on WebGL 2; the WebGL 1 fallback keeps the old gradient and floor and says so.
- **WASM bridge version.** `crates/openember-web` exports
  `oe_bridge_version_ptr` / `oe_bridge_version_len` returning
  `openember-web 0.56.0`; the Status dialog and hardware report show
  `openember-web 0.56.0`, `openember-core 0.56.0` and `0.56.0-web.1`.

**Preview channel.** `.github/workflows/pages.yml` uses the composite action
`.github/actions/web-check` to build the WASM solver, run the Spectrum 2
static checks, token and literal gates and the full Chromium check before
publishing. Every main push that changes the web build publishes the stable
root <https://opencodepers.github.io/openember/>; each same-repo PR head is
published at `https://opencodepers.github.io/openember/preview/pr-<n>/`.
Closing the PR rebuilds the root and removes its preview; fork PRs are skipped.
Open previews are kept on the `preview-store` branch; the `github-pages`
environment allows `main` and `refs/pull/*/merge`.

**Measured merged-tree numbers.** `docs/benchmarks/v0.58.0.{json,md}` was
measured from the v0.58.0 release tree on the cloud VM `rh0l6v20ah` (Ubuntu
24.04.5 LTS, x86_64, Intel Xeon E-2386G at 3.50 GHz, 4 logical threads, 15 GiB
RAM, **no hardware GPU**; software Vulkan llvmpipe LLVM 20.1.2 through Mesa
25.2.8) with `openember-cli bench --out-dir /tmp/bench058 --steps 2 --runs 5`
(the report keeps the real build stamp `4744b5a73` on the release branch):
256³ step 2058.513 / 1459.584 / 805.928 ms/step at 1 / 2 / 4 threads, 512³
memory 2560.000 MiB, viewport frame time **skipped** (no hardware GPU
adapter), sparse 184.795 ms/step and dense 142.098 ms/step at 128³, VDB
sequence write 12.863 ms/frame and read 8.160 ms/frame. The VM is shared and
ranges are wide; v0.57.0 rows stay as measured and no speedup or regression
is claimed.

**Screenshots and checks.** The v0.58.0 browser check passed **178/178**
checks with zero page errors; fresh web and desktop workbench captures
(`docs/measurements/workbench-web-*.png`,
`workbench-desktop-{dark,light}-1440x900.png`) were viewed and recorded in
`docs/DESIGN_AUDIT.md` ninth pass. See
[docs/SCREENSHOTS.md](docs/SCREENSHOTS.md),
[docs/PERFORMANCE.md](docs/PERFORMANCE.md) and
[docs/releases/v0.58.0.md](docs/releases/v0.58.0.md).

## Release housekeeping, sprite force proof and folder-picker check (0.68.0)

Version 0.68.0 follows the already released 0.67.0 and closes the remaining
open proof and housekeeping gaps:

- **Release housekeeping.** Tagged `v0.66.0` at `fe480fc` with green CI and
  Pages, repaired the `v0.61.0`, `v0.62.0` and `v0.63.0` releases so each
  carries its 9 build assets and its original notes, answered the late PR
  #118 review finding with code evidence, and deleted the superseded
  `release/v0.59.0` and `shared-web-design-system` branches. `preview-store`
  is kept because the Pages workflow uses it for previews. The red main Pages
  push was the known `domain view picker` flake (Composite 376, Main 314,
  Embers 314, Boxes 128); its rerun passed without loosening the check.
- **Sprite force probe.** The v0.65.0 fix already made sprite flight read the
  live runtime emitters, forces and colliders. A new wasm engine test adds
  the force half: a particle-mode wind force with stored strength 0.05 gives
  sprite x sum 0.000457; a constant 8.0 modulator gives 3.100491 and the
  stored force stays 0.05.
- **Already shipped items.** Desktop/web VDB velocity and fuel grids with
  compression plus GIF and multi-layer EXR folder output with the shared
  manifest/resume (item 3, v0.66.0 item 4 #114), the import node kinds (item
  4, v0.66.0 item 5 #115), and web VDB import unit scale/up axis (item 5,
  v0.66.0 item 3 #113/#117) were already on `main` and were not redone.
- **Folder-picker browser check.** `web/scripts/check-web.mjs` now drives the
  real GIF folder, GIF resume and multi-layer EXR folder buttons in Chromium
  with an init-script picker that returns real OPFS
  `FileSystemDirectoryHandle`s (the first two calls share the GIF folder so
  the second click resumes; the third uses an EXR folder), then reads the
  written files and manifests back. CI passed 194/194 checks: GIF 38,085
  bytes, resumed 1 with checksum `fc0d806e0c149a43`, and three multi-layer
  EXRs of 10,141,911 bytes each with one manifest. The OS native dialog
  itself is still an owner eye-check.
- Details: [docs/releases/v0.68.0.md](docs/releases/v0.68.0.md) and
  `docs/measurements/v0.68.0-item{1..6}.md`.

## Browser mesh viewport, volume chain, AOV passes and particle export (0.70.0)

Version 0.70.0 closes six web parity gaps and the domain view picker flake:

- **Domain view picker flake fixed.** `drawNow` clears the dirty flag before
  the asynchronous field upload and restores it on error, so a worker view
  reply that lands during the upload is not dropped. The check thresholds are
  unchanged; after the fix Boxes reports 0 bright pixels (mean 12.28).
- **Particle export node parity.** The Export dialog initializes from and
  writes back to the saved Export: Particles node (filename/directory prefix,
  format, stream, one file per frame, spawn per frame, frame range, step and
  spawn range); `oe_particles_export_range` passes `spawn_range` to the shared
  desktop rows.
- **Imported OBJ meshes in the viewport.** The browser parses and retains OBJ
  triangles for the session and draws them through the render worker and
  WebGL 1/2 with the desktop placement and Rendering rows (2-triangle probe:
  6 lines, 2 triangles, mean 49.44 on vs 52.34 off).
- **Pressure and Six Point AOVs.** WebGL 2 adds modes 12 and 13 after Fuel
  (13 passes in desktop order), carried through PNG, flipbook, EXR and
  multi-layer EXR; WebGL 1 falls back to Render.
- **Volume-light shadow taps.** Web volume lights follow the desktop
  Self-shadow steps rule (0 disables, clamp 0..16, max(taps,2)); taps 0/4/8
  produced means 46.39 / 46.11 / 45.99 and three different pixel hashes.
- **Wired volume processing in the viewport.** Blur, Remap, Transform/Slice,
  Volume Remap/Blend/Blur run on a copy of the packed fields before upload up
  to 64³ (32³ fixture 111.7 ms, density sum 445.3795 -> 238.5849; browser
  Remap on/off mean 43.63 vs 44.38, again 43.63); larger grids keep the plan
  only. The pass is synchronous on the page thread, and
  Blend uses the original solver volume as second operand; these limits are
  recorded in `docs/PARITY.md`.

Release notes: [docs/releases/v0.70.0.md](docs/releases/v0.70.0.md).

## Curl/tear in binaries, desktop CPU fallback and browser domain fuel (0.69.0)

Version 0.69.0 ships the curl/tear non-quench fix from PR #130 (`d31680470`)
in release binaries, adds desktop CPU fallback without a GPU adapter and fixes
browser multi-domain emitter fuel injection:

- **Curl/tear fix.** Fresh-scene `flame_curl = 3.2`, `flame_tear = 6.0` and
  the always-active reaction band are in the built binaries; old projects load
  0/0 and the off path is bit-for-bit. The 12 viewed stills are under
  `docs/measurements/v0.69.0-*` and measured in `docs/benchmarks/v0.69.0.json`
  (same v0.68.0 method; quiet fire pixels -5.4%..+0.5% and luminance
  -1.3%..+0.4% vs off; no timing run and no speed claim).
- **Desktop CPU fallback.** `Gpu::new` retries with the software fallback
  adapter, and a software adapter (or `OPENEMBER_CPU=1`) runs the CPU
  reference solver with host-field snapshot uploads to the renderer. A clear
  theme-token banner with the Octicon alert icon says the app is running on
  the CPU and why; no adapter at all exits with a printed error. Known CPU
  limits are recorded in the release notes (zero-age smoke ramp source, Blend
  second volume not drawn, approximated collider surface feel).
- **Browser multi-domain emitter fuel.** `DomainRuntime::step_with_injection`
  takes scene-grid emitter fields and injects them into each domain at its
  bounds; the web engine passes masked fields and unmasked fuel, and
  `multi_domain_emitter_fuel_lands_in_the_emitter_domain` proves fuel lands in
  the emitter's domain only.

Release notes: [docs/releases/v0.69.0.md](docs/releases/v0.69.0.md).

## Curl and tear that shape fire without quenching it (0.68.0)

Version 0.68.0 replaces the shear quench in the thin-sheet flame solver so
`flame_curl` and `flame_tear` shape and stir the flame while it keeps burning:

- **Bounded shaping instead of quench.** The reaction band `exp(-xb²)` always
  reacts. Tear adds a bounded burn modulation (0.925..1.075) on the sheet and
  curl rate and a bounded sideways push along the rotated shear direction
  (capped at 0.25 per step); curl adds a bounded lateral pull; combined lateral
  push is clamped to ±0.25 (tear 0) or ±0.35 (tear > 0). CPU `combust_sheet`
  and GPU `sheet_combust`/`sheet_swirl` apply the same formulas; curl=tear=0
  keeps the old path bit-for-bit.
- **New fresh-scene default: 3.2 / 6.0.** `SimulationParams::default()` and the
  `scene_campfire`, `scene_plume` and `scene_column` presets now use
  `flame_curl = 3.2`, `flame_tear = 6.0` (campfire and plume shipped 0/0
  before). Smoke presets zero both, `SimParams::default()` stays 0/0, and old
  projects load 0. Reasoning is in [docs/LOOK-REVIEW.md](docs/LOOK-REVIEW.md).
- **Measured acceptance.** Frame-30 stills at 128³ and 256³ for off (0/0),
  quiet (3.2/6.0) and strong (8.0/50.0) on `scene_campfire` and
  `scene_column`, host `pfwjag8orq` (Intel Xeon E-2386G, 4 threads, 15 GiB,
  no hardware GPU), CPU reference solver + llvmpipe LLVM 20.1.2 / Mesa 25.2.8
  renderer, 640x360, 1 sample, fixed `substeps=2`. At the quiet default fire
  pixels stay within -5.4%..+0.5% and fire mean luminance within
  -1.3%..+0.4% of off, inside the stated ±10% / ±3% band. Shape changes:
  campfire 256³ plume tilt 18.65 -> 22.42 px, roughness 0.0094 -> 0.0106,
  perimeter/area 0.0404 -> 0.0453; column 128³ roughness 0.0191 -> 0.0240,
  perimeter/area 0.0716 -> 0.0924, p90 thickness 177 -> 109 px.
- **Sweep and quench point.** A 128³ sweep of 18 combinations (curl 0.8, 3.2,
  8; tear 1, 6, 12, 50; off; 4/12; 8/6; 8/50) quenches nothing: minimum fire
  count is 27736 px (column 8/6, -7.9%), brightness stays within ±0.63% of
  off. The old quench point is gone over the tested parameter range.
- **GPU parity.** `v066_flame_sheet` 2/2 and `gpu.rs` parity tests pass on
  llvmpipe software Vulkan (no hardware GPU). All 12 stills and full numbers:
  [docs/LOOK-REVIEW.md](docs/LOOK-REVIEW.md),
  `docs/benchmarks/v0.68.0.json`, [docs/releases/v0.68.0.md](docs/releases/v0.68.0.md).
  No timing run, no speedup claim. Not reached: desktop CPU fallback without an
  adapter, browser multi-domain emitter fuel injection.

## GPU sheet parity and real proofs (0.67.0)

Version 0.67.0 makes the GPU solver match the CPU solver for the thin-sheet
flame controls and replaces the carried-over look review with real stills:

- **GPU parity.** `flame_curl` (0..8, 1/s) and `flame_tear` (0..50, 1/s) run
  on the wgpu compute path (merged on `main` in v0.66.0 item 2: `sheet_outflow`,
  `sheet_swirl`, `sheet_combust`, `sheet_relax`; same formulas, units, ranges,
  clamps and defaults as the CPU solver, old path kept when both are zero).
  Its pinned 16³ test (`tests/v066_flame_sheet.rs`, tolerance 5.0e-3) measured
  density 1.788139e-7, temperature 1.430511e-6, velocity 5.960464e-8, fuel
  3.576279e-7. This release adds a 32³ `gpu.rs` parity case with tolerance
  1e-3 that measured density 1.192e-6, temperature 1.764e-5, velocity 1.974e-6
  after 8 steps, on llvmpipe software Vulkan (LLVM 17.0.6, Mesa 24.0.5, no
  hardware GPU).
- **UI states.** Solver panel, web Solver hints and both workbenches state
  that the GPU solver and CPU reference apply the same terms, and that the
  headless CPU solver and browser CPU reference solver apply them when no
  usable GPU adapter is found; the desktop app itself needs a GPU adapter.
- **Real proofs.** Frame-30 stills of `scene_campfire` and `scene_column` at
  128³ and 256³ with curl/tear on and off, rendered through the headless CLI
  and llvmpipe software Vulkan on `pfwjag8orq` (Intel Xeon E-2386G, 4
  threads, 15 GiB RAM, no hardware GPU), are in
  [docs/LOOK-REVIEW.md](docs/LOOK-REVIEW.md), with measurements in
  `docs/benchmarks/v0.67.0.json`.
- **Look finding.** The proofs use 640x360, 1 sample and fixed `substeps=2`
  instead of the adaptive preset default. Curl/tear on at 3.2/6.0 quenches
  both flames (campfire 0 fire pixels; column 0 at 128³ and 527 at 256³);
  off gives bright flames (campfire edge mean 172.67 / 245.85). Tuning tear
  down against EmberGen 288³ stays open.
- **Timing.** 256³ CPU step medians with seeded fuel and active combustion,
  curl/tear off / on at defaults: 1 thread 2711.465 / 2914.360 ms, 2 threads
  2583.526 / 2449.720 ms, 4 threads 1038.059 / 1384.583 ms. Shared-VM ranges
  overlap and the 2-thread sign flip is noise; no speedup is claimed. Details:
  [docs/releases/v0.67.0.md](docs/releases/v0.67.0.md).

## Flame look: curling sheets, bending column, smoke/fire split (0.60.0)

Version 0.60.0 adds the flame look controls (the tear quench described here was replaced in 0.68.0):

- **Thin-sheet flame solver:** `flame_curl` (0..8, 1/s) and `flame_tear`
  (0..50, 1/s) beside `sheet_thickness` (0.02..2.0 T). Curl sharpens the
  reaction band and adds a bounded baroclinic swirl that feeds buoyancy and
  vorticity confinement. In 0.60.0 shear above the tear threshold quenched the
  sheet and both defaulted 0; as of 0.68.0 tear shapes and pushes the sheet
  with bounded terms instead of quenching, and the fresh-scene default is
  3.2 / 6.0 (smoke presets and `SimParams::default()` stay 0/0). The old path
  is still kept bit-for-bit when both are 0.
- **Bending column stem:** `EmitterParams.lean_angle` (-45..45 deg) keeps the
  base on the emitter shape and leans the sampled path with a matching lateral
  velocity push. `scene_column` now uses lean 14, curl 3.2, tear 6.0 and
  split 0.9.
- **Smoke/fire separation:** `RenderParams.smoke_fire_split` (0..1) in
  `smoke_c.w` sheds up to 85% of hot-core absorption and boosts emission up
  to 3.2x before the highlight shoulder, so smoke above carries the dark body without shrouding the flame.
- **Controls:** Solver panel Sheet thickness (T), Curl strength (1/s), Tear
  threshold (1/s); Emitter panel Lean angle (deg); Render Settings Smoke/fire
  split, mirrored in the web workbench with disabled states.
- **Look review:** [docs/LOOK-REVIEW.md](docs/LOOK-REVIEW.md) has the 128³ /
  256³ side-by-side baseline images, the honest EmberGen 288³ gap and next
  steps. This VM has no Vulkan/display runtime, so no 0.60.0 still was rendered
  here and no visual or speedup claim is made. Benchmark carry-over:
  `docs/benchmarks/v0.60.0.json`. Details:
  [docs/releases/v0.60.0.md](docs/releases/v0.60.0.md).

## Solver speed and column preset (0.59.0)

Version 0.59.0 fixes issues #60 and #61 in the pressure solver, adds a fast
single-level projection switch with a pressure tolerance, adds the
`scene_column` preset with beauty and density AOV proofs, and leaves the flame
sheet tune from 0.58.0 because a sharper variant measured worse.

- **Fast projection (issue #60).** `smooth` copies `next` back after an odd
  sweep count, so the 1-sweep Fast preset and odd custom counts keep their last
  sweep. New `SimParams.fast_projection` (default false, old V-cycle path) and
  `pressure_tolerance` (default 0.05, clamp 0..10, UI 0..1): warm-started
  single-level fine-level Jacobi with early exit at the residual tolerance; the
  GPU smooths level 0 only. **Fast projection** and **Pressure tolerance** rows
  sit in the desktop Solver tab, the web Solver section and both workbenches.
  Golden hashes moved on purpose in `solver_tuning.rs`.
- **Multigrid (issue #61).** Restricted residual is `(applied + rhs) * 4` in
  the interior and boundary paths of the CPU and WGSL code, open-top
  prolongation weight 0.75, and the GPU uses coarse-first on grids 256³ and above
  with one fixed schedule per substep. Convergence on CPU 128³ 4 threads:
  residual 3.16e-2 at 1 cycle, 2.36e-3 at 4, 8.54e-4 at 8.
- **Resume identity and pixel parity.** The desktop export manifest stores the
  scene-document hash; resume rejects a changed scene. A resumed run applies
  every keyed parameter during warm-up, so its PNG frames are byte-identical to
  an uninterrupted run (`resume_checks_the_scene_hash_and_matches_uninterrupted_pixels`,
  `docs/measurements/v0.59.0-item3.md`).
- **Web keyed FOV and Camera node lens.** Keyed `camera.fov`, the enabled Camera
  node lens FOV and distance scale, and saved roll drive both the web renderer
  and collider gizmo and survive project save/load (`web/scripts/check-camera.mjs`
  13/13, `docs/measurements/v0.59.0-item4.md`).
- **Measured timings (same run, seeded field, no hardware GPU).** 128³
  1/2/4 threads: 160.6 / 113.4 / 86.9 ms fast vs 173.4 / 135.5 / 95.5 ms
  V-cycle; 256³: 1343.4 / 777.0 / 721.9 ms vs 1473.8 / 902.7 / 719.6 ms
  (no gain at 4 threads). `openember bench --steps 2 --runs 5` on
  `rh0l6v20ah` (llvmpipe): 256³ 1256.049 / 899.018 / 553.960 ms/step at
  1/2/4 threads, sparse 72.548, dense 75.897, VDB write 6.966 / read 4.324
  ms/frame, viewport skipped. The difference against the 0.58.0 report is a
  shared-VM measurement and is not claimed as a pure solver speedup. A later
  ABBA close-out run measured the projection pass beside the step
  (`docs/measurements/v0.59.0-release-timing.md`): fast was 5% faster at 128³,
  9% at 256³ 1 thread and 24% at 256³ 2 threads, and 0.9% slower at 256³ 4
  threads (no gain claimed); 512³ was killed by OOM on the 15 GiB host and is
  skipped, not estimated.
- **Flame sheets: tried and rejected.** A thinner reaction sheet (18 / 0.07,
  cooling 0.70, turbulence 4.8, detail_warp 4.0) was rendered at 128³ and cut
  the edge-gradient mean to 116.0 (bright variant) and 91.9 (preset) against
  164.1, with edge max 330.8 / 263.4 against 448.5. The 0.58.0 tune ships
  unchanged; no sharpness win is claimed.
- **`scene_column`.** New 64³ preset: dense cylinder emitter (fuel 8, temp
  1.15, upward 6.0 at rate 2.0), buoyancy 5, turbulence 0.9, wind 0.95, floor
  and dusk sky. Frame 30 at 1280x720:

![v0.59.0 column and density AOV, with 0.58.0 campfire proofs](docs/measurements/v0.59.0-comparison-sheet.png)

The beauty still shows a dense tapering column to the top edge (edge mean
85.2, max 166.0, p99 core 190, 170, 135, 0 clipped pixels); the stem is
straight to slightly leaning, not clearly bent. The density AOV differs from
the empty sky by more than 12/255 in 9.6% of pixels in the upper 65% of rows
and 7.4% of pixels in the top 15% of rows. Campfire proof numbers are unchanged from 0.58.0: edge mean
164.1 (128³) and 229.5 (256³), core p99 236, 220, 175 / 229, 227, 188, 0 / 0
clips. **Not reached:** razor-thin curling sheets, a clearly bending column
stem, hardware-GPU timings, Houdini; 128³ is still softer than the EmberGen
288³ reference. Details: [docs/releases/v0.59.0.md](docs/releases/v0.59.0.md).

## Flame sheets and smoke column (0.58.0)

Version 0.58.0 adds the reaction-sheet term to the flame solver, fixes the sky
horizon band so the configured sky colours show, moves the hot core from cream
to yellow-white and retunes `scene_campfire` and `scene_plume` for a dark
smoke shroud against a brighter blue sky.

- **Reaction-sheet term.** `SimParams.reaction_sheet` (default 0, the old
  path) adds a Gaussian burn-rate term centred at
  `ignition_temperature + 0.75` with width `sheet_thickness` (default 0.25,
  clamped 0.02..2.0) in CPU `combust` and GPU WGSL `burn_rate`. Fuel burns
  faster inside a thin temperature band. Zero strength ignores the thickness
  and keeps the old solver hashes. **Reaction sheet** and **Sheet thickness**
  rows sit in the Simulation Solver tab, the web Solver section and the
  workbench.
- **Sky band, warm core and smoke.** `raymarch.wgsl` now uses the horizon
  softness `look.scene_b.w` instead of the checker contrast, so
  `background_top` and `background_bottom` show. The hot gate is
  `vec3(2.5, 1.95, 0.95) * gate`, giving a yellow-white core. The presets use
  `smoke_coloring` with a dark grey-blue `smoke_colour`, `soot_density 10.0`,
  `smoke_density_scale 1.6`, zero smoke dissipation and emitter `soot 0.60`.
  Render Settings gains **Smoke absorption**, **Sky top** and **Sky bottom**
  rows on desktop.
- **Measured proof (software Vulkan, no hardware GPU).** 1280x720 stills from
  the shipped `scene_campfire` preset, frame 30, canonical command:

![v0.58.0 Campfire at 128³ and 256³ against v0.54.0 and the EmberGen reference](docs/measurements/v0.58.0-comparison-sheet.png)

| Metric | v0.54.0 128³ | v0.58.0 128³ | v0.54.0 256³ | v0.58.0 256³ |
| --- | ---: | ---: | ---: | ---: |
| Edge gradient mean (levels per 1% width) | 144.4 | 164.1 | 223.9 | 229.5 |
| Edge gradient max | 409.8 | 448.5 | 833.9 | 650.7 |
| Core p99 RGB | cream | 236, 220, 175 | cream | 229, 227, 188 |
| Clipped pixels | 0 | 0 | 0 | 0 |

The edge gradient beats both v0.54.0 figures. The density AOV at 128³ shows
a difference from the empty-sky background above 12/255 in 43.8% of
upper-frame pixels at frame 30 (mean deviation 20.5/255). **Not reached:** the flames are still rounded tongues, not
razor-thin curling sheets, and the smoke is a dark shroud around the flame,
not a tall stack to the top of frame. 128³ is still softer than the EmberGen
288³ reference. Details and files are in
[docs/releases/v0.58.0.md](docs/releases/v0.58.0.md).

## Remaining AOVs, OffscreenCanvas worker draw, exports and node kinds (0.57.0)

Version 0.57.0 closes the remaining browser render, export and node panel gaps
on top of the same desktop engine. The shared command table stays at **44 CLI
commands and 44 MCP tools**; the envelope is `openember-cli 0.57.0`,
`openember-core 0.57.0`, `openember-web 0.57.0` and browser package
`0.57.0-web.1`.

- **All eleven AOV passes on WebGL 2.** The Render node now has a panel with
  one button per pass in desktop order: Beauty, Emission, Density,
  Temperature, Velocity, Motion Vector, Depth, Normal, Shadow, Scattering and
  Fuel. Fuel, Normal, Motion Vector, Shadow and Scattering use the desktop
  names, hints and shader formulas (optical-depth weighted density normal and
  flow mapped to 0..1, weighted light-ray transmittance, lit smoke scattering,
  white-on-black legacy fuel) and mix with the background like desktop. The
  existing drop-down and the panel stay in step; WebGL 1 maps the extra passes
  to Render and says so.
- **OffscreenCanvas render worker.** The viewport WebGL renderer now runs in
  `web/src/render-worker.js` with its own OffscreenCanvas by default, and the
  page draws the returned ImageBitmap on the visible 2D canvas. Upload, draw,
  bloom/temporal post and sprite passes stay off the page thread; the status
  banner says which path is active. `?offscreen=0` or a browser without
  OffscreenCanvas falls back to the main-thread renderer with the reason
  shown; WebGL 1 also works in the worker.
- **Remaining exports.** PNG sequence (ZIP with real PNGs and `manifest.json`),
  single-frame scanline float32 OpenEXR (A/B/G/R), OpenVDB (density and
  temperature always, optional fuel and velocity grids, none/zip/blosc
  compression, shared Rust encoder, validated by the desktop header reader),
  GIF and multi-layer EXR folder output with the shared manifest/resume, and
  particle streams (full JSON with velocity, points JSON or CSV), each with
  the current frame, size controls where relevant and a status line. Browser
  VDB import decodes local files with the scene unit scale and up axis.
- **Remaining node kinds.** An **Add node** dialog lists all 50 remaining
  kinds in 13 groups with search and descriptions. Every kind opens a real
  schema panel (sliders, number fields, selects, toggles, colours, Reset to
  defaults), saves in `.ember` and can be wired, deleted and undone. The
  browser solver executes Shape Transform, Blend, Modifier and Noise and
  Volume Mask; the other kinds edit/save only and each panel says so.
- **Real measurements (software, no hardware claim).** In the Chromium check
  on the cloud VM `rh0l6v20ah` (SwiftShader software GL, no hardware GPU) the
  32³ campfire worker frame took 249.1 ms wall time while the longest
  main-thread timer gap was 10.3 ms (main-thread draw fallback: 287.0 ms
  frame, 4.4 ms gap); the 10-frame step+draw probe took 324.1 ms wall with a
  23.7 ms longest gap. The five new AOVs draw distinct images (mean pixel value Fuel
  10.71, Normal 12.57, Motion Vector 12.49, Shadow 11.30, Scattering 10.66 vs
  Beauty 41.94 on Twin Domain at 32³). ZIP 1,040,387 bytes / 4 frames, EXR
  3,692,491 bytes at 640×360, VDB 593,167 bytes (2 grids), particle JSON
  74,014 bytes / 480 rows and CSV 26,509 bytes / 480 rows. See
  [docs/releases/v0.57.0.md](docs/releases/v0.57.0.md).
- **Blocked and unclaimed.** Houdini round trip, real GPU timings and a
  hardware-GPU browser test remain blocked on this VM and are not claimed.

## Adaptive CFL, turbulence force and emitter curves (0.53.0)

Version 0.53.0 makes the solver time step adaptive and gives the artist direct
control of the turbulence field and of each emitter's life curve.

**Adaptive CFL substepping.** Each frame the CPU and GPU solvers measure the
peak cell velocity `v` (m/s) and choose the substep count `n = ceil(v * dt /
(cfl * cell_size))`, clamped to 1 through `max_substeps`. The stability limit
is a Courant number of 1.0: with CFL at or below 1.0 the advection distance in
one substep is at most one cell, so the scheme stays stable. The default CFL is
0.5, the value every earlier release used; CFL accepts 0.01 to 2.0 and max
substeps accepts 1 to 64. Turning **Adaptive substeps** off uses the fixed
`substeps` count. The Simulation tab shows the toggle, CFL number, max
substeps and fixed substeps; the CLI `run`, `step` and `benchmark` accept
`--adaptive-substeps`, `--no-adaptive-substeps`, `--cfl` and `--max-substeps`
(and `set` accepts the matching `key=value` pairs); the MCP tools expose the
same flags; results report `substeps_used`, `peak_velocity` and the reached
`cfl`.

**Curl-noise Turbulence Force node.** The Turbulence Force inspector and the
built-in turbulence field add **Strength**, **Frequency (1/m)** (scale is the
old metres-per-feature value and still loads; frequency wins when set),
**Time scale** (evolution time multiplier), **Animated** mode (off freezes
the seeded field at time zero) and **Octaves** (1 to 4), with the seed and
the turbulence library kept. The graph labels the node **Turbulence Force**.

**Per-emitter density and temperature curves.** Every Emitter has a
`density_curve` and a `temperature_curve`: multi-point curves over normalized
life (age 0 to 1, multiplier 0 to 2 or higher), enabled per curve, saved in
`.ember` with defaults that keep constant emission. The solver samples them at
every step for the injected density, fuel and temperature, and particle puffs
use the same multipliers. In Node Info the **Emission** tab shows both ramp
previews with **Edit** buttons; the Primer **Curve editor** gains an **Emitter
curves** tab with draggable points, double-click add, right-click delete,
**Add point**, **Reset to 1**, point value labels and the same light and dark
Primer tokens and Octicon-only controls as the rest of the window.

Measured on **VM CPU `rh0l6v20ah`** (Ubuntu 24.04.5 LTS, Intel Xeon E-2386G
3.50 GHz, 4 logical threads, **no hardware GPU**; report
`docs/benchmarks/v0.53.0.json`, commit `bec8bacf5`, generated
2026-12-29T09:23:15Z): `openember bench --runs 2 --steps 1` gives 256³ step
1242.059 / 756.143 / 532.371 ms/step at 1 / 2 / 4 threads, 512³ host memory
2560.000 MiB, viewport frame time skipped (no GPU adapter), sparse 66.880 ms
vs dense 65.305 ms per step at 128³, and VDB write 6.166 / read 3.842 ms per
frame. A separate 128³ adaptive-CFL run of `openember benchmark --backend cpu
--res 128 --runs 5 --steps 3` gave 570.408 / 285.563 / 174.761 ms/step at
1 / 2 / 4 threads with 6 substeps used of max 8, peak velocity 2.666 m/s and
reached CFL 0.439. These are VM CPU numbers, not hardware GPU numbers; the
shared VM ranges are in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

![The Simulation tab in Primer dark with Adaptive substeps on, CFL number 0.35 and Max substeps 6](assets/screenshots/ui_primer_adaptive_substeps_dark_1440x900.png)

![The Simulation tab in Primer light with Adaptive substeps on, CFL number 0.35 and Max substeps 6](assets/screenshots/ui_primer_adaptive_substeps_light_1440x900.png)

![The Turbulence Force inspector in Primer dark over the graph and viewport](assets/screenshots/ui_primer_turbulence_force_dark_1440x900.png)

![The Turbulence Force inspector in Primer light over the graph and viewport](assets/screenshots/ui_primer_turbulence_force_light_1440x900.png)

![The Primer Curve editor showing four-point density and temperature emitter curves in dark mode](assets/screenshots/ui_primer_emitter_curve_editor_dark_1440x900.png)

![The Primer Curve editor showing four-point density and temperature emitter curves in light mode](assets/screenshots/ui_primer_emitter_curve_editor_light_1440x900.png)

The six 1440×900 captures are listed in [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md); see
[docs/releases/v0.53.0-adaptive-cfl.md](docs/releases/v0.53.0-adaptive-cfl.md).

## Performance close-out kit (0.51.0)

Version 0.51.0 adds one reproducible benchmark command and report. Run
`openember bench --out-dir . --steps 2 --runs 5` on Windows, macOS or Linux
(PowerShell: `.\openember.exe bench --out-dir . --steps 2 --runs 5`) and it
writes `bench-report.json` and `bench-report.md` with the machine name, OS,
CPU, GPU, driver, commit, date and every measured number, or marks a case
`skipped` with a reason and no number. Cases: 256³ step at 1, 2 and 4 threads;
512³ host memory footprint; viewport frame time with GPU timestamps on a real
adapter; sparse vs dense at 128³; VDB sequence write and read. The MCP `bench`
tool exposes the same flags (`--out-dir`, `--steps`, `--runs`, `--only`).

The Performance panel (J) has **Profile** and **Benchmark** tabs in Primer
light and dark with Octicon SVGs only: the last report, a metadata grid, each
case with status, value and machine, a **Run benchmark** button and the empty
state “No benchmark has run yet”.

Measured on **VM CPU `uw5bp8rgty`** (Ubuntu 24.04.5 LTS, AMD Ryzen 7 3800X
8-Core Processor, 4 logical threads, **no hardware GPU**; report
`docs/benchmarks/v0.51.0.json`, commit `6df14f1b8`): 256³ step 1429.950 /
894.945 / 494.348 ms per step at 1 / 2 / 4 threads; 512³ host memory 2560.000
MiB; viewport frame time skipped because no GPU adapter exists; sparse 76.370
vs dense 85.175 ms per step at 128³; VDB write 10.568 and read 4.484 ms per
frame. Two CPU hot paths improved before/after on the same VM CPU (v0.50.0
binary A vs v0.51.0 binary B, ABBA): pressure projection 64³ 9.733 → 6.314 ms
per pass and 128³ 90.602 → 58.787 ms (−35.1% both); advection 64³ 7.030 →
6.428 ms (−8.6%) and 128³ 59.842 → 55.635 ms (−7.0%, raw ranges overlap);
whole-step CPU 1 thread 64³ 33.48 → 27.72 ms/step and 128³ 295.99 → 247.18
ms/step, 4 threads 128³ 320.40 → 275.41 ms/step. These are VM CPU numbers;
no hardware GPU number or speedup is claimed.

`docs/PERFORMANCE.md` has the exact commands for Windows, macOS and Linux,
what each case measures, the VM table with `uw5bp8rgty` named, blank rows
for Cudic's own GPU run, and the full before/after method and raw values.

![The Performance panel Benchmark tab with the measured report and skipped viewport row in dark mode](assets/screenshots/ui_primer_bench_report_dark_1440x900.png)

![The Performance panel Benchmark tab in light mode](assets/screenshots/ui_primer_bench_report_light_1440x900.png)

The six 1440×900 captures (empty, report, running; dark and light) are in
[docs/SCREENSHOTS.md](docs/SCREENSHOTS.md); see
[docs/releases/v0.51.0.md](docs/releases/v0.51.0.md).

## Solver performance pass (0.48.0)

Version 0.48.0 measures before it cuts. On the cloud VM `uw5bp8rgty` (AMD
Ryzen 7 3800X, 4 vCPU, 15 GiB, Ubuntu 24.04, llvmpipe software Vulkan, no
hardware GPU):

- **CPU pressure projection.** The red-black Jacobi sweep now uses row slices
  and peeled x boundaries with the exact same arithmetic order. Profile medians
  at 4 threads fell from 7.457 to 5.700 ms at 64³ and from 51.333 to 46.531 ms
  at 128³; 128³ raw runs overlap, so no overall speedup is claimed. 32³ sums,
  slab/in-place parity, seed determinism and the golden look/full hashes
  `0x48a7b2e9b41e16c4` / `0xef27bc9c0005b1fe` are unchanged.
- **Memory.** The existing GPU accounting test at 128³ printed **112.8 bytes a
  cell** on v0.47.0 and **88.0 bytes a cell** on v0.48.0 (-24.8 B/cell, -22.0%;
  -28.8 B/cell like-for-like with the age texture counted in both). Curl x/y/z
  and magnitude now alias the four advection scratch fields. 512³ needs
  **11.00 GiB** device plus 2.50 GiB host volume = **13.50 GiB**, which fits a
  16 GB machine only with about 2.5 GiB left for renderer, driver and OS; it
  was not run at 512³ on this VM.
- **Threads at 128³.** `openember benchmark --backend cpu --grid 128 --runs 8
  --steps 3 --json`: 1 thread 319.03 ms median (299.56–361.57), 2 threads
  198.19 ms (170.95–239.89), 4 threads 121.71 ms (93.36–163.78), speedups
  1.61× and 2.62×. The existing parallel pressure solver stays behind the
  existing `--threads` / `OPENEMBER_THREADS` setting; a fixed seed gives
  identical result bits at 1, 2 and 4 threads.
- **Benchmark command.** `openember benchmark --grid 128 --runs 8 --json`
  prints machine, device, grid, median, min, max, mean, range and every raw
  run; `--grid` is an alias of `--res` (disagreeing values error), `--runs`
  defaults to 1 (1..=100), and the old keys stay. For Cudic's GPU, run that
  exact command with no backend flag.
- **Performance panel.** The existing Performance panel (J) now shows Grid,
  Threads, Bytes a cell and 512³ solver memory above the step-time breakdown
  table, with Octicon SVG icons only and Primer light/dark tokens.
- **Re-measured for 0.48.0-web.1 on `ca68ikfvwm` (2026-12-27, 4 vCPU, 15 GiB,
  no hardware GPU):** the memory test printed 112.8 (v0.47.0 tag) and 88.0
  bytes a cell (v0.48.0; 512³ 11,806,343,168 bytes, 768³ 39,846,408,192 bytes,
  512³ + host 14,490,697,728 bytes); `benchmark --backend cpu --threads
  <1|2|4> --grid 128 --runs 8 --steps 3 --substeps 1 --json` gave medians
  173.06 / 101.47 / 74.94 ms/step (1.70× and 2.31×; 2- and 4-thread ranges
  overlap). The web Status dialog shows these numbers, and the hardware data
  guide is in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

ABBA release runs on `uw5bp8rgty` overlapped on all three workloads (CPU 64³
39.93 → 43.48 ms, CPU 128³ 220.87 → 194.94 ms, software Vulkan 32³ 18.01 →
18.09 ms; full ranges and raw runs in [docs/PERFORMANCE.md](docs/PERFORMANCE.md)),
so no overall speedup or regression is claimed. A repeat thread-scaling run
under variable shared-VM load overlapped (299.03 / 226.95 / 242.61 ms); the
cleaner first run is the table above. The 30 fps at 256³ and 60 fps
viewport boxes stay open until Cudic's hardware measures them. Six fresh
1440×900 captures were viewed before release:

![The Performance panel in dark mode with Grid, Threads, 88.0 bytes a cell, 512³ solver memory 11.0 GB and the step-time table](assets/screenshots/ui_primer_performance_dark_1440x900.png)

![The Performance panel in light mode](assets/screenshots/ui_primer_performance_light_1440x900.png)

See [docs/releases/v0.48.0.md](docs/releases/v0.48.0.md) and
[docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## Particle system parity (0.47.0)

Version 0.47.0 closes the particle parity item against EmberGen:

- **Mesh OBJ collision for particles.** A Mesh collider loads its OBJ with the
  same `openember_mesh` loader as the Import node, relative to the project
  folder, and each puff sweeps against the actual triangles with the
  collider's own Bounce, Friction and Kill on contact. The viewport draws the
  cached triangle edges as a wire shape. The collision sweep fixes the segment
  fraction test so slow and fast puffs both stop on the surface, bounce with
  restitution and slide with the right friction.
- **Sprite lighting and shadows.** Puffs are lit by the look key, ambient and
  point lights, with a **Sprite shadows** toggle and a **Shadow strength** row
  (0 to 1, default 1). Shadow strength rides in the particle depth texture's
  green channel, so the light pass and volume march use the per-emitter
  strength. Device pixel tests prove lighting, Sprite shadows, shadow strength
  and the two together change pixels.
- **Freeze and unfreeze thresholds per emitter.** The Freeze tab has **Freeze
  threshold** and **Unfreeze threshold** speed rows (m/s, default 0 = off). A
  puff slower than the freeze threshold holds its position; forces, gravity and
  drag still update its velocity until it rises above the unfreeze threshold
  and moves again. Both rows are keyable, save in `.ember`, show in the
  particle viewport, and are honoured by the Export Particles stream and the
  new CLI `export particles <project>` command (JSON or CSV, `--frame`,
  `--range`, `--stream points|full`, `--node`, `--out`).

All new controls use the Primer light/dark tokens and Octicon SVG icons only in
the existing EmberGen-style tab groups. Old `.ember` files load with today's
defaults; the golden look/full hashes and 32³ sums are unchanged. Full details,
tests, ABBA numbers on `uw5bp8rgty` and captures are in
[docs/PARTICLES.md](docs/PARTICLES.md), [docs/PERFORMANCE.md](docs/PERFORMANCE.md)
and [docs/releases/v0.47.0.md](docs/releases/v0.47.0.md).

## Render settings and AOVs (0.46.0)

Version 0.46.0 closes the render parity item against EmberGen. The Render tab
in Node Details and the floating Render Settings window gain a render settings
group (resolution, samples and quality tier), key light direction and colour,
ambient light, self-shadow reach and shadow softness, single-scatter albedo,
anisotropy and multiple scattering, variable emission intensity ramps over
temperature and density with add, move and delete stops, and Reinhard beside
Linear, ACES and Filmic tone mapping with live Render viewport preview. The ten
render AOVs — Beauty, Emission, Density, Temperature, Velocity, Motion Vector,
Depth, Normal, Shadow and Scattering — are selectable passes, each written as
its own named EXR layer with `<layer>.R/G/B/A` channels, and PNG sequences
remain available. Shadows really darken the volume and the floor; device tests
prove pixel changes for shadow strength, softness, self-shadow reach, scatter
albedo, both emission ramps and all five new AOV passes. Every field saves in
`.ember` (old files load with today's defaults), round-trips in CLI flags and
MCP tools, and is documented in [docs/RENDER.md](docs/RENDER.md). Golden hashes:
the frozen block stays `0x48a7b2e9b41e16c4` / `0xef27bc9c0005b1fe`; three new
`pack_v046()` combinations are covered by test. ABBA timings on `uw5bp8rgty`
(software Vulkan, no speed claim) are in [docs/PERFORMANCE.md](docs/PERFORMANCE.md)
and [docs/releases/v0.46.0.md](docs/releases/v0.46.0.md).

![The Render tab with the new Render settings, lighting and shadow rows, dark theme](assets/screenshots/ui_primer_render_tab_dark_1440x900.png)

![The Render tab in the light theme](assets/screenshots/ui_primer_render_tab_light_1440x900.png)

![The Render tab scrolled to Reinhard tone mapping and the emission intensity ramp editors, dark theme](assets/screenshots/ui_primer_render_ramps_dark_1440x900.png)

![The emission ramps in the light theme](assets/screenshots/ui_primer_render_ramps_light_1440x900.png)

![The Export window with all ten AOVs ticked for one EXR with all passes, dark theme](assets/screenshots/ui_primer_aov_export_dark_1440x900.png)

![The AOV export window in the light theme](assets/screenshots/ui_primer_aov_export_light_1440x900.png)

## Solver tuning (0.45.0)

Version 0.45.0 adds real controls for the pressure solve, advection and
sub-grid turbulence. The Simulation node's **Solver** tab and every domain in
the **Domain** tab share the same controls: projection quality presets **Fast**
(6 iterations, 1 sweep per level), **Balanced** (20 iterations, 2 sweeps, the
default) and **Quality** (64 iterations, 0.9 relaxation, 4 sweeps); pressure
iterations as a slider plus number field clamped to 1 through 128, with the
preset as the starting point and the user's edit kept; an advection scheme
dropdown (**Semi-Lagrangian** or limited **MacCormack**); and sub-grid
turbulence as seeded multi-octave curl noise with strength, scale and 1 to 4
octaves. Sub-grid turbulence runs before the pressure projection and stays
deterministic per seed.

The controls save in `.ember` (old files load with defaults), round-trip in
the CLI `run`, `benchmark`, `set` and `domains` commands and the MCP tools,
and are listed in [docs/MCP.md](docs/MCP.md). The full guide is
[docs/SOLVERS.md](docs/SOLVERS.md). Golden look hash `0x48a7b2e9b41e16c4` and
full look hash `0xef27bc9c0005b1fe` are unchanged; new solver golden hashes
cover the Fast, Quality, MacCormack and three-octave sub-grid paths, and a
60-step MacCormack stability check holds on a fast-moving sharp block. ABBA
release timings on `uw5bp8rgty` are in [docs/PERFORMANCE.md](docs/PERFORMANCE.md)
and [docs/releases/v0.45.0.md](docs/releases/v0.45.0.md).

![The Solver tab with a custom 48-iteration pressure count, relaxation 0.90, MacCormack advection and three sub-grid octaves, dark theme](assets/screenshots/ui_primer_solver_dark_1440x900.png)

![The Solver tab in the light theme](assets/screenshots/ui_primer_solver_light_1440x900.png)

![The Domains tab with two domains on different solver controls, dark theme](assets/screenshots/ui_primer_solver_domain_dark_1440x900.png)

![The Domains tab in the light theme](assets/screenshots/ui_primer_solver_domain_light_1440x900.png)

![The two-domain scene running with MacCormack and curl-noise sub-grid turbulence, dark theme](assets/screenshots/ui_primer_solver_running_dark_1440x900.png)

![The running two-domain scene in the light theme](assets/screenshots/ui_primer_solver_running_light_1440x900.png)

## Dynamic simulation (0.44.0)

Version 0.44.0 makes the **Simulation** node hold an ordered list of simulation
domains. Every domain has its own name, resolution and voxel size, moveable
bounds, step scale, substeps, projection quality preset, enabled toggle, seed
and blend mode against the previous domain (**Replace**, **Add**, **Max** or
**Over**). Every enabled domain advances in one frame step, cheapest first,
and the same seed and step count give the same voxel bits per domain.

The **Domain** tab in Node Details leads with the Domains list: add, duplicate,
remove, move up and move down with Octicon buttons, one row per domain with an
enabled checkbox, and the selected domain's rows under it. The viewport picker
shows **Composite**, one domain alone, or **Boxes** for all domain bounds. The
`.ember` format version is 6; old projects load silently with one `Main`
domain built from their node fields and save back with the full list. The CLI
and MCP gain `domains list` and `domains set` (`add=`, `remove=`, `duplicate=`,
`move=`, `order=` and `index.field=value`). Full guide:
[docs/SIMULATION.md](docs/SIMULATION.md); MCP reference:
[docs/MCP.md](docs/MCP.md).

Golden look hash `0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are
unchanged. Solver throughput work skips dead zero work, caches domain solvers
and buffers, composites in one pass and runs relaxation over z slabs; the ABBA
release benchmark is in [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and
[docs/releases/v0.44.0.md](docs/releases/v0.44.0.md).

![The two-domain Simulation scene in the dark theme with the viewport domain picker on Composite](assets/screenshots/ui_primer_domains_dark_1440x900.png)

![The two-domain Simulation scene in the light theme](assets/screenshots/ui_primer_domains_light_1440x900.png)

![One domain alone in the viewport, with the Domain picker on Core, dark theme](assets/screenshots/ui_primer_domain_single_dark_1440x900.png)

![One domain alone in the viewport, light theme](assets/screenshots/ui_primer_domain_single_light_1440x900.png)

![The Domains list open in Node Details with the per-domain rows and viewport picker, dark theme](assets/screenshots/ui_primer_domain_list_dark_1440x900.png)

![The Domains list open in Node Details, light theme](assets/screenshots/ui_primer_domain_list_light_1440x900.png)

![The two domains with the composite order swapped so Embers blends first, dark theme](assets/screenshots/ui_primer_domain_order_dark_1440x900.png)

![The same swapped composite order in the light theme](assets/screenshots/ui_primer_domain_order_light_1440x900.png)

## The render side (0.43.0)

Version 0.43.0 is the render side release. Every pass row in the **Render**
viewport tab has the EmberGen dropdown: **Combined**, **Motion Vector**, **Six
Point** and **Data**. The choice applies to that tab only, draws a real image
of the same simulation, and survives save, load and reopen. The exporter writes
AOV sequences beside the beauty pass for `density`, `temperature`, `fuel`,
`velocity` (RGB), `pressure` and `six-point` terms; `--aov <name>` repeats,
`--aov all` asks for every one, the MCP `render` tool has the same `aov`
argument, and `manifest.json` lists each AOV with its frame count and paths.

The **Render Settings** panel now matches EmberGen: shadows on/off with shadow
strength, self-shadow, scattering with colour and anisotropy, an emission ramp
mapped over temperature or density, a density ramp, and tone mapping with
tonemap choice, exposure and gamma. Both ramps use a small gradient editor
with four draggable stops, colour picker and position field. Defaults keep the
golden look hash `0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe`
unchanged. Full reference: [docs/RENDERING.md](docs/RENDERING.md).

![The Render tab pass dropdown on Motion Vector, dark theme](assets/screenshots/ui_primer_pass_motion_dark_1440x900.png)

![The Render tab pass dropdown on Motion Vector, light theme](assets/screenshots/ui_primer_pass_motion_light_1440x900.png)

![The Render tab pass dropdown on Six Point, dark theme](assets/screenshots/ui_primer_pass_six_dark_1440x900.png)

![The Render tab pass dropdown on Six Point, light theme](assets/screenshots/ui_primer_pass_six_light_1440x900.png)

![The Render Settings panel with the emission and density gradient editors, dark theme](assets/screenshots/ui_primer_gradient_dark_1440x900.png)

![The Render Settings panel with the emission and density gradient editors, light theme](assets/screenshots/ui_primer_gradient_light_1440x900.png)

## Navigation and keyboard parity (0.42.0)

Version 0.42.0 closes the remaining navigation and keyboard parity rows. The
Node Graph panel now has a collapsible tree of every node on its left side,
grouped the EmberGen way in **Emit**, **Forces**, **Colliders**, **Sim**,
**Render** and **Output**, with section counts, a name filter, feeder rows under
their parent, the current selection marked by an Octicon dot and the scroll
offset kept when the list rebuilds. Click a row to select and frame that node;
the list stays usable on graphs of 200+ nodes (tested on a 210-node model).

The corner minimap draws the whole graph with a viewport rectangle that shows
what the main graph is showing, updates while nodes move, and moves the view on
click or drag without changing the zoom. The graph toolbar toggles it and the
choice is saved in preferences (`show_minimap`, default on).

Node Details now filters parameter rows live across **all tabs** of the selected
node, adds a key filter (**All rows**, **Hide default values**, **Pinned rows**,
**Animated rows**; **Ctrl+K** toggles All / Animated), and an `ellipsis` menu
that resets or randomizes one row, one tab or every tab. Each action snapshots
the document once, so every tab is one undo step, and the per-row override
states survive filtering.

The three palettes are fully wired: **Ctrl+Return** opens the command palette
with every command, its Octicon, its current shortcut, fuzzy search, arrow keys
and Enter, and recent commands first; **Ctrl+P** opens the parameter palette
for the selected node only and Enter focuses that row in Node Details;
**Ctrl+Shift+O** opens the project palette with recent projects and scenes,
recent presets and the library, search and open on Enter. CLI and MCP parity
adds `openember graph tree <scene|project> [--filter <text>] [--json]` and the
matching MCP tool, listing sections, nodes, parents and parameter counts. The
palettes are UI only.

Golden look hash `0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are
unchanged at defaults. Measured before/after numbers on `uw5bp8rgty` (no
hardware GPU; software Vulkan labeled as software) are in
[docs/PERFORMANCE.md](docs/PERFORMANCE.md). See
[docs/NAVIGATION.md](docs/NAVIGATION.md) and
[docs/releases/v0.42.0.md](docs/releases/v0.42.0.md).

![The Node Graph tree with the current selection and the corner minimap, dark theme](assets/screenshots/ui_primer_tree_dark_1440x900.png)

![The Node Graph tree with the corner minimap, light theme](assets/screenshots/ui_primer_tree_light_1440x900.png)

![Node Details live search filtered across tabs with the key filter, override chips and the reset / randomize menu open, dark theme](assets/screenshots/ui_primer_details_reset_dark_1440x900.png)

![Node Details search and reset / randomize menu, light theme](assets/screenshots/ui_primer_details_reset_light_1440x900.png)

![The command palette with Octicons, shortcuts, recent commands first and a camera search, dark theme](assets/screenshots/ui_primer_command_palette_dark_1440x900.png)

![The command palette, light theme](assets/screenshots/ui_primer_command_palette_light_1440x900.png)

![The parameter palette showing the selected node's parameters with Rate x picked, dark theme](assets/screenshots/ui_primer_parameter_palette_dark_1440x900.png)

![The parameter palette, light theme](assets/screenshots/ui_primer_parameter_palette_light_1440x900.png)

## Export variations and solver tuning parity (0.41.0)

Version 0.41.0 adds a seeded **Export variations** window, Primer styled in
light and dark: choose the number of variations, which parameters vary, min/max
or step per parameter, and a seed. The full preview list shows every variation
before anything renders, and any row can be copied into the running scene as
one undo step. **Run batch** sends the plan through the existing render queue
as one batch job with one subfolder per variation and a `variations.json`
manifest that records the seed, the varied parameter values, each output path,
its byte size and FNV-1a 64 hash. The same seed gives byte-identical rows,
frames and manifests; a CLI test proves it by rendering the same plan twice
and comparing every byte.

Solver tuning has parity everywhere. The Simulation node's **Solver** tab and
every domain have **Fast**, **Balanced** and **Quality** projection presets,
the pressure iteration slider and number field, projection relaxation, the
advection scheme dropdown (**Semi-Lagrangian** / **MacCormack**) and sub-grid
turbulence strength, scale and octaves, using Primer controls and Octicon
badges only. The same fields round-trip in scene JSON, the `set` command and
the CLI and MCP `run` and `benchmark` flags (`--projection`,
`--pressure-iterations`, `--projection-relax`, `--advection`,
`--mac-cormack`, `--no-mac-cormack`, `--subgrid-strength`,
`--subgrid-scale`, `--subgrid-octaves`). CLI and MCP add
`openember variations plan` and `openember variations run`. Golden look hash
`0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are unchanged at
default tuning. Measured before/after numbers on `uw5bp8rgty` (no hardware
GPU; software Vulkan labeled as software) are in
[docs/PERFORMANCE.md](docs/PERFORMANCE.md). See
[docs/VARIATIONS.md](docs/VARIATIONS.md), [docs/SOLVER.md](docs/SOLVER.md) and
[docs/releases/v0.41.0.md](docs/releases/v0.41.0.md).

![The Export variations window in the dark theme with seed, count, varied parameter axes and the full preview list](assets/screenshots/ui_primer_variations_dark_1440x900.png)

![The Export variations window in the light theme](assets/screenshots/ui_primer_variations_light_1440x900.png)

![The Simulation node Solver tab in the dark theme with projection presets, iterations, MacCormack and sub-grid turbulence rows](assets/screenshots/ui_primer_solver_dark_1440x900.png)

![The Simulation node Solver tab in the light theme](assets/screenshots/ui_primer_solver_light_1440x900.png)

## Oscillators, modulators and parameter overrides (0.40.0)

Version 0.40.0 adds an **Oscillator** node with six shapes (`sine`, `triangle`,
`saw`, `square`, `noise`, `constant`), rate in Hz, amplitude, offset and phase
that can drive **any animatable numeric parameter of any node** through a
node-and-parameter target, not a fixed list. A **Modulator** node reads any
animatable numeric parameter from another node and remaps it onto a target
parameter with an input range, output range, response curve and clamp; the
remap runs at every solve step, so the driven parameter changes while the graph
solves. Oscillator and legacy modulator write targets keep working alongside the
generic path. Scene JSON saves oscillator and modulator nodes and links, the
generic targets and the override state and pinned values; old scene and preset
files still load with defaults.

Node Details shows every numeric row's override state with a small Octicon
badge: **none** (circle), **timeline** (diamond), **pinned** (pin) or
**modulated** (graph). Right-click a badge or row menu to set any state;
pinned values win per row over keys and modulation, and **Reset override and
value** clears the row in one click. The new unused **Ctrl+Shift+K** hotkey
(`pin_parameter`) pins or unpins the last clicked Node Details row and is
documented in [docs/HOTKEYS.md](docs/HOTKEYS.md). Light and dark 1440×900
captures: `assets/screenshots/ui_primer_modulators_{dark,light}_1440x900.png`
and `ui_primer_overrides_{dark,light}_1440x900.png`. The golden look hash
`0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are unchanged, and a
scene without generic modulation takes the exact v0.39.0 path. Measured
modulators-off/on CPU numbers at 64³ and 128³ on `uw5bp8rgty` (no hardware GPU;
no hardware-GPU claim) are in [docs/MODULATORS.md](docs/MODULATORS.md),
[docs/PERFORMANCE.md](docs/PERFORMANCE.md) and
[docs/releases/v0.40.0.md](docs/releases/v0.40.0.md).

## Profiling and solver performance (0.39.0)

Version 0.39.0 measures frames before it speeds them up. A profiler in
`openember-core` records ten passes (advection, buoyancy/forces, vorticity,
pressure projection, density, temperature/combustion, self-shadow, particles,
volume raymarch and UI draw) into a 240-frame ring and a capture, with
min/median/mean/p95/max aggregates, a 30-frame steady-state skip, a frame
budget with over-budget warnings, and a JSON report with schema version 1.
`openember profile --frames 120 --json` and `--export openember-profile.json`
print and write the same report headlessly, and the MCP `profile` tool comes
from the shared command table. The **J** hotkey toggles the Primer Performance
panel and its capture ([docs/HOTKEYS.md](docs/HOTKEYS.md)); the panel has a
budget bar, per-pass table with 120-frame sparklines, aggregate rows, warning
badges, capture controls, export and a budget field. Light and dark 1440×900
captures: `assets/screenshots/ui_primer_profiler_{dark,light}_1440x900.png`.

The solver now runs its worker pool over borrowed slab tasks with no per-pass
boxes and no per-frame allocations (proven by a counting-allocator test: 0
allocations in a steady-state 64³ 4-thread frame), caches prolongation weights
and keeps 4× finer slabs for work stealing. An opt-in CPU pressure warm start
and residual convergence control report V-cycles and residual; the default
one-cycle path stays unchanged and the opt-in stays off by default because it
changes the pressure initial guess. Before/after per-pass numbers at 64³ and
128³ on `uw5bp8rgty` (CPU release, median after warm-up; GPU figures are
software Vulkan only, no hardware GPU is claimed) are in
[docs/PERFORMANCE.md](docs/PERFORMANCE.md) and
[docs/releases/v0.39.0.md](docs/releases/v0.39.0.md). Golden look hash
`0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are unchanged, and the
animated-frame second-run test remains byte-identical. Full details are in
[docs/PROFILER.md](docs/PROFILER.md).

## Animation curves and timeline polish (0.38.0)

Version 0.38.0 makes the timeline an animation editor. **Curves** (or the
backtick key) opens the Primer **Curve editor** window under the timeline,
light and dark, with one row per animated channel. Drag keys on X (time) and
Y (value), drag round **Bezier handles** for the new `bezier` interpolation,
and right-click a row for **Add key here**, **Add key at playhead**, **Delete
key**, **Set interpolation** (`linear`, `smooth`, `step`, `bezier`), **Reset
Bezier handles** and **Fit view**. Every drag and menu action is one document
undo step, the same grouping as the rest of the app.

The left pane is the **editable key list** for the node picked in the timeline
tree (every animated path when none is picked): frame, value and interpolation
fields, a jump button that moves the playhead to the key and selects it, and a
delete button.

The timeline panel adds **Snap** (on by default) with an optional snap step in
frames, **Fit keys**, **Reset zoom**, zoom and pan (buttons, Ctrl+wheel and
Shift+wheel), a **loop area** with draggable in/out marks on the ruler, previous
and next key buttons, and **Maximize** for a fullscreen timeline panel. Space
plays and pauses, R resets, Z steps one frame, Left and Right jump between
keys, L toggles loop and Shift+F switches the clock between frames and seconds;
the full list is in [docs/HOTKEYS.md](docs/HOTKEYS.md).

```sh
openember-cli key set project.ember sim.buoyancy 30 3.2 --interp bezier \
  --handle-in "-9,0.15" --handle-out "11,0.9" --json
openember-cli key edit project.ember sim.buoyancy 30 --new-frame 36 --value 3.4 --json
openember-cli key remove project.ember sim.buoyancy 36 --json
openember-cli key list project.ember --json
openember-cli timeline show project.ember --json
openember-cli timeline edit project.ember --loop-in 15 --loop-out 105 \
  --snap on --snap-step 5 --time-display seconds --json
```

All commands are also MCP tools from the shared command table and print
`--json`; existing commands are unchanged. Golden look hash
`0x48a7b2e9b41e16c4` and full look hash `0xef27bc9c0005b1fe` are unchanged,
and an animated render stays byte-identical on a second run. The guide is
[docs/TIMELINE.md](docs/TIMELINE.md); measured numbers are in
[docs/releases/v0.38.0.md](docs/releases/v0.38.0.md). Fresh 1440×900 captures:

![The Primer curve editor in the dark theme with the key list, Bezier handles, keys and the timeline below](assets/screenshots/ui_primer_curve_editor_dark_1440x900.png)

![The curve editor in the light theme](assets/screenshots/ui_primer_curve_editor_light_1440x900.png)

## Features

- **Force falloff shapes, collider gizmo handles and curve tools, 0.55.4.** Every Force node gains `falloff_shape` with `box` (default, old files unchanged), `sphere` (radius `size[0] / 2`) and `cylinder` along Y (radius `size[0] / 2`, height `size[1]`), wired through the shared CPU force port, graph compiler, GPU force uniform/shader and CPU fallback; the viewport draws shaped bounds and a 3×3×3 noise-domain guide for Turbulence Force, the Force panel has a Falloff shape picker, and CLI/MCP `node set` writes it. Selected colliders gain draggable move and resize handles (+X/+Y/+Z extents for a box, radius for a sphere, radius and Y height for a cylinder) shared by Collider and CylinderCollider, with ray/axis picking and clamped sizes. The emitter Curve editor adds per-row and both-curves Copy/Paste, Mirror, Reverse and Linear/Ease in/Ease out/Pulse presets, and the new `curves` command in the CLI and MCP applies presets, mirror/reverse and cross-emitter copies with `--out` and `--json`. Six viewed 1440×900 captures dark and light; measured VM CPU report `docs/benchmarks/v0.55.4.json` on `rh0l6v20ah`: 256³ 1917.544 / 1291.324 / 709.031 ms/step at 1/2/4 threads, 512³ memory 2560.000 MiB, sparse 102.874 ms/step at 128³, dense 79.722 ms/step, VDB 8.442 / 5.206 ms/frame, viewport skipped (no hardware GPU); shared VM busy, no speedup claim. See [docs/releases/v0.55.4.md](docs/releases/v0.55.4.md).
- **Adaptive CFL, turbulence force and emitter curves, 0.53.0.** Adaptive CFL substepping picks each frame's substep count from peak velocity and cell size, capped by max substeps, with the toggle, CFL number and max substeps in the UI, CLI (`--adaptive-substeps`, `--no-adaptive-substeps`, `--cfl`, `--max-substeps`) and MCP; stability holds for CFL at or below 1.0 and the default is 0.5. The Turbulence Force node adds Frequency (1/m), Time scale, Animated mode and Octaves beside strength and seed. Every emitter gains editable multi-point density and temperature curves over normalized life, sampled by the solver and particle spawns, saved in `.ember` and edited in the Primer curve editor with Octicons only. Measured VM CPU report `docs/benchmarks/v0.53.0.json` on `rh0l6v20ah`: 256³ 1242.059 / 756.143 / 532.371 ms/step at 1/2/4 threads, 512³ memory 2560.000 MiB, sparse 66.880 ms/step at 128³, VDB 6.166/3.842 ms/frame, viewport skipped (no GPU); 128³ adaptive CFL 570.408 / 285.563 / 174.761 ms/step with 6 substeps used. Six viewed 1440×900 captures; see [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and [docs/releases/v0.53.0.md](docs/releases/v0.53.0.md).
- **Item 4: RK4 advection, flame sheets and soot columns.** Shared RK4 advection runs in the CPU solver and desktop GPU shader (velocity RK4, scalars on the same RK4 displacement, step coefficient k capped at 0.5 per substep and each RK4 stage/sample clamped within one cell of the source cell). Emitters have `flame_sheet`, `sheet_speed`, `sheet_height` and `soot` controls saved in `.ember`; proof project `assets/proofs/flame-sheet-soot.ember` renders frame 30 at 128³ on software Vulkan in CI. See [docs/measurements/0.55.3-desktop.1-item4.md](docs/measurements/0.55.3-desktop.1-item4.md).
- **Item 5: scene materials and camera tools.** Ground materials have three selectable presets (`Studio`, `Concrete`, `Charred`), saved in `.ember` on the Render node. The shadow catcher floor is invisible in the beauty render and keeps only the volume shadow over the sky. The Sky HDR slot loads a Radiance `.hdr` file (real RGBE reader) and reports a clear error for a missing file or wrong format. The viewport rotation gizmo draws three token-coloured rings around the volume and ring drags orbit the camera with the same sensitivity and pitch clamp as left-drag orbit. Proof: `docs/measurements/workbench-desktop-materials-1440x900.png` (Scene rows, HDR load, rotation rings), `docs/measurements/scene-materials-f30-128.png` (shadow-catcher beauty, frame 30, 128³, software Vulkan CI) and `docs/measurements/0.55.3-desktop.2-item5.md`.
- **CI preset count and 128³ proof stills.** The web build fails if the `.ember` preset index does not match the repo presets (8 samples, `particle-sparks`, `twin-domain`; 10 total). CI job `proof-stills-128` renders 128³ Campfire Night and Dusk Smoke frame-30 stills at 1280×720 on software Vulkan and keeps them as artifact `proof-stills-128`.
- **Design system: Node Info and web panels on the shared primitives.** Crop 27 moved the desktop Node Info panel onto `controls::tabs_with_trailing`, `controls::filter_field`, `primitives::section_action`, `primitives::field_row_wide`, `primitives::slider_field_actions`, `primitives::text_line` and `controls::segmented`; CI `workbench-shots` captures the desktop workbench. The web app panels now consume the shared `vendor/openember-tokens.css` and `src/primitives.css` with generated buttons, tabs and fields on the primitive classes; static Spectrum 2 and literal gates pass.
- **Web solver above 64³, HDR bloom and temporal accumulation.** The web engine checks 192 bytes/cell against the device ceiling (12.5% of reported memory, fallback 4 GB, cap 8 GB, plus the WebGL max 3D texture size) before allocating and refuses with the needed byte count in the UI note and toast. Grids 72³–256³ are offered (24³–48³ practical); a 72³ worker step measured 362.7 ms on software GL. WebGL 2 beauty uses an RGBA16F/RGBA8 post chain with bright-pass bloom and 0.8-weight temporal accumulation, each with a saved `.ember` toggle; the proof still is `docs/measurements/web-hdr-bloom-temporal.png`, 146/146 browser checks passed on CI. See [docs/measurements/0.55.3-web.1-item3.md](docs/measurements/0.55.3-web.1-item3.md).
- **VDB unit scale and Z-up, issue #4.** `export vdb` and the `vdb` read/write command accept `--unit-scale <metres per VDB unit>` (default `1.0`) and `--up-axis y|z` (default `y`). Z-up swaps Y and Z in grid dimensions, indices and velocity. Unit scale divides the stored voxel size (`cell_size / unit_scale`), and reading with the same settings restores the original grid, cell size and cells. The desktop Export panel adds **Unit scale** and **Up axis** rows in the VDB section, saved in `.ember` as `vdb_unit_scale` and `vdb_up_axis`; older projects default to `1.0` and `y`. The MCP tools expose `unit-scale` and `up-axis` arguments. For Unreal Engine, use `--unit-scale 0.01 --up-axis z`; the file is then in centimetres with Z up. A round-trip test writes an 8×12×6 grid at unit scale `0.01` with Z-up and asserts the grid, cell size, values and velocity come back unchanged. See [docs/VDB.md](docs/VDB.md).
- **Baseline compare and render-farm parity, 0.52.0.** `openember bench --compare base.json` (MCP `bench` argument `compare`) reads a stored baseline before writing the new report, classifies each case as faster, slower or new with its signed percentage, skips a case when either report skipped it, and exits 1 when a case got slower by more than the documented 10.0% threshold. The Performance panel Benchmark tab has a baseline path row, **Load baseline** / **Clear**, a **Compare with baseline** column and a clear PASS/FAIL line. The render farm GPU path now uses the shared `look_map` and `scene_map` for Scene-node look, camera FOV and placement, backplate and Volume Lights; particle sprites draw in the GPU Beauty pass and the CPU fallback; and the CPU fallback applies every graph Volume Force each substep through the shared `openember_graph::volume_forces` port. Measured VM CPU report `docs/benchmarks/v0.52.0.json` on `uw5bp8rgty`: 1598.713 / 1037.184 / 646.214 ms/step at 1/2/4 threads, sparse 76.876 ms/step, VDB 8.785/4.987 ms/frame; compare against `docs/benchmarks/v0.51.0.json` reported 4 cases slower by more than 10.0% and exited 1, with no CPU solver change and noisy shared-VM ranges. See [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and [docs/releases/v0.53.0.md](docs/releases/v0.53.0.md).
- **Performance close-out kit, 0.51.0.** `openember bench` and MCP `bench` write `bench-report.json` and `bench-report.md` with measured-or-skipped cases: 256³ step at 1/2/4 threads, 512³ host memory, GPU viewport frame time (skipped on this VM), sparse vs dense, VDB sequence write/read. The Performance panel has Primer **Profile** and **Benchmark** tabs with a **Run benchmark** button, empty state and report table. Measured VM CPU numbers (report `docs/benchmarks/v0.51.0.json`, `uw5bp8rgty`): 1429.950 / 894.945 / 494.348 ms/step, 2560.000 MiB, sparse 76.370 vs dense 85.175 ms/step, VDB 10.568/4.484 ms/frame. CPU hot paths: pressure projection −35.1% per pass at 64³ and 128³, advection −8.6% at 64³ and −7.0% at 128³ (overlapping ranges), whole-step CPU −17.2% at 64³ and −16.5% at 128³ 1 thread. No hardware GPU claim. See [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and [docs/releases/v0.51.0.md](docs/releases/v0.51.0.md).
- **Houdini round trip and volume polish, 0.50.0.** A numbered `.vdb` sequence loads as one VDB Import node with a frame range and playback, is scrubbable in the viewport and feeds the solver as a density, temperature or fuel source. Field mapping chooses which imported grid drives each field; nearest and trilinear resampling place a foreign voxel size onto the scene grid by its own voxel size in metres; union, add and max compose the import with the live simulation volume. The Primer inspector shows file sequence, field mapping, resample mode, composition and frame controls with Octicons in light and dark. `import vdb` gains `--sequence`, `--frames`, `--remap` and `--composite` in the CLI and MCP. Every frame of a three-frame 32³ fireball sequence with all four grids (1,377,281 / 1,377,281 / 1,481,777 bytes, 0.0675 m voxel) was read by OpenVDB 14.0.0 Python and imported by Blender 4.5.3 LTS with matching numbers. The Houdini kit ships in [docs/houdini/](docs/houdini/README.md); Houdini is not installed in this VM, the kit is not run and no Houdini claim is made until Cudic runs it. See [docs/VDB.md](docs/VDB.md) and [docs/releases/v0.50.0.md](docs/releases/v0.50.0.md).
- **Volume export and import, 0.49.0.** One OpenVDB file per frame, one grid per selected field: `density`, `temperature`, `fuel` (32-bit float fog volumes) and `velocity` (32-bit vector grid), with the scene voxel size and transform recorded. `openember export vdb <scene> --frames 0..120 --fields density,temperature,fuel --out out/` and the export dialog **Fields** checkboxes, frame range and **Destination folder** choose the frame range, fields and folder; unticked fields or a bad range show a clear error and disable Start. A `.vdb` loads as a VDB Import source node, shows in the viewport and seeds density or temperature with Scale, Threshold and Position offset; density and temperature grids are used, fuel and velocity are decoded and reported, and other grids are listed and ignored. `import vdb` inspects a file or adds the node to a project in the CLI and MCP. Real-file proof: a 32³ frame 2 fireball export (1,481,777 bytes, four grids) read by OpenVDB 14.0.0 Python and imported by Blender 4.5.3 LTS with matching names, dimensions, voxel size, active voxels, bounds and ranges; Houdini was not available in the VM and is not claimed. See [docs/VDB.md](docs/VDB.md) and [docs/releases/v0.49.0.md](docs/releases/v0.49.0.md).
- **Solver performance pass, 0.48.0.** CPU profile and landed row-sliced pressure Jacobi (64³ pressure 7.457 → 5.700 ms profile median), GPU memory cut 112.8 → 88.0 bytes/cell at 128³ with curl aliased onto advection scratch and all four field textures counted, 512³ 11.00 GiB device + 2.50 GiB host = 13.50 GiB, real 128³ 1/2/4-thread scaling 319.03 / 198.19 / 121.71 ms per step (1.61× / 2.62×), `openember benchmark --grid 128 --runs 8 --json` with machine, device, median and range, and Performance panel rows for Grid, Threads, Bytes a cell and 512³ solver memory with Octicon SVGs in Primer light/dark. Golden hashes, 32³ sums and seed determinism unchanged; ABBA ranges overlap and no overall speed claim is made; 30 fps at 256³ and 60 fps viewport remain open for Cudic's GPU. See [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and [docs/releases/v0.48.0.md](docs/releases/v0.48.0.md).
- **Navigation and keyboard parity, 0.42.0.** Collapsible Node Graph tree grouped by EmberGen sections with counts, filter, feeder rows, selection and framing and kept scroll; corner minimap with viewport box, click/drag navigation and a saved preference; Node Details live all-tab search, key filter and one-row / one-tab / every-tab reset and randomize as one undo step; command palette (Ctrl+Return, fuzzy, recent first, Octicon and shortcut), parameter palette (Ctrl+P) and project palette (Ctrl+Shift+O); `graph tree` text and JSON in the CLI and MCP; new `docs/NAVIGATION.md`. See [docs/NAVIGATION.md](docs/NAVIGATION.md) and [docs/releases/v0.42.0.md](docs/releases/v0.42.0.md).
- **Export variations and solver tuning parity, 0.41.0.** Seeded Export variations window (count, varying parameters, min/max or step per axis, full preview list, copy one variation to the scene as one undo step), one render-queue batch job with one subfolder per variation and a JSON manifest (seed, parameter values, output paths, hashes), byte-identical output for the same seed proven by test, projection presets Fast/Balanced/Accurate, pressure iterations, MacCormack advection and sub-grid turbulence in the Simulation Solver tab and Node Details with Octicon badges, scene JSON round trip, and `variations plan`, `variations run` plus solver flags on `run` and `benchmark` in the CLI and MCP. See [docs/VARIATIONS.md](docs/VARIATIONS.md), [docs/SOLVER.md](docs/SOLVER.md) and [docs/releases/v0.41.0.md](docs/releases/v0.41.0.md).
- **Oscillators, modulators and parameter overrides, 0.40.0.** Six-shape Oscillator driving any numeric node parameter, Modulator reading a parameter and remapping it with range, response curve and clamp every solve step, four Node Details override states with Octicon badges and per-row pinned values, scene JSON round-trip and old-file compatibility, the Ctrl+Shift+K pin hotkey, measured modulators-off/on numbers, and fresh light/dark 1440×900 captures. See [docs/MODULATORS.md](docs/MODULATORS.md) and [docs/releases/v0.40.0.md](docs/releases/v0.40.0.md).
- **Animation curves and timeline polish, 0.38.0.** A Primer curve editor under the timeline with one row per animated channel, draggable keys on X and Y, Bezier interpolation with draggable handles, a right-click menu (add, delete, interpolation, fit view) and undo grouping; an editable per-node key list with jump to key; snap on by default with a step, fit keys, reset zoom, zoom and pan, loop area in/out, previous/next key and fullscreen timeline; Space, R, Z, Left, Right, L and Shift+F hotkeys. CLI and MCP add `key edit`, `key remove`, `timeline show` and `timeline edit`, Bezier handles on `key set`, and full `--json` output. No render or simulation change: the golden look hash `0x48a7b2e9b41e16c4` and full hash `0xef27bc9c0005b1fe` are unchanged. See [docs/TIMELINE.md](docs/TIMELINE.md) and [docs/releases/v0.38.0.md](docs/releases/v0.38.0.md).
- **Render quality: volumetric light, self-shadow, motion blur, bloom and tone mapping, 0.37.0.** A Volumetric Light node (point or directional) shines through the smoke with named fields for intensity, colour, falloff or angle, position or direction and shadow density; up to four wired lights. Density self-shadow with a cheap `self_shadow_steps` count darkens thick smoke from the inside. Motion blur uses shutter angle and sample count in both the viewport and the animated queue PNG/MP4 export, with evenly spaced taps so a second run is byte-identical. Linear, filmic and ACES-style tone mapping with exposure, gamma and bloom. One Primer Render Settings panel (light and dark, Octicons only) edits everything and is wired to undo/redo. CLI and MCP add `render settings` with `--json` read and write of every field, used by `render` and `render animation`; existing commands are unchanged. The golden look hash `0x48a7b2e9b41e16c4` is unchanged and the full look hash moved deliberately to `0xef27bc9c0005b1fe`. See [docs/RENDER.md](docs/RENDER.md) and [docs/releases/v0.37.0.md](docs/releases/v0.37.0.md).
- **Animation and capture: keyframes, camera turntable and PNG + MP4 queue job, 0.36.0.** Scalar and vector keys on any numeric or vector parameter with linear, smooth and step interpolation; one Primer timeline panel (dark and light) with tracks, diamond keys, an add/remove key button per row, a frame/seconds ruler, current time, duration, fps and a playhead; play, pause, scrub and loop drive the live viewport. Camera position, target and field of view keys plus a one-click Turntable that adds a full 360° orbit over the timeline range. The render queue adds a PNG + MP4 animated job (one PNG per frame plus an H.264 MP4 through ffmpeg, skipped cleanly when ffmpeg is missing) with progress, pause/resume/cancel/retry and `<out>/<name>/<name>_0000.png` naming. CLI and MCP add `key set`, `key list` and `render animation`, all with `--json`. Tests prove keyed values match samples at every key time and animated frames are byte-identical on a second run. See [docs/TIMELINE.md](docs/TIMELINE.md) and [docs/releases/v0.36.0.md](docs/releases/v0.36.0.md).
- **Workbench: Project Manager, preset library and EmberGen hotkeys, 0.35.0.** The Project Manager window (File → Project Manager…, Ctrl+Shift+O) lists recent `.ember` projects and `.json` scenes with a rendered thumbnail, name, size, kind and modified date, plus New, Open, Save, Save As, Rename, Duplicate, Delete with confirm and search; the list persists between runs. The preset library window shows every built-in preset and every shipped example in one searchable, source-filtered list, each card with a thumbnail rendered from the preset, its name and a one-line description, and loads it into the current document in one action. Ctrl+S save, Ctrl+Shift+S save as, Ctrl+O open, Ctrl+N new, Ctrl+Shift+O open recent, Ctrl+Z undo, Ctrl+Y or Ctrl+Shift+Z redo, with whole-document undo covering parameter edits, node add/remove/connect and preset loads and one slider drag as one step; Ctrl+/ opens a small Octicon help dialog built from the single hotkey table. CLI and MCP add `open`, `save`, `recent list` and `preset load <name>`. See [docs/PROJECTS.md](docs/PROJECTS.md), [docs/HOTKEYS.md](docs/HOTKEYS.md) and [docs/releases/v0.35.0.md](docs/releases/v0.35.0.md).
- **Render queue, 0.34.0.** A persistent render queue shared by the app, the CLI and MCP. Jobs hold a project or scene, an inclusive frame range, an output folder, a name, a pixel size and fps, and write PNG sequence, PNG flipbook or MP4 under `<out>/<name>/` with a manifest. Edit → Render queue… opens a Primer window with Octicons, light and dark, an empty state, progress bars, per-job Pause/Resume/Cancel/Retry and a clear failed-frame message; jobs survive a restart in a small job file. CLI and MCP share the same names: `queue add`, `queue list`, `queue start`, `queue status`, `queue cancel`, all with `--json`. The node-parity ledger closes all 13 remaining known differences (0 remain). See [docs/releases/v0.34.0.md](docs/releases/v0.34.0.md).
- **Browser app, 0.28.0-web.1.** <https://opencodepers.github.io/openember/> runs the repo's CPU reference solver and graph compiler as WebAssembly (new `openember-web` crate) with a WebGL 2 / WebGL 1 volume viewport and the Primer workspace: all eight samples and New plume, graph and parameter editing with undo/redo, PNG frame, flipbook, clip and `.ember` save/open. See [Try it in your browser](#try-it-in-your-browser) and [web/README.md](web/README.md).
- **Linked Shape particle spawns, 0.28.0.** A Particle Emitter now births its puffs from the Shape node wired into its Shape pin: any primitive (Box, Sphere, Cylinder, Cone, Torus, Plane, Capsule) or resolved mesh surface, with the shape's position, rotation and scale, on the surface or in the volume per Spawn on surface. Without a linked Shape the old Spawn shape fallback runs unchanged. The Shape tab shows the linked Shape's name and hides the unused fallback rows.
- **Force Mode and full particle force math, 0.28.0.** Every Force node has EmberGen's **Mode** row: **volume**, **particles** or **volume and particles** (default; old files read as both). The solver skips particles-only forces and the particle flight skips volume-only forces. Line, Toroidal, Vector Field and Vorticles now run the solver's real math on puffs (segment and ring falloff, fixed seeded value-noise direction, seeded hashed vorticles). See [docs/PARTICLES.md](docs/PARTICLES.md).
- **Live channel preview, 0.28.0.** The Preview tab shows live front max projections of the solver volume as Density, Temperature and Velocity tiles beside the export card, with channel toggles and the measured maximum of each channel. New screenshots: `assets/screenshots/ui_primer_preview_dark_1600x1200.png` and `ui_primer_preview_light_1600x1200.png`.
- **Measured speed and Statistics window, 0.33.0.** The CPU reference solver uses a persistent worker pool across every grid pass (advection, forces, curl/vorticity/confinement, turbulence, sub-grid, divergence, red-black Jacobi with both colours per dispatch, restriction, prolongation and gradient subtraction) and one `sin_cos` per turbulence cell. On host `uw5bp8rgty` (4 vCPU AMD Ryzen 7 3800X, software Vulkan) at 4 threads and fixed 8 substeps, per-step time is 2.36× faster at 64³ (233.71 → 98.94 ms) and 2.08× faster at 128³ (1727.02 → 829.00 ms) than v0.32.0; 32³ is 2.25× (40.40 → 17.96 ms). Thread scaling (1/2/4): 64³ 243.15 / 170.58 / 120.61 ms, 128³ 2003.16 / 1449.72 / 991.70 ms. Golden look hash `0x48a7b2e9b41e16c4` and 32³ sums `2392.1367 / -44307.55` are unchanged. New Edit → Statistics… window shows live measured step time, grid size, threads and more; captures `assets/screenshots/ui_primer_statistics_{dark,light}_1440x900.png`. CLI: `benchmark --backend cpu --threads N --out file.json`; CI records the benchmark regression JSON. The GPU solver is unchanged and no hardware GPU timing is claimed. See [docs/releases/v0.33.0.md](docs/releases/v0.33.0.md).
- **Split Volume Processing nodes and mesh velocity gate, 0.32.0.** The merged Blur, Remap, Transform and Blend nodes stay as they were; four new EmberGen-style nodes labelled `Volume Processing: Blur`, `Remap`, `Transform` and `Blend` carry the full Post Process, Post Modulation, Transform + Slicing Mask, and Blend mode/channel parameter sets, drive the solver look and viewport, and save in `.ember`. Mesh masks gain a **Velocity gate** (`mask_velocity`, default on) so Mask velocity X/Y/Z gate injected velocity per axis. Portable Blender 4.5.3 LTS, portable OpenVDB 14.0.0 Python and the built-in reader agree on `samples/vdb/` and a 300³ density/temperature/velocity export. Golden 372-float look hash and 32³ sums unchanged; the 48 new look floats are appended after index 372. See [docs/releases/v0.32.0.md](docs/releases/v0.32.0.md).
- **Mesh Import animation and viewport rendering, 0.31.0.** Mesh Import and Import share `MeshFlowParams`: OBJ frame sequences (`{frame}` or `_0000` suffix), Loop/Once/PingPong playback at fps, rate and offset, current-frame compilation into emitters and colliders, lambert-shaded viewport rendering with wireframe, colour and opacity, and channel masks gating emission density and temperature. The OpenEmber-only Wind, Vortex and Drag forces show their full General/Transform rows, drive solver kinds 1/2/3 and particle flight, draw arrow, ring and box hints in the viewport and round-trip `.ember`. Collider adds Open face/side, Normal, Thickness, Gravity and Mesh file/scale/inside; Simulation subset rows are closed with tests. Golden look hash and 32³ sums unchanged; no speed claim. See [docs/releases/v0.31.0.md](docs/releases/v0.31.0.md).
- **Wider node parity and `node` command, 0.30.0.** Volume Shade gains its full eight-tab parameter set on the node; Camera gains Transform (Position, Target) and Backplate (plate, top/bottom colours, gradient); Emitter gains Pressure/Pressure falloff (radial push in the solver) and Visuals (Show shape, Visual scale, Display color). Every parameter is settable in the node panel and by the new generic `node list|get|set` CLI and MCP command, and saved in `.ember`. Rows still open with reasons are in [docs/ROADMAP.md](docs/ROADMAP.md).
- **512³ OpenVDB and chunked write, 0.30.0.** Dense writer, chunked writer and reader limits are 512 cells per axis and 512³ total; `VdbSlabWriter` accepts one z-slab at a time and keeps only active voxels, with a 300³ write and read test past the old 256 limit; the Export panel, CLI flags and `.ember` gain VDB Compression and Background. See [docs/VDB.md](docs/VDB.md).
- **Real ffmpeg exports and 1440x900 captures, 0.30.0.** A PNG flipbook (16 frames, 512x288, 4x4) and an MP4 (24 frames, 320x180, 30 fps, H.264) were exported with ffmpeg 7.0.2-static on `uw5bp8rgty`, 85.676 s and 136.427 s wall; ten Primer dark/light captures of the new rows and VDB export panel at 1440x900 are in `assets/screenshots/`. Numbers: [docs/releases/v0.30.0.md](docs/releases/v0.30.0.md) and [docs/benchmarks/v0.30.0.md](docs/benchmarks/v0.30.0.md).
- **Particle Lighting and Cast Shadows, 0.29.0.** The Particle Emitter Rendering tab has working **Lighting** and **Cast Shadows** checkboxes. Lit puffs shade from the look key, ambient and point lights; shadow-casting puffs block light in the ground/volume shadow pass and volume march. Both stop when off. New screenshots: `assets/screenshots/ui_primer_cast_shadows_{dark,light}_1600x1200.png`.
- **Mesh collider triangle collision, 0.29.0.** Puffs sweep against the actual triangles of a linked or imported OBJ mesh with the collider Bounce, Friction and Kill controls. The solver stays stable at 128³ and 256³ and puffs do not tunnel at preset speeds.
- **Unfreeze rows, 0.29.0.** Freeze tab: Pause until unfreeze, Unfreeze min simulation force, Unfreeze min particles force, Unfreeze on collision, Unfreeze on mask. Keyable, saved in `.ember`, wired to flight and injection. New screenshots: `assets/screenshots/ui_primer_freeze_{dark,light}_1600x1200.png`.
- **Wider OpenVDB support, 0.27.0.** The `vdb` command (CLI and MCP) and the app's VDB Import now read and write a `velocity` vector grid, read level-set grids (primary scalar or beside density), write Zip or Blosc compressed files (`--compression none|zip|blosc`), and write grids up to 256 cells an axis and 256³ total. Uncompressed density/temperature up to 128³ keeps its old compact bytes. Samples: `examples/velocity.vdb`, `examples/levelset.vdb` and `examples/plume.vdb`; exact remaining limits are in [docs/VDB.md](docs/VDB.md).
- **Faster 256³ solver, 0.27.0.** On grids 256³ and above the projection now solves the pressure on the coarse chain first, prolongs it and runs a two-sweep fine correction instead of the old full pre-sweep and post-sweep at the fine level. On the 4 vCPU cloud VM `nzbbxdksu8` with lavapipe software Vulkan at 256³, interleaved ABBA six runs each: median step 6521.3 ms → 5736.1 ms (12.0 percent faster), minimum 3605.3 ms → 3156.4 ms (12.5 percent lower), process CPU time median 52.22 s → 46.20 s (11.5 percent less). The 32³ sums, collider tests, 64³/128³ CPU parity tests and look hash are unchanged; no hardware GPU number is claimed. See [docs/releases/v0.27.0.md](docs/releases/v0.27.0.md).
- **Cinematic presets with rendered previews, 0.27.0.** Three new presets each ship with a saved camera, a complete sample project and a rendered preview: **Rolling Smoke** (`assets/samples/rolling-smoke.ember`, `assets/previews/rolling_smoke.png`), **Fireball** (`assets/samples/fireball.ember`, `assets/previews/fireball.png`) and **Candle Flame** (`assets/samples/candle-flame.ember`, `assets/previews/candle_flame.png`). See [docs/LOOK-SPEC.md](docs/LOOK-SPEC.md).
- **PNG, MP4 and launch clip export, 0.27.0.** The Export panel writes a PNG sequence with a progress bar, or one H.264 MP4 through system `ffmpeg`; when `ffmpeg` is missing it says so before Start and keeps Start off. The CLI can run the same export without a window: `openember --export mp4 --project <file.ember> --out <file.mp4> --start 0 --end 599 --fps 60 --size 1920x1080`. The 10-second 1080p60 launch-clip recipe is in [docs/RENDER-FARM.md](docs/RENDER-FARM.md).
- **Interactive playback, scrubbing and resolution, 0.26.0.** Play/Pause (`Space`) and Step (`Z`) work while the solver steps; timeline scrubs solve incrementally up to 12 ms per frame so the window keeps painting and the camera keeps moving. Preferences → **Interactive performance** adds **While orbiting or scrubbing** (Off, Half, Quarter; default Half): during a camera drag or scrub the viewport raymarch runs at half or quarter size and tonemaps up to the full viewport, without changing the simulation grid. The setting is saved in the user settings and the `.ember` project. See [docs/INTERACTIVITY.md](docs/INTERACTIVITY.md).
- **Trustworthy hardware benchmark JSON, 0.26.0.** `openember benchmark --device --json` records the exact wgpu adapter name, vendor, driver, driver info, backend, device type, host and `hardware_gpu` (`false` on software devices), so a hardware run can be pasted into the docs unchanged. [docs/PERFORMANCE.md](docs/PERFORMANCE.md) says plainly that no hardware GPU number is claimed until such a run exists.
- **Real OpenVDB read and write, 0.26.0.** The shared `vdb` command (CLI and MCP) reads real OpenVDB files through the pure-Rust OpenVDB-rs reader and writes uncompressed float 5-4-3 grids for 32-bit float `density` and `temperature`; the app's VDB Import node uses the same reader. A round-trip test proves both fields survive write and read, and `examples/plume.vdb` is a sample file. Grid coverage and limits are stated in [docs/VDB.md](docs/VDB.md).
- **Multi-emitter blend weights, 0.25.0.** Every Emitter and Particle Emitter
  has a **Blend weight** from 0 to 1 on its Emission or Injection tab. Several
  emitters on one Simulation mix in proportion to their weights (0.75 and 0.25
  give a 75/25 mix; 0 removes the emitter), the rows can be keyed, and `.ember`
  files save the weight as `weight` (older files load it as 1.0). The
  `openember emitters <project> [name=weight ...]` command changes weights in
  the CLI and MCP server. See [docs/EMITTERS.md](docs/EMITTERS.md).
- **Faster solver at 256³, 0.26.0.** One halo step feeds all three advection passes, divergence writes directly into the pressure right-hand side, density/temperature and velocity/fuel share one backtrace in the default non-MacCormack path, the gradient and scalar step are one cell-local pass, the single-buffer smooth uses flat neighbor addresses, and the face boundary rule runs inside the clamped advection, turbulence and gradient passes instead of three separate full-grid dispatches. On the 4 vCPU cloud VM `nzbbxdksu8` with lavapipe software Vulkan at 256³, the interleaved median step went from 9434.0 ms to 9096.9 ms (3.8 percent), with 6.7 percent less process CPU time; the 32³ sums and the look hash are unchanged. See [docs/releases/v0.26.0.md](docs/releases/v0.26.0.md).
- **Faster solver at 256³, 0.25.0.** Advection shares one trilinear corner
  set, velocity and fuel advect in one dispatch, vorticity and confinement run
  in one pass, the four scalar fields copy to their textures in one dispatch
  and the boundary pass skips interior cells. On the 4 vCPU cloud VM
  `nzbbxdksu8` with lavapipe software Vulkan at 256³, the interleaved median
  step fell from 5900.3 ms to 5251.4 ms (11.0 percent faster) with 10.3
  percent less CPU time; the 32³ sums and the look hash are unchanged. See
  [docs/releases/v0.25.0.md](docs/releases/v0.25.0.md).
- **Primer window screenshots, 0.25.0.** The Primer dark and light themes are
  shown in real window captures under Xvfb and software Vulkan
  (`assets/screenshots/ui_primer_dark_1600x1200.png` and
  `ui_primer_light_1600x1200.png`); the recipe is in
  [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md).
- **GitHub Primer interface, 0.24.0.** The window uses the GitHub Primer
  design system (`@primer/primitives` colour roles, 4 px spacing, type scale,
  radii, borders and control heights) in a native Rust/egui theme. Every
  panel, button, input, menu, tab, chip and badge follows Primer component
  styles. The top bar has a sun/moon button and the File menu has a matching
  row to switch between the dark and light Primer palettes. Every icon is a
  real `@primer/octicons` SVG path rasterised to an egui texture: no typed
  glyphs, no emoji, no icon font. Tokens and icons live in
  `crates/openember-ui/src/{primer.rs,icons.rs,icons_data.rs}`.
- **Undo history in the project file, 0.24.0.** Ctrl+S now writes the undo and
  redo stacks into the `.ember` file (format version 5) and opening a project
  restores them, trimmed to Preferences → undo depth. Older version 4 files
  load with empty history; a file from a newer build still says so in one
  line.
- **Turbulence and noise library, 0.24.0.** Nine named profiles (Calm, Wispy
  Smoke, Billowing Fire, Rolling Plume, Chimney Draft, Storm Gust, Vortex
  Twist, Ember Storm, Dense Fog Drift) write the real solver fields of the
  Simulation node and every Turbulence Force node from dropdowns on the
  Simulation → Shredding tab and the Turbulence Force → General tab. See
  [docs/TURBULENCE.md](docs/TURBULENCE.md).
- **Sample scenes, 0.24.0, extended 0.27.0.** Eight complete `.ember` projects in
  `assets/samples/` (Campfire Night, Dusk Smoke, Explosion Breakdown, Candle
  Study, Jet Afterburner, Rolling Smoke, Fireball, Candle Flame) show up as cards in the Library window's **Sample
  scenes** row and open with their camera, frame range and keys. See
  [assets/samples/README.md](assets/samples/README.md).
- **Blender bridge, 0.24.0.** `openember blender project.ember --out package`
  writes a VDB sequence, a Blender 4.x import script and a JSON manifest. Run
  the script in Blender to get the volume with a Principled Volume material,
  frame range, frame rate, AgX colour management and a 3/4 camera. See
  [docs/BLENDER-BRIDGE.md](docs/BLENDER-BRIDGE.md).
**Graph**
- Node graph with typed ports. One Simulation node feeds one Render node, and
  the viewport updates as you type.
- A node tree down the left side, grouped as Emit, Forces, Colliders, Sim,
  Render and Output, and a search box above the canvas: type a name and the
  first match is picked and framed.
- Tools for fit to view (F), focus the selected node, back to 100%, randomize
  seeds and the tree toggle. A minimap in the corner shows the whole graph and
  the part you are looking at, and a click on it moves the view there.
- The node details panel filters rows by name and can show only rows that hold
  a keyframe (Ctrl+K). Each row ends in an override chip drawn as an Octicon:
  a faint circle for none, a diamond for the timeline and a pin for pinned. A
  click moves it to the next state, and the state decides what the timeline may
  write: a pinned row keeps its value, a timeline row follows its keys, and a
  row with no state goes back to the untracked value. The row's menu icon
  resets it to its default or randomizes it inside its range.
- **One project file.** Ctrl+S saves everything the window knows into one
  `.ember` file: the nodes and links, the notes, the timeline and its keys, the
  render passes and the output of each, the export window, the variations, the
  camera and the viewport. A file from a newer build says so in one line
  instead of failing, and an older file fills the missing parts with their
  defaults. Ctrl+Shift+S saves to another file and Ctrl+O opens one.
- **Project manager** (File → **Project manager…**, or the button on the start
  card): one window with a search box, a grid of recent projects and recent
  presets — thumbnail, name, size and when it was last opened — a **New
  project** button and a **Delete** that asks first. A path that has gone is
  marked and can be taken off the list.
- **Presets in folders.** The library reads the presets folder and the folders
  inside it, each preset a `.ember` file with the EmberGen-style name. Saving a
  preset writes that file, the save dialog names its folder, and the card shows
  the folder under the name. A preset saved under the older `.oeg` name still
  loads.
- **A simulation over several grids.** The Simulation node details tab lists
  the density, velocity, temperature and fuel grids, plus two custom grids. Each
  one can stay on the main grid or get half or a quarter of it: a coarser grid
  has bigger cells, takes a longer step so it stays stable, and costs less. The
  list shows each grid's size and memory, the status bar adds them up, the
  viewport draws a box for each grid you leave on, and the `.ember` project
  keeps the whole list. The extra grids carry what the main grid carries: a mask
  acts on each of them at its own resolution, a collider pushes each of them at
  its own cell size, and a VDB run writes each one's density as its own file
  beside the main one, named after the grid. The export view lists the extra
  grids, off by default.
- **Solver tuning.** The Simulation details **Solver** tab and every domain
  have a projection quality row: Fast smooths the pressure once a level,
  Balanced twice, and Quality four times with a gentler relaxation, so a
  preview runs quicker and a final render runs tighter. The pressure iteration
  count is a slider and a number field, clamped and kept as Custom when edited.
  The advection dropdown adds **MacCormack** second-order advection; its
  result is clamped to the cells the backtrace came from, so a grid cut into
  slabs stays bounded too. Sub-grid strength, scale and octaves add seeded
  curl-noise eddies a grid cannot hold, after advection and before the
  projection. Every one of them is
  off or at the old value by default, so an older project steps to the same
  numbers it did.
- **Render settings.** The render panel has a Shadows group (on/off, shadow
  strength, and the key light's azimuth and elevation, saved with the project), a
  self shadow row with its own strength and a smoke absorption row, a Scattering
  group (on/off, scatter amount, and the steps of the light march), an emission
  ramp of four stops that colours the fire from temperature or from density, and
  a tone map choice and gamma row beside the exposure. Every row starts at the
  look 0.11.0 drew, and every row is saved on the Render node, so an older
  project opens unchanged.
- **AOV and render parity, 0.18.0.** The Shading panel now has the **Fuel** tab
  over a live main-grid fuel field copied from the solver: Render Fuel, Fuel
  Color, Fuel Density Min Limit, Fuel Density Scale and the Fuel Range Min/Max
  rows. `Particles Occlude Volume` and `Volume Occlude Particles` are wired
  both ways with a particle depth/coverage texture; Flames Range Min/Max and
  MV Outer/Inner Blur Radius change their passes; Motion Blur is a real row that
  bends the beauty march along the velocity; and the **Six Point** pass lights
  the volume from six sides (pass 9, with the Fuel pass at 10). Every row has a
  pixel test in `crates/openember-render/tests/render_settings_18_gpu.rs`.
  New screenshot: `assets/screenshots/ui_fuel_six_point_018.png` (Fuel tab open,
  Six Point pass in the viewport). The old look hash and 32³ sums are unchanged
  and old `.ember` files load with today's defaults.
- **The v0.23.0 look polish.** The look path caps blackbody colour at a hot
  golden 1950 K and rolls emission off above 1.2 with a luminance-preserving
  shoulder, so plume cores stay gold-orange instead of clipping to white.
  `look_fire` emits slower and sits lower, with a round ragged top. The cool
  blue rim on thin smoke is now gated by the optical depth along the rim light
  and a blue-biased 8000 K tint, and `dusk_plume` puts the key behind the smoke
  so the rim reads as a blue edge over a grey-brown body. `campfire_ring` is
  eight inward-leaning noisy flame sources in a ring, with a cool middle
  instead of a blocky torus wall. The golden look hash is unchanged
  (`0x48a7b2e9b41e16c4`); the fixes are shader constants and preset documents.
- **The v0.22.0 look.** The default fire is blackbody colour with hot-core bloom;
  the 256³ render tier is the default for stills. Smoke is soot-dark near the
  flame and cool clean grey above, lit by a warm 3000 K key and an 8000 K cool
  rim over a dark studio backdrop and rough ground with contact shadow. Every
  shipped preset saves a 3/4 low 40–50 mm camera that the CLI and the viewport
  both use. Stills accumulate 8 samples by default, thin backlit edges carry a
  gradient-weighted cool blue rim, the curl field folds the plume with a
  height-scaled shear, and time-varying 4D detail noise carves wisps at full
  size.
- **Keybindings, preferences and render farm, 0.21.0.** One editable keymap
  table has every action with its EmberGen default, search, a **Conflicts
  only** filter and red conflict rows that name both actions. The Preferences
  panel sets timeline unit, timeline frame rate, autosave interval and folder,
  default project folder, undo depth and UI scale; each row saves at once to
  the user settings file and survives a restart, and **Reset to defaults**
  restores EmberGen's values. The keymap and preferences also save in each
  `.ember` project (project version stays 4; old files load). `openember render`
  and `openember-cli render` load an `.ember` project with no window and write
  PNG, EXR or VDB frames from a frame range, a sequencer JSON file or a job
  JSON file, with progress lines and a clean exit code. PNG frames are
  byte-for-byte identical on a second run on the same backend. Every one of
  the 49 node kinds has a loadable example under `assets/examples/nodes/` and
  a row in [docs/NODES.md](docs/NODES.md). The 256³ step on software Vulkan
  fell from 13180.6 ms to 11601.8 ms (0.0759 to 0.0862 frames/s at one step per
  frame) by skipping a duplicate sanitize pass; the look hash and 32³ sums are
  unchanged. Docs: [docs/FORMATS.md](docs/FORMATS.md),
  [docs/RENDER-FARM.md](docs/RENDER-FARM.md). New screenshots:
  `assets/screenshots/ui_keybindings_021.png` and
  `assets/screenshots/ui_preferences_021.png`. Open rows are listed in
  [docs/ROADMAP.md](docs/ROADMAP.md).
- **Particle parity, 0.20.0.** The Particle Emitter now drives a real puff
  simulation: continuous and burst emission, lifetime range, speed range and
  birth cone, size range with a size-over-life curve, colour and opacity over
  life, point/box/sphere/mesh-surface spawn shapes, sub-frame emission and a
  seed. Gravity, drag, wind, vortex, turbulence, a point attractor with
  falloff, analytic colliders and box/ground bounds with bounce and friction
  move the puffs. The viewport and beauty pass draw soft round sprites with
  colour, opacity, size over life, back-to-front sorting and additive or
  translucent blending. Every row has a keyframe diamond and reset/randomize
  menu and saves in `.ember`. Controls, units and pictures:
  [docs/PARTICLES.md](docs/PARTICLES.md). Example:
  `assets/examples/particles.ember`. New screenshots:
  `assets/screenshots/ui_particle_tabs_020.png` and
  `assets/screenshots/ui_particle_sprites_020.png`. Open rows are listed in
  [docs/ROADMAP.md](docs/ROADMAP.md).
- **Node tabs parity, 0.19.0.** All 45 node kinds now use the EmberGen tab
  sets and tab order. 28 rows match the reference tab strip exactly and 17
  rows are documented known differences with real reasons in
  [docs/ROADMAP.md](docs/ROADMAP.md). Shared controls take the EmberGen names
  and units; the side Shading panel now has all eight tabs including
  `Emissive Masking` and `Rendering`. New screenshot:
  `assets/screenshots/ui_node_tabs_019.png` (Particle Emitter with the ten
  EmberGen tabs and the Transform tab open). The old look hash and 32³ sums
  are unchanged and old `.ember` files load.
- **Node parity check, 0.18.0.** The live EmberGen node reference was read and
  checked against all 45 node kinds; the full table is in the 0.19.0 section of
  [docs/ROADMAP.md](docs/ROADMAP.md). The Shading `AO` tab is now `AO (adv)`, the
  Fuel tab is added, MV blur labels use the radius names and Export: Particles
  uses the `Export` / `Controls` tabs.
- **Node set, 0.17.0.** All 45 node kinds now have real wired controls on
  every tab of their EmberGen-style Node Details tab strip (emitters and shapes,
  forces, colliders and masks, render and export nodes, utility and math nodes);
  the flat-tab placeholder is gone. Export: Particles also exports the Particle
  Emitter stream, and the five modulators have the full Output range editor
  (range min/max plus readout, clamped in `modulator_value`). Color and Color:
  Selector have an Output Enabled row and Camera Import has an Output Enabled
  row. New screenshot: `assets/screenshots/ui_node_tabs_017.png`.
- **Node set, 0.16.0.** Added `Shapes: Burst` (Active, Count, Burst time, Duration, Radius, Radius randomness, Position, Direction, Direction spread, Velocity, Velocity randomness, Size, Size randomness, Lifespan, Lifespan randomness, Fuel, Heat) whose particles are injected into the volume fields, and `Export: Particles` (Active, Filename, Format JSON/CSV, Spawn frame range, Frame step, Frame range, one file per frame, spawn per frame, Particle stream type) that writes real JSON/CSV particle rows to disk. Spot light now has Penumbra angle and Bulb size; Camera: Look At has Field of view, Coordinate Space, Camera Position, Camera Radius, Yaw Angle and Pitch Angle; Color: Selector has a Color Gradient input pin that reads a wired Colour Ramp; Modulator: Cycle has Mode X/Y/Z and Frequency labels and its Output tab has the write target and amount. The Node Details tab strip is universal: every node kind has an EmberGen-style tab strip, though many tabs still show a placeholder until their rows are split. Examples and screenshot: [assets/examples/burst_spot.ember](assets/examples/burst_spot.ember), `assets/screenshots/ui_burst_spot_016.png`.
- **Node set, 0.15.0.** New nodes: Spot light (Active, Position, Direction definition with Angles or Positions, Azimuth, Elevation, Target position, Light intensity, Light color and Cone angle), Color, Color: Selector (Position), Camera: Look At (Active and Focus position), and dedicated Constant, Cycle, Combine and ADSR modulator nodes. Color and Color: Selector override the smoke shading colour; the Spot light adds a lit cone to the volume; Look At turns the camera eye at a point in metres from the box centre. The four modulator nodes have a Node Details tab strip with an Output tab. Every new render row has a device pixel test, all new rows save and round-trip in `.ember`, and the v0.14.0 292-float look block keeps the golden hash `0x2307701e2c7e1cc0`. The example is [assets/examples/spot_selector.ember](assets/examples/spot_selector.ember).
- **Shading tabs and alpha modes, 0.14.0.** The Shading parameter panel has
  tabs in EmberGen's order: Lighting, Scattering, AO, Flames and Smoke. The
  Per Pass rows live in the tab of their channel: Smoke Range in Smoke,
  Temperature Range in Flames, and Depth Min/Max in Lighting. Alpha Blending
  Mode has three entries: Opaque (0), Alpha (1) and Straight Alpha (2, the
  colour-divide branch). Every row starts at the 0.13.0 value. Node set parity
  is still open; see `CHANGELOG.md` for the missing nodes.
- **Render pages, 0.13.0.** The Scene node takes colour vibrance, brightness,
  saturation, channel swizzling, the vignette rows, dithering, a style choice
  (Realistic, Pixelized, Edge Detect, Quantized) with pixel size and quantize
  levels, and a bloom radius. The Render node takes the alpha blending mode, the
  emissive alpha mode, invert render alpha, shapes rendering (Ignore, Lit,
  Unlit, Black, Holdout) and masking, invert shapes alpha, render volume and
  render particles, and the per-pass ranges for the smoke, temperature and
  depth passes. The Shading node gains the Advanced rows, the AO (adv) group,
  and the Flames and Smoke groups. Every row starts at the look 0.12.0 drew and
  is saved on the Render node; `crates/openember-render/tests/render_settings_13_gpu.rs`
  renders the same smoke twice for each row and fails if the frame does not
  change. Still missing from EmberGen's render pages: the Fuel tab (no fuel
  field in the volume yet), `Particles Occlude Volume`, `Volume Occlude
  Particles`, `Flames Range Min/Max`, `MV Outer Blur`, `MV Inner Blur` and the
  Six Point pass.
- **Grids larger than one buffer.** Every field of the solver is cut into
  slabs along z, and every pass of the step runs once a slab: advection, curl,
  forces, the pressure solve, the gradient, the emitters, the texture copy and
  the CFL reduction. A slab carries two planes of halo from the slab beside it,
  so a seam reads the real cells, and a grid cut into slabs gives exactly the
  same field as a grid that fits one buffer. The grid size list shows the
  memory each size needs and warns when the grids would not fit the device.
- **A key list beside the curves.** With the Curves window open, the left side
  lists the picked node's keyed parameters, one line per key with its frame and
  value. A click on a key moves the playhead to it, the cross deletes it, and
  the list follows the timeline scale.
- Three palettes: Ctrl+Return searches every command by name or by what it does
  and shows the key beside each one, Ctrl+P searches every parameter of every
  node and jumps to the row, and Ctrl+Shift+O searches the presets and opens
  one. The arrow keys pick a row and Return runs it.
- Click a node, edit it in the inspector. Keyable numbers take a key from the
  diamond or from a right-click on the number.
- 63 graph presets and a library of 61 cards, from a candle flame to a plume
  cut by a box mask, with twelve showcase scenes that open as finished shots on
  their own saved cameras. Copy one, change it, save your own.

**Node families**
- **Emitters:** emitter, particle emitter, shapes (box, sphere, cylinder, cone,
  torus, plane, capsule), shape transform, blend, modifier and noise.
- **Forces:** wind, turbulence, drag, vortex, gravity, line, ring, point push,
  vector field and vorticles, with falloff and a channel mask.
- **Colliders:** box, sphere, plane, cylinder and an OBJ mesh, with bounce,
  friction, one-way faces and kill on contact.
- **Masks:** sphere and box regions that cut density, heat, both or velocity.
- **Modulators:** Constant, Cycle, Combine and ADSR nodes, plus the general
  modulator, each with an Output tab that writes onto a chosen parameter.
- **Colour:** Color, Color: Selector, ramp, gradient map and hue, saturation
  and brightness. Color and Color: Selector set the shading colour.
- **Scene:** spot light, point light, directional light, ambient, camera,
  camera look at, tone curve, skybox, ground, volume shade.
- **Volume processing:** blur, remap and transform, chained between the
  solver and the render on a Volume pin.
- **Import:** one node that reads an OBJ mesh and a VDB volume together, with a
  Reload button and a clear line for a file that is missing or wrong. Also a
  mesh on its own, a volume on its own, a camera shot from JSON and a MIDI file.
- **Particles:** a rate in puffs per second, a lifetime, a size, a start
  velocity, a drag and a gravity, drawn as soft sprites or as hard points, with
  a Particles row in the view menu.
- **Oscillator and modulator:** an oscillator with sine, triangle, saw, square,
  noise and constant shapes that drives any numeric parameter of any node, and
  a modulator that reads any numeric parameter from another node and remaps it
  onto any target parameter with range, response curve and clamp every solve
  step. Node Details shows none, timeline, pinned and modulated override states
  with Octicon badges, per-row pinned values and one-click reset.
- **Timeline:** keys on fuel, rate, temperature, buoyancy, wind, blur radius,
  light intensity and the render values, with linear, smooth, step and Bezier
  reaches, a curve editor, editable key list, snapping, loop area, zoom and
  pan, and a fullscreen timeline panel.

**EmberGen node list**

| EmberGen node | OpenEmber 0.26.0 |
| --- | --- |
| Spot light | In: Active, Position, Direction definition (Angles / Positions), Azimuth, Elevation, Target position, Light intensity, Light color, Cone angle, Penumbra angle and Bulb size. |
| Color | In: Color, wired into the Render Colour input to set the shading colour. |
| Color: Selector | In: Position and a Color Gradient input pin that reads a wired Colour Ramp into the shading colour. |
| Camera: Look At | In: Active, Focus position, Field of view, Coordinate Space (Fixed Position / Fixed Orientation), Camera Position, Camera Radius, Yaw Angle and Pitch Angle. |
| Modulator: Constant / Cycle / Combine / ADSR | In: the four nodes with their Output tab showing the write target, amount and the output range editor (min, max and readout). |
| Export: Particles | In: Active, Filename, Format (JSON / CSV), Spawn frame range, Frame step, Frame range, One file per frame, Spawn per frame and Particle stream type. Writes real particle rows to disk for Burst nodes and Particle Emitter puffs. |
| Shapes: Burst | In: Active, Count, Burst time, Duration, Radius, Radius randomness, Position, Direction, Direction spread, Velocity, Velocity randomness, Size, Size randomness, Lifespan, Lifespan randomness (plus Fuel and Heat). Injects particles into the volume fields. |
| Shading tabs | In: Lighting, Scattering, AO (adv), Emissive Masking, Flames, Smoke, Fuel and Rendering, in EmberGen order (0.19.0 completes the eight tabs). |
| Camera, Render, Emitter, Forces, Colliders and the other existing nodes | Every one of the 49 node kinds has the EmberGen tab set and tab order (0.19.0); 28 rows match the reference tab strip exactly and 17 rows are known differences with reasons in [docs/ROADMAP.md](docs/ROADMAP.md). Shared controls use EmberGen names and units; controls with no EmberGen field are not shown as dead rows. |
| Point light, Directional light, Ambient, Tone curve, Skybox, Ground, Volume Shade, Blur, Remap, Transform, Blend, Import, Mesh Import, VDB Import, Camera Import, MIDI Import, Shape nodes, Force nodes, Particle Emitter, Oscillator | In with their EmberGen tab set (0.19.0), and every tab filled with real controls (0.17.0). |

**Not in this release (0.29.0):** full EmberGen parameter lists on every node (many
rows are subsets and some rows are OpenEmber-only; see the notes column in
[docs/ROADMAP.md](docs/ROADMAP.md)); the 17 known-difference node rows (generic
Modulator and its undocumented main tab names, MIDI Import main tab name,
Gradient Map, Colour Adjust, Tone Curve, the split Blur/Remap/Transform/Blend
volume nodes, VDB Import, Camera Import and the extra Force kinds); Six Point
world-space, black-background and normal-map options; VDB level-set write,
points, staggered MAC and non-float grids, transforms other than a uniform
scale, and grids larger than 256³ (see [docs/VDB.md](docs/VDB.md)); VDB files opened in Houdini on this machine (Blender read-back and the OpenVDB 14.0.0 Python read-back are done; see `docs/VDB.md`); hardware GPU numbers, 512³ claims or a 60 fps
claim. The headless render farm's CPU fallback remains capped at 32³ and uses its
front projection (it does not apply Scene-node look or camera placement).
The GPU farm path applies Scene-node look, camera FOV and placement, and
backplate; particle sprites and Volume Forces reach both the GPU path and the
CPU fallback (see [docs/RENDER-FARM.md](docs/RENDER-FARM.md)).

**Simulation**
- GPU fire and smoke solver on a 3D grid at 128 cubed by default.
- Velocity, density and temperature fields with buoyancy, cooling, vorticity
  and pressure.
- Mesh sources load a Wavefront OBJ file and its wireframe draws in the
  viewport.

**MIDI**
- A `.mid` file is read in full: tempo, track names and every note.
- Each channel drives one value with a gain and an offset, so a drum hit can
  pulse the fuel. Notes draw as blocks over the timeline.

**Rendering**
- Passes: beauty, density, temperature, velocity, pressure, matte, depth,
  isosurface and shaded.
- A ground shadow pass that reads the volume after the processing nodes.
- Live viewport with orbit, pan and zoom.

**Export**
- PNG sequence
- GIF
- MP4
- PNG flipbook (sprite sheet)
- EXR, linear HDR, the beauty pass alone or one file with every pass as a layer
- VDB volume for other 3D tools
- **Render tab:** one small dropdown per pass, the way EmberGen does it. Each
  pass picks **Combined**, **Motion Vector**, **Six Point** or **Data**. The
  viewport corner says what the pass shows, and the file name, the layer names
  and the channels follow: a Motion Vector pass writes the velocity, a Data
  pass writes density and temperature.
- **Blender bridge:** one command writes a VDB sequence, a Blender import
  script and a manifest; see [docs/BLENDER-BRIDGE.md](docs/BLENDER-BRIDGE.md).
- **PNG sequence and MP4 video export:** the Export panel writes a PNG sequence
  with a progress bar (frames, elapsed time, time left, Cancel) or one H.264
  MP4 through the system `ffmpeg` when it is on the `PATH`; when `ffmpeg` is
  missing the panel says so before a run starts and Start stays off. One
  command makes a 10-second 1080p60 launch clip:
  `./target/release/openember --export mp4 --project assets/samples/campfire-night.ember --out assets/exports/launch_clip.mp4 --start 0 --end 599 --fps 60 --size 1920x1080`
  (see [docs/RENDER-FARM.md](docs/RENDER-FARM.md) and [docs/guide.md](docs/guide.md)).
- **Export variations:** a list of rows beside the export. Each row has a name,
  a seed and the values the seed gives it: resolution, frame count, emitter
  rate and fire colour. One **Run all** button writes one folder per variation
  beside the main export and a progress line names the row it is on.

![The Preview tab in the Primer dark theme: the Export Size card and the live Density, Temperature and Velocity channel tiles](assets/screenshots/ui_primer_preview_dark_1600x1200.png)

![The Preview tab in the Primer light theme](assets/screenshots/ui_primer_preview_light_1600x1200.png)

![The Export panel in the Primer dark theme: MP4 selected, the clear message that ffmpeg is not on the PATH, and Start off](assets/screenshots/ui_primer_export_dark_1600x1200.png)

![The same Export panel in the Primer light theme](assets/screenshots/ui_primer_export_light_1600x1200.png)

![The Import node: the OBJ mesh path, the VDB volume path, Reload and the file report](assets/screenshots/ui_node_import.png)

![The Particles node: rate, lifetime, size, drag, gravity and the render mode](assets/screenshots/ui_node_particles.png)

![The Oscillator node and the modulator write rows](assets/screenshots/ui_node_oscillator.png)

![The Render tab: one dropdown per pass, Combined, Motion Vector, Six Point or Data](assets/screenshots/ui_render_passes.png)

![The export variations window: four rows with a seed and the values it gives, the count and Run all](assets/screenshots/ui_variations.png)

![The command palette with a search and the key of each command at the right](assets/screenshots/ui_palette_commands.png)

![The parameter palette, grouped by node](assets/screenshots/ui_palette_parameters.png)

![The project palette, recent presets first, then the built in ones](assets/screenshots/ui_palette_projects.png)

![The Project manager: a search box, recent projects, and recent presets with their thumbnails, sizes and times](assets/screenshots/ui_project_manager.png)

![A saved preset card that names its folder, presets / fire, under the name](assets/screenshots/ui_preset_folder.png)

![The Simulation node details tab: six grids, each with its own resolution, size and memory](assets/screenshots/ui_node_grids.png)

![The export view on VDB: each extra grid of the node listed with its size and cell, off by default](assets/screenshots/ui_export_extra_grids.png)

![The Simulation details Solver tab: the Fast, Balanced and Quality presets, the pressure iteration slider and number field, the advection scheme dropdown, and the sub-grid strength, scale and octaves rows](assets/screenshots/ui_primer_solver_dark_1440x900.png)

![The Render settings rows: shadows, self shadow, scattering, the emission ramp and the tone map](assets/screenshots/ui_render_settings.png)

![A still with the emission ramp on: the fire reads the ramp, not the blackbody](assets/screenshots/render_emission_ramp.png)

![The Shading parameter tabs: Lighting, Scattering, AO, Flames and Smoke](assets/screenshots/ui_shading_tabs.png)

![The 0.15.0 node set in action: Spot light and Color: Selector wired into the Render node, with the Lighting tab open](assets/screenshots/ui_node_set_015.png)

![The 0.16.0 node set: Shapes: Burst and Spot light in the graph with the Node Details tabs open](assets/screenshots/ui_burst_spot_016.png)

![The 0.17.0 Node Details tabs filled: a Particle Emitter with its Shading tab open and real controls](assets/screenshots/ui_node_tabs_017.png)

![The 0.18.0 Fuel tab open with the Six Point pass in the viewport and the Render passes list](assets/screenshots/ui_fuel_six_point_018.png)

![The 0.19.0 Particle Emitter with its ten EmberGen tabs and the Transform tab open](assets/screenshots/ui_node_tabs_019.png)

![The 0.20.0 Particle Emitter with its ten EmberGen tabs and the Emission rows open](assets/screenshots/ui_particle_tabs_020.png)

![The 0.20.0 soft round particle sprites in the viewport](assets/screenshots/ui_particle_sprites_020.png)

![The 0.21.0 keybinding editor with the Conflicts only filter and two conflicting rows in red](assets/screenshots/ui_keybindings_021.png)

![The 0.21.0 Preferences panel with timeline unit, frame rate, autosave, project folder, undo depth and UI scale](assets/screenshots/ui_preferences_021.png)

![A still with the Scene grade turned: more vibrance and saturation, brighter, with a vignette](assets/screenshots/render_grade_changed.png)

![The timeline key list beside the curves: four keys on buoyancy with their frames and values](assets/screenshots/ui_key_list.png)

![The node graph with the node tree on the left and the minimap in the corner](assets/screenshots/ui_graph_tree_minimap.png)

![The node details panel with a name filter and the three override chips](assets/screenshots/ui_details_filters.png)

## Roadmap

The plan to EmberGen parity is one checkbox per item in
[docs/ROADMAP.md](docs/ROADMAP.md): 52 of 54 boxes are closed (96.3%); the two
hardware GPU performance boxes (30 fps at 256³ and 60 fps viewport at 256³)
stay open until Cudic's GPU measures them. The follow-up pieces:

- [x] Force falloff shapes with viewport bounds and noise guide, collider gizmo drag/resize handles and curve copy/paste, mirror/reverse and presets (0.55.4; [docs/releases/v0.55.4.md](docs/releases/v0.55.4.md))
- [x] Adaptive CFL substepping, curl-noise Turbulence Force controls and per-emitter density/temperature curves (0.53.0; [docs/releases/v0.53.0-adaptive-cfl.md](docs/releases/v0.53.0-adaptive-cfl.md))
- [x] Particle Lighting and Cast Shadows toggles (0.29.0; [docs/releases/v0.29.0.md](docs/releases/v0.29.0.md))
- [x] Mesh collider triangle collision for puffs (0.29.0; [docs/PARTICLES.md](docs/PARTICLES.md))
- [x] Particle unfreeze rows wired to solver and saved in `.ember` (0.29.0; [docs/PARTICLES.md](docs/PARTICLES.md))
- [x] Particle Emitter spawns from the linked Shape pin (0.28.0; [docs/PARTICLES.md](docs/PARTICLES.md))
- [x] Force Mode (Volume / Particles / Both) and full particle force math for every Force kind (0.28.0; [docs/PARTICLES.md](docs/PARTICLES.md))
- [x] Preview tab live Density, Temperature and Velocity channel tiles (0.28.0; [docs/releases/v0.28.0.md](docs/releases/v0.28.0.md))
- [x] Wider OpenVDB: velocity read/write, level-set read, Zip/Blosc write and writes up to 256³ (0.27.0; [docs/VDB.md](docs/VDB.md))
- [x] Coarse-first pressure projection at 256³ and above (0.27.0; [docs/releases/v0.27.0.md](docs/releases/v0.27.0.md))
- [x] Three cinematic presets with saved cameras and rendered previews (0.27.0; [docs/LOOK-SPEC.md](docs/LOOK-SPEC.md))
- [x] PNG sequence and MP4 video export with launch-clip recipe (0.27.0; [docs/RENDER-FARM.md](docs/RENDER-FARM.md))
- [x] Interactive scrubbing, pause/step and interactive render scale (0.26.0; [docs/INTERACTIVITY.md](docs/INTERACTIVITY.md))
- [x] Trustworthy `benchmark --device --json` adapter, driver and backend record (0.26.0; [docs/PERFORMANCE.md](docs/PERFORMANCE.md))
- [x] Real OpenVDB read and write of density and temperature with a round-trip test and sample (0.26.0; [docs/VDB.md](docs/VDB.md))
- [x] Faster solver at 256³ and above (0.26.0; [docs/releases/v0.26.0.md](docs/releases/v0.26.0.md))
- [x] Multi-emitter blending weights (0.25.0; [docs/EMITTERS.md](docs/EMITTERS.md))
- [x] A project file that keeps the undo stack (0.24.0; `.ember` version 5)
- [x] Turbulence presets and a noise library (0.24.0; [docs/TURBULENCE.md](docs/TURBULENCE.md))
- [x] Faster solver at 256³ and above, first pass (0.25.0; [docs/releases/v0.25.0.md](docs/releases/v0.25.0.md))
- [x] Blender bridge (0.24.0; [docs/BLENDER-BRIDGE.md](docs/BLENDER-BRIDGE.md))
- [x] Sample scenes (0.24.0; [assets/samples/README.md](assets/samples/README.md))
- [x] Real window screenshots in Primer dark and light (0.25.0; [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md))

## Documentation

- [docs/ROADMAP.md](docs/ROADMAP.md): the plan to EmberGen parity, one checkbox an item.
- [docs/PARTICLES.md](docs/PARTICLES.md): the Particle Emitter controls, units and pictures.
- [docs/NODES.md](docs/NODES.md): one example and one row for each of the 50 node kinds.
- [docs/RENDER-FARM.md](docs/RENDER-FARM.md): headless render jobs, frame shards and determinism.
- [docs/REPO-MAP.md](docs/REPO-MAP.md): where each file and crate lives in the repository.
- [docs/guide.md](docs/guide.md): the full guide, every feature and flag.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): crate map and data flow.
- [docs/FORMATS.md](docs/FORMATS.md): VDB, EXR, flipbook, scene JSON, keymaps, preferences and render farm files.
- [docs/PERFORMANCE.md](docs/PERFORMANCE.md): benchmark method and tables.
- [docs/SIMULATION.md](docs/SIMULATION.md): simulation domains, blending, the two-grid scene and migration.
- [docs/MCP.md](docs/MCP.md): MCP server and tools, including `domains list` and `domains set`.
- [docs/LOOK-SPEC.md](docs/LOOK-SPEC.md): the twelve showcase scenes, saved camera and look ranges.
- [docs/AI.md](docs/AI.md): CLI command table and MCP setup.
- [docs/PROJECTS.md](docs/PROJECTS.md): the Project Manager window, `.ember` and `.json` projects, the preset library, recents and the headless project commands.
- [docs/TIMELINE.md](docs/TIMELINE.md): keyframes on scalar and vector parameters, camera animation and turntable, the PNG + MP4 animated queue job, and the `key set`, `key list` and `render animation` commands.
- [docs/RENDER.md](docs/RENDER.md): the Volumetric Light node, density self-shadow, motion blur, bloom and tone mapping, the Render Settings panel and the `render settings` command.
- [docs/HOTKEYS.md](docs/HOTKEYS.md): the full default hotkey table and how undo grouping works.
- [docs/BLENDER-BRIDGE.md](docs/BLENDER-BRIDGE.md): the Blender package command, generated script and manifest.
- [docs/EMITTERS.md](docs/EMITTERS.md): emitter blend weights, the mix rule and the `emitters` command.
- [docs/INTERACTIVITY.md](docs/INTERACTIVITY.md): play/pause/step, incremental scrubbing and the interactive render scale.
- [docs/VDB.md](docs/VDB.md): real OpenVDB read and write, covered grids and limits, and the `vdb` command.
- [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md): real-window Primer dark and light captures under Xvfb and lavapipe.
- [docs/TURBULENCE.md](docs/TURBULENCE.md): the nine turbulence profiles and how to apply them.
- [assets/samples/README.md](assets/samples/README.md): the eight sample scenes and how to open them.
- [assets/previews/](assets/previews/): rendered preview frames for the three 0.27.0 cinematic presets.

## License

MIT. See [LICENSE](LICENSE).

Presets and screenshots made with OpenEmber are yours to use.

## Credits

Made by [Cudic](https://github.com/opencodepers). Built with Rust, wgpu and egui.
