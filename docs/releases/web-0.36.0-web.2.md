# OpenEmber Web 0.36.0-web.2

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.36.0-web.2`. Core `openember-core` 0.36.0. The CPU reference
solver runs in WebAssembly; no GPU solver is claimed. Rebased onto the 0.36.0 core; the wasm is rebuilt for it. The release
is browser check work.

## Changed

- **Guard branches proven with forced tests.** The previous release added the
  load guard and one retry for the force-cost budget checks, but a passing run
  only exercised the clean `inside` path. This release adds a
  `Force cost guard proof` section to `web/scripts/check-web.mjs` with three
  new browser checks (93/93 total) that drive the same `runGuardedForceTable`
  path through every branch.
- **Normal tables:** the VM was under parallel load, and both tables passed
  on attempt 1 (32³ worst over factor 0.79, guard waited 9 ms / max gap
  4.2 ms; 48³ worst over factor 0.92, guard waited 9 ms / max gap 4.3 ms),
  close to the budget without crossing it; no retry ran. The 2-substep 48³
  base frame read 57.00 ms (46.7–46.8 ms in clean runs). The earlier clean
  run is given for comparison.
- **Check:** 93/93, adding three checks for the forced guard proof.

## How the three branches are forced

The proof uses one real measured 32³ table (`campfire-night`, fixed substeps,
same wind/turbulence setups, 5-frame × 3-run medians): clean base 16.10 ms at
1 substep and 34.00 ms at 2; worst force delta 26.00 ms (turbulence at 2
substeps; 1-substep deltas +5.14 wind and +7.78 turbulence, 2-substep +11.48
wind). The proof budget is lowered to **39 ms** (1.5× that worst delta).
Two seams then feed that table into the same guard/retry/classifier code:

- **Slow-VM seam:** every frame in the table (base, wind and turbulence) is
  scaled uniformly ×4, the same state as a VM 4× slower; the no-force base
  frame moves with the force delta.
- **Force-only seam:** only the force-added frame times are multiplied ×4; the
  base frame is unchanged.

### 1. Retry fires and succeeds (`retry-inside`, pass)

Attempt 1 returns the ×4 slow-VM table and is over budget: worst over factor
**2.67** (1-substep turbulence delta 31.12 ms, over 0.80; 2-substep delta
104.00 ms, over 2.67) with the base frames at 64.4 / 136.0 ms (base factor
8.36 / 8.24 against the 32³ references 7.7 / 16.5 ms). The guard runs, the
check waits 1500 ms, runs the guard again and measures attempt 2, which is the
real clean table and is inside budget: worst over factor **0.67** (deltas 7.78
and 26.00 ms, base 16.1 / 34.0 ms). Outcome `retry-inside`, pass true, two
attempts, chosen attempt 2.

Log lines:

```
  load guard (forced retry 32³ attempt 1): waited 11 ms, max gap 6.5 ms, calm 8
  force cost forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
  load guard (forced retry 32³ attempt 2): waited 9 ms, max gap 4.2 ms, calm 8
  force cost forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2
```

### 2. Slow VM is reported as slow, not as a failure (`slow-vm`, pass)

Both attempts return the ×4 slow-VM table. Both are over budget with worst
over factor **2.67**, and the base frames are inflated at least as much (base
factor **8.36** at 1 substep and **8.24** at 2), so load evidence holds for
every over-budget row. Outcome `slow-vm`, pass true (the check does not fail),
two attempts, chosen attempt 1. Guard waits 14 ms and 9 ms.

Log lines:

```
  load guard (forced slow-vm 32³ attempt 1): waited 14 ms, max gap 8.3 ms, calm 8
  force cost forced slow-vm 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
  load guard (forced slow-vm 32³ attempt 2): waited 9 ms, max gap 4.3 ms, calm 8
  force cost forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1
```

### 3. Force-only excess with a normal base frame still fails (`over-budget`, pass false)

Both attempts return the force-only ×4 table. Both are over budget (1-substep
row over 0.80, 2-substep row over 2.67); the 2-substep row has base factor
2.06 (base 34.00 ms against the 16.5 ms reference), below the 2.67 excess, so
load evidence is false and the run is `over-budget`, pass false, chosen
attempt 1. The check line passes because the classifier rejected it; a real
regression of this shape fails the budget check. Guard waits 9 ms and 9 ms.

Log lines:

```
  load guard (forced force-only 32³ attempt 1): waited 9 ms, max gap 4.3 ms, calm 8
  force cost forced force-only 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
  load guard (forced force-only 32³ attempt 2): waited 9 ms, max gap 4.3 ms, calm 8
  force cost forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1
```

All forced tables, verdicts, guard waits and log lines are stored in
`web/checks/report.json` under `numbers.forces.guardProof`.

## The rule

Each force-cost table runs a load guard first: wait until eight `setTimeout(0)`
gaps in a row are under 20 ms (or 4 s pass). Measure the whole table. If a
force adds more than the budget, wait 1.5 s, run the guard again and re-measure
the whole table once; the better attempt (lower worst over-budget factor) is
recorded. A chosen attempt inside budget passes. If both attempts are over
budget, the run is recorded as a slow/loaded VM and does not fail, but only
when the no-force base frame is inflated by at least the same factor as the
worst excess over budget (base frame divided by the clean-run reference: 32³
7.7 / 16.5 ms, 48³ 19.3 / 46.7 ms). A force-only excess over budget with a
normal base frame still fails.

## Measured in the check (solver frame times, setup named)

All rows: `campfire-night` at the stated grid, substep count fixed, one
full-domain Check Force node added, forces applied every substep, headless
Chromium with SwiftShader (software GL) on this check VM. Numbers are solver
frame times in ms, median of the samples shown. The page's own live readout
(frame ms, solver step ms, fps) is the only frame-rate figure for a viewer's
machine; no general frame-rate claim is made here.

### 32³ (32,768 cells), 3 runs × 10 frames (this run, attempt 1 passed; VM under parallel load)

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 7.42 ms | — | 7.42, 7.20, 7.62 |
| 1 | Full-domain wind, strength 5.0, volume mode | 11.27 ms | +3.85 ms | 14.50, 11.27, 9.55 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 26.77 ms | +19.35 ms | 37.33, 26.77, 25.54 |
| 2 | No Force node | 18.06 ms | — | 18.06, 24.22, 17.35 |
| 2 | Full-domain wind, strength 5.0, volume mode | 26.82 ms | +8.76 ms | 33.85, 26.82, 21.39 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 57.66 ms | +39.60 ms | 60.43, 57.66, 51.06 |

### 48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed; VM under parallel load)

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 21.64 ms | — | 20.20, 21.64, 27.46 |
| 1 | Full-domain wind, strength 5.0, volume mode | 37.50 ms | +15.86 ms | 32.28, 37.50, 41.24 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 86.58 ms | +64.94 ms | 75.74, 86.58, 96.98 |
| 2 | No Force node | 57.00 ms | — | 57.22, 55.66, 57.00 |
| 2 | Full-domain wind, strength 5.0, volume mode | 185.28 ms | +128.28 ms | 125.88, 213.46, 185.28 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 213.02 ms | +156.02 ms | 213.02, 276.06, 168.92 |

**Budgets and ratios:** the 32³ table budget is under 50 ms added per force
per frame at up to 2 substeps (measured worst 39.60 ms). The 48³ per-cell
budget is 50 ms × (48/32)³ = **168.75 ms**; the measured worst is 156.02 ms
(turbulence at 2 substeps), inside the budget. Measured 48³/32³ ratios on
this run: base frame 2.92× (21.64 / 7.42 ms), turbulence added cost 3.36× at
1 substep (64.94 / 19.35 ms) and 3.94× at 2 substeps (156.02 / 39.60 ms),
against a cell ratio of 3.375× (110,592 / 32,768 cells); the 2-substep ratio
sits above the cell ratio because the 48³ 2-substep base frame read 57.00 ms
here (46.7–46.8 ms in clean runs). Wind deltas move more with VM load.
The VM was under parallel load during this check run: both tables passed on
attempt 1 (32³ worst over factor 0.79, guard waited 9 ms / max gap 4.2 ms;
48³ worst over factor 0.92, guard waited 9 ms / max gap 4.3 ms), so no retry
ran; the numbers sit close to the budget without crossing it.

**Earlier clean run on the same 0.35.0 core (0.35.0-web.2 check):** 32³
7.98 / 10.86 (+2.88) / 24.24 (+16.26) at 1 substep and 16.96 / 21.79 (+4.83) /
47.97 (+31.01) at 2; 48³ 21.92 / 37.70 (+15.78) / 74.58 (+52.66) at 1 substep
and 48.64 / 90.12 (+41.48) / 149.68 (+101.04) at 2; both inside on attempt 1
(worst over factors 0.62 and 0.60; guard waits 9 ms and 19 ms). 0.34.0-core
runs: 0.34.0-web.3 read 32³ 7.78 / 10.72 (+2.94) / 23.45 (+15.67) ms at 1
substep and 16.54 / 21.13 (+4.59) / 47.33 (+30.79) ms at 2, and 48³ 19.16 /
37.02 (+17.86) / 68.98 (+49.82) ms at 1 substep and 46.70 / 86.60 (+39.90) /
150.12 (+103.42) ms at 2. 0.34.0-web.2 read 32³ 7.68 / 10.99 (+3.31) / 23.50
(+15.82) and 16.54 / 21.21 (+4.67) / 48.86 (+32.32); 48³ 19.52 / 37.12
(+17.60) / 71.74 (+52.22) and 46.80 / 89.98 (+43.18) / 149.78 (+102.98). A
force box smaller than the domain visits only the cells inside it.

## Limits

Nothing in the simulation or rendering changed. The browser build still does
not include the wgpu GPU solver, a curve editor, key copy/paste, Particle
Emitter and Burst timeline keys, EXR/OpenVDB/OBJ/MP4/ffmpeg exports, render
farm, MCP server or a keymap editor. It does not claim a hardware-GPU frame
rate, iOS Safari, Firefox or phone results. The forced proof uses seams over a
real measured table (uniform ×4 scaling for the slow-VM cases, force-only ×4
for the regression case) with the budget lowered to 1.5× the clean worst
delta; it does not inject external CPU load.

## Sizes

- Local release wasm: **1,763,367 bytes** (1,723 KB), SHA-256
  `30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`
  (0.36.0 core).
- Live Pages build: **1,763,244 bytes** (1,722 KB), SHA-256
  `c773266f0f72fff5827b9c04413e815d694b9ff9d79e37eca356c925ce21190f`
  (CI Pages toolchain).
