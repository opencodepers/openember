# OpenEmber Web 0.36.0-web.3

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.36.0-web.3`. Core `openember-core` 0.36.0 (no upstream release is
newer than 0.36.0, so no rebase was needed). The CPU reference solver runs in
WebAssembly; no GPU solver is claimed. No Rust changed: the local release wasm
is unchanged at 1,763,367 bytes, SHA-256
`30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`.

## Added

- **The force-cost guard proof is on the page.** `web/scripts/build-web.mjs`
  copies a small typed slice of `web/checks/report.json` (the last check run's
  `checkedAt`, app version, both normal guard tables and the forced proof
  outcomes) into `web/dist/check-report.json`; the page fetches it at boot.
  No guard numbers are hardcoded in the page. A small readable line in the
  footer (`#foot-guard`) shows the last attempt count, whether a retry ran,
  and the measured worst factor against the budget (ms delta and budget) for
  the 32³ and 48³ tables, plus the forced proof outcome. The same line is in
  the Status dialog under "How it is checked" (`#status-guard-line`).
- **Check:** 95/95 (was 93/93). Two new checks verify the footer line and the
  Status dialog line show exactly the values from the embedded report
  (attempt count, retry yes/no, worst factor vs budget, forced proof); the
  footer line must be visible and fit 1440 px. The check report also records
  the built page's `version`, `coreVersion` and `commit`.
- **Desktop layout:** the workspace now shrinks by the footer line's height
  at 1081 px and wider, so the page still fits one 900 px viewport; the
  narrow layout scrolls as before.
- Local release wasm: **1,763,367 bytes** (1,723 KB), SHA-256
  `30c49b3e89f91d7458c5edd9b932e1199f00be0a7ac4897e532af6e4b3ca3a85`
  (0.36.0 core).
- Live Pages build: **recorded after deploy** in `web/README.md`
  (0.36.0-web.2 live was 1,763,244 bytes, SHA-256
  `c773266f0f72fff5827b9c04413e815d694b9ff9d79e37eca356c925ce21190f`, CI
  Pages toolchain; no core change).

## The page line (this check run)

The 0.36.0-web.3 check run recorded:

```
Force-cost guard, last check run 2026-12-26T13:05:58.632Z, v0.36.0-web.3:
32³ 1 attempt, no retry, worst factor 0.53 of budget (26.51 of 50 ms);
48³ 1 attempt, no retry, worst factor 0.51 of budget (86.48 of 168.75 ms).
forced proof: retry ran with chosen attempt 2 (retry-inside, pass true);
slow-vm slow-vm (pass true); force-only excess over-budget (pass false).
```

The footer shows this as one wrapped line; the Status dialog shows the same
text. The data comes from `web/checks/report.json` through
`web/dist/check-report.json`; if the build has no check report the line says
so instead of inventing numbers.

## Measured in the check (solver frame times, setup named)

The check measures one output frame of the solver in headless Chromium on the
check VM (SwiftShader software GL): `campfire-night` with the substep count
fixed, one full-domain Check Force node added, forces applied every substep,
medians of the samples shown. The VM was idle during this run.

32³ (32,768 cells), 3 runs × 10 frames (this run, attempt 1 passed):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 10.67 ms | — | 10.67, 11.62, 8.42 |
| 1 | Full-domain wind, strength 5.0, volume mode | 9.05 ms | -1.62 ms | 11.65, 9.05, 7.83 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 20.02 ms | +9.35 ms | 18.51, 20.02, 21.29 |
| 2 | No Force node | 16.10 ms | — | 19.49, 14.23, 16.10 |
| 2 | Full-domain wind, strength 5.0, volume mode | 17.53 ms | +1.43 ms | 23.56, 17.53, 15.39 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 42.61 ms | +26.51 ms | 45.50, 41.89, 42.61 |

48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 19.18 ms | — | 19.34, 17.96, 19.18 |
| 1 | Full-domain wind, strength 5.0, volume mode | 30.26 ms | +11.08 ms | 27.16, 30.26, 35.70 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 57.26 ms | +38.08 ms | 54.98, 57.26, 61.70 |
| 2 | No Force node | 38.68 ms | — | 35.58, 38.68, 44.64 |
| 2 | Full-domain wind, strength 5.0, volume mode | 73.76 ms | +35.08 ms | 62.68, 73.76, 80.96 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 125.16 ms | +86.48 ms | 113.14, 145.52, 125.16 |

**Budgets and ratios:** the 32³ budget is under 50 ms added per force per
frame at up to 2 substeps (measured worst 26.51 ms). The 48³ per-cell budget
is 50 ms × (48/32)³ = **168.75 ms**; the measured worst is 86.48 ms
(turbulence at 2 substeps), inside the budget. The force pass runs every
substep, so its cost grows with the substep count. Measured 48³/32³ ratios
on this run: base frame 2.40× (38.68 / 16.10 ms), turbulence added cost 4.07×
at 1 substep (38.08 / 9.35 ms) and 3.26× at 2 substeps (86.48 / 26.51 ms),
against a cell ratio of 3.375× (110,592 / 32,768 cells). The 1-substep wind
delta read -1.62 ms (base 10.67 ms, wind 9.05 ms) because that tier is under
10 ms and the samples move with load. Both tables passed on attempt 1 (32³
worst over factor 0.53, guard waited 8 ms / max gap 4.2 ms; 48³ worst over
factor 0.51, guard waited 9 ms / max gap 4.2 ms); no retry ran. Earlier runs
on the 0.36.0 core: 0.36.0-web.2 (VM under parallel load, attempt 1 passed)
read 32³ 7.42 / 11.27 (+3.85) / 26.77 (+19.35) at 1 substep and 18.06 / 26.82
(+8.76) / 57.66 (+39.60) at 2; 48³ 21.64 / 37.50 (+15.86) / 86.58 (+64.94) at
1 substep and 57.00 / 185.28 (+128.28) / 213.02 (+156.02) at 2. On the 0.35.0
core (0.35.0-web.2): 32³ 7.98 / 10.86 (+2.88) / 24.24 (+16.26) at 1 substep
and 16.96 / 21.79 (+4.83) / 47.97 (+31.01) at 2; 48³ 21.92 / 37.70 (+15.78) /
74.58 (+52.66) at 1 substep and 48.64 / 90.12 (+41.48) / 149.68 (+101.04) at
2, both inside on attempt 1 (worst over factors 0.62 and 0.60). The page's
own live readout gives frame ms, step ms and fps for the viewer's machine; no
general frame-rate claim is made.

## Forced proof in this run

The proof uses one real measured 32³ table (`campfire-night`, fixed substeps,
same wind/turbulence setups, 5-frame × 3-run medians): clean base 4.98 ms at
1 substep and 12.70 ms at 2; 1-substep deltas +5.40 wind and +13.04
turbulence, 2-substep +8.18 wind and +32.78 turbulence; clean worst delta
32.78 ms, proof budget lowered to **49.17 ms** (1.5× that delta). The slow-VM
seam scales every frame ×4; the force-only seam scales only force-added
frames ×4.

1. **Retry (`retry-inside`, pass, chosen attempt 2):** attempt 1 is over
   budget with worst over factor 2.67 (deltas 52.16 / 131.12 ms, base factors
   2.59 / 3.08). After the 1500 ms wait and guard, attempt 2 is the clean
   table inside budget: worst over factor 0.67, deltas 13.04 / 32.78 ms,
   base factors 0.65 / 0.77.

   ```
     load guard (forced retry 32³ attempt 1): waited 9 ms, max gap 4.2 ms, calm 8
     force cost forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced retry 32³ attempt 2): waited 9 ms, max gap 4.2 ms, calm 8
     force cost forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2
   ```

2. **Slow VM (`slow-vm`, pass, chosen attempt 1):** both attempts are the ×4
   slow-VM table, both over budget with worst over factor 2.67, and the base
   frames are inflated at least as much (base factors 2.59 / 3.08), so load
   evidence holds.

   ```
     load guard (forced slow-vm 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced slow-vm 32³ attempt 2): waited 9 ms, max gap 4.3 ms, calm 8
     force cost forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1
   ```

3. **Force-only excess (`over-budget`, pass false, chosen attempt 1):** both
   attempts are the force-only ×4 table, over budget at 1 substep (1.06) and
   2 substeps (2.67), with base factors 0.65 / 0.77, so load evidence is
   false and a real regression of this shape would fail the budget check. The
   check line passes because the classifier rejected it.

   ```
     load guard (forced force-only 32³ attempt 1): waited 9 ms, max gap 4.3 ms, calm 8
     force cost forced force-only 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced force-only 32³ attempt 2): waited 9 ms, max gap 4.2 ms, calm 8
     force cost forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1
   ```

All forced tables, verdicts, guard waits and log lines are stored in
`web/checks/report.json` under `numbers.forces.guardProof`.

## Limits

Nothing in the simulation or rendering changed. The browser build still does
not include the wgpu GPU solver, a curve editor, key copy/paste, Particle
Emitter and Burst timeline keys, EXR/OpenVDB/OBJ/MP4/ffmpeg exports, render
farm, MCP server or a keymap editor. It does not claim a hardware-GPU frame
rate, iOS Safari, Firefox or phone results. The forced proof uses seams over a
real measured table (uniform ×4 scaling for the slow-VM cases, force-only ×4
for the regression case) with the budget lowered to 1.5× the clean worst
delta; it does not inject external CPU load.
