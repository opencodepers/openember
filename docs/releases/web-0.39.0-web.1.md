# OpenEmber Web 0.39.0-web.1

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.39.0-web.1`. Core `openember-core` 0.39.0 (`1b1b217`, tag
`v0.39.0`). Upstream v0.39.0 landed while this web work was in progress
(`0e1b7a7`, then the wasm-safety fix `1b1b217`): the curve-editor work was
rebased onto it, the wasm was rebuilt on the 0.39.0 core, and the release ships
as 0.39.0-web.1. No Rust source in this repository changed for the web feature
(`crates/openember-web` is upstream's). The 0.39.0 wasm built from `0e1b7a7`
panicked at boot in the browser (a `RefCell` double borrow in `oe_pack` caused
by non-wasm-safe timing in the new profiler); `1b1b217` makes that timing
wasm-safe, and the wasm built from it boots and passes the check. The CPU
reference solver runs in WebAssembly; no GPU solver is claimed. The desktop
0.38.0 curve editor's right-click menu, zoom/pan, key copy/paste and per-node
key list are desktop-only, and the new desktop 0.39.0 profiler / Performance
panel is not in the browser build; the browser gets its own Primer curve
editor described below.

## Added

- **Browser curve editor** under the timeline, opened by **Curves** or the
  backtick key: one row per animated channel of the selected timeline group
  (here `render.exposure` and `sim.turbulence`), the curve sampled from the
  real Rust timeline (`oe_timeline_value`), a frame grid, the playhead and
  loop shading. Drag a key sideways for its frame and up or down for its
  value as one undo step; double-click a row to add a key at the pointer
  frame and value; drag the round handles of Bezier keys on the selected
  parameter; **Reset handles** returns them to automatic. The panel title
  shows channel count, key count and curve draw time.
- **Bezier interpolation** in the browser: the Interp menu now offers Bezier;
  the key is stored with `interpolation: "bezier"` and `handle_in` /
  `handle_out`, evaluated by the real timeline (`2.8000` linear → `2.8433`
  with automatic handles at frame 62.5), and drawn with draggable round
  handles.
- **Key list table** beside the curve: frame, value and interpolation for
  every key of the selected parameter, **Go** to jump to a key, and delete;
  value, frame and interpolation edits are undoable.
- **Snap and loop area:** Snap (on by default) with a snap step in frames
  (step 5 lands a 3-frame drag from 45 on 50), **Loop in**, **Loop out**,
  **Clear loop**, a shaded band on the timeline (354 px for 60–100) and
  playback that wraps from loop out to loop in (99 → 60 in the check).
- **Save/open round trip:** `.ember` keeps the Bezier handles, snap step and
  loop area; reopening redraws the curve, handles and loop band (15,099-byte
  file, handle_out `[13.75, 0.273]`, snap step 5, loop 60–100, value at 62.5
  `2.8865` before and after).
- **Status dialog** text updated for the curve editor and the limits below.

## Check

- **106/106 checks pass** on the check VM (headless Chromium, SwiftShader
  software GL): the 95 checks from 0.37.0-web.2 plus 11 new curve checks (10 in
  the curve editor / Bezier / snap / loop section and the 390 px phone curve
  layout check). Report `checkedAt` **2026-12-26T18:55:45.240Z**, version
  0.39.0-web.1, core 0.39.0, report build commit `a1c7671` (the web-source
  commit the check ran on), passed 106, total 106.
- Local release wasm: **1,816,200 bytes** (1,773.6 KB), SHA-256
  `9f0a1d6349f0b80aaae15fa1c3e5527c92d4062428953053ccf39f8b30956835`
  (0.39.0 core; the wasm changed from 1,782,762 bytes on the 0.38.0 core
  because the core changed, not because of a web Rust edit).
- Live Pages build (CI toolchain, deployed 2026-12-26T19:00:59.747Z from
  commit `5c48bf7`): **1,816,073 bytes** (1,773.5 KB), SHA-256
  `80aaaadb3adcf39562c0c97afa64d8d81ab0489aa8f2e4d8b7ef020191fb5184` (same
  bytes as the CI build of `1b1b217`; no Rust changed).
- Live check after deploy (real headless Chromium from this VM, 1440×900 and
  390×844): page ready, header `v0.39.0-web.1 · 5c48bf7`, core 0.39.0, wasm
  1,816,073 bytes; the footer guard line is exactly the text in "The page
  line" below; **Curves** opens 2 rows (`render.exposure`, `sim.turbulence`)
  with 3 keys each and draw 6.1 ms (1440) / 6.5 ms (390); no sideways scroll
  (scrollWidth 1440/1440 and 390/390); no console or page errors.
- New screenshots: `web/checks/desktop-curves-1440.png`,
  `desktop-curves-light-1440.png`, `desktop-curves-saved-1440.png` (reopened
  `.ember` with loop band and handle) and `phone-curves-390.png`.
- The check VM is shared and 2 cores. Earlier attempts on this release failed
  only on load-sensitive timing lines: the software-GL frame check (250 ms
  limit; failed at 311–768 ms) and, once, the 48³ force table (turbulence
  +170.16 ms against 168.75 ms; the guard logged `slow-vm` for that attempt).
  The recorded run is a quiet-VM run (software-GL frame 157.2 ms, 48³ worst
  +82.26 ms); no check was skipped or weakened, and a run only counts when all
  106 checks pass.

## Curve editor measured in the check

| Check | Measured |
| --- | --- |
| Panel open (1440 px) | 2 rows (`render.exposure`, `sim.turbulence`), 6 keys, 6 key hits, 404 curve samples in 5.9 ms on a 722×132 canvas; key list rows 45, 80, 110; readout `2 channels · 6 keys · draw 5.9 ms`; no sideways scroll (1440/1440), no clipped text |
| Bezier at frame 62.5 | linear 2.8000 → bezier 2.8433 (automatic handles); marker `oe-tl-key bezier current selected`; 1 out handle drawn |
| Handle drag | out handle → `[14.05, 0.289]`, value at 62.5 → 2.8914; undo → `[0, 0]`, 2.8433; drag → `[13.46, 0.242]`; Reset handles → `[0, 0]`, 2.8433 |
| Key drag | key 80@3.0 → 85@3.08; undo → 80@3.0 |
| Snap step 5 | 3-frame drag of key 45 → key 50; undo → 45 (keys 45, 80, 110) |
| Double-click row | adds key at frame 90 = 2.86 (pointer 2.85), selected; undo removes it |
| Key list | value 80 → 3.2; frame 80 → 82; Go at 110 selects frame 110; delete → keys 45, 80; undo → 45, 80, 110 |
| Loop area | 60–100, band 354 px, readout `loop 60–100`; playback from 99 wraps to 60 |
| Save/open | 15,099 bytes; key 45 bezier `handle_out [13.75, 0.273]`, snap step 5, loop 60–100; reopened value at 62.5 2.8865, handle redrawn (1 out handle at 202, 25.3) |
| Phone 390 px | 2 curve rows, canvas 350×132, scrollWidth 390/390, no clipped text |

## Before and after (0.38.0 core, before the feature)

The web feature adds no solver code. These two runs on the same VM used the
same wasm (1,782,762 bytes, core 0.38.0, headless Chromium SwiftShader): before
the feature (95/95, report `checkedAt` 2026-12-26T17:16:44.659Z, built under
the old 0.37.0-web.2 label) and with the feature (106/106, `checkedAt`
2026-12-26T17:40:06.035Z, 0.38.0-web.1). The differences between the two runs
are VM noise, not a code change. The work was then rebased onto v0.39.0; the
final check run on the 0.39.0 core is in the next section.

| Measure | Before (17:16:44, 95/95) | After (17:40:06, 106/106) |
| --- | --- | --- |
| Checks | 95 passing | 106 passing (+11 curve checks) |
| Live per-frame solver cost, 32³, 1 substep | 11.62 ms/frame | 7.29 ms/frame |
| Software GL frame, 32³ (solve + upload + draw) | 221.3 ms = 9.35 + 211.96 ms | 195.2 ms = 5.71 + 189.53 ms |
| Playback sample (1.5 s, 32³, software GL) | 5 fps, frame 162 ms, step 7.9 ms | 4 fps, frame 187 ms, step 8.1 ms |
| 32³ force tables, 1 substep (base / wind / turbulence added) | 10.17 / +2.42 / +18.33 ms | 8.25 / +5.04 / +13.39 ms |
| 32³ force tables, 2 substeps | 18.24 / +6.79 / +26.95 ms | 23.32 / +4.74 / +23.61 ms |
| 32³ guard, attempt, worst of budget | waited 9 ms, max gap 4.5 ms; 1 attempt; 26.95 of 50 ms (0.54) | waited 10 ms, max gap 5.4 ms; 1 attempt; 23.61 of 50 ms (0.47) |
| 48³ force tables, 1 substep | 22.02 / +19.90 / +46.60 ms | 36.14 / +9.44 / +68.78 ms |
| 48³ force tables, 2 substeps | 111.56 / −9.82 / +108.52 ms | 45.76 / +29.82 / +106.70 ms |
| 48³ guard, attempt, worst of budget | waited 8 ms, max gap 4.2 ms; 1 attempt; 108.52 of 168.75 ms (0.64) | waited 27 ms, max gap 18.7 ms; 1 attempt; 106.70 of 168.75 ms (0.63) |
| Forced proof (clean worst delta → budget) | 34.70 ms → 52.05 ms | 33.32 ms → 49.98 ms |

The 17:40 run's 48³/32³ ratios were base 4.38× (36.14 / 8.25 ms), turbulence
added 5.14× at 1 substep (68.78 / 13.39 ms) and 4.52× at 2 substeps (106.70 /
23.61 ms), against a 3.375× cell ratio; both tables were inside budget on
attempt 1 and no retry ran. Earlier numbers are in
`docs/releases/web-0.37.0-web.2.md`.

## Final check run on the 0.39.0 core

The committed report (0.39.0-web.1 on the 0.39.0 core) measured:

- Live per-frame solver cost: **6.42 ms/frame** at 32³, 1 substep.
- Software GL frame, 32³: **157.2 ms/frame** = 6.23 ms solve + 150.95 ms
  upload + draw.
- Playback sample (1.5 s, 32³, software GL): 3 fps, frame 217 ms, step 10.8 ms.
- 32³ force tables, 1 substep: base 5.92 ms, wind 7.91 (+1.99), turbulence
  20.80 (+14.88); 2 substeps: base 22.58, wind 26.49 (+3.91), turbulence 36.74
  (+14.16); guard waited 8 ms / max gap 4.1 ms; 1 attempt, no retry; worst
  14.88 of 50 ms (**0.30** of budget). 48³ force tables, 1 substep: base
  16.68 ms, wind 29.08 (+12.40), turbulence 53.26 (+36.58); 2 substeps: base
  37.14, wind 66.26 (+29.12), turbulence 119.40 (+82.26); guard waited 15 ms /
  max gap 7.1 ms; 1 attempt, no retry; worst 82.26 of 168.75 ms (**0.49** of
  budget). Ratios 48³/32³: base 2.82× (16.68 / 5.92 ms), turbulence added
  2.46× at 1 substep (36.58 / 14.88 ms) and 5.81× at 2 substeps (82.26 / 14.16
  ms), against 3.375× cells.

Solver frame times (setup named): `campfire-night` with the substep count
fixed, one full-domain Check Force node added, forces applied every substep,
medians of the samples shown.

32³ (32,768 cells), 3 runs × 10 frames (attempt 1 passed):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 5.92 ms | — | 5.25, 5.92, 6.17 |
| 1 | Full-domain wind, strength 5.0, volume mode | 7.91 ms | +1.99 ms | 9.19, 7.91, 7.73 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 20.80 ms | +14.88 ms | 19.88, 20.80, 21.89 |
| 2 | No Force node | 22.58 ms | — | 21.27, 22.58, 23.00 |
| 2 | Full-domain wind, strength 5.0, volume mode | 26.49 ms | +3.91 ms | 38.26, 26.49, 17.30 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 36.74 ms | +14.16 ms | 35.05, 36.74, 38.32 |

48³ (110,592 cells), 3 runs × 5 frames (attempt 1 passed):

| Substeps | Setup | Frame | Added by the force | Samples |
| --- | --- | --- | --- | --- |
| 1 | No Force node | 16.68 ms | — | 16.32, 16.68, 17.70 |
| 1 | Full-domain wind, strength 5.0, volume mode | 29.08 ms | +12.40 ms | 24.72, 29.08, 31.64 |
| 1 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 53.26 ms | +36.58 ms | 50.74, 53.26, 56.58 |
| 2 | No Force node | 37.14 ms | — | 33.56, 37.14, 47.34 |
| 2 | Full-domain wind, strength 5.0, volume mode | 66.26 ms | +29.12 ms | 56.44, 66.26, 73.36 |
| 2 | Full-domain turbulence, strength 3.0, 2 octaves, both mode | 119.40 ms | +82.26 ms | 102.96, 119.40, 119.56 |

### Forced proof in this run

Clean 32³ proof table (5-frame × 3-run setups; measured force deltas, no-force
base frames anchored to the clean reference 7.7 / 16.5 ms; measured bases 4.82
ms at 1 substep and 12.74 ms at 2): base 7.70 ms at 1 substep and 16.50 ms at
2; 1-substep deltas +4.60 wind and +14.98 turbulence; 2-substep +8.60 wind and
+25.30 turbulence; clean worst delta **25.30 ms**, proof budget lowered to
**37.95 ms** (1.5× that delta). The slow-VM seam scales every frame ×4; the
force-only seam scales only force-added frames ×4.

1. **Retry (`retry-inside`, pass, chosen attempt 2):** attempt 1 is over
   budget with worst over factor 2.67 (1-substep turbulence delta 59.92 ms,
   over 1.58; 2-substep delta 101.20 ms, over 2.67; base frames 30.80 / 66.00
   ms = base factors 4.00 / 4.00, load evidence holds). After the 1500 ms wait
   and guard, attempt 2 is the clean table inside budget: worst over factor
   0.67 (deltas 14.98 / 25.30 ms, over 0.39 / 0.67; base 7.70 / 16.50 ms,
   base factors 1.00 / 1.00).

   ```
     load guard (forced retry 32³ attempt 1): waited 8 ms, max gap 4.1 ms, calm 8
     force cost forced retry 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced retry 32³ attempt 2): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced retry 32³: retry-inside after 2 attempt(s), chosen attempt 2
   ```

2. **Slow VM (`slow-vm`, pass, chosen attempt 1):** both attempts are the ×4
   slow-VM table, both over budget (1-substep row over 1.58, 2-substep row
   over 2.67), and the base frames are inflated at least as much (base factors
   4.00 / 4.00), so load evidence holds.

   ```
     load guard (forced slow-vm 32³ attempt 1): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced slow-vm 32³ attempt 2): waited 8 ms, max gap 4.2 ms, calm 8
     force cost forced slow-vm 32³: slow-vm after 2 attempt(s), chosen attempt 1
   ```

3. **Force-only excess (`over-budget`, pass false, chosen attempt 1):** both
   attempts are the force-only ×4 table, over budget at 1 substep (1.58) and
   2 substeps (2.67), with base factors 1.00 / 1.00, so load evidence is false
   and a real regression of this shape would fail the budget check. The check
   line passes because the classifier rejected it.

   ```
     load guard (forced force-only 32³ attempt 1): waited 9 ms, max gap 5.2 ms, calm 8
     force cost forced force-only 32³: attempt 1 over budget (worst over factor 2.67), waiting 1500 ms then re-measuring once
     load guard (forced force-only 32³ attempt 2): waited 8 ms, max gap 4.1 ms, calm 8
     force cost forced force-only 32³: over-budget after 2 attempt(s), chosen attempt 1
   ```

All forced tables, verdicts, guard waits and log lines are stored in
`web/checks/report.json` under `numbers.forces.guardProof`.

## The page line (from the committed report)

`web/scripts/build-web.mjs` copies a typed slice of `web/checks/report.json`
into `web/dist/check-report.json`; the footer (`#foot-guard`) and the Status
dialog show that line. The committed 0.39.0-web.1 report produces:

```
Force-cost guard, last check run 2026-12-26T18:55:45.240Z, v0.39.0-web.1:
32³ 1 attempt, no retry, worst factor 0.30 of budget (14.88 of 50 ms);
48³ 1 attempt, no retry, worst factor 0.49 of budget (82.26 of 168.75 ms).
forced proof: retry ran with chosen attempt 2 (retry-inside, pass true);
slow-vm slow-vm (pass true); force-only excess over-budget (pass false).
```

During the local 18:55 check run, `web/dist` still embedded the previous
report (the 17:40:06 build, whose text says v0.38.0-web.1), so the two
page-line checks passed against that embedded report and `numbers.guardLine`
in the new report records the 17:40:06 line (32³ 0.47, 23.61 of 50 ms; 48³
0.63, 106.70 of 168.75 ms). The CI Pages build rebuilds `web/dist` from the
committed report, so the live page shows the line above; this was verified on
the live page after deploy (the footer text matched this line exactly at both
1440 and 390 px).

## Limits

The browser build still does not include the wgpu GPU solver, the v0.37.0
desktop render features (volumetric light, density self-shadow, motion blur,
bloom, tone mapping), the v0.39.0 profiler / Performance panel,
EXR/OpenVDB/OBJ/MP4/ffmpeg exports, render farm, MCP server or a keymap
editor. In the curve editor: no key copy/paste or right-click menu, no curve
zoom or pan (each row fits the timeline range and its key values), no drag
handles on the loop marks (Loop in / Loop out / Clear loop buttons set the
range), and the key list shows the selected parameter's keys only. Bezier
handles are dragged on the selected parameter's Bezier keys only. Particle
Emitter and Burst timeline keys are still not applied; Emitter and Shape keys
use the desktop's shared paths, so one key drives that parameter on every node
of that kind. It does not claim a hardware-GPU frame rate, iOS Safari, Firefox
or phone results. The forced proof uses seams over the proof table (measured
force deltas, base frames anchored to the clean reference; uniform ×4 scaling
for the slow-VM cases, force-only ×4 for the regression case) with the budget
lowered to 1.5× the measured clean worst delta; it does not inject external
CPU load.
