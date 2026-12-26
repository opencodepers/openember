# OpenEmber Web 0.32.0-web.2

Release date: 2026-12-26. Tag: `web-v0.32.0-web.2`.
Live: <https://opencodepers.github.io/openember/>

Built on the 0.32.0 core plus the new `CpuSolver::step_with_substep_hook`
method. The CPU reference solver still runs on the CPU in WebAssembly; no GPU
solver is claimed and no hardware-GPU result is claimed.

## Added

- **Per-substep volume forces.** `openember-core` adds
  `CpuSolver::step_with_substep_hook(volume, params, hook)`: it runs one frame
  like `Solver::step` and calls `hook(volume, substep_dt)` inside every substep
  after advection (and sub-grid turbulence) and before buoyancy, curl and
  turbulence — the same place the GPU solver dispatches its force pass. The
  desktop `Solver::step` path passes no hook and is unchanged. The web engine
  calls `volume_forces::apply_volume_forces` from the hook with the substep dt;
  force noise time stays the frame time, as on the GPU. `oe_force_calls()`
  reports how many force passes ran in the last frame (substeps × active volume
  forces); the check asserts it.
- **Force nodes that were still skipped:** none of the nine kinds is skipped on
  the web CPU path. The check now runs a volume-mode Force node of every kind
  (`wind`, `vortex`, `drag`, `line`, `toroidal`, `point_push`, `vector_field`,
  `vorticles`, plus `turbulence` above) and asserts each changes the volume
  fields; a Rust test does the same for all nine `ForceKind::ALL` values.
  Emitter-pin forces still shape emitter particles and injection as on the GPU
  path, not the volume pass. The desktop CPU fallback still runs no graph
  forces on the volume; the browser port is web-side only.
- **Timeline key dragging and interpolation editing.** Each key of the chosen
  volume parameter has a marker on a key lane under the timeline bar. Drag a
  marker along the frame axis to move the key (value and interpolation kept;
  landing on an occupied frame is refused with a message instead of dropping a
  key). An Interpolation menu sets the key at the current frame to Linear,
  Smooth or Step; the marker shape shows the kind (square, circle, diamond).
  Keys and interpolation are written into the real `.ember` timeline, survive
  Save/Open, and undo/redo. New keys take the interpolation chosen in the
  menu. Debug API adds `moveKey(path, from, to)` and
  `setInterpolation(path, frame, kind)`; `status().forceCalls` is added.
- **Check:** 67/67 checks (up from 60), adding force-pass counts, fixed-substep
  cost at 1 and 2 substeps, all-nine-kinds field effect, marker drag with real
  pointer events, Step and Smooth evaluation, undo of interpolation, and
  save/open of the moved key and interpolation. New screenshot
  `desktop-timeline-drag-1440.png`; refreshed timeline and layout screenshots.
  The timeline bar was compacted so the 1440×900 page still fits without
  scrolling.
- **Rust tests:** `cargo test -p openember-web`, 8 passed (new:
  `every_force_kind_changes_the_volume`).
- **Docs:** README, this note, CHANGELOG and ROADMAP updated.
- Local release wasm: 1,775,659 bytes (1,734 KB), SHA-256
  `99c4a167122fdebcee856d5f7bce75463edb86a326b5a9103bf15d82f359e7a7`.
  The live Pages build is 1,775,526 bytes, SHA-256
  `351f9009559da278a53d2c592787bcb7cc5879a871ea9a2c7641f411745fda9c`.

## Measured in the check (32³, headless Chromium, SwiftShader software GL)

Force cost, `campfire-night` with the substep count fixed and one full-domain
Check Force node, 3 runs of 10 frames, medians (solver frame times, forces
applied every substep):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 8.15 ms | — | 6.55, 8.86, 8.15 |
| 1 | Full-domain wind, strength 5.0, volume mode | 10.48 ms | +2.33 ms | 12.95, 10.48, 9.01 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 23.92 ms | +15.77 ms | 22.88, 24.13, 23.92 |
| 2 | No Force node | 17.88 ms | — | 15.26, 18.19, 17.88 |
| 2 | Full-domain wind, strength 5.0, volume mode | 24.38 ms | +6.50 ms | 31.87, 24.38, 20.30 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 49.29 ms | +31.41 ms | 49.29, 49.49, 46.46 |

The shared VM load moves the numbers: the two earlier runs on the 0.31.0 core
read 7.81 ms base, wind +3.33, turbulence +22.31 at 1 substep and 20.54 ms
base, wind +4.77, turbulence +40.21 at 2 substeps; then 8.04 / +2.17 / +17.07
at 1 substep and 17.04 / +4.46 / +31.51 at 2 substeps. The check budget is under 50 ms
added per force per frame at up to 2 substeps at 32³; above that a volume
force would be disabled instead of shipped. Cost scales with cells and noise
octaves (48³ is about 3.4× 32³) and with the substep count.

Force passes: fixed 1 substep gives 0/1/1 passes for base/wind/turbulence,
fixed 2 substeps gives 0/2/2; adaptive campfire runs 1 substep with no force
and 2 substeps (2 passes) with wind or turbulence.

Field effect over 24 frames from reset (previous per-frame pass in brackets):
base density sum 128.34, speed sum 8915.04; wind 244.22 / 33364.22 (was 258.14
/ 33076.16); turbulence 126.33 / 18109.89 (was 126.06 / 17956.49); particle-only
wind 128.34 / 8915.04, identical to base with 0 force passes.

All nine kinds: 6-frame runs from reset with a volume force of strength 5.0
change the fields for wind, turbulence, vortex, drag, line, toroidal,
point_push, vector_field and vorticles.

Timeline drag and interpolation (temp project with keys buoyancy 45 = 0.2,
75 = 6 and exposure 45 = 0.3, range 45..135):

- Dragging the buoyancy marker at frame 75 to frame 85 moves the key (frames
  45 and 85); value at frame 60 becomes 2.375 (linear between 0.2 and 6).
- Step on the frame 45 key makes value at frame 60 hold 0.2; marker class
  `oe-tl-key step current`.
- Smooth makes value at frame 60 = 2.03516 (smoothstep of 0.375 between 0.2
  and 6), unlike Linear 2.375.
- Undo restores Step (value 0.2); redo restores Smooth.
- Saved `.ember` is 45,197 bytes with keys `render.exposure@45:linear`,
  `sim.buoyancy@45:smooth`, `sim.buoyancy@85:linear`; reopening gives value
  2.03516 at frame 60 and no key at 75.

The page itself prints frame ms, solver step ms and fps for the viewer's
machine while playing; those live numbers are the only frame-rate readout this
project reports. No fixed frame rate is claimed here.

## Limits stated

- The force pass is a web-side CPU port; the desktop CPU fallback still runs no
  graph forces on the volume. Emitter-pin forces stay particle/injection only.
- Cost grows with substeps: at 2 substeps full-domain turbulence added
  40.21 ms per frame in the final run (31.51 ms in the earlier run). Smaller
  force boxes cost less in proportion to the cells they cover.
- Timeline UI covers five volume parameters. No curve editor, no vertical
  key-value drag, no key deletion by clicking, no interpolation choice when
  editing an existing key except through the menu on the current frame; keys
  for Emitter, Shape and preset paths from files still run.
- No GPU solver, no hardware GPU measurement, SwiftShader only. Not tested:
  iOS Safari, Firefox or a physical phone.
