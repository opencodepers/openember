# OpenEmber Web 0.40.0-web.1

Released 2026-12-26. Live at <https://opencodepers.github.io/openember/>.
Tag `web-v0.40.0-web.1`. Core `openember-core` 0.40.0 (upstream
`v0.40.0` / `41b4846`, merged to `b6f2d9f`). The CPU reference solver runs in
WebAssembly and now runs in a **Web Worker**; no GPU solver is claimed.

## Added

- **Solver in a Web Worker** (`web/src/solver-worker.js`,
  `web/src/solver-client.js`): playback steps, timeline scrubs, reset, project
  load/update and field packing (RGBA buffers for WebGL 2, raw fields for
  WebGL 1) run in a module Web Worker, with float buffers transferred, not
  copied. The page keeps its engine for project validation, timeline curves and
  sprites. Replies carry frame, substeps, force calls, worker solve ms, field
  stats and the packed/raw buffers. `?worker=0` forces the old main-thread
  stepping; a browser without module workers falls back to the main thread.
- **Bigger grids:** the grid picker and `normalizeResolution` allow 24³, 32³,
  40³, 48³, **56³** (175,616 cells) and **64³** (262,144 cells). 56³ and 64³ are
  slow; their upload + draw still run on the main thread.
- **Curve key copy and paste:** Copy/Paste buttons in the curve panel, Ctrl+C /
  Ctrl+V, and the right-click menu copy one key (value, interpolation, handles)
  into an in-page clipboard and paste it at the playhead on the selected
  parameter, replacing a key already on that frame; one undo step.
- **Right-click curve menu:** Copy key, Paste at frame N, Delete key and
  Linear / Smooth / Bezier / Step with a check mark on the current
  interpolation; right-clicking an empty row offers Paste for that row and
  disables key actions; Escape closes it.
- **Particle Emitter and Burst keys:** the timeline gains a **Particle / Burst**
  scope with `particle.fuel`, `particle.rate`, `particle.heat`,
  `particle.weight`, `burst.fuel`, `burst.heat`, `burst.weight`. The WASM
  solver (`EmitterKind`, `apply_emitter_keys`) writes the injected source
  fields for Particle Emitter and Burst nodes.

## Fixed

- Seeking with the worker uses an absolute target and the worker's own frame
  counter, so a playback step already in flight cannot shift the frame (this
  made the Particle key check flaky in an earlier run). `status().loading` is
  true while a project loads into the worker.
- `api.renderNow()` clears `renderDirty` after it draws.

## Numbers (local check run, 123/123)

`node web/scripts/check-web.mjs` on the shared VM, report checkedAt
`2026-12-26T20:31:23.875Z`, version 0.40.0-web.1, core 0.40.0, report build
commit `ccb3410`, Chromium headless + SwiftShader (software GL), 1440 px and
390 px, 123/123 checks passed (was 106 before this release; new checks: curve
menu / clipboard, Particle / Burst keys, Web Worker).

Worker before/after on the same machine (2 ms timer probe: longest gap between
timer ticks = longest main-thread block; `?worker=0` = before, default =
after):

| Operation | Before (main thread) | After (worker) | Wall time before → after |
| --- | --- | --- | --- |
| Scrub to frame 48 at 32³ (48 frames) | 377.9 ms block | **9.9 ms** block | 377.9 → 352.4 ms |
| Scrub to frame 60 at 48³ (60 frames) | 1933.2 ms block | **6.5 ms** block | 1933.2 → 1841.0 ms |
| One solver step at 32³ | 8.8 ms solve, 8.9 ms block | 7.1 ms solve, **4.7 ms** block | — |
| One solver step at 64³ | 123.8 ms solve, 123.9 ms block | 98.3 ms solve, **4.5 ms** block | — |

- Grids allowed now: 24³, 32³, 40³, 48³, 56³, 64³ on both pages; the 0.39
  page offered 24³ to 48³. A 64³ frame stepped in the worker and the fields
  moved (density 264.7 after one frame); the same step on the main thread
  blocked the page for 123.9 ms.
- Worst frame is still the renderer on software GL: 32³ one frame = 6.59 ms
  solve + 140.64 ms upload + draw = 147.2 ms; while playing, status line:
  frame 134 ms, step 11 ms, 7 fps, 32³, software GL auto quality. Upload and
  draw (and sprites) stay on the main thread, so the worker removes the solver
  and packing block, not the draw block. A hardware GPU is not tested here.
- 32³ force tables: 1 substep base 7.84 / wind +6.30 / turbulence +29.30 ms;
  48³: 1 substep base 29.54 / wind +18.60 / turbulence +48.60 ms (measured with
  the worker's own solver clock via `stepTimed`). Both tables were inside the
  budget after 1 attempt (32³ worst 34.46 of 50 ms = 0.69; 48³ worst 70.18 of
  168.75 ms = 0.42; forced guard proof passed all three branches: retry-inside,
  slow-vm, over-budget = pass false). The footer line on the live page shows
  those numbers (footer guard line, checkedAt 2026-12-26T20:31:23.875Z).
- Curves: Paste at frame 80 replaced the key (3.0 linear → 2.6 bezier,
  handle_out `[13.75, 0.273]`, toast "replaced the key there"), undo restored
  3.0 linear; menu Linear on key 60, then menu Delete → keys 45/80/110,
  selected null, undo restored 45/60/80/110.
- Particle / Burst keys (2 frames from reset, 32³): base density 84.88, temp
  253.48; `particle.fuel` 0 → density 20.41 (Burst still fuels); `burst.fuel` 0
  → density 64.48 (Particle still fuels); both 0 → density 0 (temp stays
  253.48: heat still sets temperature); both heat 0 → density 84.85, temp 0;
  both weight 0 → density 0, temp 0.
- WASM: local release build 1,817,525 bytes (1,774.9 KB), SHA-256
  `556e951cc9781622f80e6e5ce825e51f5bbd50102546fed35a54cb0d58a465f4` (core
  0.40.0; includes the Particle/Burst key handling; the worker loads a second
  instance of the same file and the browser cache serves it). Live Pages build
  (CI toolchain, deployed 2026-12-26T20:57:22.525Z from `d56ae8b`):
  1,873,053 bytes (1,829.2 KB), SHA-256
  `fb332f8b23645af5c282a553df29da606d3d5e16d8a762e280ccdd7d70d4b5ca`; the CI
  Web check passed 123/123 on that build. The CI toolchain build is 55,528
  bytes larger than the local one.
- Live page check at 1440 and 390 px (2026-12-26): header `v0.40.0-web.1 ·
  d56ae8b`, Web Worker active, live 48-frame scrub probe at 32³ reached frame
  48 with a 4.1 ms longest main-thread gap (23.7 ms wall), right-click on key 45
  of `render.exposure` in Candle Study opened the menu (Copy key, Paste at
  playhead off, Delete key, Linear with the current mark, Smooth, Step, Bezier)
  and Escape closed it, Particle Sparks shows the Particle / Burst scope with 4
  options, the footer guard line equals the committed report's line, no
  sideways scroll at 1440 or 390, no console errors.

## Limits

- Module workers are covered in Chromium only; Firefox, Safari/iOS and a
  physical phone are untested. The main-thread fallback is covered with
  `?worker=0`.
- Particle sprites are computed on the page's main thread from the project,
  not in the worker.
- 56³ and 64³ are allowed but slow; on software GL their upload + draw is the
  large cost, and the worker only keeps the solver off the main thread.
- For Particle Emitters only fuel, rate, heat and weight are keyed; for Bursts
  only fuel, heat and weight (count, lifetime and burst time are not keyed).
- Curve copy/paste handles one key at a time with an in-page clipboard (not
  the OS clipboard); no curve zoom/pan; key list covers the selected parameter.
- No GPU solver, no multi-grid, no EXR/VDB/MP4/ffmpeg, no render farm, MCP,
  keymap editor or the other node kinds.
- `opencodepers-ui` (the house design system) was not published yet on
  2026-12-26 (repository returned 404), so it is not adopted here; the page
  keeps its Primer tokens.

Proof: `web/scripts/check-web.mjs` (123/123), `web/checks/report.json`,
`web/checks/desktop-curves-1440.png`, `desktop-particles-keys-1440.png`,
`desktop-particles-1440.png`, the `web` job in `.github/workflows/ci.yml`, the
Pages workflow, and PRs #13 (curve keys, menu, Particle/Burst keys) and #14
(Web Worker solver, 56³/64³).
