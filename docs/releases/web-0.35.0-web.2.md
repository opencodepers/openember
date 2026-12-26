# OpenEmber Web 0.35.0-web.2

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.35.0-web.2`. Core `openember-core` 0.35.0. The CPU reference
solver runs in WebAssembly; no GPU solver is claimed. No core or wasm change
in this version; the release is browser check work.

## Changed

- **Force-cost budget rule.** The per-substep force cost checks (32³ and 48³)
  now run a load guard and at most one retry, so a loaded or slow VM is
  reported as slow instead of as a failure, without hiding a force-only
  regression:
  1. Load guard: before the runs, wait until eight `setTimeout(0)` gaps in a
     row are under 20 ms (or 4 s pass), so a busy VM settles.
  2. Measure the whole table. If any force adds more than the budget, wait
     1.5 s, run the guard again and re-measure the whole table once. The
     better attempt (lower worst over-budget factor) is the recorded table.
  3. When the chosen attempt is inside budget the check passes. When both
     attempts are over budget, the run is recorded as a slow/loaded VM and
     does not fail, but only when the no-force base frame is inflated by at
     least the same factor as the worst excess over budget (base frame
     divided by the clean-run reference: 32³ 7.7 / 16.5 ms, 48³ 19.3 / 46.7
     ms). A force-only excess over budget with a normal base frame still
     fails.
  4. Both attempts, the guard waits and gaps, and the verdicts are recorded
     in `web/checks/report.json` under `numbers.forces.guard`.
- **Check:** 90/90 checks, adding one reporting check for the guard and retry
  rule (outcome, attempt count, chosen attempt and worst over factor per
  table). The rule applies to both the 32³ and the 48³ table.
- **Docs:** `web/README.md`, `CHANGELOG.md` and `docs/ROADMAP.md` carry the
  rule and the refreshed solver-term tables below.

## Sizes

- Local release wasm: 1,764,128 bytes (1,723 KB), SHA-256
  `4d7dd9eddeab3fb2f1181e85e6bc848608606dbae5ab88a48e1a6f6bafba37dc`
  (0.35.0 core).
  The live Pages build is **1,763,999 bytes** (SHA-256 `63f4fab354bfef494a964a1f379955a0e92ab7a036c2fb2562618cb831ed9d6f`).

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
| 1 | No Force node | 7.98 ms | — | 6.64, 7.98, 8.41 |
| 1 | Full-domain wind, strength 5.0, volume mode | 10.86 ms | +2.88 ms | 13.47, 10.86, 9.29 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 24.24 ms | +16.26 ms | 23.13, 24.65, 24.24 |
| 2 | No Force node | 16.96 ms | — | 15.80, 16.96, 17.45 |
| 2 | Full-domain wind, strength 5.0, volume mode | 21.79 ms | +4.83 ms | 29.81, 21.79, 18.33 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 47.97 ms | +31.01 ms | 47.97, 50.12, 46.89 |

### 48³ (110,592 cells), 3 runs × 5 frames

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 21.92 ms | — | 25.52, 19.56, 21.92 |
| 1 | Full-domain wind, strength 5.0, volume mode | 37.70 ms | +15.78 ms | 31.02, 37.70, 42.18 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 74.58 ms | +52.66 ms | 65.38, 74.58, 79.34 |
| 2 | No Force node | 48.64 ms | — | 42.42, 48.64, 50.36 |
| 2 | Full-domain wind, strength 5.0, volume mode | 90.12 ms | +41.48 ms | 73.76, 90.12, 100.54 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 149.68 ms | +101.04 ms | 139.56, 149.68, 159.02 |

**Budgets and ratios:** the 32³ table budget is under 50 ms added per force
per frame at up to 2 substeps (measured worst 31.01 ms). The 48³ per-cell
budget is 50 ms × (48/32)³ = **168.75 ms**; the measured worst is 101.04 ms
(turbulence at 2 substeps), inside the budget. Measured 48³/32³ ratios on
this run: base frame 2.75× (21.92 / 7.98 ms), turbulence added cost 3.24× at 1 substep (52.66 / 16.26 ms) and 3.26× at 2 substeps (101.04 / 31.01 ms), against a cell ratio of 3.375× (110,592 / 32,768 cells). Wind deltas move more with VM load.

**The load guard in this run:** 32³ waited 9 ms (max timer gap 4.3 ms, calm 8 samples); 48³ waited 19 ms (max gap 10.3 ms, calm 8). Both tables were inside budget on attempt 1, so no retry ran; worst over factors 0.62 (32³) and 0.60 (48³).

**Earlier runs:** a run during heavy parallel VM load read 48³ turbulence
+202.70 ms at 2 substeps (over the 168.75 ms budget); this rule is for that
case. 0.34.0-web.3 read 32³ 7.78 / 10.72 (+2.94) / 23.45 (+15.67) ms at
1 substep and 16.54 / 21.13 (+4.59) / 47.33 (+30.79) ms at 2 substeps, and
48³ 19.16 / 37.02 (+17.86) / 68.98 (+49.82) ms at 1 substep and 46.70 /
86.60 (+39.90) / 150.12 (+103.42) ms at 2 substeps. 0.34.0-web.2 read 32³
7.68 / 10.99 (+3.31) / 23.50 (+15.82) and 16.54 / 21.21 (+4.67) / 48.86
(+32.32); 48³ 19.52 / 37.12 (+17.60) / 71.74 (+52.22) and 46.80 / 89.98
(+43.18) / 149.78 (+102.98).

A force box smaller than the domain visits only the cells inside it.

## Limits

Nothing in the simulation or rendering changed. The browser build still does
not include the wgpu GPU solver, a curve editor, key copy/paste, Particle
Emitter and Burst timeline keys, EXR/OpenVDB/OBJ/MP4/ffmpeg exports, render
farm, MCP server or a keymap editor, and the page's own live readout is the
only frame-rate figure for a viewer's machine. Hardware GPU, iOS Safari,
Firefox and a physical phone are untested.
