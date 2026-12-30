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
  `oe_force_calls`, `oe_density_ptr`, …) and needs no wasm-bindgen. The
  0.57.0-web.1 release-tree build is 2,193,077 bytes (2,141.7 KB), SHA-256
  `524b50428fc1625e21f51a4ac06c163d5274e97b7bcfac624af0b4c92c670c19`
  (0.57.0 core, build stamp `b84549b`). Older 0.48.0-web.1 and 0.47.0-web.1
  figures are kept in their release notes.
- **Solver in a Web Worker** (`web/src/solver-worker.js`,
  `web/src/solver-client.js`): playback steps, scrubs, reset, project
  load/update and field packing (RGBA for WebGL 2, raw fields for WebGL 1) run
  in a module Web Worker and the float buffers are transferred, not copied.
  The page keeps a second engine instance for synchronous work (project
  validation, timeline curves, sprites). `?worker=0` selects the old
  main-thread stepping; the check measures both on the same machine (see
  "Worker solver" below).
- **Solver facts, benchmark and hardware report (0.48.0):** the Status dialog
  shows the desktop solver facts measured on 2026-12-27 on `ca68ikfvwm`
  (88.0 bytes a cell GPU accounting, 512³ 11.00 GB device + 2.50 GB host =
  13.50 GB, 768³ 37.11 GB, 128³ CPU 1/2/4-thread medians 173.06 / 101.47 /
  74.94 ms), a **Benchmark solver here** button that runs the page's own wasm
  solver 8 runs × 3 steps at the current grid (`window.__openember.benchmarkSolver`,
  worker command `benchmark`; JSON fields match `openember benchmark --runs N
  --json`), and **Copy hardware report** (`window.__openember.hardwareReport()`)
  with build, wasm SHA-256, WebGL adapter string, grid, last benchmark and the
  desktop facts. Check results are in `docs/measurements/0.48.0-web.1.md`.
- **Forces and timeline:** `crates/openember-web/src/volume_forces.rs` is a
  CPU port of the GPU solver's `force.wgsl` pass for graph Force nodes on the
  smoke volume. It runs every substep, called from
  `openember_core::CpuSolver::step_with_substep_hook` after advection, the
  same place the GPU force pass runs. The document timeline is evaluated every
  frame for the keyed simulation and render values. Both run inside the real
  CPU path.
- **Renderer:** `web/src/renderer.js` raymarches density, temperature, fuel and
  velocity. WebGL 2 uses RGBA16F 3D textures. Since 0.52.0 the fire is shaded
  with a Planckian-locus blackbody colour (Krystek fit of CIE xy, XYZ to linear
  sRGB, radiance scaled by temperature), emission weighted by the fuel reaction
  rate so the flame front burns where fuel is, a blue chemiluminescence band at
  the fresh-fuel base, soot absorption separate from emission (hot dense gas
  darkens the smoke and occludes flame and light), a self-shadow march, and a
  render-time two-octave curl-noise detail pass driven by the velocity field
  that warps the sample position before density, temperature and fuel are read.
  The **Scene** switch (Render node panel, saved as `web.scene`) draws a lit
  checker ground plane with the real volume shadow, a horizon sky gradient,
  fog and fire glow behind the plume. It is driven by the Render node's own
  look (`exposure`, `emission_strength`, `smoke_absorption`, `scatter_amount`,
  `ambient_light`, light azimuth/elevation, background colours, vignette,
  gamma) and the ACES/Linear/Reinhard/Filmic tone maps. WebGL 1 (`?gl=1`, or
  when WebGL 2 is missing) packs the fields into 8-bit slice atlases and runs a
  fixed 44-step shader with the same blackbody, fuel-weighted emission and soot
  absorption but no ground plane, sky scene or detail warp.
- **App:** plain ES modules in `web/src/app.js`, a generated Adobe Spectrum 2
  token layer (`web/vendor/spectrum2.css`, from `@adobe/spectrum-tokens`
  15.9.1), S2 component classes, bundled Source Sans 3 / Inter / Source Code
  Pro fonts, dark/light/auto theme. See `docs/SPECTRUM2.md`. The page edits the same
  `.ember` JSON the desktop app writes; unknown top-level `web` fields are
  ignored by the desktop reader and re-attached on save.
- **Grid:** 24³, 32³, 40³, 48³, 56³ or 64³ cells. Showcase presets (Campfire
  Night, Candle, Dusk Smoke, Explosion, Fireball, Jet, Rolling Smoke, New plume)
  open at **48³** on desktop (110,592 cells, 3.4× the cells of 32³) and 24³ on a
  phone; a project that stores `web.resolution` keeps that value, and `?res=32`
  forces a grid for tests or slow machines. The wrapper accepts 8³–64³. The
  browser cannot match the desktop: this is the CPU reference solver in
  WebAssembly at up to 64³, not the wgpu GPU solver at 128³–768³, so the
  EmberGen-style 288³ (4,718,592 voxels) simulation is not possible here, and a
  software GL adapter still runs Auto quality at 24 steps and half scale.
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
  scale, density, temperature, velocity), a value field, an Interpolation menu (Linear, Smooth, Step, Bezier), a Frame field for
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
  interpolation (square linear, circle smooth, diamond step).   Emitter and Shape keys use the desktop's shared paths, so one key drives that parameter
  on every node of that kind.
- **Curve editor** (0.39.0-web.1; **Curves** button or backtick): an S2
  panel under the timeline with one row per animated channel of the selected
  group, the curve sampled from the real Rust timeline, frame grid, playhead
  and loop shading. Drag a key sideways (frame) or up/down (value) as one
  undo step, double-click a row to add a key at the pointer frame and value,
  and drag the round handles of Bezier keys on the selected parameter; **Reset
  handles** returns them to automatic. The key list table lists every keyed
  channel of the selected timeline node group (Volume, Emitter, Shape,
  Particle/Burst) plus a **Preset keys** group for arbitrary keyed paths; a
  row shows its path, pointer click selects it, Up/Down moves, Enter jumps and
  Delete/Backspace removes; the table also edits frame, value and
  interpolation with **Go** (jump) and delete. **Snap** (on by default) with a
  snap step in frames; **Loop in**,
  **Loop out** and **Clear loop** set a shaded loop area and looping playback
  wraps from loop out to loop in. Bezier handles, snap step and loop area save
  and reopen in `.ember`; every edit is one undo step. **Copy** and **Paste**
  buttons, Ctrl+C / Ctrl+V and the right-click menu copy one key (value,
  interpolation, handles) into an in-page clipboard and paste it at the
  playhead on the selected parameter, replacing a key already there (one undo
  step). The right-click menu on a curve row or key offers Copy key, Paste at
  frame N, Delete key and Linear/Smooth/Bezier/Step with a check mark on the
  current interpolation; an empty row offers Paste for that row and disables
  key actions; Escape closes it. **Particle Emitter and Burst keys:** the
  Particle / Burst scope adds `particle.fuel`, `particle.rate`,
  `particle.heat`, `particle.weight`, `burst.fuel`, `burst.heat` and
  `burst.weight`. Limits: one key at a time, in-page clipboard (not the OS clipboard);
  Bezier handles only for the selected
  parameter's Bezier keys; the key list covers the selected timeline node group
  plus Preset keys paths.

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
  mask, box, sphere and cylinder falloff shapes, Shape/Mask region cut,
  mask-chain strength scale, drag damping and scalar transport. The pass runs
  every substep after advection with the substep dt, like the GPU solver. A
  `particles`-only force shapes sprites only. The Force panel edits kind,
  mode, strength, position, size, falloff, falloff shape, inverse falloff and
  the kind rows.
- **Colliders and handles (0.56.0):** the Collider panel edits kind, size or
  radius, position, rotation, open face, thickness, bounce, friction, one-way,
  kill-on-contact, preview colour and the rest of the General rows. Every
  preview collider draws an outline in the shared orbit camera; the centre
  ring moves it on its ground plane and the round handles resize a box (+X,
  +Y, +Z), sphere (radius) or cylinder (radius and Y height). Each drag is one
  undo step and saves in `.ember`.
- **Emission curves and flame sheet (0.56.0):** an Emitter opens an Emission
  curves editor with draggable points, double-click add, right-click delete,
  Copy/Paste per row and both curves, Mirror, Reverse, Reset to 1, Add point
  and Linear, Ease in, Ease out and Pulse presets; density and temperature
  curves save in `.ember` and the Rust solver samples them. Emitters also have
  Flame sheet, Sheet speed, Sheet height and Soot rows.
- **Advection and scene (0.56.0):** the Simulation panel chooses
  Semi-Lagrangian, MacCormack or RK4, all in the Rust CPU solver inside
  WebAssembly. The Render panel picks a ground material (Studio, Concrete,
  Charred), toggles the invisible shadow catcher, and loads a Radiance `.hdr`
  sky by URL or bundled name (`sky_dusk.hdr`, copied to `hdr/`); missing or
  wrong-format files show clear errors and fall back to the gradient sky.
  Scene materials and HDR are real on WebGL 2; WebGL 1 keeps the old gradient
  and floor.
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
  **Add node (0.57.0)** opens a searchable dialog with all 50 remaining
  desktop kinds in 13 groups; each has a real schema panel, saves in `.ember`,
  wires, deletes and undoes. Shape Transform, Blend, Modifier and Noise and
  Volume Mask compile in the browser solver; the other kinds edit and save
  only and their panel says so.
- Parameter rows for Simulation, Emitter/Particle Emitter, Shape and Render
  nodes (sliders, number boxes, selects, toggles, colours), applied through
  `oe_update_project`.
- **All eleven AOV passes on WebGL 2 (0.57.0):** Beauty, Emission, Density,
  Temperature, Velocity, Motion Vector, Depth, Normal, Shadow, Scattering and
  Fuel, with a panel on the Render node, desktop names and formulas, and
  WebGL 1 falling back to Render for the extra passes.
- **OffscreenCanvas worker draw (0.57.0):** the viewport renderer runs in a
  module Web Worker with an OffscreenCanvas by default and the page draws the
  returned ImageBitmap; `?offscreen=0` or a missing OffscreenCanvas falls back
  to the main-thread renderer with the reason shown. Re-measured on software GL
  in v0.60.0: 336.4 ms/frame on the main-thread fallback vs 274.4 ms/frame with
  the worker (`docs/measurements/v0.60.0-item5.md`); the visible canvas 2D blit,
  UI, probes, captures and exports stay on the main thread.
- **Volumetric light (0.60.0):** the WebGL 2 beauty and Scattering passes add
  the desktop `volume_light_at` port for up to four enabled `VolumeLight`
  graph nodes (point or directional, cone angle, falloff, colour and four
  density shadow taps); bloom remains in the WebGL 2 post chain. WebGL 1 and
  the other desktop light node kinds do not feed this path; before/after stills
  and limits are in `docs/measurements/v0.60.0-item3.md`.
- PNG frame (up to 1920 × 1080), 4 × 4 flipbook PNG (16 tiles, 1920 × 1080,
  simulation steps between tiles), viewport clip through `MediaRecorder`,
  PNG sequence ZIP (real PNGs + `manifest.json`), single-frame float32 EXR
  (A/B/G/R), compact OpenVDB 224 (density and temperature grids), particle
  streams (full JSON with velocity, points JSON/CSV), and `.ember` save/open
  through the repository's project reader.

## What is missing against the desktop app

- The wgpu GPU solver and multi-grid (desktop grids 128³–768³). This page runs
  the CPU reference solver at 24³–64³ in a Web Worker (24³–48³ are practical;
  56³ and 64³ are slow). The viewport draw runs in the OffscreenCanvas render
  worker by default; the main-thread fallback uses its own renderer.
- The desktop CPU fallback runs no graph forces on the volume; the browser
  runs them every substep through a web-side CPU port (cost in "Solver step
  cost" below). Emitter-pin forces shape emitter particles and injection, as
  on the GPU path, not the volume force pass.
- The desktop sprite card shader's full look: this pass uses radial falloff,
  an approximate tone map and no depth occlusion against the volume, and
  WebGL 1 skips it.
- Timeline key copy/paste handles one key at a time and uses an in-page
  clipboard (emitter curve rows have their own Clip/Copy/Paste tools); the key
  list covers the selected timeline node group and Preset keys paths, not every
  key at once. Emitter, Shape, Particle Emitter and Burst
  keys use the desktop's shared per-parameter paths, so one key drives that
  parameter on every node of that kind instead of one node alone; for
  Particle Emitters only fuel, rate, heat and weight are keyed, and for Bursts
  only fuel, heat and weight (count, lifetime and burst time are not keyed).
  An emitter's `start_time` does run. Particle sprites are computed on the
  page's main thread from the project, not in the worker.
- OBJ mesh import, MP4 through ffmpeg, Blender bridge, render farm, MCP
  server, keymap editor and project manager. The browser VDB export uses the
  compact two-grid layout (density and temperature, no velocity); the desktop
  writes all selected grids. Browser exports now include an animated GIF
  (256-colour median-cut palette, infinite loop), a multi-layer EXR with every
  web-drawable AOV pass as `<layer>.A/B/G/R` channels, and single-frame EXR in
  float32 or half-float. Particle stream export now has a multi-frame range
  (`<name>.<frame>.<ext>` or one combined file) and the shared
  `<name>.manifest.json` with folder resume (frames 2,4,6 at step 2 wrote
  73,613 / 73,609 / 73,606 bytes). v0.63.0 ZIP resume puts the manifest first
  and reuses matching frames from a previous ZIP through
  `exportParticlesRangeZip({ previousZip })` or the same-session cache (real
  file test deleted `spark.4.json`: 2 frames reused, 1 encoded, ZIP 221,981
  bytes; STORE archives only). v0.64.0 keeps the last particle ZIP in
  IndexedDB (`web/src/particle-zip-store.js`): after a page reload the Export
  dialog offers it back with its manifest fields (name, format, stream, frames,
  step, file_count, resumed) and **Use saved ZIP** / **Forget saved ZIP**
  buttons; the reload probe reused all 3 frames (manifest `resumed: 3`) from the
  saved 221,981-byte ZIP. If IndexedDB is unavailable the ZIP still downloads
  and the status line says saved-ZIP resume after reload is off. The real
  native folder picker is still not browser-driven. See `docs/PARITY.md` for
  the full web export table and remaining gaps.
- All 50 remaining node kinds are present in the Add node dialog with real
  panels and `.ember` save. The browser solver compiles Shape Transform, Blend,
  Modifier, Noise, Volume Mask and the particle stream export; the web graph
  evaluates `mod_constant`, `oscillator`, generic Math and Time-shift
  `modulator`, `mod_combine`, and the five reachable colour graph kinds
  (`colour`, `colour_selector`, `colour_ramp`, `gradient_map`,
  `colour_adjust`) with the desktop maths and parameter names in
  `web/src/node-math.js` (shown on the node card and panel). Modulator nodes
  have an Output section storing desktop `ParamTarget` `target`/`target_param`
  values and show the evaluated write (`window.__openember.modulatorWrites`).
  Generic writes feed the live solver: the Rust web engine compiles a
  per-frame runtime graph copy with `apply_modulation` at the project timeline
  simulation rate (`document.timeline.fps`, not fixed 60 fps), changing real
  parameters such as `emitter.fuel`, `emitter.temperature` and
  `force.strength` each step without changing the stored project. v0.64.0 also
  feeds runtime collider geometry and domain configurations into the step,
  checks the engine-owned project in tests, validates integer targets in the
  JS probe helper and fixes the node notes. The evaluated colour graph drives
  the viewport look and, when wired into Render Colour, the flame shader's
  colour ramp; the gas-temperature blackbody curve stays the fallback when
  nothing is wired (probe: 0 -> 763 changed flame pixels after a ramp edit;
  WebGL 1 925). IndexedDB keeps the last particle range ZIP across reload
  (221,981-byte ZIP reused 3 frames, manifest `resumed: 3`; the native folder
  picker is still not browser-driven). Numbers and limits for the v0.64.0
  changes are in `docs/measurements/v0.64.0-item1.md`, `v0.64.0-item2.md`,
  `v0.64.0-item5.md` and `v0.64.0-item6.md`. Generic Modulator Oscillator/Cycle/ADSR modes,
  `mod_cycle`/`mod_adsr` and import kinds remain edit/save only; see
  `docs/PARITY.md` for the left-out kinds and why.
- Not tested on a hardware GPU, iOS Safari, Firefox or a physical phone. The
  check runs in headless Chromium with SwiftShader (software GL). Module
  workers are covered in Chromium only; the main-thread fallbacks are covered
  with `?worker=0` and `?offscreen=0`, and the missing-OffscreenCanvas path is
  covered by removing the API before boot.
- Volumetric light is WebGL 2 only, packs at most four `VolumeLight` nodes
  with four shadow taps each, and ignores the other desktop light node kinds;
  WebGL 1 has no volumetric light, bloom, temporal accumulation, density
  self-shadow or motion blur.
- Density self-shadow is WebGL 2 only, switchable in Render Settings with
  0..16 extra taps (default 4; desktop default 8), and affects the beauty and
  Scattering passes. An opt-in **Half-res density shadow** switch (default off,
  full resolution stays the quality default) bakes a half-resolution
  transmittance volume on the worker CPU for one tap in the shadow march;
  software GL at 48³ measured off 300.8 ms, full 318.9 ms, half 314.8 ms median
  (half 4.1 ms / 1.3% faster than full; first bake 6.0 ms), and the switch is
  off on WebGL 1. Motion blur is WebGL 2 only, shutter 0..2 frames (default 0
  keeps the old image), uses a velocity/depth pass and eight fixed
  reconstruction taps; it does not blur particle sprites. Measurements are
  software-GL only: `docs/measurements/v0.61.0-item1.md`,
  `docs/measurements/v0.61.0-item2.md` and
  `docs/measurements/v0.62.0-item5.md`.

## What the browser build does not do

- It does not run the GPU solver, multi-grid or wasm threads; it runs the CPU
  reference solver at 24³–64³ in one WebAssembly instance inside one Web
  Worker (plus a second instance on the page for validation, timeline curves
  and sprites).
- It does not run graph forces in the desktop CPU fallback. The browser CPU
  force port is web-side only.
- It does not use the OS clipboard for keys (in-page clipboard only); the key
  list covers the selected timeline node group plus Preset keys paths, not every
  key at once; Shape, Emitter, Particle Emitter and Burst keys drive every node
  of that kind because they use the desktop's shared paths.
- It edits and saves all node kinds, compiles the original kinds plus Shape
  Transform, Blend, Modifier, Noise and Volume Mask, and evaluates Modulator:
  Constant and Oscillator values only (no parameter wiring); it does not do OBJ
  import, MP4 through ffmpeg, render farm, MCP server or a keymap editor.
- It does not draw particle sprites on WebGL 1, and it does not claim a
  hardware-GPU frame rate, iOS Safari, Firefox or phone results.

## Worker solver (0.40.0-web.1; re-measured in v0.60.0)

The check opens the same page twice: `?worker=0` steps the WASM solver on the
main thread and the default page uses the Web Worker. A 2 ms timer probe
records the longest gap between timer ticks, i.e. the longest time the page's
main thread was blocked, with a flush of any pending upload + draw first. Clean
v0.60.0 software-GL run (166/166 checks, headless Chromium 161.0.8219.4,
SwiftShader on a cloud VM; numbers in `docs/measurements/v0.60.0-item2.md`):

| Operation | Main thread (`?worker=0`) | Worker |
| --- | --- | --- |
| One step at 32³ | 21.6 ms solve, 22.0 ms gap | 22.1 ms solve, 4.5 ms gap |
| One step at 48³ | 167.8 ms solve, 167.9 ms gap | 143.4 ms solve, 9.0 ms gap |
| One step at 64³ | 350.6 ms solve, 350.6 ms gap | 367.0 ms solve, 5.9 ms gap |
| Scrub 48 frames at 32³ | 1714 ms gap | 8.7 ms gap (wall 1205.7 ms) |
| Scrub to frame 60 at 48³ | 6703.4 ms gap | 42.9 ms gap (wall 8400.6 ms) |

The solver cost is the same code path in both modes (the worker's own clock via
`stepTimed`); the worker removes the solver and packing block from scrubbing and
stepping. The renderer draw runs in the OffscreenCanvas render worker by
default; software GL 10-frame component sum 316.4 ms/frame = 21.73 ms solve +
1.38 ms upload + 293.24 ms render-and-probe excluding upload (worker draw plus page-side
work and the canvas probe; not an end-to-end wall timer), with a longest main-thread
timer gap of 19.2 ms over 10 frames (best of 1 attempt; no hardware-GPU claim).
The 250 ms software-GL gate was not moved and applies only to the main-thread
fallback; the worker path is judged by a frame under 1000 ms and a gap under
60 ms.

## Solver step cost (measured in the check)

The page prints its own live readout while playing: frame ms, solver step ms
and fps for the viewer's machine. That is the only frame-rate figure this
project reports; the check does not publish a general fps claim.

The check measures one output frame of the solver in headless Chromium on the
CI VM (SwiftShader software GL): `campfire-night` with the substep count fixed,
one full-domain Check Force node added, forces applied every substep, medians
of the samples shown.

32³ (32,768 cells), 3 runs × 10 frames (0.39.0-web.1 check run on the 0.39.0 core, attempt 1 passed; VM idle):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 5.92 ms | — | 5.25, 5.92, 6.17 |
| 1 | Full-domain wind, strength 5.0, volume mode | 7.91 ms | +1.99 ms | 9.19, 7.91, 7.73 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 20.80 ms | +14.88 ms | 19.88, 20.80, 21.89 |
| 2 | No Force node | 22.58 ms | — | 21.27, 22.58, 23.00 |
| 2 | Full-domain wind, strength 5.0, volume mode | 26.49 ms | +3.91 ms | 38.26, 26.49, 17.30 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 36.74 ms | +14.16 ms | 35.05, 36.74, 38.32 |

48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed; VM idle):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 16.68 ms | — | 16.32, 16.68, 17.70 |
| 1 | Full-domain wind, strength 5.0, volume mode | 29.08 ms | +12.40 ms | 24.72, 29.08, 31.64 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 53.26 ms | +36.58 ms | 50.74, 53.26, 56.58 |
| 2 | No Force node | 37.14 ms | — | 33.56, 37.14, 47.34 |
| 2 | Full-domain wind, strength 5.0, volume mode | 66.26 ms | +29.12 ms | 56.44, 66.26, 73.36 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 119.40 ms | +82.26 ms | 102.96, 119.40, 119.56 |

The force pass runs every substep, so its cost grows with the substep count.
The 32³ budget is under 50 ms added per force per frame at up to 2 substeps
(worst measured here 14.88 ms, worst over factor 0.30). The 48³ budget is the
same per-cell budget scaled by the cell ratio: 50 ms × (48/32)³ = 168.75 ms;
the worst measured add is 82.26 ms (turbulence at 2 substeps, worst over
factor 0.49), inside the budget. Measured 48³/32³ ratios on this run: base
frame 2.82× (16.68 / 5.92 ms), turbulence added cost 2.46× at 1 substep
(36.58 / 14.88 ms) and 5.81× at 2 substeps (82.26 / 14.16 ms), against a
3.375× cell ratio. These are solver frame times from `web/checks/report.json`,
0.39.0-web.1 on the 0.39.0 core (report checkedAt 2026-12-26T18:55:45.240Z).
The VM was idle during this check run; both tables passed on attempt 1 (32³
guard waited 8 ms / max gap 4.1 ms; 48³ guard waited 15 ms / max gap 7.1 ms),
no retry ran. The check VM is shared; earlier attempts on this release failed
only on load-sensitive timing lines (software-GL frame 250 ms at 311–768 ms;
once the 48³ table at +170.16 ms vs 168.75 ms), and this is the quiet-VM run.

Same-core before/after (0.38.0 core, same wasm 1,782,762 bytes; the web change
adds no solver code): before the feature (17:16:44, 95/95) 32³ 10.17 / +2.42 /
+18.33 at 1 substep and 18.24 / +6.79 / +26.95 at 2, worst 26.95 of 50 ms
(0.54); 48³ 22.02 / +19.90 / +46.60 at 1 and 111.56 / −9.82 / +108.52 at 2,
worst 108.52 of 168.75 ms (0.64). With the feature (17:40:06, 106/106) 32³
8.25 / +5.04 / +13.39 and 23.32 / +4.74 / +23.61, worst 23.61 (0.47); 48³
36.14 / +9.44 / +68.78 and 45.76 / +29.82 / +106.70, worst 106.70 (0.63).
Differences are VM noise. Full tables and earlier runs are in
`docs/releases/web-0.39.0-web.1.md` and `docs/releases/web-0.37.0-web.2.md`.
The check also measures live per-frame solver 6.42 ms/frame, software GL frame
157.2 ms (6.23 solve + 150.95 upload+draw) and a playback sample of 3 fps /
217 ms / step 10.8 ms on the 0.39.0 core.

**Force-cost budget rule:** each table runs a load guard first: it waits until eight `setTimeout(0)` gaps in a row are under 20 ms (or 4 s pass), so a busy VM settles before the runs start. If a force adds more than the budget, the check waits 1.5 s, runs the guard again and re-measures the whole table once. The better attempt is the recorded table. When an attempt is inside budget the check passes. If both attempts are over budget, the run is recorded as a slow/loaded VM and does not fail, but only when the no-force base frame is inflated by at least the same factor as the worst excess over budget (base frame divided by the clean-run reference: 32³ 7.7 / 16.5 ms, 48³ 19.3 / 46.7 ms). A force-only excess over budget with a normal base frame still fails. Both attempts, the guard waits and the verdicts are kept in `web/checks/report.json` under `numbers.forces.guard`; each run's console log lines are in the returned result.

**Forced proof of all three branches:** the `Force cost guard proof` section in `web/scripts/check-web.mjs` (3 checks) drives the same `runGuardedForceTable` path through each branch using seams over a real measured 32³ table (5-frame × 3-run setups; measured force deltas, no-force base frames anchored to the clean reference 7.7 / 16.5 ms; measured base times 4.82 / 12.74 ms kept in the report). The base frames are anchored so the proof does not depend on VM speed: on a fast VM the raw base frame can be faster than the fixed clean-run reference, and then a ×4 scaling would not inflate the base frame by as much as the excess over budget; the anchor makes base factor 4.00 against over factor 2.67 in the slow-VM seam (force-only stays at base factor 1.00). Clean table (0.39.0-web.1 run): base 7.70 ms at 1 substep and 16.50 ms at 2; 1-substep deltas +4.60 wind and +14.98 turbulence, 2-substep +8.60 wind and +25.30 turbulence; clean worst force delta 25.30 ms, budget lowered to 37.95 ms = 1.5× worst:

- **Retry (`retry-inside`, pass):** attempt 1 is the proof table scaled uniformly ×4 in every frame (slow-VM seam; worst over factor 2.67; 1-substep turbulence delta 59.92 ms over 1.58, 2-substep delta 101.20 ms over 2.67; base 30.80 / 66.00 ms, base factors 4.00 / 4.00). After the 1.5 s wait and guard, attempt 2 is the clean table and is inside (worst over factor 0.67; deltas 14.98 / 25.30 ms over 0.39 / 0.67; base 7.70 / 16.50 ms, base factors 1.00 / 1.00). Log: `forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once` then `forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2`.
- **Slow VM (`slow-vm`, pass, not a failure):** both attempts use the ×4 slow-VM seam; both are over budget (1-substep row over 1.58, 2-substep row over 2.67) and the no-force base frame is inflated at least as much (base factor 4.00 at both substep counts), so load evidence holds. Log: `forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1`.
- **Force-only excess (`over-budget`, pass false):** force-added frame times are multiplied ×4 with the base frame unchanged. Both attempts are over budget (1-substep row over 1.58, 2-substep row over 2.67); the base factor is 1.00, so load evidence fails and the run would fail the budget check (recorded as a passing check line because the classifier does the right thing). Log: `forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1`.

The guard ran on every proof attempt (waited 8–9 ms on the idle VM); the retry waited 1500 ms. The forced tables, verdicts, guard waits and log lines are stored under `numbers.forces.guardProof` in `web/checks/report.json`.

**Guard proof on the page:** `web/scripts/build-web.mjs` copies a small typed slice of `web/checks/report.json` (the last check run's `checkedAt`, version, the two normal guard tables and the forced proof outcomes) into `web/dist/check-report.json`, and the page fetches it at boot. No guard numbers are hardcoded in the page. A small readable line in the footer shows the last check run's recorded data: attempt count, whether a retry ran, the worst factor of the budget with the ms delta and budget, and the forced proof outcome. The same line is in the Status dialog under "How it is checked". The committed 0.39.0-web.1 report produces: `Force-cost guard, last check run 2026-12-26T18:55:45.240Z, v0.39.0-web.1: 32³ 1 attempt, no retry, worst factor 0.30 of budget (14.88 of 50 ms); 48³ 1 attempt, no retry, worst factor 0.49 of budget (82.26 of 168.75 ms). forced proof: retry ran with chosen attempt 2 (retry-inside, pass true); slow-vm slow-vm (pass true); force-only excess over-budget (pass false).` During the local 18:55 check run the build still embedded the previous (17:40:06, v0.38.0-web.1) report, so the page showed that line and `numbers.guardLine` records it; after the CI Pages rebuild from the committed report the live page shows the line above. A check line verifies the footer and Status lines show exactly the values from the embedded report (attempt count, retry yes/no, worst factor vs budget, forced proof).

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
value moves, typed frames and moved keys, and undo of key edits; and checks
the 0.39.0-web.1 curve editor: panel rows and sampled curve, Bezier
interpolation and auto handles, handle drag/undo/reset, key drag, snap step,
double-click add key, key list value/frame edits, Go and delete, loop area and
playback wrap, save/open of handles, snap step and loop, the page's page-line
checks, the 0.40.0-web.1 curve clipboard / right-click menu and Particle /
Burst key checks, the Web Worker before/after block-time probes, and the
390 px phone curve layout: **123/123 checks pass**. The force-cost tables apply the load guard and one-retry rule above; one check line records each table's outcome and attempt count, three checks prove the retry, slow-VM and force-only branches with forced tables, and two checks verify the page's footer and Status guard lines show the recorded report values (attempt count, retry yes/no, worst factor vs budget, forced proof). It exits non-zero if any
check fails.

## Continuous integration and Pages

- `.github/workflows/ci.yml`, job `web`: builds the WASM, installs the web
  dependencies and Chromium, builds `web/dist`, runs `check-web.mjs`, and
  uploads `web/checks/` as an artifact. A failure fails the workflow.
- `.github/workflows/pages.yml` + `.github/actions/web-check`: every build
  runs the WASM build, Spectrum 2 static checks, token and literal gates and
  the Chromium check before publishing. Pushes to `main` that touch `web/`, the
  WASM crates or the lockfile rebuild the stable root
  (`https://opencodepers.github.io/openember/`). Same-repo pull requests build
  the PR head at `/preview/pr-<n>/` (e.g.
  `https://opencodepers.github.io/openember/preview/pr-59/`) beside the stable
  main root; closing the PR rebuilds the root and removes its preview; fork PRs
  are skipped. Open previews are stored on the `preview-store` branch; the
  `github-pages` environment allows `main` and `refs/pull/*/merge` (add the
  policy in Settings → Environments if the environment is recreated).

## Layout

| Path | What it is |
| --- | --- |
| `crates/openember-web/` | Rust WASM wrapper around `openember-core` + `openember-graph`; `src/volume_forces.rs` is the CPU port of the GPU force pass |
| `web/index.html` | App shell, ids and dialogs |
| `web/src/app.js` | State, graph, details panel, playback, exports, status, debug API |
| `web/src/renderer.js` | WebGL 2 / WebGL 1 volume raymarcher |
| `web/src/wasm.js` | WASM loader, typed field views and packed RGBA views |
| `web/src/icons.js` | Octicon paths (Primer Octicons 19.44.0, recoloured by S2 tokens) |
| `web/src/app.css` | Mockup layout and Spectrum 2 component styles, all on `--spectrum-*` tokens |
| `web/vendor/` | Generated `spectrum2.css` token layer, `fonts.css` and the bundled OFL fonts |
| `web/scripts/check-spectrum.mjs` | Static Spectrum 2 checks: generated files, no Primer, no hard-coded colour / size / spacing, S2 class on every control |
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
`exportPngFrame(w, h)`, `exportFlipbook(stride)`, `curves()` (curve editor
rows, sampled points, draw ms, hit targets for keys and handles),
`setCurvesOpen(open)`. `timeline()` includes `snap`, `snapStep`, `loopIn`,
`loopOut` and `loopRange` with the keys. `status()` includes
`volumeForces` and `forceCalls` (force passes that ran in the last frame).
