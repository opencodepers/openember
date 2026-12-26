# OpenEmber Web 0.37.0-web.1

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.37.0-web.1`. Core `openember-core` 0.37.0: upstream released
v0.37.0 while this web change was in progress, so the page-proof work was
rebased onto v0.37.0 and the wasm was rebuilt for the 0.37.0 core. The CPU
reference solver runs in WebAssembly; no GPU solver is claimed. The v0.37.0
desktop render-quality features (Volumetric Light node, density self-shadow,
motion blur, bloom and tone mapping) are desktop-only and are not in the
browser renderer.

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
- **Check:** 95/95 (was 93/93 on 0.36.0). Two new checks verify the footer
  line and the Status dialog line show exactly the values from the embedded
  report (attempt count, retry yes/no, worst factor vs budget, forced proof);
  the footer line must be visible and fit 1440 px. The check report also
  records the built page's `version`, `coreVersion` and `commit`.
- **Desktop layout:** the workspace now shrinks by the footer line's height
  at 1081 px and wider, so the page still fits one 900 px viewport; the
  narrow layout scrolls as before.
- Local release wasm: **1,768,145 bytes** (1,727 KB), SHA-256
  `403f64d62a5e8e360450832ad28c8475a4a3e4a0ce0c7f3134239ff37c7417fb`
  (0.37.0 core, rebuilt).
- Live Pages build: **recorded after deploy** in `web/README.md`
  (0.36.0-web.3 live was 1,763,244 bytes, SHA-256
  `c773266f0f72fff5827b9c04413e815d694b9ff9d79e37eca356c925ce21190f`, CI
  Pages toolchain; the 0.37.0 core changes the wasm).

## The page line (this check run)

The 0.37.0-web.1 check run recorded:

```
Force-cost guard, last check run 2026-12-26T13:26:34.676Z, v0.37.0-web.1:
32³ 1 attempt, no retry, worst factor 0.77 of budget (38.5 of 50 ms);
48³ 1 attempt, no retry, worst factor 0.73 of budget (122.62 of 168.75 ms).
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
| 1 | No Force node | 11.19 ms | — | 11.45, 11.19, 10.65 |
| 1 | Full-domain wind, strength 5.0, volume mode | 11.43 ms | +0.24 ms | 20.99, 11.43, 10.31 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 30.13 ms | +18.94 ms | 32.77, 30.13, 23.17 |
| 2 | No Force node | 25.21 ms | — | 25.21, 23.84, 30.12 |
| 2 | Full-domain wind, strength 5.0, volume mode | 30.25 ms | +5.04 ms | 44.32, 30.25, 27.17 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 63.71 ms | +38.50 ms | 64.75, 63.71, 53.29 |

48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 27.06 ms | — | 31.56, 24.08, 27.06 |
| 1 | Full-domain wind, strength 5.0, volume mode | 46.36 ms | +19.30 ms | 42.04, 46.36, 50.10 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 112.20 ms | +85.14 ms | 112.20, 104.40, 140.88 |
| 2 | No Force node | 84.80 ms | — | 99.14, 84.80, 80.76 |
| 2 | Full-domain wind, strength 5.0, volume mode | 103.10 ms | +18.30 ms | 90.88, 103.10, 129.54 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 207.42 ms | +122.62 ms | 171.22, 207.42, 211.94 |

**Budgets and ratios:** the 32³ budget is under 50 ms added per force per
frame at up to 2 substeps (measured worst 38.50 ms, worst over factor 0.77).
The 48³ per-cell budget is 50 ms × (48/32)³ = **168.75 ms**; the measured
worst is 122.62 ms (turbulence at 2 substeps, worst over factor 0.73), inside
the budget. The force pass runs every substep, so its cost grows with the
substep count. Measured 48³/32³ ratios on this run: base frame 2.42×
(27.06 / 11.19 ms), turbulence added cost 4.49× at 1 substep (85.14 / 18.94
ms) and 3.19× at 2 substeps (122.62 / 38.50 ms), against a cell ratio of
3.375× (110,592 / 32,768 cells); the 1-substep ratio sits above the cell
ratio because that tier is under 20 ms and the samples move with VM load.
Both tables passed on attempt 1 (32³ guard waited 9 ms / max gap 4.3 ms; 48³
guard waited 9 ms / max gap 4.5 ms); no retry ran. Earlier runs: 0.36.0-web.3
(0.36.0 core, VM idle) read 32³ 10.67 / 9.05 (-1.62) / 20.02 (+9.35) at 1
substep and 16.10 / 17.53 (+1.43) / 42.61 (+26.51) at 2; 48³ 19.18 / 30.26
(+11.08) / 57.26 (+38.08) at 1 substep and 38.68 / 73.76 (+35.08) / 125.16
(+86.48) at 2. On the 0.36.0 core, 0.36.0-web.2 (VM under parallel load,
attempt 1 passed) read 32³ 7.42 / 11.27 (+3.85) / 26.77 (+19.35) at 1 substep
and 18.06 / 26.82 (+8.76) / 57.66 (+39.60) at 2; 48³ 21.64 / 37.50 (+15.86) /
86.58 (+64.94) at 1 substep and 57.00 / 185.28 (+128.28) / 213.02 (+156.02) at
2. The page's own live readout gives frame ms, step ms and fps for the
viewer's machine; no general frame-rate claim is made.

## Forced proof in this run

The proof uses one real measured 32³ table (`campfire-night`, fixed substeps,
same wind/turbulence setups, 5-frame × 3-run medians): clean base 6.50 ms at
1 substep and 25.10 ms at 2; 1-substep deltas +8.76 wind and +28.50
turbulence, 2-substep +11.02 wind and +34.72 turbulence; clean worst delta
34.72 ms, proof budget lowered to **52.08 ms** (1.5× that delta). The slow-VM
seam scales every frame ×4; the force-only seam scales only force-added
frames ×4.

1. **Retry (`retry-inside`, pass, chosen attempt 2):** attempt 1 is over
   budget with worst over factor 2.67 (1-substep turbulence delta 114.00 ms,
   over 2.19; 2-substep delta 138.88 ms, over 2.67; base frames 26.00 / 100.40
   ms = base factors 3.38 / 6.08). After the 1500 ms wait and guard, attempt 2
   is the clean table inside budget: worst over factor 0.67 (deltas 28.50 /
   34.72 ms, base 6.50 / 25.10 ms, base factors 0.84 / 1.52).

   ```
     load guard (forced retry 32³ attempt 1): waited 10 ms, max gap 4.6 ms, calm 8
     force cost forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced retry 32³ attempt 2): waited 9 ms, max gap 4.5 ms, calm 8
     force cost forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2
   ```

2. **Slow VM (`slow-vm`, pass, chosen attempt 1):** both attempts are the ×4
   slow-VM table, both over budget with worst over factor 2.67, and the base
   frames are inflated at least as much (base factors 3.38 / 6.08), so load
   evidence holds.

   ```
     load guard (forced slow-vm 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced slow-vm 32³ attempt 2): waited 9 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1
   ```

3. **Force-only excess (`over-budget`, pass false, chosen attempt 1):** both
   attempts are the force-only ×4 table, over budget at 1 substep (2.19) and
   2 substeps (2.67), with base factors 0.84 / 1.52, so load evidence is
   false and a real regression of this shape would fail the budget check. The
   check line passes because the classifier rejected it.

   ```
     load guard (forced force-only 32³ attempt 1): waited 9 ms, max gap 4.3 ms, calm 8
     force cost forced force-only 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced force-only 32³ attempt 2): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1
   ```

All forced tables, verdicts, guard waits and log lines are stored in
`web/checks/report.json` under `numbers.forces.guardProof`.

## Limits

The browser build still does not include the wgpu GPU solver, the v0.37.0
desktop render features (volumetric light, density self-shadow, motion blur,
bloom, tone mapping), a curve editor, key copy/paste, Particle Emitter and
Burst timeline keys, EXR/OpenVDB/OBJ/MP4/ffmpeg exports, render farm, MCP
server or a keymap editor. It does not claim a hardware-GPU frame rate, iOS
Safari, Firefox or phone results. The forced proof uses seams over a real
measured table (uniform ×4 scaling for the slow-VM cases, force-only ×4 for
the regression case) with the budget lowered to 1.5× the clean worst delta;
it does not inject external CPU load.
