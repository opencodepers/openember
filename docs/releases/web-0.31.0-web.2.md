# OpenEmber Web 0.31.0-web.2

Release date: 2026-12-26. Tag: `web-v0.31.0-web.2`.
Live: <https://opencodepers.github.io/openember/>

Built on the 0.31.0 core. The CPU reference solver still runs on the CPU in
WebAssembly; no GPU solver is claimed and no hardware-GPU result is claimed.

## Added

- **Force nodes on the smoke volume (CPU force pass).**
  `crates/openember-web/src/volume_forces.rs` ports
  `openember-gpu/src/solver/force.wgsl` to the CPU fields: all nine kinds
  (wind, vortex, drag, turbulence, line, toroidal, point, vector field,
  vorticles), the channel mask, box falloff, the Shape/Mask region cut (box,
  sphere, cylinder), the mask-chain strength scale (`force_scale`), drag
  damping, the 1.5 m/s per-call velocity cap and scalar transport from the
  one-step-old density/temperature copy. Forces set to `particles` mode stay
  out of the volume. The pass runs once per output frame before
  `CpuSolver::step` with the frame `dt` and only visits cells inside the force
  box. The desktop CPU fallback still runs no graph forces on the volume.
- **Timeline keys for volume parameters.** `Engine::step_once` evaluates the
  document timeline each frame for `sim.buoyancy`, `sim.turbulence`,
  `sim.vorticity`, `sim.gravity[0..2]`, `sim.dt` and `sim.cooling`; the page
  reads `render.exposure` and `render.emission` from the same timeline into
  the renderer look. `candle-study` and `explosion-breakdown` now animate.
- **Timeline bar in the page:** scrub slider over the range, frame / end / key
  count, parameter menu (Exposure, Emission, Buoyancy, Turbulence, Vorticity),
  value field, Add key / Update key, Remove key. Keys are written into the
  real `.ember` document timeline, survive Save/Open, and undo/redo. Moving
  back with the scrub bar resets and re-simulates to the target frame; forward
  moves step on. Playback stops at the range end; looping restarts at frame 0
  with cleared fields.
- **ABI:** `oe_timeline_value(path, frame)` (NaN when unkeyed) and
  `oe_volume_force_count()`.
- **Debug API:** `timeline()`, `timelineValue`, `seek`, `addKey`, `removeKey`,
  `status().volumeForces`.
- **Check:** 60/60 checks, adding Force mode/effect/cost and timeline
  evaluation, scrub, UI key edits, keyed solver/render changes, save/open and
  undo. New screenshot `desktop-timeline-1440.png`.
- **Rust tests:** `cargo test -p openember-web`, 7 passed.
- Local release wasm: 1,674,890 bytes, SHA-256
  `694d7e7926056fa62ed4acf5bf9c2b4e36e3d16e3baf10d62e4ef917e0e15a3c`.
  The live Pages build is 1,674,755 bytes, SHA-256
  `6d9aeb3fad4ceda81c40ea32ea335a16f9c71510fe0075d4f142b8aff0d476b2`.

## Measured in the check (32³, headless Chromium, SwiftShader software GL)

Force cost: `campfire-night` plus one full-domain Check Force node, 3 runs of
10 frames, medians:

| Setup | Solver step | Added | Samples |
| --- | --- | --- | --- |
| No Force node | 8.19 ms | — | 6.56, 8.19, 8.57 |
| Wind strength 5.0, volume mode, full domain | 13.62 ms | +5.43 ms | 13.62, 13.46, 14.17 |
| Turbulence strength 3.0, 2 octaves, both mode, full domain | 25.12 ms | +16.93 ms | 24.70, 25.12, 25.76 |

A force box smaller than the domain visits only the cells inside it. Cost
scales with cell count and noise octaves (48³ is about 3.4× 32³). The check
budget is under 50 ms added per force at 32³; above that a volume force would
be disabled instead of shipped. Earlier runs on the same shared VM read wind
+5.75 to +7.08 ms and turbulence +16.54 to +22.75 ms over 8.3–10.7 ms/step.

Field effect over 24 frames from reset: base density sum 128.34, speed sum
8915.04; wind 258.14 / 33076.16; turbulence 126.06 / 17956.49; particle-only
wind 128.34 / 8915.04 (identical to base, `volumeForces` 0).

Timeline: `candle-study` keys evaluate: exposure 2.6 at frames 0 and 45, 2.8
at 62.5, 3.0 at 80; turbulence 0.9 at 0, 1.3 at 70. Scrub to frame 80 reports
frame 80 and look exposure 3.0. Removing its turbulence keys changes the
24-frame run (density 30.85 → 30.49, speed 3398.25 → 3989.12). Keys added
through the bar (buoyancy 0.2 at frame 45, 6 at frame 75; exposure 0.3 at frame
45) give 3.1 at frame 60; the keyed 24-frame run differs from base (density
128.34 → 120.61, speed 8915.04 → 8875.34; look exposure 0.3; canvas probe mean
32.12 → 29.86). Saved `.ember` is 45,198 bytes with 3 linear keys and reopens
with the same values (buoyancy at 60 = 3.1, exposure at frame 0 = 0.3). Remove
key drops to 2 keys; undo restores 3.

The page itself prints frame ms, solver step ms and fps for the viewer's
machine while playing; those live numbers are the only frame-rate readout this
project reports. No fixed frame rate is claimed here.

## Limits stated

- CPU force pass runs once per frame, not once per substep as the GPU solver
  does; the desktop CPU fallback runs no graph forces on the volume.
- Timeline UI covers five volume parameters only; no curve editor, key
  dragging or interpolation editing. New keys are linear; interpolation stored
  in the file is read. Emitter and Shape keys from the file still run.
- No GPU solver, no hardware GPU measurement, and the check runs with
  SwiftShader only. Not tested: iOS Safari, Firefox or a physical phone.
