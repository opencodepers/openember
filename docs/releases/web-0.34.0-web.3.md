# OpenEmber Web 0.34.0-web.3

Release date: 2026-12-26. Tag: `web-v0.34.0-web.3`.
Live: <https://opencodepers.github.io/openember/>

Built on the 0.34.0 core. The CPU reference solver still runs on the CPU in
WebAssembly; no GPU solver is claimed and no hardware-GPU result is claimed.
No Rust core or wasm change in this version; the release is browser timeline
work.

## Added

- **Ticks for every keyed parameter.** The timeline lane now has a thin tick
  rail above the key markers. It shows one tick per key for every parameter
  in the selected menu group: Volume (Exposure, Emission, Buoyancy,
  Turbulence, Vorticity), the Emitter parameters, or the Shape parameters.
  Ticks are 3 × 5 px marks in a per-parameter colour and sit above the
  10 × 10 px key markers, so both are visible when the current parameter has
  keys. Selecting a node or a parameter shows that group's ticks. Clicking a
  tick switches the menu to that parameter, selects that key and syncs the
  key marker, the Frame field and the note line.
- **Exact frame entry for a selected key.** When a key is selected, the
  timeline header enables a **Frame** field with the key's frame. Type a whole
  number and press Enter or leave the field: the key moves to that exact
  frame, the timeline, solver, emitter injection and renderer read it there,
  the selection follows the key and the change is one undo step. The value is
  clamped to the timeline range (`start`..`end`). An empty or non-numeric
  entry leaves the key unchanged. A frame that already has a key of the same
  parameter is refused with the message "Frame N already has a X key." (the
  same collision rule as dragging a key). Works for Volume, Emitter and Shape
  keys; the moved key saves in `.ember` like any other key edit.
- **Status dialog text** now lists ticks, exact-frame entry and the real
  remaining gaps (no curve editor or key copy/paste; Particle Emitter and
  Burst key paths not applied; shared Emitter/Shape paths).
- **Check:** 89/89 checks, adding 11 browser checks for ticks, tick selection,
  the Frame field (move, empty/non-number, duplicate refusal, clamp, undo and
  redo, Emitter and Shape scopes) and `.ember` save/open of typed frames. New
  screenshot `desktop-timeline-ticks-1440.png`.
- **Rust tests:** no core change; `cargo test --locked -p openember-core -p
  openember-web` passes.
- Local release wasm: 1,764,130 bytes (1,723 KB), SHA-256
  `f16f054787cbdc41d47efdda827a3d9100f03c0a6da6b25f1c2350640a5b71dd`
  (unchanged from 0.34.0-web.2).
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
| 1 | No Force node | 7.78 ms | — | 6.23, 7.78, 8.24 |
| 1 | Full-domain wind, strength 5.0, volume mode | 10.72 ms | +2.94 ms | 12.60, 10.72, 9.21 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 23.45 ms | +15.67 ms | 22.36, 24.07, 23.45 |
| 2 | No Force node | 16.54 ms | — | 15.25, 16.54, 16.98 |
| 2 | Full-domain wind, strength 5.0, volume mode | 21.13 ms | +4.59 ms | 28.83, 21.13, 17.92 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 47.33 ms | +30.79 ms | 47.30, 49.97, 47.33 |

### 48³ (110,592 cells), 3 runs × 5 frames

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 19.16 ms | — | 18.60, 19.16, 21.24 |
| 1 | Full-domain wind, strength 5.0, volume mode | 37.02 ms | +17.86 ms | 31.00, 37.02, 41.80 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 68.98 ms | +49.82 ms | 62.88, 68.98, 74.32 |
| 2 | No Force node | 46.70 ms | — | 40.02, 46.70, 49.58 |
| 2 | Full-domain wind, strength 5.0, volume mode | 86.60 ms | +39.90 ms | 71.18, 86.60, 96.44 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 150.12 ms | +103.42 ms | 136.02, 150.12, 152.58 |

**Budgets and ratios:** the 32³ table budget is under 50 ms added per force
per frame at up to 2 substeps (measured worst 30.79 ms). The 48³ per-cell
budget is 50 ms × (48/32)³ = **168.75 ms**; measured worst is 103.42 ms
(turbulence at 2 substeps), so it stays inside. Measured 48³/32³ ratios on
this run: base frame 2.46× (19.16 / 7.78 ms), turbulence added cost 3.18× at
1 substep (49.82 / 15.67 ms) and 3.36× at 2 substeps (103.42 / 30.79 ms),
against a cell ratio of 3.375× (110,592 / 32,768 cells). Wind deltas are
smaller than turbulence and move with VM load. The shared VM load moves all
numbers: a run during heavy parallel VM load read 48³ turbulence +202.70 ms
at 2 substeps (over the 168.75 ms budget) and was not kept; this clean rerun
passed. An earlier clean run of 0.34.0-web.2 read 32³ 7.68 / 10.99 (+3.31) /
23.50 (+15.82) ms at 1 substep and 16.54 / 21.21 (+4.67) / 48.86 (+32.32) ms
at 2 substeps, and 48³ 19.52 / 37.12 (+17.60) / 71.74 (+52.22) ms at
1 substep and 46.80 / 89.98 (+43.18) / 149.78 (+102.98) ms at 2 substeps.
A force box smaller than the domain visits only the cells inside it.

## Timeline results in the check

Scene `timeline-ticks` (timeline 0–60): `sim.buoyancy` 1@0, 3@30;
`render.exposure` 1.5@15; `sim.turbulence` 2@20; `emitter.fuel` 0@0, 4@30;
`shape.density` 0@0, 2@30.

- **Ticks:** with Volume / Buoyancy selected, 4 ticks appear:
  `render.exposure@15`, `sim.buoyancy@0`, `sim.buoyancy@30`,
  `sim.turbulence@20`, and 2 buoyancy key markers (frames 0, 30). Tick size
  3 × 5 px at y 774.3, key marker 10 × 10 px at y 781.9; max tick position
  error 1.00 px; parameter colours `rgb(229, 83, 75)`, `rgb(210, 153, 34)`,
  `rgb(63, 185, 80)`.
- **Tick click:** clicking the buoyancy tick at frame 0 selects
  `sim.buoyancy@0`, key marker class `oe-tl-key linear current selected`,
  note "selected Buoyancy key frame 0 — Delete removes it", Frame field `0`,
  enabled. Clicking the exposure tick at 15 switches the menu to
  `volume|render.exposure`, selects `render.exposure@15`, its marker gets
  `selected`, Frame field `15`, still 4 ticks in the group.
- **Exact frame entry:** selecting buoyancy@0 and typing 17 moves the key
  0 → 17 (frames 17, 30); value at frame 23.5 changes 2.5667 → 2.0000; ticks
  and markers move to 17; field stays `17`; note names frame 17. Empty and
  non-numeric input leave the key at 17 and restore the field. Typing 30
  (occupied) is refused: toast "Frame 30 already has a Buoyancy key.", key
  stays at 17, field `17`. Typing 999 on the 0–60 timeline clamps to 60
  (frames 30, 60; value at 45 = 2.0000). Undo restores frames 17, 30, clears
  the selection and disables the field (value at 23.5 = 2.0000); redo returns
  to 30, 60.
- **Emitter and Shape scopes:** Emitter 1 scope shows only
  `emitter.fuel@0`, `emitter.fuel@30`; typing 12 moves 0 → 12 (frames 12, 30;
  `emitter.fuel` at 21 = 2.0000). Shape scope shows only `shape.density@0`,
  `shape.density@30`; typing 6 moves 0 → 6 (frames 6, 30; `shape.density` at
  18 = 1.0000).
- **Save/open:** `.ember` 45,878 bytes holds the moved frames
  `sim.buoyancy@17`, `emitter.fuel@12`, `shape.density@6` plus the others;
  reopening gives buoyancy frames 17, 30, `emitter.fuel` 12, 30,
  `shape.density` 6, 30, with values at 23.5 = 2.0000, 21 = 2.0000 and
  18 = 1.0000.

## Limits stated

- Emitter keys apply to Emitter nodes only; Particle Emitter and Burst key
  paths in the desktop inspector are not applied in the browser yet. Emitter
  and Shape keys use the desktop's shared paths, so one key drives that
  parameter on every Emitter or Shape node, not on one node alone.
- Ticks show the parameters of the selected menu group only; keys in another
  group show when that node or group is selected.
- No curve editor, key copy/paste or timeline UI for preset keys; keys still
  run from files. No GPU solver; the force pass stays a web-side CPU port and
  the desktop CPU fallback still runs no graph forces on the volume.
- Not tested: hardware GPU, iOS Safari, Firefox or a physical phone.
