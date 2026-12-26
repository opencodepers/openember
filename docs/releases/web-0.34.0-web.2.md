# OpenEmber Web 0.34.0-web.2

Release date: 2026-12-26. Tag: `web-v0.34.0-web.2`.
Live: <https://opencodepers.github.io/openember/>

Built on the 0.34.0 core. The CPU reference solver still runs on the CPU in
WebAssembly; no GPU solver is claimed and no hardware-GPU result is claimed.

## Added

- **Emitter timeline keys reach the injection step.** `Engine::step_once` now
  applies the desktop inspector's Emitter paths (`emitter.fuel`,
  `emitter.rate`, `emitter.temperature`, `emitter.weight`) to a per-frame copy
  of the compiled emitters, with the same rules as
  `openember-app::keyed_params::apply_emitter_keys`: fuel and rate multiply,
  rate also scales the mesh sample density, temperature overrides the compiled
  heat and weight is clamped to 0..1. Non-Emitter sources (particle emitters,
  bursts) are left alone. Shape paths (`shape.position.0..2`,
  `shape.rotation.0..2`, `shape.scale`, `shape.density`, `shape.temperature`,
  `shape.velocity`) already reached the sampler through
  `openember_graph::shape_keys::animated`; the check now proves they change
  the injected fields.
- **Timeline parameter menu grouped by node.** The Key menu has an optgroup
  for Volume and one for each Emitter node and each Shape node. Selecting an
  Emitter or Shape in the graph opens that node's parameters: Emitter = Fuel,
  Rate ×, Temperature, Blend weight; Shape = x/y/z position, pitch/yaw/roll,
  scale, density, temperature, velocity. Emitter and Shape keys use the
  desktop's shared per-parameter paths, so one key drives that parameter on
  every node of that kind (shown in the README and Status dialog).
- **Timeline key gestures:** drag a key marker sideways to move its frame and
  up/down to change its value (100 px of vertical drag spans the parameter's
  slider range, clamped to it; a live value label shows while dragging);
  a plain click selects the key and Delete, Backspace or Remove key deletes
  it. The interpolation menu applies to the selected key when there is one.
  Undo/redo cover value drags, frame moves and deletes; keys save in `.ember`
  and reopen.
- **48³ force cost table in the check** (5-frame runs × 3, fixed substeps,
  same setups as the 32³ table) with a per-cell budget scaled from the 32³
  budget (50 ms × (48/32)³ = 168.75 ms added per force per frame at up to 2
  substeps).
- **Rust tests:** `cargo test -p openember-web` runs 10 tests, adding
  `emitter_keys_write_fuel_rate_temperature_and_weight` and
  `emitter_and_shape_keys_change_the_injected_fields`.
- **Check:** 78/78 checks, adding the 48³ cost and budget checks, vertical
  value drag with undo, click-select + Delete with undo, Emitter and Shape
  menu checks, keyed field changes and `.ember` save/open of Emitter and
  Shape keys. New screenshot `desktop-timeline-nodes-1440.png`.
- Local release wasm: 1,764,130 bytes (1,723 KB), SHA-256
  `f16f054787cbdc41d47efdda827a3d9100f03c0a6da6b25f1c2350640a5b71dd`.
  The live Pages build is **1,763,991 bytes** (SHA-256 `9446295533fe31e7b5d3846f2511c2fae4e3a2aaa07be964b3b3bc51a39c35b7`).

## Measured in the check (solver frame times, setup named)

All rows: `campfire-night` at the stated grid, substep count fixed, one
full-domain Check Force node added, forces applied every substep, headless
Chromium with SwiftShader (software GL) on this check VM. Numbers are solver
frame times in ms, median of the samples shown. The page's own live readout
(frame ms, solver step ms, fps) is the only frame-rate figure for a viewer's
machine; no general frame-rate claim is made here.

### 32³ (32,768 cells), 3 runs × 10 frames

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 7.68 ms | — | 6.17, 7.68, 8.18 |
| 1 | Full-domain wind, strength 5.0, volume mode | 10.99 ms | +3.31 ms | 13.16, 10.99, 9.66 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 23.50 ms | +15.82 ms | 22.54, 24.36, 23.50 |
| 2 | No Force node | 16.54 ms | — | 15.38, 16.54, 17.03 |
| 2 | Full-domain wind, strength 5.0, volume mode | 21.21 ms | +4.67 ms | 29.04, 21.21, 17.94 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 48.86 ms | +32.32 ms | 50.65, 48.86, 46.19 |

### 48³ (110,592 cells), 3 runs × 5 frames

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 19.52 ms | — | 18.82, 19.52, 21.82 |
| 1 | Full-domain wind, strength 5.0, volume mode | 37.12 ms | +17.60 ms | 30.54, 37.12, 41.12 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 71.74 ms | +52.22 ms | 64.32, 71.74, 75.12 |
| 2 | No Force node | 46.80 ms | — | 41.70, 46.80, 49.78 |
| 2 | Full-domain wind, strength 5.0, volume mode | 89.98 ms | +43.18 ms | 74.38, 89.98, 97.50 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 149.78 ms | +102.98 ms | 139.86, 149.78, 154.62 |

**Budgets and ratios:** the 32³ table budget is under 50 ms added per force
per frame at up to 2 substeps (measured worst 32.32 ms). The 48³ per-cell
budget is 50 ms × (48/32)³ = **168.75 ms**; measured worst is 102.98 ms
(turbulence at 2 substeps), so it stays inside. Measured 48³/32³ ratios on
this run: base frame 2.54× (19.52 / 7.68 ms), turbulence added cost 3.30× at
1 substep (52.22 / 15.82 ms) and 3.19× at 2 substeps (102.98 / 32.32 ms),
against a cell ratio of 3.375× (110,592 / 32,768 cells). Wind deltas are
smaller than turbulence and move with VM load. The shared VM load moves all
numbers: an earlier run on the 0.32.0 core read 32³ 8.07 / 12.53 (+4.46) /
25.54 (+17.47) ms at 1 substep and 16.92 / 24.10 (+7.18) / 49.49 (+32.57) ms
at 2 substeps, and 48³ 18.86 / 38.48 (+19.62) / 71.46 (+52.60) ms at
1 substep and 44.84 / 91.70 (+46.86) / 143.92 (+99.08) ms at 2 substeps.
A force box smaller than the domain visits only the cells inside it.

## Timeline results in the check

- **Vertical value drag:** buoyancy key on frame 0 (value 1.0, key on frame 30
  = 3.0), dragged 25 px up → value 7.0 in the document timeline, value at
  frame 15 = 5.0, frames stay 0 and 30; undo → value 1.0, frame 15 = 2.0.
- **Click-to-delete:** click the frame 0 key → selected (class `selected`,
  note "selected Buoyancy key frame 0 — Delete removes it", Remove key
  enabled); Delete → only the frame 30 key remains; undo → both keys back.
- **Emitter keys through the UI:** selecting Emitter 1 opens its parameters;
  keys `emitter.fuel` 0 at frame 0 and 4 at frame 30 → value at 15 = 2.0,
  value at 30 = 4.0; 24-frame run density 128.34 → 387.04, speed unchanged
  8915.04. Emitter keys apply to every Emitter node (shared desktop path).
- **Shape keys through the UI:** selecting Shape opens 10 parameters; keys
  `shape.density` 0 at frame 0 and 2 at frame 30 → value at 15 = 1.0; 24-frame
  run density 387.04 (emitter keys only) → 509.96 with the shape keys; undo
  removes the frame 30 key, redo restores it.
- **Save/open:** saved `.ember` 45,330 bytes holds `emitter.fuel@0=0`,
  `emitter.fuel@30=4`, `shape.density@0=0`, `shape.density@30=2`; reopening
  gives `emitter.fuel@15 = 2.0` and `shape.density@15 = 1.0`.

## Limits stated

- Emitter keys apply to Emitter nodes only; Particle Emitter and Burst key
  paths in the desktop inspector are not applied in the browser yet. Emitter
  and Shape keys use the desktop's shared paths, so one key drives that
  parameter on every Emitter or Shape node, not on one node alone.
- No curve editor, key copy/paste or timeline UI for preset keys; keys still
  run from files. No GPU solver; the force pass stays a web-side CPU port and
  the desktop CPU fallback still runs no graph forces on the volume.
- Not tested: hardware GPU, iOS Safari, Firefox or a physical phone.
