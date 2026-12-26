# OpenEmber Web 0.37.0-web.2

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.37.0-web.2`. Core `openember-core` 0.37.0: no upstream release is
newer than v0.37.0 (`146f351`, the parent of `0.37.0-web.1`), so no rebase was
needed and no Rust changed. The CPU reference solver runs in WebAssembly; no
GPU solver is claimed. The v0.37.0 desktop render-quality features (Volumetric
Light node, density self-shadow, motion blur, bloom and tone mapping) are
desktop-only and are not in the browser renderer.

## Fixed

- **The forced guard proof no longer depends on VM speed.** CI's browser check
  failed the forced slow-VM proof on a fast Ubuntu runner: the proof table was
  the raw measured clean table, its no-force base frame was faster than the
  fixed clean-run reference (32³ 7.7 / 16.5 ms), so scaling it ×4 did not
  inflate the base frame by as much as the excess over budget, and the
  classifier recorded `over-budget` instead of `slow-vm`. `check-web.mjs` now
  anchors the proof table's no-force base frames to that same clean reference
  and keeps the measured force deltas (the measured base times 8.62 / 17.36 ms
  are kept in `report.json` as `measuredBaseMs` / `measuredProofBasesMs`). The
  proof budget is still lowered to 1.5× the measured clean worst delta
  (28.04 ms → **42.06 ms**); the slow-VM seam still scales every frame ×4; the
  force-only seam still scales only force-added frames ×4 with the base frame
  untouched. The slow-VM branch now passes deterministically (base factor
  4.00 ≥ over factor 2.67) and force-only stays `over-budget` (base factor
  1.00). The normal 32³/48³ tables and budgets are unchanged.
- **Check:** 95/95 on the VM idle. Report `checkedAt` 2026-12-26T13:52:58.612Z,
  version 0.37.0-web.2.
- Local release wasm: **1,768,145 bytes** (1,727 KB), SHA-256
  `403f64d62a5e8e360450832ad28c8475a4a3e4a0ce0c7f3134239ff37c7417fb`
  (0.37.0 core; unchanged, no Rust change).
- Live Pages build: **recorded after deploy** in `web/README.md`
  (0.37.0-web.1 live was 1,768,028 bytes, SHA-256
  `3005295ad5f74d1c4a0c628be1cbd94ada5a8b9d1580507004a05ac4ec57cb4a`, CI
  Pages toolchain; no Rust change).

The earlier 0.37.0-web.1 note is kept at `docs/releases/web-0.37.0-web.1.md`.

## The page line (this check run)

The 0.37.0-web.2 check run recorded:

```
Force-cost guard, last check run 2026-12-26T13:52:58.612Z, v0.37.0-web.2:
32³ 1 attempt, no retry, worst factor 0.63 of budget (31.62 of 50 ms);
48³ 1 attempt, no retry, worst factor 0.66 of budget (110.62 of 168.75 ms).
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
| 1 | No Force node | 12.48 ms | — | 12.48, 14.61, 11.47 |
| 1 | Full-domain wind, strength 5.0, volume mode | 12.93 ms | +0.45 ms | 12.27, 18.71, 12.93 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 31.26 ms | +18.78 ms | 33.25, 31.26, 25.72 |
| 2 | No Force node | 23.22 ms | — | 23.71, 17.76, 23.22 |
| 2 | Full-domain wind, strength 5.0, volume mode | 23.93 ms | +0.71 ms | 43.21, 23.93, 22.77 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 54.84 ms | +31.62 ms | 51.78, 56.64, 54.84 |

48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 22.32 ms | — | 22.32, 25.14, 17.32 |
| 1 | Full-domain wind, strength 5.0, volume mode | 47.20 ms | +24.88 ms | 57.84, 39.76, 47.20 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 67.78 ms | +45.46 ms | 67.78, 65.96, 73.42 |
| 2 | No Force node | 58.58 ms | — | 58.58, 63.48, 53.18 |
| 2 | Full-domain wind, strength 5.0, volume mode | 99.68 ms | +41.10 ms | 81.96, 99.68, 119.88 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 169.20 ms | +110.62 ms | 160.04, 186.86, 169.20 |

**Budgets and ratios:** the 32³ budget is under 50 ms added per force per
frame at up to 2 substeps (measured worst 31.62 ms, worst over factor 0.63).
The 48³ per-cell budget is 50 ms × (48/32)³ = **168.75 ms**; the measured
worst is 110.62 ms (turbulence at 2 substeps, worst over factor 0.66), inside
the budget. The force pass runs every substep, so its cost grows with the
substep count. Measured 48³/32³ ratios on this run: base frame 1.79×
(22.32 / 12.48 ms), turbulence added cost 2.42× at 1 substep (45.46 / 18.78
ms) and 3.50× at 2 substeps (110.62 / 31.62 ms), against a cell ratio of
3.375× (110,592 / 32,768 cells). Both tables passed on attempt 1 (32³ guard
waited 9 ms / max gap 4.2 ms; 48³ guard waited 33 ms / max gap 20.8 ms); no
retry ran. Earlier 0.37.0-web.1 numbers are in
`docs/releases/web-0.37.0-web.1.md`. The page's own live readout gives frame
ms, step ms and fps for the viewer's machine; no general frame-rate claim is
made.

## Forced proof in this run

The proof uses one real measured 32³ table (`campfire-night`, fixed substeps,
same wind/turbulence setups, 5-frame × 3-run medians; measured force deltas,
no-force base frames anchored to the clean reference 7.7 / 16.5 ms; measured
base times 8.62 ms at 1 substep and 17.36 ms at 2): clean base 7.70 ms at 1
substep and 16.50 ms at 2; 1-substep deltas +4.52 wind and +13.14 turbulence,
2-substep +14.68 wind and +28.04 turbulence; clean worst delta 28.04 ms, proof
budget lowered to **42.06 ms** (1.5× that delta). The slow-VM seam scales
every frame ×4; the force-only seam scales only force-added frames ×4.

1. **Retry (`retry-inside`, pass, chosen attempt 2):** attempt 1 is over
   budget with worst over factor 2.67 (1-substep turbulence delta 52.56 ms,
   over 1.25; 2-substep delta 112.16 ms, over 2.67; base frames 30.80 / 66.00
   ms = base factors 4.00 / 4.00, load evidence holds). After the 1500 ms wait
   and guard, attempt 2 is the clean table inside budget: worst over factor
   0.67 (deltas 13.14 / 28.04 ms, over 0.31 / 0.67; base 7.70 / 16.50 ms,
   base factors 1.00 / 1.00).

   ```
     load guard (forced retry 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced retry 32³ attempt 2): waited 9 ms, max gap 4.4 ms, calm 8
     force cost forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2
   ```

2. **Slow VM (`slow-vm`, pass, chosen attempt 1):** both attempts are the ×4
   slow-VM table, both over budget (1-substep row over 1.25, 2-substep row
   over 2.67), and the base frames are inflated at least as much (base factors
   4.00 / 4.00), so load evidence holds.

   ```
     load guard (forced slow-vm 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced slow-vm 32³ attempt 2): waited 9 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1
   ```

3. **Force-only excess (`over-budget`, pass false, chosen attempt 1):** both
   attempts are the force-only ×4 table, over budget at 1 substep (1.25) and
   2 substeps (2.67), with base factors 1.00 / 1.00, so load evidence is false
   and a real regression of this shape would fail the budget check. The check
   line passes because the classifier rejected it.

   ```
     load guard (forced force-only 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced force-only 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced force-only 32³ attempt 2): waited 11 ms, max gap 6.2 ms, calm 8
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
Safari, Firefox or phone results. The forced proof uses seams over the proof
table (measured force deltas, base frames anchored to the clean reference;
uniform ×4 scaling for the slow-VM cases, force-only ×4 for the regression
case) with the budget lowered to 1.5× the measured clean worst delta; it does
not inject external CPU load.
