# OpenEmber Web 0.48.0-web.1 — solver facts, live benchmark and hardware report

27 December 2026. OpenEmber Web 0.48.0-web.1 is the web build on the 0.48.0
core (tag `web-v0.48.0-web.1`). The desktop v0.48.0 solver performance pass
(PR #30, merged `0578384`, tag `v0.48.0`) is now measurable in the browser:
the Status dialog shows the measured desktop solver facts, runs the page's own
wasm solver on demand, and exports a hardware report for the hardware-GPU data
request.

## What is new

### Solver facts in the Status dialog

The **Status** dialog has a new card **Solver facts and benchmark (0.48.0)**.
It lists the desktop numbers re-measured on 2026-12-27 on host `ca68ikfvwm`
(cloud VM, AMD Ryzen 7 3800X, 4 vCPU, 15 GiB RAM, Ubuntu 24.04, no hardware
GPU; source `docs/PERFORMANCE.md`):

| Fact | Measured value |
| --- | ---: |
| GPU solver memory accounting at 128³ (v0.48.0 / v0.47.0 tag) | 88.0 / 112.8 bytes a cell |
| 512³ solver memory, device | 11,806,343,168 bytes (11.00 GB) |
| 512³ host volume the app adds (+20 bytes a cell) | 2,684,354,560 bytes (2.50 GB) |
| 512³ solver + host volume | 14,490,697,728 bytes (13.50 GB) |
| 768³ solver memory, device | 39,846,408,192 bytes (37.11 GB) |
| CPU 128³, 8 runs × 3 steps, 1 / 2 / 4 threads, median ms/step | 173.06 / 101.47 / 74.94 |
| Same, min–max ms/step | 167.72–183.55 / 93.09–124.43 / 65.46–157.35 |
| Speedup vs 1 thread | 1.00× / 1.70× / 2.31× |

The 2- and 4-thread ranges overlap on that host, so only 4 vs 1 is a clean
step there; the desktop `uw5bp8rgty` table in `docs/PERFORMANCE.md` is a
different host. No hardware-GPU number is claimed.

### Benchmark solver here

- **Button:** Status dialog → **Benchmark solver here** runs the page's own
  wasm CPU solver for 8 runs × 3 steps at the current grid inside the Web
  Worker and shows the result line (grid, runs × steps, median, min, max,
  mean ms per step).
- **API:** `window.__openember.benchmarkSolver({ runs, steps })` returns the
  same JSON fields as `openember benchmark --runs N --json` on the desktop:
  `grid`, `cells`, `runs`, `steps`, `backend: "wasm-cpu"`, `threads: 1`,
  `hardware_gpu: false`, `median_ms_per_step`, `min_ms_per_step`,
  `max_ms_per_step`, `mean_ms_per_step` and `run_ms_per_step`. The worker
  command is `benchmark`; the run advances the simulation by `runs × steps`
  frames.
- **Measured in the check** (headless Chromium, software GL SwiftShader, 32³,
  check run 2026-12-27T17:39:31.866Z): 8 runs × 3 steps median 15.817 ms/step
  (min 13.367, max 20.6, mean 16.075; runs 17.133, 20.6, 17.933, 16.133, 14.5,
  13.433, 15.5, 13.367); `benchmarkSolver({runs: 4, steps: 2})` median
  21.375 ms/step (19.85–22.65, frame 16 → 24). Playback at 32³ auto quality:
  9 fps, frame 108 ms, step 14.8 ms. The wasm runs on one thread (wasm32
  without threads); no speedup is claimed.

### Copy hardware report

- **Button:** Status dialog → **Copy hardware report**; API
  `window.__openember.hardwareReport()`.
- **Fields:** `name: "openember-web-hardware-report"`, `version: 1`,
  `measuredAt`, `page`, `build` (version, coreVersion, commit, builtAt,
  wasmBytes, wasmSha256), `renderer` (api, gpu adapter string, software,
  floatFormat), `solver` (mode, threads), `grid` (res, cells), `benchmark`
  (last run or null) and `desktop` (the facts above).
- **Check:** the report carried version 0.48.0-web.1, core 0.48.0, wasm
  2,028,022 bytes, SHA-256 `632d44fc8fc8f98de843921fa96bd8933fcf75461723c239fe78c01ad4826e78`,
  adapter `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)
  (0x0000C0DE)), SwiftShader driver)`, mode `worker`, benchmark 18.267 ms/step.
- `docs/PERFORMANCE.md` gains **How to send hardware GPU data**: the desktop
  command (`openember benchmark --backend gpu --grid 256 --runs 8 --steps 1
  --substeps 1 --allow-large --json`), the web buttons, and what to include.
  The hardware boxes in `docs/ROADMAP.md` stay unticked until a real GPU run
  arrives.

## Wasm and check

- **Local release build** (this VM, 0.48.0 core): 2,028,022 bytes,
  1,980.5 KB, SHA-256 `632d44fc8fc8f98de843921fa96bd8933fcf75461723c239fe78c01ad4826e78`.
- **Live Pages build** (CI toolchain, deployed 2026-12-27T18:07:02Z from
  `752770d`): 2,027,829 bytes, 1,980.3 KB, SHA-256
  `c373cb25e193f2b16fa0378c04fdf9dfaf9d73610a40d53e9de3d249c275ad7d`.
- **Check:** 135/135 in `web/scripts/check-web.mjs`
  (report `web/checks/report.json`, checkedAt `2026-12-27T17:39:31.866Z`, version
  0.48.0-web.1, core 0.48.0, commit `0578384`). New checks:
  1. the Status dialog shows all the facts above and `docs/PERFORMANCE.md`
     carries the same numbers;
  2. `benchmarkSolver({runs: 4, steps: 2})` returns the desktop JSON shape and
     advances the frame by 8;
  3. the **Benchmark solver here** button measures 8 runs × 3 steps and shows
     the result;
  4. `hardwareReport()` carries build, wasm SHA-256, adapter, grid, last
     benchmark and desktop facts.

## Live page check

After the Pages deploy, headless Chromium at 1440 and 390 px read the live
page: header `OpenEmber Web v0.48.0-web.1 · 752770d`, no console errors,
no sideways scroll (1440/1440, 390/390), 10 presets plus New plume. On the live
Twin Domain, the Status dialog showed the solver facts card, **Benchmark solver
here** ran 8 runs × 3 steps at 32³ and **Copy hardware report** returned the
report: Live page check at 1440 and 390 px (headless Chromium, software GL, 2026-12-27 18:07 UTC): the header read `OpenEmber Web v0.48.0-web.1 · 752770d`, 11 scene options (10 presets plus New plume), no sideways scroll (1440/1440, 390/390) and no console errors; Twin Domain stepped 2 domains in order [1, 0]; the facts card showed 88.0 bytes a cell, 11,806,343,168 bytes / 11.00 GB, 2.50 GB host, 13.50 GB total, 39,846,408,192 bytes / 37.11 GB and 173.06 / 101.47 / 74.94 ms at 1/2/4 threads (host `ca68ikfvwm`); **Benchmark solver here** changed the line from “No benchmark in this page yet.” to “Benchmark here: 32³, 8 runs × 3 steps, 1 wasm worker thread: median 34.117 ms/step, min 27.533, max 45.967, mean 35.225.”; `hardwareReport()` returned `openember-web-hardware-report`, version 0.48.0-web.1, core 0.48.0, commit `752770d`, wasm 2,027,829 bytes, SHA-256 `c373cb25e193f2b16fa0378c04fdf9dfaf9d73610a40d53e9de3d249c275ad7d`, api `webgl2`, adapter `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`, mode `worker`, threads 1, grid 32, benchmark median 34.117 ms/step, desktop host `ca68ikfvwm`; on 390 px the facts card was present, no sideways scroll and no console errors.. Captures: `docs/measurements/live-0.48-1440.png` and
`live-0.48-390.png`.

## Limits

Unchanged from 0.47.0-web.1 (see `docs/releases/web-0.47.0-web.1.md` and the
Status dialog): no wgpu GPU solver, no Fuel / Normal / Motion Vector / Shadow /
Scattering AOVs, no EXR / VDB / MP4 / ffmpeg, no render farm or MCP server, no
multi-grid, one wasm thread. The benchmark measures the CPU reference solver
in wasm, not a GPU. Not tested: hardware GPU, Firefox, Safari, real phones,
Windows and macOS desktop runs.
